//! `Actor` (the Xbox PDB's `fallout/ai/actor` source unit), part 1: construction, destruction,
//! the ragdoll set-up and the one-line accessors (batch ai-001, `00575610` and `0087d4a0` up to
//! `0087f200`).
//!
//! - `Actor::Actor` (`0087d4a0`) with the second value owner's constructor (`0087d860`) and the
//!   fields' initializer (`0087d890`: the process, the process lists, every field's start value),
//!   and `Actor::~Actor`'s body (`0087dcb0`, with JIP LN's deleted-flag seam at `0087de3f`).
//! - `Actor::CreateRagdollInstance` (`0087e130`) and the ragdoll controller's one-store setters
//!   and getters it asks (`0087e9d0`, `0087ea20`, `0087ea40`, `0087ea60`, `0087ea80`), the model
//!   node's flag tests (`0087e920`, `0087e940`), the character controller's proxy word
//!   (`0087e980`), the global key (`0087e9a0`), the turret byte's setter (`0087e960`) and the
//!   world space's address +0x40 (`0087eaa0`).
//! - The 3D load (`0087e060`) with the node's flag 0x800000 (`0087e100`), the package start and end
//!   (`0087eac0`) with the package's byte +0xbe (`0087eed0`), the default inventory
//!   (`0087eef0`), `Actor::GetItemCountinContainer` (`00575610`) and the memory manager's release
//!   (`0087e9b0`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the extra data's, the
//! forms', the dispatch family's, the game update's settings and form test, the magic target's
//! dispel, the process lists' forget passes, the shader accumulator, the scene's flag and matrix,
//! the C runtime's `operator new`, the extra data list's constructor, the form's script, the
//! pathing location's world space). Every slot is called through the slot and every other callee
//! by address, as the exe calls it; `00474cb0`, `005b5e40`, `005702e0` and `008a06c0` stay calls
//! by address, as a fix or a plugin can override them. As in the translation, the exception
//! frames' unwind (which destroys the parts built so far when a callee throws) and the ragdoll
//! set-up's stack cookie are behaviour only, and the destructor's sound handle and the ragdoll
//! set-up's locals are a block of the engine's memory, as the translation keeps them.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! The floats are moved (a load that quiets a signalling NaN where the exe loads with `FLD`, a
//! zero, a float returned in `ST0` stored as a float) or compared (the process's timer against
//! 0.0, `FCOMP` with a double); two are one x87 product at the running thread's precision stored
//! as a float (`x87_mul`, `x87_store32`): the ragdoll's look angle in radians and the package
//! start's timer.

use super::{
    actor_core_packages, actor_core_values, actor_frame, actor_locomotion, actor_magic,
    actor_p2_equip, actor_p3, actor_p6, actor_pathing, actor_save_load, actor_steps, actor_update,
    mobile_object, movement, process_lists, FAMILY,
};
use crate::{
    ai_queries, animation, cell_refs, crt, dispatch, extra_data, forms, game_update, magic,
    pathing, process, render, scene,
};
use engine_core::extend::jip_patches;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The player, the process lists (the object itself), the lip-sync manager, the object the
/// shutdown test asks (`004226e0`), the model loader and the global word `0087e9a0` reads.
const PLAYER: u32 = 0x011d_ea3c;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const LIP_SYNC_MANAGER: u32 = 0x011f_11e0;
const SHUTDOWN_OBJECT: u32 = 0x011c_3f2c;
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// `pBip01Yaw`: the name `Bip01 Yaw` (`01020394`).
const BIP01_YAW_NAME: u32 = 0x011c_625c;
/// The exe's constants: the float the update time starts at (`01012054`), the dead body alarm's
/// (`01017718`), 0.0 as a double (`01012060`), the timer's factor (`0101a6b0`, a double), degrees
/// to radians (`01023128`, a double), the identity matrix (`011a9448`, 9 floats) and the editor
/// location's start (`011f426c`, 3 words).
const LAST_UPDATE_START: u32 = 0x0101_2054;
const DEAD_BODY_ALARM_START: u32 = 0x0101_7718;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const TIMER_FACTOR: u32 = 0x0101_a6b0;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
const EDITOR_LOCATION_START: u32 = 0x011f_426c;
/// The settings: the target update's delay bounds (`011df810`, `011df828`) and the one that keeps
/// the node's flag 0x800000 (`011c7664`).
const TARGET_DELAY_LOW: u32 = 0x011d_f810;
const TARGET_DELAY_HIGH: u32 = 0x011d_f828;
const KEEP_NODE_FLAG: u32 = 0x011c_7664;
/// The ragdoll set-up's strings: the unique name's format (`"%s_%08X_%08X"`), the three error
/// messages, the node name it looks for and the death pose's file name.
const NAME_FORMAT: u32 = 0x0108_4820;
const CONTROLLER_ERROR: u32 = 0x0108_47ec;
const LOOK_IK_ERROR: u32 = 0x0108_47bc;
const FOOT_IK_ERROR: u32 = 0x0108_4784;
const PRIME_NAME: u32 = 0x0108_47b4;
const DEATH_POSE_FILE: u32 = 0x0108_4778;
/// The six vtables an `Actor` holds, at their offsets in it.
const VTABLES: [(u32, u32); 6] = [
    (0, 0x0108_4254),
    (0x18, 0x0108_4248),
    (0x88, 0x0108_41f4),
    (0x94, 0x0108_41bc),
    (0xa4, 0x0108_418c),
    (0xa8, 0x0108_4144),
];
/// The second value owner's own vtable (`0087d860`).
const SECOND_OWNER_VTABLE: u32 = 0x0108_4734;
/// Actor fields: the process (+0x68), the ragdoll controller (+0xac), the penetration utility
/// (+0xb0), the in-combat byte (+0x104), the combat target and member arrays (+0x12c, +0x130) and
/// the turret byte (+0x1b0).
const PROCESS: u32 = 0x68;
const RAGDOLL: u32 = 0xac;
const PENETRATION: u32 = 0xb0;
const IN_COMBAT: u32 = 0x104;
const TARGET_ARRAY: u32 = 0x12c;
const MEMBER_ARRAY: u32 = 0x130;
const TURRET_BEHAVIOR: u32 = 0x1b0;
/// The ragdoll set-up's locals, in the block the translation keeps them in: the model's file name
/// and directory (0x104 bytes each), the matrix and its product, the node walk's bit set and the
/// foot IK array, the array's word, the controller word, the pose file and its held pointer.
const FRAME_SIZE: u32 = 0x1000;
const NAME_BUFFER: u32 = 0;
const PATH_BUFFER: u32 = 0x120;
const MATRIX: u32 = 0x240;
const MATRIX_RESULT: u32 = 0x280;
const BIT_SET: u32 = 0x2c0;
const FOOT_ARRAY: u32 = 0x2e0;
const ARRAY_WORD: u32 = 0x300;
const CONTROLLER_WORD: u32 = 0x310;
const POSE_FILE: u32 = 0x320;
const POSE_HELD: u32 = 0x330;
/// The default inventory's container snapshot (a stack local of the exe, the size the translation
/// gives it).
const SNAPSHOT_SIZE: u32 = 0x40;

/// The actor's process (+0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The actor's ragdoll controller (+0xac, read afresh where the exe reads it).
fn ragdoll(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(RAGDOLL))
}

/// The reference's base form (`004181e0`, the extra data family's).
fn base_form(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    )
}

/// The reference's form at +0x20 (`007af430`).
fn form_at_20(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor))
}

/// A package's type (`0041ca90`).
fn package_type(e: &mut Engine, package: u32) -> i32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, package)
    )
}

/// The six vtables stored, in the exe's order.
fn set_vtables(e: &mut Engine, actor: u32) {
    for (offset, vtable) in VTABLES {
        e.mem.set_u32(actor.wrapping_add(offset), vtable);
    }
}

/// An object's scalar deleting destructor (its slot 0) with 1, when the word at `at` holds one.
fn delete_at(e: &mut Engine, at: u32) {
    let object = e.mem.u32(at);
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
}

// ---- Construction and destruction --------------------------------------------------------------

// Typed from 0087d4a0
/// `Actor::Actor` (Xbox PDB; `thiscall(actor, add_to_lists)`, `RET 4`): the `MobileObject` base
/// (`0092eb50`) and the parts at +0x88 (`00815300`), +0x94 (`00822a40`), +0xa4 (`005f78e0`) and
/// +0xa8 ([`second_owner_init`]) built, the six vtables stored, the two modifier lists (+0xd0,
/// +0xe0: `00937000`) and the two simple lists (+0xf4, +0xfc: `0096a2d0`) built, the point at
/// +0x160 (`006815c0`), then the fields' start values ([`init_fields`]). Answers the actor.
pub fn construct(e: &mut Engine, this: Ptr, add_to_lists: u8) -> Ptr {
    let actor = this.addr();
    typed_call!(
        FAMILY,
        0x0092_eb50,
        mobile_object::constructor(e, Ptr::new(actor))
    );
    e.call(0x0081_5300, &args![actor.wrapping_add(0x88)]);
    e.call(0x0082_2a40, &args![actor.wrapping_add(0x94)]);
    e.call(0x005f_78e0, &args![actor.wrapping_add(0xa4)]);
    typed_call!(
        FAMILY,
        0x0087_d860,
        second_owner_init(e, Ptr::new(actor.wrapping_add(0xa8)))
    );
    set_vtables(e, actor);
    e.call(0x0093_7000, &args![actor.wrapping_add(0xd0)]);
    e.call(0x0093_7000, &args![actor.wrapping_add(0xe0)]);
    e.call(0x0096_a2d0, &args![actor.wrapping_add(0xf4)]);
    e.call(0x0096_a2d0, &args![actor.wrapping_add(0xfc)]);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, actor.wrapping_add(0x160))
    );
    typed_call!(FAMILY, 0x0087_d890, init_fields(e, this, add_to_lists));
    this
}

// Typed from 0087d860
/// The second value owner's constructor (the part at the actor's +0xa8): its vtable (`01084734`)
/// stored; answers it.
pub fn second_owner_init(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), SECOND_OWNER_VTABLE);
    this
}

// Typed from 0087d890
/// The actor's fields' start values (`thiscall(actor, add_to_lists)`, `RET 4`), in the exe's
/// order: `0046a010(actor, 1)`; a new process (`operator new` of 0xb4 bytes, `00906dc0`, or none)
/// at +0x68; with `add_to_lists`, the actor goes on the process lists' temporary change list
/// (`0096e870`) when the thread test (`008c7aa0`) holds, else on their lists (`0096d450` with 3, 0,
/// 0, 0); then every field, the target update's delay drawn between two settings (`00476b70`), the
/// actor's slot 0x4d0, `Actor::ClearInCombat` (`008a08e0` with 0), a new penetration utility (0x30
/// bytes of the memory manager, `00ca0dc0`, or none), the four floats' reset (`008bbdb0`),
/// `008bbe00`, the actor's slot 0x3c4, `008c4400` and the modifier list's `00937090` with 1.
pub fn init_fields(e: &mut Engine, this: Ptr, add_to_lists: u8) {
    let actor = this.addr();
    let at = |offset: u32| actor.wrapping_add(offset);
    e.call(0x0046_a010, &args![actor, 1u32]);
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0xb4)).addr();
    let process = if block != 0 {
        e.call(0x0090_6dc0, &args![block]).u32()
    } else {
        0
    };
    e.mem.set_u32(at(PROCESS), process);
    if add_to_lists != 0 {
        if typed_call!(FAMILY, 0x008c_7aa0, actor_update::thread_is_special(e)) {
            typed_call!(
                FAMILY,
                0x0096_e870,
                process_lists::add_to_temp_change_list(e, Ptr::new(PROCESS_LISTS), actor)
            );
        } else {
            e.call(
                0x0096_d450,
                &args![PROCESS_LISTS, actor, 3u32, 0u32, 0u32, 0u32],
            );
        }
    }
    let start = x87_quiet_bits(e.mem.u32(LAST_UPDATE_START));
    e.mem.set_u32(at(0x114), start);
    e.mem.set_u32(at(0x120), 0);
    e.mem.set_u32(at(0x108), 0);
    e.mem.set_u32(at(0x10c), 0);
    e.mem.set_u8(at(0x118), 0);
    e.mem.set_u32(at(0xb4), 8);
    e.mem.set_u8(at(0xbc), 1);
    e.mem.set_u8(at(0xc4), 0);
    e.mem.set_u32(at(0xb8), 0);
    e.mem.set_u8(at(0x125), 0);
    e.mem.set_u8(at(0x124), 0);
    e.mem.set_u32(at(0xc0), 0);
    e.mem.set_u32(at(0x70), 0);
    e.mem.set_u32(at(0x148), 0);
    e.mem.set_u8(at(0x126), 1);
    e.mem.set_u8(at(0x14c), 0);
    e.mem.set_u32(at(0x158), 0);
    e.mem.set_u8(at(0x15c), 1);
    let high = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, TARGET_DELAY_HIGH)
    );
    let high = x87_quiet_bits(e.mem.u32(high));
    let low = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, TARGET_DELAY_LOW)
    );
    let low = x87_quiet_bits(e.mem.u32(low));
    let delay = e.call(0x0047_6b70, &args![low, high]).f64();
    e.mem.set_u32(at(0x74), x87_store32(delay));
    e.mem.set_u32(at(0x11c), 0);
    e.mem.set_u32(at(0x170), 0);
    e.mem.set_u32(at(0x16c), 0);
    for i in 0..3 {
        let word = e.mem.u32(EDITOR_LOCATION_START + 4 * i);
        e.mem.set_u32(at(0x160 + 4 * i), word);
    }
    e.mem.set_u32(at(0xc8), 0);
    let alarm = x87_quiet_bits(e.mem.u32(DEAD_BODY_ALARM_START));
    e.mem.set_u32(at(0xcc), alarm);
    e.mem.set_u8(at(0x174), 0);
    e.mem.set_u8(at(0x175), 1);
    e.mem.set_u32(at(0x110), 0xff);
    e.vcall(actor, 0x4d0, &[]);
    typed_call!(
        FAMILY,
        0x008a_08e0,
        actor_p3::actor_clear_in_combat(e, Ptr::new(actor), 0u8)
    );
    e.mem.set_u8(at(0x14d), 0);
    e.mem.set_u32(at(RAGDOLL), 0);
    let block = e.call(0x0055_3300, &args![0x30u32]).u32();
    let detection = if block != 0 {
        e.call(0x00ca_0dc0, &args![block]).u32()
    } else {
        0
    };
    e.mem.set_u32(at(PENETRATION), detection);
    e.mem.set_u8(at(0x18c), 0);
    typed_call!(FAMILY, 0x008b_bdb0, actor_steps::reset_floats_178(e, this));
    typed_call!(
        FAMILY,
        0x008b_be00,
        actor_p6::reset_float_188(e, Ptr::new(actor))
    );
    e.vcall(actor, 0x3c4, &[]);
    typed_call!(
        FAMILY,
        0x008c_4400,
        actor_magic::reset_radiation_resistance_mult(e, Ptr::new(actor))
    );
    e.mem.set_u32(at(0x150), 0);
    e.mem.set_u32(at(0x154), 0);
    e.mem.set_u8(at(0xf1), 0);
    e.call(0x0093_7090, &args![at(0xe0), 1u32]);
    e.mem.set_u8(at(0x145), 0);
    e.mem.set_u8(at(0x146), 0);
    e.mem.set_u8(at(0x7e), 0);
    e.mem.set_u8(at(0xf0), 0);
    e.mem.set_u32(at(0x1a4), 0);
    e.mem.set_u32(at(0x1a8), 0);
    e.mem.set_u8(at(0x18d), 0);
    e.mem.set_u8(at(0x127), 0);
    e.mem.set_u32(at(0x128), 0);
    e.mem.set_u32(at(TARGET_ARRAY), 0);
    e.mem.set_u32(at(MEMBER_ARRAY), 0);
    e.mem.set_u32(at(0x1ac), 0);
    e.mem.set_u8(at(0x18e), 0);
    e.mem.set_u32(at(0x194), 0);
    e.mem.set_u8(at(0x15d), 1);
    e.mem.set_u32(at(0x198), 0);
    e.mem.set_u8(at(0x144), 0);
    e.mem.set_u8(at(TURRET_BEHAVIOR), 0);
    e.mem.set_u32(at(0x1a0), 0);
    e.mem.set_u8(at(0x1b1), 0);
    e.mem.set_u32(at(0x140), 0);
    e.mem.set_u32(at(0x13c), 0);
}

// Typed from 0087dcb0
/// `Actor::~Actor`'s body (Xbox PDB; `thiscall(actor)`): the six vtables stored; the ragdoll
/// controller and the penetration utility deleted (slot 0 with 1); the extra data's sound handle
/// (`0041a250`, `00418890` of the extra data list `005d43c0`) released when it plays (`00ad8ce0`,
/// `00ad8d10`); the radio off (`00835980`); the combat target and member arrays deleted. Unless the
/// actor's form is temporary (`004077c0`; with JIP LN's NPC perks patch its seam `0087de3f`, given
/// the actor, answers instead when it answers), it leaves the player's combat and perceived lists,
/// the process lists, its disposition modifiers (`0087fd20`), the lip-sync manager and the process
/// lists' `00978660`; unless the shutdown test (`004226e0`) holds, its magic is dispelled
/// (`00824970` on +0x94) and the process lists forget it (`0066e100`, `0092ed60` with 1,
/// `Actor::EndInterruptPackage` with 0, `00976680`, `0096f600` with 1, `00975320`; a process of
/// level 1 or 0 (`0045cd60`) gives the shader accumulator (`00b4f5c0`) the form id (`00b66050`)
/// and runs `008c30a0`; with a process `008c51f0`); then `0096f400`, `Actor::StopCombat` with 0
/// when in combat, `008c5090`, the two modifier lists' clears (`009370b0`), `008b3180` and the 3D
/// cleared (`005702e0` with 0, 0). Last the sound handle's end (`00483710`) and the members' and
/// the base's destructors, in the exe's order.
pub fn destroy(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    set_vtables(e, actor);
    delete_at(e, actor.wrapping_add(RAGDOLL));
    delete_at(e, actor.wrapping_add(PENETRATION));
    let handle = e.mem.alloc(0x10);
    typed_call!(
        extra_data::FAMILY,
        0x0041_a250,
        extra_data::access::sound_handle_init(e, handle)
    );
    let list = e.call(0x005d_43c0, &args![actor]).u32();
    typed_call!(
        extra_data::FAMILY,
        0x0041_8890,
        extra_data::access::sound(e, list, handle)
    );
    if e.call(0x00ad_8ce0, &args![handle]).u8() != 0 {
        e.call(0x00ad_8d10, &args![handle]);
    }
    e.call(0x0083_5980, &args![actor]);
    delete_at(e, actor.wrapping_add(TARGET_ARRAY));
    delete_at(e, actor.wrapping_add(MEMBER_ARRAY));
    let jip_answer = if e.jip_patches() & jip_patches::NPC_PERKS != 0 {
        e.site(0x0087_de3f, &[actor])
    } else {
        None
    };
    let temporary = match jip_answer {
        Some(answer) => answer != 0,
        None => typed_call!(
            game_update::FAMILY,
            0x0040_77c0,
            game_update::changes::form_temporary(e, actor)
        ),
    };
    if !temporary {
        let player = e.mem.u32(PLAYER);
        e.call(0x0093_a660, &args![player, actor]);
        let player = e.mem.u32(PLAYER);
        e.call(0x0096_7350, &args![player, actor]);
        e.call(0x0096_e6f0, &args![PROCESS_LISTS, actor]);
        typed_call!(
            FAMILY,
            0x0087_fd20,
            actor_core_values::clear_disposition_modifiers(e, Ptr::new(actor))
        );
        e.call(0x0090_6050, &args![LIP_SYNC_MANAGER, actor]);
        e.call(0x0097_8660, &args![PROCESS_LISTS, actor]);
        let object = e.mem.u32(SHUTDOWN_OBJECT);
        if typed_call!(
            extra_data::FAMILY,
            0x0042_26e0,
            extra_data::followers::clearing_data(e, object)
        ) == 0
        {
            forget(e, this);
        }
        e.call(0x0096_f400, &args![PROCESS_LISTS, actor]);
        if e.mem.u8(actor.wrapping_add(IN_COMBAT)) != 0 {
            e.call(0x008a_06c0, &args![actor, 0u32]);
        }
        typed_call!(
            FAMILY,
            0x008c_5090,
            actor_magic::delete_cast_powers(e, Ptr::new(actor))
        );
        e.call(0x0093_70b0, &args![actor.wrapping_add(0xd0)]);
        e.call(0x0093_70b0, &args![actor.wrapping_add(0xe0)]);
        typed_call!(
            FAMILY,
            0x008b_3180,
            actor_pathing::destroy_mover(e, Ptr::new(actor))
        );
        e.call(0x0057_02e0, &args![actor, 0u32, 0u32]);
    }
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handle)
    );
    e.mem.free(handle);
    e.call(0x0046_ffb0, &args![actor.wrapping_add(0xfc)]);
    e.call(0x0046_ffb0, &args![actor.wrapping_add(0xf4)]);
    e.call(0x0093_7030, &args![actor.wrapping_add(0xe0)]);
    e.call(0x0093_7030, &args![actor.wrapping_add(0xd0)]);
    e.call(0x0082_2a80, &args![actor.wrapping_add(0x94)]);
    e.call(0x0081_53b0, &args![actor.wrapping_add(0x88)]);
    typed_call!(
        FAMILY,
        0x0092_ec40,
        mobile_object::destructor(e, Ptr::new(actor))
    );
}

/// The destructor's part while the game is not shutting down: the magic dispelled, the process
/// lists' and the interrupt package's ends, and the process's level test ([`destroy`]).
fn forget(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    typed_call!(
        magic::FAMILY,
        0x0082_4970,
        magic::magic_target::dispel_all(e, Ptr::new(actor.wrapping_add(0x94)))
    );
    e.call(0x0066_e100, &args![actor]);
    typed_call!(
        FAMILY,
        0x0092_ed60,
        mobile_object::clean_up_other_mobile_objects(e, Ptr::new(actor), 1u8)
    );
    typed_call!(
        FAMILY,
        0x0088_1680,
        actor_core_packages::end_interrupt_package(e, Ptr::new(actor), false)
    );
    typed_call!(
        process::FAMILY,
        0x0097_6680,
        process::forget::reference_destructed(e, Ptr::new(PROCESS_LISTS), actor)
    );
    typed_call!(
        process::FAMILY,
        0x0096_f600,
        process::forget::null_out_target_ref(e, Ptr::new(PROCESS_LISTS), actor, 1)
    );
    e.call(0x0097_5320, &args![PROCESS_LISTS, actor]);
    if process_of(e, actor) == 0 {
        return;
    }
    let level = |e: &mut Engine| {
        let process = process_of(e, actor);
        typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process))
    };
    if level(e) == 1 || level(e) == 0 {
        let accumulator = typed_call!(
            render::FAMILY,
            0x00b4_f5c0,
            render::passes::shader_accumulator(e)
        );
        if accumulator != 0 {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
            e.call(0x00b6_6050, &args![accumulator, id]);
        }
        typed_call!(
            FAMILY,
            0x008c_30a0,
            actor_magic::unload_permanent_magic(e, Ptr::new(actor))
        );
    }
    e.call(0x008c_51f0, &args![actor]);
}

// ---- The 3D --------------------------------------------------------------------------------------

// Typed from 0087e060
/// The actor's 3D load (`thiscall(actor, flag)`, `RET 4`): `MobileObject::Load3D` (`009335b0`);
/// with a node, a process gets it with the base form's model (base form's slot 0x180) through its
/// slot 0x6c8, the node's flag 0x800000 is set ([`set_node_flag_800000`] with 0) unless the
/// setting `011c7664` holds, and `008b7360(actor, 1, 0)` runs when `008b7b70` says so. Answers
/// the node.
pub fn load_3d(e: &mut Engine, this: Ptr, flag: u8) -> u32 {
    let actor = this.addr();
    let node = typed_call!(
        FAMILY,
        0x0093_35b0,
        mobile_object::load_3d(e, Ptr::new(actor), flag)
    );
    if node == 0 {
        return 0;
    }
    if process_of(e, actor) != 0 {
        let base = base_form(e, actor);
        let model = e.vcall(base, 0x180, &[]).u32();
        let process = process_of(e, actor);
        e.vcall(process, 0x6c8, &args![node, model]);
    }
    let setting = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, KEEP_NODE_FLAG)
    );
    if e.mem.u8(setting) == 0 {
        typed_call!(
            FAMILY,
            0x0087_e100,
            set_node_flag_800000(e, Ptr::new(node), 0)
        );
    }
    if typed_call!(
        FAMILY,
        0x008b_7b70,
        actor_locomotion::is_hurt(e, Ptr::new(actor))
    ) {
        typed_call!(
            FAMILY,
            0x008b_7360,
            actor_locomotion::reload_locomotion(e, Ptr::new(actor), 1u8, 0u32)
        );
    }
    node
}

// Typed from 0087e100
/// The node's flag bits 0x800000 (`0043b370` on its flag word: set when `flag` is 0, cleared
/// otherwise; `thiscall`, `RET 4`).
pub fn set_node_flag_800000(e: &mut Engine, this: Ptr, flag: u8) {
    typed_call!(
        scene::FAMILY,
        0x0043_b370,
        scene::trees::set_flag(e, this, u8::from(flag == 0), 0x0080_0000)
    );
}

// ---- The ragdoll ---------------------------------------------------------------------------------

/// The name an error of the ragdoll set-up gives the actor: its slot 0x130 when `00474cb0` says it
/// has one, `0055d520` otherwise.
fn error_name(e: &mut Engine, actor: u32) -> u32 {
    if e.call(0x0047_4cb0, &args![actor]).u32() != 0 {
        e.vcall(actor, 0x130, &[]).u32()
    } else {
        e.call(0x0055_d520, &args![actor]).u32()
    }
}

/// An error of the ragdoll set-up reported (`005b5e40(message, name)`).
fn report(e: &mut Engine, actor: u32, message: u32) {
    let name = error_name(e, actor);
    e.call(0x005b_5e40, &args![message, name]);
}

// Typed from 0087e130
/// `Actor::CreateRagdollInstance` (Xbox PDB; `thiscall(actor, biped, replace, init_iks,
/// unique_name)`, `RET 0x10`). The base form's model node (slot 0x180) and its world space
/// (`004fd380`); with `replace` the current controller is deleted. When `004ade00(biped, key)`
/// finds the biped ([`bip01_yaw_name`]) and the base form is immobile with no world space,
/// only the turret byte is set ([`set_turret_behavior`] with 1). Otherwise the model (`0050fd90`,
/// the LOD's `0045c6b0`, the model loader's `00447080`), its file name (`0050fdf0`, with the actor
/// and the old controller appended for `unique_name`), a new controller (0x2c0 bytes of the
/// memory manager, `00c7f060`) at +0xac; a controller that did not start
/// ([`controller_init_flag`]) is reported and that is all. Then the identity matrix's inverse
/// into the controller's basis; with `init_iks`, a walk of the model's nodes (`005e5320`) adding
/// the foot IK ones ([`node_flag_4`]) to an array and starting the look IK on the first look node
/// ([`node_flag_20`]: its angle in radians, `00607810`), the prime node's setting, the foot IK's
/// start and its reports; then the group (`00931ed0`, `004a3a20`), the death pose (`Death.psa`
/// beside the model), the world space's area for an actor that is not the player, the controller's
/// byte +0x255 and the character controller's proxy.
pub fn create_ragdoll_instance(
    e: &mut Engine,
    this: Ptr,
    biped: u32,
    replace: u8,
    init_iks: u8,
    unique_name: u8,
) {
    let actor = this.addr();
    let base = base_form(e, actor);
    let node = e.vcall(base, 0x180, &[]).u32();
    let world_space = if node != 0 {
        e.call(0x004f_d380, &args![node]).u32()
    } else {
        0
    };
    if ragdoll(e, actor) != 0 && replace != 0 {
        delete_at(e, actor.wrapping_add(RAGDOLL));
    }
    let key = typed_call!(FAMILY, 0x0087_e9a0, bip01_yaw_name(e));
    if e.call(0x004a_de00, &args![biped, key]).u32() != 0 {
        let base = base_form(e, actor);
        if typed_call!(
            forms::FAMILY,
            0x005f_0c80,
            forms::actor_base::is_immobile(e, base)
        ) && world_space == 0
        {
            typed_call!(FAMILY, 0x0087_e960, set_turret_behavior(e, this, 1));
            return;
        }
    }
    let form = form_at_20(e, actor);
    let model_file = typed_call!(
        forms::FAMILY,
        0x0050_fd90,
        forms::object::model_path(e, form, actor)
    );
    let form = form_at_20(e, actor);
    let lod = e.call(0x0045_c6b0, &args![form]).u32();
    let loader = e.mem.u32(MODEL_LOADER);
    let loaded = e
        .call(
            0x0044_7080,
            &args![loader, model_file, lod, 1u32, 0u32, 0u32, 1u32],
        )
        .u32();
    let frame = e.mem.alloc(FRAME_SIZE);
    let name = frame.wrapping_add(NAME_BUFFER);
    let form = form_at_20(e, actor);
    typed_call!(
        forms::FAMILY,
        0x0050_fdf0,
        forms::object::scaled_model_file_name(e, form, actor, name)
    );
    if unique_name != 0 {
        let old = ragdoll(e, actor);
        e.call(
            0x0040_6d00,
            &args![name, 0x104u32, NAME_FORMAT, name, actor, old],
        );
    }
    let block = e.call(0x0055_3300, &args![0x2c0u32]).u32();
    let controller = if block != 0 {
        e.call(0x00c7_f060, &args![block, biped, loaded, name])
            .u32()
    } else {
        0
    };
    e.mem.set_u32(actor.wrapping_add(RAGDOLL), controller);
    let controller = ragdoll(e, actor);
    if typed_call!(
        FAMILY,
        0x0087_ea20,
        controller_init_flag(e, Ptr::new(controller))
    ) == 0
    {
        report(e, actor, CONTROLLER_ERROR);
        e.mem.free(frame);
        return;
    }
    let matrix = frame.wrapping_add(MATRIX);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
    for i in 0..9 {
        let word = e.mem.u32(IDENTITY_MATRIX + 4 * i);
        e.mem.set_u32(matrix + 4 * i, word);
    }
    e.call(
        0x0056_fac0,
        &args![actor, frame.wrapping_add(MATRIX_RESULT), matrix],
    );
    let controller = ragdoll(e, actor);
    let basis = e.call(0x004e_a950, &args![controller]).u32();
    typed_call!(
        scene::FAMILY,
        0x004b_46a0,
        scene::maths::inverse_into(e, Ptr::new(matrix), Ptr::new(basis))
    );
    if init_iks != 0 {
        start_iks(e, actor, node, frame);
    }
    let controller_word = frame.wrapping_add(CONTROLLER_WORD);
    typed_call!(
        FAMILY,
        0x0093_1ed0,
        movement::controller_word(e, this, controller_word)
    );
    let group = e.call(0x004a_3a20, &args![controller_word]).u32();
    let controller = ragdoll(e, actor);
    typed_call!(
        FAMILY,
        0x0087_ea40,
        set_controller_group(e, Ptr::new(controller), group)
    );
    death_pose(e, actor, node, frame);
    if world_space != 0 && actor != e.mem.u32(PLAYER) {
        let area = typed_call!(FAMILY, 0x0087_eaa0, address_40(e, Ptr::new(world_space)));
        let controller = ragdoll(e, actor);
        e.call(0x00c7_5ad0, &args![controller, area]);
    }
    let controller = ragdoll(e, actor);
    typed_call!(
        FAMILY,
        0x0087_e9d0,
        set_controller_byte_255(e, Ptr::new(controller), 1)
    );
    let character_controller =
        typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    if character_controller != 0 {
        let proxy = typed_call!(
            FAMILY,
            0x0087_e980,
            controller_proxy_word(e, Ptr::new(character_controller))
        );
        let controller = ragdoll(e, actor);
        typed_call!(
            FAMILY,
            0x0087_ea80,
            set_controller_proxy(e, Ptr::new(controller), Ptr::new(proxy))
        );
    }
    e.mem.free(frame);
}

/// The ragdoll set-up's IKs ([`create_ragdoll_instance`] with `init_iks`): the model's nodes
/// walked through a bit set (`0096a2d0`, `005e5320`; `006815c0` gives the current node, `0063f7b0`
/// steps); a foot IK node's part (`0063d040`) goes into the array (`005eede0`, `007cb2e0`); the
/// first look node starts the look IK (`004e4660` with 1 unless the actor's slot 0x21c holds, its
/// part `00c7de60`, the angle `0051b860` times degrees to radians through `00607810`, `005ba4f0`,
/// a report when `005ba540` fails). The prime node (`00ec7750` of the model's name, slot 0x130)
/// sets `005c6b40` with 1 and the byte +0x224 to 0; then the foot IK's array (`00c7c3a0`), its
/// start (`005ba130`, `005ba310`), a report when `005ba180` fails with feet, `008bc300` when
/// `005ba360` holds, and the array's and the bit set's ends (`005eee10`, `0046ffb0`).
fn start_iks(e: &mut Engine, actor: u32, node: u32, frame: u32) {
    let bit_set = frame.wrapping_add(BIT_SET);
    let array = frame.wrapping_add(FOOT_ARRAY);
    let array_word = frame.wrapping_add(ARRAY_WORD);
    e.call(0x0096_a2d0, &args![bit_set]);
    e.call(0x005e_5320, &args![node, bit_set]);
    e.call(0x005e_ede0, &args![array]);
    let mut look_done = false;
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, bit_set)) {
        let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bit_set));
        let current = e.mem.u32(at);
        e.call(0x0063_f7b0, &args![bit_set]);
        if typed_call!(FAMILY, 0x0087_e920, node_flag_4(e, Ptr::new(current))) {
            let part = e.call(0x0063_d040, &args![current]).u32();
            e.mem.set_u32(array_word, part);
            e.call(0x007c_b2e0, &args![array, array_word]);
        }
        if !look_done && typed_call!(FAMILY, 0x0087_e940, node_flag_20(e, Ptr::new(current))) {
            if e.vcall(actor, 0x21c, &[]).u8() == 0 {
                let controller = ragdoll(e, actor);
                e.call(0x004e_4660, &args![controller, 1u32]);
            }
            look_done = true;
            let part = e.call(0x0063_d040, &args![current]).u32();
            let controller = ragdoll(e, actor);
            e.call(0x00c7_de60, &args![controller, part]);
            let degrees = e.call(0x0051_b860, &args![current]).f64();
            let factor = f64::from_bits(e.mem.u64(DEGREES_TO_RADIANS));
            let radians = x87_store32(x87_mul(degrees, factor));
            let controller = ragdoll(e, actor);
            e.call(0x0060_7810, &args![controller, 1u32, radians]);
            let controller = ragdoll(e, actor);
            e.call(0x005b_a4f0, &args![controller, 1u32]);
            let controller = ragdoll(e, actor);
            if e.call(0x005b_a540, &args![controller]).u8() == 0 {
                report(e, actor, LOOK_IK_ERROR);
            }
        }
    }
    let node_name = e.vcall(node, 0x130, &[]).u32();
    if e.call(0x00ec_7750, &args![node_name, PRIME_NAME]).u32() != 0 {
        let controller = ragdoll(e, actor);
        e.call(0x005c_6b40, &args![controller, 1u32]);
        let controller = ragdoll(e, actor);
        typed_call!(
            FAMILY,
            0x0087_ea60,
            set_controller_byte_224(e, Ptr::new(controller), 0)
        );
    }
    let controller = ragdoll(e, actor);
    e.call(0x00c7_c3a0, &args![controller, array]);
    let controller = ragdoll(e, actor);
    e.call(0x005b_a130, &args![controller, 1u32]);
    let controller = ragdoll(e, actor);
    e.call(0x005b_a310, &args![controller, 1u32]);
    let controller = ragdoll(e, actor);
    if e.call(0x005b_a180, &args![controller]).u8() == 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) != 0
    {
        report(e, actor, FOOT_IK_ERROR);
    }
    let controller = ragdoll(e, actor);
    if e.call(0x005b_a360, &args![controller]).u8() != 0 {
        typed_call!(
            FAMILY,
            0x008b_c300,
            actor_p6::register_karma_callback(e, Ptr::new(actor))
        );
    }
    e.call(0x005e_ee10, &args![array]);
    e.call(0x0046_ffb0, &args![bit_set]);
}

/// The ragdoll set-up's death pose ([`create_ragdoll_instance`]): the model's file path (the
/// node's +0x18 slot 0x14, `00406d30`) cut after its last backslash (`0040ab30`), `Death.psa`
/// appended (`00406d50`), the pose file (`00438170`) and its held pointer (`00633c90` with none)
/// made, the pose (`0043b1b0`) given to the controller (`00c7b1f0` with -1, -1, -1), the pointer
/// released (`0045cec0`) and the file ended (`004381b0`). Nothing without a backslash.
fn death_pose(e: &mut Engine, actor: u32, node: u32, frame: u32) {
    let path = frame.wrapping_add(PATH_BUFFER);
    let model_path = e.vcall(node.wrapping_add(0x18), 0x14, &[]).u32();
    e.call(0x0040_6d30, &args![path, 0x104u32, model_path]);
    let slash = e.call(0x0040_ab30, &args![path, 0x5cu32]).u32();
    if slash == 0 {
        return;
    }
    e.mem.set_u8(slash.wrapping_add(1), 0);
    e.call(0x0040_6d50, &args![path, 0x104u32, DEATH_POSE_FILE]);
    let pose_file = frame.wrapping_add(POSE_FILE);
    let held = frame.wrapping_add(POSE_HELD);
    e.call(0x0043_8170, &args![pose_file, path]);
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(held), Ptr::NULL)
    );
    let pose = e.call(0x0043_b1b0, &args![pose_file]).u32();
    let controller = ragdoll(e, actor);
    e.call(
        0x00c7_b1f0,
        &args![controller, pose, u32::MAX, u32::MAX, u32::MAX],
    );
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(held))
    );
    e.call(0x0043_81b0, &args![pose_file]);
}

// Typed from 0087e920
/// Whether the model node's byte +0x60 has the bit 4 (a foot IK node; `AL`).
pub fn node_flag_4(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr().wrapping_add(0x60)) & 4 != 0
}

// Typed from 0087e940
/// Whether the model node's byte +0x60 has the bit 0x20 (a look IK node; `AL`).
pub fn node_flag_20(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr().wrapping_add(0x60)) & 0x20 != 0
}

// Typed from 0087e960
/// The actor's turret byte (+0x1b0) set (`thiscall`, `RET 4`).
pub fn set_turret_behavior(e: &mut Engine, this: Ptr, value: u8) {
    e.mem
        .set_u8(this.addr().wrapping_add(TURRET_BEHAVIOR), value);
}

// Typed from 0087e980
/// The character controller's proxy: the word at its +0x594 (`00559450`).
pub fn controller_proxy_word(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(0x594))
    )
}

// Typed from 0087e9a0
/// The `Bip01 Yaw` name (`pBip01Yaw` at `011c625c`; no `this`), the node the ragdoll set-up looks
/// the biped up by.
pub fn bip01_yaw_name(e: &mut Engine) -> u32 {
    e.mem.u32(BIP01_YAW_NAME)
}

// Typed from 0087e9b0
/// A memory manager block released (`00553380`; `cdecl(block)`).
pub fn free_block(e: &mut Engine, block: Ptr) {
    e.call(0x0055_3380, &args![block]);
}

// Typed from 0087e9d0
/// The ragdoll controller's byte +0x255 set to 1 when its byte +0x254 and `flag` are not 0, else
/// to 0 (`thiscall`, `RET 4`).
pub fn set_controller_byte_255(e: &mut Engine, this: Ptr, flag: u8) {
    let controller = this.addr();
    let on = e.mem.u8(controller.wrapping_add(0x254)) != 0 && flag != 0;
    e.mem.set_u8(controller.wrapping_add(0x255), u8::from(on));
}

// Typed from 0087ea20
/// The ragdoll controller's byte +0x42 (`bInitRagdollAnim`, Xbox PDB; `AL`).
pub fn controller_init_flag(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x42))
}

// Typed from 0087ea40
/// The ragdoll controller's group (`iGroup`, Xbox PDB: +0x5c) set (`thiscall`, `RET 4`).
pub fn set_controller_group(e: &mut Engine, this: Ptr, group: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x5c), group);
}

// Typed from 0087ea60
/// The ragdoll controller's byte +0x224 set (`thiscall`, `RET 4`).
pub fn set_controller_byte_224(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x224), value);
}

// Typed from 0087ea80
/// The ragdoll controller's +0x90 set to the character proxy's entity (`004ae750` of `proxy`;
/// `thiscall`, `RET 4`).
pub fn set_controller_proxy(e: &mut Engine, this: Ptr, proxy: Ptr) {
    let entity = typed_call!(
        dispatch::FAMILY,
        0x004a_e750,
        dispatch::scene::character_proxy(e, proxy)
    );
    e.mem.set_u32(this.addr().wrapping_add(0x90), entity);
}

// Typed from 0087eaa0
/// The address 0x40 bytes into the object (the world space's area the ragdoll set-up gives the
/// controller).
pub fn address_40(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(0x40)
}

// ---- Packages ------------------------------------------------------------------------------------

// Typed from 0087eac0
/// The actor put on `package` or taken off it (`thiscall(actor, package, leaving, created)`, `RET
/// 0xC`); nothing without a process. A package with no 3D (`009611e0` -1) gets its procedure type
/// for the actor's reference (`00569b80`, `006777b0`). Unless the package is of type 0x1c, 0x1b or
/// 0x1a, the actor's sit state (slot 0x214) is 0, or it is 4 with a package of type 0x15 or 0x1c:
/// an actor sitting (4), sleeping (9) or using an object above 0x14 (the process's slot 0x4d4, its
/// byte +0xe) leaves its furniture (slot 0x418), and that ends the leaving; any other runs
/// `0088d640`. `created` marks a package as created (`00674d70`). Starting: a positive timer (the
/// process's slot 0x1e0, `FCOMP` with 0.0) is set to itself times the exe's factor (slot 0x1e4)
/// and the process's slots 0x214, 0x294 and 0x628 (the player) run; `Actor::ClearInCombat` with 1
/// unless the package is of type 0x12; slot 0x230, `004534f0`; a sitting actor (state 0, 9 or 4)
/// with an animation (`008b70d0`) and not in `00493bb0`'s state gets slot 0x614 with 0x800 unless
/// the package is of type 0x1c. Leaving: slots 0x210, 0x284 with 0, 0x294 unless the package is a
/// type 0x1c one with its byte +0xbe, and the actor's slot 0x48 with 0. Then the process's slots
/// 0x12c with 0 and 0x244, `008b3d30` unless `00493bb0` or the turret byte (`0087eeb0`) holds, and
/// `008a8f60`. The process is read afresh at each slot, as the exe reads it.
pub fn put_on_package(e: &mut Engine, this: Ptr, package: u32, leaving: u8, created: u8) {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return;
    }
    if typed_call!(
        FAMILY,
        0x0096_11e0,
        actor_frame::word_at_18(e, Ptr::new(package))
    ) == u32::MAX
    {
        let target = e.call(0x0056_9b80, &args![actor]).u32();
        typed_call!(
            forms::FAMILY,
            0x0067_77b0,
            forms::package_place::calculate_procedure_type(e, package, target)
        );
    }
    'handled: {
        if package_type(e, package) == 0x1c
            || package_type(e, package) == 0x1b
            || package_type(e, package) == 0x1a
        {
            break 'handled;
        }
        if e.vcall(actor, 0x214, &[]).u32() == 0 {
            break 'handled;
        }
        if (package_type(e, package) == 0x15 || package_type(e, package) == 0x1c)
            && e.vcall(actor, 0x214, &[]).u32() == 4
        {
            break 'handled;
        }
        let leave_furniture =
            e.vcall(actor, 0x214, &[]).u32() == 4 || e.vcall(actor, 0x214, &[]).u32() == 9 || {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(process, 0x4d4, &[]).u32() != 0 && {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    let object = e.vcall(process, 0x4d4, &[]).u32();
                    e.mem.u8(object.wrapping_add(0xe)) > 0x14
                }
            };
        if leave_furniture {
            e.vcall(actor, 0x418, &[]);
            if leaving != 0 {
                return;
            }
        } else {
            typed_call!(
                FAMILY,
                0x0088_d640,
                actor_p2_equip::get_out_of_furniture_quick(e, Ptr::new(actor))
            );
        }
    }
    if package != 0 && created != 0 {
        typed_call!(
            forms::FAMILY,
            0x0067_4d70,
            forms::package::set_is_created(e, package, 1)
        );
    }
    if leaving == 0 {
        start_package(e, this, package);
    } else {
        let process = process_of(e, actor);
        e.vcall(process, 0x210, &args![package, actor]);
        let process = process_of(e, actor);
        e.vcall(process, 0x284, &args![0u32]);
        let notify = !(package_type(e, package) == 0x1c
            && typed_call!(FAMILY, 0x0087_eed0, package_byte_be(e, Ptr::new(package))) != 0);
        if notify {
            let process = process_of(e, actor);
            e.vcall(process, 0x294, &args![actor]);
        }
        e.vcall(actor, 0x48, &args![0u32]);
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x12c, &args![0u32]);
    let process = process_of(e, actor);
    e.vcall(process, 0x244, &[]);
    if typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, actor)
    ) == 0
        && typed_call!(FAMILY, 0x0087_eeb0, movement::turret_behavior(e, this)) == 0
    {
        typed_call!(
            FAMILY,
            0x008b_3d30,
            actor_pathing::clear_look_at_target(e, Ptr::new(actor))
        );
    }
    typed_call!(
        FAMILY,
        0x008a_8f60,
        actor_save_load::reset_followers_procedure(e, Ptr::new(actor))
    );
}

/// The start of a package ([`put_on_package`] not leaving): the process's timer, the combat
/// clear, the process's start and the sitting actor's animation flag.
fn start_package(e: &mut Engine, this: Ptr, package: u32) {
    let actor = this.addr();
    let process = process_of(e, actor);
    let timer = e.vcall(process, 0x1e0, &[]).f64();
    // `FCOMP` with the double 0.0, `TEST AH, 0x41`, `JNZ`: only a greater timer (no NaN) goes on.
    if timer > f64::from_bits(e.mem.u64(ZERO_DOUBLE)) {
        let process = process_of(e, actor);
        let timer = e.vcall(process, 0x1e0, &[]).f64();
        let factor = f64::from_bits(e.mem.u64(TIMER_FACTOR));
        let scaled = x87_store32(x87_mul(timer, factor));
        let process = process_of(e, actor);
        e.vcall(process, 0x1e4, &args![scaled]);
        let process = process_of(e, actor);
        e.vcall(process, 0x214, &[]);
        let process = process_of(e, actor);
        e.vcall(process, 0x294, &args![actor]);
        let player = e.mem.u32(PLAYER);
        let process = process_of(e, actor);
        e.vcall(process, 0x628, &args![player]);
    }
    if package == 0 || package_type(e, package) != 0x12 {
        typed_call!(
            FAMILY,
            0x008a_08e0,
            actor_p3::actor_clear_in_combat(e, Ptr::new(actor), 1u8)
        );
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x230, &args![package, actor]);
    typed_call!(
        dispatch::FAMILY,
        0x0045_34f0,
        dispatch::refs::nothing_2(e, actor, package)
    );
    if typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, actor)
    ) == 0
        && typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this)) != 0
    {
        let sitting = e.vcall(actor, 0x214, &[]).u32() == 0
            || e.vcall(actor, 0x214, &[]).u32() == 9
            || e.vcall(actor, 0x214, &[]).u32() == 4;
        if sitting && package_type(e, package) != 0x1c {
            let process = process_of(e, actor);
            e.vcall(process, 0x614, &args![0x800u32]);
        }
    }
}

// Typed from 0087eed0
/// The package's byte +0xbe (`AL`).
pub fn package_byte_be(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0xbe))
}

// ---- The inventory ------------------------------------------------------------------------------

// Typed from 00575610
/// `Actor::GetItemCountinContainer` (Xbox PDB; `thiscall(actor, item)`, `RET 4`): the count of
/// `item` in the actor's inventory changes (`004bf220`, `004c8f30`), 0 without them.
pub fn item_count_in_container(e: &mut Engine, this: Ptr, item: u32) -> u32 {
    let changes = e.call(0x004b_f220, &args![this]).u32();
    if changes == 0 {
        return 0;
    }
    typed_call!(
        dispatch::FAMILY,
        0x004c_8f30,
        dispatch::refs::item_count(e, Ptr::new(changes), item)
    ) as u32
}

// Typed from 0087eef0
/// The actor given its base form's container items (`thiscall(actor)`): with the base form's
/// container (`00441110` of its +0x30), a snapshot of it (`00481610`, `00487f70` with the flags
/// `0087f9f0`, 1) is walked (`00717e50`, the nodes' data `006815c0`, their next `00726070`) up to
/// an empty entry, each entry added ([`add_default_entry`]), and the snapshot ended (`00481680`);
/// then the inventory changes of the extra data (`005d43c0`, `00418520`), when there are any, are
/// updated (`004d1960`).
pub fn add_default_inventory(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let base = base_form(e, actor);
    let source = typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, Ptr::new(base.wrapping_add(0x30)))
    );
    if source != 0 {
        e.with_stack(SNAPSHOT_SIZE, |e, snapshot| {
            let snapshot = snapshot.addr();
            e.call(0x0048_1610, &args![snapshot]);
            let flags = typed_call!(
                FAMILY,
                0x0087_f9f0,
                actor_core_values::base_calculated_level(e, Ptr::new(actor))
            ) & 0xffff;
            e.call(
                0x0048_7f70,
                &args![source.wrapping_add(0x30), flags, 1u32, snapshot, 0u32],
            );
            let mut node = e.call(0x0071_7e50, &args![snapshot]).u32();
            while node != 0 {
                let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(data);
                if entry == 0 {
                    break;
                }
                add_default_entry(e, actor, node, entry);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            e.call(0x0048_1680, &args![snapshot]);
        });
    }
    let list = e.call(0x005d_43c0, &args![actor]).u32();
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, list)
    );
    if changes != 0 {
        e.call(0x004d_1960, &args![changes]);
    }
}

/// One container entry (its count +0, item +4 and health +8) given to the actor
/// ([`add_default_inventory`]): an item whose slot 0xe4 answers is added (the actor's slot 0x190
/// with the item, an extra data list and a count). An item with a script (`004826d0`) is added one
/// at a time, each with a new extra data list ([`new_extra_data_list`]) of count 1 (`00419ad0`)
/// that gets the script (`00418800`, `00419ed0`) and its locals (`005abf60`, `00419f80`) when it
/// has none, and the entry's health (`004872e0`, `0040ea20`) when the entry has one; else an entry
/// with health gets one list of its count and health; else no list.
fn add_default_entry(e: &mut Engine, actor: u32, node: u32, entry: u32) {
    let item = e.mem.u32(entry.wrapping_add(4));
    let mut form = 0;
    if item != 0 && e.vcall(item, 0xe4, &[]).u8() != 0 {
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(data);
        form = e.mem.u32(entry.wrapping_add(4));
    }
    if form == 0 {
        return;
    }
    let script = typed_call!(
        cell_refs::FAMILY,
        0x0048_26d0,
        cell_refs::script::form_script(e, item)
    );
    if script != 0 {
        let mut added = 0u32;
        while added < e.mem.u32(entry) {
            let extra = new_extra_data_list(e);
            typed_call!(
                extra_data::FAMILY,
                0x0041_9ad0,
                extra_data::access::set_count(e, extra, 1)
            );
            if extra != 0
                && typed_call!(
                    extra_data::FAMILY,
                    0x0041_8800,
                    extra_data::access::script(e, extra)
                ) == 0
            {
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_9ed0,
                    extra_data::access::set_script(e, extra, script)
                );
                let attached = typed_call!(
                    extra_data::FAMILY,
                    0x0041_8800,
                    extra_data::access::script(e, extra)
                );
                let locals = e.call(0x005a_bf60, &args![attached]).u32();
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_9f80,
                    extra_data::access::set_script_locals(e, extra, locals)
                );
            }
            if e.mem.u32(entry.wrapping_add(8)) != 0 {
                entry_health(e, entry, extra);
            }
            e.vcall(actor, 0x190, &args![form, extra, 1u32]);
            added = added.wrapping_add(1);
        }
    } else if e.mem.u32(entry.wrapping_add(8)) != 0 {
        let extra = new_extra_data_list(e);
        let count = e.mem.u16(entry);
        typed_call!(
            extra_data::FAMILY,
            0x0041_9ad0,
            extra_data::access::set_count(e, extra, count)
        );
        entry_health(e, entry, extra);
        let count = e.mem.u32(entry);
        e.vcall(actor, 0x190, &args![form, extra, count]);
    } else {
        let count = e.mem.u32(entry);
        e.vcall(actor, 0x190, &args![form, 0u32, count]);
    }
}

/// The entry's health given to an extra data list: `0040ea20(entry's health, extra, 004872e0 of
/// the entry's item)`.
fn entry_health(e: &mut Engine, entry: u32, extra: u32) {
    let item = e.mem.u32(entry.wrapping_add(4));
    let health = e.call(0x0048_72e0, &args![item]).u32();
    let health_entry = e.mem.u32(entry.wrapping_add(8));
    e.call(0x0040_ea20, &args![health_entry, extra, health]);
}

/// A new extra data list (`operator new` of 0x20 bytes, `00410360`), 0 when the allocation fails.
fn new_extra_data_list(e: &mut Engine) -> u32 {
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x20)).addr();
    if block == 0 {
        return 0;
    }
    typed_call!(
        cell_refs::FAMILY,
        0x0041_0360,
        cell_refs::extra_list::data_list_new(e, block)
    )
}
