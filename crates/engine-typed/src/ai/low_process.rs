//! `LowProcess` (the Xbox PDB's source unit of that name, in `fallout/ai`), the functions typed so
//! far: the process lock map (`NiTMap<LowProcess*, LP_LOCK_DATA>` and its base), the processed
//! date's parts, the flags and timers, the target and location setters and `ResetTarget`, the damage
//! modifiers, the package tests, starts, schedule and done step, the greeting, the procedure index
//! steps, the patrol (its init, wait at a reference and travel to the next), the clear of the
//! current data, the level copy, the time update, the door lock and unlock callbacks, the small
//! procedure steps, the release and clears of the acquire lists, the time delta, the flee, pursue,
//! remove-worn and sandbox procedures, the current destination's world space and cell, the loads'
//! resolves and the package's save to and load from the extra data, the actor values, the destructors
//! and the process block's save, load and revert (part 4), and the current destination's reference,
//! point and radius, the location callback, the object test and the combat, alarm, follow, escort
//! follow, acquire list, acquire, ambush and guard procedures (part 5), and the followers' update, the
//! package's location as a reference, the patrol's travel step, the guard's travel, the escort, the
//! activate procedure, the acquire callback and the missed packages (part 6), each as its translation
//! in `engine-fallout-ai` does it.
//!
//! The fields read here (Xbox PDB names, checked against the PC code): the embedded current package
//! (+4; its start hour the float at +0x10 of it), `iDateLastProcessed` (+0x24), `m_uFlags` (the
//! byte at +0x30), `pTarget` (+0x40), `pGenericLocation` and `pGenericSecondLocation` (+0x44,
//! +0x48), `pDamageModifiers` (+0x94), `fEssentialDownTimer` (+0xa4) and `fTrackedDamage` (+0xac).
//! A package's type is its word at +0x18 (`009611e0`), its procedure the signed byte at +0x20
//! (`0041ca90`), its flags +0x1c (`00441110`), its target +0x30 (`00671d10`; a target's reference
//! is its word at +4 when its kind byte at +0 is 0, `00680020`), its start script and topic +0x50
//! and +0x54 (`00903bd0`, `00903bb0`) and its change script and topic +0x70 and +0x74 (`00903cf0`,
//! `00903cd0`); a script's two words at +0x2c and +0x30 say whether it has anything to run. A
//! reference's flags are its word at +8 (targeted: 0x40000, `00564db0`), its base form +0x20 (a
//! form's type the byte at +4, `00401170`), its parent cell +0x40 (an interior's byte at +0x24 has
//! bit 0, `00425fd0`) and its extra data list +0x44 (`005d43c0`).
//!
//! The process classes' slots, as the exe's vtables hold them (`LowProcess` `010886e4`,
//! `MiddleLowProcess` `01089bcc`, `MiddleHighProcess` `0108904c`, `HighProcess` `01087864`): 0x12c is
//! [`set_target`], 0x8c [`set_target_for_package`], 0x90 [`set_location_for_package`] and 0x33c
//! [`enter_combat`] on the first two; 0x244 is the empty body `00483710`, 0x278 `00717e50` (the
//! embedded package: `this + 4`) and 0x27c `00859670` (the current package again) on the first two;
//! 0x22c is `007fa950` on all four; 0x350 is the empty body `008d05e0` on the first three and 0x1c0
//! `BaseProcess::SetLockedLocation` (`008d8080`) on all four; 0x280 and 0x284 are `BaseProcess`'s
//! running procedure index getter and setter on the first two. A call through one of them is the
//! typed call, or the field in place, when the slot holds that body, and a call through the slot
//! otherwise.
//!
//! The callees whose bodies are one load, store or test are done in place (the getters above, the
//! flag setter `008d7e00`, the frame timer's step `0084d030`, the package's start hour `00621b00`,
//! the actor's test `00566950`, the target's setter `00403550`); a getter whose answer the exe never
//! reads (`0055b980` in [`set_location_for_package`]) is left out.

use super::actor_package::procedure_count;
use super::base_process::{
    buffer_position, current_version, low_half, save_load_game, save_log_enabled,
    use_save_game_blocks,
};
use super::middle_low_process::{
    bad_header, calendar_day, calendar_hour, check_block_end, current_package, loaded,
    package_kind, procedure, procedure_index_running, process_flag, report_part,
    set_procedure_index_running, set_slot_flag, truncate, value_has_flag,
};
use super::{
    actor_alert, actor_core, actor_core_packages, actor_life_state, actor_p2_speed, actor_p3,
    actor_p6b, actor_package, actor_packages, actor_pathing, actor_reactions, base_process,
    mobile_object_dialogue, movement, word_as, FAMILY,
};
use crate::native::to_float;
use crate::scene;
use crate::{
    ai_queries, cell_refs, crt, dispatch, draw_f, extra_data, forms, pathing, save, slot_target,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The lock map's vtables: `NiTMap<LowProcess*, LP_LOCK_DATA>` and its base `NiTMapBase`.
const LOCK_MAP_VTABLE: u32 = 0x0108_8fd4;
const LOCK_MAP_BASE_VTABLE: u32 = 0x0108_8ff4;
/// `NiTMapBase::RemoveAll` (each item through the map's own slots).
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
/// `NiAlloc` and `NiFree` (`cdecl`, one word).
const NI_ALLOCATE: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
/// The map allocator's item free (`thiscall` on the map's allocator at +0xc, one word).
const MAP_ALLOCATOR_DEALLOCATE: u32 = 0x006b_8310;
/// The free (`cdecl`, one word).
const FREE: u32 = 0x0040_1030;

/// `iDateLastProcessed`.
const DATE_LAST_PROCESSED: u32 = 0x24;
/// `m_uFlags`.
const PROCESS_FLAGS: u32 = 0x30;
/// `pTarget`.
const TARGET: u32 = 0x40;
/// `pGenericLocation` and `pGenericSecondLocation`.
const GENERIC_LOCATION: u32 = 0x44;
const GENERIC_SECOND_LOCATION: u32 = 0x48;
/// `pDamageModifiers` (a `ModifierList`).
const DAMAGE_MODIFIERS: u32 = 0x94;
/// `fEssentialDownTimer` and `fTrackedDamage`.
const ESSENTIAL_DOWN_TIMER: u32 = 0xa4;
const TRACKED_DAMAGE: u32 = 0xac;
/// An actor's `ActorValueOwner`.
const ACTOR_VALUE_OWNER: u32 = 0xa4;

/// The procedure lists, by package type: a list's word at the running procedure index is that
/// procedure (1 wander, 0x36 done).
const PROCEDURE_LISTS: u32 = 0x011a_3ff0;
const PROCEDURE_WANDER: u32 = 1;
const PROCEDURE_DONE: u32 = 0x36;
/// The patrol package's procedure.
const PATROL: i32 = 0xd;
/// The actor value whose damage modifier the damage changes, and the flag of the values that have
/// none.
const DAMAGED_ACTOR_VALUE: u32 = 0x10;
const NO_MODIFIERS: u32 = 0x100;
/// A door's form type.
const DOOR_FORM_TYPE: u8 = 0x1c;
/// A reference's targeted flag (in its flags word, +8).
const TARGETED: u32 = 0x0004_0000;
/// The process flag `fn_0090ac20` sets and clears.
const FLAG_40: u8 = 0x40;

/// The frame timer whose float at +0xc is the step (`0084d030`).
const FRAME_TIMER: u32 = 0x011f_6394;
/// The float -1.0 the package's slot 0x13c gets.
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
/// The point a package without a location answers.
const ZERO_POINT: u32 = 0x011f_426c;
/// The double the blocked time is compared with.
const BLOCKED_TIME_LIMIT: u32 = 0x0101_ffa0;

/// The callees called by address (not typed yet).
const GET_MODIFIER: u32 = 0x0093_7730;
const ADJUST_MODIFIER: u32 = 0x0093_7480;
const CHECK_CLAMP_DAMAGE_MODIFIER: u32 = 0x0066_eea0;
const GET_LOCATION_COORD: u32 = 0x0067_5de0;
const PATROL_DATA_INIT: u32 = 0x009f_2ba0;
const PATROL_SET_NEXT_REFERENCE: u32 = 0x009f_2ea0;
const PATROL_CURRENT_REFERENCE: u32 = 0x009f_3390;
const EXTRA_SET_PACKAGE_TARGET: u32 = 0x0041_cab0;
const EXTRA_SCRIPT_LOCALS: u32 = 0x0041_8830;
const SCRIPT_RUN: u32 = 0x005a_c1e0;
const REFERENCE_DISTANCE: u32 = 0x0057_23b0;
const TELEPORT_DATA: u32 = 0x0056_8e50;
const IS_AN_OWNER: u32 = 0x0057_85e0;
const GET_LOCK: u32 = 0x0056_9160;
const LOCK: u32 = 0x0056_9250;
const UNLOCK: u32 = 0x0056_92a0;
const SET_CONNECTED_CELLS_PUBLIC: u32 = 0x0043_a210;
const TELEPORT_WORLD_SPACE: u32 = 0x0043_a320;

// Typed from 009137b0
/// The `NiTMap<LowProcess*, LP_LOCK_DATA>` constructor: its base's ([`lock_map_base_construct`]),
/// then its own vtable. Returns `this`.
pub fn lock_map_construct(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0091_3810,
        lock_map_base_construct(e, this, buckets)
    );
    e.mem.set_u32(this.addr(), LOCK_MAP_VTABLE);
    this
}

// Typed from 00913810
/// The `NiTMapBase` constructor: the vtable, the bucket count and an empty item count, then a
/// bucket table of `buckets * 4` bytes (`NiAlloc`) cleared (`memset`). Returns `this`.
pub fn lock_map_base_construct(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, LOCK_MAP_BASE_VTABLE);
    e.mem.set_u32(base.wrapping_add(4), buckets);
    e.mem.set_u32(base.wrapping_add(0xc), 0);
    let table = e.call(NI_ALLOCATE, &args![buckets << 2]).u32();
    e.mem.set_u32(base.wrapping_add(8), table);
    // The count is read again after the allocation, as the exe reads it.
    let size = e.mem.u32(base.wrapping_add(4)) << 2;
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(table), 0, size)
    );
    this
}

// Typed from 00913880
/// The `NiTMap<LowProcess*, LP_LOCK_DATA>` destructor: its vtable, every item removed, then its
/// base's ([`lock_map_base_destructor`]).
pub fn lock_map_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LOCK_MAP_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x0091_38e0, lock_map_base_destructor(e, this));
}

// Typed from 009138e0
/// The `NiTMapBase` destructor: its vtable, every item removed, the bucket table freed (`NiFree`).
pub fn lock_map_base_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LOCK_MAP_BASE_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let table = e.mem.u32(this.addr().wrapping_add(8));
    e.call(NI_FREE, &args![table]);
}

// Typed from 009137e0
/// `NiTMap<LowProcess*, LP_LOCK_DATA>::_scalar_deleting_destructor_`: [`lock_map_destructor`],
/// then `this` freed when bit 0 of `flags` is set. Returns `this`.
pub fn lock_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0091_3880, lock_map_destructor(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00913980
/// `NiTMapBase<..>::_scalar_deleting_destructor_`: [`lock_map_base_destructor`], then `this`
/// freed when bit 0 of `flags` is set. Returns `this`.
pub fn lock_map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0091_38e0, lock_map_base_destructor(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00913910
/// The lock map's item delete: the item's value (+8, +0xc) set to a new `LP_LOCK_DATA` (both words
/// 0, [`lock_data_construct`]'s), then the item back to the map's allocator (+0xc).
pub fn lock_map_delete_item(e: &mut Engine, this: Ptr, item: u32) {
    e.mem.set_u32(item.wrapping_add(8), 0);
    e.mem.set_u32(item.wrapping_add(0xc), 0);
    e.call(
        MAP_ALLOCATOR_DEALLOCATE,
        &args![this.addr().wrapping_add(0xc), item],
    );
}

// Typed from 00913950
/// The `LP_LOCK_DATA` constructor: both words 0 (the stack word unread). Returns `this`.
pub fn lock_data_construct(e: &mut Engine, this: Ptr, _unused: u32) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
    this
}

/// `iDateLastProcessed`.
#[inline]
fn processed_date(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(DATE_LAST_PROCESSED))
}

// Typed from 009076a0
/// `LowProcess::GetProcessedDay` (Xbox PDB): bits 0-8 of `iDateLastProcessed`.
pub fn processed_day(e: &mut Engine, this: Ptr) -> u32 {
    processed_date(e, this) & 0x1ff
}

// Typed from 009076c0
/// `LowProcess::GetProcessedMonth` (Xbox PDB): bits 9-12 of `iDateLastProcessed`.
pub fn processed_month(e: &mut Engine, this: Ptr) -> u32 {
    (processed_date(e, this) >> 9) & 0xf
}

// Typed from 009076e0
/// `LowProcess::GetProcessedYear` (Xbox PDB): bits 13-26 of `iDateLastProcessed`.
pub fn processed_year(e: &mut Engine, this: Ptr) -> u32 {
    (processed_date(e, this) >> 13) & 0x3fff
}

// Typed from 0090ac20
/// Sets (non-zero `set`) or clears the process flag 0x40 (`008d7e00` in place).
pub fn set_flag_40(e: &mut Engine, this: Ptr, set: u8) {
    let at = this.addr().wrapping_add(PROCESS_FLAGS);
    let flags = e.mem.u8(at);
    e.mem.set_u8(
        at,
        if set != 0 {
            flags | FLAG_40
        } else {
            flags & !FLAG_40
        },
    );
}

// Typed from 00907620
/// `LowProcess::ModEssentialDownTimer` (engine map): `fEssentialDownTimer` loses the frame
/// timer's step (both floats: one difference rounded to a float, the exe's on either thread).
pub fn mod_essential_down_timer(e: &mut Engine, this: Ptr) {
    let step = loaded(e.mem.u32(FRAME_TIMER.wrapping_add(0xc)));
    let at = this.addr().wrapping_add(ESSENTIAL_DOWN_TIMER);
    let left = to_float(loaded(e.mem.u32(at)) - step);
    e.mem.set_u32(at, left.to_bits());
}

// Typed from 009134c0
/// `LowProcess::ModTrackedDamage` (engine map): for an actor whose slot 0x360 or byte at +0x18d
/// (`00566950`) is set, `fTrackedDamage` grows by `amount` (one sum rounded to a float).
pub fn mod_tracked_damage(e: &mut Engine, this: Ptr, actor: u32, amount: f32) {
    if actor == 0 {
        return;
    }
    if !e.vcall(actor, 0x360, &[]).bool() && e.mem.u8(actor.wrapping_add(0x18d)) == 0 {
        return;
    }
    let at = this.addr().wrapping_add(TRACKED_DAMAGE);
    let sum = to_float(loaded(e.mem.u32(at)) + loaded(amount.to_bits()));
    e.mem.set_u32(at, sum.to_bits());
}

// Typed from 00911ae0
/// A `LowProcess` slot that answers 0.0 (both stack words unread).
pub fn float_zero(_e: &mut Engine, _this: Ptr, _unused_0: u32, _unused_1: u32) -> f32 {
    0.0
}

// Typed from 00908f40
/// `LowProcess::ProcessAvoidArea` (engine map): the running procedure moves on by one (the
/// process's slot 0x288 with the actor and 1).
pub fn process_avoid_area(e: &mut Engine, this: Ptr, actor: u32) {
    add_to_procedure_index_running_slot(e, this.addr(), actor, 1);
}

// Typed from 00911ed0
/// `LowProcess::ProcessSummonCreatureDefend` (engine map): the process's slot 0x298 with the
/// actor, 0, 0x101 and 0.
pub fn process_summon_creature_defend(e: &mut Engine, this: Ptr, actor: u32) {
    follow_slot(e, this.addr(), actor, [0, 0x101, 0]);
}

// Typed from 00912960
/// `LowProcess::ProcessPatrolStartAtRefBehavior` (Xbox PDB): `SetupNewPackage` (the process's slot
/// 0x244), then the patrol data's float at +8 cleared and its state at +4 set to 2 (the first word
/// unread).
pub fn process_patrol_start_at_ref_behavior(e: &mut Engine, this: Ptr, _unused: u32, data: Ptr) {
    if slot_target(e, this.addr(), 0x244) != 0x0048_3710 {
        e.vcall(this.addr(), 0x244, &[]);
    }
    e.mem.set_u32(data.addr().wrapping_add(8), 0);
    e.mem.set_u32(data.addr().wrapping_add(4), 2);
}

// Typed from 0090dc10
/// `LowProcess::EnterCombat` (engine map; thirteen stack words, answers `true`): the actor's slot
/// 0x424 with words 1 and 4, the low bytes of words 9, 7 and 5, 0, the low byte of word 11 and word
/// 12 (the actor is word 0; words 2, 3, 6, 8 and 10 are unread).
#[allow(clippy::too_many_arguments)]
pub fn enter_combat(
    e: &mut Engine,
    _this: Ptr,
    actor: u32,
    word_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    word_4: u32,
    word_5: u8,
    _unused_6: u32,
    word_7: u8,
    _unused_8: u32,
    word_9: u8,
    _unused_10: u32,
    word_11: u8,
    word_12: u32,
) -> bool {
    e.vcall(
        actor,
        0x424,
        &args![
            word_1,
            word_4,
            u32::from(word_9),
            u32::from(word_7),
            u32::from(word_5),
            0u32,
            u32::from(word_11),
            word_12
        ],
    );
    true
}

/// The process's slot 0x278: its embedded package (`this + 4`) when the slot holds `00717e50`.
fn running_actor_package(e: &mut Engine, process: u32) -> u32 {
    if slot_target(e, process, 0x278) == 0x0071_7e50 {
        process.wrapping_add(4)
    } else {
        e.vcall(process, 0x278, &[]).u32()
    }
}

/// The process's slot 0x27c: its current package (`00859670`, the slot 0x22c again) when the slot
/// holds that body.
fn running_package(e: &mut Engine, process: u32) -> u32 {
    if slot_target(e, process, 0x27c) == 0x0085_9670 {
        typed_call!(
            ai_queries::FAMILY,
            0x0085_9670,
            ai_queries::queries::package_that_is_running(e, process)
        )
    } else {
        e.vcall(process, 0x27c, &[]).u32()
    }
}

/// The process's slot 0x12c ([`set_target`] on the low processes).
fn set_target_slot(e: &mut Engine, process: u32, target: u32) {
    if slot_target(e, process, 0x12c) == 0x0091_1e80 {
        typed_call!(
            FAMILY,
            0x0091_1e80,
            set_target(e, Ptr::new(process), Ptr::new(target))
        );
    } else {
        e.vcall(process, 0x12c, &args![target]);
    }
}

/// The process's slot 0x8c ([`set_target_for_package`] on the low processes); its answer unread.
fn set_target_for_package_slot(e: &mut Engine, process: u32, actor: u32) {
    if slot_target(e, process, 0x8c) == 0x0090_8bf0 {
        typed_call!(
            FAMILY,
            0x0090_8bf0,
            set_target_for_package(e, Ptr::new(process), Ptr::new(actor))
        );
    } else {
        e.vcall(process, 0x8c, &args![actor]);
    }
}

/// The process's slot 0x90 ([`set_location_for_package`] on the low processes) with 0; its answer
/// unread.
fn set_location_for_package_slot(e: &mut Engine, process: u32, actor: u32) {
    if slot_target(e, process, 0x90) == 0x0090_8c50 {
        typed_call!(
            FAMILY,
            0x0090_8c50,
            set_location_for_package(e, Ptr::new(process), Ptr::new(actor), 0)
        );
    } else {
        e.vcall(process, 0x90, &args![actor, 0u32]);
    }
}

// Typed from 00911e80
/// `LowProcess::SetTarget` (Xbox PDB): a target is marked targeted (`SetTargeted(1)`, its flag
/// 0x40000), becomes `pTarget` and is handed to the running package (the slot 0x278's package,
/// its word at +8).
pub fn set_target(e: &mut Engine, this: Ptr, target: Ptr) {
    let target = target.addr();
    if target != 0 {
        let at = target.wrapping_add(8);
        let flags = e.mem.u32(at);
        e.mem.set_u32(at, flags | TARGETED);
    }
    e.mem.set_u32(this.addr().wrapping_add(TARGET), target);
    let package = running_actor_package(e, this.addr());
    e.mem.set_u32(package.wrapping_add(8), target);
}

// Typed from 00908bf0
/// `LowProcess::SetTargetForPackage` (Xbox PDB): the target `GetTargetForPackage` (the process's
/// slot 0x810) gives for the actor and the current package becomes the target (slot 0x12c);
/// answers whether `pTarget` is set.
pub fn set_target_for_package(e: &mut Engine, this: Ptr, actor: Ptr) -> bool {
    let process = this.addr();
    let package = current_package(e, process);
    let target = e.vcall(process, 0x810, &args![actor, package]).u32();
    set_target_slot(e, process, target);
    e.mem.u32(process.wrapping_add(TARGET)) != 0
}

// Typed from 00908c50
/// `LowProcess`'s `SetLocationForPackage` (slot 0x90): 0 without a current package; otherwise the
/// location `GetLocationForPackage` (slot 0x814) gives for the actor, the package and `second`
/// becomes `pGenericLocation` (`second` 0) or `pGenericSecondLocation`, and is the answer.
pub fn set_location_for_package(e: &mut Engine, this: Ptr, actor: Ptr, second: u8) -> u32 {
    let process = this.addr();
    let package = current_package(e, process);
    if package == 0 {
        return 0;
    }
    let location = e
        .vcall(process, 0x814, &args![actor, package, u32::from(second)])
        .u32();
    let field = if second == 0 {
        GENERIC_LOCATION
    } else {
        GENERIC_SECOND_LOCATION
    };
    e.mem.set_u32(process.wrapping_add(field), location);
    location
}

// Typed from 0090a130
/// `LowProcess::GetCurrentPackageLocation` (engine map): the current package's location point
/// (`TESPackage::GetLocationCoord(out, actor)`), or the zero point without a package. Answers
/// `out`.
pub fn current_package_location(e: &mut Engine, this: Ptr, out: u32, actor: u32) -> u32 {
    let process = this.addr();
    if current_package(e, process) != 0 {
        let package = current_package(e, process);
        e.call(GET_LOCATION_COORD, &args![package, out, actor]);
        return out;
    }
    for offset in [0u32, 4, 8] {
        let word = e.mem.u32(ZERO_POINT.wrapping_add(offset));
        e.mem.set_u32(out.wrapping_add(offset), word);
    }
    out
}

// Typed from 009074f0
/// `LowProcess::GetDamageModifier` (Xbox PDB): the damage modifiers' `GetModifier` for the actor
/// value (its ST0).
pub fn damage_modifier(e: &mut Engine, this: Ptr, code: u8) -> f64 {
    e.call(
        GET_MODIFIER,
        &args![this.addr().wrapping_add(DAMAGE_MODIFIERS), u32::from(code)],
    )
    .st0
}

// Typed from 00907460
/// `LowProcess::DamageModActorValue` (engine map): only for the actor value 0x10, when it has
/// modifiers, the damage modifiers are adjusted (kind 0) by `ActorValue::CheckClampDamageModifier`
/// of the actor's value owner (0 without an actor), the value and `amount`, stored as a float.
pub fn damage_mod_actor_value(e: &mut Engine, this: Ptr, actor: u32, code: u32, amount: f32) {
    if code != DAMAGED_ACTOR_VALUE || value_has_flag(e, code, NO_MODIFIERS) {
        return;
    }
    let owner = if actor != 0 {
        actor.wrapping_add(ACTOR_VALUE_OWNER)
    } else {
        0
    };
    let clamped = e
        .call(
            CHECK_CLAMP_DAMAGE_MODIFIER,
            &args![owner, code, x87_quiet_bits(amount.to_bits())],
        )
        .st0;
    e.call(
        ADJUST_MODIFIER,
        &args![
            this.addr().wrapping_add(DAMAGE_MODIFIERS),
            code & 0xff,
            to_float(clamped).to_bits(),
            0u32
        ],
    );
}

/// The procedure the list of package type `kind` holds at `index`.
fn listed_procedure(e: &Engine, kind: u32, index: u32) -> u32 {
    let list = e
        .mem
        .u32(PROCEDURE_LISTS.wrapping_add(kind.wrapping_mul(4)));
    e.mem.u32(list.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 0090cfa0
/// `LowProcess::IsWandering` (engine map): with a current package, whether its type's procedure at
/// the running procedure index is the wander (1).
pub fn is_wandering(e: &mut Engine, this: Ptr) -> bool {
    let process = this.addr();
    if current_package(e, process) == 0 {
        return false;
    }
    let package = current_package(e, process);
    let kind = package_kind(e, package);
    let index = procedure_index_running(e, process);
    listed_procedure(e, kind, index) == PROCEDURE_WANDER
}

// Typed from 00913460
/// `LowProcess::IsPackageDone` (engine map): `true` without a current package; otherwise whether
/// its type's procedure at the running procedure index is the done (0x36). The word unread.
pub fn is_package_done(e: &mut Engine, this: Ptr, _unused: u32) -> bool {
    let process = this.addr();
    let package = current_package(e, process);
    if package == 0 {
        return true;
    }
    let kind = package_kind(e, package);
    let index = procedure_index_running(e, process);
    listed_procedure(e, kind, index) == PROCEDURE_DONE
}

/// The procedures whose packages the combat controller runs: 0, 1, 6, 7, 0xd, 0xe and 0x11.
#[inline]
fn combat_procedure(procedure: i32) -> bool {
    matches!(procedure, 0 | 1 | 6 | 7 | 0xd | 0xe | 0x11)
}

// Typed from 009078d0
/// `LowProcess::ShouldUseCombatControllerForPackage` (Xbox PDB): for a combat controller's
/// procedure, whether the package's flags have 0x2000000 (or 0x4000000, with `flag`) and the
/// process's level is at most 1.
pub fn should_use_combat_controller_for_package(
    e: &mut Engine,
    this: Ptr,
    package: Ptr,
    flag: u8,
) -> bool {
    let package = package.addr();
    if !combat_procedure(procedure(e, package)) {
        return false;
    }
    let mask = if flag != 0 { 0x0600_0000 } else { 0x0200_0000 };
    if e.mem.u32(package.wrapping_add(0x1c)) & mask == 0 {
        return false;
    }
    e.mem.i32(this.addr().wrapping_add(0x28)) <= 1
}

// Typed from 00907960
/// `LowProcess::ShouldStopCombatControllerToFinishPackage` (engine map): `false` for a combat
/// controller's procedure; otherwise `true` unless the package has a type whose procedure at
/// `index` is the done (0x36).
pub fn should_stop_combat_controller_to_finish_package(
    e: &mut Engine,
    _this: Ptr,
    package: u32,
    index: u32,
) -> bool {
    if combat_procedure(procedure(e, package)) {
        return false;
    }
    let kind = package_kind(e, package);
    if kind == u32::MAX {
        return true;
    }
    listed_procedure(e, kind, index) != PROCEDURE_DONE
}

// Typed from 00907840
/// `LowProcess::CheckAndStartCombatControllerForPackage` (Xbox PDB): for a package the combat
/// controller should run ([`should_use_combat_controller_for_package`]), the package's target and
/// location are set (slots 0x8c and 0x90 with 0) and the process enters combat (slot 0x33c: the
/// actor, eleven zeros and the package); answers whether it did.
pub fn check_and_start_combat_controller_for_package(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    package: Ptr,
    flag: u8,
) -> bool {
    if package.addr() == 0
        || !typed_call!(
            FAMILY,
            0x0090_78d0,
            should_use_combat_controller_for_package(e, this, package, flag)
        )
    {
        return false;
    }
    let process = this.addr();
    let actor = actor.addr();
    set_target_for_package_slot(e, process, actor);
    set_location_for_package_slot(e, process, actor);
    if slot_target(e, process, 0x33c) == 0x0090_dc10 {
        typed_call!(
            FAMILY,
            0x0090_dc10,
            enter_combat(
                e,
                this,
                actor,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                package.addr()
            )
        );
    } else {
        let mut words = [0u32; 13];
        words[0] = actor;
        words[12] = package.addr();
        e.vcall(process, 0x33c, &words);
    }
    true
}

/// The current package's slot 0x13c with the actor, 0, -1.0 and 0.
fn package_slot_13c(e: &mut Engine, package: u32, actor: u32) -> bool {
    let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE_FLOAT));
    e.vcall(package, 0x13c, &args![actor, 0u32, minus_one, 0u32])
        .bool()
}

// Typed from 00908e90
/// `LowProcess::ProcessUseItemAt` (Xbox PDB): with a current package whose slot 0x13c fails, the
/// running procedure moves back by one (slot 0x288 with -1); otherwise, when the current package's
/// flag 4 is set (`0067efd0`), on by one. Answers `false`.
pub fn process_use_item_at(e: &mut Engine, this: Ptr, actor: Ptr) -> bool {
    let process = this.addr();
    let actor = actor.addr();
    if current_package(e, process) != 0 {
        let package = current_package(e, process);
        if !package_slot_13c(e, package, actor) {
            add_to_procedure_index_running_slot(e, process, actor, u32::MAX);
            return false;
        }
    }
    let package = current_package(e, process);
    if e.mem.u32(package.wrapping_add(0x1c)) & 4 != 0 {
        add_to_procedure_index_running_slot(e, process, actor, 1);
    }
    false
}

/// Whether a script has something to run (its word at +0x30, or at +0x2c).
#[inline]
fn script_runs(e: &Engine, script: u32) -> bool {
    e.mem.u32(script.wrapping_add(0x30)) != 0 || e.mem.u32(script.wrapping_add(0x2c)) != 0
}

/// Runs a package's script on the actor (`Script::Run(actor, locals, 0, 1)` with the script locals
/// of the actor's extra data list).
fn run_package_script(e: &mut Engine, script: u32, actor: u32) {
    let locals = e
        .call(EXTRA_SCRIPT_LOCALS, &args![actor.wrapping_add(0x44)])
        .u32();
    e.call(SCRIPT_RUN, &args![script, actor, locals, 0u32, 1u32]);
}

/// Greets with a package's topic: `ProcessGreet(actor, topic, 0, 0, 1, 0)` (slot 0x2a4: the typed
/// [`process_greet`] when it holds `009136b0`).
fn greet_with_topic(e: &mut Engine, process: u32, actor: u32, topic: u32) {
    if slot_target(e, process, 0x2a4) == 0x0091_36b0 {
        typed_call!(
            FAMILY,
            0x0091_36b0,
            process_greet(
                e,
                Ptr::new(process),
                Ptr::new(actor),
                Ptr::new(topic),
                0,
                0,
                1,
                0
            )
        );
    } else {
        e.vcall(process, 0x2a4, &args![actor, topic, 0u32, 0u32, 1u32, 0u32]);
    }
}

// Typed from 009135a0
/// `LowProcess::ChangePackage` (Xbox PDB): with a package, its change script runs on the actor when
/// it has something to run, and its change topic is greeted with.
pub fn change_package(e: &mut Engine, this: Ptr, actor: Ptr, package: Ptr) {
    let package = package.addr();
    if package == 0 {
        return;
    }
    let actor = actor.addr();
    let script = e.mem.u32(package.wrapping_add(0x70));
    if script != 0 && script_runs(e, script) {
        run_package_script(e, script, actor);
    }
    let topic = e.mem.u32(package.wrapping_add(0x74));
    if topic != 0 {
        greet_with_topic(e, this.addr(), actor, topic);
    }
}

// Typed from 00913510
/// `LowProcess::StartNewPackage` (Xbox PDB): with a package, its start script runs on the actor and
/// its start topic is greeted with; then, with an actor, its cached speeds are cleared
/// ([`actor_p2_speed::clear_cached_speeds`]).
pub fn start_new_package(e: &mut Engine, this: Ptr, actor: Ptr, package: Ptr) {
    let package = package.addr();
    let actor = actor.addr();
    if package != 0 {
        let script = e.mem.u32(package.wrapping_add(0x50));
        if script != 0 {
            run_package_script(e, script, actor);
        }
        let topic = e.mem.u32(package.wrapping_add(0x54));
        if topic != 0 {
            greet_with_topic(e, this.addr(), actor, topic);
        }
    }
    if actor != 0 {
        typed_call!(
            FAMILY,
            0x0088_4f80,
            actor_p2_speed::clear_cached_speeds(e, Ptr::new(actor))
        );
    }
}

// Typed from 009122e0
/// `LowProcess::ProcessPatrolInit` (Xbox PDB): the patrol data is set up for the actor and the
/// current package (`PatrolActorPackageData::Init`); when that fails the running procedure index
/// becomes -1 (slot 0x284) and the answer is `false`, otherwise
/// `ProcessPatrolStartTravelToNextRef` runs and the answer is `true`.
pub fn process_patrol_init(e: &mut Engine, this: Ptr, actor: Ptr, data: Ptr) -> bool {
    let process = this.addr();
    let package = current_package(e, process);
    if !e
        .call(PATROL_DATA_INIT, &args![data, actor, package])
        .bool()
    {
        set_procedure_index_running(e, process, u32::MAX);
        return false;
    }
    typed_call!(
        FAMILY,
        0x0091_2340,
        process_patrol_start_travel_to_next_ref(e, this, actor, data)
    );
    true
}

/// Hands the patrol's current reference to the actor's extra data list as its package target.
fn set_patrol_extra_target(e: &mut Engine, data: u32, actor: u32) {
    let reference = e.call(PATROL_CURRENT_REFERENCE, &args![data]).u32();
    e.call(
        EXTRA_SET_PACKAGE_TARGET,
        &args![actor.wrapping_add(0x44), reference],
    );
}

// Typed from 009079f0
/// `LowProcess::UpdatePackageTargetForCombat` (engine map): only for a patrol package with package
/// data on the actor: unstarted data (its word at +4 0) is set up (`Init`, then +4 is 1), started
/// data moves to its next reference; on success the current reference becomes the actor's package
/// target and the answer is `true`.
pub fn update_package_target_for_combat(
    e: &mut Engine,
    _this: Ptr,
    actor: u32,
    package: u32,
) -> bool {
    if procedure(e, package) != PATROL {
        return false;
    }
    let data = typed_call!(
        dispatch::FAMILY,
        0x0042_12b0,
        dispatch::extra::actor_package_data(e, Ptr::new(actor.wrapping_add(0x44)))
    );
    if data == 0 {
        return false;
    }
    if e.mem.u32(data.wrapping_add(4)) == 0 {
        if !e
            .call(PATROL_DATA_INIT, &args![data, actor, package])
            .bool()
        {
            return false;
        }
        e.mem.set_u32(data.wrapping_add(4), 1);
    } else if !e.call(PATROL_SET_NEXT_REFERENCE, &args![data, 1u32]).bool() {
        return false;
    }
    set_patrol_extra_target(e, data, actor);
    true
}

/// Whether the door callbacks go on: an actor in the fight (its slot 0x22c with 0 false) and a
/// reference whose base form is a door.
fn door_and_actor(e: &mut Engine, door: u32, actor: u32) -> bool {
    if actor == 0 || e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return false;
    }
    if door == 0 {
        return false;
    }
    let form = e.mem.u32(door.wrapping_add(0x20));
    e.mem.u8(form.wrapping_add(4)) == DOOR_FORM_TYPE
}

// Typed from 0090d570
/// The door unlock callback (`cdecl`, door and actor; answers `false`): an owner (`IsAnOwner`,
/// with whether the door has teleport data) unlocks a locked door and makes its teleport's cells
/// public.
pub fn unlock_door(e: &mut Engine, door: Ptr, actor: Ptr) -> bool {
    let (door, actor) = (door.addr(), actor.addr());
    if !door_and_actor(e, door, actor) {
        return false;
    }
    let teleport = e.call(TELEPORT_DATA, &args![door]).u32();
    if e.call(IS_AN_OWNER, &args![door, actor, u32::from(teleport != 0)])
        .bool()
        && e.call(GET_LOCK, &args![door]).u32() != 0
    {
        e.call(UNLOCK, &args![door]);
        if teleport != 0 {
            e.call(SET_CONNECTED_CELLS_PUBLIC, &args![teleport, door, 1u32]);
        }
    }
    false
}

// Typed from 0090d480
/// The door lock callback (`cdecl`, door and actor; answers `false`): the owner test's flag is set
/// for a door with teleport data that leads to a world space, or whose actor has no parent cell or
/// one that is not an interior; an owner locks a door that has a lock and makes its teleport's cells
/// private (the teleport data asked again).
pub fn lock_door(e: &mut Engine, door: Ptr, actor: Ptr) -> bool {
    let (door, actor) = (door.addr(), actor.addr());
    if !door_and_actor(e, door, actor) {
        return false;
    }
    let teleport = e.call(TELEPORT_DATA, &args![door]).u32();
    let flag = teleport != 0
        && (e.call(TELEPORT_WORLD_SPACE, &args![teleport]).u32() != 0 || {
            let cell = e.mem.u32(actor.wrapping_add(0x40));
            cell == 0 || e.mem.u8(cell.wrapping_add(0x24)) & 1 == 0
        });
    if e.call(IS_AN_OWNER, &args![door, actor, u32::from(flag)])
        .bool()
        && e.call(GET_LOCK, &args![door]).u32() != 0
    {
        e.call(LOCK, &args![door]);
        let teleport = e.call(TELEPORT_DATA, &args![door]).u32();
        if teleport != 0 {
            e.call(SET_CONNECTED_CELLS_PUBLIC, &args![teleport, door, 0u32]);
        }
    }
    false
}

// Typed from 00912150
/// `LowProcess::ProcessMovementBlocked` (engine map): the hours since the package started (the
/// calendar's hour less the embedded package's start hour, its float at +0x10: one difference
/// stored as a float), made positive (`00408840`); from the limit (the double at `0101ffa0`) on, the
/// running procedure moves on (slot 0x288 with 1) and the package is marked created; below it (or
/// unordered) the actor stops moving.
pub fn process_movement_blocked(e: &mut Engine, this: Ptr, actor: u32) {
    let process = this.addr();
    let start = loaded(e.mem.u32(process.wrapping_add(4 + 0x10)));
    let elapsed = to_float(f64::from(f32::from_bits(calendar_hour(e))) - start);
    let elapsed = typed_call!(
        pathing::FAMILY,
        0x0040_8840,
        pathing::point::abs(e, elapsed)
    );
    let limit = e.mem.f64(BLOCKED_TIME_LIMIT);
    if f64::from(elapsed) >= limit {
        add_to_procedure_index_running_slot(e, process, actor, 1);
        let package = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, process.wrapping_add(4))
        );
        typed_call!(
            forms::FAMILY,
            0x0067_4d70,
            forms::package::set_is_created(e, package, 1)
        );
    } else {
        typed_call!(
            FAMILY,
            0x008b_3ab0,
            actor_pathing::stop_moving(e, Ptr::new(actor))
        );
    }
}

// Typed from 00909d00
/// `LowProcess::ProcessFleeNonCombat` (Xbox PDB): for the running package (slot 0x27c), the target
/// is set when there is none (slot 0x8c) and the location (slot 0x90 with 0). With a target, the
/// distance to it is measured (`GetDistanceFromReference`) and nothing else happens; without one
/// the package's slot 0x13c runs. The exe compares that distance with the flee distance (the
/// package target's integer at +8 as a float) and returns early when the target is farther, but
/// both ways end there with a target (the slot 0x13c call needs none), so the flee distance is not
/// worked out.
pub fn process_flee_non_combat(e: &mut Engine, this: Ptr, actor: Ptr) {
    let process = this.addr();
    let actor = actor.addr();
    let package = running_package(e, process);
    if e.mem.u32(process.wrapping_add(TARGET)) == 0 {
        set_target_for_package_slot(e, process, actor);
    }
    set_location_for_package_slot(e, process, actor);
    let target = e.mem.u32(process.wrapping_add(TARGET));
    if target != 0 {
        e.call(REFERENCE_DISTANCE, &args![actor, target, 0u32, 0u32]);
    } else {
        package_slot_13c(e, package, actor);
    }
}

/// The embedded package's procedure index (its word at +0xc: the process's word at +0x10).
const PROCEDURE_INDEX: u32 = 4 + 0xc;
/// The embedded package's instance data (its word at +4: the process's word at +8, `008d0430`).
const INSTANCE_DATA: u32 = 4 + 4;
/// The hour last processed (a float; `007df1f0` reads it, `00693d50` stores it).
const HOUR_LAST_PROCESSED: u32 = 0x20;
/// `pItemBeingUsed`, the combat delay timer (two words; its float at +4 the one `00910b10`
/// clears), `iNumberItemsActivate`, `pAcquireObject`, `pSavedAcquireObject` and the death time.
const ITEM_BEING_USED: u32 = 0x34;
const COMBAT_DELAY_TIMER: u32 = 0x38;
const NUMBER_ITEMS_ACTIVATE: u32 = 0x58;
const OBJECT_LIST: u32 = 0x5c;
const ACQUIRE_OBJECT: u32 = 0x64;
const SAVED_ACQUIRE_OBJECT: u32 = 0x68;
const GENERIC_LOCATIONS_LIST: u32 = 0x6c;
const DEATH_TIME: u32 = 0xa8;
/// An actor's (a reference's) dialogue speaker (+0x70), extra data list (+0x44), parent cell
/// (+0x40, `008d6f30`), base form (+0x20, `007af430`) and start location (+0x24, `00430830`; its
/// float at +8 the angle).
const SPEAKER: u32 = 0x70;
const EXTRA_LIST: u32 = 0x44;
const PARENT_CELL: u32 = 0x40;
const BASE_FORM: u32 = 0x20;
const START_LOCATION: u32 = 0x24;
/// A topic's flag that it has dialogue to run (its flags word at +8, `00508d70`).
const TOPIC_HAS_DIALOGUE: u32 = 0x2000;
/// A package's done script and topic (+0x60 and +0x64: `00903e20`, `00903e00`).
const DONE_SCRIPT: u32 = 0x60;
const DONE_TOPIC: u32 = 0x64;
/// The patrol's base form type and form whose references give the travel an angle.
const ANGLED_FORM_TYPE: u8 = 0x30;
const ANGLED_FORM: u32 = 0x011c_a248;
/// The player character and `TES` (globals).
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
/// The doubles `0.0`, 3600.0 (seconds in an hour) and the patrol's near limit.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const SECONDS_PER_HOUR: u32 = 0x0101_2640;
const PATROL_NEAR: u32 = 0x0101_6978;
/// `__RTDynamicCast`'s type descriptors of `MobileObject` and `Actor`.
const MOBILE_OBJECT_TYPE: u32 = 0x0118_4920;
const ACTOR_TYPE: u32 = 0x0118_46d4;
/// The pathing request a patrol's travel builds on the stack (its size as the translation keeps
/// it).
const PATHING_REQUEST_SIZE: u32 = 0xb4;

/// More callees called by address (not typed yet).
const CREATE_DIALOGUE_ITEM: u32 = 0x0061_b320;
const DIALOGUE_RUN_RESULT: u32 = 0x0083_c850;
const SET_SAY_TO_TOPIC: u32 = 0x0057_ad20;
const SET_SAY_TO_TOPIC_INFO: u32 = 0x0057_ace0;
const SET_ACTION_FLAG: u32 = 0x005a_c750;
const REFERENCE_WORLD_SPACE: u32 = 0x0057_5d70;
const COMBAT_UPDATE_PACKAGE_DATA: u32 = 0x0098_0ae0;
const DELETE_EMPTY_DESTRUCTOR: u32 = 0x007b_3fa0;
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;
const EXTRA_PATROL_WAIT: u32 = 0x0041_fe90;
const POINT_SUBTRACT: u32 = 0x0045_78c0;
const PATROL_TRAVEL_TIME: u32 = 0x006e_25d0;
const PACKAGE_COUNT_FOR: u32 = 0x0067_6280;
const PATHING_REQUEST_CONSTRUCT: u32 = 0x006e_2420;
const PATHING_REQUEST_DESTRUCT: u32 = 0x006e_2620;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const MODIFIER_LIST_COPY: u32 = 0x0093_7160;

/// A package target's reference (`PackageTarget::GetTargReference`, `00680020`): its word at +4
/// when its kind byte (+0, `00519b00`) is 0, else none.
#[inline]
fn target_reference(e: &Engine, target: u32) -> u32 {
    if e.mem.u8(target) == 0 {
        e.mem.u32(target.wrapping_add(4))
    } else {
        0
    }
}

/// The process's slot 0x23c (`GetCurrentProcedureIndex`): the embedded package's index in place
/// when the slot holds `008d03e0`.
fn current_procedure_index(e: &mut Engine, process: u32) -> u32 {
    if slot_target(e, process, 0x23c) == 0x008d_03e0 {
        e.mem.u32(process.wrapping_add(PROCEDURE_INDEX))
    } else {
        e.vcall(process, 0x23c, &[]).u32()
    }
}

/// The process's slot 0x238 (`SetCurrentProcedureIndex`): the store in place when the slot holds
/// `008d03c0`.
fn set_current_procedure_index(e: &mut Engine, process: u32, index: u32) {
    if slot_target(e, process, 0x238) == 0x008d_03c0 {
        e.mem.set_u32(process.wrapping_add(PROCEDURE_INDEX), index);
    } else {
        e.vcall(process, 0x238, &args![index]);
    }
}

/// The process's slot 0x240 (`AddToCurrentProcedureIndex`): the sum in place when the slot holds
/// `008d0400`.
fn add_to_current_procedure_index(e: &mut Engine, process: u32, delta: u32) {
    if slot_target(e, process, 0x240) == 0x008d_0400 {
        let at = process.wrapping_add(PROCEDURE_INDEX);
        let index = e.mem.u32(at).wrapping_add(delta);
        e.mem.set_u32(at, index);
    } else {
        e.vcall(process, 0x240, &args![delta]);
    }
}

/// The process's slot 0x288 ([`add_to_procedure_index_running`] on the low processes).
pub(super) fn add_to_procedure_index_running_slot(
    e: &mut Engine,
    process: u32,
    actor: u32,
    delta: u32,
) {
    if slot_target(e, process, 0x288) == 0x0091_19b0 {
        typed_call!(
            FAMILY,
            0x0091_19b0,
            add_to_procedure_index_running(e, Ptr::new(process), Ptr::new(actor), delta)
        );
    } else {
        e.vcall(process, 0x288, &args![actor, delta]);
    }
}

/// The process's slot 0x5a0 ([`package_done`] on all but `HighProcess`).
pub(super) fn package_done_slot(e: &mut Engine, process: u32, actor: u32, package: u32) {
    if slot_target(e, process, 0x5a0) == 0x0091_3630 {
        typed_call!(
            FAMILY,
            0x0091_3630,
            package_done(e, Ptr::new(process), Ptr::new(actor), Ptr::new(package))
        );
    } else {
        e.vcall(process, 0x5a0, &args![actor, package]);
    }
}

// Typed from 0090a070
/// `LowProcess::ResetTarget` (Xbox PDB): the current package's target's reference becomes the
/// target (slot 0x12c), unless there is no package, target or reference, the reference has the
/// form flag 0x20 (`00440d80`) or it is `pTarget` already. The exe asks for the current package
/// (slot 0x22c) before each step; so does this.
pub fn reset_target(e: &mut Engine, this: Ptr) {
    let process = this.addr();
    if current_package(e, process) == 0 {
        return;
    }
    let package = current_package(e, process);
    if e.mem.u32(package.wrapping_add(0x30)) == 0 {
        return;
    }
    let package = current_package(e, process);
    let target = e.mem.u32(package.wrapping_add(0x30));
    if target_reference(e, target) == 0 {
        return;
    }
    let package = current_package(e, process);
    let target = e.mem.u32(package.wrapping_add(0x30));
    let reference = target_reference(e, target);
    if e.mem.u32(reference.wrapping_add(8)) & 0x20 != 0
        || reference == e.mem.u32(process.wrapping_add(TARGET))
    {
        return;
    }
    set_target_slot(e, process, reference);
}

// Typed from 00913630
/// `LowProcess::PackageDone` (Xbox PDB): with a package, its done script runs on the actor and its
/// done topic is greeted with.
pub fn package_done(e: &mut Engine, this: Ptr, actor: Ptr, package: Ptr) {
    let package = package.addr();
    if package == 0 {
        return;
    }
    let actor = actor.addr();
    let script = e.mem.u32(package.wrapping_add(DONE_SCRIPT));
    if script != 0 {
        run_package_script(e, script, actor);
    }
    let topic = e.mem.u32(package.wrapping_add(DONE_TOPIC));
    if topic != 0 {
        greet_with_topic(e, this.addr(), actor, topic);
    }
}

// Typed from 009136b0
/// `LowProcess::ProcessGreet` (Xbox PDB; six words, the third to fifth unread): the actor's
/// speaker (+0x70) is taken and cleared (the exe reads it again when it was 0: 0 again); for a
/// topic with dialogue (its flag 0x2000) a dialogue item is made (`CreateDialogueItem(actor,
/// speaker, 0, 0, 1)`), set to its first response (`0083c7b0`: its iterator at +8 is the list at
/// +0) and, when there is a current response (the iterator's item), its result runs; with
/// `say_to`, the actor says the topic (`SetSayToTopic`, `SetSayToTopicInfo` with the item's info
/// at +0xc, `SayToCallBack` with the actor's word at +0xc and 1, the actor's slot 0x140). The
/// current package the exe asks for first (slot 0x22c) is unread, but asked as the exe asks.
#[allow(clippy::too_many_arguments)]
pub fn process_greet(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    topic: Ptr,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    say_to: u8,
) {
    let process = this.addr();
    current_package(e, process);
    let actor = actor.addr();
    let topic = topic.addr();
    let speaker_at = actor.wrapping_add(SPEAKER);
    let speaker = e.mem.u32(speaker_at);
    e.mem.set_u32(speaker_at, 0);
    if e.mem.u32(topic.wrapping_add(8)) & TOPIC_HAS_DIALOGUE == 0 {
        return;
    }
    let item = e
        .call(
            CREATE_DIALOGUE_ITEM,
            &args![topic, actor, speaker, 0u32, 0u32, 1u32],
        )
        .u32();
    if item == 0 {
        return;
    }
    e.mem.set_u32(item.wrapping_add(8), item);
    if e.mem.u32(item) == 0 {
        return;
    }
    e.call(DIALOGUE_RUN_RESULT, &args![item, 0u32]);
    if say_to == 0 {
        return;
    }
    e.call(SET_SAY_TO_TOPIC, &args![actor, topic]);
    let info = e.mem.u32(item.wrapping_add(0xc));
    e.call(SET_SAY_TO_TOPIC_INFO, &args![actor, info]);
    let object = e.mem.u32(actor.wrapping_add(0xc));
    typed_call!(
        FAMILY,
        0x0093_6a20,
        mobile_object_dialogue::say_to_call_back(e, object, 1u8)
    );
    e.vcall(actor, 0x140, &[]);
}

// Typed from 009119b0
/// `LowProcess::AddToProcedureIndexRunning` (Xbox PDB): the current procedure index moves by
/// `delta` (slot 0x240), not below 0 (slot 0x238). With a current package it stays below the
/// count of its type's procedures (`Procedure::GetProcedureCount`); at the done procedure (0x36),
/// unless the package is done once (slot 0x5a4), the script action flag 0x400 is set for the
/// package on the actor's extra data (`Script::SetActionFlag`), `PackageDone` runs (slot 0x5a0)
/// and the package is marked done once (slot 0x5a8).
pub fn add_to_procedure_index_running(e: &mut Engine, this: Ptr, actor: Ptr, delta: u32) {
    let process = this.addr();
    let actor = actor.addr();
    let package = current_package(e, process);
    add_to_current_procedure_index(e, process, delta);
    if (current_procedure_index(e, process) as i32) < 0 {
        set_current_procedure_index(e, process, 0);
    }
    if package == 0 {
        return;
    }
    let count = procedure_count(e, package);
    if current_procedure_index(e, process) as i32 >= count {
        set_current_procedure_index(e, process, count.wrapping_sub(1) as u32);
    }
    let index = current_procedure_index(e, process);
    if listed_procedure(e, package_kind(e, package), index) != PROCEDURE_DONE
        || process_flag(e, process, 0x5a4, 0x008d_8000, 0x20)
    {
        return;
    }
    e.call(
        SET_ACTION_FLAG,
        &args![package, actor.wrapping_add(EXTRA_LIST), 0x400u32],
    );
    package_done_slot(e, process, actor, package);
    set_slot_flag(e, process, 0x5a8, 0x008d_8020, 0x20, 1);
}

// Typed from 00907700
/// `LowProcess::SetCurrentPackageFromSchedule` (Xbox PDB): `false` when the actor's package
/// (`Actor::GetPackage`) is the current one already. Otherwise it becomes current (slot 0x230),
/// the new package is set up (slot 0x244), the actor stops looking at its target
/// (`ClearLookAtTarget`) and, for a current package without a location or with one of type 2,
/// the actor's package start location is set (`SetPackageStartLocation` with its world space,
/// parent cell, location (slot 0x1f4) and start angle); the actor's combat controller (slot
/// 0x428) takes the package and `CheckAndStartCombatControllerForPackage(actor, package, 0)`
/// runs (slot 0xb0). Answers `true`.
pub fn set_current_package_from_schedule(e: &mut Engine, this: Ptr, actor: Ptr) -> bool {
    let process = this.addr();
    let actor = actor.addr();
    let package = typed_call!(
        FAMILY,
        0x0088_1450,
        actor_core_packages::package(e, Ptr::new(actor))
    );
    if package == current_package(e, process) {
        return false;
    }
    if slot_target(e, process, 0x230) == 0x008d_08b0 {
        typed_call!(
            FAMILY,
            0x008d_08b0,
            base_process::set_current_package(e, this, package, actor)
        );
    } else {
        e.vcall(process, 0x230, &args![package, actor]);
    }
    if slot_target(e, process, 0x244) != 0x0048_3710 {
        e.vcall(process, 0x244, &[]);
    }
    typed_call!(
        FAMILY,
        0x008b_3d30,
        actor_pathing::clear_look_at_target(e, Ptr::new(actor))
    );
    if current_package(e, process) != 0 {
        let current = current_package(e, process);
        let starts = e.mem.u32(current.wrapping_add(0x2c)) == 0 || {
            let current = current_package(e, process);
            let location = e.mem.u32(current.wrapping_add(0x2c));
            e.mem.i8(location) == 2
        };
        if starts {
            let angle = x87_quiet_bits(e.mem.u32(actor.wrapping_add(START_LOCATION + 8)));
            let location = e.vcall(actor, 0x1f4, &[]).u32();
            let cell = e.mem.u32(actor.wrapping_add(PARENT_CELL));
            let world_space = e.call(REFERENCE_WORLD_SPACE, &args![actor]).u32();
            typed_call!(
                cell_refs::FAMILY,
                0x0056_ae10,
                cell_refs::refr_members::set_package_start_location(
                    e,
                    actor,
                    world_space,
                    cell,
                    location,
                    f32::from_bits(angle)
                )
            );
        }
    }
    let controller = ai_queries::queries::actor_slot_428(e, actor);
    if controller != 0 {
        e.call(COMBAT_UPDATE_PACKAGE_DATA, &args![controller, package]);
    }
    if slot_target(e, process, 0xb0) == 0x0090_7840 {
        typed_call!(
            FAMILY,
            0x0090_7840,
            check_and_start_combat_controller_for_package(
                e,
                this,
                Ptr::new(actor),
                Ptr::new(package),
                0
            )
        );
    } else {
        e.vcall(process, 0xb0, &args![actor, package, 0u32]);
    }
    true
}

/// Deletes an object of the acquire lists (`007b3fa0` with 1), when there is one.
fn delete_object(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(DELETE_EMPTY_DESTRUCTOR, &args![object, 1u32]);
    }
}

// Typed from 00910b30
/// `LowProcess::ClearCurrentDataforProcess` (Xbox PDB; the word unread): the action complete
/// flag (slot 0x118), the flag 0x40 ([`set_flag_40`]) and the target activated flag (slot 0x4ec)
/// are cleared, the target (slot 0x12c with 0) and `pGenericLocation` too. The acquire object is
/// deleted and cleared; the saved one is taken off `ObjectList` (`00905330` with the field's
/// address), deleted and cleared. Every item left on `ObjectList` is deleted and taken off
/// (through a stack word holding it), and `GenericLocationsList` is emptied (`00470470`).
pub fn clear_current_data_for_process(e: &mut Engine, this: Ptr, _unused: u32) {
    let process = this.addr();
    set_slot_flag(e, process, 0x118, 0x008d_7de0, 2, 0);
    typed_call!(FAMILY, 0x0090_ac20, set_flag_40(e, this, 0));
    set_slot_flag(e, process, 0x4ec, 0x008d_7fe0, 1, 0);
    set_target_slot(e, process, 0);
    e.mem.set_u32(process.wrapping_add(GENERIC_LOCATION), 0);
    let acquire_at = process.wrapping_add(ACQUIRE_OBJECT);
    let acquire = e.mem.u32(acquire_at);
    if acquire != 0 {
        delete_object(e, acquire);
        e.mem.set_u32(acquire_at, 0);
    }
    let list = process.wrapping_add(OBJECT_LIST);
    let saved_at = process.wrapping_add(SAVED_ACQUIRE_OBJECT);
    if e.mem.u32(saved_at) != 0 {
        e.call(LIST_REMOVE_ITEM, &args![list, saved_at]);
        let saved = e.mem.u32(saved_at);
        delete_object(e, saved);
        e.mem.set_u32(saved_at, 0);
    }
    // `008256d0`: the list is empty when its words at +4 and +0 are both 0.
    while e.mem.u32(list.wrapping_add(4)) != 0 || e.mem.u32(list) != 0 {
        let item = e.mem.u32(list);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            delete_object(e, item);
            e.call(LIST_REMOVE_ITEM, &args![list, slot]);
        });
    }
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(process.wrapping_add(GENERIC_LOCATIONS_LIST)))
    );
}

// Typed from 009121e0
/// `LowProcess::ProcessPatrol` (Xbox PDB): without running instance data (the embedded package's
/// word at +4) the running procedure index becomes -1 (slot 0x284); an actor whose slot 0x214
/// answers non-zero runs its slot 0x418 instead. Otherwise the time since the last update
/// (`GetTimeDelta`, stored as a float) is spent while it is above 0.0, by the patrol data's state
/// (+4): 0 `ProcessPatrolInit` (on failure the time becomes 0.0), 1 the travel step `009125b0`, 2
/// [`process_patrol_at_ref`] (each answers the time left), any other 0.0.
pub fn process_patrol(e: &mut Engine, this: Ptr, actor: Ptr) {
    let process = this.addr();
    let data = e.mem.u32(process.wrapping_add(INSTANCE_DATA));
    if data == 0 {
        set_procedure_index_running(e, process, u32::MAX);
        return;
    }
    let actor_word = actor.addr();
    if e.vcall(actor_word, 0x214, &[]).u32() != 0 {
        e.vcall(actor_word, 0x418, &[]);
        return;
    }
    let mut time = typed_call!(
        FAMILY,
        0x0090_7260,
        get_time_delta(e, Ptr::new(process), actor_word)
    );
    let zero = e.mem.f64(ZERO_DOUBLE);
    let data_ptr = Ptr::new(data);
    while f64::from(time) > zero {
        time = match e.mem.u32(data.wrapping_add(4)) {
            0 => {
                if typed_call!(
                    FAMILY,
                    0x0091_22e0,
                    process_patrol_init(e, this, actor, data_ptr)
                ) {
                    time
                } else {
                    0.0
                }
            }
            1 => typed_call!(
                FAMILY,
                0x0091_25b0,
                patrol_travel_step(e, this, actor, data_ptr, time)
            ),
            2 => typed_call!(
                FAMILY,
                0x0091_2990,
                process_patrol_at_ref(e, this, actor, data_ptr, time)
            ),
            _ => 0.0,
        };
    }
}

// Typed from 00912990
/// `LowProcess::ProcessPatrolAtRef` (Xbox PDB): waiting at the patrol's current reference; without
/// one the running procedure index becomes -1 (slot 0x284) and the answer is 0.0. The wait is the
/// float of the reference's patrol extra (`0041fe90`, its float through `006a7f50`; 0.0 without
/// it) less the time waited already (the data's float at +8), at least 0.0 (`00404010`); the time
/// left is `time` less that (each difference one float operation, the exe's on either thread).
/// With time left the patrol moves to its next reference (`SetNextReferenceForPatrol(1)`; on
/// failure the running procedure moves on, slot 0x288 with 1, and the answer is 0.0): the time
/// left becomes 0.0 when that is the same reference or one nearer than the limit (the squared
/// length of the difference of their locations, slot 0x1f4, on a stack copy of the next one's),
/// and the travel to it starts ([`process_patrol_start_travel_to_next_ref`]). Without time left
/// the whole `time` is added to the time waited. Answers the time left.
pub fn process_patrol_at_ref(e: &mut Engine, this: Ptr, actor: Ptr, data: Ptr, time: f32) -> f32 {
    let process = this.addr();
    let data_word = data.addr();
    let reference = e.call(PATROL_CURRENT_REFERENCE, &args![data_word]).u32();
    if reference == 0 {
        set_procedure_index_running(e, process, u32::MAX);
        return 0.0;
    }
    let extra = reference.wrapping_add(EXTRA_LIST);
    let mut wait = 0.0;
    if e.call(EXTRA_PATROL_WAIT, &args![extra]).u32() != 0 {
        let object = e.call(EXTRA_PATROL_WAIT, &args![extra]).u32();
        wait = to_float(typed_call!(
            pathing::FAMILY,
            0x006a_7f50,
            pathing::search::first_float(e, Ptr::new(object))
        ));
    }
    let waited_at = data_word.wrapping_add(8);
    let remaining = to_float(f64::from(wait) - loaded(e.mem.u32(waited_at)));
    let wait = typed_call!(
        draw_f::FAMILY,
        0x0040_4010,
        draw_f::helpers::float_max(e, 0.0, remaining)
    );
    let mut left = to_float(loaded(time.to_bits()) - f64::from(wait));
    if f64::from(left) > e.mem.f64(ZERO_DOUBLE) {
        if !e
            .call(PATROL_SET_NEXT_REFERENCE, &args![data_word, 1u32])
            .bool()
        {
            add_to_procedure_index_running_slot(e, process, actor.addr(), 1);
            return 0.0;
        }
        if e.call(PATROL_CURRENT_REFERENCE, &args![data_word]).u32() == reference {
            left = 0.0;
        } else {
            let next = e.call(PATROL_CURRENT_REFERENCE, &args![data_word]).u32();
            let position = e.vcall(next, 0x1f4, &[]).u32();
            let near = e.with_stack(12, |e, point| {
                let point = point.addr();
                for offset in [0, 4, 8] {
                    let word = e.mem.u32(position.wrapping_add(offset));
                    e.mem.set_u32(point.wrapping_add(offset), word);
                }
                let other = e.vcall(reference, 0x1f4, &[]).u32();
                e.call(POINT_SUBTRACT, &args![point, other]);
                let squared = typed_call!(
                    pathing::FAMILY,
                    0x004a_7290,
                    pathing::point::length_squared(e, Ptr::new(point))
                );
                f64::from(squared) < e.mem.f64(PATROL_NEAR)
            });
            if near {
                left = 0.0;
            }
        }
        typed_call!(
            FAMILY,
            0x0091_2340,
            process_patrol_start_travel_to_next_ref(e, this, actor, data)
        );
    } else {
        let waited = to_float(loaded(e.mem.u32(waited_at)) + loaded(time.to_bits()));
        e.mem.set_u32(waited_at, waited.to_bits());
    }
    left
}

/// Whether neither cell (when set) is loaded (`TES::IsCellLoaded` with 0 for each).
fn cells_unloaded(e: &mut Engine, first: u32, second: u32) -> bool {
    for cell in [first, second] {
        if cell != 0 {
            let tes = e.mem.u32(TES);
            if typed_call!(
                cell_refs::FAMILY,
                0x0045_11e0,
                cell_refs::attach::is_cell_loaded(e, tes, cell, 0)
            ) {
                return false;
            }
        }
    }
    true
}

// Typed from 00912340
/// `LowProcess::ProcessPatrolStartTravelToNextRef` (Xbox PDB): without a current patrol reference
/// the running procedure index becomes -1 (slot 0x284). Otherwise the reference becomes the target
/// (slot 0x12c) and, unless the player sleeps or rests or (with the actor's slot 0x1d0 answering
/// 0) neither the actor's nor the reference's parent cell is loaded, the actor gets a pathing
/// request to it: a stack `PathingRequest` whose time is the larger of `006e25d0`'s and, with a
/// running package (slot 0x27c), the package's count for the actor (`00676280`, as a float);
/// `BuildRequest(request, location (slot 0x1f4), cell, world space, time, 0)`, its byte at +0x9c
/// cleared (`008e7c50`, in place), the reference's start angle and its flag (`008e7c20`, in place)
/// when its base form is of type 0x30 or the form at `011ca248`, `SetPathfindingGoal`, the request's
/// destructor. Then the patrol data's state (+4) is 1 (also when the travel is skipped). The exe's
/// exception frame only destroys the request on unwinding.
pub fn process_patrol_start_travel_to_next_ref(e: &mut Engine, this: Ptr, actor: Ptr, data: Ptr) {
    let process = this.addr();
    let actor = actor.addr();
    let data = data.addr();
    let reference = e.call(PATROL_CURRENT_REFERENCE, &args![data]).u32();
    if reference == 0 {
        set_procedure_index_running(e, process, u32::MAX);
        return;
    }
    set_target_slot(e, process, reference);
    let player = e.mem.u32(PLAYER);
    let skip = movement::sleeping(e, player)
        || (e.vcall(actor, 0x1d0, &[]).u32() == 0 && {
            let actor_cell = e.mem.u32(actor.wrapping_add(PARENT_CELL));
            let reference_cell = e.mem.u32(reference.wrapping_add(PARENT_CELL));
            cells_unloaded(e, actor_cell, reference_cell)
        });
    if !skip {
        let mut time = to_float(e.call(PATROL_TRAVEL_TIME, &[]).f64());
        let package = running_package(e, process);
        if package != 0 {
            let count = e.call(PACKAGE_COUNT_FOR, &args![package, actor]).u32();
            let count = to_float(f64::from(count));
            time = typed_call!(
                draw_f::FAMILY,
                0x0040_4010,
                draw_f::helpers::float_max(e, time, count)
            );
        }
        e.with_stack(PATHING_REQUEST_SIZE, |e, request| {
            let request = request.addr();
            e.call(PATHING_REQUEST_CONSTRUCT, &args![request]);
            let world_space = e.call(REFERENCE_WORLD_SPACE, &args![reference]).u32();
            let cell = e.mem.u32(reference.wrapping_add(PARENT_CELL));
            let location = e.vcall(reference, 0x1f4, &[]).u32();
            typed_call!(
                FAMILY,
                0x008b_3880,
                actor_pathing::build_request(
                    e,
                    Ptr::new(actor),
                    request,
                    location,
                    cell,
                    world_space,
                    word_as(time.to_bits()),
                    0u32
                )
            );
            // `008e7c50` with 0: the request's byte at +0x9c.
            e.mem.set_u8(request.wrapping_add(0x9c), 0);
            let base_form = e.mem.u32(reference.wrapping_add(BASE_FORM));
            if e.mem.u8(base_form.wrapping_add(4)) == ANGLED_FORM_TYPE
                || base_form == e.mem.u32(ANGLED_FORM)
            {
                let at = reference.wrapping_add(START_LOCATION + 8);
                let angle = x87_quiet_bits(e.mem.u32(at));
                // `008e7c20`: the request's angle (+0x8c, through the x87 stack again) and
                // its flag (+0x99).
                e.mem.set_u32(request.wrapping_add(0x8c), angle);
                e.mem.set_u8(request.wrapping_add(0x99), 1);
            }
            typed_call!(
                FAMILY,
                0x008b_3630,
                actor_pathing::set_pathfinding_goal(e, Ptr::new(actor), request)
            );
            e.call(PATHING_REQUEST_DESTRUCT, &args![request]);
        });
    }
    e.mem.set_u32(data.wrapping_add(4), 1);
}

// Typed from 0090c360
/// `LowProcess::Update` of a time (Xbox PDB `Update_ov2`): for an actor that is one
/// (`__RTDynamicCast` from `MobileObject` to `Actor`), the missed packages are updated (slot 0x14
/// with the actor and 1) when `time` is above an hour's seconds (not when equal, below or NaN),
/// then the actor's slot 0x25c runs with 0.0.
pub fn update_buffer(e: &mut Engine, this: Ptr, actor: Ptr, time: f32) {
    let actor = actor.addr();
    if actor == 0 {
        return;
    }
    let cast = e
        .call(
            DYNAMIC_CAST,
            &args![actor, 0u32, MOBILE_OBJECT_TYPE, ACTOR_TYPE, 0u32],
        )
        .u32();
    if cast == 0 {
        return;
    }
    if f64::from(time) > e.mem.f64(SECONDS_PER_HOUR) {
        e.vcall(this.addr(), 0x14, &args![actor, 1u32]);
    }
    e.vcall(cast, 0x25c, &args![0u32]);
}

// Typed from 00907510
/// The `LowProcess` level of `BaseProcess::Copy` (`008d0660` calls it; no map name): `source`'s
/// low-process state moves into `this`: the hour last processed (a float load and store, which
/// quiets a signalling NaN), the embedded package (`ActorPackage::MoveTo`), the flags byte, the
/// acquire object (moved: the source's cleared), the combat delay timer's two words, the item
/// being used, the saved acquire object (moved when set), the date last processed, the target
/// (slot 0x12c), the items activated, the damage modifiers (`00937160`) and the three floats at
/// +0xa4, +0xa8 and +0xac (each quieted as the hour).
pub fn copy_level(e: &mut Engine, this: Ptr, source: Ptr) {
    let to = this.addr();
    let from = source.addr();
    let hour = x87_quiet_bits(e.mem.u32(from.wrapping_add(HOUR_LAST_PROCESSED)));
    e.mem.set_u32(to.wrapping_add(HOUR_LAST_PROCESSED), hour);
    typed_call!(
        FAMILY,
        0x008c_6130,
        actor_package::move_to(
            e,
            Ptr::new(from.wrapping_add(4)),
            Ptr::new(to.wrapping_add(4))
        )
    );
    let flags = e.mem.u8(from.wrapping_add(PROCESS_FLAGS));
    e.mem.set_u8(to.wrapping_add(PROCESS_FLAGS), flags);
    let acquire = e.mem.u32(from.wrapping_add(ACQUIRE_OBJECT));
    e.mem.set_u32(to.wrapping_add(ACQUIRE_OBJECT), acquire);
    e.mem.set_u32(from.wrapping_add(ACQUIRE_OBJECT), 0);
    for offset in [COMBAT_DELAY_TIMER, COMBAT_DELAY_TIMER + 4, ITEM_BEING_USED] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
    let saved = e.mem.u32(from.wrapping_add(SAVED_ACQUIRE_OBJECT));
    if saved != 0 {
        e.mem.set_u32(to.wrapping_add(SAVED_ACQUIRE_OBJECT), saved);
        e.mem.set_u32(from.wrapping_add(SAVED_ACQUIRE_OBJECT), 0);
    }
    let date = e.mem.u32(from.wrapping_add(DATE_LAST_PROCESSED));
    e.mem.set_u32(to.wrapping_add(DATE_LAST_PROCESSED), date);
    let target = e.mem.u32(from.wrapping_add(TARGET));
    set_target_slot(e, to, target);
    let activated = e.mem.u32(from.wrapping_add(NUMBER_ITEMS_ACTIVATE));
    e.mem
        .set_u32(to.wrapping_add(NUMBER_ITEMS_ACTIVATE), activated);
    e.call(
        MODIFIER_LIST_COPY,
        &args![
            to.wrapping_add(DAMAGE_MODIFIERS),
            from.wrapping_add(DAMAGE_MODIFIERS)
        ],
    );
    for offset in [ESSENTIAL_DOWN_TIMER, DEATH_TIME, TRACKED_DAMAGE] {
        let bits = x87_quiet_bits(e.mem.u32(from.wrapping_add(offset)));
        e.mem.set_u32(to.wrapping_add(offset), bits);
    }
}

// Typed from 0090e600
/// The constructor of a 0x1c-byte acquire record (`ObjectstoAcquire`; no map name): the words at
/// +0, +4, +0xc and +0x14 and the bytes at +8 and +9 cleared, +0x10 set to 0x7fffffff and +0x18 to
/// -1. Answers `this`.
pub fn objects_to_acquire_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    for offset in [0, 4, 0xc, 0x14] {
        e.mem.set_u32(at.wrapping_add(offset), 0);
    }
    e.mem.set_u8(at.wrapping_add(8), 0);
    e.mem.set_u8(at.wrapping_add(9), 0);
    e.mem.set_u32(at.wrapping_add(0x10), 0x7fff_ffff);
    e.mem.set_u32(at.wrapping_add(0x18), u32::MAX);
    this
}

// ---- Part 3: the acquire lists, the time delta, the flee, pursue, remove-worn and sandbox
// procedures, the destinations, the loads' resolves and the package's extra data ----

/// `TempObjectList` and `TempLocList`, and the `ObjectstoAcquire` record (`pObjectToAcquire`).
const TEMP_OBJECT_LIST: u32 = 0x74;
const TEMP_LOCATIONS_LIST: u32 = 0x7c;
const OBJECT_TO_ACQUIRE: u32 = 0x84;
/// The embedded package's running instance data (`008d0430`: the process's word at +8).
const RUNNING_INSTANCE_DATA: u32 = 8;
/// The package's flags (+0x1c): created (`00674d40`), and the one `00441b00` tests.
const PACKAGE_FLAGS: u32 = 0x1c;
const PACKAGE_CREATED: u32 = 0x800;
const PACKAGE_FLAG_200000: u32 = 0x0020_0000;
/// The package's type of an unequip-all package (`0041ca90`'s procedure 4) and of a pursue
/// package's own procedure (0x13).
const PROCEDURE_REMOVE_WORN_ALL: i32 = 4;
const PROCEDURE_PURSUE: i32 = 0x13;
/// `TimeScale`'s form id, the hours of a day (24.0, a double), the pursue distance (a double) and
/// the sandbox's least time (a float).
const TIME_SCALE_ID: u32 = 0x3a;
const HOURS_PER_DAY: u32 = 0x0103_56d8;
const PURSUE_DISTANCE: u32 = 0x0101_79e0;
const SANDBOX_LEAST_TIME: u32 = 0x0101_7b78;
/// The RTTI type descriptors of the casts.
const TYPE_FORM: u32 = 0x0118_3028;
const TYPE_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_REFERENCE: u32 = 0x0118_41cc;
const TYPE_NPC: u32 = 0x0118_3a1c;
const TYPE_CREATURE: u32 = 0x0118_3a00;

const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const NPC_INIT_DEFAULT_WORN: u32 = 0x0060_6540;
const CREATURE_INIT_DEFAULT_WORN: u32 = 0x005f_9e00;
const SANDBOX_START: u32 = 0x009f_3af0;
const SANDBOX_MOVE_TO_NEXT_LOCATION: u32 = 0x009f_3c10;
const REFERENCE_MOVE_TO_NEW_SPACE: u32 = 0x0057_3800;
const PACKAGE_LOCATION_WORLD_SPACE: u32 = 0x0067_5a50;
const PACKAGE_LOCATION_CELL: u32 = 0x0067_5c20;
const SET_INSTANCE_DATA: u32 = 0x006e_cd40;

/// The acquire record at `field` (`pAcquireObject` or `pSavedAcquireObject`) deleted and cleared
/// when there is one and `matches` it.
fn clear_acquire_if(e: &mut Engine, field: u32, matches: impl FnOnce(&Engine, u32) -> bool) {
    let object = e.mem.u32(field);
    if object == 0 || !matches(e, object) {
        return;
    }
    delete_object(e, object);
    e.mem.set_u32(field, 0);
}

/// Every record on `ObjectList` that `matches` taken off (`00905330` with a stack word holding it)
/// and deleted (the word as the remove leaves it); the walk starts over after each.
fn clear_objects_if(e: &mut Engine, process: u32, matches: impl Fn(&Engine, u32) -> bool) {
    let list = process.wrapping_add(OBJECT_LIST);
    let mut node = list;
    while node != 0 {
        let item = e.mem.u32(node);
        if item == 0 {
            break;
        }
        if matches(e, item) {
            let removed = e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), item);
                e.call(LIST_REMOVE_ITEM, &args![list, slot]);
                e.mem.u32(slot.addr())
            });
            delete_object(e, removed);
            node = list;
        } else {
            node = e.mem.u32(node.wrapping_add(4));
        }
    }
}

/// Every location on `GenericLocationsList` that `matches` taken off: through the node before it
/// (`00905330` on that node with a stack word holding it, then on from that node's next), or the
/// head (`0063f7b0`, the walk staying on it).
fn clear_locations_if(e: &mut Engine, process: u32, matches: impl Fn(&Engine, u32) -> bool) {
    let mut node = process.wrapping_add(GENERIC_LOCATIONS_LIST);
    let mut previous = 0u32;
    while node != 0 {
        let location = e.mem.u32(node);
        if location == 0 {
            break;
        }
        if !matches(e, location) {
            previous = node;
            node = e.mem.u32(node.wrapping_add(4));
        } else if previous != 0 {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), location);
                e.call(LIST_REMOVE_ITEM, &args![previous, slot]);
            });
            node = e.mem.u32(previous.wrapping_add(4));
        } else {
            e.call(LIST_REMOVE_HEAD, &args![node]);
        }
    }
}

/// Whether the list at `list` is empty (`008256d0` in place: its words at +4 and +0 both 0).
pub(super) fn list_empty(e: &Engine, list: u32) -> bool {
    e.mem.u32(list.wrapping_add(4)) == 0 && e.mem.u32(list) == 0
}

/// Every record on the list at `list` taken off (`00905330` with a stack word holding the head's)
/// and deleted (the word as the remove leaves it), until the list is empty (`008256d0`: both its
/// words 0).
fn delete_list_records(e: &mut Engine, list: u32) {
    while e.mem.u32(list.wrapping_add(4)) != 0 || e.mem.u32(list) != 0 {
        let item = e.mem.u32(list);
        let removed = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            e.call(LIST_REMOVE_ITEM, &args![list, slot]);
            e.mem.u32(slot.addr())
        });
        delete_object(e, removed);
    }
}

// Typed from 009070a0
/// `LowProcess`'s release of its acquire data (no map name; the destructor and `Revert_ov2` call
/// it): the acquire record deleted and cleared (the saved one cleared first when it is the same),
/// then the saved one; `ObjectList` and `TempObjectList` emptied with their records deleted,
/// `GenericLocationsList` and `TempLocList` cleared (`00470470`), `pGenericLocation` cleared, and
/// the record at +0x84 deleted (its slot 0x10 with 1) and cleared.
pub fn release_acquire_data(e: &mut Engine, this: Ptr) {
    let process = this.addr();
    let acquire_at = process.wrapping_add(ACQUIRE_OBJECT);
    let saved_at = process.wrapping_add(SAVED_ACQUIRE_OBJECT);
    let acquire = e.mem.u32(acquire_at);
    if acquire != 0 {
        if e.mem.u32(saved_at) == acquire {
            e.mem.set_u32(saved_at, 0);
        }
        delete_object(e, acquire);
        e.mem.set_u32(acquire_at, 0);
    }
    let saved = e.mem.u32(saved_at);
    if saved != 0 {
        delete_object(e, saved);
        e.mem.set_u32(saved_at, 0);
    }
    delete_list_records(e, process.wrapping_add(OBJECT_LIST));
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(process.wrapping_add(GENERIC_LOCATIONS_LIST)))
    );
    e.mem.set_u32(process.wrapping_add(GENERIC_LOCATION), 0);
    delete_list_records(e, process.wrapping_add(TEMP_OBJECT_LIST));
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(process.wrapping_add(TEMP_LOCATIONS_LIST)))
    );
    let record_at = process.wrapping_add(OBJECT_TO_ACQUIRE);
    let record = e.mem.u32(record_at);
    if record != 0 {
        e.vcall(record, 0x10, &args![1u32]);
    }
    e.mem.set_u32(record_at, 0);
}

// Typed from 0090cc10
/// `LowProcess::ClearObjectFromAcquireList` (Xbox PDB): every hold of `reference` let go: the
/// acquire and saved acquire records whose reference (their word at +0) it is deleted and cleared,
/// its records taken off `ObjectList` and deleted, `pGenericLocation` cleared when it is that, and
/// it taken off `GenericLocationsList`.
pub fn clear_object_from_acquire_list(e: &mut Engine, this: Ptr, reference: u32) {
    let process = this.addr();
    let holds = |e: &Engine, record: u32| e.mem.u32(record) == reference;
    clear_acquire_if(e, process.wrapping_add(ACQUIRE_OBJECT), holds);
    clear_acquire_if(e, process.wrapping_add(SAVED_ACQUIRE_OBJECT), holds);
    clear_objects_if(e, process, holds);
    let location_at = process.wrapping_add(GENERIC_LOCATION);
    if e.mem.u32(location_at) == reference {
        e.mem.set_u32(location_at, 0);
    }
    clear_locations_if(e, process, |_, location| location == reference);
}

// Typed from 0090cdc0
/// `LowProcess::ClearObjectFromAcquireList` of a form (Xbox PDB `ClearObjectFromAcquireList_ov2`):
/// as [`clear_object_from_acquire_list`], for every reference whose form id (its word at +0xc,
/// `0084e3a0`) is `form`'s word.
pub fn clear_form_from_acquire_list(e: &mut Engine, this: Ptr, form: u32) {
    let process = this.addr();
    let is_form = move |e: &Engine, reference: u32| e.mem.u32(reference.wrapping_add(0xc)) == form;
    let holds = move |e: &Engine, record: u32| is_form(e, e.mem.u32(record));
    clear_acquire_if(e, process.wrapping_add(ACQUIRE_OBJECT), holds);
    clear_acquire_if(e, process.wrapping_add(SAVED_ACQUIRE_OBJECT), holds);
    clear_objects_if(e, process, holds);
    let location_at = process.wrapping_add(GENERIC_LOCATION);
    let location = e.mem.u32(location_at);
    if location != 0 && is_form(e, location) {
        e.mem.set_u32(location_at, 0);
    }
    clear_locations_if(e, process, is_form);
}

// Typed from 00907260
/// `LowProcess::GetTimeDelta` (Xbox PDB; the word unread): the game seconds since the hour last
/// processed (`fHourLastProcessed`, +0x20): the calendar's hour (`00867da0`, stored as a float),
/// a day (24.0) on when it is below that hour, the hour last processed taken off (stored as a
/// float), times an hour's seconds over the time scale (`TimeScale`, form 0x3a, through
/// `004839c0`; a global's value is its float at +0x24, `00526ac0`), stored as a float. The x87
/// steps (`FADD qword`, `FSUBR dword`, `FDIVR qword`, `FMUL dword`) round at the running
/// thread's precision ([`engine_core::x87`]). The hour last processed the exe reads twice is read
/// once (nothing writes it between).
pub fn get_time_delta(e: &mut Engine, this: Ptr, _unused: u32) -> f32 {
    let scale_form = typed_call!(
        forms::FAMILY,
        0x0048_39c0,
        forms::tesform::form_by_id(e, TIME_SCALE_ID)
    );
    let mut hour = calendar_hour(e);
    let last = loaded(e.mem.u32(this.addr().wrapping_add(HOUR_LAST_PROCESSED)));
    if x87_load32(hour) < last {
        hour = x87_store32(x87_add(x87_load32(hour), e.mem.f64(HOURS_PER_DAY)));
    }
    let delta = x87_store32(x87_sub(x87_m32(hour), last));
    let scale = loaded(e.mem.u32(scale_form.wrapping_add(0x24)));
    let per_hour = x87_div(e.mem.f64(SECONDS_PER_HOUR), scale);
    f32::from_bits(x87_store32(x87_mul(per_hour, x87_m32(delta))))
}

// Typed from 00909c90
/// `LowProcess::ProcessFlee` (Xbox PDB): when the current package's slot 0x13c (with the actor,
/// 0, -1.0 and 0) holds, the actor's interrupt package ends (`Actor::EndInterruptPackage(0)`).
/// Otherwise the exe asks [`get_time_delta`] and drops its answer; that reads only (the form
/// lookup `004839c0` is a map read), so it is not asked.
pub fn process_flee(e: &mut Engine, this: Ptr, actor: u32) {
    let package = current_package(e, this.addr());
    if package_slot_13c(e, package, actor) {
        typed_call!(
            FAMILY,
            0x0088_1680,
            actor_core_packages::end_interrupt_package(e, Ptr::new(actor), false)
        );
    }
}

/// `MobileObject::GetProcessLevel` (`00931850`): the level of the reference's process (+0x68; its
/// word at +0x28), -1 without one.
pub(super) fn process_level(e: &Engine, reference: u32) -> i32 {
    let process = e.mem.u32(reference.wrapping_add(0x68));
    if process == 0 {
        -1
    } else {
        e.mem.i32(process.wrapping_add(0x28))
    }
}

// Typed from 0090dc60
/// `LowProcess::ProcessPursue` (Xbox PDB; the third and fourth words unread): without a target
/// the package's (slot 0x8c); still none, the procedure moves on by one (slot 0x288). A target
/// whose process level is below 1 (a high process, or none: -1) while the actor is not alarmed
/// (`008a61b0`) moves it on by
/// two and is taken off the flee targets (`008a6730`). Farther than the pursue distance
/// (`GetDistanceFromReference`), the follow runs (slot 0x298 with the actor, 0, `word` and 1);
/// otherwise the procedure moves on by one unless the actor's slot 0x304 holds and the current
/// package's procedure is not the pursue (0x13).
pub fn process_pursue(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    _unused_2: u32,
    _unused_3: u32,
    word: u32,
) {
    let process = this.addr();
    let target_at = process.wrapping_add(TARGET);
    if e.mem.u32(target_at) == 0 {
        set_target_for_package_slot(e, process, actor);
    }
    let target = e.mem.u32(target_at);
    if target == 0 {
        add_to_procedure_index_running_slot(e, process, actor, 1);
        return;
    }
    if process_level(e, target) < 1
        && !typed_call!(
            FAMILY,
            0x008a_61b0,
            actor_alert::is_alarmed(e, Ptr::new(actor))
        )
    {
        add_to_procedure_index_running_slot(e, process, actor, 2);
        typed_call!(
            FAMILY,
            0x008a_6730,
            actor_packages::remove_flee_target(e, Ptr::new(target), actor)
        );
    }
    let target = e.mem.u32(target_at);
    let distance = e
        .call(REFERENCE_DISTANCE, &args![actor, target, 0u32, 0u32])
        .f64();
    if distance > e.mem.f64(PURSUE_DISTANCE) {
        follow_slot(e, process, actor, [0, word, 1]);
        return;
    }
    if e.vcall(actor, 0x304, &[]).bool() {
        let package = current_package(e, process);
        if procedure(e, package) != PROCEDURE_PURSUE {
            return;
        }
    }
    add_to_procedure_index_running_slot(e, process, actor, 1);
}

// Typed from 00909320
/// `LowProcess::ProcessRemoveWorn` (Xbox PDB): the actor's base form (+0x20) as an NPC or a
/// creature (`__RTDynamicCast`, asked for each as the exe asks); an NPC's default outfit is worn
/// again (`TESNPC::InitDefaultWorn` with the actor's slot 0x1e8 and 1), a creature's
/// (`TESCreature::InitDefaultWorn` with two flags and 1): both clear for an unequip-all package
/// (procedure 4), the second clear for a package with the flag 0x200000 (`00441b00`). With
/// `advance`, the procedure moves on by one (slot 0x288).
pub fn process_remove_worn(e: &mut Engine, this: Ptr, actor: u32, advance: u8) {
    let process = this.addr();
    let base = e.mem.u32(actor.wrapping_add(BASE_FORM));
    let npc = base_process::runtime_cast(e, base, TYPE_BOUND_OBJECT, TYPE_NPC);
    let base = e.mem.u32(actor.wrapping_add(BASE_FORM));
    let creature = base_process::runtime_cast(e, base, TYPE_BOUND_OBJECT, TYPE_CREATURE);
    let package = current_package(e, process);
    let (first, second) = if package == 0 {
        (true, true)
    } else if procedure(e, package) == PROCEDURE_REMOVE_WORN_ALL {
        (false, false)
    } else {
        (
            true,
            e.mem.u32(package.wrapping_add(PACKAGE_FLAGS)) & PACKAGE_FLAG_200000 == 0,
        )
    };
    if npc != 0 {
        let worn = e.vcall(actor, 0x1e8, &[]).u32();
        e.call(NPC_INIT_DEFAULT_WORN, &args![npc, actor, worn, 1u32]);
    } else if creature != 0 {
        e.call(
            CREATURE_INIT_DEFAULT_WORN,
            &args![creature, actor, u32::from(first), u32::from(second), 1u32],
        );
    }
    if advance != 0 {
        add_to_procedure_index_running_slot(e, process, actor, 1);
    }
}

/// A process slot holding one of `LowProcess`'s flag tests (`body`, of `flag`), as the byte the exe
/// passes on: 0 or 1 in place (`008d7e60`), the slot's own byte otherwise.
fn process_flag_byte(e: &mut Engine, process: u32, slot: u32, body: u32, flag: u8) -> u8 {
    if slot_target(e, process, slot) == body {
        u8::from(e.mem.u8(process.wrapping_add(PROCESS_FLAGS)) & flag != 0)
    } else {
        e.vcall(process, slot, &[]).u8()
    }
}

// Typed from 00911f00
/// `LowProcess::ProcessSandbox` (Xbox PDB): with no running instance data the procedure moves on
/// by one (slot 0x288). The data's state (+4): 0 starts it (state 2, `009f3af0` with the running
/// package's location); 1 and 2 become 3; 3 goes on; any other ends. Going on, once the actor's
/// path is done (`008b3bb0`) and the data moves to its next location (`009f3c10`) that is another
/// one (its location the word at +0x10, `0044edb0`): when neither location's parent cell (+0x40)
/// is loaded, the actor is put at the next one (its slot 0x2a8 with the next's slot 0x1f4) and,
/// for another cell, moved to it (`MoveToNewSpace` with the next's world space); otherwise the
/// actor paths to it (`SetPathfindingGoalToReference`) for the package's count (`00676280`, as a
/// float) or the least time when that is larger (`00404010`).
pub fn process_sandbox(e: &mut Engine, this: Ptr, actor: Ptr) {
    let process = this.addr();
    let data = e.mem.u32(process.wrapping_add(RUNNING_INSTANCE_DATA));
    if data == 0 {
        add_to_procedure_index_running_slot(e, process, actor.addr(), 1);
        return;
    }
    let state_at = data.wrapping_add(4);
    match e.mem.u32(state_at) {
        0 => {
            let package = running_package(e, process);
            e.mem.set_u32(state_at, 2);
            let location = e.mem.u32(package.wrapping_add(0x2c));
            e.call(SANDBOX_START, &args![data, actor, location]);
            return;
        }
        1 | 2 => e.mem.set_u32(state_at, 3),
        3 => {}
        _ => return,
    }
    if !(typed_call!(
        FAMILY,
        0x008b_3bb0,
        actor_pathing::is_pathing_complete(e, actor)
    ) & 0xff
        != 0)
    {
        return;
    }
    let old = e.mem.u32(data.wrapping_add(0x10));
    if !e.call(SANDBOX_MOVE_TO_NEXT_LOCATION, &args![data]).bool() {
        return;
    }
    let next = e.mem.u32(data.wrapping_add(0x10));
    if next == 0 || next == old {
        return;
    }
    let old_cell = e.mem.u32(old.wrapping_add(PARENT_CELL));
    let next_cell = e.mem.u32(next.wrapping_add(PARENT_CELL));
    if cells_unloaded(e, old_cell, next_cell) {
        let position = e.vcall(next, 0x1f4, &[]).u32();
        e.vcall(actor.addr(), 0x2a8, &args![position]);
        if old_cell == 0 || old_cell != next_cell {
            let world_space = e.call(REFERENCE_WORLD_SPACE, &args![next]).u32();
            e.call(
                REFERENCE_MOVE_TO_NEW_SPACE,
                &args![actor, next_cell, world_space],
            );
        }
        return;
    }
    let package = running_package(e, process);
    let count = e.call(PACKAGE_COUNT_FOR, &args![package, actor]).u32();
    let time = x87_store32(f64::from(count));
    let least = x87_quiet_bits(e.mem.u32(SANDBOX_LEAST_TIME));
    let time = typed_call!(
        draw_f::FAMILY,
        0x0040_4010,
        draw_f::helpers::float_max(
            e,
            f32::from_bits(x87_quiet_bits(time)),
            f32::from_bits(least)
        )
    );
    typed_call!(
        FAMILY,
        0x008b_36f0,
        actor_pathing::set_pathfinding_goal_ov3(
            e,
            actor,
            next,
            word_as(x87_quiet_bits(time.to_bits())),
            0u32
        )
    );
}

/// Where a procedure's destination is ([`current_destination_world_space`],
/// [`current_destination_cell`]).
enum Destination {
    /// The package's location (when it has one), else the actor's.
    PackageLocation,
    /// The target's, else the actor's.
    TargetOrActor,
    /// The actor's.
    Actor,
    /// The running instance data's reference's (when there is one).
    InstanceData,
    /// The package location when the package's word at +0x24 has no bit 4 (`00901c50`) and it has
    /// one, else the target's (slot 0x128), else the actor's.
    LocationOrTarget,
    /// The actor's (as it was first found).
    Keep,
}

fn destination(procedure: u32) -> Destination {
    match procedure {
        0 | 4 | 5 | 7 | 50 => Destination::PackageLocation,
        1 | 2 | 3 | 6 | 8 | 13 | 14 | 15 | 30 => Destination::TargetOrActor,
        27 | 54 => Destination::Actor,
        42 => Destination::InstanceData,
        47 => Destination::LocationOrTarget,
        _ => Destination::Keep,
    }
}

/// The process's slot 0x128 (`GetTarget`): `pTarget` in place when the slot holds `008d6f30`.
fn target_slot(e: &mut Engine, process: u32) -> u32 {
    if slot_target(e, process, 0x128) == 0x008d_6f30 {
        e.mem.u32(process.wrapping_add(TARGET))
    } else {
        e.vcall(process, 0x128, &[]).u32()
    }
}

/// The running procedure of `package`'s type: its list's procedure at the running index (slot
/// 0x280).
fn running_procedure(e: &mut Engine, process: u32, package: u32) -> u32 {
    let kind = package_kind(e, package);
    let index = procedure_index_running(e, process);
    listed_procedure(e, kind, index)
}

/// The running instance data's reference (`00639b40`: the data's word at +0x3c), none without
/// data.
fn instance_data_reference(e: &Engine, process: u32) -> u32 {
    let data = e.mem.u32(process.wrapping_add(RUNNING_INSTANCE_DATA));
    if data == 0 {
        0
    } else {
        e.mem.u32(data.wrapping_add(0x3c))
    }
}

/// Whether a package has a location that `LocationOrTarget` goes to: no bit 4 in its word at +0x24
/// (`00901c50`).
#[inline]
fn location_first(e: &Engine, package: u32) -> bool {
    e.mem.u16(package.wrapping_add(0x24)) & 4 == 0
}

/// A reference's world space (`TESObjectREFR::GetWorldSpace`).
fn world_space_of(e: &mut Engine, reference: u32) -> u32 {
    e.call(REFERENCE_WORLD_SPACE, &args![reference]).u32()
}

/// A reference's parent cell (+0x40, `008d6f30`).
#[inline]
fn cell_of(e: &Engine, reference: u32) -> u32 {
    e.mem.u32(reference.wrapping_add(PARENT_CELL))
}

// Typed from 0090f3f0
/// `LowProcess::GetCurrentDestinationWorldSpace` (Xbox PDB): the actor's world space (asked again
/// for a null actor where the exe asks), or, with a current package (slot 0x22c, asked once), the
/// world space of where its running procedure goes ([`Destination`]; the package location's
/// through `00675a50`; the target through slot 0x128, asked twice as the exe asks).
pub fn current_destination_world_space(e: &mut Engine, this: Ptr, actor: Ptr) -> u32 {
    let process = this.addr();
    let actor = actor.addr();
    let mut result = if actor != 0 {
        world_space_of(e, actor)
    } else {
        0
    };
    let package = current_package(e, process);
    if package == 0 {
        return result;
    }
    let location = |e: &mut Engine| {
        e.call(PACKAGE_LOCATION_WORLD_SPACE, &args![package, actor])
            .u32()
    };
    match destination(running_procedure(e, process, package)) {
        Destination::PackageLocation => {
            result = if e.mem.u32(package.wrapping_add(0x2c)) != 0 {
                location(e)
            } else {
                world_space_of(e, actor)
            };
        }
        Destination::TargetOrActor => {
            let target = e.mem.u32(process.wrapping_add(TARGET));
            result = world_space_of(e, if target != 0 { target } else { actor });
        }
        Destination::Actor => result = world_space_of(e, actor),
        Destination::InstanceData => {
            let reference = instance_data_reference(e, process);
            if reference != 0 {
                result = world_space_of(e, reference);
            }
        }
        Destination::LocationOrTarget => {
            result = if location_first(e, package) && e.mem.u32(package.wrapping_add(0x2c)) != 0 {
                location(e)
            } else if target_slot(e, process) != 0 {
                let target = target_slot(e, process);
                world_space_of(e, target)
            } else {
                world_space_of(e, actor)
            };
        }
        Destination::Keep => {}
    }
    result
}

// Typed from 0090f0e0
/// `LowProcess::GetCurrentDestinationCell` (Xbox PDB): as [`current_destination_world_space`], for
/// the parent cell (a reference's word at +0x40; the package location's through `00675c20`); this
/// one asks the current package (slot 0x22c) before each use, as the exe does.
pub fn current_destination_cell(e: &mut Engine, this: Ptr, actor: Ptr) -> u32 {
    let process = this.addr();
    let actor = actor.addr();
    let mut result = if actor != 0 { cell_of(e, actor) } else { 0 };
    if current_package(e, process) == 0 {
        return result;
    }
    let package = current_package(e, process);
    let location = |e: &mut Engine| {
        let package = current_package(e, process);
        e.call(PACKAGE_LOCATION_CELL, &args![package, actor]).u32()
    };
    match destination(running_procedure(e, process, package)) {
        Destination::PackageLocation => {
            let package = current_package(e, process);
            result = if e.mem.u32(package.wrapping_add(0x2c)) != 0 {
                location(e)
            } else {
                cell_of(e, actor)
            };
        }
        Destination::TargetOrActor => {
            let target = e.mem.u32(process.wrapping_add(TARGET));
            result = cell_of(e, if target != 0 { target } else { actor });
        }
        Destination::Actor => result = cell_of(e, actor),
        Destination::InstanceData => {
            let reference = instance_data_reference(e, process);
            if reference != 0 {
                result = cell_of(e, reference);
            }
        }
        Destination::LocationOrTarget => {
            let package = current_package(e, process);
            let located = location_first(e, package) && {
                let package = current_package(e, process);
                e.mem.u32(package.wrapping_add(0x2c)) != 0
            };
            result = if located {
                location(e)
            } else if target_slot(e, process) != 0 {
                let target = target_slot(e, process);
                cell_of(e, target)
            } else {
                cell_of(e, actor)
            };
        }
        Destination::Keep => {}
    }
    result
}

/// The form of a saved id as a `TESObjectREFR` (`004839c0`, `__RTDynamicCast`).
fn reference_of_id(e: &mut Engine, id: u32) -> u32 {
    let form = typed_call!(
        forms::FAMILY,
        0x0048_39c0,
        forms::tesform::form_by_id(e, id)
    );
    base_process::runtime_cast(e, form, TYPE_FORM, TYPE_REFERENCE)
}

// Typed from 00910250
/// `LowProcess::InitLoadGame` (Xbox PDB): `BaseProcess`'s, then the loaded target id becomes its
/// reference (slot 0x12c), marked targeted (`SetTargeted(1)`, in place: its flag 0x40000) when
/// set, and the loaded `pGenericLocation` id becomes its reference.
pub fn init_load_game(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    let process = this.addr();
    typed_call!(
        FAMILY,
        0x008d_0e60,
        base_process::init_load_game(e, this, first, second, third)
    );
    let target_at = process.wrapping_add(TARGET);
    let id = e.mem.u32(target_at);
    if id != 0 {
        let target = reference_of_id(e, id);
        set_target_slot(e, process, target);
        let target = e.mem.u32(target_at);
        if target != 0 {
            // `TESObjectREFR::SetTargeted(1)` (`00564db0`): its flag 0x40000 set.
            let at = target.wrapping_add(8);
            let flags = e.mem.u32(at);
            e.mem.set_u32(at, flags | TARGETED);
        }
    }
    let location_at = process.wrapping_add(GENERIC_LOCATION);
    let id = e.mem.u32(location_at);
    if id != 0 {
        let location = reference_of_id(e, id);
        e.mem.set_u32(location_at, location);
    }
}

/// The saved id at `at` replaced by its reference (none for 0).
fn resolve_reference_at(e: &mut Engine, at: u32) {
    let id = e.mem.u32(at);
    let reference = if id != 0 { reference_of_id(e, id) } else { 0 };
    e.mem.set_u32(at, reference);
}

// Typed from 00910820
/// `LowProcess::InitLoadGame` of a buffer (Xbox PDB `InitLoadGame_ov2`): `BaseProcess`'s; the
/// loaded target id's reference set (`pTarget` cleared first, then slot 0x12c); the ids at +0x44,
/// +0x48 and +0x54 replaced by their references; and each id on `GenericLocationsList` replaced by
/// its reference (`00726c60`, in place), or taken off when it has none (after the first
/// node through the node before it, `00905330`; the head through `0063f7b0`).
pub fn init_load_game_buffer(e: &mut Engine, this: Ptr, buffer: u32) {
    let process = this.addr();
    typed_call!(
        FAMILY,
        0x008d_1000,
        base_process::init_load_game_buffer(e, this, buffer)
    );
    let target_at = process.wrapping_add(TARGET);
    let id = e.mem.u32(target_at);
    let target = if id != 0 { reference_of_id(e, id) } else { 0 };
    e.mem.set_u32(target_at, 0);
    set_target_slot(e, process, target);
    for offset in [GENERIC_LOCATION, GENERIC_SECOND_LOCATION, 0x54] {
        resolve_reference_at(e, process.wrapping_add(offset));
    }
    let mut node = process.wrapping_add(GENERIC_LOCATIONS_LIST);
    let mut previous = 0u32;
    // `008256d0`: the walk ends at a node whose words at +4 and +0 are both 0.
    while node != 0 && (e.mem.u32(node.wrapping_add(4)) != 0 || e.mem.u32(node) != 0) {
        let id = e.mem.u32(node);
        let reference = if id != 0 { reference_of_id(e, id) } else { 0 };
        if reference != 0 {
            // `00726c60` through the exe's stack word holding the reference: the store in place.
            e.mem.set_u32(node, reference);
            previous = node;
            node = e.mem.u32(node.wrapping_add(4));
        } else if previous != 0 {
            e.call(LIST_REMOVE_ITEM, &args![previous, node]);
            node = e.mem.u32(previous.wrapping_add(4));
        } else {
            e.call(LIST_REMOVE_HEAD, &args![node]);
        }
    }
}

// Typed from 009130f0
/// `LowProcess::SavePackageToExtraData` (Xbox PDB): with a current package that is not a created
/// one (its flag 0x800), the actor's extra data (+0x44) keeps it (`ExtraPackage`'s set, `0041c930`)
/// with the current procedure index (slot 0x23c), the target and the action complete, target
/// activated and done once flags (slots 0x11c, 0x4e8, 0x5a4), and the actor's slot 0x48 runs with
/// 0x80000000. With running instance data, the extra data keeps that too (`004211d0`; the exe's
/// read of the actor's process's running package's word at +8 is unread) and the embedded
/// package's instance data is cleared (`ActorPackage::NullInstanceData`).
pub fn save_package_to_extra_data(e: &mut Engine, this: Ptr, actor: Ptr) {
    let process = this.addr();
    if current_package(e, process) == 0 {
        return;
    }
    let package = current_package(e, process);
    if e.mem.u32(package.wrapping_add(PACKAGE_FLAGS)) & PACKAGE_CREATED != 0 {
        return;
    }
    let extra = actor.addr().wrapping_add(EXTRA_LIST);
    let done_once = process_flag_byte(e, process, 0x5a4, 0x008d_8000, 0x20);
    let activated = process_flag_byte(e, process, 0x4e8, 0x008d_7fc0, 1);
    let complete = process_flag_byte(e, process, 0x11c, 0x008d_7e40, 2);
    let target = e.mem.u32(process.wrapping_add(TARGET));
    let index = current_procedure_index(e, process);
    let package = current_package(e, process);
    typed_call!(
        extra_data::FAMILY,
        0x0041_c930,
        extra_data::packages::set_package(
            e,
            extra,
            package,
            i32::from_ne_bytes(index.to_ne_bytes()),
            target,
            complete,
            activated,
            done_once
        )
    );
    e.vcall(actor.addr(), 0x48, &args![0x8000_0000u32]);
    let data = e.mem.u32(process.wrapping_add(RUNNING_INSTANCE_DATA));
    if data == 0 {
        return;
    }
    // The actor's process's running package (slot 0x278), asked again when there is one (the
    // process read again after the slot, as the exe does); its word at +8 the exe then reads is
    // unread.
    let process_at = actor.addr().wrapping_add(0x68);
    if e.mem.u32(process_at) != 0 {
        let other = e.mem.u32(process_at);
        if running_actor_package(e, other) != 0 {
            let other = e.mem.u32(process_at);
            running_actor_package(e, other);
        }
    }
    typed_call!(
        extra_data::FAMILY,
        0x0042_11d0,
        extra_data::rooms::set_actor_package_data(e, extra, data)
    );
    typed_call!(
        FAMILY,
        0x008c_6060,
        actor_package::null_instance_data(e, Ptr::new(process.wrapping_add(4)))
    );
}

// Typed from 00913250
/// `LowProcess::LoadPackageFromExtraData` (Xbox PDB): with a package kept in the actor's extra data
/// (`ExtraPackage`): the current data cleared when the actor's slot 0x100 holds (slot 0x524), the
/// embedded package started from it with its target (`ActorPackage::InitFromPackage`), the actor
/// told (`004534f0`, the empty body: left out), the kept procedure index set (slot 0x238; 0 when
/// it is past the package's procedure count), the target (slot 0x12c) and the three flags (slots
/// 0x118, 0x5a8, 0x4ec) set, the kept package taken off, and kept instance data handed to the
/// embedded package (`006ecd40`) and taken off. Without one: the current data cleared as above,
/// the current package (slot 0x234), the target and the flags cleared.
pub fn load_package_from_extra_data(e: &mut Engine, this: Ptr, actor: Ptr) {
    let process = this.addr();
    let extra = actor.addr().wrapping_add(EXTRA_LIST);
    let kept = typed_call!(
        extra_data::FAMILY,
        0x0041_cb10,
        extra_data::packages::package(e, extra)
    );
    if e.vcall(actor.addr(), 0x100, &[]).bool() {
        clear_current_data_slot(e, process, actor.addr());
    }
    if kept == 0 {
        clear_current_package_slot(e, process);
        set_target_slot(e, process, 0);
        set_slot_flag(e, process, 0x118, 0x008d_7de0, 2, 0);
        typed_call!(FAMILY, 0x0090_ac20, set_flag_40(e, this, 0));
        set_slot_flag(e, process, 0x5a8, 0x008d_8020, 0x20, 0);
        set_slot_flag(e, process, 0x4ec, 0x008d_7fe0, 1, 0);
        return;
    }
    let target = typed_call!(
        dispatch::FAMILY,
        0x0041_cb70,
        dispatch::extra::package_target(e, Ptr::new(extra))
    );
    let package = typed_call!(
        extra_data::FAMILY,
        0x0041_cb10,
        extra_data::packages::package(e, extra)
    );
    typed_call!(
        FAMILY,
        0x008c_6080,
        actor_package::init_from_package(
            e,
            Ptr::new(process.wrapping_add(4)),
            Ptr::new(package),
            target
        )
    );
    current_package(e, process);
    let mut index = typed_call!(
        extra_data::FAMILY,
        0x0041_cb40,
        extra_data::packages::package_index(e, extra)
    );
    let package = e.mem.u32(process.wrapping_add(4));
    if package_kind(e, package) != u32::MAX && index >= procedure_count(e, package) {
        index = 0;
    }
    set_current_procedure_index(e, process, u32::from_ne_bytes(index.to_ne_bytes()));
    let target = typed_call!(
        dispatch::FAMILY,
        0x0041_cb70,
        dispatch::extra::package_target(e, Ptr::new(extra))
    );
    set_target_slot(e, process, target);
    let complete = typed_call!(
        extra_data::FAMILY,
        0x0041_cba0,
        extra_data::packages::package_action_complete(e, extra)
    );
    set_slot_flag(e, process, 0x118, 0x008d_7de0, 2, complete);
    let done_once = typed_call!(
        extra_data::FAMILY,
        0x0041_cc30,
        extra_data::packages::package_done_once(e, extra)
    );
    set_slot_flag(e, process, 0x5a8, 0x008d_8020, 0x20, done_once);
    let activated = typed_call!(
        extra_data::FAMILY,
        0x0041_cc00,
        extra_data::packages::package_activated(e, extra)
    );
    set_slot_flag(e, process, 0x4ec, 0x008d_7fe0, 1, activated);
    typed_call!(
        extra_data::FAMILY,
        0x0041_cc60,
        extra_data::packages::remove_package(e, extra)
    );
    let data = typed_call!(
        dispatch::FAMILY,
        0x0042_12b0,
        dispatch::extra::actor_package_data(e, Ptr::new(extra))
    );
    if data != 0 {
        e.call(SET_INSTANCE_DATA, &args![process.wrapping_add(4), data]);
        typed_call!(
            extra_data::FAMILY,
            0x0042_12e0,
            extra_data::rooms::remove_actor_package_data(e, extra)
        );
    }
}

/// The process's slot 0x524 ([`clear_current_data_for_process`] on the low processes).
fn clear_current_data_slot(e: &mut Engine, process: u32, actor: u32) {
    if slot_target(e, process, 0x524) == 0x0091_0b30 {
        typed_call!(
            FAMILY,
            0x0091_0b30,
            clear_current_data_for_process(e, Ptr::new(process), actor)
        );
    } else {
        e.vcall(process, 0x524, &args![actor]);
    }
}

/// The process's slot 0x234 (`BaseProcess::ClearCurrentPackage` on every process class).
fn clear_current_package_slot(e: &mut Engine, process: u32) {
    if slot_target(e, process, 0x234) == 0x008d_03a0 {
        typed_call!(
            FAMILY,
            0x008d_03a0,
            base_process::clear_current_package(e, Ptr::new(process))
        );
    } else {
        e.vcall(process, 0x234, &[]);
    }
}

// ---- Part 4: the actor values, the destructors and the save, load and revert of the process's
// block (the save/load game's and a buffer's) ----

/// `LowProcess`'s vtable, which the destructor stores.
const LOW_PROCESS_VTABLE: u32 = 0x0108_86e4;
/// `pTargetFormList` (a `BGSListForm`), `sFormListNumb` (16 bits), `pPatrolLocation` and
/// `bSkippedTimeStampForPathing` (a byte).
const TARGET_FORM_LIST: u32 = 0x4c;
const FORM_LIST_NUMBER: u32 = 0x50;
const PATROL_LOCATION: u32 = 0x54;
const SKIPPED_TIME_STAMP: u32 = 0xb0;
/// An actor's own modifiers (its `ModifierList` at +0xd0).
const ACTOR_MODIFIERS: u32 = 0xd0;
/// The change flag of the damage modifiers, and of the old block a load before version 0x33 skips.
const MODIFIERS_CHANGED: u32 = 0x0020_0000;
const OLD_EXTRA_BLOCK: u32 = 0x0080_0000;
/// `ModifierList`'s destructor, save size, save and load, save and load of a buffer, and revert.
const MODIFIER_LIST_DESTRUCTOR: u32 = 0x0093_7030;
const MODIFIER_LIST_SAVE_SIZE: u32 = 0x0093_7ab0;
const MODIFIER_LIST_SAVE_GAME: u32 = 0x0093_78d0;
const MODIFIER_LIST_LOAD_GAME: u32 = 0x0093_79c0;
const MODIFIER_LIST_SAVE_GAME_BUFFER: u32 = 0x0093_7b50;
const MODIFIER_LIST_LOAD_GAME_BUFFER: u32 = 0x0093_7c60;
const MODIFIER_LIST_REVERT: u32 = 0x0093_7b30;
/// The save/load game's numeric id writer and reader (`SaveNumericID`, `LoadNumericID`).
const SAVE_NUMERIC_ID: u32 = 0x0085_7a10;
const LOAD_NUMERIC_ID: u32 = 0x0085_7aa0;
/// The save buffer's bytes (with a last 0), its variable-size count's start and its count; the
/// load buffer's bytes, form id, form id into a word and variable-size count.
const BUFFER_SAVE_DATA: u32 = 0x0086_5e50;
const BUFFER_START_COUNT: u32 = 0x0086_5f20;
const BUFFER_SAVE_COUNT: u32 = 0x0086_5ff0;
const BUFFER_LOAD_DATA: u32 = 0x0086_4980;
const BUFFER_LOAD_FORM_ID: u32 = 0x0086_48a0;
const BUFFER_LOAD_FORM_ID_INTO: u32 = 0x0086_48e0;
const BUFFER_LOAD_COUNT: u32 = 0x0086_4a60;
/// `CombatTimer`'s save and load of a buffer.
const COMBAT_TIMER_SAVE: u32 = 0x009a_5eb0;
const COMBAT_TIMER_LOAD: u32 = 0x009a_5f20;
/// `BSSimpleList::AddItem` (from a word).
const LIST_ADD_ITEM: u32 = 0x005a_e3d0;
/// The float remainder (`fmodf`'s wrapper, `cdecl`, two floats; ST0) and the old date's divisors
/// (100.0 and 10000.0, floats).
const FLOAT_REMAINDER: u32 = 0x004b_1500;
const HUNDRED: u32 = 0x0101_6410;
const TEN_THOUSAND: u32 = 0x0102_2958;
/// The RTTI type descriptor of `BGSListForm`.
const TYPE_LIST_FORM: u32 = 0x0118_63d4;
/// The save messages' source file (the unit's path) and lines: `GetSaveSize`, `SaveGame`, and
/// `LoadGame`'s header and end.
const SOURCE_FILE: u32 = 0x0108_8f50;
const SAVE_SIZE_LINE: u32 = 0xeda;
const SAVE_GAME_LINE: u32 = 0xf20;
const LOAD_HEADER_LINE: u32 = 0xf2d;
const LOAD_END_LINE: u32 = 0xf77;

/// The actor value `code` with its modifiers: the actor's own (`ModifierList::GetModifier` on its
/// +0xd0, stored as a float; 0.0 without an actor) added to `value` (the owner's slot, asked after
/// it), then the process's damage modifier (+0x94) added to that sum; each `FADD` at the running
/// thread's precision ([`engine_core::x87`]).
fn modified_value(
    e: &mut Engine,
    process: u32,
    code: u32,
    actor: u32,
    value: impl FnOnce(&mut Engine) -> f64,
) -> f64 {
    let own = if actor == 0 {
        0
    } else {
        let modifiers = actor.wrapping_add(ACTOR_MODIFIERS);
        x87_store32(e.call(GET_MODIFIER, &args![modifiers, code & 0xff]).st0)
    };
    let sum = x87_add(value(e), x87_m32(own));
    let modifiers = process.wrapping_add(DAMAGE_MODIFIERS);
    let damage = e.call(GET_MODIFIER, &args![modifiers, code & 0xff]).st0;
    x87_add(damage, sum)
}

// Typed from 009072d0
/// `LowProcess::GetActorValue` (Xbox PDB; the first word unread): for an actor value with no
/// modifiers (its info's flag 0x100, `00406d70`) the actor's own value (its `ActorValueOwner` at
/// +0xa4, slot 0); otherwise that value (`FILD`) with the actor's modifier and the damage modifier
/// added ([`modified_value`]), truncated (`_ftol2`).
pub fn get_actor_value(e: &mut Engine, this: Ptr, _unused: u32, code: u32, actor: Ptr) -> i32 {
    let owner = actor.addr().wrapping_add(ACTOR_VALUE_OWNER);
    if value_has_flag(e, code, NO_MODIFIERS) {
        return e.vcall(owner, 0, &args![code]).i32();
    }
    let total = modified_value(e, this.addr(), code, actor.addr(), |e| {
        f64::from(e.vcall(owner, 0, &args![code]).i32())
    });
    i32::from_ne_bytes(truncate(e, total).to_ne_bytes())
}

// Typed from 00907380
/// `LowProcess::GetActorFloatValue` (Xbox PDB; the first word unread): for an actor value with no
/// modifiers the owner's slot 4 (its ST0 as it is); otherwise that value with the actor's modifier
/// and the damage modifier added ([`modified_value`]), stored as a float and loaded again.
pub fn get_actor_float_value(
    e: &mut Engine,
    this: Ptr,
    _unused: u32,
    code: u32,
    actor: Ptr,
) -> f64 {
    let owner = actor.addr().wrapping_add(ACTOR_VALUE_OWNER);
    if value_has_flag(e, code, NO_MODIFIERS) {
        return e.vcall(owner, 4, &args![code]).st0;
    }
    let total = modified_value(e, this.addr(), code, actor.addr(), |e| {
        e.vcall(owner, 4, &args![code]).st0
    });
    f64::from(f32::from_bits(x87_store32(total)))
}

// Typed from 00906fe0
/// `LowProcess`'s destructor (no map name; its scalar deleting destructor and `MiddleLowProcess`'s
/// run it): its vtable stored, the current package cleared (`BaseProcess::ClearCurrentPackage`),
/// the acquire data released ([`release_acquire_data`]), the damage modifiers destroyed
/// (`00937030`), `TempLocList`, `TempObjectList`, `GenericLocationsList` and `ObjectList` destroyed
/// (`0046ffb0`, in that order), then `BaseProcess`'s destructor.
pub fn destructor(e: &mut Engine, this: Ptr) {
    let process = this.addr();
    e.mem.set_u32(process, LOW_PROCESS_VTABLE);
    typed_call!(
        FAMILY,
        0x008d_03a0,
        base_process::clear_current_package(e, this)
    );
    typed_call!(FAMILY, 0x0090_70a0, release_acquire_data(e, this));
    e.call(
        MODIFIER_LIST_DESTRUCTOR,
        &args![process.wrapping_add(DAMAGE_MODIFIERS)],
    );
    for list in [
        TEMP_LOCATIONS_LIST,
        TEMP_OBJECT_LIST,
        GENERIC_LOCATIONS_LIST,
        OBJECT_LIST,
    ] {
        typed_call!(
            scene::FAMILY,
            0x0046_ffb0,
            scene::containers::list_destruct(e, Ptr::new(process.wrapping_add(list)))
        );
    }
    typed_call!(FAMILY, 0x008d_0640, base_process::destructor(e, this));
}

// Typed from 00906fb0
/// `LowProcess::_scalar_deleting_destructor_` (Xbox PDB): [`destructor`], then `this` freed when
/// bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0090_6fe0, destructor(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 0090f8b0
/// `LowProcess::GetSaveSize` (engine map; a 16-bit size): `BaseProcess::GetSaveSize`, 6 more with
/// save game blocks, the flags byte's value, 4 each from versions 0x4b, 0x4f and 0x56, 8, the
/// damage modifiers' size with their change flag, 4 from version 0x74. With the save log setting
/// on, this part's size is reported (line 0xeda). The version, read three times in a row by the
/// exe, is read once for those three tests.
pub fn get_save_size(e: &mut Engine, this: Ptr, flags: u32, form: u32) -> u16 {
    let process = this.addr();
    let base = typed_call!(
        FAMILY,
        0x008d_0900,
        base_process::save_size(e, this, flags, form)
    );
    let mut size = base;
    if use_save_game_blocks(e) {
        size = size.wrapping_add(6);
    }
    size = size.wrapping_add(u16::from(e.mem.u8(process.wrapping_add(PROCESS_FLAGS))));
    let version = current_version(e);
    for least in [0x4b, 0x4f, 0x56] {
        if version >= least {
            size = size.wrapping_add(4);
        }
    }
    size = size.wrapping_add(8);
    if flags & MODIFIERS_CHANGED != 0 {
        let modifiers = process.wrapping_add(DAMAGE_MODIFIERS);
        size = size.wrapping_add(e.call(MODIFIER_LIST_SAVE_SIZE, &args![modifiers]).u16());
    }
    if current_version(e) >= 0x74 {
        size = size.wrapping_add(4);
    }
    if save_log_enabled(e) {
        let part = u32::from(size).wrapping_sub(u32::from(base));
        report_part(
            e,
            part,
            (
                base_process::SAVE_SIZE_FORM_FORMAT,
                base_process::SAVE_SIZE_FORMAT,
            ),
            SAVE_SIZE_LINE,
            SOURCE_FILE,
        );
    }
    size
}

/// `size` bytes from `from` to the save/load game (`008579b0`).
fn write_bytes(e: &mut Engine, from: u32, size: u32) {
    let save_load = save_load_game(e);
    e.call(base_process::WRITE_BYTES, &args![save_load, from, size]);
}

/// `size` bytes from the save/load game into `to` (`008579e0`).
fn read_bytes(e: &mut Engine, to: u32, size: u32) {
    let save_load = save_load_game(e);
    e.call(base_process::READ_BYTES, &args![save_load, to, size]);
}

/// A form's numeric id (its word at +0xc, `0084e3a0`; 0 for none) saved from a stack word
/// (`SaveNumericID`, 4 bytes).
fn save_numeric_id(e: &mut Engine, form: u32) {
    let id = if form == 0 {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
    };
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), id);
        let save_load = save_load_game(e);
        e.call(SAVE_NUMERIC_ID, &args![save_load, word, 4u32]);
    });
}

/// A numeric id loaded into the word at `at` (`LoadNumericID`, 4 bytes), read back.
fn load_numeric_id(e: &mut Engine, at: u32) -> u32 {
    let save_load = save_load_game(e);
    e.call(LOAD_NUMERIC_ID, &args![save_load, at, 4u32]);
    e.mem.u32(at)
}

/// The form for an id (`004839c0`) cast from `TESForm` to `to`.
fn form_for_id_as(e: &mut Engine, id: u32, to: u32) -> u32 {
    let form = typed_call!(
        forms::FAMILY,
        0x0048_39c0,
        forms::tesform::form_by_id(e, id)
    );
    base_process::runtime_cast(e, form, TYPE_FORM, to)
}

// Typed from 0090fa70
/// `LowProcess::SaveGame` (engine map): `BaseProcess::SaveGame`; with save game blocks the block tag
/// and a 16-bit zero length placeholder; the flags byte; from version 0x4b `fEssentialDownTimer`;
/// from 0x4f `pItemBeingUsed`'s numeric id; from 0x56 `iNumberItemsActivate`; the target's id (0
/// while there is an acquire object) and `pGenericLocation`'s; the damage modifiers with their
/// change flag; from 0x74 `fDeathTime`; `fTrackedDamage`. With the save log setting on, the bytes
/// written since the start are reported (line 0xf20). With blocks, the block's length stored as 16
/// bits at the placeholder, after a warning when it is past 0xffff. The start the exe reads a
/// second time with the setting on is read once (nothing moves it between).
pub fn save_game(e: &mut Engine, this: Ptr, flags: u32, form: u32) {
    let process = this.addr();
    typed_call!(
        FAMILY,
        0x008d_0a10,
        base_process::save_game(e, this, flags, form)
    );
    e.with_stack(8, |e, locals| {
        let length_at = locals.addr();
        let tag_at = locals.addr().wrapping_add(4);
        e.mem.set_u16(length_at, 0);
        let mut placeholder = 0u32;
        let start = buffer_position(e);
        if use_save_game_blocks(e) {
            e.mem.set_u32(tag_at, base_process::BLOCK_TAG);
            write_bytes(e, tag_at, 4);
            placeholder = buffer_position(e);
            write_bytes(e, length_at, 2);
        }
        write_bytes(e, process.wrapping_add(PROCESS_FLAGS), 1);
        if current_version(e) >= 0x4b {
            write_bytes(e, process.wrapping_add(ESSENTIAL_DOWN_TIMER), 4);
        }
        if current_version(e) >= 0x4f {
            let item = e.mem.u32(process.wrapping_add(ITEM_BEING_USED));
            save_numeric_id(e, item);
        }
        if current_version(e) >= 0x56 {
            write_bytes(e, process.wrapping_add(NUMBER_ITEMS_ACTIVATE), 4);
        }
        let target = e.mem.u32(process.wrapping_add(TARGET));
        let acquiring = e.mem.u32(process.wrapping_add(ACQUIRE_OBJECT)) != 0;
        save_numeric_id(e, if acquiring { 0 } else { target });
        let location = e.mem.u32(process.wrapping_add(GENERIC_LOCATION));
        save_numeric_id(e, location);
        if flags & MODIFIERS_CHANGED != 0 {
            let modifiers = process.wrapping_add(DAMAGE_MODIFIERS);
            e.call(MODIFIER_LIST_SAVE_GAME, &args![modifiers]);
        }
        if current_version(e) >= 0x74 {
            write_bytes(e, process.wrapping_add(DEATH_TIME), 4);
        }
        write_bytes(e, process.wrapping_add(TRACKED_DAMAGE), 4);
        if save_log_enabled(e) {
            let written = buffer_position(e).wrapping_sub(start);
            report_part(
                e,
                written,
                (
                    base_process::SAVE_GAME_FORM_FORMAT,
                    base_process::SAVE_GAME_FORMAT,
                ),
                SAVE_GAME_LINE,
                SOURCE_FILE,
            );
        }
        if use_save_game_blocks(e) {
            let end = buffer_position(e);
            if end > placeholder.wrapping_add(0xffff) {
                e.call(
                    base_process::SAVELOAD_WARNING,
                    &args![
                        base_process::BLOCK_TOO_LARGE_FORMAT,
                        SOURCE_FILE,
                        SAVE_GAME_LINE
                    ],
                );
            }
            e.mem
                .set_u16(placeholder, low_half(end.wrapping_sub(placeholder)));
        }
    });
}

/// A float remainder (`004b1500` with the float at `at`, both loaded and stored as floats, which
/// quiets a signalling NaN), truncated (`_ftol2`).
fn remainder_whole(e: &mut Engine, value: u32, at: u32) -> i32 {
    let divisor = x87_quiet_bits(e.mem.u32(at));
    let remainder = e
        .call(FLOAT_REMAINDER, &args![x87_quiet_bits(value), divisor])
        .st0;
    i32::from_ne_bytes(truncate(e, remainder).to_ne_bytes())
}

/// `LoadGame`'s old date (before version 0x36): a float `yyyymmdd` read from the save/load game
/// into a stack word; the day its remainder of 100, the month its remainder of 10000 over 100, the
/// year it truncated over 10000 (each truncated by `_ftol2`, the divisions signed), stored as the
/// process's date (`iDateLastProcessed`: the month at bit 9, the year at bit 13).
fn load_old_date(e: &mut Engine, process: u32) {
    e.with_stack(4, |e, word| {
        read_bytes(e, word.addr(), 4);
        let value = e.mem.u32(word.addr());
        let day = remainder_whole(e, value, HUNDRED);
        let month = remainder_whole(e, value, TEN_THOUSAND).wrapping_div(100);
        let whole = i32::from_ne_bytes(truncate(e, x87_load32(value)).to_ne_bytes());
        let year = whole.wrapping_div(10000);
        let date = (month << 9) | day | (year << 13);
        e.mem
            .set_i32(process.wrapping_add(DATE_LAST_PROCESSED), date);
    });
}

// Typed from 0090fd80
/// `LowProcess::LoadGame` (engine map): `BaseProcess::LoadGame`; with save game blocks the block tag
/// (a warning at line 0xf2d when it is not `KOLB`), the block's start and its 16-bit length; before
/// version 0x36 the old date ([`load_old_date`]); the flags byte; from 0x4b `fEssentialDownTimer`;
/// from 0x4f `pItemBeingUsed` (the form for its numeric id, cast to `TESBoundObject`); from 0x56
/// `iNumberItemsActivate`; the target's id through slot 0x12c and `pGenericLocation`'s id stored
/// (the loads' resolve, `InitLoadGame`, makes them forms); the damage modifiers with their change
/// flag; before 0x33 with the old block's flag a 16-bit count whose 8 bytes each are skipped (the
/// position stepped in place, `00857bd0`); from 0x74 `fDeathTime`; `fTrackedDamage`. With blocks, a
/// position past the block's end or short of it is warned of (line 0xf77).
pub fn load_game(e: &mut Engine, this: Ptr, flags: u32, argument_0: u32, argument_1: u32) {
    let process = this.addr();
    typed_call!(
        FAMILY,
        0x008d_0bc0,
        base_process::load_game(e, this, flags, argument_0, argument_1)
    );
    e.with_stack(0x10, |e, locals| {
        let length_at = locals.addr();
        let tag_at = locals.addr().wrapping_add(4);
        let word_at = locals.addr().wrapping_add(8);
        e.mem.set_u16(length_at, 0);
        let mut block_start = 0u32;
        if use_save_game_blocks(e) {
            read_bytes(e, tag_at, 4);
            if e.mem.u32(tag_at) != base_process::BLOCK_TAG {
                bad_header(e, SOURCE_FILE, LOAD_HEADER_LINE);
            }
            block_start = buffer_position(e);
            read_bytes(e, length_at, 2);
        }
        if current_version(e) < 0x36 {
            load_old_date(e, process);
        }
        read_bytes(e, process.wrapping_add(PROCESS_FLAGS), 1);
        if current_version(e) >= 0x4b {
            read_bytes(e, process.wrapping_add(ESSENTIAL_DOWN_TIMER), 4);
        }
        if current_version(e) >= 0x4f {
            let id = load_numeric_id(e, word_at);
            let item = form_for_id_as(e, id, TYPE_BOUND_OBJECT);
            e.mem.set_u32(process.wrapping_add(ITEM_BEING_USED), item);
        }
        if current_version(e) >= 0x56 {
            read_bytes(e, process.wrapping_add(NUMBER_ITEMS_ACTIVATE), 4);
        }
        let target = load_numeric_id(e, word_at);
        set_target_slot(e, process, target);
        let location = load_numeric_id(e, word_at);
        e.mem
            .set_u32(process.wrapping_add(GENERIC_LOCATION), location);
        if flags & MODIFIERS_CHANGED != 0 {
            let modifiers = process.wrapping_add(DAMAGE_MODIFIERS);
            e.call(MODIFIER_LIST_LOAD_GAME, &args![modifiers]);
        }
        if current_version(e) < 0x33 && flags & OLD_EXTRA_BLOCK != 0 {
            read_bytes(e, word_at, 2);
            let count = u32::from(e.mem.u16(word_at));
            if count != 0 {
                let position = save_load_game(e).wrapping_add(0x14);
                let moved = e.mem.u32(position).wrapping_add(count << 3);
                e.mem.set_u32(position, moved);
            }
        }
        if current_version(e) >= 0x74 {
            read_bytes(e, process.wrapping_add(DEATH_TIME), 4);
        }
        read_bytes(e, process.wrapping_add(TRACKED_DAMAGE), 4);
        if use_save_game_blocks(e) {
            let expected = u32::from(e.mem.u16(length_at)).wrapping_add(block_start);
            check_block_end(e, expected, SOURCE_FILE, LOAD_END_LINE);
        }
    });
}

// Typed from 00910310
/// `LowProcess::Revert` (engine map): `BaseProcess::Revert`; when the save/load game is not loading
/// a save (`0055f5b0`: its word at +0x48 is 0), `iNumberItemsActivate` cleared, every record of
/// `ObjectList` taken off and deleted, `GenericLocationsList` cleared (`00470470`), the acquire and
/// saved acquire records cleared (not deleted), the target cleared (slot 0x12c), `pGenericLocation`
/// cleared, `fEssentialDownTimer`, `fDeathTime` and `fTrackedDamage` 0.0, `pItemBeingUsed` and the
/// flags byte 0; the damage modifiers reverted (`00937b30`) with their change flag. The exe's second
/// ask of `0055f5b0` (when the form's flag 0x20 is clear) is a read whose answer it drops: left out.
pub fn revert(e: &mut Engine, this: Ptr, flags: u32, form: u32) {
    let process = this.addr();
    typed_call!(
        FAMILY,
        0x008d_0f10,
        base_process::revert(e, this, flags, form)
    );
    if e.mem.u32(save_load_game(e).wrapping_add(0x48)) == 0 {
        e.mem
            .set_u32(process.wrapping_add(NUMBER_ITEMS_ACTIVATE), 0);
        delete_list_records(e, process.wrapping_add(OBJECT_LIST));
        typed_call!(
            scene::FAMILY,
            0x0047_0470,
            scene::containers::list_clear(
                e,
                Ptr::new(process.wrapping_add(GENERIC_LOCATIONS_LIST))
            )
        );
        e.mem.set_u32(process.wrapping_add(ACQUIRE_OBJECT), 0);
        e.mem.set_u32(process.wrapping_add(SAVED_ACQUIRE_OBJECT), 0);
        set_target_slot(e, process, 0);
        e.mem.set_u32(process.wrapping_add(GENERIC_LOCATION), 0);
        e.mem.set_u32(process.wrapping_add(ESSENTIAL_DOWN_TIMER), 0);
        e.mem.set_u32(process.wrapping_add(ITEM_BEING_USED), 0);
        e.mem.set_u32(process.wrapping_add(DEATH_TIME), 0);
        e.mem.set_u8(process.wrapping_add(PROCESS_FLAGS), 0);
        e.mem.set_u32(process.wrapping_add(TRACKED_DAMAGE), 0);
    }
    if flags & MODIFIERS_CHANGED != 0 {
        let modifiers = process.wrapping_add(DAMAGE_MODIFIERS);
        e.call(MODIFIER_LIST_REVERT, &args![modifiers]);
    }
}

/// The save buffer's `size` bytes from `from` (`00865e50`, its last word 0).
fn save_data(e: &mut Engine, buffer: u32, from: u32, size: u32) {
    e.call(BUFFER_SAVE_DATA, &args![buffer, from, size, 0u32]);
}

/// A form's id saved to the buffer (`BGSSaveGameBuffer::SaveFormID_ov2`, the save family's).
fn save_form_id(e: &mut Engine, buffer: u32, form: u32) {
    typed_call!(
        save::FAMILY,
        0x0086_5df0,
        save::refs::save_form_id(e, Ptr::new(buffer), Ptr::new(form), 0)
    );
}

// Typed from 00910450
/// `LowProcess::SaveGame` of a buffer (Xbox PDB `SaveGame_ov2`): `BaseProcess`'s, then the flags
/// byte (1 byte), `fEssentialDownTimer` (4), `pItemBeingUsed` (its id), `iNumberItemsActivate`,
/// `fDeathTime`, `fTrackedDamage` (4 each), `bSkippedTimeStampForPathing` (1), `sFormListNumb` (2),
/// the combat delay timer (`CombatTimer`'s save), the target's id (0 while there is an acquire
/// object), the ids of `pGenericLocation`, `pGenericSecondLocation`, `pTargetFormList` and
/// `pPatrolLocation`, the ids of `GenericLocationsList`'s non-null locations with their count (a
/// variable-size count, started before them), and the damage modifiers when the buffer's change
/// flags (its word at +0x17) have theirs.
pub fn save_game_buffer(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let process = this.addr();
    let buffer = buffer.addr();
    typed_call!(
        FAMILY,
        0x008d_0f30,
        base_process::save_game_buffer(e, this, buffer)
    );
    save_data(e, buffer, process.wrapping_add(PROCESS_FLAGS), 1);
    save_data(e, buffer, process.wrapping_add(ESSENTIAL_DOWN_TIMER), 4);
    let item = e.mem.u32(process.wrapping_add(ITEM_BEING_USED));
    save_form_id(e, buffer, item);
    for (field, size) in [
        (NUMBER_ITEMS_ACTIVATE, 4),
        (DEATH_TIME, 4),
        (TRACKED_DAMAGE, 4),
        (SKIPPED_TIME_STAMP, 1),
        (FORM_LIST_NUMBER, 2),
    ] {
        save_data(e, buffer, process.wrapping_add(field), size);
    }
    e.call(
        COMBAT_TIMER_SAVE,
        &args![process.wrapping_add(COMBAT_DELAY_TIMER), buffer],
    );
    let target = if e.mem.u32(process.wrapping_add(ACQUIRE_OBJECT)) == 0 {
        e.mem.u32(process.wrapping_add(TARGET))
    } else {
        0
    };
    save_form_id(e, buffer, target);
    for field in [
        GENERIC_LOCATION,
        GENERIC_SECOND_LOCATION,
        TARGET_FORM_LIST,
        PATROL_LOCATION,
    ] {
        let form = e.mem.u32(process.wrapping_add(field));
        save_form_id(e, buffer, form);
    }
    let mark = e.call(BUFFER_START_COUNT, &args![buffer]).u32();
    let mut count = 0u32;
    let mut node = process.wrapping_add(GENERIC_LOCATIONS_LIST);
    while node != 0 {
        let location = e.mem.u32(node);
        if location != 0 {
            save_form_id(e, buffer, location);
            count = count.wrapping_add(1);
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
    e.call(BUFFER_SAVE_COUNT, &args![buffer, count, mark]);
    if e.mem.u32(buffer.wrapping_add(0x17)) & MODIFIERS_CHANGED != 0 {
        let modifiers = process.wrapping_add(DAMAGE_MODIFIERS);
        e.call(MODIFIER_LIST_SAVE_GAME_BUFFER, &args![modifiers, buffer]);
    }
}

/// The load buffer's `size` bytes into `to` (`00864980`).
fn load_data(e: &mut Engine, buffer: u32, to: u32, size: u32) {
    e.call(BUFFER_LOAD_DATA, &args![buffer, to, size]);
}

/// A form id read from the buffer (`008648a0`), its form (`004839c0`) cast from `TESForm` to `to`.
fn load_form_as(e: &mut Engine, buffer: u32, to: u32) -> u32 {
    let id = e.call(BUFFER_LOAD_FORM_ID, &args![buffer]).u32();
    form_for_id_as(e, id, to)
}

// Typed from 00910630
/// `LowProcess::LoadGame` of a buffer (Xbox PDB `LoadGame_ov2`): `BaseProcess`'s; for a buffer
/// version (its slot 0) below 6 two words read into the stack and dropped; then what
/// [`save_game_buffer`] saves, in its order: the flags byte, `fEssentialDownTimer`,
/// `pItemBeingUsed` (cast to `TESBoundObject`), the three words and the two small ones, the combat
/// delay timer (`CombatTimer`'s load), the target, `pGenericLocation` and `pGenericSecondLocation`
/// as form ids into the fields (`008648e0`), `pTargetFormList` (cast to `BGSListForm`),
/// `pPatrolLocation`; then the count of locations, each read into a stack word (0 first) and added
/// to `GenericLocationsList` (`005ae3d0`); the damage modifiers when the buffer's change flags have
/// theirs.
pub fn load_game_buffer(e: &mut Engine, this: Ptr, buffer: u32) {
    let process = this.addr();
    typed_call!(
        FAMILY,
        0x008d_0f90,
        base_process::load_game_buffer(e, this, buffer)
    );
    e.with_stack(0x10, |e, locals| {
        if e.vcall(buffer, 0, &[]).u8() < 6 {
            load_data(e, buffer, locals.addr(), 4);
            load_data(e, buffer, locals.addr().wrapping_add(4), 4);
        }
        load_data(e, buffer, process.wrapping_add(PROCESS_FLAGS), 1);
        load_data(e, buffer, process.wrapping_add(ESSENTIAL_DOWN_TIMER), 4);
        let item = load_form_as(e, buffer, TYPE_BOUND_OBJECT);
        e.mem.set_u32(process.wrapping_add(ITEM_BEING_USED), item);
        for (field, size) in [
            (NUMBER_ITEMS_ACTIVATE, 4),
            (DEATH_TIME, 4),
            (TRACKED_DAMAGE, 4),
            (SKIPPED_TIME_STAMP, 1),
            (FORM_LIST_NUMBER, 2),
        ] {
            load_data(e, buffer, process.wrapping_add(field), size);
        }
        e.call(
            COMBAT_TIMER_LOAD,
            &args![process.wrapping_add(COMBAT_DELAY_TIMER), buffer],
        );
        for field in [TARGET, GENERIC_LOCATION, GENERIC_SECOND_LOCATION] {
            e.call(
                BUFFER_LOAD_FORM_ID_INTO,
                &args![buffer, process.wrapping_add(field)],
            );
        }
        let list = load_form_as(e, buffer, TYPE_LIST_FORM);
        e.mem.set_u32(process.wrapping_add(TARGET_FORM_LIST), list);
        e.call(
            BUFFER_LOAD_FORM_ID_INTO,
            &args![buffer, process.wrapping_add(PATROL_LOCATION)],
        );
        let count = e.call(BUFFER_LOAD_COUNT, &args![buffer]).u32();
        let location = locals.addr().wrapping_add(8);
        for _ in 0..count {
            e.mem.set_u32(location, 0);
            e.call(BUFFER_LOAD_FORM_ID_INTO, &args![buffer, location]);
            e.call(
                LIST_ADD_ITEM,
                &args![process.wrapping_add(GENERIC_LOCATIONS_LIST), location],
            );
        }
        if e.mem.u32(buffer.wrapping_add(0x17)) & MODIFIERS_CHANGED != 0 {
            let modifiers = process.wrapping_add(DAMAGE_MODIFIERS);
            e.call(MODIFIER_LIST_LOAD_GAME_BUFFER, &args![modifiers, buffer]);
        }
    });
}

// Typed from 00910a60
/// `LowProcess::Revert` of a buffer (engine map `Revert_ov2`): `BaseProcess`'s, the acquire data
/// released ([`release_acquire_data`]), `iNumberItemsActivate` cleared, the target cleared (slot
/// 0x12c), `fEssentialDownTimer` 0.0, `pItemBeingUsed` 0, the combat delay timer's float at +4 0.0
/// (`00910b10`, in place), `fDeathTime` 0.0, the flags byte 0, `fTrackedDamage` 0.0; the damage
/// modifiers reverted (`00937b30`) when the buffer's revert flags (its word at +0x2c) have their
/// change flag.
pub fn revert_buffer(e: &mut Engine, this: Ptr, buffer: u32) {
    let process = this.addr();
    typed_call!(
        FAMILY,
        0x008d_1070,
        base_process::revert_buffer(e, this, buffer)
    );
    typed_call!(FAMILY, 0x0090_70a0, release_acquire_data(e, this));
    e.mem
        .set_u32(process.wrapping_add(NUMBER_ITEMS_ACTIVATE), 0);
    set_target_slot(e, process, 0);
    e.mem.set_u32(process.wrapping_add(ESSENTIAL_DOWN_TIMER), 0);
    e.mem.set_u32(process.wrapping_add(ITEM_BEING_USED), 0);
    e.mem
        .set_u32(process.wrapping_add(COMBAT_DELAY_TIMER + 4), 0);
    e.mem.set_u32(process.wrapping_add(DEATH_TIME), 0);
    e.mem.set_u8(process.wrapping_add(PROCESS_FLAGS), 0);
    e.mem.set_u32(process.wrapping_add(TRACKED_DAMAGE), 0);
    if e.mem.u32(buffer.wrapping_add(0x2c)) & MODIFIERS_CHANGED != 0 {
        let modifiers = process.wrapping_add(DAMAGE_MODIFIERS);
        e.call(MODIFIER_LIST_REVERT, &args![modifiers]);
    }
}

// ---- Part 5: the current destination's reference, point and radius, the location callback, the
// object test and the procedures (combat, alarm, follow, the escort's follow, acquire, ambush and
// guard) ----

/// `TESPackage::GetLocationReference` (`00676140`; one stack word, the actor).
const PACKAGE_LOCATION_REFERENCE: u32 = 0x0067_6140;
/// `TESPackage::GetPackageRadiusActorToLocation` (`00678670`) and
/// `GetPackageRadiusActorToRefTarget` (`006787e0`) (two stack words, the actor and 0; in ST0).
const PACKAGE_RADIUS_TO_LOCATION: u32 = 0x0067_8670;
const PACKAGE_RADIUS_TO_TARGET: u32 = 0x0067_87e0;
/// The default destination radius (`float` 128.0) and the radius without a package target (`float`
/// 30.0).
const DEFAULT_DESTINATION_RADIUS: u32 = 0x0101_e704;
const DEFAULT_TARGET_RADIUS: u32 = 0x0101_8f5c;
/// The process's slot 0x514 on the low processes (`008041a0`): `pGenericLocation`.
const SLOT_514_BODY: u32 = 0x0080_41a0;
/// The slots holding the null answer (`00acbb70`) and the false test (`0047c850`) on the low
/// processes.
const ZERO_BODY: u32 = 0x00ac_bb70;
const FALSE_BODY: u32 = 0x0047_c850;
/// The low processes' bodies of the slots 0x298 (`ProcessFollow`), 0x29c (`ProcessPursue`), 0x33c
/// (`EnterCombat`), 0x80c (`CheckIfHasObject`) and the dispatch family's 0x28
/// (`ComputeLastTimeProcessed`).
const FOLLOW_BODY: u32 = 0x0090_9de0;
const PURSUE_BODY: u32 = 0x0090_dc60;
const ENTER_COMBAT_BODY: u32 = 0x0090_dc10;
const CHECK_IF_HAS_OBJECT_BODY: u32 = 0x0090_ac40;
const COMPUTE_LAST_TIME_PROCESSED_BODY: u32 = 0x0090_7650;

/// A package's target (`00671d10`: its word at +0x30).
#[inline]
fn package_target(e: &Engine, package: u32) -> u32 {
    e.mem.u32(package.wrapping_add(0x30))
}

/// A package's location (`0055b980`: its word at +0x2c).
#[inline]
fn package_location(e: &Engine, package: u32) -> u32 {
    e.mem.u32(package.wrapping_add(0x2c))
}

/// A package target's kind (`00519b00`: its byte at +0).
#[inline]
fn target_kind(e: &Engine, target: u32) -> u8 {
    e.mem.u8(target)
}

/// A package location's reference (`PackageLocation::GetLocReference`, `0067f390`): its word at +8
/// when its kind byte is 0.
#[inline]
fn location_reference(e: &Engine, location: u32) -> u32 {
    if e.mem.u8(location) == 0 {
        e.mem.u32(location.wrapping_add(8))
    } else {
        0
    }
}

/// The package location's reference, 0 without a location.
fn package_location_reference(e: &Engine, package: u32) -> u32 {
    match package_location(e, package) {
        0 => 0,
        location => location_reference(e, location),
    }
}

/// `TESPackage::IsInterruptPackage` (`00678610`): the procedure byte (`0041ca90`) less 0x12 picks
/// the answer from the byte map `0067865c`: the procedures 0x12 to 0x24 but 0x1a and 0x1e.
fn is_interrupt_package(e: &Engine, package: u32) -> bool {
    matches!(procedure(e, package).wrapping_sub(0x12), 0..=7 | 9..=11 | 13..=18)
}

/// The actor's extra package, its running index and its target (`ExtraDataList::GetPackageExtra`,
/// `GetPackageExtraIndex` and `GetPackageExtraTarget` of the actor's extra data list), which stand
/// for a missing or interrupt package.
fn extra_package(e: &mut Engine, actor: u32) -> (u32, u32, u32) {
    let extra = actor.wrapping_add(EXTRA_LIST);
    let package = typed_call!(
        extra_data::FAMILY,
        0x0041_cb10,
        extra_data::packages::package(e, extra)
    );
    let index = typed_call!(
        extra_data::FAMILY,
        0x0041_cb40,
        extra_data::packages::package_index(e, extra)
    ) as u32;
    let target = typed_call!(
        dispatch::FAMILY,
        0x0041_cb70,
        dispatch::extra::package_target(e, Ptr::new(extra))
    );
    (package, index, target)
}

/// The process's slot 0x514: `pGenericLocation` in place when the slot holds `008041a0`.
pub(super) fn process_slot_514(e: &mut Engine, process: u32) -> u32 {
    if slot_target(e, process, 0x514) == SLOT_514_BODY {
        e.mem.u32(process.wrapping_add(GENERIC_LOCATION))
    } else {
        e.vcall(process, 0x514, &[]).u32()
    }
}

/// The actor's process's slot 0x514, 0 without a process (`008d8520`: the actor's word at +0x68).
fn actor_slot_514(e: &mut Engine, actor: u32) -> u32 {
    match e.mem.u32(actor.wrapping_add(0x68)) {
        0 => 0,
        process => process_slot_514(e, process),
    }
}

/// How `GetCurrentDestinationReference` and `GetCurrentDestinationCoordinate` read a procedure (the
/// byte maps `0090ec2c` and `0090f0a0`, the same).
enum Goes {
    /// The package location (`0`, `4`, `5`, `7`, `50`).
    Location,
    /// The target, else the actor.
    TargetOrActor,
    /// The actor target's own package's location (`27`).
    TargetsLocation,
    /// The location when `00901c50` holds, else a target (`47`).
    LocationOrTarget,
    /// The location, else another (`54`).
    LocationOrOther,
    /// The target as it is.
    Keep,
}

fn goes(procedure: u32) -> Goes {
    match procedure {
        0 | 4 | 5 | 7 | 50 => Goes::Location,
        1 | 2 | 3 | 6 | 8 | 9 | 13 | 14 | 15 | 28 | 30 | 38 | 42 | 44 => Goes::TargetOrActor,
        27 => Goes::TargetsLocation,
        47 => Goes::LocationOrTarget,
        54 => Goes::LocationOrOther,
        _ => Goes::Keep,
    }
}

/// The current package, target and running index the destinations start from: without `keep`, a
/// missing or interrupt package is the actor's extra one, with its index and target.
fn destination_start(e: &mut Engine, process: u32, actor: u32, keep: u8) -> (u32, u32, u32) {
    let package = current_package(e, process);
    let target = e.mem.u32(process.wrapping_add(TARGET));
    let index = procedure_index_running(e, process);
    if keep == 0 && (package == 0 || is_interrupt_package(e, package)) {
        return extra_package(e, actor);
    }
    (package, index, target)
}

// Typed from 0090e970
/// `LowProcess::GetCurrentDestinationReference` (engine map): where the running procedure goes, as
/// a reference ([`Goes`]): the package location's reference, else the actor's process's slot
/// 0x514, else the actor; the target, else the actor; for an actor target its current package's
/// location reference; with `00901c50` the location's reference, else the actor's process's target
/// (slot 0x128), its slot 0x514, the actor; the location's reference (the target without one), its
/// slot 0x514, the actor. 0 without a package or for a package type -1; past 0x36 the target.
pub fn current_destination_reference(e: &mut Engine, this: Ptr, actor: u32, keep: u8) -> u32 {
    let (package, index, mut target) = destination_start(e, this.addr(), actor, keep);
    if package == 0 || package_kind(e, package) == u32::MAX {
        return 0;
    }
    let procedure = listed_procedure(e, package_kind(e, package), index);
    if procedure > PROCEDURE_DONE {
        return target;
    }
    let or_slot_or_actor = |e: &mut Engine, found: u32| match found {
        0 => match actor_slot_514(e, actor) {
            0 => actor,
            other => other,
        },
        found => found,
    };
    match goes(procedure) {
        Goes::Location => {
            let found = package_location_reference(e, package);
            target = or_slot_or_actor(e, found);
        }
        Goes::TargetOrActor => {
            if target == 0 {
                target = actor;
            }
        }
        Goes::TargetsLocation => {
            if target != 0 && e.vcall(target, 0x100, &[]).bool() {
                let current = typed_call!(
                    ai_queries::FAMILY,
                    0x0093_44a0,
                    ai_queries::queries::current_package(e, target)
                );
                if current != 0 {
                    target = e
                        .call(PACKAGE_LOCATION_REFERENCE, &args![current, target])
                        .u32();
                }
            }
        }
        Goes::LocationOrTarget => {
            if location_first(e, package) && package_location(e, package) != 0 {
                target = package_location_reference(e, package);
            } else {
                let process = e.mem.u32(actor.wrapping_add(0x68));
                if process != 0 {
                    target = target_slot(e, process);
                    if target == 0 {
                        target = process_slot_514(e, process);
                    }
                    if target == 0 {
                        target = actor;
                    }
                }
            }
        }
        Goes::LocationOrOther => {
            if package_location(e, package) != 0 {
                target = package_location_reference(e, package);
            }
            target = or_slot_or_actor(e, target);
        }
        Goes::Keep => {}
    }
    target
}

/// A reference's position (its slot 0x1f4's point), as three words.
fn position_of(e: &mut Engine, reference: u32) -> [u32; 3] {
    let at = e.vcall(reference, 0x1f4, &[]).u32();
    point_at(e, at)
}

fn point_at(e: &Engine, at: u32) -> [u32; 3] {
    [0u32, 4, 8].map(|offset| e.mem.u32(at.wrapping_add(offset)))
}

/// The package location's point for `reference` (`TESPackage::GetLocationCoord` into a local).
fn location_point(e: &mut Engine, package: u32, reference: u32) -> [u32; 3] {
    e.with_stack(12, |e, local| {
        let at = e
            .call(GET_LOCATION_COORD, &args![package, local, reference])
            .u32();
        point_at(e, at)
    })
}

// Typed from 0090ec70
/// `LowProcess::GetCurrentDestinationCoordinate` (Xbox PDB): where the running procedure goes, as a
/// point written at `out` (answered): the zero point without a package or for a package type -1;
/// by [`Goes`]: the package location's point, else the actor's position; the target's, else the
/// actor's; the actor's, or an actor target's current package's location point; the location's
/// point when `00901c50` holds, else the package target's reference's position, else the actor's;
/// for a package of procedure 6 (without `keep`) the location's point or the actor's start
/// location, else the target's or the actor's position.
pub fn current_destination_coordinate(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    actor: Ptr,
    keep: u8,
) -> Ptr {
    let actor = actor.addr();
    let mut point = point_at(e, ZERO_POINT);
    let (package, index, target) = {
        let process = this.addr();
        let package = current_package(e, process);
        let target = e.mem.u32(process.wrapping_add(TARGET));
        let index = procedure_index_running(e, process);
        // Unlike the reference, a missing package is not replaced.
        if keep == 0 && package != 0 && is_interrupt_package(e, package) {
            extra_package(e, actor)
        } else {
            (package, index, target)
        }
    };
    if package != 0 && package_kind(e, package) != u32::MAX {
        let target_or_actor = if target != 0 { target } else { actor };
        match goes(listed_procedure(e, package_kind(e, package), index)) {
            Goes::Location => {
                point = if package_location(e, package) != 0 {
                    location_point(e, package, actor)
                } else {
                    position_of(e, actor)
                };
            }
            Goes::TargetOrActor => point = position_of(e, target_or_actor),
            Goes::TargetsLocation => {
                point = position_of(e, actor);
                if target != 0 && e.vcall(target, 0x100, &[]).bool() {
                    let current = typed_call!(
                        ai_queries::FAMILY,
                        0x0093_44a0,
                        ai_queries::queries::current_package(e, target)
                    );
                    if current != 0 {
                        point = location_point(e, current, target);
                    }
                }
            }
            Goes::LocationOrTarget => {
                let reference = match package_target(e, package) {
                    0 => 0,
                    package_target => target_reference(e, package_target),
                };
                point = if location_first(e, package) && package_location(e, package) != 0 {
                    location_point(e, package, actor)
                } else if reference != 0 {
                    position_of(e, reference)
                } else {
                    position_of(e, actor)
                };
            }
            Goes::LocationOrOther => {
                point = if keep == 0 && procedure(e, package) == 6 {
                    if package_location(e, package) != 0 {
                        location_point(e, package, actor)
                    } else {
                        let at = typed_call!(
                            cell_refs::FAMILY,
                            0x0056_add0,
                            cell_refs::refr_members::package_start_location_coord(e, actor)
                        );
                        point_at(e, at)
                    }
                } else {
                    position_of(e, target_or_actor)
                };
            }
            Goes::Keep => {}
        }
    }
    for (offset, word) in [0u32, 4, 8].into_iter().zip(point) {
        e.mem.set_u32(out.addr().wrapping_add(offset), word);
    }
    out
}

/// How `GetCurrentDestinationRadius` reads a procedure (the byte map `0090f87c`).
enum Radius {
    /// The package location's radius (`0`, `50`).
    Location,
    /// The package target's radius (`1` to `3`, `6` to `8`, `13` to `15`, `30`).
    Target,
    /// The default, after the reads the exe makes for a radius it never uses (`47`).
    Unread,
    /// The default.
    Default,
}

fn radius_case(procedure: u32) -> Radius {
    match procedure {
        0 | 50 => Radius::Location,
        1..=3 | 6..=8 | 13..=15 | 30 => Radius::Target,
        47 => Radius::Unread,
        _ => Radius::Default,
    }
}

// Typed from 0090f670
/// `LowProcess::GetCurrentDestinationRadius` (engine map): 128.0, or with a current package (slot
/// 0x22c, asked before each use as the exe asks) by its running procedure ([`Radius`]) the package's
/// radius to its location (`00678670`) or to its target (`006787e0`), each stored as a float; for
/// the procedure 47 the exe works out a radius it never reads: only its calls are made (the
/// package's count `00676280` when the location is used).
pub fn current_destination_radius(e: &mut Engine, this: Ptr, actor: u32) -> f32 {
    let process = this.addr();
    let mut radius = x87_quiet_bits(e.mem.u32(DEFAULT_DESTINATION_RADIUS));
    if current_package(e, process) == 0 {
        return f32::from_bits(radius);
    }
    let package = current_package(e, process);
    let kind = package_kind(e, package);
    let index = procedure_index_running(e, process);
    let procedure = listed_procedure(e, kind, index);
    if procedure > 0x32 {
        return f32::from_bits(radius);
    }
    match radius_case(procedure) {
        Radius::Location => {
            let package = current_package(e, process);
            if package_location(e, package) != 0 {
                let package = current_package(e, process);
                let value = e
                    .call(PACKAGE_RADIUS_TO_LOCATION, &args![package, actor, 0u32])
                    .st0;
                radius = x87_store32(value);
            }
        }
        Radius::Target => {
            let package = current_package(e, process);
            if package_target(e, package) != 0 {
                let package = current_package(e, process);
                let value = e
                    .call(PACKAGE_RADIUS_TO_TARGET, &args![package, actor, 0u32])
                    .st0;
                radius = x87_store32(value);
            }
        }
        Radius::Unread => {
            current_package(e, process);
            let package = current_package(e, process);
            if location_first(e, package) {
                let package = current_package(e, process);
                if package_location(e, package) != 0 {
                    let package = current_package(e, process);
                    e.call(PACKAGE_COUNT_FOR, &args![package, actor]);
                }
            }
        }
        Radius::Default => {}
    }
    f32::from_bits(radius)
}

/// `pObjectForLocation` (+0x88) and `eFormType` (+0x8c), what the location search looks for.
const OBJECT_FOR_LOCATION: u32 = 0x88;
const FORM_TYPE_FOR_LOCATION: u32 = 0x8c;
/// A reference's form flag 0x4000 (`004077c0`, in place).
const FORM_FLAG_4000: u32 = 0x4000;
/// `__RTDynamicCast`'s type descriptors of `BaseProcess` and `LowProcess`.
const TYPE_BASE_PROCESS: u32 = 0x0118_a6b8;
const TYPE_LOW_PROCESS: u32 = 0x011a_364c;
/// `TESForm::MatchesPackageObjectType` (`00679e00`, `cdecl`, two stack words: the form and the type;
/// its `AL`).
const FORM_MATCHES_OBJECT_TYPE: u32 = 0x0067_9e00;
/// The inventory's item count (`00575590`) and item at an index (`005754a0`) (`thiscall` on a
/// reference, two stack words), the item's worn test (`004bddd0`, one stack word) and its deleting
/// destructor (`004459e0`, one stack word).
const REFERENCE_ITEM_COUNT: u32 = 0x0057_5590;
const REFERENCE_ITEM_AT: u32 = 0x0057_54a0;
const ITEM_WORN: u32 = 0x004b_ddd0;
const ITEM_DELETE: u32 = 0x0044_59e0;
/// The list add (`00905820`, `thiscall` on the list, one stack word: the item's address).
const OBJECT_LIST_ADD: u32 = 0x0090_5820;
/// The base form type whose references the searches walk like actors (a container).
const CONTAINER_FORM_TYPE: u8 = 0x1b;

/// Marks a reference targeted (`SetTargeted(1)`: its flag 0x40000, in place).
fn set_targeted(e: &mut Engine, reference: u32) {
    let at = reference.wrapping_add(8);
    let flags = e.mem.u32(at);
    e.mem.set_u32(at, flags | TARGETED);
}

/// Adds an item to a list (`00905820`, the item through a local).
fn list_add(e: &mut Engine, list: u32, item: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), item);
        e.call(OBJECT_LIST_ADD, &args![list, local]);
    });
}

/// Marks a reference targeted and adds it to `TempLocList`.
fn add_targeted(e: &mut Engine, process: u32, reference: u32) {
    set_targeted(e, reference);
    list_add(e, process.wrapping_add(TEMP_LOCATIONS_LIST), reference);
}

/// Whether a form matches the package object type `kind` (`00679e00`).
fn matches_object_type(e: &mut Engine, form: u32, kind: u32) -> bool {
    e.call(FORM_MATCHES_OBJECT_TYPE, &args![form, kind]).bool()
}

// Typed from 0090e660
/// The reference callback `GetLocationForPackage` hands to `EnumReferencesCloseToPoint` (answers
/// `false` to go on; `true` only without an actor or a `LowProcess`): skips a null reference, one
/// with the form flag 0x20 or 0x800 or that `004077c0` holds for, and, when the actor's slot 0x1a0
/// holds, one [`actor_p2_speed::may_use_reference`] refuses. The reference is taken into
/// `TempLocList` (targeted) when its base form matches `eFormType` or is `pObjectForLocation` (and
/// its slot 0x22c is false), or when neither is set. An actor other than the player, or a
/// container, also offers each unworn item of its inventory: one whose object matches the type, is
/// the object, or any when the type, `pObjecttoAcquire` and the object are unset, takes the
/// reference in again; each item is deleted.
pub fn location_callback(e: &mut Engine, reference: u32, actor: u32) -> bool {
    if reference == 0 {
        return false;
    }
    // The form flags 0x20 (`00440d80`), 0x4000 and 0x800 (`00440da0`), all in place.
    if e.mem.u32(reference.wrapping_add(8)) & (0x20 | FORM_FLAG_4000 | 0x800) != 0 {
        return false;
    }
    if e.vcall(actor, 0x1a0, &args![0u32]).bool()
        && !typed_call!(
            FAMILY,
            0x0088_59e0,
            actor_p2_speed::may_use_reference(e, Ptr::new(actor), Ptr::new(reference))
        )
    {
        return false;
    }
    if actor == 0 {
        return true;
    }
    let process = e.mem.u32(actor.wrapping_add(0x68));
    let process = base_process::runtime_cast(e, process, TYPE_BASE_PROCESS, TYPE_LOW_PROCESS);
    if process == 0 {
        return true;
    }
    let is_actor = e.vcall(reference, 0x100, &[]).bool();
    let base_form = e.mem.u32(reference.wrapping_add(BASE_FORM));
    let form_type = e.mem.u8(base_form.wrapping_add(4));
    let wanted = |e: &Engine| e.mem.u32(process.wrapping_add(FORM_TYPE_FOR_LOCATION));
    let object = |e: &Engine| e.mem.u32(process.wrapping_add(OBJECT_FOR_LOCATION));
    let takes = (wanted(e) != 0 && matches_object_type(e, base_form, wanted(e)))
        || (object(e) != 0 && object(e) == e.mem.u32(reference.wrapping_add(BASE_FORM)));
    if takes {
        if !e.vcall(reference, 0x22c, &args![0u32]).bool() {
            add_targeted(e, process, reference);
        }
    } else if wanted(e) == 0 && object(e) == 0 {
        add_targeted(e, process, reference);
    }
    let player = e.mem.u32(PLAYER);
    if !((is_actor && reference != player) || form_type == CONTAINER_FORM_TYPE) {
        return false;
    }
    let count = e
        .call(REFERENCE_ITEM_COUNT, &args![reference, 0u32, 1u32])
        .i32();
    for index in 0..count.max(0) {
        let item = e
            .call(REFERENCE_ITEM_AT, &args![reference, index as u32, 0u32])
            .u32();
        if item == 0 {
            continue;
        }
        if !e.call(ITEM_WORN, &args![item, 0u32]).bool() {
            let item_object = |e: &Engine| e.mem.u32(item.wrapping_add(8));
            let matched = (wanted(e) != 0 && matches_object_type(e, item_object(e), wanted(e)))
                || item_object(e) == object(e)
                || (wanted(e) == 0
                    && e.mem.u32(process.wrapping_add(OBJECT_TO_ACQUIRE)) == 0
                    && object(e) == 0);
            if matched {
                add_targeted(e, process, reference);
            }
        }
        e.call(ITEM_DELETE, &args![item, 1u32]);
    }
    false
}

// Typed from 0090ac40
/// `LowProcess::CheckIfHasObject` (engine map): with a current package's target, whether the actor
/// has the object (`Actor::HasObjects`): for a reference target (kinds 0 and 3) the embedded
/// package's object reference's base form with its count (its word at +0xc), else none; for an
/// object (1) or object type (2) target that one, `count` times. Any other kind: no.
pub fn check_if_has_object(e: &mut Engine, this: Ptr, actor: u32, count: u32) -> bool {
    let process = this.addr();
    let package = current_package(e, process);
    let target = package_target(e, package);
    if target == 0 {
        return false;
    }
    let (form, kind, count, word) = match target_kind(e, target) {
        0 | 3 => {
            // The embedded package's target (`0044ddc0`: its word at +8, the process's at +0xc).
            let reference = e.mem.u32(process.wrapping_add(4 + 8));
            if reference == 0 {
                return false;
            }
            let word = e.mem.u32(reference.wrapping_add(0xc));
            let form = e.mem.u32(reference.wrapping_add(BASE_FORM));
            (form, 0, 1, word)
        }
        1 => (e.mem.u32(target.wrapping_add(4)), 0, count, 0),
        2 => (0, e.mem.u32(target.wrapping_add(4)), count, 0),
        _ => return false,
    };
    e.with_stack(4, |e, local| {
        typed_call!(
            FAMILY,
            0x0089_1db0,
            actor_p3::actor_has_objects(
                e,
                Ptr::new(actor),
                form,
                kind,
                count,
                word,
                word_as(local)
            )
        )
    })
}

/// The process's slot 0x298 with the actor and three words (`LowProcess::ProcessFollow` on the low
/// processes): that typed call when the slot holds it.
pub(super) fn follow_slot(e: &mut Engine, process: u32, actor: u32, words: [u32; 3]) {
    if slot_target(e, process, 0x298) == FOLLOW_BODY {
        typed_call!(
            FAMILY,
            0x0090_9de0,
            process_follow(
                e,
                Ptr::new(process),
                Ptr::new(actor),
                words[0],
                words[1],
                words[2]
            )
        );
    } else {
        e.vcall(process, 0x298, &args![actor, words[0], words[1], words[2]]);
    }
}

/// The process's slot 0x33c with `first`, `second`, nine zeros, 1 and 0 ([`enter_combat`] on the
/// low processes: the first's slot 0x424).
fn enter_combat_slot(e: &mut Engine, process: u32, first: u32, second: u32) {
    enter_combat_words(e, process, [first, second, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]);
}

/// A process's slot 0x28 (`ComputeLastTimeProcessed`, the dispatch family's `00907650`, on every
/// process class): that typed call when the slot holds it.
pub(super) fn compute_last_time_processed_slot(e: &mut Engine, process: u32) {
    if slot_target(e, process, 0x28) == COMPUTE_LAST_TIME_PROCESSED_BODY {
        typed_call!(
            dispatch::FAMILY,
            0x0090_7650,
            dispatch::refs::compute_last_time_processed(e, Ptr::new(process))
        );
    } else {
        e.vcall(process, 0x28, &[]);
    }
}

/// The player's two wake fields (`005c1a00` in place: the word at +0x654 and the byte at +0x658),
/// the combat rounds' setting (`011cd6cc`, an integer read as a float through `00403e20`: its
/// value at +4) and their factor (`double`).
const PLAYER_WAKE_WORD: u32 = 0x654;
const PLAYER_WAKE_BYTE: u32 = 0x658;
const COMBAT_ROUNDS_SETTING: u32 = 0x011c_d6cc;
const COMBAT_ROUNDS_FACTOR: u32 = 0x0101_db80;
/// The player's byte at +0x20c, which keeps a sleeping or resting player from being woken.
const PLAYER_BYTE_20C: u32 = 0x20c;

/// Whether an actor is dead: its slot 0x22c with 0.
fn actor_dead(e: &mut Engine, actor: u32) -> bool {
    e.vcall(actor, 0x22c, &args![0u32]).bool()
}

/// `00493bb0` in place: the actor's byte at +0x104.
#[inline]
fn byte_104(e: &Engine, actor: u32) -> bool {
    e.mem.u8(actor.wrapping_add(0x104)) != 0
}

/// The process's target as an `Actor` (`__RTDynamicCast`).
fn target_actor(e: &mut Engine, process: u32) -> u32 {
    let target = e.mem.u32(process.wrapping_add(TARGET));
    base_process::runtime_cast(e, target, TYPE_REFERENCE, ACTOR_TYPE)
}

// Typed from 0090d000
/// `LowProcess::ProcessCombat` (engine map): without a target the package's (slot 0x8c); a target
/// the current package's slot 0x144 refuses hands over to the follow (slot 0x298). A sleeping or
/// resting player target (its byte at +0x20c clear) is woken (`005c1a00(0, 1)`) and the procedure
/// moves back (slot 0x288). Otherwise up to the setting's rounds (`_ftol2` of it times the factor)
/// run while the actor lives: its slot 0x438; while `00493bb0` holds, an actor target gets the actor
/// as its current target and, alive, enters combat with it (its process's slot 0x33c, unless
/// `00493bb0` holds for it) and runs its slot 0x438. A fought round makes the target's process run
/// its slot 0x28.
pub fn process_combat(e: &mut Engine, this: Ptr, actor: u32) {
    let process = this.addr();
    if e.mem.u32(process.wrapping_add(TARGET)) == 0 {
        set_target_for_package_slot(e, process, actor);
    }
    if e.mem.u32(process.wrapping_add(TARGET)) != 0 {
        let package = current_package(e, process);
        if !e.vcall(package, 0x144, &args![actor, 0u32]).bool() {
            follow_slot(e, process, actor, [0, 0x101, 0]);
            return;
        }
    }
    let player = e.mem.u32(PLAYER);
    if e.mem.u32(process.wrapping_add(TARGET)) == player
        && movement::sleeping(e, player)
        && e.mem.u8(e.mem.u32(PLAYER).wrapping_add(PLAYER_BYTE_20C)) == 0
    {
        let player = e.mem.u32(PLAYER);
        e.mem.set_u32(player.wrapping_add(PLAYER_WAKE_WORD), 0);
        e.mem.set_u8(player.wrapping_add(PLAYER_WAKE_BYTE), 1);
        add_to_procedure_index_running_slot(e, process, actor, u32::MAX);
        return;
    }
    let setting = x87_load32(e.mem.u32(COMBAT_ROUNDS_SETTING.wrapping_add(4)));
    let mut rounds = truncate(e, x87_mul(setting, e.mem.f64(COMBAT_ROUNDS_FACTOR)));
    let mut target = 0;
    let mut fought = false;
    while rounds != 0 {
        if actor_dead(e, actor) {
            break;
        }
        e.vcall(actor, 0x438, &[]);
        if !byte_104(e, actor) {
            break;
        }
        target = target_actor(e, process);
        if target != 0 {
            typed_call!(
                FAMILY,
                0x0088_1620,
                actor_core_packages::set_current_target(e, word_as(target), actor)
            );
            if !actor_dead(e, target) {
                if !byte_104(e, target) {
                    let other = e.mem.u32(target.wrapping_add(0x68));
                    enter_combat_slot(e, other, target, actor);
                }
                e.vcall(target, 0x438, &[]);
                fought = true;
            }
        }
        rounds = rounds.wrapping_sub(1);
    }
    if fought {
        let other = e.mem.u32(target.wrapping_add(0x68));
        compute_last_time_processed_slot(e, other);
    }
}

/// `__RTDynamicCast`'s descriptors of `TESPackage` and `AlarmPackage`, `TESClass::IsGuard`
/// (`005f6e60`, in place: the class's byte at +0x54 has bit 2), the alarm package's list
/// (`006130e0`, in place: its first node, at +0x80 of the package) and the distance past which a
/// guard leaves the alarm (`double` 3500.0).
const TYPE_PACKAGE: u32 = 0x0118_46a0;
const TYPE_ALARM_PACKAGE: u32 = 0x011a_39c8;
const CLASS_FLAGS: u32 = 0x54;
const ALARM_PACKAGE_LIST: u32 = 0x80;
const ALARM_GUARD_DISTANCE: u32 = 0x0108_8f48;

// Typed from 0090d240
/// `LowProcess::ProcessAlarm` (engine map): only for an `AlarmPackage`. A non-guard walks the
/// package's list until an empty node: an item whose word at +4 is at most 2 and whose reference
/// (+0xc) the actor should attack (`GetShouldAttackActor`) is found (for larger words the exe tests
/// a local that is always 0 first, so nothing is asked); found, the follow (slot 0x298) and combat
/// (slot 0x33c); not found, the procedure moves by 3. A guard moves it by 1, pursues (slot 0x29c)
/// and, farther than 3500 from the player in the player's (set) world space, ends its interrupt
/// package.
pub fn process_alarm(e: &mut Engine, this: Ptr, actor: u32) {
    let process = this.addr();
    let current = current_package(e, process);
    let package = base_process::runtime_cast(e, current, TYPE_PACKAGE, TYPE_ALARM_PACKAGE);
    if package == 0 {
        return;
    }
    let class = typed_call!(
        FAMILY,
        0x0088_4350,
        actor_core_packages::class(e, Ptr::new(actor))
    );
    if e.mem.i8(class.wrapping_add(CLASS_FLAGS)) & 2 == 0 {
        let mut node = package.wrapping_add(ALARM_PACKAGE_LIST);
        let found = e.with_stack(4, |e, attack| {
            while node != 0 {
                let item = e.mem.u32(node);
                if item == 0 {
                    break;
                }
                let reference = e.mem.u32(item.wrapping_add(0xc));
                e.mem.set_u32(attack.addr(), 0);
                if e.mem.i32(item.wrapping_add(4)) <= 2
                    && typed_call!(
                        FAMILY,
                        0x008b_06d0,
                        actor_reactions::should_attack_actor(
                            e,
                            Ptr::new(actor),
                            Ptr::new(reference),
                            false,
                            word_as(attack),
                            false
                        )
                    )
                {
                    return true;
                }
                node = e.mem.u32(node.wrapping_add(4));
            }
            false
        });
        if found {
            follow_slot(e, process, actor, [0, 0x101, 0]);
            enter_combat_slot(e, process, actor, 0);
        } else {
            add_to_procedure_index_running_slot(e, process, actor, 3);
        }
        return;
    }
    add_to_procedure_index_running_slot(e, process, actor, 1);
    pursue_slot(e, process, actor, [0, 1, 0x101]);
    let player = e.mem.u32(PLAYER);
    let distance = e
        .call(REFERENCE_DISTANCE, &args![actor, player, 0u32, 0u32])
        .st0;
    // Not farther (or a NaN distance): no more.
    let farther = distance > e.mem.f64(ALARM_GUARD_DISTANCE);
    if !farther {
        return;
    }
    if world_space_of(e, player) == 0 {
        return;
    }
    let player_space = world_space_of(e, player);
    if player_space == world_space_of(e, actor) {
        typed_call!(
            FAMILY,
            0x0088_1680,
            actor_core_packages::end_interrupt_package(e, Ptr::new(actor), false)
        );
    }
}

/// The process's slot 0x29c with the actor and three words ([`process_pursue`] on the low
/// processes).
fn pursue_slot(e: &mut Engine, process: u32, actor: u32, words: [u32; 3]) {
    if slot_target(e, process, 0x29c) == PURSUE_BODY {
        typed_call!(
            FAMILY,
            0x0090_dc60,
            process_pursue(e, Ptr::new(process), actor, words[0], words[1], words[2])
        );
    } else {
        e.vcall(process, 0x29c, &args![actor, words[0], words[1], words[2]]);
    }
}

/// The player's follower tests (`00962720`, one stack word: the actor; its `AL`) and count
/// (`00962620`), the followers' limit (the integer setting `011cdad0`, its value at +4 through
/// `0043d4d0`), the package's follow flag (0x10000 of its flags, `008a6290`) and its clear
/// (`00674f30(0)`) and `CheckforNewPackage` (the process's slot 0x24, `0090a1a0` on the low
/// processes).
const PLAYER_FOLLOWER_TEST: u32 = 0x0096_2720;
const PLAYER_FOLLOWER_COUNT: u32 = 0x0096_2620;
const FOLLOW_LIMIT_SETTING: u32 = 0x011c_dad0;
const PACKAGE_FOLLOW_FLAG: u32 = 0x0001_0000;
const PACKAGE_SET_FOLLOW_FLAG: u32 = 0x0067_4f30;

/// Whether the current package is created (`00674d40`: its flag 0x800).
fn package_created(e: &Engine, package: u32) -> bool {
    e.mem.u32(package.wrapping_add(PACKAGE_FLAGS)) & PACKAGE_CREATED != 0
}

/// -1.0 as the float word the package's slot 0x13c takes.
fn minus_one(e: &Engine) -> u32 {
    x87_quiet_bits(e.mem.u32(MINUS_ONE_FLOAT))
}

/// The package's slot 0x13c with the actor, 0, -1.0 and 0 (whether the actor is near enough).
fn package_near(e: &mut Engine, package: u32, actor: u32) -> bool {
    let minus_one = minus_one(e);
    e.vcall(package, 0x13c, &args![actor, 0u32, minus_one, 0u32])
        .bool()
}

// Typed from 00909de0
/// `LowProcess::ProcessFollow` (Xbox PDB; three words unread): a current package with the follow
/// flag stops when the player's `00962720` holds for the actor, or when the player has as many
/// followers as the setting allows; below it the flag is cleared (`00674f30(0)`). Without a target
/// the package's (slot 0x8c). Without one still, or with a located package whose slot 0x13c holds
/// and whose procedure is 1, the procedure moves on (slot 0x288) and a created package is dropped
/// (slots 0x524 and 0x234, `CheckforNewPackage`). Otherwise the time delta is taken (its value
/// unread) and, once pathing is complete, a target farther than the package radius (`006787e0`;
/// compared only in one world space) becomes the path goal (its position, cell and world space).
pub fn process_follow(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
    let process = this.addr();
    let actor = actor.addr();
    if current_package(e, process) != 0 {
        let package = current_package(e, process);
        if e.mem.u32(package.wrapping_add(PACKAGE_FLAGS)) & PACKAGE_FOLLOW_FLAG != 0 {
            let player = e.mem.u32(PLAYER);
            if e.call(PLAYER_FOLLOWER_TEST, &args![player, actor]).bool() {
                return;
            }
            let count = e.call(PLAYER_FOLLOWER_COUNT, &args![player]).i32();
            if count >= e.mem.i32(FOLLOW_LIMIT_SETTING.wrapping_add(4)) {
                return;
            }
            let package = current_package(e, process);
            e.call(PACKAGE_SET_FOLLOW_FLAG, &args![package, 0u32]);
        }
    }
    let target = |e: &Engine| e.mem.u32(process.wrapping_add(TARGET));
    if target(e) == 0 {
        set_target_for_package_slot(e, process, actor);
    }
    let finished = target(e) == 0 || {
        let package = current_package(e, process);
        package_location(e, package) != 0 && {
            let package = current_package(e, process);
            package_near(e, package, actor) && {
                let package = current_package(e, process);
                procedure(e, package) == 1
            }
        }
    };
    if finished {
        add_to_procedure_index_running_slot(e, process, actor, 1);
        let package = current_package(e, process);
        if package_created(e, package) {
            clear_current_data_slot(e, process, actor);
            clear_current_package_slot(e, process);
            e.vcall(process, 0x24, &args![actor, 0u32]);
        }
        return;
    }
    typed_call!(FAMILY, 0x0090_7260, get_time_delta(e, this, actor));
    let package = current_package(e, process);
    let radius = e
        .call(PACKAGE_RADIUS_TO_TARGET, &args![package, actor, 0u32])
        .st0;
    let radius = x87_store32(radius);
    let actor_space = world_space_of(e, actor);
    let target_space = world_space_of(e, target(e));
    if !(typed_call!(
        FAMILY,
        0x008b_3bb0,
        actor_pathing::is_pathing_complete(e, Ptr::new(actor))
    ) & 0xff
        != 0)
        || target(e) == 0
    {
        return;
    }
    if actor_space == target_space {
        let distance = e
            .call(REFERENCE_DISTANCE, &args![actor, target(e), 0u32, 0u32])
            .st0;
        // Within the radius (or a NaN): no new goal.
        let farther = x87_load32(radius) < distance;
        if !farther {
            return;
        }
    }
    let world_space = world_space_of(e, target(e));
    let cell = cell_of(e, target(e));
    let position = e.vcall(target(e), 0x1f4, &[]).u32();
    typed_call!(
        FAMILY,
        0x008b_3690,
        actor_pathing::set_pathfinding_goal_ov2(
            e,
            Ptr::new(actor),
            position,
            cell,
            world_space,
            word_as(x87_quiet_bits(radius)),
            0u32
        )
    );
}

/// `TESPackage::SetPackType` (`00670fc0`), `SetLocation` (`00671d30`), the escort package's follow
/// distance (`006784c0`), the location's distance (`0067f1f0`), `SetTarget` (`00672fc0`), the package
/// target's `SetTargType` (`006800b0`) and the copy of the escort package's flags (`0067a1b0`).
/// The package's flags 2 and 4 (`00826b40`, `00826b90` with 1)
/// and its word at +0x18 (`00984f60`) are set in place.
const PACKAGE_SET_PACK_TYPE: u32 = 0x0067_0fc0;
const PACKAGE_SET_LOCATION: u32 = 0x0067_1d30;
const PACKAGE_ESCORT_FOLLOW_DISTANCE: u32 = 0x0067_84c0;
const LOCATION_SET_DISTANCE: u32 = 0x0067_f1f0;
const PACKAGE_SET_TARGET: u32 = 0x0067_2fc0;
const PACKAGE_TARGET_SET_KIND: u32 = 0x0068_00b0;
const PACKAGE_COPY_FLAGS: u32 = 0x0067_a1b0;

/// A process's slot 0x710 ([`save_package_to_extra_data`] on every class but `BaseProcess`).
fn save_package_slot(e: &mut Engine, process: u32, actor: u32) {
    if slot_target(e, process, 0x710) == 0x0091_30f0 {
        typed_call!(
            FAMILY,
            0x0091_30f0,
            save_package_to_extra_data(e, Ptr::new(process), Ptr::new(actor))
        );
    } else {
        e.vcall(process, 0x710, &args![actor]);
    }
}

// Typed from 00908cd0
/// `LowProcess::CreateFollowforEscort` (engine map; the third word unread): for a target actor
/// that is neither `actor` nor the player: the actor's slot 0x418 when its slot 0x214 answers
/// something; a new package (`CreatePackage(1)`) of type 1 with the two setters at 1, the current
/// package's location (its distance the escort package's follow distance) and target, `00984f60(6)`,
/// its target of kind 0 for `actor` (the reference in place, `00680110`) with the escort package
/// target's word at +8 (in place, `00403550`), and `0067a1b0(escort)`. The target's process runs
/// its slot 0x28 and saves the package (slot 0x710); `actor` follows (`AddFollower`); the target's
/// slot 0x2f4 takes the package and its process's target becomes `actor` (slot 0x12c).
pub fn create_follow_for_escort(e: &mut Engine, this: Ptr, actor: u32, escort: u32, _unused: u32) {
    let process = this.addr();
    let target = target_actor(e, process);
    if target == actor || target == 0 || target == e.mem.u32(PLAYER) {
        return;
    }
    if e.vcall(actor, 0x214, &[]).u32() != 0 {
        e.vcall(actor, 0x418, &[]);
    }
    let package = typed_call!(
        forms::FAMILY,
        0x0067_0b90,
        forms::package::create_package(e, 1)
    );
    e.call(PACKAGE_SET_PACK_TYPE, &args![package, 1u32]);
    let flags = package.wrapping_add(PACKAGE_FLAGS);
    let set = e.mem.u32(flags) | 2;
    e.mem.set_u32(flags, set);
    let set = e.mem.u32(flags) | 4;
    e.mem.set_u32(flags, set);
    let current = current_package(e, process);
    let location = package_location(e, current);
    e.call(PACKAGE_SET_LOCATION, &args![package, location]);
    let distance = e.call(PACKAGE_ESCORT_FOLLOW_DISTANCE, &args![escort]).u32();
    let location = package_location(e, package);
    e.call(LOCATION_SET_DISTANCE, &args![location, distance]);
    let current = current_package(e, process);
    let current_target = package_target(e, current);
    e.call(PACKAGE_SET_TARGET, &args![package, current_target]);
    e.mem.set_u32(package.wrapping_add(0x18), 6);
    let new_target = package_target(e, package);
    e.call(PACKAGE_TARGET_SET_KIND, &args![new_target, 0u32]);
    let new_target = package_target(e, package);
    if target_kind(e, new_target) == 0 {
        e.mem.set_u32(new_target.wrapping_add(4), actor);
    }
    let word = e.mem.u32(package_target(e, escort).wrapping_add(8));
    let new_target = package_target(e, package);
    e.mem.set_u32(new_target.wrapping_add(8), word);
    e.call(PACKAGE_COPY_FLAGS, &args![package, escort]);
    let other = e.mem.u32(target.wrapping_add(0x68));
    compute_last_time_processed_slot(e, other);
    save_package_slot(e, other, target);
    typed_call!(
        FAMILY,
        0x008b_c790,
        actor_p6b::add_follower(e, Ptr::new(actor), target)
    );
    e.vcall(target, 0x2f4, &args![package, 0u32, 1u32]);
    set_target_slot(e, other, actor);
}

/// The `TESObjectLIGH` descriptor, the light's flag 2 at +0xa8 (`0046f070`, in place), `GetInitialTargetCount`
/// (`00672930`) and 3600.0 (`float`), the time `ProcessActivateOneHour` gets.
const TYPE_LIGHT: u32 = 0x0118_3938;
const LIGHT_FLAGS: u32 = 0xa8;
const ONE_HOUR_SECONDS: u32 = 0x0108_4838;
/// A package's flag 4 (`0067efd0`, `IsMissable`) and its member at +0x38 (`0041d8a0`), a list node.
const PACKAGE_MISSABLE: u32 = 4;
const PACKAGE_LIST_NODE: u32 = 0x38;

/// The process's slot 0x80c ([`check_if_has_object`] on the low processes).
fn check_if_has_object_slot(e: &mut Engine, process: u32, actor: u32, count: u32) -> bool {
    if slot_target(e, process, 0x80c) == CHECK_IF_HAS_OBJECT_BODY {
        typed_call!(
            FAMILY,
            0x0090_ac40,
            check_if_has_object(e, Ptr::new(process), actor, count)
        )
    } else {
        e.vcall(process, 0x80c, &args![actor, count]).bool()
    }
}

// Typed from 00908f70
/// `LowProcess::ProcessAcquire` (Xbox PDB): without a target the package's (slot 0x8c). For a
/// package of procedure 8 or 0x10 with a target, the target's base form type may finish the step
/// (0x15, 0x1b, 0x1c, 0x20, 0x21, 0x24 to 0x27, 0x2a to 0x2d, 0x3b, 0x3c; a light 0x1e unless its
/// `0046f070` holds). Then, without a package target reference while the package is not missable,
/// the procedure moves by 2 (package type 0x1a) or 1; otherwise when the actor has the object
/// (slot 0x80c, the initial target count or 1) a package of procedure 3 whose slot 0x13c fails
/// starts over (slot 0x284 with 0), else the procedure moves by 2 (type 0x1a with no next node) or
/// 1, and a package of procedure 2 escorts (slot 0x7b4); without it, an actor of process level
/// below 2 gets `ProcessActivateOneHour(3600.0)` (slot 0x74), others `ProcessActivate(1)` (slot
/// 0x7c8).
pub fn process_acquire(e: &mut Engine, this: Ptr, actor: Ptr) {
    let process = this.addr();
    let actor = actor.addr();
    let step = |e: &mut Engine, delta: u32| {
        add_to_procedure_index_running_slot(e, process, actor, delta);
    };
    let target = |e: &Engine| e.mem.u32(process.wrapping_add(TARGET));
    let mut package_target_now = 0;
    if target(e) == 0 {
        set_target_for_package_slot(e, process, actor);
    }
    if target(e) != 0 {
        let package = current_package(e, process);
        package_target_now = package_target(e, package);
    }
    if target(e) != 0 {
        let package = current_package(e, process);
        let acquires = procedure(e, package) == 8 || {
            let package = current_package(e, process);
            procedure(e, package) == 0x10
        };
        if acquires {
            let base_form = e.mem.u32(target(e).wrapping_add(BASE_FORM));
            match e.mem.u8(base_form.wrapping_add(4)) {
                0x15 | 0x1b | 0x1c | 0x20 | 0x21 | 0x24..=0x27 | 0x2a..=0x2d | 0x3b | 0x3c => {
                    step(e, 1);
                    return;
                }
                0x1e => {
                    let base_form = e.mem.u32(target(e).wrapping_add(BASE_FORM));
                    let light =
                        base_process::runtime_cast(e, base_form, TYPE_BOUND_OBJECT, TYPE_LIGHT);
                    if light != 0 && e.mem.u32(light.wrapping_add(LIGHT_FLAGS)) & 2 == 0 {
                        step(e, 1);
                    }
                    return;
                }
                _ => {}
            }
        }
    }
    let has_reference = package_target_now != 0 && target_reference(e, package_target_now) != 0;
    if !has_reference && {
        let package = current_package(e, process);
        e.mem.u32(package.wrapping_add(PACKAGE_FLAGS)) & PACKAGE_MISSABLE == 0
    } {
        let package = current_package(e, process);
        step(
            e,
            if package_kind(e, package) == 0x1a {
                2
            } else {
                1
            },
        );
        return;
    }
    let package = current_package(e, process);
    let count = if package_target(e, package) != 0 {
        let package = current_package(e, process);
        initial_target_count(e, package)
    } else {
        1
    };
    if check_if_has_object_slot(e, process, actor, count) {
        let package = current_package(e, process);
        let near = package_near(e, package, actor);
        if !near && {
            let package = current_package(e, process);
            procedure(e, package) == 3
        } {
            set_procedure_index_running(e, process, 0);
        } else {
            let package = current_package(e, process);
            let last = package_kind(e, package) == 0x1a && {
                let package = current_package(e, process);
                let node = package.wrapping_add(PACKAGE_LIST_NODE);
                e.mem.u32(node.wrapping_add(4)) == 0
            };
            step(e, if last { 2 } else { 1 });
        }
        let package = current_package(e, process);
        if procedure(e, package) == 2 {
            escort_slot(e, process, actor);
        }
    } else if process_level(e, actor) < 2 {
        let hour = x87_quiet_bits(e.mem.u32(ONE_HOUR_SECONDS));
        e.vcall(process, 0x74, &args![actor, hour]);
    } else {
        activate_slot(e, process, actor, 1);
    }
}

/// `TESPackage::SetNeverRun` (`00674e70`, two stack words: the target and 1) and `FLT_MAX` as the
/// `double` the ambush compares the distance with.
const PACKAGE_SET_NEVER_RUN: u32 = 0x0067_4e70;
const FLOAT_MAX: u32 = 0x0102_31b0;

// Typed from 00910c80
/// `LowProcess::ProcessAmbushWait` (Xbox PDB), for the running package (slot 0x27c): without a
/// target, or with one of form flag 0x800, the procedure moves by 2; a target of form flag 0x20
/// marks the package never to run for it and moves it by 2; a target whose slot 0x22c (1) holds
/// while there is no acquire object marks the package. Otherwise, when the package's slot 0x13c
/// fails, it moves by -1; else, unless the distance to the target is exactly `FLT_MAX`, by 1 when
/// the package's slot 0x148 holds.
pub fn process_ambush_wait(e: &mut Engine, this: Ptr, actor: Ptr) {
    let process = this.addr();
    let actor = actor.addr();
    let package = running_package(e, process);
    let target = e.mem.u32(process.wrapping_add(TARGET));
    if target == 0 || e.mem.u32(target.wrapping_add(8)) & 0x800 != 0 {
        add_to_procedure_index_running_slot(e, process, actor, 2);
        return;
    }
    if e.mem.u32(target.wrapping_add(8)) & 0x20 != 0 {
        e.call(PACKAGE_SET_NEVER_RUN, &args![package, target, 1u32]);
        add_to_procedure_index_running_slot(e, process, actor, 2);
        return;
    }
    if e.vcall(target, 0x22c, &args![1u32]).bool()
        && e.mem.u32(process.wrapping_add(ACQUIRE_OBJECT)) == 0
    {
        let target = e.mem.u32(process.wrapping_add(TARGET));
        e.call(PACKAGE_SET_NEVER_RUN, &args![package, target, 1u32]);
        return;
    }
    if !package_near(e, package, actor) {
        add_to_procedure_index_running_slot(e, process, actor, u32::MAX);
        return;
    }
    let target = e.mem.u32(process.wrapping_add(TARGET));
    let distance = e
        .call(REFERENCE_DISTANCE, &args![actor, target, 0u32, 0u32])
        .st0;
    if x87_load32(x87_store32(distance)) == e.mem.f64(FLOAT_MAX) {
        return;
    }
    if e.vcall(package, 0x148, &args![actor, 0u32]).bool() {
        add_to_procedure_index_running_slot(e, process, actor, 1);
    }
}

/// `TESPackage::ComputeInitialTarget` (`006759e0`, one stack word: the actor) and the actor's mover's
/// test (`008b3b90`; its `AL`).
const PACKAGE_COMPUTE_INITIAL_TARGET: u32 = 0x0067_59e0;

/// The process's slot (0x20c the run-once package, 0x270 its instance data): 0 in place when it
/// holds `00acbb70` (the low processes').
fn zero_slot(e: &mut Engine, process: u32, slot: u32) -> u32 {
    if slot_target(e, process, slot) == ZERO_BODY {
        0
    } else {
        e.vcall(process, slot, &[]).u32()
    }
}

// Typed from 00912b00
/// `LowProcess::ProcessGuard` (Xbox PDB): the running instance data, or the run-once package's
/// (slot 0x270) when that package (slot 0x20c) has procedure 0xe; without any the running index
/// becomes -1 (slot 0x284). The guarded reference is the package's initial target (the actor
/// without one), or its extra data's reference pointer; when it is not the target (slot 0x128) it
/// becomes the target (slot 0x12c), the actor is added as its guard (`AddGuard`) and its slot 0x48
/// gets 0x80000000. Not running a run-once package (slot 0x35c) while the actor's slot 0x214 is 4
/// or 9, the data gets `006ecd40(0)` and the actor's slot 0x418 runs. Unless the actor's slot 0x4b4
/// holds: "near" is the package's slot 0x13c for a located package (the package's count asked
/// after, its answer unread), else whether the radius (the package target's integer, or 30.0)
/// exceeds the distance to the guarded reference; when pathing is complete and not near, or
/// `008b3b90` holds, the travel (slot 0x7f8) runs.
pub fn process_guard(e: &mut Engine, this: Ptr, actor: Ptr) {
    let process = this.addr();
    let actor = actor.addr();
    // The running instance data (`008d0430`, in place: the embedded package's word at +4).
    let mut data = e.mem.u32(process.wrapping_add(RUNNING_INSTANCE_DATA));
    if zero_slot(e, process, 0x20c) != 0 {
        let run_once = zero_slot(e, process, 0x20c);
        if procedure(e, run_once) == 0xe {
            data = zero_slot(e, process, 0x270);
        }
    }
    if data == 0 {
        set_procedure_index_running(e, process, u32::MAX);
        return;
    }
    let package = running_package(e, process);
    let initial = e
        .call(PACKAGE_COMPUTE_INITIAL_TARGET, &args![package, actor])
        .u32();
    let mut guarded = if initial != 0 { initial } else { actor };
    let pointer = typed_call!(
        extra_data::FAMILY,
        0x0041_c8d0,
        extra_data::cell_data::reference_pointer(e, guarded.wrapping_add(EXTRA_LIST))
    );
    if pointer != 0 {
        guarded = pointer;
    }
    if target_slot(e, process) != guarded {
        set_target_slot(e, process, guarded);
        typed_call!(
            extra_data::FAMILY,
            0x0042_1310,
            extra_data::rooms::add_guard(e, guarded.wrapping_add(EXTRA_LIST), actor)
        );
        e.vcall(guarded, 0x48, &args![0x8000_0000u32]);
    }
    let runs_run_once = if slot_target(e, process, 0x35c) == FALSE_BODY {
        false
    } else {
        e.vcall(process, 0x35c, &[]).bool()
    };
    if !runs_run_once
        && (e.vcall(actor, 0x214, &[]).u32() == 4 || e.vcall(actor, 0x214, &[]).u32() == 9)
    {
        e.call(SET_INSTANCE_DATA, &args![data, 0u32]);
        e.vcall(actor, 0x418, &[]);
        return;
    }
    if e.vcall(actor, 0x4b4, &[]).bool() {
        return;
    }
    let near = if package_location(e, package) != 0 {
        let near = package_near(e, package, actor);
        e.call(PACKAGE_COUNT_FOR, &args![package, actor]);
        near
    } else {
        let target = package_target(e, package);
        let radius = if target != 0 {
            x87_store32(f64::from(e.mem.i32(target.wrapping_add(8))))
        } else {
            x87_quiet_bits(e.mem.u32(DEFAULT_TARGET_RADIUS))
        };
        let distance = e
            .call(REFERENCE_DISTANCE, &args![actor, guarded, 0u32, 0u32])
            .st0;
        x87_load32(radius) > distance
    };
    if (typed_call!(
        FAMILY,
        0x008b_3bb0,
        actor_pathing::is_pathing_complete(e, Ptr::new(actor))
    ) & 0xff
        != 0
        && !near)
        || (typed_call!(
            FAMILY,
            0x008b_3b90,
            actor_pathing::is_pathing_failed(e, Ptr::new(actor))
        ) & 0xff
            != 0)
    {
        guard_travel_slot(e, process, actor, data);
    }
}

/// An `ObjectstoAcquire` entry's fields: its reference (+0), form (+4), the want and steal bytes
/// (+8, +9), its distance (+0x10) and state (+0x18).
const ACQUIRE_FORM: u32 = 4;
const ACQUIRE_WANT: u32 = 8;
const ACQUIRE_STEAL: u32 = 9;
const ACQUIRE_DISTANCE: u32 = 0x10;
const ACQUIRE_STATE: u32 = 0x18;
/// The running package's acquire flags (its word at +0x24: `008e30e0`, `008e3120`, `008e3100`).
const ACQUIRE_SELLS: u16 = 0x100;
const ACQUIRE_WANTED: u16 = 0x400;
const ACQUIRE_DANGEROUS: u16 = 0x200;
/// A form's value (`0048e8a0`), the process lists and their actor in high (`00970a20`, two stack
/// words), the base object (`004181e0`, in place: the base form), the AI form's sell-buys test
/// (`0047f600`, at +0x90 of the base object, one stack word), the key form (the global `011ca268`)
/// and the deleting destructor `007b3fa0`.
const FORM_VALUE: u32 = 0x0048_e8a0;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const PROCESS_LISTS_ACTOR_IN_HIGH: u32 = 0x0097_0a20;
const AI_FORM_SELLS_BUYS_ITEM: u32 = 0x0047_f600;
const AI_FORM: u32 = 0x90;
const KEY_FORM: u32 = 0x011c_a268;

/// `00566950` in place: the actor's byte at +0x18d.
#[inline]
fn byte_18d(e: &Engine, actor: u32) -> bool {
    e.mem.u8(actor.wrapping_add(0x18d)) != 0
}

/// A set actor whose byte at +0x18d is set.
fn flagged_actor(e: &Engine, actor: u32) -> bool {
    actor != 0 && byte_18d(e, actor)
}

/// The distance from the actor to a reference, truncated (`_ftol2`).
fn whole_distance(e: &mut Engine, actor: u32, reference: u32) -> u32 {
    let distance = e
        .call(REFERENCE_DISTANCE, &args![actor, reference, 0u32, 0u32])
        .st0;
    truncate(e, distance)
}

/// Whether an acquire entry stays (`EvaluateOrderAcquireList`'s judgement of an owned or actor
/// reference): an affordable living object may be bought from its seller (itself when its slot
/// 0x218 holds, else its owner's NPC in high), state 2 and its distance, when the running package
/// sells and the seller buys the form, unless `00493bb0` holds for the actor (dropped). Otherwise,
/// unless the owner actor is flagged: a non-actor is wanted when the package wants; a dead actor is
/// kept; a living one with its slot 0x218 is wanted and stolen by the package's flags. Wanted or
/// stolen: a non-actor gets state 4 when it was 1 (dropped when locked and the actor has no key)
/// or 3; an actor state 4 (wanted, unless `00493bb0`) or 5 (stolen from an unflagged owner, unless
/// `00493bb0` or the actor is flagged); the two bytes record it. Else an actor whose slot 0x21c
/// holds drops it, as does a non-actor or a reference with slot 0x218, or one the actor owns or a
/// flagged actor; a living unflagged owner actor's reference is kept at state 5.
fn evaluate_acquire_entry(
    e: &mut Engine,
    actor: u32,
    entry: u32,
    owner_actor: u32,
    (sells, wanted, dangerous): (bool, bool, bool),
    mut keep: bool,
) -> bool {
    let object = e.mem.u32(entry);
    let form = e.mem.u32(entry.wrapping_add(ACQUIRE_FORM));
    let mut handled = false;
    let price = e.call(FORM_VALUE, &args![form]).i32();
    if !actor_dead(e, object)
        && (typed_call!(
            FAMILY,
            0x0089_1d70,
            actor_p3::actor_get_gold_amount(e, Ptr::new(actor))
        ) as i32)
            >= price
    {
        let seller = if e.vcall(object, 0x218, &[]).bool() {
            object
        } else {
            let owner = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7790,
                crate::cell_refs::refr_ownership::owner(e, object)
            );
            let npc = base_process::runtime_cast(e, owner, TYPE_FORM, TYPE_NPC);
            if npc != 0 {
                e.call(
                    PROCESS_LISTS_ACTOR_IN_HIGH,
                    &args![PROCESS_LISTS, npc, 0u32],
                )
                .u32()
            } else {
                0
            }
        };
        if seller != 0 && sells {
            let base_object = e.mem.u32(seller.wrapping_add(BASE_FORM));
            if e.call(
                AI_FORM_SELLS_BUYS_ITEM,
                &args![base_object.wrapping_add(AI_FORM), form],
            )
            .bool()
            {
                if !byte_104(e, actor) {
                    e.mem.set_u32(entry.wrapping_add(ACQUIRE_STATE), 2);
                    let distance = whole_distance(e, actor, object);
                    e.mem
                        .set_u32(entry.wrapping_add(ACQUIRE_DISTANCE), distance);
                    handled = true;
                } else {
                    keep = false;
                }
            }
        }
    }
    if handled || flagged_actor(e, owner_actor) {
        return keep;
    }
    let (mut want, mut steal) = (false, false);
    if !e.vcall(object, 0x100, &[]).bool() {
        want = wanted;
    } else if actor_dead(e, object) {
        keep = true;
    } else if e.vcall(object, 0x218, &[]).bool() {
        want = wanted;
        steal = dangerous;
    }
    if (want || steal) && !flagged_actor(e, owner_actor) {
        let state = entry.wrapping_add(ACQUIRE_STATE);
        if !e.vcall(object, 0x100, &[]).bool() {
            if e.mem.u32(state) == 1 {
                e.mem.set_u32(state, 4);
                let has_key = e.with_stack(4, |e, local| {
                    let key = e.mem.u32(KEY_FORM);
                    typed_call!(
                        FAMILY,
                        0x0089_1db0,
                        actor_p3::actor_has_objects(
                            e,
                            Ptr::new(actor),
                            key,
                            0u32,
                            1u32,
                            0u32,
                            word_as(local)
                        )
                    )
                });
                if !has_key && e.call(GET_LOCK, &args![object]).u32() != 0 {
                    keep = false;
                }
            } else {
                e.mem.set_u32(state, 3);
            }
        } else if want {
            if !byte_104(e, actor) {
                e.mem.set_u32(state, 4);
            } else {
                keep = false;
            }
        } else if !byte_104(e, actor) && !byte_18d(e, actor) {
            if owner_actor == 0 || !byte_18d(e, owner_actor) {
                e.mem.set_u32(state, 5);
            }
        } else {
            keep = false;
        }
        e.mem
            .set_u8(entry.wrapping_add(ACQUIRE_WANT), u8::from(want));
        e.mem
            .set_u8(entry.wrapping_add(ACQUIRE_STEAL), u8::from(steal));
        return keep;
    }
    if e.vcall(actor, 0x21c, &[]).bool() {
        return false;
    }
    if !e.vcall(object, 0x100, &[]).bool() || e.vcall(object, 0x218, &[]).bool() {
        return false;
    }
    let owner = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7790,
        crate::cell_refs::refr_ownership::owner(e, object)
    );
    if owner == e.mem.u32(actor.wrapping_add(BASE_FORM)) || byte_18d(e, actor) {
        return false;
    }
    if owner_actor != 0 && !byte_18d(e, owner_actor) {
        e.mem.set_u32(entry.wrapping_add(ACQUIRE_STATE), 5);
        keep = true;
    }
    keep
}

// Typed from 00907d90
/// `LowProcess::EvaluateOrderAcquireList` (engine map): the running package's (slot 0x27c) three
/// acquire flags (none without a package); each entry of `TempObjectList` (an `ObjectstoAcquire`)
/// is kept by default, dropped for a flagged owner actor; an unowned or own non-actor reference only
/// gets its distance, the others are judged ([`evaluate_acquire_entry`]). Kept entries' references
/// are marked targeted and the entries moved to `ObjectList` (`00905820`); the others deleted
/// (`007b3fa0(1)`). The temporary list is emptied at the end (`00470470`).
pub fn evaluate_order_acquire_list(e: &mut Engine, this: Ptr, actor: u32) {
    let process = this.addr();
    let running = running_package(e, process);
    let flag =
        |e: &Engine, bit: u16| running != 0 && e.mem.u16(running.wrapping_add(0x24)) & bit != 0;
    let flags = (
        flag(e, ACQUIRE_SELLS),
        flag(e, ACQUIRE_WANTED),
        flag(e, ACQUIRE_DANGEROUS),
    );
    let mut node = process.wrapping_add(TEMP_OBJECT_LIST);
    while node != 0 {
        let entry = e.mem.u32(node);
        if entry == 0 {
            break;
        }
        let object = e.mem.u32(entry);
        let owner_actor = if e.vcall(object, 0x100, &[]).bool() {
            object
        } else {
            0
        };
        let mut keep = !flagged_actor(e, owner_actor);
        let own = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, object)
        ) == 0
            || {
                let owner = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7790,
                    crate::cell_refs::refr_ownership::owner(e, object)
                );
                owner == e.mem.u32(actor.wrapping_add(BASE_FORM))
            };
        if own && !e.vcall(object, 0x100, &[]).bool() {
            let distance = whole_distance(e, actor, object);
            e.mem
                .set_u32(entry.wrapping_add(ACQUIRE_DISTANCE), distance);
        } else {
            keep = evaluate_acquire_entry(e, actor, entry, owner_actor, flags, keep);
        }
        if keep {
            set_targeted(e, e.mem.u32(entry));
            list_add(e, process.wrapping_add(OBJECT_LIST), entry);
        } else if entry != 0 {
            e.call(DELETE_EMPTY_DESTRUCTOR, &args![entry, 1u32]);
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(process.wrapping_add(TEMP_OBJECT_LIST)))
    );
}

// ---- Part 6: the followers' update, the package's location as a reference, the patrol's travel
// step, the guard's travel, the escort, the activate procedure, the acquire callback and the
// missed packages ----

/// The new list's allocation (`00401000`, `cdecl`, one word: the size) and constructor
/// (`0096a2d0`), and the list's deleting destructor (`004702f0`, one stack word: 1).
const ALLOCATE: u32 = 0x0040_1000;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
/// `TESObjectREFR::RunScript` (`00565870`).
const REFERENCE_RUN_SCRIPT: u32 = 0x0056_5870;
/// The follower list's word in the followers extra (+0xc).
const FOLLOWER_LIST: u32 = 0xc;
/// The actor's linked reference (`00569b80`: `ExtraDataList::GetLinkedRef` of its extra list).
const ACTOR_LINKED_REFERENCE: u32 = 0x0056_9b80;
/// `TESDataHandler::EnumReferencesCloseToPoint` (`0046f280`, `thiscall` on the data handler, seven
/// stack words), the data handler, the acquire radius setting (`011cdebc`: its value at +4, read
/// through `00403e20`) and [`location_callback`]'s address.
const ENUM_REFERENCES_CLOSE_TO_POINT: u32 = 0x0046_f280;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const ACQUIRE_RADIUS_SETTING: u32 = 0x011c_debc;
const LOCATION_CALLBACK: u32 = 0x0090_e660;
/// The patrol's walk limit (`float` 64.0), the pathing location's constructor from a reference
/// (`006dcd70`) and destructor (`004ff7e0`) on 0x28 bytes, the door path length (`006d4eb0`,
/// `cdecl`, five words, in ST0) with its limit (`float` 4096.0).
const PATROL_WALK_DISTANCE: u32 = 0x0101_e6ec;
const PATHING_LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
const PATHING_LOCATION_SIZE: u32 = 0x28;
const TELEPORT_DOOR_PATH_LENGTH: u32 = 0x006d_4eb0;
const DOOR_PATH_LIMIT: u32 = 0x0101_7a3c;
/// `BaseProcess::CalculateMoveMode`, the low processes' slot 0x34c: it answers 0x101.
const CALCULATE_MOVE_MODE_BODY: u32 = 0x008d_0540;
/// The empty body of the processes' slot 0x350 (`008d05e0`, `RET 0xc`) and
/// `BaseProcess::SetLockedLocation` in slot 0x1c0 (`008d8080`).
const EMPTY_ANIMATION_BODY: u32 = 0x008d_05e0;
const SET_LOCKED_LOCATION_BODY: u32 = 0x008d_8080;
const WALK_MODE: u32 = 0x101;
/// The guard's radius factor (`double` 0.5) and its least radius (`float` 15.0).
const GUARD_RADIUS_FACTOR: u32 = 0x0101_1588;
const GUARD_RADIUS_MINIMUM: u32 = 0x0101_e580;
/// The actor's test of a numeric id (`00575450`, one stack word; its `AL`),
/// `TESObjectREFR::GetInventoryItem` (`00576260`, two stack words) and
/// `Pathing::ComputeLowPathDistance` (`006d6200`, `cdecl`: from, to and the address of the
/// `float` distance).
const ACTOR_KNOWS_ID: u32 = 0x0057_5450;
const REFERENCE_INVENTORY_ITEM: u32 = 0x0057_6260;
const COMPUTE_LOW_PATH_DISTANCE: u32 = 0x006d_6200;
/// The furniture marker forms (globals): the angled one is [`ANGLED_FORM`].
const ACTIVATE_DONE_FORM: u32 = 0x011c_a244;
/// The wait the activate package's slot 0x13c gets (`float` 300.0) and `TESObjectREFR::Activate`
/// (`00573170`, four stack words: the activator, a byte, the amount and the count; `RET 0x10`).
const ACTIVATE_WAIT: u32 = 0x0101_3dc0;
const REFERENCE_ACTIVATE: u32 = 0x0057_3170;
/// The furniture form type.
const FURNITURE_FORM_TYPE: u8 = 0x27;
/// `pFactiontoAcquire` (+0x90), the acquire record's count (+0xc) and extra list (+0x14).
const FACTION_TO_ACQUIRE: u32 = 0x90;
const ACQUIRE_COUNT: u32 = 0xc;
const ACQUIRE_EXTRA: u32 = 0x14;
/// The book's test (`0073b460`), the reference's value (`00568ad0`, in ST0),
/// `InventoryChanges::GetInventoryItem` (`004d0650`, two stack words), `TESObjectREFR::GetSpace`
/// (`00575ca0`), `InventoryChanges::GetInventoryChanges` (`004bf220`, `cdecl`); `GetObjectCount`
/// (`004c8f30`) is the dispatch family's, called typed.
const BOOK_TEST: u32 = 0x0073_b460;
const REFERENCE_VALUE: u32 = 0x0056_8ad0;
const CHANGES_INVENTORY_ITEM: u32 = 0x004d_0650;
const REFERENCE_SPACE: u32 = 0x0057_5ca0;
const INVENTORY_CHANGES: u32 = 0x004b_f220;
/// The book and light form types and the type whose references may be worth nothing.
const BOOK_FORM_TYPE: u8 = 0x19;
const LIGHT_FORM_TYPE: u8 = 0x1e;
const VALUED_FORM_TYPE: u8 = 0x28;
/// `TESCondition::IsTrue` (`00680c30`, two stack words; its `AL`),
/// `TESObjectREFR::SetLocationOnReference` (`00575830`) and `SetAngleOnReference` (`00575770`, one
/// `float`).
const CONDITION_IS_TRUE: u32 = 0x0068_0c30;
const REFERENCE_SET_LOCATION: u32 = 0x0057_5830;
const REFERENCE_SET_ANGLE: u32 = 0x0057_5770;
/// The door search radius and `FLT_MAX` as a `float` (the angle a placed actor gets), the door
/// callbacks ([`lock_doors_callback`], [`unlock_doors_callback`]) and the calendar.
const DOOR_SEARCH_RADIUS: u32 = 0x0103_0020;
const FLOAT_MAX_32: u32 = 0x0101_6970;
const LOCK_DOORS_CALLBACK: u32 = 0x0090_d480;
const UNLOCK_DOORS_CALLBACK: u32 = 0x0090_d570;
const CALENDAR: u32 = 0x011d_e7b8;
/// The low processes' bodies of the slots 0x7b4 (`ProcessEscort`), 0x7c8 (`ProcessActivate`),
/// 0x7f4 (`ProcessGuard`) and 0x7f8 (`ProcessGuardStartTravelToLocation`).
const ESCORT_BODY: u32 = 0x0090_9430;
const ACTIVATE_BODY: u32 = 0x0090_d620;
const GUARD_BODY: u32 = 0x0091_2b00;
const GUARD_TRAVEL_BODY: u32 = 0x0091_2db0;

/// A package location's kind (`PackageLocation::GetLocType`, `00678ca0`: its signed byte at +0).
#[inline]
fn location_kind(e: &Engine, location: u32) -> i32 {
    i32::from(e.mem.i8(location))
}

/// A reference's form flags (its word at +8): 0x20 (`00440d80`), 0x800 (`00440da0`).
#[inline]
fn form_flags(e: &Engine, reference: u32) -> u32 {
    e.mem.u32(reference.wrapping_add(8))
}

/// The reference's parent cell (`008d6f30`: its word at +0x40).
#[inline]
fn parent_cell(e: &Engine, reference: u32) -> u32 {
    e.mem.u32(reference.wrapping_add(PARENT_CELL))
}

/// A new 8-byte list (`00401000`, `0096a2d0`), 0 when the allocation fails.
pub(super) fn new_list(e: &mut Engine) -> u32 {
    let block = e.call(ALLOCATE, &args![8u32]).u32();
    if block != 0 {
        e.call(LIST_CONSTRUCT, &args![block]).u32()
    } else {
        0
    }
}

/// Empties a list (`00470470`, even a null one) and deletes it when set.
pub(super) fn delete_list(e: &mut Engine, list: u32) {
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(list))
    );
    if list != 0 {
        typed_call!(
            scene::FAMILY,
            0x0047_02f0,
            scene::containers::list_delete(e, Ptr::new(list), 1u32)
        );
    }
}

/// The package that counts for an actor: its current one (`Actor::GetPackageSetAsPcurrent`), or
/// its extra package (`ExtraDataList::GetPackageExtra`) when it has one and the current one is
/// missing or an interrupt package.
fn counted_package(e: &mut Engine, actor: u32) -> u32 {
    let package = typed_call!(
        FAMILY,
        0x0088_1510,
        actor_core_packages::package_set_as_current(e, Ptr::new(actor))
    );
    let extra = typed_call!(
        extra_data::FAMILY,
        0x0041_cb10,
        extra_data::packages::package(e, actor.wrapping_add(EXTRA_LIST))
    );
    if (package == 0 || is_interrupt_package(e, package)) && extra != 0 {
        extra
    } else {
        package
    }
}

// Typed from 00911b00
/// `LowProcess::UpdateFollowers` (engine map; the process unread): with the actor's followers
/// extra, its follower list is copied; a follower of a dead actor (its slot 0x22c, or its form
/// flag 0x800) drops; any other follower but the player keeps following while the actor's counted
/// package has procedure 2 or the follower's has 1 or 7, and then, unless its process level is 0,
/// gets its slot 0x25c with the time and runs its script; the others drop. The dropped followers
/// are removed from the extra, both lists emptied and deleted, and an emptied follower list
/// removes the extra.
pub fn update_followers(e: &mut Engine, _this: Ptr, actor: u32, time: f32) {
    let dead = e.vcall(actor, 0x22c, &args![0u32]).bool() || form_flags(e, actor) & 0x800 != 0;
    let extra = actor.wrapping_add(EXTRA_LIST);
    let followers = typed_call!(
        dispatch::FAMILY,
        0x0042_2700,
        dispatch::extra::followers(e, Ptr::new(extra))
    )
    .addr();
    if followers == 0 {
        return;
    }
    let removed = new_list(e);
    let copy = new_list(e);
    let mut node = e.mem.u32(followers.wrapping_add(FOLLOWER_LIST));
    while node != 0 && e.mem.u32(node) != 0 {
        e.call(OBJECT_LIST_ADD, &args![copy, node]);
        node = e.mem.u32(node.wrapping_add(4));
    }
    let player = e.mem.u32(PLAYER);
    e.with_stack(4, |e, local| {
        let mut node = copy;
        while node != 0 && e.mem.u32(node) != 0 {
            let follower = e.mem.u32(node);
            e.mem.set_u32(local.addr(), follower);
            // Both packages are asked before either is tested, as the exe asks them.
            let follows = !dead && follower != 0 && follower != player && {
                let guarded = counted_package(e, actor);
                let followed = counted_package(e, follower);
                (guarded != 0 && procedure(e, guarded) == 2)
                    || (followed != 0 && matches!(procedure(e, followed), 1 | 7))
            };
            if follows {
                if process_level(e, follower) != 0 {
                    e.vcall(follower, 0x25c, &args![x87_quiet_bits(time.to_bits())]);
                    e.call(REFERENCE_RUN_SCRIPT, &args![follower]);
                }
            } else if dead || (follower != 0 && follower != player) {
                e.call(LIST_ADD_ITEM, &args![removed, local]);
            }
            node = e.mem.u32(node.wrapping_add(4));
        }
    });
    let mut node = removed;
    while node != 0 && e.mem.u32(node) != 0 {
        let follower = e.mem.u32(node);
        typed_call!(
            extra_data::FAMILY,
            0x0042_2690,
            extra_data::followers::remove_follower(e, extra, follower)
        );
        node = e.mem.u32(node.wrapping_add(4));
    }
    delete_list(e, copy);
    delete_list(e, removed);
    let list = e.mem.u32(followers.wrapping_add(FOLLOWER_LIST));
    if list_empty(e, list) {
        typed_call!(
            extra_data::FAMILY,
            0x0042_2720,
            extra_data::followers::remove_follower_extra(e, extra)
        );
    }
}

// Typed from 009089c0
/// `LowProcess::GetLocationForPackage` (Xbox PDB): the package's location (its second one with
/// `second`, `00672dd0`) as a reference: a location of kind 0 gives its reference; kind 6 the
/// actor's linked reference at once. For a generic location (kind above 3) of a missable package:
/// with `GenericLocationsList` empty the candidates are collected first (the object or object type
/// the search looks for, kinds 4 and 5, into +0x88 and +0x8c; the references around the actor
/// through [`location_callback`], with the package's acquire radius, else the setting's; then
/// +0x88 and +0x8c cleared and every `TempLocList` item moved over), and the first one is taken off
/// the list and answered.
pub fn get_location_for_package(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    package: Ptr,
    second: u8,
) -> u32 {
    let process = this.addr();
    let (actor, package) = (actor.addr(), package.addr());
    let location = if second != 0 {
        typed_call!(
            forms::FAMILY,
            0x0067_2dd0,
            forms::package::second_location(e, package)
        )
    } else {
        package_location(e, package)
    };
    if location == 0 {
        return 0;
    }
    let kind = location_kind(e, location);
    let mut found = if kind == 0 {
        e.mem.u32(location.wrapping_add(8))
    } else {
        0
    };
    if kind == 6 {
        return e.call(ACTOR_LINKED_REFERENCE, &args![actor]).u32();
    }
    // Generic (kind above 3) and the package's flag 4 (`0067efd0`).
    if kind <= 3 || e.mem.u32(package.wrapping_add(PACKAGE_FLAGS)) & PACKAGE_MISSABLE == 0 {
        return found;
    }
    let locations = process.wrapping_add(GENERIC_LOCATIONS_LIST);
    if list_empty(e, locations) {
        let cell = parent_cell(e, actor);
        let position = e.vcall(actor, 0x1f4, &[]).u32();
        e.with_stack(16, |e, frame| {
            let point = frame.addr();
            let radius = point + 12;
            for offset in [0u32, 4, 8] {
                let word = e.mem.u32(position.wrapping_add(offset));
                e.mem.set_u32(point + offset, word);
            }
            // Kind 4 looks for its object (`0067f430`), kind 5 for its object type (`0067f480`): the
            // location's word at +8.
            let word = e.mem.u32(location.wrapping_add(8));
            let search = match kind {
                4 => Some((word, 0)),
                5 => Some((0, word)),
                _ => None,
            };
            if let Some((object, form_type)) = search {
                e.mem
                    .set_u32(process.wrapping_add(OBJECT_FOR_LOCATION), object);
                e.mem
                    .set_u32(process.wrapping_add(FORM_TYPE_FOR_LOCATION), form_type);
            }
            e.mem.set_u32(radius, 0);
            if package == 0
                || !typed_call!(
                    forms::FAMILY,
                    0x0067_28a0,
                    forms::package::acquire_radius(e, package, actor, radius)
                )
            {
                let setting = x87_quiet_bits(e.mem.u32(ACQUIRE_RADIUS_SETTING.wrapping_add(4)));
                e.mem.set_u32(radius, setting);
            }
            let radius = x87_quiet_bits(e.mem.u32(radius));
            let position = e.vcall(actor, 0x1f4, &[]).u32();
            let handler = e.mem.u32(DATA_HANDLER);
            e.call(
                ENUM_REFERENCES_CLOSE_TO_POINT,
                &args![
                    handler,
                    cell,
                    point,
                    radius,
                    position,
                    radius,
                    LOCATION_CALLBACK,
                    actor
                ],
            );
        });
        e.mem
            .set_u32(process.wrapping_add(FORM_TYPE_FOR_LOCATION), 0);
        e.mem.set_u32(process.wrapping_add(OBJECT_FOR_LOCATION), 0);
        let temp = process.wrapping_add(TEMP_LOCATIONS_LIST);
        while e.mem.u32(temp) != 0 {
            e.call(LIST_ADD_ITEM, &args![locations, temp]);
            e.call(LIST_REMOVE_HEAD, &args![temp]);
        }
    }
    if !list_empty(e, locations) {
        found = e.mem.u32(locations);
        e.call(LIST_REMOVE_HEAD, &args![locations]);
    }
    found
}

// Typed from 009125b0
/// The patrol's travel step (no map name; `ProcessPatrol`'s state 1): answers the time left of
/// `time`. Without a current patrol reference the running index becomes -1 and it answers 0.0. The
/// travel is "fast" when the player sleeps or rests or neither cell is loaded. When not fast and
/// the actor's mover test (`008b3b90`) holds, the travel restarts
/// ([`process_patrol_start_travel_to_next_ref`]) and all the time is left. Otherwise the move mode
/// is 0x101, or for a package of flag 0x2000 with the reference farther than 64.0 the process's
/// slot 0x34c (0x101 in place when it holds `008d0540`) with the distance, the package's radius
/// and twice it; the slot 0x350 sets the animation (nothing when it holds the empty `008d05e0`).
/// When fast the actor arrives: the distance (straight when both share a cell, else the door path's
/// length up to 4096.0) over the speed (at least 1.0) is taken off the time, the actor is placed
/// at the reference and [`process_patrol_start_at_ref_behavior`] runs; when not fast that runs once pathing is complete,
/// else no time is left.
pub fn patrol_travel_step(e: &mut Engine, this: Ptr, actor: Ptr, data: Ptr, time: f32) -> f32 {
    let process = this.addr();
    let actor_word = actor.addr();
    let reference = e.call(PATROL_CURRENT_REFERENCE, &args![data.addr()]).u32();
    if reference == 0 {
        set_procedure_index_running(e, process, u32::MAX);
        return 0.0;
    }
    let mut left = x87_quiet_bits(time.to_bits());
    let actor_cell = parent_cell(e, actor_word);
    let reference_cell = parent_cell(e, reference);
    let same_cell = actor_cell != 0 && actor_cell == reference_cell;
    let player = e.mem.u32(PLAYER);
    let fast = movement::sleeping(e, player) || cells_unloaded(e, actor_cell, reference_cell);
    if !fast
        && (typed_call!(
            FAMILY,
            0x008b_3b90,
            actor_pathing::is_pathing_failed(e, Ptr::new(actor_word))
        ) & 0xff
            != 0)
    {
        typed_call!(
            FAMILY,
            0x0091_2340,
            process_patrol_start_travel_to_next_ref(e, this, actor, data)
        );
        return f32::from_bits(left);
    }
    let package = running_package(e, process);
    let mut mode = WALK_MODE;
    let mut farther = false;
    if typed_call!(
        forms::FAMILY,
        0x0067_a480,
        forms::package_flags::pack_flag_2000(e, package)
    ) {
        let distance = e
            .call(
                REFERENCE_DISTANCE,
                &args![actor_word, reference, 0u32, 0u32],
            )
            .st0;
        let distance = x87_store32(distance);
        let limit = x87_quiet_bits(e.mem.u32(PATROL_WALK_DISTANCE));
        farther = x87_load32(limit) < x87_load32(distance);
        if farther {
            let radius = e
                .call(
                    PACKAGE_RADIUS_TO_LOCATION,
                    &args![package, actor_word, 0u32],
                )
                .st0;
            let radius = x87_store32(radius);
            let twice = x87_store32(x87_add(x87_load32(radius), x87_load32(radius)));
            mode = if slot_target(e, process, 0x34c) == CALCULATE_MOVE_MODE_BODY {
                WALK_MODE
            } else {
                e.vcall(
                    process,
                    0x34c,
                    &args![
                        actor_word,
                        distance,
                        x87_quiet_bits(radius),
                        x87_quiet_bits(twice),
                        0u32,
                        0u32
                    ],
                )
                .u32()
            };
        }
    }
    // Slot 0x350: `008d05e0` on the low, middle-low and middle-high processes is empty
    // (`RET 0xc`).
    if slot_target(e, process, 0x350) != EMPTY_ANIMATION_BODY {
        e.vcall(process, 0x350, &args![actor_word, mode, u32::from(farther)]);
    }
    if fast {
        let speed = x87_store32(f64::from(typed_call!(
            FAMILY,
            0x008a_0b10,
            actor_p3::actor_get_current_speed(e, Ptr::new(actor_word))
        )));
        let speed = typed_call!(
            draw_f::FAMILY,
            0x0040_4010,
            draw_f::helpers::float_max(e, f32::from_bits(speed), 1.0)
        );
        let speed = x87_store32(f64::from(speed));
        let distance = if same_cell {
            let position = e.vcall(reference, 0x1f4, &[]).u32();
            e.with_stack(12, |e, point| {
                for offset in [0u32, 4, 8] {
                    let word = e.mem.u32(position.wrapping_add(offset));
                    e.mem.set_u32(point.addr() + offset, word);
                }
                let other = e.vcall(actor_word, 0x1f4, &[]).u32();
                e.call(POINT_SUBTRACT, &args![point, other]);
                let length = typed_call!(
                    pathing::FAMILY,
                    0x0045_7990,
                    pathing::point::length(e, Ptr::new(point.addr()))
                );
                x87_store32(f64::from(length))
            })
        } else {
            e.with_stack(2 * PATHING_LOCATION_SIZE, |e, locations| {
                let from = locations.addr();
                let to = from + PATHING_LOCATION_SIZE;
                e.call(
                    0x006d_cd70,
                    &args![Ptr::<()>::new(from), Ptr::<()>::new(actor_word)],
                );
                e.call(
                    0x006d_cd70,
                    &args![Ptr::<()>::new(to), Ptr::<()>::new(reference)],
                );
                let limit = x87_quiet_bits(e.mem.u32(DOOR_PATH_LIMIT));
                let length = e
                    .call(
                        TELEPORT_DOOR_PATH_LENGTH,
                        &args![from, to, limit, 0u32, 0u32],
                    )
                    .st0;
                let length = x87_store32(length);
                e.call(PATHING_LOCATION_DESTRUCT, &args![to]);
                e.call(PATHING_LOCATION_DESTRUCT, &args![from]);
                length
            })
        };
        let spent = x87_div(x87_load32(distance), x87_m32(speed));
        left = x87_store32(x87_sub(x87_m32(left), spent));
        typed_call!(
            FAMILY,
            0x008a_d910,
            actor_life_state::move_group_to(
                e,
                Ptr::new(actor_word),
                Ptr::new(reference),
                true,
                false
            )
        );
        typed_call!(
            FAMILY,
            0x0091_2960,
            process_patrol_start_at_ref_behavior(e, this, actor_word, data)
        );
    } else if typed_call!(
        FAMILY,
        0x008b_3bb0,
        actor_pathing::is_pathing_complete(e, Ptr::new(actor_word))
    ) & 0xff
        != 0
    {
        typed_call!(
            FAMILY,
            0x0091_2960,
            process_patrol_start_at_ref_behavior(e, this, actor_word, data)
        );
    } else {
        left = 0;
    }
    f32::from_bits(left)
}

/// Builds a pathing request to the goal (made after the request's constructor) with the radius,
/// its byte at +0x9c cleared (`008e7c50(0)`, in place), sets it as the actor's goal, marks the data
/// (`006ecd40(1)`) and destroys the request.
fn start_guard_travel(
    e: &mut Engine,
    actor: u32,
    data: u32,
    goal: impl FnOnce(&mut Engine) -> (u32, u32, u32),
    radius: u32,
) {
    e.with_stack(PATHING_REQUEST_SIZE, |e, request| {
        let request = request.addr();
        e.call(PATHING_REQUEST_CONSTRUCT, &args![request]);
        let (point, first, second) = goal(e);
        typed_call!(
            FAMILY,
            0x008b_3880,
            actor_pathing::build_request(
                e,
                Ptr::new(actor),
                request,
                point,
                first,
                word_as(second),
                word_as(x87_quiet_bits(radius)),
                0u32
            )
        );
        e.mem.set_u8(request.wrapping_add(0x9c), 0);
        typed_call!(
            FAMILY,
            0x008b_3630,
            actor_pathing::set_pathfinding_goal(e, Ptr::new(actor), request)
        );
        e.call(SET_INSTANCE_DATA, &args![data, 1u32]);
        e.call(PATHING_REQUEST_DESTRUCT, &args![request]);
    });
}

// Typed from 00912db0
/// `LowProcess::ProcessGuardStartTravelToLocation` (engine map): from the running package's
/// location by its kind: 3 takes a point (the actor's slot 0x29c) and the actor's slots 0x298 and
/// 0x294; 2 the actor as the reference; 6 the actor's linked reference; others the location's
/// reference, else (without a run-once package, slot 0x20c) `pGenericLocation`. Without a
/// reference (and not kind 3) the target (slot 0x128). The radius is the package's count
/// (`00676280`) with a location, else the package target's integer, else 30.0; then the larger of
/// half of it and 15.0. A reference gets a pathing request to its position, cell and world space;
/// else the point with the two slots' answers when either is set.
pub fn process_guard_start_travel_to_location(e: &mut Engine, this: Ptr, actor: u32, data: u32) {
    let process = this.addr();
    e.with_stack(0x18, |e, locals| {
        let point = locals.addr();
        let temp = point + 0xc;
        let mut reference = 0;
        let (mut first, mut second) = (0, 0);
        let running = running_package(e, process);
        let location = package_location(e, running);
        let target = package_target(e, running);
        let mut use_target = true;
        if location != 0 {
            match location_kind(e, location) {
                3 => {
                    let at = e.vcall(actor, 0x29c, &args![temp]).u32();
                    for offset in [0u32, 4, 8] {
                        let word = e.mem.u32(at.wrapping_add(offset));
                        e.mem.set_u32(point + offset, word);
                    }
                    first = e.vcall(actor, 0x298, &[]).u32();
                    second = e.vcall(actor, 0x294, &[]).u32();
                    use_target = false;
                }
                2 => reference = actor,
                6 => reference = e.call(ACTOR_LINKED_REFERENCE, &args![actor]).u32(),
                _ => {
                    reference = location_reference(e, location);
                    if reference == 0 && zero_slot(e, process, 0x20c) == 0 {
                        reference = e.mem.u32(process.wrapping_add(GENERIC_LOCATION));
                    }
                }
            }
        }
        if reference == 0 && use_target {
            reference = target_slot(e, process);
        }
        let radius = if location != 0 {
            let count = e.call(PACKAGE_COUNT_FOR, &args![running, actor]).u32();
            x87_store32(f64::from(count))
        } else if target != 0 {
            x87_store32(f64::from(e.mem.i32(target.wrapping_add(8))))
        } else {
            x87_quiet_bits(e.mem.u32(DEFAULT_TARGET_RADIUS))
        };
        let half = x87_store32(x87_mul(x87_load32(radius), e.mem.f64(GUARD_RADIUS_FACTOR)));
        let minimum = x87_quiet_bits(e.mem.u32(GUARD_RADIUS_MINIMUM));
        let radius = typed_call!(
            draw_f::FAMILY,
            0x0040_4010,
            draw_f::helpers::float_max(e, f32::from_bits(half), f32::from_bits(minimum))
        );
        let radius = x87_store32(f64::from(radius));
        if reference != 0 {
            let goal = move |e: &mut Engine| {
                let world_space = e.call(REFERENCE_WORLD_SPACE, &args![reference]).u32();
                let cell = parent_cell(e, reference);
                let position = e.vcall(reference, 0x1f4, &[]).u32();
                (position, cell, world_space)
            };
            start_guard_travel(e, actor, data, goal, radius);
        } else if first != 0 || second != 0 {
            start_guard_travel(e, actor, data, move |_| (point, first, second), radius);
        }
    });
}

/// Whether the target (`pTarget`) is set and is an actor (its slot 0x100).
fn target_is_actor(e: &mut Engine, process: u32) -> bool {
    let target = e.mem.u32(process.wrapping_add(TARGET));
    target != 0 && e.vcall(target, 0x100, &[]).bool()
}

/// Whether the target is set and is an actor, or the actor knows its numeric id (`00575450`).
fn target_is_actor_or_known(e: &mut Engine, process: u32, actor: u32) -> bool {
    if e.mem.u32(process.wrapping_add(TARGET)) == 0 {
        return false;
    }
    if target_is_actor(e, process) {
        return true;
    }
    let target = e.mem.u32(process.wrapping_add(TARGET));
    let id = e.mem.u32(target.wrapping_add(0xc));
    e.call(ACTOR_KNOWS_ID, &args![actor, id]).bool()
}

/// The first word of the item's extra list (its word at +0, `00559450`), `fallback` without one.
fn item_extra(e: &Engine, item: u32, fallback: u32) -> u32 {
    match e.mem.u32(item) {
        0 => fallback,
        list => e.mem.u32(list),
    }
}

/// The two path distances of the escort: from the actor and from the target to the package
/// location (`GetLocationCoord`, `GetLocationCell`, `GetLocationWorld`), through pathing locations
/// and `Pathing::ComputeLowPathDistance`.
fn escort_path_distances(e: &mut Engine, process: u32, actor: u32, running: u32) -> (u32, u32) {
    let size = 0xc + 3 * PATHING_LOCATION_SIZE + 8;
    e.with_stack(size, |e, locals| {
        let point = locals.addr();
        let from_actor = point + 0xc;
        let to_location = from_actor + PATHING_LOCATION_SIZE;
        let from_target = to_location + PATHING_LOCATION_SIZE;
        let distances = from_target + PATHING_LOCATION_SIZE;
        let zero = x87_store32(0.0);
        e.mem.set_u32(distances, zero);
        e.mem.set_u32(distances + 4, zero);
        e.call(GET_LOCATION_COORD, &args![running, point, actor]);
        let cell = e.call(PACKAGE_LOCATION_CELL, &args![running, actor]).u32();
        let world = e
            .call(PACKAGE_LOCATION_WORLD_SPACE, &args![running, actor])
            .u32();
        e.call(
            0x006d_cd70,
            &args![Ptr::<()>::new(from_actor), Ptr::<()>::new(actor)],
        );
        typed_call!(
            pathing::FAMILY,
            0x006d_cee0,
            pathing::location::new_at(e, Ptr::new(to_location), point, cell, world)
        );
        e.call(
            COMPUTE_LOW_PATH_DISTANCE,
            &args![from_actor, to_location, distances],
        );
        let target = e.mem.u32(process.wrapping_add(TARGET));
        e.call(
            0x006d_cd70,
            &args![Ptr::<()>::new(from_target), Ptr::<()>::new(target)],
        );
        e.call(
            COMPUTE_LOW_PATH_DISTANCE,
            &args![from_target, to_location, distances + 4],
        );
        e.call(PATHING_LOCATION_DESTRUCT, &args![from_target]);
        e.call(PATHING_LOCATION_DESTRUCT, &args![to_location]);
        e.call(PATHING_LOCATION_DESTRUCT, &args![from_actor]);
        (e.mem.u32(distances), e.mem.u32(distances + 4))
    })
}

/// The package's initial target count (`TESPackage::GetInitialTargetCount`).
fn initial_target_count(e: &mut Engine, package: u32) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0067_2930,
        forms::package::initial_target_count(e, package)
    ) as u32
}

/// The escort's hand-over of the escorted item when the package's slot 0x13c holds for a target
/// that is not an actor: to the destination's container (`00892e90`, with the reference pointer's
/// numeric id), else through the actor's slot 0x3cc (at a furniture marker's position).
fn escort_give_item(e: &mut Engine, process: u32, actor: u32, running: u32, item: u32) {
    let mut extra = item_extra(e, item, 0);
    let mut id = 0;
    if extra != 0 {
        let pointer = |e: &mut Engine| {
            typed_call!(
                extra_data::FAMILY,
                0x0041_c8d0,
                extra_data::cell_data::reference_pointer(e, extra)
            )
        };
        if pointer(e) != 0 {
            let pointer = pointer(e);
            id = e.mem.u32(pointer.wrapping_add(0xc));
        }
    }
    let location = package_location(e, running);
    let mut destination = location_reference(e, location);
    if destination == 0 {
        destination = e.mem.u32(process.wrapping_add(GENERIC_LOCATION));
    }
    if destination != 0
        && typed_call!(
            cell_refs::FAMILY,
            0x0055_d310,
            cell_refs::script::has_container(e, destination)
        ) != 0
    {
        let count = initial_target_count(e, running);
        let object = e.mem.u32(item.wrapping_add(8));
        typed_call!(
            FAMILY,
            0x0089_2e90,
            actor_p3::fn_00892e90(
                e,
                Ptr::new(actor),
                Ptr::new(object),
                extra,
                Ptr::new(destination),
                count,
                word_as(id)
            )
        );
        return;
    }
    extra = item_extra(e, item, extra);
    let mut position = 0;
    let location = package_location(e, running);
    let target = package_target(e, running);
    if location != 0 {
        let mut reference = location_reference(e, location);
        if reference == 0 {
            reference = e.mem.u32(process.wrapping_add(GENERIC_LOCATION));
        }
        if reference != 0 {
            let base_form = e.mem.u32(reference.wrapping_add(BASE_FORM));
            if base_form == e.mem.u32(ACTIVATE_DONE_FORM) || base_form == e.mem.u32(ANGLED_FORM) {
                position = e.vcall(reference, 0x1f4, &[]).u32();
            }
        }
    }
    let count = if target_reference(e, target) == 0 {
        initial_target_count(e, running)
    } else {
        1
    };
    let object = e.mem.u32(item.wrapping_add(8));
    e.vcall(actor, 0x3cc, &args![object, extra, count, position, 0u32]);
}

// Typed from 00909430
/// `LowProcess::ProcessEscort` (engine map): without a target the package's (slot 0x8c). Without
/// an escorted item and with no actor or known target (after the package's target again) the
/// procedure moves on; an acquire object the actor holds gives the item. With the package
/// target's count, a target neither an actor nor known for which the object test (slot 0x80c)
/// fails moves the procedure on. Otherwise (after [`get_time_delta`]): when the current package's
/// slot 0x13c holds for the actor, an actor target moves on once it holds for the target too, any
/// other target gets the item and moves on; when it fails, the actor walks to the package location
/// once its pathing is complete, unless an actor target is within the package's radius (as an
/// integer) and no nearer the location along the path than the actor. The item is deleted at the
/// end.
pub fn process_escort(e: &mut Engine, this: Ptr, actor: u32) {
    let process = this.addr();
    let running = running_package(e, process);
    if e.mem.u32(process.wrapping_add(TARGET)) == 0 {
        set_target_for_package_slot(e, process, actor);
    }
    let mut item = typed_call!(
        FAMILY,
        0x008a_2d40,
        actor_p3::fn_008a2d40(e, Ptr::new(actor))
    );
    if item == 0 && !target_is_actor_or_known(e, process, actor) {
        set_target_for_package_slot(e, process, actor);
        if !target_is_actor_or_known(e, process, actor) {
            add_to_procedure_index_running_slot(e, process, actor, 1);
            return;
        }
    }
    if item == 0 {
        let acquire = e.mem.u32(process.wrapping_add(ACQUIRE_OBJECT));
        if acquire != 0 && e.mem.u32(acquire) == actor {
            let object = e.mem.u32(acquire.wrapping_add(4));
            item = e
                .call(REFERENCE_INVENTORY_ITEM, &args![actor, object, 0u32])
                .u32();
        }
    }
    let mut count = 0;
    let package = current_package(e, process);
    if package_target(e, package) != 0 {
        let package = current_package(e, process);
        count = initial_target_count(e, package);
    }
    if !target_is_actor_or_known(e, process, actor)
        && !check_if_has_object_slot(e, process, actor, count)
    {
        add_to_procedure_index_running_slot(e, process, actor, 1);
        if item != 0 {
            e.call(ITEM_DELETE, &args![item, 1u32]);
        }
        return;
    }
    typed_call!(FAMILY, 0x0090_7260, get_time_delta(e, this, actor));
    let package = current_package(e, process);
    let minus = minus_one(e);
    if e.vcall(package, 0x13c, &args![actor, 0u32, minus, 0u32])
        .bool()
    {
        if !target_is_actor(e, process) {
            if item != 0 {
                escort_give_item(e, process, actor, running, item);
            }
            add_to_procedure_index_running_slot(e, process, actor, 1);
        } else {
            let package = current_package(e, process);
            let minus = minus_one(e);
            let target = e.mem.u32(process.wrapping_add(TARGET));
            if e.vcall(package, 0x13c, &args![target, 0u32, minus, 0u32])
                .bool()
            {
                add_to_procedure_index_running_slot(e, process, actor, 1);
            }
        }
    } else {
        let package = current_package(e, process);
        let radius = e
            .call(PACKAGE_RADIUS_TO_TARGET, &args![package, actor, 0u32])
            .st0;
        let radius = truncate(e, radius) as i32;
        let zero = x87_store32(0.0);
        let (from_actor, from_target) = if target_is_actor(e, process) {
            escort_path_distances(e, process, actor, running)
        } else {
            (zero, zero)
        };
        let mut walks = true;
        if target_is_actor(e, process) {
            let target = e.mem.u32(process.wrapping_add(TARGET));
            let distance = e
                .call(REFERENCE_DISTANCE, &args![actor, target, 0u32, 0u32])
                .st0;
            // No nearer than the radius (or a NaN distance): only a target nearer the location along
            // the path walks.
            if f64::from(radius) <= distance || distance.is_nan() {
                walks = x87_load32(from_target) < x87_load32(from_actor);
            }
        }
        if walks
            && (typed_call!(
                FAMILY,
                0x008b_3bb0,
                actor_pathing::is_pathing_complete(e, Ptr::new(actor))
            ) & 0xff
                != 0)
        {
            e.with_stack(0xc, |e, coord| {
                let minus = minus_one(e);
                let package = current_package(e, process);
                let world = e
                    .call(PACKAGE_LOCATION_WORLD_SPACE, &args![package, actor])
                    .u32();
                let package = current_package(e, process);
                let cell = e.call(PACKAGE_LOCATION_CELL, &args![package, actor]).u32();
                let package = current_package(e, process);
                let point = e
                    .call(GET_LOCATION_COORD, &args![package, coord, actor])
                    .u32();
                typed_call!(
                    FAMILY,
                    0x008b_3690,
                    actor_pathing::set_pathfinding_goal_ov2(
                        e,
                        Ptr::new(actor),
                        point,
                        cell,
                        world,
                        word_as(minus),
                        0u32
                    )
                );
            });
        }
    }
    if item != 0 {
        e.call(ITEM_DELETE, &args![item, 1u32]);
    }
}

/// Whether the reference is the player, who sleeps or rests with the byte at +0x20c clear.
fn player_resting(e: &mut Engine, reference: u32) -> bool {
    let player = e.mem.u32(PLAYER);
    reference == player
        && movement::sleeping(e, player)
        && e.mem.u8(e.mem.u32(PLAYER).wrapping_add(PLAYER_BYTE_20C)) == 0
}

/// Wakes the player (`005c1a00(0, byte)` in place: the word at +0x654 and the byte at +0x658).
fn wake_player(e: &mut Engine, byte: u8) {
    let player = e.mem.u32(PLAYER);
    e.mem.set_u32(player.wrapping_add(PLAYER_WAKE_WORD), 0);
    e.mem.set_u8(player.wrapping_add(PLAYER_WAKE_BYTE), byte);
}

/// Frees the acquire object (`007b3fa0` with 1) and clears it and the target (slot 0x12c).
fn drop_acquire_object(e: &mut Engine, process: u32) {
    let object = e.mem.u32(process.wrapping_add(ACQUIRE_OBJECT));
    if object != 0 {
        e.call(DELETE_EMPTY_DESTRUCTOR, &args![object, 1u32]);
    }
    e.mem.set_u32(process.wrapping_add(ACQUIRE_OBJECT), 0);
    set_target_slot(e, process, 0);
}

// Typed from 0090d620
/// `LowProcess::ProcessActivate` (Xbox PDB; `acquire` set for an acquire step): finds a target
/// (slot 0x8c) when there is none or it has the form flag 0x20; without one the index moves by 2
/// (with `acquire`) and it answers false. A package target of kind 0 or 3 clears the items left
/// to activate. A furniture location reference with the target's base form a furniture marker
/// answers true. A package of procedure 9 whose slot 0x13c (300.0) fails moves the index by -2.
/// After [`get_time_delta`], the actor paths to a target farther than the package's radius once
/// pathing is complete (false when that fails, true when its process level changed). Then the
/// package's slot 0x144 says whether the activation happens. With `acquire`: the acquire object's
/// count is taken off the items to activate (unless its reference is alive and its slot 0x218
/// holds), the step ends when none are left; a non-actor target (or a dead acquire reference) is
/// activated with the object's amount and count and the object dropped; an actor target makes a
/// resting player wake (false), enters combat for an object of byte +9 or is activated for byte +8
/// (the object dropped); without an object a target other than the player moves the index by 2
/// and answers false. Without `acquire`: a non-actor target is activated, a package of procedure 2
/// moves the actor's process's index by 2, a resting player wakes (false), else true. A finished
/// activation runs the target's script and answers true.
pub fn process_activate(e: &mut Engine, this: Ptr, actor: Ptr, acquire: u8) -> bool {
    let process = this.addr();
    let actor = actor.addr();
    let target = |e: &Engine| e.mem.u32(process.wrapping_add(TARGET));
    let package = current_package(e, process);
    if target(e) == 0 || form_flags(e, target(e)) & 0x20 != 0 {
        set_target_for_package_slot(e, process, actor);
    }
    if target(e) == 0 {
        if acquire != 0 {
            add_to_procedure_index_running_slot(e, process, actor, 2);
        }
        return false;
    }
    if matches!(target_kind(e, package_target(e, package)), 0 | 3) {
        e.mem
            .set_u32(process.wrapping_add(NUMBER_ITEMS_ACTIVATE), 0);
    }
    let location = e
        .call(PACKAGE_LOCATION_REFERENCE, &args![package, actor])
        .u32();
    if location != 0 {
        // `00568680`: a base form of the furniture type.
        let base_form = e.mem.u32(location.wrapping_add(BASE_FORM));
        if base_form != 0 && e.mem.u8(base_form.wrapping_add(4)) == FURNITURE_FORM_TYPE {
            let target_form = e.mem.u32(target(e).wrapping_add(BASE_FORM));
            if target_form == e.mem.u32(ANGLED_FORM) || target_form == e.mem.u32(ACTIVATE_DONE_FORM)
            {
                return true;
            }
        }
    }
    if procedure(e, package) == 9 {
        let wait = x87_quiet_bits(e.mem.u32(ACTIVATE_WAIT));
        if !e
            .vcall(package, 0x13c, &args![actor, 0u32, wait, 0u32])
            .bool()
        {
            add_to_procedure_index_running_slot(e, process, actor, 0xffff_fffe);
        }
    }
    typed_call!(FAMILY, 0x0090_7260, get_time_delta(e, this, actor));
    let current = current_package(e, process);
    let radius = e
        .call(PACKAGE_RADIUS_TO_TARGET, &args![current, actor, 0u32])
        .st0;
    let radius = x87_store32(radius);
    if target(e) != 0 {
        let distance = e
            .call(REFERENCE_DISTANCE, &args![actor, target(e), 0u32, 0u32])
            .st0;
        if x87_load32(radius) < distance
            && (typed_call!(
                FAMILY,
                0x008b_3bb0,
                actor_pathing::is_pathing_complete(e, Ptr::new(actor))
            ) & 0xff
                != 0)
        {
            let level = process_level(e, actor);
            let minus = minus_one(e);
            if !typed_call!(
                FAMILY,
                0x008b_36f0,
                actor_pathing::set_pathfinding_goal_ov3(
                    e,
                    Ptr::new(actor),
                    word_as(target(e)),
                    word_as(minus),
                    0u32
                )
            ) {
                return false;
            }
            if process_level(e, actor) != level {
                return true;
            }
        }
    }
    if !e.vcall(package, 0x144, &args![actor, 0u32]).bool() {
        return false;
    }
    let activated = target(e);
    if acquire != 0 {
        let (mut amount, mut count) = (0, 1);
        let mut dead_object = false;
        let object = e.mem.u32(process.wrapping_add(ACQUIRE_OBJECT));
        if object != 0 {
            let reference = e.mem.u32(object);
            let kept = reference != 0
                && !e.vcall(reference, 0x22c, &args![0u32]).bool()
                && e.vcall(reference, 0x218, &[]).bool();
            if !kept {
                amount = e.mem.u32(object.wrapping_add(4));
                count = e.mem.u32(object.wrapping_add(ACQUIRE_COUNT));
                let left_at = process.wrapping_add(NUMBER_ITEMS_ACTIVATE);
                let left = e.mem.u32(left_at);
                e.mem.set_u32(left_at, left.wrapping_sub(count));
                dead_object = e.vcall(reference, 0x22c, &args![0u32]).bool();
            }
            if e.mem.i32(process.wrapping_add(NUMBER_ITEMS_ACTIVATE)) <= 0 {
                add_to_procedure_index_running_slot(e, process, actor, 2);
            }
        }
        if !e.vcall(target(e), 0x100, &[]).bool() || dead_object {
            e.call(
                REFERENCE_ACTIVATE,
                &args![target(e), actor, 1u32, amount, count],
            );
            drop_acquire_object(e, process);
            add_to_procedure_index_running_slot(e, process, actor, 2);
        } else if e.vcall(target(e), 0x100, &[]).bool() {
            if player_resting(e, target(e)) {
                wake_player(e, 0);
                return false;
            }
            let object = e.mem.u32(process.wrapping_add(ACQUIRE_OBJECT));
            if object != 0 {
                if e.mem.u8(object.wrapping_add(9)) != 0 {
                    enter_combat_words(
                        e,
                        process,
                        [actor, target(e), 0, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0],
                    );
                } else if e.mem.u8(object.wrapping_add(8)) != 0 {
                    let amount = e.mem.u32(object.wrapping_add(4));
                    e.call(
                        REFERENCE_ACTIVATE,
                        &args![target(e), actor, 1u32, amount, count],
                    );
                    drop_acquire_object(e, process);
                }
            } else if target(e) != e.mem.u32(PLAYER) {
                add_to_procedure_index_running_slot(e, process, actor, 2);
                return false;
            }
        }
    } else if !e.vcall(target(e), 0x100, &[]).bool() {
        e.call(
            REFERENCE_ACTIVATE,
            &args![target(e), actor, 0u32, 0u32, 1u32],
        );
    } else if procedure(e, package) == 2 {
        let other = e.mem.u32(actor.wrapping_add(0x68));
        add_to_procedure_index_running_slot(e, other, actor, 2);
    } else if player_resting(e, target(e)) {
        wake_player(e, 1);
        return false;
    } else {
        return true;
    }
    if activated != 0 {
        e.call(REFERENCE_RUN_SCRIPT, &args![activated]);
    }
    true
}

/// Whether `form` is what the process's acquire settings want: of the type `eFormType` (+0x8c),
/// `pObjecttoAcquire` (+0x84) itself, or anything when neither is set.
fn acquire_settings_match(e: &mut Engine, process: u32, form: u32) -> bool {
    let wanted = |e: &Engine| e.mem.u32(process.wrapping_add(FORM_TYPE_FOR_LOCATION));
    let object = |e: &Engine| e.mem.u32(process.wrapping_add(OBJECT_TO_ACQUIRE));
    (wanted(e) != 0 && matches_object_type(e, form, wanted(e)))
        || (object(e) != 0 && object(e) == form)
        || (wanted(e) == 0 && object(e) == 0)
}

/// A new acquire record (`00401000(0x1c)` and [`objects_to_acquire_construct`]; 0 when the
/// allocation fails).
fn new_acquire_entry(e: &mut Engine) -> u32 {
    let block = e.call(ALLOCATE, &args![0x1cu32]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0090_e600,
        objects_to_acquire_construct(e, Ptr::new(block))
    )
    .addr()
}

/// A record for an inventory object of the reference: state 1 and the count (`GetObjectCount` of
/// its inventory changes when it has a container, else 1).
fn new_inventory_entry(e: &mut Engine, reference: u32, object: u32) -> u32 {
    let entry = new_acquire_entry(e);
    e.mem.set_u32(entry.wrapping_add(ACQUIRE_FORM), object);
    e.mem.set_u32(entry, reference);
    e.mem.set_u32(entry.wrapping_add(ACQUIRE_STATE), 1);
    if typed_call!(
        cell_refs::FAMILY,
        0x0055_d310,
        cell_refs::script::has_container(e, reference)
    ) != 0
    {
        let changes = e.call(INVENTORY_CHANGES, &args![reference]).u32();
        if changes != 0 {
            let object = e.mem.u32(entry.wrapping_add(ACQUIRE_FORM));
            let count = typed_call!(
                dispatch::FAMILY,
                0x004c_8f30,
                dispatch::refs::item_count(e, Ptr::new(changes), object)
            ) as u32;
            e.mem.set_u32(entry.wrapping_add(ACQUIRE_COUNT), count);
        }
    } else {
        e.mem.set_u32(entry.wrapping_add(ACQUIRE_COUNT), 1);
    }
    entry
}

/// Whether the acquire callback searches the inventories for `eFormType` (the exe's byte map
/// `0090e5e0`).
fn acquire_searches_type(kind: u32) -> bool {
    matches!(
        kind,
        0 | 2 | 3 | 4 | 7 | 8 | 9 | 10 | 12 | 13 | 16 | 17 | 18 | 19 | 20 | 22 | 23
    )
}

/// Whether both references are in the same space (`TESObjectREFR::GetSpace`).
fn same_space(e: &mut Engine, reference: u32, actor: u32) -> bool {
    e.call(REFERENCE_SPACE, &args![reference]).u32() == e.call(REFERENCE_SPACE, &args![actor]).u32()
}

// Typed from 0090dd80
/// The reference callback the acquire search hands to `EnumReferencesCloseToPoint` (no map name;
/// answers false to go on, true only without an actor or a process in acquire states 0 to 3).
/// Skips null, the actor's own and form flag 0x20, 0x4000 or 0x800 references. The reference is
/// wanted when its base form matches `eFormType` (and, for an actor with `pFactiontoAcquire`, it
/// is in that faction), is `pObjecttoAcquire` (for an actor also its levelled original base), or
/// neither is set; not a book the book test holds for, nor a light without its flag 2, nor (type
/// 0x28 while the actor's byte at +0x104 is set) one worth at most 0.0. A wanted reference becomes
/// a new acquire record in `TempObjectList` (state 0, its count and extra list). For a searched
/// type on an actor other than the player, or a container, the container changes' objects not in
/// the inventory and the unworn inventory items that match the settings, in the actor's space,
/// become records of state 1 too; the walked inventory items are deleted.
pub fn acquire_callback(e: &mut Engine, reference: u32, actor: u32) -> bool {
    if reference == 0
        || reference == actor
        || form_flags(e, reference) & (0x20 | FORM_FLAG_4000 | 0x800) != 0
    {
        return false;
    }
    if actor == 0 {
        return true;
    }
    let is_actor = e.vcall(reference, 0x100, &[]).bool();
    let base_form = e.mem.u32(reference.wrapping_add(BASE_FORM));
    let form_type = e.mem.u8(base_form.wrapping_add(4));
    // The actor's process in acquire states 0 to 3 (its word at +0x28).
    let process = match e.mem.u32(actor.wrapping_add(0x68)) {
        0 => 0,
        process if (0..=3).contains(&e.mem.i32(process.wrapping_add(0x28))) => process,
        _ => 0,
    };
    if process == 0 {
        return true;
    }
    let wanted_type = e.mem.u32(process.wrapping_add(FORM_TYPE_FOR_LOCATION));
    let object = |e: &Engine| e.mem.u32(process.wrapping_add(OBJECT_TO_ACQUIRE));
    let mut wanted = if wanted_type != 0 && matches_object_type(e, base_form, wanted_type) {
        let faction = e.mem.u32(process.wrapping_add(FACTION_TO_ACQUIRE));
        faction == 0
            || !is_actor
            || typed_call!(
                FAMILY,
                0x008b_8e90,
                movement::is_in_faction(e, Ptr::new(reference), faction)
            )
    } else if object(e) != 0 {
        object(e) == base_form
            || (is_actor
                && typed_call!(
                    extra_data::FAMILY,
                    0x0042_16f0,
                    extra_data::followers::lev_crea_original_base(
                        e,
                        reference.wrapping_add(EXTRA_LIST)
                    )
                ) == object(e))
    } else {
        e.mem.u32(process.wrapping_add(FORM_TYPE_FOR_LOCATION)) == 0
    };
    match form_type {
        BOOK_FORM_TYPE if e.call(BOOK_TEST, &args![base_form]).bool() => wanted = false,
        LIGHT_FORM_TYPE if e.mem.u32(base_form.wrapping_add(LIGHT_FLAGS)) & 2 == 0 => {
            wanted = false;
        }
        _ => {}
    }
    if form_type == VALUED_FORM_TYPE {
        // `00493bb0`: the actor's byte at +0x104.
        let busy = e.mem.u8(actor.wrapping_add(0x104)) != 0;
        if base_form != 0 {
            let value = e.call(REFERENCE_VALUE, &args![reference]).st0;
            if value <= e.mem.f64(ZERO_DOUBLE) && busy {
                wanted = false;
            }
        }
    }
    let records = process.wrapping_add(TEMP_OBJECT_LIST);
    if wanted {
        let entry = new_acquire_entry(e);
        let base_form = e.mem.u32(reference.wrapping_add(BASE_FORM));
        e.mem.set_u32(entry.wrapping_add(ACQUIRE_FORM), base_form);
        e.mem.set_u32(entry, reference);
        let extra = reference.wrapping_add(EXTRA_LIST);
        let count = typed_call!(
            extra_data::FAMILY,
            0x0041_8770,
            extra_data::access::count(e, extra)
        ) as i16;
        e.mem
            .set_i32(entry.wrapping_add(ACQUIRE_COUNT), i32::from(count));
        e.mem.set_u32(entry.wrapping_add(ACQUIRE_STATE), 0);
        e.mem.set_u32(entry.wrapping_add(ACQUIRE_EXTRA), extra);
        list_add(e, records, entry);
    }
    let searched = acquire_searches_type(e.mem.u32(process.wrapping_add(FORM_TYPE_FOR_LOCATION)))
        && is_actor
        && reference != e.mem.u32(PLAYER);
    if !searched && form_type != CONTAINER_FORM_TYPE {
        return false;
    }
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, reference.wrapping_add(EXTRA_LIST))
    );
    if changes != 0 {
        let first = |e: &mut Engine| {
            typed_call!(
                dispatch::FAMILY,
                0x004b_ffb0,
                dispatch::refs::container_of(e, Ptr::new(changes))
            )
        };
        // The list's first node (`00717e50`: the list + 4).
        let mut node = if first(e) != 0 {
            first(e).wrapping_add(4)
        } else {
            0
        };
        while node != 0 && e.mem.u32(node) != 0 {
            let change = e.mem.u32(node);
            let object = e.mem.u32(change.wrapping_add(4));
            let held = e
                .call(CHANGES_INVENTORY_ITEM, &args![changes, object, 0u32])
                .u32();
            if held == 0 {
                let object = e.mem.u32(change.wrapping_add(4));
                if acquire_settings_match(e, process, object) && same_space(e, reference, actor) {
                    let object = e.mem.u32(change.wrapping_add(4));
                    let entry = new_inventory_entry(e, reference, object);
                    list_add(e, records, entry);
                }
            } else {
                e.call(ITEM_DELETE, &args![held, 1u32]);
            }
            node = e.mem.u32(node.wrapping_add(4));
        }
    }
    let count = e
        .call(REFERENCE_ITEM_COUNT, &args![reference, 0u32, 1u32])
        .i32();
    for index in 0..count.max(0) {
        let item = e
            .call(REFERENCE_ITEM_AT, &args![reference, index as u32, 0u32])
            .u32();
        if item == 0 {
            continue;
        }
        if !e.call(ITEM_WORN, &args![item, 0u32]).bool() {
            let object = e.mem.u32(item.wrapping_add(8));
            if acquire_settings_match(e, process, object) && same_space(e, reference, actor) {
                let object = e.mem.u32(item.wrapping_add(8));
                let entry = new_inventory_entry(e, reference, object);
                list_add(e, records, entry);
                let list = e.mem.u32(item);
                if list != 0 {
                    let first = e.mem.u32(list);
                    e.mem.set_u32(entry.wrapping_add(ACQUIRE_EXTRA), first);
                }
            }
        }
        e.call(ITEM_DELETE, &args![item, 1u32]);
    }
    false
}

/// Moves the actor to the package location's point (`GetLocationCoord`, `SetLocationOnReference`)
/// and answers its cell and world space.
fn move_to_package_location(e: &mut Engine, actor: u32, package: u32) -> (u32, u32) {
    e.with_stack(12, |e, temp| {
        let point = e
            .call(GET_LOCATION_COORD, &args![package, temp, actor])
            .u32();
        e.call(REFERENCE_SET_LOCATION, &args![actor, point]);
    });
    let cell = e.call(PACKAGE_LOCATION_CELL, &args![package, actor]).u32();
    let space = e
        .call(PACKAGE_LOCATION_WORLD_SPACE, &args![package, actor])
        .u32();
    (cell, space)
}

/// The references around the actor within the door search radius through a door callback (the
/// actor's position asked twice, the second answer first, as the exe pushes them).
fn enumerate_doors(e: &mut Engine, actor: u32, callback: u32) {
    let radius = x87_quiet_bits(e.mem.u32(DOOR_SEARCH_RADIUS));
    let first = e.vcall(actor, 0x1f4, &[]).u32();
    let second = e.vcall(actor, 0x1f4, &[]).u32();
    let cell = parent_cell(e, actor);
    let handler = e.mem.u32(DATA_HANDLER);
    e.call(
        ENUM_REFERENCES_CLOSE_TO_POINT,
        &args![handler, cell, second, radius, first, radius, callback, actor],
    );
}

/// Places the actor at a reference's position (`SetLocationOnReference`) and answers its cell and
/// world space.
fn place_at(e: &mut Engine, actor: u32, reference: u32) -> (u32, u32) {
    let position = e.vcall(reference, 0x1f4, &[]).u32();
    e.call(REFERENCE_SET_LOCATION, &args![actor, position]);
    (
        parent_cell(e, reference),
        e.call(REFERENCE_WORLD_SPACE, &args![reference]).u32(),
    )
}

/// The process's slot 0x7f4 ([`process_guard`] on the low processes).
fn guard_slot(e: &mut Engine, process: u32, actor: u32) {
    if slot_target(e, process, 0x7f4) == GUARD_BODY {
        typed_call!(
            FAMILY,
            0x0091_2b00,
            process_guard(e, Ptr::new(process), Ptr::new(actor))
        );
    } else {
        e.vcall(process, 0x7f4, &args![actor]);
    }
}

/// The process's slot 0x230 (`BaseProcess::SetCurrentPackage` on every process class).
fn set_current_package_slot(e: &mut Engine, process: u32, package: u32, actor: u32) {
    if slot_target(e, process, 0x230) == 0x008d_08b0 {
        typed_call!(
            FAMILY,
            0x008d_08b0,
            base_process::set_current_package(e, Ptr::new(process), package, actor)
        );
    } else {
        e.vcall(process, 0x230, &args![package, actor]);
    }
}

// Typed from 0090c3e0
/// `LowProcess::UpdateMissedPackages` (Xbox PDB): plays out the packages the actor missed
/// (`Actor::GetMissedPacks` into a new list, from the date last processed), unless a current
/// package is missable, a script package or of flag 2. Each missed package whose conditions hold
/// (with its target reference) becomes current: with `flag` the script action flags 0x200 (the
/// missed package) and 0x400 (the current one) are set; `SetCurrentPackage` (slot 0x230), the
/// doors step, `SetLocationForPackage(0)`; by procedure the actor is placed at the package
/// location or its target (0, 1, 3, 4, 5, 6; a target reference may be activated) or the guard
/// runs (0xe); the doors step again, the once-a-day mark (the actor's slot 0x28c with the
/// calendar's day) and the door callbacks for lock and unlock packages. Then the list is emptied
/// and deleted; with a cell or world space found the actor's angle is set when asked, it moves
/// there and the current package and data are cleared. Last the actor's process's locked location
/// is cleared (slot 0x1c0 with 0).
pub fn update_missed_packages(e: &mut Engine, this: Ptr, mobile: Ptr, flag: u8) {
    let process = this.addr();
    let actor = base_process::runtime_cast(e, mobile.addr(), MOBILE_OBJECT_TYPE, ACTOR_TYPE);
    let package = current_package(e, process);
    let skip = (actor == 0 || package != 0)
        && (e.mem.u32(package.wrapping_add(PACKAGE_FLAGS)) & PACKAGE_MISSABLE != 0
            || typed_call!(
                forms::FAMILY,
                0x0067_4dd0,
                forms::package::is_script_package(e, package)
            )
            // `008b1ff0`: the package's flag 2.
            || e.mem.u32(package.wrapping_add(PACKAGE_FLAGS)) & 2 != 0);
    if !skip {
        let list = new_list(e);
        let date = x87_store32(f64::from(
            e.mem.u32(process.wrapping_add(DATE_LAST_PROCESSED)),
        ));
        typed_call!(
            FAMILY,
            0x0088_1470,
            actor_core_packages::missed_packs(e, word_as(actor), list, word_as(date))
        );
        let mut node = list;
        let (mut cell, mut space) = (0, 0);
        let mut set_angle = false;
        if !list_empty(e, node) {
            while node != 0 && !list_empty(e, node) {
                let missed = e.mem.u32(node);
                let missed_target = package_target(e, missed);
                let target = if missed_target != 0 {
                    target_reference(e, missed_target)
                } else {
                    0
                };
                clear_locked_location(e, process);
                let conditions = typed_call!(
                    FAMILY,
                    0x0087_eaa0,
                    actor_core::address_40(e, Ptr::new(missed))
                );
                if e.call(CONDITION_IS_TRUE, &args![conditions, actor, target])
                    .bool()
                {
                    let extra = actor.wrapping_add(EXTRA_LIST);
                    if flag != 0 {
                        e.call(SET_ACTION_FLAG, &args![missed, extra, 0x200u32]);
                        let current = current_package(e, process);
                        e.call(SET_ACTION_FLAG, &args![current, extra, 0x400u32]);
                    }
                    set_current_package_slot(e, process, missed, actor);
                    typed_call!(
                        FAMILY,
                        0x008a_6a40,
                        actor_packages::unlock_lock_doors_procedure(e, word_as(actor))
                    );
                    set_location_for_package_slot(e, process, actor);
                    match procedure(e, missed) {
                        5 | 6 => {
                            (cell, space) = move_to_package_location(e, actor, missed);
                            let location = package_location(e, missed);
                            set_angle = location != 0 && location_kind(e, location) == 1;
                        }
                        0 => {
                            let reference = match package_target(e, missed) {
                                0 => 0,
                                missed_target => target_reference(e, missed_target),
                            };
                            if reference != 0 && form_flags(e, reference) & 0x20 == 0 {
                                let position = e.vcall(reference, 0x1f4, &[]).u32();
                                e.call(REFERENCE_SET_LOCATION, &args![actor, position]);
                                set_angle = true;
                                if !e.vcall(reference, 0x100, &[]).bool()
                                    && form_flags(e, reference) & (0x800 | 0x20) == 0
                                {
                                    e.call(
                                        REFERENCE_ACTIVATE,
                                        &args![reference, actor, 0u32, 0u32, 1u32],
                                    );
                                }
                                cell = parent_cell(e, reference);
                                space = e.call(REFERENCE_WORLD_SPACE, &args![reference]).u32();
                            } else {
                                (cell, space) = move_to_package_location(e, actor, missed);
                                set_angle = false;
                            }
                        }
                        3 | 4 => {
                            (cell, space) = move_to_package_location(e, actor, missed);
                            let location = package_location(e, missed);
                            set_angle = location != 0 && location_reference(e, location) != 0;
                        }
                        1 => {
                            let missed_target = package_target(e, missed);
                            let known = missed_target != 0
                                && (target_reference(e, missed_target) != 0
                                    || target_word_of(e, missed_target, 1) != 0
                                    || target_word_of(e, missed_target, 2) != 0);
                            if known {
                                let reference = target_reference(e, missed_target);
                                if reference != 0
                                    && form_flags(e, reference) & 0x20 == 0
                                    && reference != e.mem.u32(PLAYER)
                                {
                                    (cell, space) = place_at(e, actor, reference);
                                    set_angle = false;
                                }
                            }
                        }
                        0xe => guard_slot(e, process, actor),
                        _ => {}
                    }
                    typed_call!(
                        FAMILY,
                        0x008a_6a40,
                        actor_packages::unlock_lock_doors_procedure(e, word_as(actor))
                    );
                    if typed_call!(
                        forms::FAMILY,
                        0x0067_0f90,
                        forms::package::once_per_day(e, missed)
                    ) {
                        let day = low_byte(typed_call!(
                            FAMILY,
                            0x0086_7d60,
                            calendar_day(e, Ptr::new(CALENDAR))
                        ));
                        e.vcall(actor, 0x28c, &args![missed, u32::from(day)]);
                    }
                    if typed_call!(
                        forms::FAMILY,
                        0x0067_0ef0,
                        forms::package::pack_flag_10(e, missed)
                    ) {
                        enumerate_doors(e, actor, LOCK_DOORS_CALLBACK);
                    } else if typed_call!(
                        forms::FAMILY,
                        0x0067_0f10,
                        forms::package::pack_flag_80(e, missed)
                    ) {
                        enumerate_doors(e, actor, UNLOCK_DOORS_CALLBACK);
                    }
                }
                node = e.mem.u32(node.wrapping_add(4));
            }
            if list != 0 {
                typed_call!(
                    scene::FAMILY,
                    0x0047_0470,
                    scene::containers::list_clear(e, Ptr::new(list))
                );
                typed_call!(
                    scene::FAMILY,
                    0x0047_02f0,
                    scene::containers::list_delete(e, Ptr::new(list), 1u32)
                );
            }
            if cell != 0 || space != 0 {
                if set_angle {
                    let angle = x87_quiet_bits(e.mem.u32(FLOAT_MAX_32));
                    e.call(REFERENCE_SET_ANGLE, &args![actor, angle]);
                }
                e.call(REFERENCE_MOVE_TO_NEW_SPACE, &args![actor, cell, space]);
                clear_current_package_slot(e, process);
                clear_current_data_slot(e, process, actor);
            }
        }
        if node != 0 {
            typed_call!(
                scene::FAMILY,
                0x0047_02f0,
                scene::containers::list_delete(e, Ptr::new(node), 1u32)
            );
        }
    }
    let other = e.mem.u32(actor.wrapping_add(0x68));
    clear_locked_location(e, other);
}

/// The process's slot 0x1c0 with 0: `BaseProcess::SetLockedLocation` (`008d8080`, which every
/// process class keeps) is `008d7e00` with the mask 0x80, done in place; anything else through
/// the slot.
fn clear_locked_location(e: &mut Engine, process: u32) {
    set_slot_flag(e, process, 0x1c0, SET_LOCKED_LOCATION_BODY, 0x80, 0);
}

/// A package target's object (kind 1, `00680050`) or object type (kind 2, `00680080`): its word at
/// +4 for that kind, else 0.
#[inline]
fn target_word_of(e: &Engine, target: u32, kind: u8) -> u32 {
    if target_kind(e, target) == kind {
        e.mem.u32(target.wrapping_add(4))
    } else {
        0
    }
}

/// A word's low byte (a byte argument or answer).
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

/// The process's slot 0x33c with thirteen words ([`enter_combat`] on the low processes).
fn enter_combat_words(e: &mut Engine, process: u32, w: [u32; 13]) {
    if slot_target(e, process, 0x33c) == ENTER_COMBAT_BODY {
        typed_call!(
            FAMILY,
            0x0090_dc10,
            enter_combat(
                e,
                Ptr::new(process),
                w[0],
                w[1],
                w[2],
                w[3],
                w[4],
                low_byte(w[5]),
                w[6],
                low_byte(w[7]),
                w[8],
                low_byte(w[9]),
                w[10],
                low_byte(w[11]),
                w[12]
            )
        );
    } else {
        e.vcall(process, 0x33c, &w);
    }
}

/// The process's slot 0x7b4 ([`process_escort`] on the low processes).
fn escort_slot(e: &mut Engine, process: u32, actor: u32) {
    if slot_target(e, process, 0x7b4) == ESCORT_BODY {
        typed_call!(
            FAMILY,
            0x0090_9430,
            process_escort(e, Ptr::new(process), actor)
        );
    } else {
        e.vcall(process, 0x7b4, &args![actor]);
    }
}

/// The process's slot 0x7c8 ([`process_activate`] on the low processes); its answer unread.
fn activate_slot(e: &mut Engine, process: u32, actor: u32, acquire: u8) {
    if slot_target(e, process, 0x7c8) == ACTIVATE_BODY {
        typed_call!(
            FAMILY,
            0x0090_d620,
            process_activate(e, Ptr::new(process), Ptr::new(actor), acquire)
        );
    } else {
        e.vcall(process, 0x7c8, &args![actor, u32::from(acquire)]);
    }
}

/// The process's slot 0x7f8 ([`process_guard_start_travel_to_location`] on the low processes).
fn guard_travel_slot(e: &mut Engine, process: u32, actor: u32, data: u32) {
    if slot_target(e, process, 0x7f8) == GUARD_TRAVEL_BODY {
        typed_call!(
            FAMILY,
            0x0091_2db0,
            process_guard_start_travel_to_location(e, Ptr::new(process), actor, data)
        );
    } else {
        e.vcall(process, 0x7f8, &args![actor, data]);
    }
}
