//! `Actor` (Xbox PDB source unit), part 6, from `008b8f20` to `008bc560` (batch
//! ai-011): the faction change, the character controller's contacts, the `ActorValueOwner` change
//! callbacks (condition, mobility, endurance and the limb and stat callbacks that mark the cached
//! values stale), the `CachedValuesOwner` virtuals that refresh a process's cached values and their
//! setters, `QueueReplacementLocomotion`, the process's flag getters, the idle tests, the two
//! rotate requests, `SetPathfindingFlee`, the iron sights (`SetIronSights`, `GetIronSights` and the
//! player's sighting node and flag), `ApplyConstrTemplate`, the use-weapon package, the action value,
//! the karma callback and its registration and `StartGreetingPlayer` with the player's greeting
//! timer.
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the extra data's faction
//! changes and form, the scene's 3D lookups, the forms' packages and targets, the animation
//! groups, the settings). Every slot is called through the slot and every other callee by address,
//! as the exe calls it; `007052f0` and `004bda70` stay calls by address, as a fix can override
//! them.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! The callbacks' sums stored as floats are one double sum rounded to a float; the endurance
//! callback's chain of four sums is the exe's x87 steps at the running thread's precision
//! (`engine_core::x87`). A float the exe moves through `FLD` and `FSTP` is quieted as `FLD` quiets
//! a signalling NaN, and every compare is the exe's `FCOMP` against its zero and two (doubles in
//! its data) with the flag tests it makes.

use super::{
    actor_ammo, actor_core_packages, actor_dialogue, actor_frame, actor_life_state,
    actor_locomotion, actor_magic, actor_mover, actor_p2_sight, actor_p2_speed, actor_p3, actor_p7,
    actor_steps, actor_update, mobile_object, movement, word_as, FAMILY,
};
use crate::native::to_float;
use crate::{animation, crt, dispatch, extra_data, facegen, forms, game_update, multibound};
use crate::{pathing, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_add, x87_m32, x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The HUD main menu.
const HUD_MAIN_MENU: u32 = 0x011d_96c0;
/// The exe's constants: 0.0 and 1.0 and 2.0 as doubles, the float the iron sights' message waits
/// (`010162c0`), the condition callback's full value (`01016410`) and the float the four floats
/// are reset to (`01012054`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const TWO_DOUBLE: u32 = 0x0101_1590;
const MESSAGE_TIME: u32 = 0x0101_62c0;
const FULL_VALUE: u32 = 0x0101_6410;
const RESET_FLOAT: u32 = 0x0101_2054;
/// The actor's process (+0x68), its actor value owner (+0xa4) and its mover (+0x190).
const PROCESS: u32 = 0x68;
const VALUE_OWNER: u32 = 0xa4;
const MOVER: u32 = 0x190;
/// `CombatFormulas::GetBodyPartCondition` (`cdecl`: owner, actor value, flag; float in ST0).
const BODY_PART_CONDITION: u32 = 0x0064_6800;
/// The animation's slot entry (`ECX` = animation, the slot) and its step object.
const ANIMATION_SLOT: u32 = 0x0049_1040;
const ANIMATION_STEP: u32 = 0x0048_f7f0;
/// The animation kinds' table (entries of 0x24 bytes).
const ANIMATION_KIND_TABLE: u32 = 0x0119_77e4;
/// The HUD's mode object (`0044ddc0` reads its word +8).
const HUD_MODE_OBJECT: u32 = 0x011f_2250;
/// The setting byte of the sighting node and its name `##SightingNode`.
const SIGHTING_NODE_SETTING: u32 = 0x011d_898c;
const SIGHTING_NODE_NAME: u32 = 0x0108_4fa0;
/// The gun wobble's table (a word per index of `00446390`).
const WOBBLE_TABLE: u32 = 0x0118_a838;

/// The double constant of the exe at `at` (a memory operand of an x87 compare).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// The float word at `at`, as `FLD` loads it to push it on (a signalling NaN quieted).
fn moved_float(e: &Engine, at: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(at)))
}

/// The actor's process (its word +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The actor of an actor value owner, as the callbacks take it (null for null).
fn actor_of_owner(owner: u32) -> u32 {
    if owner == 0 {
        0
    } else {
        owner.wrapping_sub(VALUE_OWNER)
    }
}

/// The actor value owner of an actor (null for null).
fn owner_of_actor(actor: u32) -> u32 {
    if actor == 0 {
        0
    } else {
        actor.wrapping_add(VALUE_OWNER)
    }
}

/// The tail of the limb and stat callbacks: when the actor's process holds cached values
/// (`00884920`), `00884940` with `mask`.
fn forward_cached_flags(e: &mut Engine, actor: u32, mask: u32) {
    let process = process_of(e, actor);
    if process == 0
        || !typed_call!(
            FAMILY,
            0x0088_4920,
            movement::word_2c_set(e, Ptr::new(process))
        )
    {
        return;
    }
    let process = process_of(e, actor);
    typed_call!(
        FAMILY,
        0x0088_4940,
        actor_steps::clear_process_cached_flags(e, Ptr::new(process), mask)
    );
}

/// Whether the process the `CachedValuesOwner` `this` (`Actor + 0xa8`) sees at `this - 0x40` holds
/// cached values (`00884920`): that process, read again, or 0.
fn cached_process(e: &mut Engine, this: u32) -> u32 {
    let at = this.wrapping_sub(0x40);
    if e.mem.u32(at) == 0 {
        return 0;
    }
    let process = e.mem.u32(at);
    if typed_call!(
        FAMILY,
        0x0088_4920,
        movement::word_2c_set(e, Ptr::new(process))
    ) {
        e.mem.u32(at)
    } else {
        0
    }
}

/// The body of the cached values' float setters: with cached values (+0x2c), `value` stored at
/// `offset` of them (`FLD`, `FSTP`) and `mask` set in their flags (`008848c0`).
fn set_cached_float(e: &mut Engine, process: u32, offset: u32, value: f32, mask: u32) {
    let at = process.wrapping_add(0x2c);
    if e.mem.u32(at) == 0 {
        return;
    }
    let block = e.mem.u32(at);
    e.mem
        .set_u32(block.wrapping_add(offset), x87_quiet_bits(value.to_bits()));
    let block = e.mem.u32(at);
    typed_call!(
        FAMILY,
        0x0088_48c0,
        actor_core_packages::set_cached_flags(e, Ptr::new(block), mask)
    );
}

/// The body of the cached values' word setters ([`set_cached_float`] with a word).
fn set_cached_word(e: &mut Engine, process: u32, offset: u32, value: u32, mask: u32) {
    let at = process.wrapping_add(0x2c);
    if e.mem.u32(at) == 0 {
        return;
    }
    let block = e.mem.u32(at);
    e.mem.set_u32(block.wrapping_add(offset), value);
    let block = e.mem.u32(at);
    typed_call!(
        FAMILY,
        0x0088_48c0,
        actor_core_packages::set_cached_flags(e, Ptr::new(block), mask)
    );
}

// ---- The faction change and the contacts ----------------------------------------------------

// Typed from 008b8f20
/// The actor's slot 0x48 with `0x80000000`, then its faction changes (`0042e800` of the extra data
/// list `005d43c0` gives), added (`0042e760`) and looked up again when there are none, get
/// `argument` (`00436e10`).
pub fn add_faction_change(e: &mut Engine, this: Ptr, argument: u32) {
    let actor = this.addr();
    e.vcall(actor, 0x48, &args![0x8000_0000u32]);
    let list = e.call(0x005d_43c0, &args![actor]).u32();
    let mut changes = typed_call!(
        extra_data::FAMILY,
        0x0042_e800,
        extra_data::more_setters::faction_changes(e, list)
    );
    if changes == 0 {
        let list = e.call(0x005d_43c0, &args![actor]).u32();
        typed_call!(
            extra_data::FAMILY,
            0x0042_e760,
            extra_data::more_setters::add_faction_changes(e, list)
        );
        let list = e.call(0x005d_43c0, &args![actor]).u32();
        changes = typed_call!(
            extra_data::FAMILY,
            0x0042_e800,
            extra_data::more_setters::faction_changes(e, list)
        );
    }
    if changes != 0 {
        e.call(0x0043_6e10, &args![changes, argument]);
    }
}

// Typed from 008b8f90
/// The contacts the actor's character controller recorded (the list at its +0x648, walked with
/// the leaves `008256d0`, `006815c0`, `00726070`): a contact's reference other than the player's
/// (`0089f4e0`) answering its slot 0x224 gets `009b4bf0` (the controller and the contact's two
/// vectors) when its slot 0x304 answers 3; any other reference takes the impact damage
/// (`0062be90` of the contact's values `004b5400` and `00457990`) when it is above 0, through a
/// new `HitData` and `Actor::HitMe`. The C++ exception frame is left out.
pub fn controller_contacts(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this)) == 0 {
        return;
    }
    let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    let mut node = typed_call!(FAMILY, 0x008b_9220, contact_list(e, Ptr::new(controller))).addr();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let contact = e.mem.u32(at);
        contact_event(e, actor, contact);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// One contact of [`controller_contacts`].
fn contact_event(e: &mut Engine, actor: u32, contact: u32) {
    let body = if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, contact)) != 0 {
        let proxy = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, contact));
        let object = typed_call!(
            dispatch::FAMILY,
            0x004a_e750,
            dispatch::scene::character_proxy(e, Ptr::new(proxy))
        );
        e.call(0x004b_5a20, &args![object]).u32()
    } else {
        0
    };
    let object = if body != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, body))
    } else {
        0
    };
    let reference = if object != 0 {
        typed_call!(
            scene::FAMILY,
            0x0056_f930,
            scene::helpers::reference_for_3d(e, object)
        )
    } else {
        0
    };
    if reference == 0 {
        return;
    }
    let player = e.mem.u32(PLAYER);
    if reference
        == typed_call!(
            FAMILY,
            0x0089_f4e0,
            actor_p3::fn_0089f4e0(e, Ptr::new(player))
        )
    {
        return;
    }
    if e.vcall(reference, 0x224, &[]).u8() != 0 {
        if e.vcall(reference, 0x304, &[]).u32() == 3 {
            let controller = typed_call!(
                FAMILY,
                0x0093_06d0,
                mobile_object::char_controller(e, Ptr::new(actor))
            );
            let word = |e: &Engine, at: u32| e.mem.u32(contact.wrapping_add(at));
            let words = args![
                reference,
                controller,
                word(e, 4),
                word(e, 8),
                word(e, 0xc),
                word(e, 0x10),
                word(e, 0x14),
                word(e, 0x18)
            ];
            e.call(0x009b_4bf0, &words);
        }
        return;
    }
    let first = typed_call!(
        pathing::FAMILY,
        0x0045_7990,
        pathing::point::length(e, Ptr::new(contact.wrapping_add(0x1c)))
    );
    let inner = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, contact));
    let second = e.call(0x004b_5400, &args![inner]).f32();
    let damage = e.call(0x0062_be90, &args![second, first]).f32();
    let positive = f64::from(damage) > double_at(e, ZERO_DOUBLE);
    if !positive {
        return;
    }
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x64)).addr();
    let hit_data = if block != 0 {
        e.call(0x009b_4d90, &args![block]).u32()
    } else {
        0
    };
    e.with_stack(4, |e, slot| {
        typed_call!(
            FAMILY,
            0x008c_1c30,
            actor_p7::construct_hit_data_pointer(e, word_as(slot), word_as(hit_data))
        );
        let hit = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        e.call(0x009b_58d0, &args![hit, reference, actor, damage, contact]);
        let hit = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        e.call(0x0089_a760, &args![actor, hit, 0u32]);
        typed_call!(
            FAMILY,
            0x008c_1c60,
            actor_p7::release_hit_data_pointer(e, word_as(slot))
        );
    });
}

// Typed from 008b9220
/// The contact list's head inside a character controller (its +0x648).
pub fn contact_list(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0x648))
}

// ---- The condition callbacks ------------------------------------------------------------------

// Typed from 008b9240
/// `Actor::ConditionModifiedCallback` (Xbox PDB; `cdecl(owner, index, previous, change, source)`):
/// with the owner's value of `index` (its slot 0xc): the player's limb reset in the surgery menu
/// (`007e5810`) for a limb when the actor's slot 0x360 holds; for an actor that holds it, a fall
/// not of `0x48` that cripples (value at most 0, `previous` above 0) shows the crippled HUD
/// (`0077eaf0`), the pain (`008a7d50`) and the statistic (`004d5c60`); for one that does not, a
/// fall of a limb (`0x19` to `0x1f`): `0x1f` crippled gets slot 0x394 with the full value, and a
/// limb the player crippled shows the message. For `0x48` the legs queue the replacement
/// locomotion; a change of `0x19` marks the cached values stale (`0x100`); the legs and `0x48`
/// refresh after the limb change (`008848e0`). The stack cookie's check is left out.
pub fn condition_modified(
    e: &mut Engine,
    owner: Ptr,
    index: i32,
    previous: f32,
    change: f32,
    source: Ptr,
) {
    if owner.addr() == 0 {
        return;
    }
    let actor = actor_of_owner(owner.addr());
    let source_actor = actor_of_owner(source.addr());
    if actor == 0 {
        return;
    }
    let value = e.vcall(owner.addr(), 0xc, &args![index]).f32();
    let zero = double_at(e, ZERO_DOUBLE);
    let limb = (0x19..=0x1e).contains(&index);
    if e.vcall(actor, 0x360, &[]).u8() != 0 && limb && actor == e.mem.u32(PLAYER) {
        e.call(0x007e_5810, &args![index]);
    }
    let falls = f64::from(change) < zero;
    let crippled = f64::from(value) <= zero && f64::from(previous) > zero;
    if e.vcall(actor, 0x360, &[]).u8() != 0 && falls && index != 0x48 {
        if crippled {
            let hud = e.mem.u32(HUD_MAIN_MENU);
            e.call(0x0077_eaf0, &args![hud]);
            typed_call!(
                FAMILY,
                0x008a_7d50,
                actor_ammo::trigger_pain(e, Ptr::new(actor), 1u8, 0u8)
            );
            e.call(0x004d_5c60, &args![0x1eu32]);
        }
    } else if falls && (limb || index == 0x1f) {
        if index == 0x1f && crippled {
            let full = moved_float(e, FULL_VALUE);
            e.vcall(actor, 0x394, &args![0u32, full]);
        }
        if crippled
            && actor != e.mem.u32(PLAYER)
            && source_actor == e.mem.u32(PLAYER)
            && e.vcall(actor, 0x22c, &args![0u32]).u8() == 0
            && e.mem.u32(HUD_MAIN_MENU) != 0
        {
            limb_message(e, actor, index);
        }
    }
    if index == 0x48 {
        legs_locomotion(e, actor, value, previous, change);
    }
    if index == 0x19 && f64::from(change) != zero {
        forward_cached_flags(e, actor, 0x100);
    }
    if index == 0x1d || index == 0x1e || index == 0x48 {
        typed_call!(
            FAMILY,
            0x0088_48e0,
            actor_core_packages::clear_process_flag_4000(e, Ptr::new(actor))
        );
    }
}

/// The `0x48` block of [`condition_modified`]: the legs' conditions (`00646800` of `0x1d` and
/// `0x1e`); crippling queues `(1, 0, 1)` for each leg at most 0, a change from exactly 0 queues
/// `(0, 1, 1)` for each.
fn legs_locomotion(e: &mut Engine, actor: u32, value: f32, previous: f32, change: f32) {
    let zero = double_at(e, ZERO_DOUBLE);
    let owner = owner_of_actor(actor);
    let left = e
        .call(BODY_PART_CONDITION, &args![owner, 0x1du32, 0u32])
        .f32();
    let owner = owner_of_actor(actor);
    let right = e
        .call(BODY_PART_CONDITION, &args![owner, 0x1eu32, 0u32])
        .f32();
    let (a, b) = if f64::from(value) <= zero && f64::from(previous) > zero {
        (1.0, 0.0)
    } else if f64::from(previous) == zero && f64::from(change) != zero {
        (0.0, 1.0)
    } else {
        return;
    };
    for leg in [left, right] {
        if f64::from(leg) <= zero {
            typed_call!(
                FAMILY,
                0x008b_a090,
                queue_replacement_locomotion(e, Ptr::new(actor), a, b, 1.0)
            );
        }
    }
}

/// The message [`condition_modified`] shows when the player cripples another actor's limb: the
/// limb's text (`006495d0` of the body part's name, `005e5130` and `006838b0` of the base form's
/// body part data, its slot 0x180) after the actor's name (`0055d520`), `"%s %s"` (`00406d00`),
/// shown by the HUD (`00775380`) with the happy Vault Boy and the pop-up sound.
fn limb_message(e: &mut Engine, actor: u32, index: i32) {
    e.with_stack(200, |e, limb_text| {
        e.with_stack(500, |e, message| {
            e.call(0x0040_46f0, &args![limb_text, 0x0101_1584u32]);
            let base = typed_call!(
                extra_data::FAMILY,
                0x0041_81e0,
                extra_data::access::save_form(e, actor)
            );
            let parts = e.vcall(base, 0x180, &[]).u32();
            let mut name = 0;
            if parts != 0 {
                let part = e.call(0x005e_5130, &args![parts, index]).u32();
                if part != 0 {
                    name = typed_call!(
                        dispatch::FAMILY,
                        0x0068_38b0,
                        dispatch::scene::collision_word(e, Ptr::new(part))
                    );
                }
            }
            e.call(0x0064_95d0, &args![index, name, limb_text, 200u32]);
            let actor_name = e.call(0x0055_d520, &args![actor]).u32();
            e.call(
                0x0040_6d00,
                &args![message, 500u32, 0x0101_2058u32, actor_name, limb_text],
            );
            let time = moved_float(e, MESSAGE_TIME);
            let hud = e.mem.u32(HUD_MAIN_MENU);
            e.call(
                0x0077_5380,
                &args![
                    hud,
                    message,
                    1u32,
                    0x0103_a830u32,
                    0x0102_5cc4u32,
                    time,
                    0u32
                ],
            );
        });
    });
}

// Typed from 008b9830
/// `Actor::MobilityConditionModifiedCallback` (Xbox PDB; `cdecl`): [`condition_modified`]; for a
/// leg (`0x1d`, `0x1e`), unless the owner's slot 8 answers for `0x48`, the replacement locomotion
/// queued with 1 for a `previous` above 0 or NaN (else 0), the leg's condition and the other's
/// (`00646800`, after `00884f80`).
pub fn mobility_condition_modified(
    e: &mut Engine,
    owner: Ptr,
    index: i32,
    previous: f32,
    change: f32,
    source: Ptr,
) {
    if owner.addr() == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x008b_9240,
        condition_modified(
            e,
            owner,
            index,
            x87_quiet(previous),
            x87_quiet(change),
            source
        )
    );
    if index != 0x1d && index != 0x1e {
        return;
    }
    if e.vcall(owner.addr(), 0x8, &args![0x48u32]).u32() != 0 {
        return;
    }
    let actor = actor_of_owner(owner.addr());
    let above = f64::from(previous);
    let flag: f32 = if above <= double_at(e, ZERO_DOUBLE) {
        0.0
    } else {
        1.0
    };
    let other_index: u32 = if index == 0x1d { 0x1e } else { 0x1d };
    let other = e
        .call(
            BODY_PART_CONDITION,
            &args![owner_of_actor(actor), other_index, 0u32],
        )
        .f32();
    typed_call!(
        FAMILY,
        0x0088_4f80,
        actor_p2_speed::clear_cached_speeds(e, Ptr::new(actor))
    );
    let current = e
        .call(
            BODY_PART_CONDITION,
            &args![owner_of_actor(actor), index, 0u32],
        )
        .f32();
    typed_call!(
        FAMILY,
        0x008b_a090,
        queue_replacement_locomotion(e, Ptr::new(actor), flag, current, other)
    );
}

// Typed from 008b9960
/// The callback of the actor values `0x10` and `0x16` (`cdecl`): with a process, the owner's slot
/// 0x20 against `previous + change` (stored as a float): a fall (`change` below 0) to below the
/// slot's value sets the process flag `0x20000000` (`0x10`) or `0x40000000` (`0x16`) through
/// `008acf70`, a rise (`change` above 0) to at least it clears it.
pub fn health_or_fatigue_modified(
    e: &mut Engine,
    owner: Ptr,
    index: i32,
    previous: f32,
    change: f32,
) {
    if owner.addr() == 0 || (index != 0x10 && index != 0x16) {
        return;
    }
    let actor = actor_of_owner(owner.addr());
    if process_of(e, actor) == 0 {
        return;
    }
    let sum = f64::from(to_float(f64::from(previous) + f64::from(change)));
    let current = f64::from(e.vcall(owner.addr(), 0x20, &args![index]).f32());
    let zero = double_at(e, ZERO_DOUBLE);
    let fall = f64::from(change) < zero && current > sum;
    let rise = f64::from(change) > zero && current <= sum;
    let mask = if index == 0x10 {
        0x2000_0000u32
    } else {
        0x4000_0000
    };
    if fall || rise {
        let process = process_of(e, actor);
        typed_call!(
            FAMILY,
            0x008a_cf70,
            actor_life_state::set_process_flag(
                e,
                Ptr::new(process),
                word_as(mask),
                word_as(u32::from(fall))
            )
        );
    }
}

// ---- The cached values' stat callbacks, getters and setters ---------------------------------

// Typed from 008b9ab0
/// A stat callback (`cdecl`): the cached values flagged `0x10` stale.
pub fn medicine_modified(e: &mut Engine, owner: Ptr) {
    if owner.addr() != 0 {
        forward_cached_flags(e, actor_of_owner(owner.addr()), 0x10);
    }
}

// Typed from 008b9b10
/// A stat callback (`cdecl`): the cached values flagged `0x80000000` stale.
pub fn survival_modified(e: &mut Engine, owner: Ptr) {
    if owner.addr() != 0 {
        forward_cached_flags(e, actor_of_owner(owner.addr()), 0x8000_0000);
    }
}

// Typed from 008b9cc0
/// A stat callback (`cdecl`): the cached values flagged `0x20` stale.
pub fn paralysis_modified(e: &mut Engine, owner: Ptr) {
    if owner.addr() != 0 {
        forward_cached_flags(e, actor_of_owner(owner.addr()), 0x20);
    }
}

// Typed from 008b9db0
/// A stat callback (`cdecl`): the cached values flagged `0x40` stale.
pub fn healing_rate_modified(e: &mut Engine, owner: Ptr) {
    if owner.addr() != 0 {
        forward_cached_flags(e, actor_of_owner(owner.addr()), 0x40);
    }
}

// Typed from 008ba210
/// A stat callback (`cdecl`): the cached values flagged `0x800` stale.
pub fn value_39_modified(e: &mut Engine, owner: Ptr) {
    if owner.addr() != 0 {
        forward_cached_flags(e, actor_of_owner(owner.addr()), 0x800);
    }
}

// Typed from 008b9790
/// `CachedValuesOwner` slot (`this` = `Actor + 0xa8`): the actor value `0x19` (the owner's slot
/// 0xc), stored by [`set_cached_perception`] when the process holds cached values; returned.
pub fn cached_perception(e: &mut Engine, this: Ptr) -> f32 {
    let owner = this.addr().wrapping_sub(4);
    let value = e.vcall(owner, 0xc, &args![0x19u32]).f32();
    let process = cached_process(e, this.addr());
    if process != 0 {
        typed_call!(
            FAMILY,
            0x008b_97f0,
            set_cached_perception(e, Ptr::new(process), value)
        );
    }
    value
}

// Typed from 008b97f0
/// `CachedValues::fCachedPerceptionCondition` (Xbox PDB, +0x28) of the process's cached values,
/// flag `0x100`.
pub fn set_cached_perception(e: &mut Engine, this: Ptr, value: f32) {
    set_cached_float(e, this.addr(), 0x28, value, 0x100);
}

/// The owner [`cached_medicine`] and [`cached_survival`] hand on: `this - 4`, null when `this -
/// 0xa8` is.
fn computing_owner(this: Ptr) -> u32 {
    if this.addr().wrapping_sub(0xa8) == 0 {
        0
    } else {
        this.addr().wrapping_sub(4)
    }
}

// Typed from 008b9b70
/// `CachedValuesOwner` slot: the medicine effectiveness (`00649530` of the owner), stored by
/// [`set_cached_medicine`] when the process holds cached values; returned.
pub fn cached_medicine(e: &mut Engine, this: Ptr) -> f32 {
    let value = e.call(0x0064_9530, &args![computing_owner(this)]).f32();
    let process = cached_process(e, this.addr());
    if process != 0 {
        typed_call!(
            FAMILY,
            0x008b_9be0,
            set_cached_medicine(e, Ptr::new(process), value)
        );
    }
    value
}

// Typed from 008b9be0
/// `CachedValues::fCachedMedicineEffectivenessMult` (Xbox PDB, +0x14), flag `0x10`.
pub fn set_cached_medicine(e: &mut Engine, this: Ptr, value: f32) {
    set_cached_float(e, this.addr(), 0x14, value, 0x10);
}

// Typed from 008b9c10
/// `CachedValuesOwner` slot: the survival effectiveness (`00649580` of the owner), stored by
/// [`set_cached_survival`]; returned.
pub fn cached_survival(e: &mut Engine, this: Ptr) -> f32 {
    let value = e.call(0x0064_9580, &args![computing_owner(this)]).f32();
    let process = cached_process(e, this.addr());
    if process != 0 {
        typed_call!(
            FAMILY,
            0x008b_9c80,
            set_cached_survival(e, Ptr::new(process), value)
        );
    }
    value
}

// Typed from 008b9c80
/// `CachedValues::fCachedSurvivalEffectivenessMult` (Xbox PDB, +0x18), flag `0x80000000`.
pub fn set_cached_survival(e: &mut Engine, this: Ptr, value: f32) {
    set_cached_float(e, this.addr(), 0x18, value, 0x8000_0000);
}

// Typed from 008b9d20
/// `CachedValuesOwner` slot: the actor value `0x2f`, stored by [`set_cached_paralysis`]; returned.
pub fn cached_paralysis(e: &mut Engine, this: Ptr) -> f32 {
    let owner = this.addr().wrapping_sub(4);
    let value = e.vcall(owner, 0xc, &args![0x2fu32]).f32();
    let process = cached_process(e, this.addr());
    if process != 0 {
        typed_call!(
            FAMILY,
            0x008b_9d80,
            set_cached_paralysis(e, Ptr::new(process), value)
        );
    }
    value
}

// Typed from 008b9d80
/// `CachedValues::fCachedParalysis` (Xbox PDB, +0x1c), flag `0x20`.
pub fn set_cached_paralysis(e: &mut Engine, this: Ptr, value: f32) {
    set_cached_float(e, this.addr(), 0x1c, value, 0x20);
}

// Typed from 008b9e10
/// `CachedValuesOwner` slot: the actor value `0xf`, stored by [`set_cached_healing_rate`];
/// returned.
pub fn cached_healing_rate(e: &mut Engine, this: Ptr) -> f32 {
    let owner = this.addr().wrapping_sub(4);
    let value = e.vcall(owner, 0xc, &args![0xfu32]).f32();
    let process = cached_process(e, this.addr());
    if process != 0 {
        typed_call!(
            FAMILY,
            0x008b_9e70,
            set_cached_healing_rate(e, Ptr::new(process), value)
        );
    }
    value
}

// Typed from 008b9e70
/// `CachedValues::fCachedHealingRate` (Xbox PDB, +0x20), flag `0x40`.
pub fn set_cached_healing_rate(e: &mut Engine, this: Ptr, value: f32) {
    set_cached_float(e, this.addr(), 0x20, value, 0x40);
}

// Typed from 008b9ff0
/// `CachedValuesOwner` slot: the actor value `0xf`, stored by [`set_cached_endurance`]; returned.
pub fn cached_endurance(e: &mut Engine, this: Ptr) -> f32 {
    let owner = this.addr().wrapping_sub(4);
    let value = e.vcall(owner, 0xc, &args![0xfu32]).f32();
    let process = cached_process(e, this.addr());
    if process != 0 {
        typed_call!(
            FAMILY,
            0x008b_a050,
            set_cached_endurance(e, Ptr::new(process), value)
        );
    }
    value
}

// Typed from 008ba050
/// `CachedValues::fCachedEndurance` (Xbox PDB, +0x24), flag `0x80`.
pub fn set_cached_endurance(e: &mut Engine, this: Ptr, value: f32) {
    set_cached_float(e, this.addr(), 0x24, value, 0x80);
}

// Typed from 008bbe20
/// `CachedValuesOwner` slot: the owner's slot 8 for 0, stored by [`set_cached_word_30`] when the
/// process holds cached values; returned.
pub fn cached_word_30(e: &mut Engine, this: Ptr) -> u32 {
    let value = e
        .vcall(this.addr().wrapping_sub(4), 0x8, &args![0u32])
        .u32();
    let process = cached_process(e, this.addr());
    if process != 0 {
        typed_call!(
            FAMILY,
            0x008b_be70,
            set_cached_word_30(e, Ptr::new(process), value)
        );
    }
    value
}

// Typed from 008bbe70
/// The process's cached values' word +0x30, flag `0x400`.
pub fn set_cached_word_30(e: &mut Engine, this: Ptr, value: u32) {
    set_cached_word(e, this.addr(), 0x30, value, 0x400);
}

// Typed from 008bbeb0
/// `CachedValuesOwner` slot: the owner's slot 8 for `0x39`, stored by [`set_cached_word_34`];
/// returned.
pub fn cached_word_34(e: &mut Engine, this: Ptr) -> u32 {
    let value = e
        .vcall(this.addr().wrapping_sub(4), 0x8, &args![0x39u32])
        .u32();
    let process = cached_process(e, this.addr());
    if process != 0 {
        typed_call!(
            FAMILY,
            0x008b_bf00,
            set_cached_word_34(e, Ptr::new(process), value)
        );
    }
    value
}

// Typed from 008bbf00
/// The process's cached values' word +0x34, flag `0x800`.
pub fn set_cached_word_34(e: &mut Engine, this: Ptr, value: u32) {
    set_cached_word(e, this.addr(), 0x34, value, 0x800);
}

// ---- Endurance and the replacement locomotion ---------------------------------------------------

// Typed from 008b9ea0
/// `Actor::EnduranceModifiedCallback` (Xbox PDB; `cdecl(owner, _, previous, change)`): the cached
/// values flagged `0x80` stale; on a fall, when the owner's slot 0x14 of `0x10` is below 0, the
/// sum of the slots 0x18 and 0x10 of `0x10`, the base health (`005f0b00`), that value and the
/// adjustment (`006436c0` of `previous + change`), as the exe's x87 steps make it: below 0, the
/// actor value `0x10` restored by `1 - sum` (`0088b740`).
pub fn endurance_modified(e: &mut Engine, owner: Ptr, _unused: u32, previous: f32, change: f32) {
    if owner.addr() == 0 {
        return;
    }
    let actor = actor_of_owner(owner.addr());
    forward_cached_flags(e, actor, 0x80);
    let zero = double_at(e, ZERO_DOUBLE);
    let falls = f64::from(change) < zero;
    if !falls {
        return;
    }
    let actor_owner = actor.wrapping_add(VALUE_OWNER);
    let value = e.vcall(actor_owner, 0x14, &args![0x10u32]).f32();
    let below = f64::from(value) < zero;
    if !below {
        return;
    }
    let sum = to_float(f64::from(previous) + f64::from(change));
    let adjustment = e.call(0x0064_36c0, &args![owner, sum]).f32();
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    );
    let health = typed_call!(
        forms::FAMILY,
        0x005f_0b00,
        forms::actor_base::get_health(e, base)
    ) as i32;
    let second = e.vcall(actor_owner, 0x18, &args![0x10u32]).f64();
    let partial = x87_add(second, f64::from(health));
    let first = e.vcall(actor_owner, 0x10, &args![0x10u32]).f64();
    let total = x87_add(
        x87_add(x87_add(first, partial), x87_m32(value.to_bits())),
        x87_m32(adjustment.to_bits()),
    );
    let total = to_float(total);
    if f64::from(total) < zero {
        let amount = to_float(x87_add(-f64::from(total), double_at(e, ONE_DOUBLE)));
        typed_call!(
            FAMILY,
            0x0088_b740,
            actor_p2_sight::restore_actor_value(e, Ptr::new(actor), 0x10u32, word_as(amount))
        );
    }
}

// Typed from 008ba090
/// `Actor::QueueReplacementLocomotion` (Xbox PDB; `cdecl(actor, a, b, c)`): with `b - a` and
/// `a + c` stored as floats, a fall with the sum exactly 2 and `b` 0 asks `008b7360(actor, 1, 0)`;
/// a rise with the sum below 2, `b` not 0 and `c` above 0 asks `008b7360(actor, 0, 0)`.
pub fn queue_replacement_locomotion(e: &mut Engine, this: Ptr, a: f32, b: f32, c: f32) {
    let delta = f64::from(to_float(f64::from(b) - f64::from(a)));
    let sum = f64::from(to_float(f64::from(a) + f64::from(c)));
    let zero = double_at(e, ZERO_DOUBLE);
    let two = double_at(e, TWO_DOUBLE);
    let actor = this.addr();
    if delta < zero {
        if sum == two && f64::from(b) == zero {
            typed_call!(
                FAMILY,
                0x008b_7360,
                actor_locomotion::reload_locomotion(e, Ptr::new(actor), 1u8, 0u32)
            );
        }
    } else if delta > zero && sum < two && f64::from(b) != zero && f64::from(c) > zero {
        typed_call!(
            FAMILY,
            0x008b_7360,
            actor_locomotion::reload_locomotion(e, Ptr::new(actor), 0u8, 0u32)
        );
    }
}

// ---- The other callbacks ----------------------------------------------------------------------

// Typed from 008ba140
/// A callback (`cdecl`): with a process (`008d8520`), its combat controller's state applied
/// (`008a0330`, `005c1ae0`) when the actor's slot 0x428 has one, and the process's slots 0x68 and
/// 0x6c with the actor; then the cached values flagged `0x400` stale.
pub fn combat_value_modified(e: &mut Engine, owner: Ptr) {
    if owner.addr() == 0 {
        return;
    }
    let actor = actor_of_owner(owner.addr());
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        if e.vcall(actor, 0x428, &[]).u32() != 0 {
            let state = typed_call!(
                FAMILY,
                0x008a_0330,
                actor_p3::fn_008a0330(e, Ptr::new(actor))
            );
            e.call(0x005c_1ae0, &args![state]);
        }
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x68, &args![actor]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x6c, &args![actor]);
    }
    forward_cached_flags(e, actor, 0x400);
}

// Typed from 008ba270
/// A callback (`cdecl`): the actor's slot 0x3c4.
pub fn slot_3c4_callback(e: &mut Engine, owner: Ptr) {
    if owner.addr() != 0 {
        e.vcall(actor_of_owner(owner.addr()), 0x3c4, &[]);
    }
}

// Typed from 008ba2b0
/// A callback (`cdecl`): `008c4400` on the actor.
pub fn callback_8c4400(e: &mut Engine, owner: Ptr) {
    if owner.addr() != 0 {
        typed_call!(
            FAMILY,
            0x008c_4400,
            actor_magic::reset_radiation_resistance_mult(e, word_as(actor_of_owner(owner.addr())))
        );
    }
}

// Typed from 008ba2f0
/// A callback (`cdecl(owner, _, threshold)`): when the actor's slot 0x360 holds, the player's slot
/// 0x358 is asked, then god mode (`009526b0`) or else whether `threshold` is above the player's
/// `008a0c20`; when the player answered and the threshold is not above, the surprised Vault Boy's
/// message (`004c69f0` on `011d4618`, `007052f0`).
pub fn surprised_message(e: &mut Engine, owner: Ptr, _unused: u32, threshold: f32) {
    if owner.addr() == 0 {
        return;
    }
    let actor = actor_of_owner(owner.addr());
    if e.vcall(actor, 0x360, &[]).u8() == 0 {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let answered = e.vcall(player, 0x358, &[]).u8();
    let above = if e.call(0x0095_26b0, &[]).u8() != 0 {
        false
    } else {
        let player = e.mem.u32(PLAYER);
        let value = f64::from(typed_call!(
            FAMILY,
            0x008a_0c20,
            actor_p3::fn_008a0c20(e, Ptr::new(player))
        ));
        f64::from(threshold) > value
    };
    if answered != 0 && !above {
        let time = moved_float(e, MESSAGE_TIME);
        let message = e.call(0x004c_69f0, &args![0x011d_4618u32]).u32();
        e.call(
            0x0070_52f0,
            &args![message, 0u32, 0x0104_9638u32, 0u32, time, 0u32],
        );
    }
}

// ---- The process's flag getters and the idles -----------------------------------------------

/// The flag getters: 0 without a process, else the process's `slot` (`AL`; the process read
/// again).
fn process_flag(e: &mut Engine, this: Ptr, slot: u32) -> u8 {
    if process_of(e, this.addr()) == 0 {
        return 0;
    }
    let process = process_of(e, this.addr());
    e.vcall(process, slot, &[]).u8()
}

// Typed from 008ba440
/// `Actor::IsHeavyBodyArmorWorn` (Xbox PDB): the process's slot 0x6e8, 0 without one.
pub fn heavy_armor_worn(e: &mut Engine, this: Ptr) -> u8 {
    process_flag(e, this, 0x6e8)
}

// Typed from 008ba470
/// The process's slot 0x6f0, 0 without one.
pub fn process_slot_6f0(e: &mut Engine, this: Ptr) -> u8 {
    process_flag(e, this, 0x6f0)
}

// Typed from 008ba4a0
/// `Actor::IsAnimIdleQuequed` (Xbox PDB): whether the process's pending flags (its slot 0x618; the
/// process is not tested for null) hold any of `0x4`, `0x8`, `0x10`, `0x40`, `0x80`, `0x100`,
/// `0x400`, `0x800`, `0x1000`, `0x2000`.
pub fn anim_idle_queued(e: &mut Engine, this: Ptr) -> bool {
    let process = process_of(e, this.addr());
    let flags = e.vcall(process, 0x618, &[]).u32();
    flags & 0x3ddc != 0
}

// Typed from 008ba530
/// `Actor::IsPlayingLowerBodySpecialIdle` (Xbox PDB): with an animation (the actor's slot 0x1e4),
/// the type (`00825c00`) of its group +0x128 when an idle is queued, else of its group +0x124 when
/// a special idle plays (`004985b0`); whether it is 1, 7 or `0x14`.
pub fn playing_lower_body_special_idle(e: &mut Engine, this: Ptr) -> bool {
    let animation = e.vcall(this.addr(), 0x1e4, &[]).u32();
    if animation == 0 {
        return false;
    }
    let group_at = |slot: u32| animation.wrapping_add(slot);
    let mut group_type = u32::MAX;
    if typed_call!(FAMILY, 0x008b_a4a0, anim_idle_queued(e, this))
        && typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, group_at(0x128))
        ) != 0
    {
        let group = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, group_at(0x128))
        );
        group_type = typed_call!(
            scene::FAMILY,
            0x0082_5c00,
            scene::frame::word_at_14(e, Ptr::new(group))
        );
    } else if e.call(0x0049_85b0, &args![animation]).u8() != 0
        && typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, group_at(0x124))
        ) != 0
    {
        let group = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, group_at(0x124))
        );
        group_type = typed_call!(
            scene::FAMILY,
            0x0082_5c00,
            scene::frame::word_at_14(e, Ptr::new(group))
        );
    }
    matches!(group_type, 1 | 7 | 0x14)
}

// ---- The rotate requests and the flee -------------------------------------------------------

/// Whether [`rotate_towards`] and [`rotate_by_angle`] stop before the request: the actor cannot
/// move (`008843a0`), or it has a process at level 0 (`0045cd60`) whose word +0x2ac is set.
fn rotation_blocked(e: &mut Engine, this: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x0088_43a0, actor_core_packages::can_move(e, this)) {
        return true;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    process != 0
        && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0
        && typed_call!(FAMILY, 0x008b_b5a0, process_word_2ac(e, Ptr::new(process))) != 0
}

// Typed from 008bb520
/// `ActorMover::RequestRotateActor` (`009dce20`) of the vector (copied as it is) and `flag`, unless
/// [`rotation_blocked`] (true then).
pub fn rotate_towards(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32, flag: u8) -> bool {
    if rotation_blocked(e, this) {
        return true;
    }
    let mover = e.mem.u32(this.addr().wrapping_add(MOVER));
    typed_call!(
        FAMILY,
        0x009d_ce20,
        actor_mover::request_rotate_to_point(e, Ptr::new(mover), x, y, z, flag)
    )
}

// Typed from 008bb5a0
/// The process's word +0x2ac.
pub fn process_word_2ac(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x2ac))
}

// Typed from 008bb5c0
/// `ActorMover::RequestRotateActor_ov2` (`009dce80`) of the angle (pushed through `FLD`) and
/// `flag`, unless [`rotation_blocked`] (true then).
pub fn rotate_by_angle(e: &mut Engine, this: Ptr, angle: f32, flag: u8) -> bool {
    if rotation_blocked(e, this) {
        return true;
    }
    let mover = e.mem.u32(this.addr().wrapping_add(MOVER));
    typed_call!(
        FAMILY,
        0x009d_ce80,
        actor_mover::request_rotate(e, Ptr::new(mover), word_as(x87_quiet(angle)), flag)
    )
}

// Typed from 008bb630
/// `Actor::SetPathfindingFlee` (Xbox PDB): the mover's `009dba30` with the word (`AL` answered).
pub fn set_pathfinding_flee(e: &mut Engine, this: Ptr, value: u32) -> u8 {
    let mover = e.mem.u32(this.addr().wrapping_add(MOVER));
    u8::from(typed_call!(
        FAMILY,
        0x009d_ba30,
        actor_mover::request_path(e, Ptr::new(mover), Ptr::new(value))
    ))
}

// ---- The iron sights ------------------------------------------------------------------------

// Typed from 008bbbd0
/// The byte +0x650 (the player's flag the iron sights test).
pub fn byte_650(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x650))
}

// Typed from 008bbbf0
/// The word +0xe34 set (the player's sighting node).
pub fn set_sighting_node(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0xe34), value);
}

// Typed from 008bbc10
/// `Actor::GetIronSights` (Xbox PDB): the process's slot 0x404, 0 without one.
pub fn iron_sights(e: &mut Engine, this: Ptr) -> u8 {
    process_flag(e, this, 0x404)
}

/// The kind of the animation step `step` (`0048f7f0`, `005f2420`).
fn step_kind(e: &mut Engine, step: u32) -> u32 {
    let object = e.call(ANIMATION_STEP, &args![step]).u32();
    typed_call!(
        animation::FAMILY,
        0x005f_2420,
        animation::anim_group::kind(e, Ptr::new(object))
    )
}

/// The process's slot 0x148 (the held item's entry), the process read afresh.
fn held_item(e: &mut Engine, actor: u32) -> u32 {
    let process = process_of(e, actor);
    e.vcall(process, 0x148, &[]).u32()
}

/// The held item's object (`0044ddc0` of [`held_item`]).
fn held_object(e: &mut Engine, actor: u32) -> u32 {
    let held = held_item(e, actor);
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held))
}

/// The player's first-person 3D (`00950bb0` with 1).
fn player_first_person(e: &mut Engine) -> u32 {
    let player = e.mem.u32(PLAYER);
    typed_call!(
        FAMILY,
        0x0095_0bb0,
        actor_update::player_3d(e, Ptr::new(player), 1)
    )
}

// Typed from 008bb650
/// `Actor::SetIronSights` (Xbox PDB; `sights`, `force`, `skip_if_kind_one`): nothing without a
/// process, when the actor's slot 0x21c holds, or when the sights stay as they are and `force` is
/// 0. For the player, the sighting node set (the `##SightingNode` child of the first-person 3D when
/// the setting is on) or cleared. The animation's step 4 (`00491040`) gives the kind (11 without
/// one or in generic location 3); with `skip_if_kind_one` a kind 1 stops here. Then the process's
/// slot 0x400, the player's HUD and view ([`player_view`], unless the HUD mode is 4), and for kind
/// 1 the step's group re-picked with the sights' offset of 3, the third person's and the
/// player's first person's ([`repick_group`]).
pub fn set_iron_sights(e: &mut Engine, this: Ptr, sights: u8, force: u8, skip_if_kind_one: u8) {
    let actor = this.addr();
    if process_of(e, actor) == 0 || e.vcall(actor, 0x21c, &[]).u8() != 0 {
        return;
    }
    if force == 0 && typed_call!(FAMILY, 0x008b_bc10, iron_sights(e, this)) == sights {
        return;
    }
    if actor == e.mem.u32(PLAYER) {
        if sights != 0 {
            let setting = typed_call!(
                game_update::FAMILY,
                0x0040_8d60,
                game_update::readers::setting_byte(e, SIGHTING_NODE_SETTING)
            );
            if e.mem.u8(setting) != 0 {
                let node = player_first_person(e);
                let found = e.call(0x004a_ae30, &args![node, SIGHTING_NODE_NAME]).u32();
                let player = e.mem.u32(PLAYER);
                typed_call!(
                    FAMILY,
                    0x008b_bbf0,
                    set_sighting_node(e, Ptr::new(player), found)
                );
            }
        } else {
            let player = e.mem.u32(PLAYER);
            typed_call!(
                FAMILY,
                0x008b_bbf0,
                set_sighting_node(e, Ptr::new(player), 0)
            );
        }
    }
    let animation = typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this));
    let step = if animation != 0 {
        e.call(ANIMATION_SLOT, &args![animation, 4u32]).u32()
    } else {
        0
    };
    let mut kind = 0xb;
    if step != 0
        && typed_call!(
            FAMILY,
            0x0080_41a0,
            actor_frame::generic_location(e, Ptr::new(step))
        ) != 3
    {
        let index = step_kind(e, step);
        kind = e
            .mem
            .u32(ANIMATION_KIND_TABLE.wrapping_add(index.wrapping_mul(0x24)));
    }
    if skip_if_kind_one != 0 && kind == 1 {
        return;
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x400, &args![sights]);
    if actor == e.mem.u32(PLAYER)
        && typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, HUD_MODE_OBJECT)
        ) != 4
    {
        player_view(e, actor, sights);
    }
    if kind != 1 {
        return;
    }
    if step != 0 {
        let mut group = sights_group(e, step);
        if typed_call!(FAMILY, 0x008b_bc10, iron_sights(e, this)) != 0 {
            let add = if held_item(e, actor) == 0 {
                true
            } else {
                let object = held_object(e, actor);
                typed_call!(
                    FAMILY,
                    0x008b_2c10,
                    actor_dialogue::sights_word_clear(e, Ptr::new(object))
                )
            };
            if add {
                group = group.wrapping_add(3);
            }
        }
        repick_group(e, actor, group, animation, step);
    }
    if actor != e.mem.u32(PLAYER) {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let animation = typed_call!(
        game_update::FAMILY,
        0x0095_0a60,
        game_update::player_steps::animation(e, player, 1)
    );
    let step = if animation != 0 {
        e.call(ANIMATION_SLOT, &args![animation, 4u32]).u32()
    } else {
        0
    };
    if step == 0 {
        return;
    }
    let mut group = sights_group(e, step);
    let held = held_item(e, actor);
    if typed_call!(FAMILY, 0x008b_bc10, iron_sights(e, this)) != 0 {
        let add = if held == 0 {
            true
        } else {
            let object = held_object(e, actor);
            if !typed_call!(
                FAMILY,
                0x008b_2bf0,
                actor_dialogue::sights_flag_clear(e, Ptr::new(object))
            ) {
                false
            } else {
                let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held));
                !typed_call!(
                    game_update::FAMILY,
                    0x004a_d030,
                    game_update::readers::biped_flag_2000(e, object)
                ) || e.call(0x004b_da70, &args![held, 0xeu32]).u8() == 0
            }
        };
        if add {
            group = group.wrapping_add(3);
        }
    }
    repick_group(e, actor, group, animation, step);
}

/// The step's group kind without the sights' offset (3 off an iron sights kind, `005f2750`).
fn sights_group(e: &mut Engine, step: u32) -> u32 {
    let group = step_kind(e, step);
    if typed_call!(
        animation::FAMILY,
        0x005f_2750,
        animation::anim_group::is_iron_sights_type(e, group)
    ) {
        group.wrapping_sub(3)
    } else {
        group
    }
}

/// The tail of both animation blocks of [`set_iron_sights`]: the actor's group for `group`
/// (`00897910`); when its type (`005f2440`) is `group` and the step's own group (`0047d3b0`)
/// differs, the animation blends out (`004994f0` with 4 and 1).
fn repick_group(e: &mut Engine, actor: u32, group: u32, animation: u32, step: u32) {
    let picked = typed_call!(
        FAMILY,
        0x0089_7910,
        actor_p3::actor_get_anim_group(e, Ptr::new(actor), group, 0u32, 0u8, Ptr::new(animation))
    );
    let group_type = typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, picked)
    );
    if group_type != group {
        return;
    }
    let object = e.call(ANIMATION_STEP, &args![step]).u32();
    let current = typed_call!(
        forms::FAMILY,
        0x0047_d3b0,
        forms::actor_base_data::calc_level_max(e, object)
    );
    if picked != current {
        e.call(0x0049_94f0, &args![animation, 4u32, 1u32]);
    }
}

/// The player's block of [`set_iron_sights`]: the HUD's menu mode 1 (`00771700`); with the
/// process's slot 0x454 and a held item whose weapon has sights (`00504e60`, `0048cee0`), the
/// player's two view bytes equal (`005737e0`, `00524d10`) and the modded sights' value (`004bd8d0`
/// with a local 1.0) when the item asks for it (`004ad030`): the gun wobble set (`008d6a80`, the
/// table's word of `00446390`) and the first-person 3D shown unless the temporary first person
/// holds (`00950460`), or the wobble cleared and the 3D hidden unless the player's byte +0x650.
fn player_view(e: &mut Engine, actor: u32, sights: u8) {
    e.call(0x0077_1700, &args![1u32]);
    e.with_stack(4, |e, local| {
        e.mem.set_f32(local.addr(), 1.0);
        let process = process_of(e, actor);
        if e.vcall(process, 0x454, &[]).u8() == 0 || held_item(e, actor) == 0 {
            return;
        }
        let object = held_object(e, actor);
        let object = e.call(0x0050_4e60, &args![object]).u32();
        if e.call(0x0048_cee0, &args![object]).u32() == 0 {
            return;
        }
        let player = e.mem.u32(PLAYER);
        let first = e.call(0x0057_37e0, &args![player]).u8();
        let player = e.mem.u32(PLAYER);
        if first != e.call(0x0052_4d10, &args![player]).u8() {
            return;
        }
        let object = held_object(e, actor);
        if typed_call!(
            game_update::FAMILY,
            0x004a_d030,
            game_update::readers::biped_flag_2000(e, object)
        ) {
            let held = held_item(e, actor);
            if e.call(0x004b_d8d0, &args![held, 0xeu32, local]).u8() == 0 {
                return;
            }
        }
        if sights != 0 {
            let node = player_first_person(e);
            let object = held_object(e, actor);
            let index = e.call(0x0044_6390, &args![object]).u32();
            let word = e.mem.u32(WOBBLE_TABLE.wrapping_add(index.wrapping_mul(4)));
            e.call(0x008d_6a80, &args![word, node]);
            let player = e.mem.u32(PLAYER);
            if e.call(0x0095_0460, &args![player, 1u32]).u8() == 0 {
                let node = player_first_person(e);
                typed_call!(
                    scene::FAMILY,
                    0x0045_0f90,
                    scene::trees::set_app_culled(e, Ptr::new(node), 1)
                );
            }
        } else {
            let node = player_first_person(e);
            e.call(0x008d_6a80, &args![0u32, node]);
            let player = e.mem.u32(PLAYER);
            if typed_call!(FAMILY, 0x008b_bbd0, byte_650(e, Ptr::new(player))) == 0 {
                let node = player_first_person(e);
                typed_call!(
                    scene::FAMILY,
                    0x0045_0f90,
                    scene::trees::set_app_culled(e, Ptr::new(node), 0)
                );
            }
        }
    });
}

// ---- The constraint template --------------------------------------------------------------

// Typed from 008bbc40
/// `Actor::ApplyConstrTemplate` (Xbox PDB): the extra data named by the text at `010c8afc` on the
/// 3D `node` (`00a5bdd0` with the name's handle, `00438170` and `004381b0`) and the actor's scale
/// (`00567400`); with that and the actor's slot 0x1d0 object, each element's form (the object's
/// slot 0x9c of the element's key, `00413f40`) gets the scale (`00cba6f0`); true then. The C++
/// exception frame is left out.
pub fn apply_constr_template(e: &mut Engine, this: Ptr, node: u32) -> bool {
    let actor = this.addr();
    let object = e.vcall(actor, 0x1d0, &[]).u32();
    let extra = e.with_stack(8, |e, handle| {
        let built = e.call(0x0043_8170, &args![handle, 0x010c_8afcu32]).u32();
        let extra = typed_call!(
            scene::FAMILY,
            0x00a5_bdd0,
            scene::extra::get_extra_data(e, Ptr::new(node), Ptr::new(built))
        )
        .addr();
        e.call(0x0043_81b0, &args![handle]);
        extra
    });
    let scale = e.call(0x0056_7400, &args![actor]).f32();
    if object == 0 || extra == 0 {
        return false;
    }
    let mut index = 0;
    while index < typed_call!(FAMILY, 0x008b_bd90, element_count(e, Ptr::new(extra))) {
        let element = typed_call!(FAMILY, 0x008b_bd60, element_at(e, Ptr::new(extra), index));
        let key = typed_call!(
            extra_data::FAMILY,
            0x0041_3f40,
            extra_data::records::plane_center(e, element)
        );
        let target = e.vcall(object, 0x9c, &args![key]).u32();
        if target != 0 {
            e.call(0x00cb_a6f0, &args![element, target, scale]);
        }
        index += 1;
    }
    true
}

// Typed from 008bbd60
/// The element `index` of the list at +0xc (`006a7ad0`, then the node's word).
pub fn element_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let list = Ptr::new(this.addr().wrapping_add(0xc));
    let node = typed_call!(
        pathing::FAMILY,
        0x006a_7ad0,
        pathing::search::element(e, list, index)
    );
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node))
}

// Typed from 008bbd90
/// The count of the list at +0xc (its word +8).
pub fn element_count(e: &mut Engine, this: Ptr) -> u32 {
    let list = this.addr().wrapping_add(0xc);
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list))
}

// Typed from 008bbe00
/// The float +0x188 reset to the exe's constant at `01012054`.
pub fn reset_float_188(e: &mut Engine, this: Ptr) {
    let value = e.mem.u32(RESET_FLOAT);
    e.mem
        .set_u32(this.addr().wrapping_add(0x188), x87_quiet_bits(value));
}

// ---- The use-weapon package -------------------------------------------------------------------

/// A new `PackageLocation` (`operator new` of 0xc, `0067f030`), 0 when the allocation fails.
fn new_package_location(e: &mut Engine) -> u32 {
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0xc)).addr();
    if block != 0 {
        e.call(0x0067_f030, &args![block]).u32()
    } else {
        0
    }
}

// Typed from 008bbf40
/// A use-weapon package (type `0x10`, `00670b90` and `00670fc0`, flags `00984f60` and
/// `00826b40`) for the actor, started (its slot 0x2f4 after the process's slot 0x28): the location
/// `location_reference`, the first target `target_reference`, the stack target `attack_reference`
/// (the weapon data's attack target), the editor package's flags (`008814b0`, `0067a1b0`), a second
/// location when `second_location_reference` is not 0, and the weapon data's four flag bytes, its
/// fixed bytes and `range` twice. Nothing without a process. The C++ exception frame is left out.
#[allow(clippy::too_many_arguments)]
pub fn start_use_weapon_package(
    e: &mut Engine,
    this: Ptr,
    target_reference: u32,
    location_reference: u32,
    attack_reference: u32,
    range: u16,
    second_location_reference: u32,
    flag_0e: u8,
    flag_0f: u8,
    flag_0c: u8,
    flag_0d: u8,
) {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return;
    }
    let package = typed_call!(
        forms::FAMILY,
        0x0067_0b90,
        forms::package::create_package(e, 0x10)
    );
    typed_call!(
        forms::FAMILY,
        0x0067_0fc0,
        forms::package::set_pack_type(e, package, 0x10)
    );
    e.call(0x0098_4f60, &args![package, 0x2cu32]);
    e.call(0x0082_6b40, &args![package, 1u32]);
    let location = new_package_location(e);
    e.call(0x0067_f3c0, &args![location, location_reference]);
    typed_call!(
        forms::FAMILY,
        0x0067_1d30,
        forms::package::set_location(e, package, location)
    );
    if location != 0 {
        e.call(0x0067_0b30, &args![location, 1u32]);
    }
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x10)).addr();
    let target = if block != 0 {
        typed_call!(
            forms::FAMILY,
            0x0067_ff70,
            forms::package_target::construct(e, block)
        )
    } else {
        0
    };
    typed_call!(
        forms::FAMILY,
        0x0068_00b0,
        forms::package_target::set_targ_type(e, target, 1)
    );
    typed_call!(
        forms::FAMILY,
        0x0068_0140,
        forms::package_target::set_targ_object(e, target, target_reference)
    );
    typed_call!(
        forms::FAMILY,
        0x0067_2fc0,
        forms::package::set_target(e, package, target)
    );
    if target != 0 {
        e.call(0x007b_3fa0, &args![target, 1u32]);
    }
    e.with_stack(0x10, |e, attack| {
        let attack = attack.addr();
        typed_call!(
            forms::FAMILY,
            0x0067_ff70,
            forms::package_target::construct(e, attack)
        );
        typed_call!(
            forms::FAMILY,
            0x0068_00b0,
            forms::package_target::set_targ_type(e, attack, 0)
        );
        typed_call!(
            forms::FAMILY,
            0x0068_0110,
            forms::package_target::set_targ_reference(e, attack, attack_reference)
        );
        let editor = typed_call!(
            FAMILY,
            0x0088_14b0,
            actor_core_packages::current_editor_package(e, Ptr::new(actor))
        );
        if editor != 0 {
            typed_call!(
                forms::FAMILY,
                0x0067_a1b0,
                forms::package_flags::copy_flags_from(e, package, editor)
            );
        }
        if second_location_reference != 0 {
            let second = new_package_location(e);
            e.call(0x0067_f3c0, &args![second, second_location_reference]);
            typed_call!(
                forms::FAMILY,
                0x0067_1e10,
                forms::package::set_second_location(e, package, second)
            );
            if second != 0 {
                e.call(0x0067_0b30, &args![second, 1u32]);
            }
        }
        let data = typed_call!(
            forms::FAMILY,
            0x0067_2d10,
            forms::package::use_weapon_data(e, package)
        );
        e.mem.set_u8(data.wrapping_add(0xe), flag_0e);
        e.mem.set_u8(data.wrapping_add(0xf), flag_0f);
        e.mem.set_u8(data.wrapping_add(0xc), flag_0c);
        e.mem.set_u8(data.wrapping_add(0xd), flag_0d);
        e.mem.set_u8(data.wrapping_add(0x10), 1);
        e.mem.set_u8(data.wrapping_add(0x11), 0);
        e.mem.set_u16(data.wrapping_add(0x12), 1);
        e.call(0x0067_d470, &args![data, attack]);
        e.mem.set_u16(data.wrapping_add(0x14), range);
        e.mem.set_u16(data.wrapping_add(0x16), range);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x28, &[]);
        e.vcall(actor, 0x2f4, &args![package, 1u32, 1u32]);
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, attack)
        );
    });
}

// ---- The action value, the karma and the greeting ---------------------------------------------

// Typed from 008bc240
/// The actor's action value (+0x150) set, and its action timer (+0x154) from the float setting at
/// `011cd8d8` (`00403e20`).
pub fn set_action_value(e: &mut Engine, this: Ptr, value: u32) {
    let actor = this.addr();
    e.mem.set_u32(actor.wrapping_add(0x150), value);
    let setting = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, 0x011c_d8d8)
    );
    let time = x87_quiet_bits(e.mem.u32(setting));
    e.mem.set_u32(actor.wrapping_add(0x154), time);
}

// Typed from 008bc270
/// The karma callback (`cdecl(actor, other)`): with the actor's object +0xac, `other`'s value
/// (`0044edb0`) goes to `00c74820` for kind 1 and `008978f0` for kind 2 (`009611e0`, asked for
/// each), then with `other`'s karma (`0047c860`) to `00c74870`.
pub fn karma_callback(e: &mut Engine, actor: Ptr, other: Ptr) {
    let object_at = actor.addr().wrapping_add(0xac);
    if e.mem.u32(object_at) == 0 {
        return;
    }
    let value = typed_call!(
        facegen::FAMILY,
        0x0044_edb0,
        facegen::keyframe::word_at_10(e, other)
    );
    if typed_call!(FAMILY, 0x0096_11e0, actor_frame::word_at_18(e, other)) == 1 {
        let object = e.mem.u32(object_at);
        e.call(0x00c7_4820, &args![object, value, 1u32]);
    }
    if typed_call!(FAMILY, 0x0096_11e0, actor_frame::word_at_18(e, other)) == 2 {
        let object = e.mem.u32(object_at);
        typed_call!(
            FAMILY,
            0x0089_78f0,
            actor_p3::fn_008978f0(e, Ptr::new(object), word_as(value), 1u8)
        );
    }
    let karma = typed_call!(
        forms::FAMILY,
        0x0047_c860,
        forms::actor_base_data::karma(e, other.addr())
    );
    let object = e.mem.u32(object_at);
    e.call(0x00c7_4870, &args![object, value, karma]);
}

// Typed from 008bc300
/// [`karma_callback`] registered (`004b05d0`) on the actor's slot 0x238 value; then the actor's 3D
/// (the player's `0043fcd0`, any other's slot 0x1d0) has its controller (`0043b230`) looked up in
/// the table at `011f36ac` (`00653270`), and a found entry's target (`0070ec90`) is told
/// (`00a41520` with 1 and the value).
pub fn register_karma_callback(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let value = e.vcall(actor, 0x238, &[]).u32();
    e.call(0x004b_05d0, &args![value, 1u32, 0x008b_c270u32]);
    let object = if actor == e.mem.u32(PLAYER) {
        typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, this)
        )
        .addr()
    } else {
        e.vcall(actor, 0x1d0, &[]).u32()
    };
    let key = typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, Ptr::new(object))
    )
    .addr();
    let entry = typed_call!(
        dispatch::FAMILY,
        0x0065_3270,
        dispatch::scene::cast_if(e, 0x011f_36ac, key)
    );
    if entry != 0 {
        let target = typed_call!(
            multibound::FAMILY,
            0x0070_ec90,
            multibound::getters::word_at_64(e, Ptr::new(entry))
        );
        e.call(0x00a4_1520, &args![target, 1u32, value]);
    }
}

// Typed from 008bc3d0
/// `Actor::StartGreetingPlayer` (Xbox PDB): when `other` has an owner (`005d8a70`) that is not
/// empty (`008256d0`) and the actor has a process: the process's slot 0x628 with the player; when
/// the player's greeting timer is below 0 ([`greeting_timer_below_zero`]), `0057bd60`, the
/// process's slots 0x310 and 0x2a4 (the greeting, with the setting byte at `011e05ec`) and the
/// timer restarted; then the process's slot 0x1dc when its slot 0x4bc answers 0 and 0x30c holds.
pub fn start_greeting_player(e: &mut Engine, this: Ptr, other: u32) {
    let actor = this.addr();
    if other == 0 || e.call(0x005d_8a70, &args![other]).u32() == 0 {
        return;
    }
    let owner = e.call(0x005d_8a70, &args![other]).u32();
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, owner))
        || process_of(e, actor) == 0
    {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let process = process_of(e, actor);
    e.vcall(process, 0x628, &args![player]);
    let player = e.mem.u32(PLAYER);
    if typed_call!(
        FAMILY,
        0x008b_c520,
        greeting_timer_below_zero(e, Ptr::new(player))
    ) {
        let player = e.mem.u32(PLAYER);
        e.call(0x0057_bd60, &args![actor, player]);
        let process = process_of(e, actor);
        e.vcall(process, 0x310, &args![1u32]);
        let setting = typed_call!(
            game_update::FAMILY,
            0x0040_8d60,
            game_update::readers::setting_byte(e, 0x011e_05ec)
        );
        let byte = e.mem.u8(setting);
        let process = process_of(e, actor);
        e.vcall(process, 0x2a4, &args![actor, other, 0u32, 0u32, byte, 0u32]);
        let player = e.mem.u32(PLAYER);
        typed_call!(
            FAMILY,
            0x008b_c560,
            restart_greeting_timer(e, Ptr::new(player))
        );
    }
    let process = process_of(e, actor);
    if e.vcall(process, 0x4bc, &[]).u32() != 0 {
        return;
    }
    let process = process_of(e, actor);
    if e.vcall(process, 0x30c, &[]).u8() != 0 {
        let process = process_of(e, actor);
        e.vcall(process, 0x1dc, &args![actor, 1u32]);
    }
}

// Typed from 008bc520
/// Whether the float +0xe24 (the player's greeting timer) is below the exe's 0.0.
pub fn greeting_timer_below_zero(e: &mut Engine, this: Ptr) -> bool {
    let timer = e.mem.u32(this.addr().wrapping_add(0xe24));
    f64::from(f32::from_bits(timer)) < double_at(e, ZERO_DOUBLE)
}

// Typed from 008bc560
/// The float +0xe24 set to the time word (`00457fe0`, loaded as an unsigned 64-bit integer).
pub fn restart_greeting_timer(e: &mut Engine, this: Ptr) {
    let now = typed_call!(
        game_update::FAMILY,
        0x0045_7fe0,
        game_update::readers::ticks(e)
    );
    e.mem
        .set_f32(this.addr().wrapping_add(0xe24), to_float(f64::from(now)));
}
