//! The actors' per-frame bodies the process lists' passes call each frame (`Actor`,
//! `MobileObject`, `HighProcess` and `MiddleHighProcess`, `PlayerCharacter` and `ActorMover`, their
//! Xbox PDB source units): the actor's update with the frame time (`00886360`, the actor's slot
//! 0x25c, which the high level's pass on AI thread 1 and the middle-high level's on main make),
//! the step every actor that is not the player gets (`00887b90`), the animation step (`00888070`,
//! slot 0x268, AI thread 1) and the animation's movement without a world update (`008885a0`, slot
//! 0x350); the swimming flag and the mover's flags and move mode those reach; the actor values the
//! processes and the actors ask most (`00880580`, `008805f0`, `008803a0`, `HighProcess`'
//! `009002b0`) and the knock-down test; and the one-load getters the hottest of those ask (the
//! processes' animation, character controller, knock state, arrows, generic location, run-once
//! package, creature lip-sync animation and its start time; the 3D's word +0x18; the actor's byte
//! +0x145, life state test and base form's immobile test; a global).
//!
//! Each actor and process slot whose target is one of these (or a typed function of another
//! family) is made as that typed call when it holds exactly that body: the `Actor` vtable
//! (`01084254`) holds `008b70d0` at +0x1e4, `008844f0` at +0x22c, `0043fcd0` at +0x1d0, `0087d770`
//! at +0x26c, `00884560` at +0x230, `0087d750` at +0x4b4 and `0047c850` (false) at +0x21c and
//! +0x360; the `HighProcess` vtable (`01087864`) holds `00602150` at +0x1b8,
//! `008d8540` at +0x40c, `008d83e0` at +0x20c, `009002b0` at +0x398 and `009076a0` at +0x30. The
//! process slots 0x22c (`007fa950`, every class: the ai queries family's typed call), 0x6b8
//! (`008d9300`, `00acbb70`), 0x3e4 (`008da230`, `00acb7e0`) and 0x454 (`00915d40`) are answered
//! in place. Any other target goes through the slot. The one-load callees are done in place (the
//! process at +0x68, its level at +0x28, the base form at +0x20, the parent cell at +0x40, the
//! extra data list at +0x44, a setting's value at +4, the frame time at the timer's +0xc, the VATS
//! state's +8, the empty profiling call `00483710`).
//!
//! **Threads and floats.** `00886360` runs on main (the middle-high level) and on AI thread 1 (the
//! high level); `00888070` on AI thread 1; the actor values on every thread. The floats are moved
//! (a load that quiets a signalling NaN where the exe loads with `FLD`), compared, or one float
//! operation on two floats stored as a float (the timers less the frame time, the VATS scale, the
//! modified actor value's sum), which is the exe's result at either precision. Two computed values
//! depend on the thread's precision and follow the float rule (`crate::native`): the dead body's
//! wait added to the hour counter before the compare, and the animation's time in milliseconds
//! before its 64-bit truncation: each one x87 operation at the running thread's precision with one
//! rounding (`x87_add`, `x87_mul`).

use super::middle_low_process::{calendar_day, current_package, procedure};
use super::{
    actor_core_values, actor_dialogue, actor_mover, actor_p3, actor_packages, movement, word_as,
    FAMILY,
};
use crate::{cell_refs, dispatch, extra_data, forms, slot_target};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{fistp_chop, fistp_chop64, x87_add, x87_mul, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The frame timer (its float at +0xc: `0084d030`) and the calendar.
const FRAME_TIMER: u32 = 0x011f_6394;
const CALENDAR: u32 = 0x011d_e7b8;
/// The VATS state (its mode at +8: `0044ddc0`), its target and its time multiplier (`009c8d60`).
const VATS_STATE: u32 = 0x011f_2250;
const VATS_TARGET: u32 = 0x011f_21cc;
const VATS_MULTIPLIER: u32 = 0x009c_8d60;
/// Actor fields: the process (+0x68), `bProcessMe` (+0xbc), the killer (+0xc0), the dead-body
/// timers (+0xc8, +0xcc), `bDeadFlag` (+0x118), the swimming byte (+0x14d), the action value and
/// its timer (+0x150, +0x154), the track flag (+0x15d), the container reset byte (+0x175) and the
/// mover (+0x190).
const PROCESS: u32 = 0x68;
const PROCESS_ME: u32 = 0xbc;
const KILLER: u32 = 0xc0;
const DEAD_BODY_TIMER: u32 = 0xc8;
const DEAD_BODY_ALARM: u32 = 0xcc;
const DEAD_FLAG: u32 = 0x118;
const SWIMMING: u32 = 0x14d;
const ACTION_VALUE: u32 = 0x150;
const ACTION_TIMER: u32 = 0x154;
const ROTATE_TO_TRACK: u32 = 0x15d;
const CONTAINER_RESET: u32 = 0x175;
const MOVER: u32 = 0x190;
/// The actor value owner inside the actor (+0xa4).
const VALUE_OWNER: u32 = 0xa4;

/// The known bodies of the slots answered in place or made as typed calls.
const ACTOR_ANIMATION: u32 = 0x008b_70d0;
const IN_STATE: u32 = 0x0088_44f0;
const REFERENCE_3D: u32 = 0x0043_fcd0;
const BYTE_145: u32 = 0x0087_d770;
const KNOCKED: u32 = 0x0088_4560;
const BASE_IMMOBILE: u32 = 0x0087_d750;
const ANSWERS_FALSE: u32 = 0x0047_c850;
/// `HighProcess::Update3dModel` (its slot 0x464) and the other classes' `004534f0` there.
const UPDATE_3D_MODEL: u32 = 0x008f_69e0;
const NOTHING_ONE_WORD: u32 = 0x0045_34f0;
const ANSWERS_ZERO: u32 = 0x00ac_bb70;
const LOCATION_ON_REFERENCE: u32 = 0x008a_e4c0;
const PROCESS_ANIMATION: u32 = 0x0060_2150;
const PROCESS_KNOCK_STATE: u32 = 0x008d_8540;
const RUN_ONCE_PACKAGE: u32 = 0x008d_83e0;
const PROCESS_ACTOR_VALUE: u32 = 0x0090_02b0;
const PROCESSED_DAY: u32 = 0x0090_76a0;
const LIP_SYNCH_ANIM_BODY: u32 = 0x008d_8920;
const LIP_SYNCH_START_BODY: u32 = 0x008d_8940;
const SET_LIP_SYNCH_START_BODY: u32 = 0x0087_d7d0;
const IS_RUNNING_RUN_ONCE: u32 = 0x008d_8310;
const MOVE_MODE: u32 = 0x009d_db70;
/// The process's creature lip-sync animation (+0x1a0) and its start time (+0x1a4).
const LIP_SYNCH_ANIM: u32 = 0x1a0;
const LIP_SYNCH_START: u32 = 0x1a4;

/// A setting's value (`0043d4d0`, `00403e20`, `00408d60`: the word after the setting's own; the
/// settings here are the exe's, never null).
fn setting(setting: u32) -> u32 {
    setting.wrapping_add(4)
}

/// The process of an actor (`008d8520`, its word at +0x68).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// A process's level (`0045cd60`, its word at +0x28).
fn level_of(e: &Engine, process: u32) -> u32 {
    e.mem.u32(process.wrapping_add(0x28))
}

/// The actor's life state (`004f8960`, its word at +0x108).
fn life_state(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(0x108))
}

/// The actor's combat byte (`00493bb0`, its byte at +0x104).
fn in_combat(e: &Engine, actor: u32) -> bool {
    e.mem.u8(actor.wrapping_add(0x104)) != 0
}

/// The frame time (`0084d030`: `FLD` of the timer's +0xc, a signalling NaN quieted).
fn frame_time(e: &Engine) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(FRAME_TIMER + 0xc)))
}

/// Whether VATS (its mode 4) is playing this actor's part.
fn vats_target(e: &Engine, actor: u32) -> bool {
    e.mem.u32(VATS_STATE + 8) == 4 && actor == e.mem.u32(VATS_TARGET)
}

/// `value` scaled by VATS' time multiplier when VATS is playing the actor's part (`FMUL dword` of
/// two floats, stored as a float: the same at either precision).
fn vats_scaled(e: &mut Engine, actor: u32, value: f32) -> f32 {
    if vats_target(e, actor) {
        let multiplier = e.call(VATS_MULTIPLIER, &args![VATS_STATE]).f32();
        multiplier * value
    } else {
        value
    }
}

/// The actor's slot 0x22c with `exclude_six` (its life state test): `008844f0` as a typed call.
pub(super) fn in_state(e: &mut Engine, actor: u32, exclude_six: bool) -> bool {
    if slot_target(e, actor, 0x22c) == IN_STATE {
        typed_call!(
            dispatch::FAMILY,
            0x0088_44f0,
            dispatch::refs::in_state(e, Ptr::new(actor), exclude_six)
        )
    } else {
        e.vcall(actor, 0x22c, &args![u32::from(exclude_six)]).bool()
    }
}

/// The actor's 3D (slot 0x1d0): `0043fcd0` as a typed call.
pub(super) fn reference_3d(e: &mut Engine, actor: u32) -> u32 {
    if slot_target(e, actor, 0x1d0) == REFERENCE_3D {
        typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, Ptr::new(actor))
        )
        .addr()
    } else {
        e.vcall(actor, 0x1d0, &[]).u32()
    }
}

/// The actor's animation (slot 0x1e4): [`actor_animation`] as a typed call.
pub(super) fn animation_of(e: &mut Engine, actor: u32) -> u32 {
    if slot_target(e, actor, 0x1e4) == ACTOR_ANIMATION {
        typed_call!(FAMILY, 0x008b_70d0, actor_animation(e, Ptr::new(actor)))
    } else {
        e.vcall(actor, 0x1e4, &[]).u32()
    }
}

/// The actor's slot 0x21c (false in place when it holds `0047c850`).
pub(super) fn slot_21c(e: &mut Engine, actor: u32) -> bool {
    slot_target(e, actor, 0x21c) != ANSWERS_FALSE && e.vcall(actor, 0x21c, &[]).bool()
}

/// The actor's slot 0x360 (false in place when it holds `0047c850`).
fn slot_360(e: &mut Engine, actor: u32) -> bool {
    slot_target(e, actor, 0x360) != ANSWERS_FALSE && e.vcall(actor, 0x360, &[]).bool()
}

/// The actor's position (slot 0x1f4): `008ae4c0` as a typed call.
pub(super) fn position_of(e: &mut Engine, actor: u32) -> u32 {
    if slot_target(e, actor, 0x1f4) == LOCATION_ON_REFERENCE {
        typed_call!(
            dispatch::FAMILY,
            0x008a_e4c0,
            dispatch::refs::location_on_reference(e, Ptr::new(actor))
        )
    } else {
        e.vcall(actor, 0x1f4, &[]).u32()
    }
}

/// The day the process last processed (its slot 0x30): `LowProcess::GetProcessedDay` in place
/// (bits 0-8 of its date, +0x24) when the slot holds it.
fn processed_day(e: &mut Engine, process: u32) -> u32 {
    if slot_target(e, process, 0x30) == PROCESSED_DAY {
        e.mem.u32(process.wrapping_add(0x24)) & 0x1ff
    } else {
        e.vcall(process, 0x30, &[]).u32()
    }
}

/// The calendar's day (`00867d60`, this family's).
fn day(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x0086_7d60, calendar_day(e, Ptr::new(CALENDAR)))
}

/// `PlayerCharacter::IsSleepingorResting` (`0094df60`) of the player.
fn player_sleeping(e: &mut Engine, player: u32) -> bool {
    movement::sleeping(e, player)
}

// ---- The one-load getters -------------------------------------------------------------------

// Typed from 008d83e0
/// The run-once package's first word (`thiscall(process)`: `00559450` of the package embedded at
/// +0xe4, its word 0). `00559450` carries JIP LN's null check (a null `this` answers 0); this
/// `this` is a process plus 0xe4, never null.
pub fn run_once_package(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0xe4))
}

// Typed from 008d8480
/// `MiddleHighProcess::GetCharController` (Xbox PDB): the controller the pointer at +0x138 holds
/// (`00559450`, in place; its JIP LN null check never applies: the `this` is a process plus
/// 0x138, never null).
pub fn process_char_controller(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x138))
}

// Typed from 008d8540
/// `MiddleHighProcess::GetKnockState` (Xbox PDB): the signed byte at +0x13c (`MOVSX`).
pub fn knock_state(e: &mut Engine, this: Ptr) -> i32 {
    i32::from(e.mem.i8(this.addr().wrapping_add(0x13c)))
}

// Typed from 008d8800
/// `MiddleHighProcess::GetAttachedArrowList` (Xbox PDB): the word at +0x1ac.
pub fn attached_arrow_list(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x1ac))
}

// Typed from 00602150
/// `MiddleHighProcess::GetAnimation` (Xbox PDB): the word at +0x1c0.
pub fn process_animation(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x1c0))
}

// Typed from 009611e0
/// The word at +0x18 (an actor's 3D, in the animation step).
pub fn word_at_18(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x18))
}

// Typed from 008041a0
/// `LowProcess::GetGenericLocation` (Xbox PDB): the word at +0x44.
pub fn generic_location(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x44))
}

// Typed from 00887a00
/// The global word at `011c6260` (no `this`): the collision key `00886cb0`'s second re-sync pass
/// looks the actor's 3D up by.
pub fn second_collision_key(e: &mut Engine) -> u32 {
    e.mem.u32(0x011c_6260)
}

// Typed from 0087d770
/// The actor's byte at +0x145 (`AL`; the actor's slot 0x26c).
pub fn byte_at_145(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x145))
}

// Typed from 008d8920
/// `MiddleHighProcess::GetCreatureLipSynchAnim` (Xbox PDB; the process's slot 0x748): the word at
/// +0x1a0.
pub fn lip_synch_anim(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(LIP_SYNCH_ANIM))
}

// Typed from 008d8940
/// `MiddleHighProcess::GetCreatureLipSynchStartTime` (Xbox PDB; slot 0x750): the word at +0x1a4.
pub fn lip_synch_start_time(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(LIP_SYNCH_START))
}

// Typed from 0087d7d0
/// `MiddleHighProcess::SetCreatureLipSynchStartTime` (Xbox PDB; slot 0x74c, `RET 4`): the word at
/// +0x1a4 set.
pub fn set_lip_synch_start_time(e: &mut Engine, this: Ptr, value: u32) {
    e.mem
        .set_u32(this.addr().wrapping_add(LIP_SYNCH_START), value);
}

// Typed from 008d8310
/// `MiddleHighProcess::IsRunningRunOnce` (Xbox PDB; slot 0x35c): whether its slot 0x20c answers
/// (the run-once package's word at +0xe4 in place when the slot holds `008d83e0`).
pub fn is_running_run_once(e: &mut Engine, this: Ptr) -> bool {
    let process = this.addr();
    if slot_target(e, process, 0x20c) == RUN_ONCE_PACKAGE {
        e.mem.u32(process.wrapping_add(0xe4)) != 0
    } else {
        e.vcall(process, 0x20c, &[]).u32() != 0
    }
}

// Typed from 0087d6a0
/// Whether the actor's life state (`004f8960`, its word at +0x108, in place) is 1.
pub fn life_state_is_1(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x108)) == 1
}

// Typed from 0087d750
/// `TESActorBase::IsImmobile` (`005f0c80`, the forms family's) of the reference's base form
/// (`004181e0`, its word at +0x20, in place); the actor's slot 0x4b4.
pub fn base_is_immobile(e: &mut Engine, this: Ptr) -> bool {
    let base = e.mem.u32(this.addr().wrapping_add(0x20));
    typed_call!(
        forms::FAMILY,
        0x005f_0c80,
        forms::actor_base::is_immobile(e, base)
    )
}

// ---- The process getters behind a slot ------------------------------------------------------

// Typed from 008b70d0
/// `Actor::GetAnimation` (Xbox PDB; the actor's slot 0x1e4): its process's animation (the
/// process's slot 0x1b8, `00602150` in place when it holds it), or 0 without a process.
pub fn actor_animation(e: &mut Engine, this: Ptr) -> u32 {
    let process = process_of(e, this.addr());
    if process == 0 {
        0
    } else if slot_target(e, process, 0x1b8) == PROCESS_ANIMATION {
        e.mem.u32(process.wrapping_add(0x1c0))
    } else {
        e.vcall(process, 0x1b8, &[]).u32()
    }
}

// Typed from 00884560
/// Whether the actor has a process whose knock state (its slot 0x40c, `008d8540` in place when it
/// holds it) is not 0; the actor's slot 0x230.
pub fn knocked(e: &mut Engine, this: Ptr) -> bool {
    let process = process_of(e, this.addr());
    if process == 0 {
        return false;
    }
    if slot_target(e, process, 0x40c) == PROCESS_KNOCK_STATE {
        e.mem.u8(process.wrapping_add(0x13c)) != 0
    } else {
        e.vcall(process, 0x40c, &[]).u32() != 0
    }
}

// Typed from 0091eec0
/// `MiddleHighProcess::GetPackageThatIsRunning` (Xbox PDB; the process's slot 0x27c): its slot
/// 0x20c's answer when that is not 0 (asked again for the answer), else its slot 0x22c's. With
/// the run-once package's getter (`008d83e0`) in the slot, its word is read once.
pub fn package_that_is_running(e: &mut Engine, this: Ptr) -> u32 {
    let process = this.addr();
    let running = if slot_target(e, process, 0x20c) == RUN_ONCE_PACKAGE {
        e.mem.u32(process.wrapping_add(0xe4))
    } else {
        match e.vcall(process, 0x20c, &[]).u32() {
            0 => 0,
            _ => e.vcall(process, 0x20c, &[]).u32(),
        }
    };
    if running != 0 {
        running
    } else {
        current_package(e, process)
    }
}

// Typed from 008846e0
/// The actor mover's flags (its slot 0x20: `ActorMover`'s [`move_mode`] as a typed call when it
/// holds it), 0 without a mover (+0x190).
pub fn mover_flags(e: &mut Engine, this: Ptr) -> u32 {
    match e.mem.u32(this.addr().wrapping_add(MOVER)) {
        0 => 0,
        mover if slot_target(e, mover, 0x20) == MOVE_MODE => {
            typed_call!(FAMILY, 0x009d_db70, move_mode(e, Ptr::new(mover)))
        }
        mover => e.vcall(mover, 0x20, &[]).u32(),
    }
}

// Typed from 009ddb70
/// `ActorMover::GetMoveMode` (Xbox PDB): `009dd130` when pathing failed (+0x70), otherwise the
/// cached last valid mode (+0x3c).
pub fn move_mode(e: &mut Engine, this: Ptr) -> u32 {
    if e.mem.u8(this.addr().wrapping_add(0x70)) != 0 {
        typed_call!(
            FAMILY,
            0x009d_d130,
            actor_mover::preferred_high_mode(e, this)
        )
    } else {
        e.mem.u32(this.addr().wrapping_add(0x3c))
    }
}

// Typed from 00884990
/// The actor's swimming byte (+0x14d) set from bit 0x800 of its mover's flags (`008846e0`).
pub fn refresh_swimming(e: &mut Engine, this: Ptr) {
    let flags = typed_call!(FAMILY, 0x0088_46e0, mover_flags(e, this));
    e.mem.set_u8(
        this.addr().wrapping_add(SWIMMING),
        u8::from(flags & 0x800 != 0),
    );
}

// Typed from 008885a0
/// The actor's animation (slot 0x1e4) moved without a world update
/// (`Animation::UpdateMovementNoWorldUpdate`, `004939d0(animation, actor)`) when it has one; the
/// actor's slot 0x350.
pub fn update_movement_no_world_update(e: &mut Engine, this: Ptr) {
    let animation = animation_of(e, this.addr());
    if animation != 0 {
        e.call(0x0049_39d0, &args![animation, this]);
    }
}

// ---- The actor values -----------------------------------------------------------------------

/// The actor an actor value owner (the actor's +0xa4) belongs to.
fn owner_actor(owner: Ptr) -> u32 {
    owner.addr().wrapping_sub(VALUE_OWNER)
}

// Typed from 00880580
/// An actor value (`thiscall(owner, index)`, `RET 4`; the owner is the actor's +0xa4): with a
/// process, the process's slot 0x398 with (the base form, `index`, the actor), `HighProcess`'
/// [`high_process_actor_value`] as a typed call when it holds it; without, the owner's own slot 0
/// with `index`.
pub fn actor_value(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let actor = owner_actor(this);
    let process = process_of(e, actor);
    if process == 0 {
        return e.vcall(this.addr(), 0, &args![index]).u32();
    }
    let base = e.mem.u32(actor.wrapping_add(0x20));
    if slot_target(e, process, 0x398) == PROCESS_ACTOR_VALUE {
        typed_call!(
            FAMILY,
            0x0090_02b0,
            high_process_actor_value(e, Ptr::new(process), base, index, actor)
        ) as u32
    } else {
        e.vcall(process, 0x398, &args![base, index, actor]).u32()
    }
}

// Typed from 008805f0
/// An actor value as a float (`thiscall(owner, index)`, `RET 4`): with a process, its slot 0x39c's
/// answer with (the base form, `index`, the actor), left in `ST0` as it came; without, the owner's
/// slot 0 (an integer, `FILD`).
pub fn actor_value_float(e: &mut Engine, this: Ptr, index: u32) -> f64 {
    let actor = owner_actor(this);
    let process = process_of(e, actor);
    if process == 0 {
        return f64::from(e.vcall(this.addr(), 0, &args![index]).i32());
    }
    let base = e.mem.u32(actor.wrapping_add(0x20));
    e.vcall(process, 0x39c, &args![base, index, actor]).f64()
}

// Typed from 009002b0
/// `HighProcess::GetActorValue` (Xbox PDB; `thiscall(process, base, index, actor)`, `RET 0xc`):
/// its slot 0x39c's answer with the three words, stored as a float, rounded down (`00404040`: the
/// float less its truncation compared with 0.0, one less when below, stored as a float again) and
/// truncated (`_ftol2`). With SSE2 (the C runtime's `__sse2_available`, set on every machine the
/// game runs on) both are in place, `_ftol2` being `_ftol2_sse`'s `CVTTSD2SI`; without, the floor
/// goes by address and the truncation is the CRT family's `_ftol2` (its x87 body).
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe: below or unordered.
pub fn high_process_actor_value(
    e: &mut Engine,
    this: Ptr,
    base: u32,
    index: u32,
    actor: u32,
) -> i32 {
    let value = e
        .vcall(this.addr(), 0x39c, &args![base, index, actor])
        .f32();
    if e.mem.u32(SSE2_AVAILABLE) == 0 {
        let floor = e.call(0x0040_4040, &args![value]).f64();
        let whole = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, floor)
        );
        return crate::crt::low_word(whole) as i32;
    }
    // `00404040`: `00404090` truncates (`_ftol2`) and loads it back (`FILD`), stored as a float;
    // `value - truncated` (a float operation on two floats) below 0.0 or unordered (`TEST AH, 1`:
    // C0) takes one off (rounded once to a float at either precision).
    let value = f32::from_bits(x87_quiet_bits(value.to_bits()));
    let truncated = f32_of(fistp_chop(f64::from(value)));
    let floor = if !(value - truncated >= 0.0) {
        crate::native::to_float(f64::from(truncated) - 1.0)
    } else {
        truncated
    };
    fistp_chop(f64::from(floor))
}

/// The C runtime's `__sse2_available` (`_ftol2` takes its SSE2 path when it is set).
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;

/// An integer stored as a float (`FILD`, `FSTP dword`: rounded to the nearest float).
fn f32_of(value: i32) -> f32 {
    crate::native::to_float(f64::from(value))
}

// Typed from 008803a0
/// The actor value once the modifiers apply (`thiscall(owner, index)`, `RET 4`): the base form's
/// component (+0x100) slot 8 gives the base (an integer stored as a float), the actor's slot 0x48c
/// the modifier (stored as a float) and a flag. A flagged value that is not a stat (`0047f060`)
/// is the modifier; with the actor's slot 0x21c true and the value's flag 0x1000 (`00406d70`), the
/// base; without the flag 0x800, the actor's slot 0x360, the flag 0x80 or (`00566950` and index
/// 0x10), the base. Otherwise a flagged stat takes the modifier as its base, and `0066ed60(owner
/// or 0, index, &result)` decides: false gives the base; true gives the result, plus the base with
/// the flag 0x40 or the modifier's flag.
pub fn actor_value_modified(e: &mut Engine, this: Ptr, index: u32) -> f32 {
    let actor = owner_actor(this);
    let component = e.mem.u32(actor.wrapping_add(0x20)).wrapping_add(0x100);
    let mut base = f32_of(e.vcall(component, 8, &args![index]).i32());
    let (modifier, flagged) = e.with_stack(4, |e, flag| {
        e.mem.set_u8(flag.addr(), 0);
        let modifier = e.vcall(actor, 0x48c, &args![index, flag]).f32();
        (modifier, e.mem.u8(flag.addr()) != 0)
    });
    let modifier = f32::from_bits(x87_quiet_bits(modifier.to_bits()));
    #[allow(clippy::cast_possible_wrap)]
    let is_stat = |e: &mut Engine| {
        typed_call!(
            forms::FAMILY,
            0x0047_f060,
            forms::ai_form::is_skill(e, index as i32)
        )
    };
    let has = |e: &mut Engine, flag: u32| e.call(0x0040_6d70, &args![index, flag]).bool();
    if flagged && !is_stat(e) {
        return modifier;
    }
    if slot_21c(e, actor) && has(e, 0x1000) {
        return base;
    }
    let combine = has(e, 0x800)
        || slot_360(e, actor)
        || has(e, 0x80)
        || ((typed_call!(
            FAMILY,
            0x0056_6950,
            movement::force_next_update(e, Ptr::new(actor))
        ) != 0)
            && index == 0x10);
    if !combine {
        return base;
    }
    if flagged && is_stat(e) {
        base = modifier;
    }
    let owner = if actor == 0 { 0 } else { this.addr() };
    let (accepted, result) = e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), 0);
        let accepted = e.call(0x0066_ed60, &args![owner, index, cell]).bool();
        (accepted, e.mem.f32(cell.addr()))
    });
    if !accepted {
        return base;
    }
    if has(e, 0x40) || flagged {
        // `FLD`, `FADD dword`, `FSTP dword`: one float operation on two floats.
        let sum = f32::from_bits(x87_quiet_bits(result.to_bits())) + base;
        return sum;
    }
    f32::from_bits(x87_quiet_bits(result.to_bits()))
}

// Typed from 00884690
/// Whether a base form's data (`this`) lacks the flag 0x4000000 (`00461580(this, flag)`).
pub fn base_allows_knock_down(e: &mut Engine, this: Ptr) -> bool {
    !e.call(0x0046_1580, &args![this, 0x0400_0000u32]).bool()
}

// Typed from 008846c0
/// Whether the `u16` at +0x122 is not 0xff.
pub fn word_122_set(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u16(this.addr().wrapping_add(0x122)) != 0xff
}

// Typed from 008845a0
/// `Actor::CanKnockDown` (Xbox PDB): false when the actor's slot 0x22c(1) or slot 0x4b4 is true,
/// its base form's data forbids it ([`base_allows_knock_down`]), its process's slot 0x3e4 is 9 or
/// 0x11 (asked again for the second), or its animation (slot 0x1e4, asked again) passes
/// [`word_122_set`].
pub fn can_knock_down(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if in_state(e, actor, true) {
        return false;
    }
    let immobile = if slot_target(e, actor, 0x4b4) == BASE_IMMOBILE {
        typed_call!(FAMILY, 0x0087_d750, base_is_immobile(e, this))
    } else {
        e.vcall(actor, 0x4b4, &[]).bool()
    };
    if immobile {
        return false;
    }
    let data = e.mem.u32(actor.wrapping_add(0x20)).wrapping_add(0x30);
    if !typed_call!(
        FAMILY,
        0x0088_4690,
        base_allows_knock_down(e, Ptr::new(data))
    ) {
        return false;
    }
    let process = process_of(e, actor);
    if process != 0 {
        if anim_action_of(e, process) == 9 {
            return false;
        }
        let process = process_of(e, actor);
        if anim_action_of(e, process) == 0x11 {
            return false;
        }
    }
    if animation_of(e, actor) != 0 {
        let animation = animation_of(e, actor);
        if typed_call!(FAMILY, 0x0088_46c0, word_122_set(e, Ptr::new(animation))) {
            return false;
        }
    }
    true
}

// ---- The per-frame bodies -------------------------------------------------------------------

/// The tail `00887b90` and `00886360` share: the reference moved to its cell's world space
/// (`MoveRefToNewSpace(actor, 0, worldspace)`, `00573800`) when its position (slot 0x1f4, copied)
/// is outside its parent cell (+0x40), an exterior (`00425fd0` false) that does not contain it
/// (`00550200` with the copy's address).
fn move_out_of_cell(e: &mut Engine, actor: u32) {
    let cell = e.mem.u32(actor.wrapping_add(0x40));
    let position = position_of(e, actor);
    let copy = [
        e.mem.u32(position),
        e.mem.u32(position.wrapping_add(4)),
        e.mem.u32(position.wrapping_add(8)),
    ];
    if cell == 0 || e.call(0x0042_5fd0, &args![cell]).bool() {
        return;
    }
    let inside = e.with_stack(12, |e, at| {
        for (i, word) in (0u32..).zip(copy) {
            e.mem.set_u32(at.addr() + 4 * i, word);
        }
        e.call(0x0055_0200, &args![cell, at]).bool()
    });
    if !inside {
        let world_space = typed_call!(
            cell_refs::FAMILY,
            0x0054_ddd0,
            cell_refs::cell_members::world_space(e, cell)
        );
        e.call(0x0057_3800, &args![actor, 0u32, world_space]);
    }
}

// Typed from 00887b90
/// The step of an actor that is not the player (`thiscall(actor, time, unused)`, `RET 8`): none
/// for a reference with the form flag 0x200000 (`00576d30`); the time (quieted, scaled for VATS);
/// with a process and the menu 0x3f0 not shown (`00702680(0x3f0, 0)`), the process's slot 0x464
/// with the actor (`HighProcess::Update3dModel` as a typed call, nothing for `004534f0`) and, when
/// its muzzle flash (slot 0x6b8) is there, `MuzzleFlash::Update(flash, time, actor)` (a typed
/// call); a reference with a base form gets [`move_out_of_cell`]; a process at level 0 gets
/// `HighProcess::FadeUpdate(process, actor)` (a typed call).
pub fn non_player_step(e: &mut Engine, this: Ptr, time: f32, _unused: u32) {
    let actor = this.addr();
    let time = f32::from_bits(x87_quiet_bits(time.to_bits()));
    if typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, actor)) {
        return;
    }
    let time = vats_scaled(e, actor, time);
    if process_of(e, actor) != 0 && !e.call(0x0070_2680, &args![0x3f0u32, 0u32]).bool() {
        let process = process_of(e, actor);
        // `HighProcess::Update3dModel` as a typed call; the other classes' `004534f0` does nothing.
        match slot_target(e, process, 0x464) {
            UPDATE_3D_MODEL => typed_call!(
                FAMILY,
                0x008f_69e0,
                super::actor_step::update_3d_model(e, Ptr::new(process), Ptr::new(actor))
            ),
            NOTHING_ONE_WORD => {}
            _ => {
                e.vcall(process, 0x464, &args![actor]);
            }
        }
        let process = process_of(e, actor);
        if flash_of(e, process) != 0 {
            let process = process_of(e, actor);
            let flash = flash_of(e, process);
            typed_call!(
                FAMILY,
                0x009b_b080,
                super::actor_step::flash_update(e, Ptr::new(flash), time, Ptr::new(actor))
            );
        }
    }
    if e.mem.u32(actor.wrapping_add(0x20)) != 0 {
        move_out_of_cell(e, actor);
    }
    let process = process_of(e, actor);
    if process != 0 && level_of(e, process) == 0 {
        typed_call!(
            FAMILY,
            0x008f_ec10,
            super::actor_step::fade_update(e, Ptr::new(process), actor)
        );
    }
}

// Typed from 00886360
/// The actor's update with the frame time (`thiscall(actor, time)`, `RET 4`; the actor's slot
/// 0x25c): none for an actor with the form flag 0x800 or without `bProcessMe`. Its slot 0x140,
/// the track flag (+0x15d) from `008a40e0(actor, 0)`; the frame time (scaled for VATS) runs the
/// action timer down (positive only; otherwise the action value is cleared). With a process and
/// its slot 0x22c(0) false, a new day (the process's slot 0x30 against the calendar's, signed)
/// resets a merchant's container once, in the reset months; the same day clears the reset byte.
/// A process above level 0, or the player sleeping, gets the timed update (`008b3230`: the time,
/// the sleep update time while the player sleeps, 0.0 in combat) and `Actor::UpdateMagic(0, 0)`.
/// Then a dead or unprocessed actor gets [`dead_body_step`]; a living one [`package_step`]. Mode 1
/// at level 0 updates the magic unless the combat test holds; a reference with a base form that
/// is not the player, above level 0, gets [`move_out_of_cell`].
pub fn update(e: &mut Engine, this: Ptr, time: f32) {
    let actor = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
        || e.mem.u8(actor.wrapping_add(PROCESS_ME)) == 0
    {
        return;
    }
    let player = e.mem.u32(PLAYER);
    e.vcall(actor, 0x140, &[]);
    let rotate = typed_call!(
        FAMILY,
        0x008a_40e0,
        actor_p3::fn_008a40e0(e, Ptr::new(actor), 0u32)
    );
    e.mem.set_u8(actor.wrapping_add(ROTATE_TO_TRACK), rotate);
    let step = frame_time(e);
    let step = vats_scaled(e, actor, step);
    // `TEST AH, 0x41`: only a positive timer (not a NaN) runs down.
    let timer = e.mem.f32(actor.wrapping_add(ACTION_TIMER));
    if timer > 0.0 {
        e.mem
            .set_f32(actor.wrapping_add(ACTION_TIMER), timer - step);
    } else {
        e.mem.set_u32(actor.wrapping_add(ACTION_VALUE), 0);
    }
    if process_of(e, actor) != 0 && !in_state(e, actor, false) {
        let process = process_of(e, actor);
        let stored = processed_day(e, process);
        // `MOVSX`: the calendar's day as a signed byte.
        let today = i32::from(day(e).to_le_bytes()[0] as i8) as u32;
        if stored == today {
            e.mem.set_u8(actor.wrapping_add(CONTAINER_RESET), 0);
        } else {
            if e.mem.u8(actor.wrapping_add(CONTAINER_RESET)) == 0 {
                reset_merchant_container(e, actor);
            }
            e.mem.set_u8(actor.wrapping_add(CONTAINER_RESET), 1);
        }
    }
    let process = process_of(e, actor);
    if level_of(e, process) != 0 || player_sleeping(e, player) {
        let mut timed = f32::from_bits(x87_quiet_bits(time.to_bits()));
        if player_sleeping(e, player) {
            timed = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0108_4838)));
        } else if in_combat(e, actor) {
            timed = 0.0;
        }
        typed_call!(
            FAMILY,
            0x008b_3230,
            super::actor_update::timed_update(e, Ptr::new(actor), timed)
        );
        typed_call!(
            FAMILY,
            0x008c_3c40,
            super::actor_update::update_magic(e, Ptr::new(actor), false, false)
        );
    }
    let unprocessed = in_state(e, actor, false)
        || e.mem.u8(actor.wrapping_add(DEAD_FLAG)) != 0
        || e.mem.u8(0x011f_1220) == 0
        || life_state(e, actor) == 6;
    if unprocessed {
        if in_state(e, actor, false) {
            dead_body_step(e, actor, player, step);
        }
    } else {
        package_step(e, actor, player, time);
    }
    // Mode 1 at level 0: the magic again unless `0047c850` holds of the object at `011de45c`; it is
    // `XOR AL, AL` (a direct call, not a slot), so never.
    if e.mem.u32(setting(0x011c_3ea4)) == 1 {
        let process = process_of(e, actor);
        if level_of(e, process) == 0 {
            typed_call!(
                FAMILY,
                0x008c_3c40,
                super::actor_update::update_magic(e, Ptr::new(actor), false, false)
            );
        }
    }
    if actor != player && e.mem.u32(actor.wrapping_add(0x20)) != 0 {
        let process = process_of(e, actor);
        if level_of(e, process) != 0 {
            move_out_of_cell(e, actor);
        }
    }
}

/// The merchant's container of a new day (`00886360`): in the two reset months (the calendar's
/// month, `00867ef0`, against the settings `011d058c` and `011d0c3c`, the second only asked when
/// the first differs) the merchant container extra (`00421400` on the extra data list, +0x44) gets
/// its slot 0x208 with the negated `0056ae60` test.
fn reset_merchant_container(e: &mut Engine, actor: u32) {
    let month = e.call(0x0086_7ef0, &args![CALENDAR]).u32();
    let matches =
        month == e.mem.u32(setting(0x011d_058c)) || month == e.mem.u32(setting(0x011d_0c3c));
    if !matches {
        return;
    }
    let merchant = typed_call!(
        extra_data::FAMILY,
        0x0042_1400,
        extra_data::followers::merchant_container(e, actor.wrapping_add(0x44))
    );
    if merchant != 0 {
        let flag = typed_call!(
            cell_refs::FAMILY,
            0x0056_ae60,
            cell_refs::refr_members::base_respawns(e, merchant)
        );
        e.vcall(merchant, 0x208, &args![u32::from(!flag)]);
    }
}

/// The part of [`update`] for a dead or unprocessed actor: not in life state 1, the process's
/// slot 0x28, both dead-body timers run down by the step; an alarm no longer positive (not a NaN)
/// tells the player's process (its slot 0xfc with the player, the position and 1, 4, 0) when the
/// player killed it and the player's process has not seen it (slot 0xf8), then starts again from
/// the float at `01017718`. In life state 1, an essential (`0087f3d0`) actor with the setting at
/// `011e0888` gets its slot 0x324(0, 0, 1), else the process's slot 0x10. Then a non-essential
/// actor with `0087f4a0` whose cell is not loaded (`004511e0`) and whose process's wait (slot
/// 0x69c, asked again) is not 0.0 (a NaN is not) goes onto the temporary change list once the hour
/// counter (`011ca160`'s value) plus the wait is below the calendar's hours (`00867e30`).
fn dead_body_step(e: &mut Engine, actor: u32, player: u32, step: f32) {
    if life_state(e, actor) != 1 {
        let process = process_of(e, actor);
        e.vcall(process, 0x28, &[]);
        let timer = e.mem.f32(actor.wrapping_add(DEAD_BODY_TIMER));
        e.mem
            .set_f32(actor.wrapping_add(DEAD_BODY_TIMER), timer - step);
        let alarm = e.mem.f32(actor.wrapping_add(DEAD_BODY_ALARM)) - step;
        e.mem.set_f32(actor.wrapping_add(DEAD_BODY_ALARM), alarm);
        if alarm <= 0.0 {
            if e.mem.u32(actor.wrapping_add(KILLER)) == player {
                let told = process_of(e, player);
                if e.vcall(told, 0xf8, &args![player]).u32() == 0 {
                    let told = process_of(e, player);
                    let position = position_of(e, actor);
                    let (x, y, z) = (
                        e.mem.u32(position),
                        e.mem.u32(position.wrapping_add(4)),
                        e.mem.u32(position.wrapping_add(8)),
                    );
                    e.vcall(told, 0xfc, &args![player, x, y, z, 1u32, 4u32, 0u32]);
                }
            }
            let reset = x87_quiet_bits(e.mem.u32(0x0101_7718));
            e.mem.set_u32(actor.wrapping_add(DEAD_BODY_ALARM), reset);
        }
    } else {
        let essential_setting = e.mem.u8(setting(0x011e_0888)) != 0;
        if essential_setting && e.call(0x0087_f3d0, &args![actor]).bool() {
            e.vcall(actor, 0x324, &args![0u32, 0u32, 1u32]);
        } else {
            let process = process_of(e, actor);
            e.vcall(process, 0x10, &args![actor]);
        }
    }
    if e.call(0x0087_f3d0, &args![actor]).bool()
        || !typed_call!(
            FAMILY,
            0x0087_f4a0,
            actor_core_values::base_respawns(e, Ptr::new(actor))
        )
    {
        return;
    }
    let cell = e.mem.u32(actor.wrapping_add(0x40));
    let tes = e.mem.u32(0x011d_ea10);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_11e0,
        crate::cell_refs::attach::is_cell_loaded(e, tes, cell, 0)
    ) {
        return;
    }
    let process = process_of(e, actor);
    if process == 0 {
        return;
    }
    let wait = e.vcall(process, 0x69c, &[]).f64();
    // `TEST AH, 0x44`, `JNP`: equal to 0.0 skips; a NaN goes on.
    if wait == 0.0 {
        return;
    }
    let process = process_of(e, actor);
    let wait = e.vcall(process, 0x69c, &[]).f64();
    let hours = e.mem.u32(setting(0x011c_a160));
    // `FILD qword`, `FADD double` at the thread's precision (one rounding), `FSTP double`.
    let due = x87_add(f64::from(hours), wait);
    let now = e.call(0x0086_7e30, &args![CALENDAR]).u32();
    // `FCOMP`, `TEST AH, 0x41`: the hours above the due time (ordered).
    if f64::from(now) > due {
        typed_call!(
            FAMILY,
            0x0096_e870,
            super::process_lists::add_to_temp_change_list(e, Ptr::new(0x011e_0e80), actor)
        );
    }
}

/// The part of [`update`] for a living, processed actor: with the mover setting (`011df6b0`) on
/// and the process's slot 0x35c false, a mover whose `009dcb90` holds runs `008985d0`; a day other
/// than the process's runs `0042e040` on the extra data list; the slot 0x26c (the byte +0x145 in
/// place when it holds `0087d770`) evaluates the package (`008a6ce0(actor, 1, bResetAI)`); unless
/// the slot 0x230 holds, with interrupt updates on (`011f122c`) or a running package that is an
/// interrupt package (`00678610`), a package other than type 0x1b gets the process's slot 0x10
/// (no time or the player) or slot 0xc with the time. Last the extra data list's day
/// (`0041d7b0` with the calendar's day).
fn package_step(e: &mut Engine, actor: u32, player: u32, time: f32) {
    if e.mem.u8(setting(0x011d_f6b0)) != 0 {
        let process = process_of(e, actor);
        let running = if slot_target(e, process, 0x35c) == IS_RUNNING_RUN_ONCE {
            typed_call!(
                FAMILY,
                0x008d_8310,
                is_running_run_once(e, Ptr::new(process))
            )
        } else {
            e.vcall(process, 0x35c, &[]).bool()
        };
        if !running {
            let mover = e.mem.u32(actor.wrapping_add(MOVER));
            if mover != 0
                && typed_call!(
                    FAMILY,
                    0x009d_cb90,
                    actor_mover::handler_slot_40(e, Ptr::new(mover))
                )
            {
                typed_call!(
                    FAMILY,
                    0x0089_85d0,
                    actor_p3::fn_008985d0(e, Ptr::new(actor))
                );
            }
        }
    }
    let process = process_of(e, actor);
    let stored = processed_day(e, process).to_le_bytes()[0];
    if day(e).to_le_bytes()[0] != stored {
        typed_call!(
            extra_data::FAMILY,
            0x0042_e040,
            extra_data::more_setters::remove_info_general_topic(e, actor.wrapping_add(0x44))
        );
    }
    let evaluate = if slot_target(e, actor, 0x26c) == BYTE_145 {
        e.mem.u8(actor.wrapping_add(0x145)) != 0
    } else {
        e.vcall(actor, 0x26c, &[]).bool()
    };
    if evaluate {
        let reset = e.mem.u8(actor.wrapping_add(0x146));
        typed_call!(
            FAMILY,
            0x008a_6ce0,
            actor_packages::evaluate_package(e, Ptr::new(actor), 1u8, word_as(u32::from(reset)))
        );
    }
    let knocked = if slot_target(e, actor, 0x230) == KNOCKED {
        typed_call!(FAMILY, 0x0088_4560, knocked(e, Ptr::new(actor)))
    } else {
        e.vcall(actor, 0x230, &[]).bool()
    };
    if !knocked {
        let package = |e: &mut Engine| {
            let process = process_of(e, actor);
            current_package(e, process)
        };
        let update = e.mem.u8(0x011f_122c) != 0 || {
            package(e) != 0 && {
                let running = package(e);
                typed_call!(
                    forms::FAMILY,
                    0x0067_8610,
                    forms::package::is_interrupt_package(e, running)
                )
            }
        };
        if update {
            let skip = package(e) != 0 && {
                let running = package(e);
                procedure(e, running) == 0x1b
            };
            if !skip {
                let process = process_of(e, actor);
                // `TEST AH, 0x44`, `JNP`: a zero time (not a NaN) or the player takes slot 0x10.
                if time == 0.0 || actor == player {
                    e.vcall(process, 0x10, &args![actor]);
                } else {
                    let time = x87_quiet_bits(time.to_bits());
                    e.vcall(process, 0xc, &args![actor, time]);
                }
            }
        }
    }
    let today = day(e).to_le_bytes()[0];
    typed_call!(
        extra_data::FAMILY,
        0x0041_d7b0,
        extra_data::packages::prune_run_once_packages(e, actor.wrapping_add(0x44), today as i8)
    );
}

// Typed from 00888070
/// The animation step (`thiscall(actor, time)`, `RET 4`; the actor's slot 0x268) of an actor whose
/// 3D (slot 0x1d0, asked twice) has a word +0x18: `00567050`, the process's slot 0x41c; with the
/// slot 0x21c, an animation that has group 0xe1 (`00494710`) and a process with a creature lip-sync
/// animation (its slot 0x748), its fraction at the count of 33 ms steps the animation's time (in
/// milliseconds, truncated to 64 bits) is past the start time (slot 0x750) goes to `0049bdc0`, and
/// a count past its end clears the process's slots 0x744 and 0x74c. A dying actor with a
/// blend object whose form is not a living character plays its death section once its group 0xe0
/// is there. Then the process's slot 0x740 with the frame time (scaled for VATS), a queued
/// animation (`008b28c0(actor, 0x11, animation)`) when the actor's slot 0x22c(0) is false, its
/// process's slot 0x454 true and the animation has nothing at 4; `Actor::UpdateAnimationMovement`
/// (`008885e0`) and `Actor::PickAnimations(1.0, speed)` with one of the four speed settings.
pub fn animation_step(e: &mut Engine, this: Ptr, time: f32) {
    let actor = this.addr();
    if reference_3d(e, actor) != 0 {
        let skeleton = reference_3d(e, actor);
        if e.mem.u32(skeleton.wrapping_add(0x18)) != 0 {
            animation_body(e, actor, time);
        }
    }
}

/// The milliseconds of an animation's time (`00453700`, its float at +0xd0, in place) times
/// 1000.0 (`FMUL double` at the thread's precision, one rounding), truncated to 64 bits
/// (`FISTP qword` with the chop mode): its low word.
fn milliseconds(e: &Engine, animation: u32) -> u32 {
    let seconds = f64::from(f32::from_bits(x87_quiet_bits(
        e.mem.u32(animation.wrapping_add(0xd0)),
    )));
    let product = x87_mul(seconds, f64::from_bits(e.mem.u64(0x0101_7b70)));
    let [b0, b1, b2, b3, ..] = fistp_chop64(product).to_le_bytes();
    u32::from_le_bytes([b0, b1, b2, b3])
}

/// The body of [`animation_step`] once the 3D's word +0x18 is set.
fn animation_body(e: &mut Engine, actor: u32, time: f32) {
    e.call(0x0056_7050, &args![actor]);
    let process = process_of(e, actor);
    e.vcall(process, 0x41c, &args![actor]);
    let animation = animation_of(e, actor);
    if slot_21c(e, actor)
        && animation != 0
        && e.call(0x0049_4710, &args![animation, 0xe1u32]).bool()
        && process_of(e, actor) != 0
    {
        lip_synch_step(e, actor, animation);
    }
    if e.mem.u8(actor.wrapping_add(DEAD_FLAG)) != 0 && process_of(e, actor) != 0 {
        let collision = typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, Ptr::new(actor))
        )
        .addr();
        if collision != 0 {
            death_section(e, actor, animation);
        }
    }
    let process = process_of(e, actor);
    if process != 0 {
        let step = frame_time(e);
        let step = vats_scaled(e, actor, step);
        e.vcall(process, 0x740, &args![actor, step]);
    }
    if !in_state(e, actor, false) {
        let process = process_of(e, actor);
        if weapon_drawn_of(e, process)
            && animation != 0
            && e.call(0x0049_1040, &args![animation, 4u32]).u32() == 0
        {
            typed_call!(
                FAMILY,
                0x008b_28c0,
                actor_dialogue::play_anim_group(e, Ptr::new(actor), 0x11u32, Ptr::new(animation))
            );
        }
    }
    let time = x87_quiet_bits(time.to_bits());
    e.call(0x0088_85e0, &args![actor, animation, time]);
    let flagged = slot_21c(e, actor);
    let combat = in_combat(e, actor);
    let speed_setting = match (flagged, combat) {
        (false, true) => 0x011f_2ac4,
        (false, false) => 0x011f_2ad8,
        (true, true) => 0x011f_2b10,
        (true, false) => 0x011f_2c10,
    };
    let speed = x87_quiet_bits(e.mem.u32(setting(speed_setting)));
    typed_call!(
        FAMILY,
        0x0089_5110,
        actor_p3::actor_pick_animations(e, Ptr::new(actor), 1.0f32, word_as(speed))
    );
}

/// The process's flash (its slot 0x6b8): in place (0) when it holds `MiddleHighProcess`' `00acbb70`,
/// through the slot otherwise. `HighProcess`' `008d9300` (the word at +0x3d4) is called through the
/// slot: JIP LN wraps it (its muzzle flash hook clears the flash and the projectile node a
/// `FireWeaponEx` flash left), and the wrap runs only through the call.
fn flash_of(e: &mut Engine, process: u32) -> u32 {
    match slot_target(e, process, 0x6b8) {
        ANSWERS_ZERO => 0,
        _ => e.vcall(process, 0x6b8, &[]).u32(),
    }
}

/// The process's animation action (its slot 0x3e4): in place when it holds `HighProcess`'
/// `008da230` (the signed word at +0x2ec) or `MiddleHighProcess`' `00acb7e0` (-1), through the
/// slot otherwise.
fn anim_action_of(e: &mut Engine, process: u32) -> i32 {
    match slot_target(e, process, 0x3e4) {
        0x008d_a230 => i32::from(e.mem.i16(process.wrapping_add(0x2ec))),
        0x00ac_b7e0 => -1,
        _ => e.vcall(process, 0x3e4, &[]).i32(),
    }
}

/// Whether the process's weapon is drawn (its slot 0x454): in place when it holds `00915d40` (the
/// byte at +0x135, both process classes), through the slot otherwise.
fn weapon_drawn_of(e: &mut Engine, process: u32) -> bool {
    if slot_target(e, process, 0x454) == 0x0091_5d40 {
        e.mem.u8(process.wrapping_add(0x135)) != 0
    } else {
        e.vcall(process, 0x454, &[]).bool()
    }
}

/// The process's creature lip-sync animation (its slot 0x748, [`lip_synch_anim`] in place when it
/// holds it).
fn lip_synch_of(e: &mut Engine, process: u32) -> u32 {
    if slot_target(e, process, 0x748) == LIP_SYNCH_ANIM_BODY {
        e.mem.u32(process.wrapping_add(LIP_SYNCH_ANIM))
    } else {
        e.vcall(process, 0x748, &[]).u32()
    }
}

/// The process's lip-sync start time (its slot 0x750, [`lip_synch_start_time`] in place when it
/// holds it).
fn lip_synch_start_of(e: &mut Engine, process: u32) -> u32 {
    if slot_target(e, process, 0x750) == LIP_SYNCH_START_BODY {
        e.mem.u32(process.wrapping_add(LIP_SYNCH_START))
    } else {
        e.vcall(process, 0x750, &[]).u32()
    }
}

/// The lip-sync part of [`animation_body`] (the process asked again before each slot): with a
/// lip-sync animation, its fraction at the count of 33 ms steps the animation's time is past the
/// start time goes to `0049bdc0`; a count past the animation's end clears it (slot 0x744 with 0)
/// and the start time (slot 0x74c with 0, [`set_lip_synch_start_time`] in place). The lip-sync
/// animation's end (`00559450` of it, in place) is read only once it is tested non-zero, so
/// `00559450`'s JIP LN null check never applies.
fn lip_synch_step(e: &mut Engine, actor: u32, animation: u32) {
    let process = process_of(e, actor);
    if lip_synch_of(e, process) == 0 {
        return;
    }
    let mut count = 0u32;
    let process = process_of(e, actor);
    let start = lip_synch_start_of(e, process);
    if milliseconds(e, animation) > start {
        let process = process_of(e, actor);
        let start = lip_synch_start_of(e, process);
        count = milliseconds(e, animation).wrapping_sub(start) / 0x21;
    }
    let process = process_of(e, actor);
    let lip_synch = lip_synch_of(e, process);
    let fraction = e.call(0x004d_50e0, &args![lip_synch, count]).f32();
    e.call(0x0049_bdc0, &args![animation, fraction]);
    let process = process_of(e, actor);
    if lip_synch_of(e, process) != 0 {
        let process = process_of(e, actor);
        let lip_synch = lip_synch_of(e, process);
        if count > e.mem.u32(lip_synch) {
            let process = process_of(e, actor);
            e.vcall(process, 0x744, &args![0u32]);
            let process = process_of(e, actor);
            if slot_target(e, process, 0x74c) == SET_LIP_SYNCH_START_BODY {
                e.mem.set_u32(process.wrapping_add(LIP_SYNCH_START), 0);
            } else {
                e.vcall(process, 0x74c, &args![0u32]);
            }
        }
    }
}

/// The death part of [`animation_body`]: an actor whose base form is a character (type 0x2b,
/// `00401170`) that passes its slot 0x38c is a living form and plays nothing; otherwise, with the
/// animation's group 0xe0 there, life state 1 (`008a1800`), the actor's slot 0x2a0, the death
/// section forced (`004955c0(animation, 0x14, 0xe0, -1, 0.0, -1)`), the section's entry (`00491040`
/// with 1) set to its own float and updated (`0098adb0`, `00491180`, `00493900`), `0089f580`, and
/// `bDeadFlag` cleared.
fn death_section(e: &mut Engine, actor: u32, animation: u32) {
    let form = e.mem.u32(actor.wrapping_add(0x20));
    let character = e.call(0x0040_1170, &args![form]).u32() == 0x2b;
    let living = !character || e.vcall(actor, 0x38c, &[]).bool();
    if living || animation == 0 || !e.call(0x0049_4710, &args![animation, 0xe0u32]).bool() {
        return;
    }
    e.call(0x008a_1800, &args![actor, 1u32]);
    e.vcall(actor, 0x2a0, &[]);
    e.call(
        0x0049_55c0,
        &args![
            animation,
            0x14u32,
            0xe0u32,
            0xffff_ffffu32,
            0.0f32,
            0xffff_ffffu32
        ],
    );
    let entry = e.call(0x0049_1040, &args![animation, 1u32]).u32();
    if entry != 0 {
        let value = e.call(0x0050_8100, &args![entry]).f32();
        e.call(0x0098_adb0, &args![entry, value]);
        let value = e.call(0x0050_8100, &args![entry]).f32();
        e.call(0x0049_1180, &args![animation, actor, 0.0f32, value]);
        e.call(0x0049_3900, &args![animation, actor]);
    }
    typed_call!(
        FAMILY,
        0x0089_f580,
        actor_p3::fn_0089f580(e, Ptr::new(actor))
    );
    e.mem.set_u8(actor.wrapping_add(DEAD_FLAG), 0);
}
