//! The actor's frame work of the `Actor` source unit's part 2 (batch ai-004) that is not its speed,
//! update, sight, equipment, hit, trap or item code: the process level change (`008860d0`), the
//! reset-AI byte (`00886b10`), `Actor::ResetLoadedAnimations` (`00887d00`), the ragdoll and face
//! step `ProcessLists`' ragdoll pass makes (`00888970`) with the ragdoll controller's and the face
//! data's one-load getters and setters (`00888a20` to `00888aa0`) and the pick count override
//! (`00888960`), the process forwarders `Actor`'s vtable holds (`00888ac0`, `00888af0`,
//! `00888b20`), `Actor::UpdateActor3DPosition` (`0088b150`) and the process after the light read
//! (`0088b4e0`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the C runtime's `operator new`,
//! the reference's position and the matrix product, the bone's translate, the extra data's base
//! form, light and dismemberment, the parent cell, the magic target's dispel, the moving test, the
//! rigid body, the shadow scene node and its lighting update). Every slot is called through the
//! slot, and every other callee by address, as the exe calls it; the desired process level
//! (`009334b0`) and the log (`005b5e40`) stay calls by address, as a fix can override them.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! No float is computed here: a float the exe moves with `FLD`/`FSTP` is moved with a signalling
//! NaN quieted, the controller's two angles are compared with 0 as the exe's `FCOMP` and parity
//! test compare them (a NaN is not 0), and the detection timer's `ST0` is passed on as it came.

use super::{
    actor_frame, actor_life_state, actor_magic, actor_mover, actor_packages, actor_pathing,
    actor_update, base_process, mobile_object, movement, FAMILY,
};
use crate::{ai_queries, animation, cell_refs, crt, dispatch, distant_terrain, extra_data};
use crate::{game_update, magic, multibound};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The actor's process (+0x68), its magic target (+0x94), its ragdoll controller (+0xac), its
/// life state (+0x108), its reset-AI byte (+0x146), its lighting byte (+0x18e) and its mover
/// (+0x190).
const PROCESS: u32 = 0x68;
const MAGIC_TARGET: u32 = 0x94;
const RAGDOLL_CONTROLLER: u32 = 0xac;
const LIFE_STATE: u32 = 0x108;
const RESET_AI: u32 = 0x146;
const LIGHTING_UPDATED_NON_MOVING: u32 = 0x18e;
const MOVER: u32 = 0x190;
/// The actor's slots: the destructor (0x10), the 3D (0x1d0), the process flag test (0x22c), the
/// process level's setters (0x240 to 0x24c), the heading (0x2bc) and the flag test (0x2e8).
const SLOT_DESTROY: u32 = 0x10;
const SLOT_GET_3D: u32 = 0x1d0;
const SLOT_PROCESS_FLAG: u32 = 0x22c;
const SLOT_HEADING: u32 = 0x2bc;
const SLOT_FLAG_2E8: u32 = 0x2e8;
/// The process's slots: the package target (0x128), the item (0x148), the package (0x27c), the
/// forwarders (0x2f0, 0x2f4, 0x2f8), the animation entries' clear (0x424) and the level state
/// (0x610).
const PROCESS_SLOT_TARGET: u32 = 0x128;
const PROCESS_SLOT_ITEM: u32 = 0x148;
const PROCESS_SLOT_PACKAGE: u32 = 0x27c;
const PROCESS_SLOT_2F0: u32 = 0x2f0;
const PROCESS_SLOT_DETECTION_TIMER: u32 = 0x2f4;
const PROCESS_SLOT_2F8: u32 = 0x2f8;
const PROCESS_SLOT_CLEAR_ENTRY: u32 = 0x424;
const PROCESS_SLOT_LEVEL_STATE: u32 = 0x610;

/// The process level change's callees: `MobileObject::GetDesiredProcessLevel` (overridable), the
/// reference's disable, whether the reference persists, the delete test, the save game's form
/// unload and the two globals those take.
const DESIRED_PROCESS_LEVEL: u32 = 0x0093_34b0;
const REFERENCE_DISABLE: u32 = 0x0057_4400;
const REFERENCE_PERSISTS: u32 = 0x0056_53d0;
const DELETE_TEST: u32 = 0x008c_51f0;
const SAVE_LOAD_UNLOAD_FORM: u32 = 0x0084_9730;
const MANAGER: u32 = 0x011d_e45c;
const SAVE_LOAD_GAME: u32 = 0x011d_df38;

/// `ResetLoadedAnimations`' callees: the task queue's reset, the reference's animation setter, the
/// item's animation group index and the group table, the animation's constructor and size, the KF
/// file list, the animation's init, the log (overridable) and its format, the KF files test, the
/// model's path, the string copy and the last-character search, the model's folder object and the
/// special animations' add.
const QUEUE_RESET_LOADED_ANIMS: u32 = 0x0087_b850;
const SET_ANIMATION: u32 = 0x0057_2e50;
const ITEM_GROUP_INDEX: u32 = 0x0044_6390;
const KF_GROUP_TABLE: u32 = 0x0118_a838;
const ANIMATION_CONSTRUCTOR: u32 = 0x0048_f810;
const ANIMATION_SIZE: u32 = 0x13c;
const BUILD_KF_FILE_LIST: u32 = 0x0056_6970;
const INIT_ANIMATION: u32 = 0x0048_ffd0;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const BAD_INIT_ANIMATION_FORMAT: u32 = 0x0108_4840;
const HAS_KF_FILES: u32 = 0x0047_fd90;
const GET_MODEL: u32 = 0x0057_15d0;
const STRING_COPY: u32 = 0x0040_6d30;
const STRING_FIND_LAST: u32 = 0x0040_ab30;
const FOLDER_OF: u32 = 0x0071_7e50;
const ADD_SPECIAL_ANIMATIONS: u32 = 0x0049_0330;

/// The ragdoll step's callees: the controller's ragdoll animation and the controller's test; and
/// the pick count override's byte.
const DO_RAGDOLL_ANIM: u32 = 0x00c7_d630;
const RAGDOLL_TEST: u32 = 0x0049_55a0;
const PICK_COUNT_OVERRIDE: u32 = 0x0126_77a3;

/// `UpdateActor3DPosition`'s callees: the skip of the position's set, the heading rotation, the
/// controller's pitch and roll, the x and y rotations, the race's matrix, the world rotation's set,
/// the extra data list, the cell's reference update, the collision object search and the rigid
/// body's activity test.
const SKIP_SET_POSITION: u32 = 0x011e_0550;
const MAKE_ROTATION: u32 = 0x004a_0c90;
const CONTROLLER_PITCH: u32 = 0x0056_7730;
const CONTROLLER_ROLL: u32 = 0x0056_7750;
const MAKE_X_ROTATION: u32 = 0x0052_4ac0;
const MAKE_Y_ROTATION: u32 = 0x0043_f850;
const MULTIPLY_BY_RACE: u32 = 0x0056_fac0;
const SET_WORLD_ROTATION: u32 = 0x0043_fa80;
const EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const CELL_UPDATE_REFERENCE: u32 = 0x0054_a070;
const FIND_NEXT_COLLISION_OBJECT: u32 = 0x00c8_02d0;
const RIGID_BODY_IS_ACTIVE: u32 = 0x0056_09b0;

/// The actor's process (its word +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The actor's process through `008d8520`.
fn process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// The actor's destructor (slot 0x10 with 1), after the exe's test of the pointer.
fn destroy(e: &mut Engine, actor: u32) {
    if actor != 0 {
        e.vcall(actor, SLOT_DESTROY, &args![1u32]);
    }
}

// ---- The process level ------------------------------------------------------------------------

// Typed from 008860d0
/// Moves the actor to the process level `MobileObject::GetDesiredProcessLevel` asks for (`AL`):
/// true when the level already is that one or the actor stays; false without a process, when the
/// level state (process slot 0x610, asked again for each test) of a level-0 process is 6 (the
/// actor destroyed) or 5 (disabled), or when a level of 2 or 3 unloads an actor whose reference
/// does not persist (its magic and save game state dropped first unless it is being deleted or has
/// no parent cell, then the actor destroyed). A desired level other than 0 stops the actor's moving
/// when its package is of type 8 targeting the player and the mover's test fails. The process is
/// read again for each slot, as the exe reads it.
pub fn change_process_level(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return false;
    }
    let process = process_of(e, actor);
    let current = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
    let desired = e.call(DESIRED_PROCESS_LEVEL, &args![this]).u32();
    if current == desired {
        return true;
    }
    if current == 0 {
        let process = process_of(e, actor);
        if e.vcall(process, PROCESS_SLOT_LEVEL_STATE, &[]).u32() != 0 {
            let process = process_of(e, actor);
            if e.vcall(process, PROCESS_SLOT_LEVEL_STATE, &[]).u32() == 6 {
                destroy(e, actor);
                return false;
            }
            let process = process_of(e, actor);
            if e.vcall(process, PROCESS_SLOT_LEVEL_STATE, &[]).u32() == 5 {
                e.call(REFERENCE_DISABLE, &args![this]);
                return false;
            }
        }
    }
    if desired != 0 {
        let process = process_of(e, actor);
        let package = e.vcall(process, PROCESS_SLOT_PACKAGE, &[]).u32();
        if package != 0
            && typed_call!(
                FAMILY,
                0x0096_11e0,
                actor_frame::word_at_18(e, Ptr::new(package))
            ) == 8
        {
            let process = process_of(e, actor);
            if e.vcall(process, PROCESS_SLOT_TARGET, &[]).u32() == e.mem.u32(PLAYER) {
                let mover = e.mem.u32(actor.wrapping_add(MOVER));
                if !typed_call!(
                    FAMILY,
                    0x009d_ccf0,
                    actor_mover::handler_slot_44(e, Ptr::new(mover))
                ) {
                    typed_call!(FAMILY, 0x008b_3ab0, actor_pathing::stop_moving(e, this));
                }
            }
        }
    }
    let unload = match desired {
        0 => {
            e.vcall(actor, 0x240, &[]);
            false
        }
        1 => {
            e.vcall(actor, 0x24c, &[]);
            false
        }
        2 => {
            e.vcall(actor, 0x248, &[]);
            !e.call(REFERENCE_PERSISTS, &args![this]).bool()
        }
        3 => {
            e.vcall(actor, 0x244, &[]);
            !e.call(REFERENCE_PERSISTS, &args![this]).bool()
        }
        _ => false,
    };
    if !unload {
        return true;
    }
    if !e.call(DELETE_TEST, &args![this]).bool()
        && typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, actor)
        ) != 0
    {
        typed_call!(
            FAMILY,
            0x008c_2b60,
            actor_magic::dispel_permanent_magic(e, this)
        );
        typed_call!(
            magic::FAMILY,
            0x0082_4970,
            magic::magic_target::dispel_all(e, Ptr::new(actor.wrapping_add(MAGIC_TARGET)))
        );
        typed_call!(
            FAMILY,
            0x008c_26e0,
            actor_magic::cast_permanent_magic(e, this, false)
        );
        let manager = e.mem.u32(MANAGER);
        typed_call!(
            FAMILY,
            0x008d_0370,
            base_process::false_1(e, Ptr::new(manager), actor)
        );
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        e.call(SAVE_LOAD_UNLOAD_FORM, &args![save_load, this, 0u32]);
    }
    destroy(e, actor);
    false
}

// Typed from 00886b10
/// `Actor::bResetAI` (Xbox PDB): the byte +0x146 (`AL`).
pub fn reset_ai(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(RESET_AI))
}

// ---- The loaded animations ----------------------------------------------------------------------

// Typed from 00887d00
/// `Actor::ResetLoadedAnimations` (Xbox PDB): nothing for the player or an actor without a 3D
/// (slot 0x1d0). When the running thread is treated specially (`008c7aa0`) the reset is queued on
/// the task queue (`TaskQueueInterface::QueueActorResetLoadedAnims`). Otherwise the animation is
/// cleared, the process's three entries cleared (slot 0x424 for 0 to 2), the KF group picked (for
/// a process of level 0 or 1: the item's group from the table at `0118a838`, or 1 when the actor
/// passes `008a6970`), a new animation made, set and initialized from the KF file list, a failure
/// logged with the base form's name and id, and for an actor not in life state 2 whose base form
/// has KF files the special animations of the model's folder added (the path cut at its last `\`
/// in a 0x104-byte local).
pub fn reset_loaded_animations(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if actor == e.mem.u32(PLAYER) {
        return;
    }
    if e.vcall(actor, SLOT_GET_3D, &[]).u32() == 0 {
        return;
    }
    if typed_call!(FAMILY, 0x008c_7aa0, actor_update::thread_is_special(e)) {
        let queue = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
        e.call(QUEUE_RESET_LOADED_ANIMS, &args![queue, this]);
        return;
    }
    e.call(SET_ANIMATION, &args![this, 0u32]);
    if process_of(e, actor) != 0 {
        for entry in 0..3u32 {
            let process = process_of(e, actor);
            e.vcall(process, PROCESS_SLOT_CLEAR_ENTRY, &args![entry, 0u32]);
        }
    }
    let mut kf_group = 0u32;
    if process(e, actor) != 0 {
        let first = process(e, actor);
        let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, first)) as i32;
        if (0..=1).contains(&level) {
            let held = process(e, actor);
            if e.vcall(held, PROCESS_SLOT_ITEM, &[]).u32() != 0 {
                let item = e.vcall(held, PROCESS_SLOT_ITEM, &[]).u32();
                let value = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                let index = e.call(ITEM_GROUP_INDEX, &args![value]).u32();
                kf_group = e
                    .mem
                    .u32(KF_GROUP_TABLE.wrapping_add(index.wrapping_mul(4)));
            } else if typed_call!(FAMILY, 0x008a_6970, actor_packages::is_weapon_out(e, this)) != 0
            {
                kf_group = 1;
            }
        }
    }
    let raw = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, ANIMATION_SIZE)
    )
    .addr();
    let animation = if raw != 0 {
        e.call(ANIMATION_CONSTRUCTOR, &args![raw]).u32()
    } else {
        0
    };
    let new_animation = e.call(SET_ANIMATION, &args![this, animation]).u32();
    let kf_list = e.call(BUILD_KF_FILE_LIST, &args![this, kf_group]).u32();
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    );
    let model = e.vcall(actor, SLOT_GET_3D, &[]).u32();
    let not_flag = !e.vcall(actor, SLOT_PROCESS_FLAG, &args![0u32]).bool();
    let item = e.vcall(model, 0xc, &[]).u32();
    let ok = e
        .call(
            INIT_ANIMATION,
            &args![new_animation, kf_list, item, this, not_flag],
        )
        .bool();
    if !ok {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base));
        let name = e.vcall(base, 0x130, &[]).u32();
        e.call(
            LOG_MESSAGE,
            &args![BAD_INIT_ANIMATION_FORMAT, name, form_id],
        );
    }
    let files = base.wrapping_add(0xc4);
    if e.mem.u32(actor.wrapping_add(LIFE_STATE)) != 2 && e.call(HAS_KF_FILES, &args![files]).bool()
    {
        let model = e.call(GET_MODEL, &args![this]).u32();
        e.with_stack(0x104, |e, buffer| {
            e.call(STRING_COPY, &args![buffer, 0x104u32, model]);
            let slash = e.call(STRING_FIND_LAST, &args![buffer, 0x5cu32]).u32();
            if slash != 0 {
                e.mem.set_u8(slash, 0);
                let folder = e.call(FOLDER_OF, &args![files]).u32();
                e.call(
                    ADD_SPECIAL_ANIMATIONS,
                    &args![new_animation, folder, buffer],
                );
            }
        });
    }
}

// ---- The ragdoll and the face ------------------------------------------------------------------

// Typed from 00888960
/// The pick count override: the global byte `012677a3` (`AL`).
pub fn pick_count_override(e: &mut Engine) -> u8 {
    e.mem.u8(PICK_COUNT_OVERRIDE)
}

// Typed from 00888970
/// The ragdoll and face step (`thiscall`, `RET 4`; the stack word is not read): the ragdoll
/// controller's (+0xac, read again for each call) ragdoll animation (`00c7d630` with 1); with face
/// animation data (`Actor::GetFaceAnimationData`), its two floats set from the controller's
/// ([`ragdoll_floats`] into two locals, each pushed with `FLD`/`FSTP`) when the controller's byte
/// +0xb3 is set, or to 0.0; then the controller's float +0x23c cleared unless `004955a0` holds.
pub fn ragdoll_face_step(e: &mut Engine, this: Ptr, _unused: u32) {
    let actor = this.addr();
    let controller = e.mem.u32(actor.wrapping_add(RAGDOLL_CONTROLLER));
    e.call(DO_RAGDOLL_ANIM, &args![controller, 1u32]);
    let face = typed_call!(
        FAMILY,
        0x008a_dcb0,
        actor_life_state::face_animation_data(e, this)
    );
    if face != 0 {
        let controller = Ptr::new(e.mem.u32(actor.wrapping_add(RAGDOLL_CONTROLLER)));
        if typed_call!(FAMILY, 0x0088_8a50, ragdoll_byte_b3(e, controller)) != 0 {
            let (first, second) = e.with_stack(8, |e, slot| {
                let first = slot.addr();
                let second = first.wrapping_add(4);
                let controller = Ptr::new(e.mem.u32(actor.wrapping_add(RAGDOLL_CONTROLLER)));
                typed_call!(
                    FAMILY,
                    0x0088_8a70,
                    ragdoll_floats(e, controller, Ptr::new(first), Ptr::new(second))
                );
                (
                    f32::from_bits(x87_quiet_bits(e.mem.u32(first))),
                    f32::from_bits(x87_quiet_bits(e.mem.u32(second))),
                )
            });
            typed_call!(
                FAMILY,
                0x0088_8a20,
                set_face_floats(e, Ptr::new(face), first, second)
            );
        } else {
            typed_call!(
                FAMILY,
                0x0088_8a20,
                set_face_floats(e, Ptr::new(face), 0.0, 0.0)
            );
        }
    }
    let controller = e.mem.u32(actor.wrapping_add(RAGDOLL_CONTROLLER));
    if !e.call(RAGDOLL_TEST, &args![controller]).bool() {
        let controller = Ptr::new(e.mem.u32(actor.wrapping_add(RAGDOLL_CONTROLLER)));
        typed_call!(FAMILY, 0x0088_8aa0, clear_ragdoll_float(e, controller));
    }
}

// Typed from 00888a20
/// The face animation data's floats +0x150 and +0x154 set (`thiscall`, `RET 8`; each
/// `FLD`/`FSTP`, a signalling NaN quieted).
pub fn set_face_floats(e: &mut Engine, this: Ptr, first: f32, second: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0x150),
        x87_quiet_bits(first.to_bits()),
    );
    e.mem.set_u32(
        this.addr().wrapping_add(0x154),
        x87_quiet_bits(second.to_bits()),
    );
}

// Typed from 00888a50
/// The ragdoll controller's byte +0xb3 (`AL`).
pub fn ragdoll_byte_b3(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0xb3))
}

// Typed from 00888a70
/// The ragdoll controller's floats +0x19c and +0x1a0 stored where `first` and `second` point
/// (`thiscall`, `RET 8`; each `FLD`/`FSTP`, a signalling NaN quieted).
pub fn ragdoll_floats(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    let a = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0x19c)));
    e.mem.set_u32(first.addr(), a);
    let b = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0x1a0)));
    e.mem.set_u32(second.addr(), b);
}

// Typed from 00888aa0
/// The ragdoll controller's float +0x23c set to 0.0 (`FLDZ`/`FSTP`).
pub fn clear_ragdoll_float(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(0x23c), 0);
}

// ---- The process forwarders --------------------------------------------------------------------

// Typed from 00888ac0
/// The process's slot 0x2f0 with the actor and `value` (`thiscall`, `RET 4`; the float pushed
/// with `FLD`/`FSTP`, a signalling NaN quieted).
pub fn process_slot_2f0(e: &mut Engine, this: Ptr, value: f32) {
    let process = process_of(e, this.addr());
    let value = f32::from_bits(x87_quiet_bits(value.to_bits()));
    e.vcall(process, PROCESS_SLOT_2F0, &args![this, value]);
}

// Typed from 00888af0
/// The detection timer: the process's slot 0x2f4, its `ST0` passed on as it came (the exe ends on
/// that call).
pub fn detection_timer(e: &mut Engine, this: Ptr) -> f64 {
    let process = process_of(e, this.addr());
    e.vcall(process, PROCESS_SLOT_DETECTION_TIMER, &[]).st0
}

// Typed from 00888b20
/// The process's slot 0x2f8.
pub fn process_slot_2f8(e: &mut Engine, this: Ptr) {
    let process = process_of(e, this.addr());
    e.vcall(process, PROCESS_SLOT_2F8, &[]);
}

// ---- The 3D's position -------------------------------------------------------------------------

// Typed from 0088b150
/// `Actor::UpdateActor3DPosition` (Xbox PDB): for an actor with a 3D (slot 0x1d0), the 3D put at a
/// copy of the reference's position (unless the byte `011e0550` is set) and its rotation built from
/// the heading (`Actor::GetHeading` for the player, slot 0x2bc otherwise) times the character
/// controller's pitch and roll where they are not 0, adjusted by the race (`0056fac0`). Then, for an
/// actor that is not the player while the player is not sleeping or resting, and still has its 3D:
/// the cell's reference update (with the dismemberment's presence), and the 3D's lighting updated
/// and `bLightingUpdatedNonMoving` (+0x18e) kept: moving (`004938e0`) or with an active rigid
/// body, a full update and the byte cleared; otherwise once, with the byte set. The matrices are
/// nine-word locals in one 0xf0-byte frame; a product is copied back word by word.
pub fn update_3d_position(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let object = e.vcall(actor, SLOT_GET_3D, &[]).u32();
    if object == 0 {
        return;
    }
    let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    let position = typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, this)
    )
    .addr();
    let vector = [
        e.mem.u32(position),
        e.mem.u32(position.wrapping_add(4)),
        e.mem.u32(position.wrapping_add(8)),
    ];
    let heading = if actor == e.mem.u32(PLAYER) {
        typed_call!(FAMILY, 0x008b_d7b0, movement::heading(e, this, 1))
    } else {
        e.vcall(actor, SLOT_HEADING, &args![1u32]).f32()
    };
    e.with_stack(0xf0, |e, frame| {
        let rotation = frame.addr();
        let second = rotation.wrapping_add(0x24);
        let product = rotation.wrapping_add(0x48);
        let adjusted = rotation.wrapping_add(0x6c);
        let position_copy = rotation.wrapping_add(0x90);
        for (at, word) in (0u32..).step_by(4).zip(vector) {
            e.mem.set_u32(position_copy.wrapping_add(at), word);
        }
        if e.mem.u8(SKIP_SET_POSITION) == 0 {
            typed_call!(
                animation::FAMILY,
                0x0044_0460,
                animation::bone::set_translate(e, Ptr::new(object), Ptr::new(position_copy))
            );
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        e.call(MAKE_ROTATION, &args![rotation, heading]);
        if controller != 0 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
            for (angle, make) in [
                (CONTROLLER_PITCH, MAKE_X_ROTATION),
                (CONTROLLER_ROLL, MAKE_Y_ROTATION),
            ] {
                if e.call(angle, &args![controller]).f32() != 0.0 {
                    let value = e.call(angle, &args![controller]).f32();
                    e.call(make, &args![second, value]);
                    let result = typed_call!(
                        dispatch::FAMILY,
                        0x0043_f8d0,
                        dispatch::math::multiply(
                            e,
                            Ptr::new(rotation),
                            Ptr::new(product),
                            Ptr::new(second)
                        )
                    )
                    .addr();
                    for at in (0..9u32).map(|i| 4 * i) {
                        let word = e.mem.u32(result.wrapping_add(at));
                        e.mem.set_u32(rotation.wrapping_add(at), word);
                    }
                }
            }
        }
        let result = e
            .call(MULTIPLY_BY_RACE, &args![this, adjusted, rotation])
            .u32();
        e.call(SET_WORLD_ROTATION, &args![object, result]);
    });
    if actor == e.mem.u32(PLAYER) {
        return;
    }
    let player = e.mem.u32(PLAYER);
    if typed_call!(
        FAMILY,
        0x0094_df60,
        movement::is_sleeping_or_resting(e, Ptr::new(player))
    ) {
        return;
    }
    if e.vcall(actor, SLOT_GET_3D, &[]).u32() == 0 {
        return;
    }
    let lists = e.call(EXTRA_DATA_LIST, &args![this]).u32();
    let dismembered = typed_call!(
        extra_data::FAMILY,
        0x0042_e8c0,
        extra_data::more_setters::dismemberment(e, lists)
    ) != 0;
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, actor)
    );
    e.call(CELL_UPDATE_REFERENCE, &args![cell, this, 1u32, dismembered]);
    if typed_call!(
        game_update::FAMILY,
        0x0049_38e0,
        game_update::readers::is_moving(e, actor)
    ) {
        update_object_lighting(e, actor, true);
        e.mem
            .set_u8(actor.wrapping_add(LIGHTING_UPDATED_NON_MOVING), 0);
        return;
    }
    let mut updated_moving = false;
    if e.vcall(actor, SLOT_PROCESS_FLAG, &args![0u32]).bool()
        || e.vcall(actor, SLOT_FLAG_2E8, &[]).bool()
    {
        let object = e.vcall(actor, SLOT_GET_3D, &[]).u32();
        let collision = e.call(FIND_NEXT_COLLISION_OBJECT, &args![object]).u32();
        let rigid_body = if collision != 0 {
            typed_call!(
                distant_terrain::FAMILY,
                0x006f_a820,
                distant_terrain::runs::held_at_10(e, Ptr::new(collision))
            )
        } else {
            0
        };
        if rigid_body != 0 && e.call(RIGID_BODY_IS_ACTIVE, &args![rigid_body]).bool() {
            update_object_lighting(e, actor, true);
            e.mem
                .set_u8(actor.wrapping_add(LIGHTING_UPDATED_NON_MOVING), 0);
            updated_moving = true;
        }
    }
    if e.mem.u8(actor.wrapping_add(LIGHTING_UPDATED_NON_MOVING)) == 0 && !updated_moving {
        update_object_lighting(e, actor, false);
        e.mem
            .set_u8(actor.wrapping_add(LIGHTING_UPDATED_NON_MOVING), 1);
    }
}

/// `ShadowSceneNode::UpdateObjectLighting` (Xbox PDB) of the actor's 3D (slot 0x1d0, asked first)
/// on the scene node `00450b80(0)` answers.
fn update_object_lighting(e: &mut Engine, actor: u32, flag: bool) {
    let object = e.vcall(actor, SLOT_GET_3D, &[]).u32();
    let node = typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 0)
    );
    typed_call!(
        cell_refs::FAMILY,
        0x00b5_d9f0,
        cell_refs::lighting::update_object_lighting(e, node, object, u8::from(flag))
    );
}

// Typed from 0088b4e0
/// The actor's process (`008d8520`) after the light word of its extra data list (`00418250`) is
/// read and dropped.
pub fn process_after_light(e: &mut Engine, this: Ptr) -> u32 {
    let lists = e.call(EXTRA_DATA_LIST, &args![this]).u32();
    typed_call!(
        extra_data::FAMILY,
        0x0041_8250,
        extra_data::access::light(e, lists)
    );
    process(e, this.addr())
}
