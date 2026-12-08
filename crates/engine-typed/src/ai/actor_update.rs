//! The high-process actors' per-frame update's callees (the P1 stage: `ProcessLists::
//! UpdateProcessLists` on main and the process lists' passes on the AI threads beside it): what the
//! actor's update with the frame time (`00886360`, the actor's slot 0x25c), the process lists'
//! passes and the per-actor step ask of every high-process actor each frame, and what
//! `HighProcess::Update` (`008eeec0`, still translated) asks through the process's slots.
//!
//! - The AI task manager's test whether the running thread has to be treated specially
//!   (`008c7aa0`, asked by the movement step and the per-actor step) with its table's stage words
//!   and the global flags and object it reads.
//! - `Actor::UpdateMagic` (`008c3c40`): the step since the actor's last magic update, the process's
//!   and the magic caster's and target's updates, the regeneration steps; with the process's byte
//!   it asks, the process flag test and `Actor::GetFatigue`.
//! - The timed update of an actor that is not the player (`008b3230`): the elapsed time for the
//!   mover (the VATS time for the VATS target, the animation's speed) and the creature's movement
//!   sound.
//! - `HighProcess::RandomlyPlaySpecialIdles` (`008dafd0`) with `Actor::IsEating` (`008a7870`), and
//!   `HighProcess::CheckforNewPackage` (`008da670`) with `MiddleHighProcess::ClearShootingAction`
//!   (`0092bf20`).
//! - `Actor::CanUseIdle` (`008b2010`) with the form array's getter (`004d6170`), `Actor::IsAtPoint`
//!   (`008b2f90`) with `Actor::GetHeight` (`008853a0`) and the process's cached height, and
//!   `HighProcess::RemoveDetectionActor` (`008f66e0`); the list's removal by value (`00905330`)
//!   stays a call by address.
//! - One-load getters and setters the per-frame code asks: the havok mask's bit 0, the pathing
//!   test, the current weapon, the fade state, the process flag byte's setters, the player's 3D,
//!   the process's byte +0x3d8 and the cached height.
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the extra data, the forms, the
//! pathing point, the havok flag mask, the process clock, the C runtime's `_ftol2`). The one-load
//! callees are done in place where the AI family already does them so (a setting's value at +4,
//! the frame time at the timer's +0xc, the empty `00483710`). Every slot is called through the
//! slot, and every other callee by address, as the exe calls it.
//!
//! **Threads and floats.** These run on main (the level passes' actor update) and on the AI
//! threads (the high-process passes), so the family's row says both. Every computed float is the
//! exe's x87 step at the running thread's precision (`engine_core::x87`: the clock's and the
//! timers' differences, the game-time step's quotient, the elapsed time's products, the height's
//! extent and scale, the point's height window and the radius' sums), stored as the exe stores it;
//! a moved float is loaded as `FLD` loads it (a signalling NaN quieted) and compared as the exe's
//! `FCOMP` and flag tests compare it.

use super::{
    actor_core_packages, actor_frame, actor_magic, actor_p2_sight, actor_p3, actor_p6b,
    actor_pathing, mobile_object, movement, FAMILY,
};
use crate::magic::{self, magic_target};
use crate::process;
use crate::{
    ai_queries, crt, dispatch, extra_data, facegen, forms, game_update, havok, multibound, pathing,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The frame timer (its float at +0xc: `0084d030`, `FLD`, done in place).
const FRAME_TIMER: u32 = 0x011f_6394;
/// The calendar and its hour (`00867da0`) and time scale (`00867950`).
const CALENDAR: u32 = 0x011d_e7b8;
const CALENDAR_HOUR: u32 = 0x0086_7da0;
const CALENDAR_TIME_SCALE: u32 = 0x0086_7950;
/// The process lists (their clock: `0096d490`).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The VATS state (its mode at +8), its target and its time multiplier (`009c8d60`).
const VATS_STATE: u32 = 0x011f_2250;
const VATS_TARGET: u32 = 0x011f_21cc;
const VATS_MULTIPLIER: u32 = 0x009c_8d60;
/// The package types' procedure tables (indexed by the package's procedure type, then by the
/// procedure index).
const PROCEDURE_TABLES: u32 = 0x011a_3ff0;
/// The profiling scope's enter and leave.
const SCOPE_ENTER: u32 = 0x0040_4eb0;
const SCOPE_LEAVE: u32 = 0x0040_4ee0;
/// The exe's double constants: 0.0 (`01012060`), 3600.0 (`01012640`), the clock's restart bound
/// (`010290d0`), 64.0 (`010240c0`), the height window's 30.0 (`0101db88`) and the radius' least
/// 32.0 (`0102f070`); its float constants: the fixed magic step (`01017d00`), the package timer's
/// reset (`01017868`), the default height 128.0 (`0101e704`) and the actor radius 32.0
/// (`0101e340`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
const SECONDS_PER_HOUR: u32 = 0x0101_2640;
const CLOCK_BOUND: u32 = 0x0102_90d0;
const SIXTY_FOUR: u32 = 0x0102_40c0;
const HEIGHT_MARGIN: u32 = 0x0101_db88;
const LEAST_RADIUS: u32 = 0x0102_f070;
const FIXED_MAGIC_STEP: u32 = 0x0101_7d00;
const PACKAGE_TIMER_RESET: u32 = 0x0101_7868;
const DEFAULT_HEIGHT: u32 = 0x0101_e704;
const ACTOR_RADIUS: u32 = 0x0101_e340;
/// The settings the special idles read: the distance per size (`011cd674`) and the idle timer
/// (`011cdd30`).
const SPECIAL_IDLE_DISTANCE: u32 = 0x011c_d674;
const SPECIAL_IDLE_TIMER: u32 = 0x011c_dd30;
/// The idle manager.
const IDLE_MANAGER: u32 = 0x011c_b6a0;

/// Actor fields: the process (+0x68), the actor value owner (+0xa4), the magic caster (+0x88) and
/// its word +0x8c, the magic target (+0x94), the last magic clock (+0x114) and the mover (+0x190).
const PROCESS: u32 = 0x68;
const VALUE_OWNER: u32 = 0xa4;
const MAGIC_CASTER: u32 = 0x88;
const MAGIC_TARGET: u32 = 0x94;
const MAGIC_CLOCK: u32 = 0x114;
const MOVER: u32 = 0x190;

/// The actor's process (its word at +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// A float in memory as `FLD dword` loads it (a signalling NaN quieted).
fn fld(e: &Engine, at: u32) -> f64 {
    x87_load32(e.mem.u32(at))
}

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// The frame time (`0084d030` on the frame timer: `FLD` of its +0xc).
fn frame_time(e: &Engine) -> f64 {
    fld(e, FRAME_TIMER + 0xc)
}

/// A game setting's value (`00403e20`: the setting's +4), as its bits.
fn setting_bits(e: &Engine, setting: u32) -> u32 {
    e.mem.u32(setting.wrapping_add(4))
}

/// A float pushed as an argument through `FLD`/`FSTP` (a signalling NaN quieted).
fn pushed(bits: u32) -> u32 {
    x87_quiet_bits(bits)
}

// ---- The one-load getters and setters ----------------------------------------------------------

// Typed from 008c7bc0
/// The AI task manager's second flag byte (`011dfa18`, `AL`).
pub fn second_flag(e: &mut Engine) -> u8 {
    e.mem.u8(0x011d_fa18)
}

// Typed from 00713d90
/// The AI task manager's enabled flag byte (`011dfa19`, `AL`).
pub fn enabled_flag(e: &mut Engine) -> u8 {
    e.mem.u8(0x011d_fa19)
}

// Typed from 004537b0
/// The global object the thread test asks (`011df1a8`).
pub fn current_object(e: &mut Engine) -> u32 {
    e.mem.u32(0x011d_f1a8)
}

// Typed from 00713d80
/// The AI task manager's thread table (the static object at `011dfa50`).
pub fn thread_table(_e: &mut Engine) -> u32 {
    0x011d_fa50
}

// Typed from 008c7a30
/// The thread table's stage of `slot` (`thiscall`, `RET 4`): for a slot below 2 (signed), the
/// slot's stage word (+0xc) plus the first word of its 12-byte member at +0x18; else 0.
pub fn thread_stage(e: &mut Engine, this: Ptr, slot: i32) -> u32 {
    if slot >= 2 {
        return 0;
    }
    let base = this.addr();
    let member = base
        .wrapping_add(0x18)
        .wrapping_add((slot as u32).wrapping_mul(0xc));
    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, member));
    let stage = e.mem.u32(
        base.wrapping_add((slot as u32).wrapping_mul(4))
            .wrapping_add(0xc),
    );
    stage.wrapping_add(first)
}

// Typed from 008aced0
/// Whether the flag word at +0x44 of the process's object at +0x2c has a bit of `mask`
/// (`thiscall`, `RET 4`, `AL`); false without that object.
pub fn process_flag(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    let object = e.mem.u32(this.addr().wrapping_add(0x2c));
    object != 0 && e.mem.u32(object.wrapping_add(0x44)) & mask != 0
}

// Typed from 00893500
/// `Actor::GetFatigue` (Xbox PDB): the actor value owner's slot 0xc (the current value) of actor
/// value 0x16, its `ST0` as it comes.
pub fn fatigue(e: &mut Engine, this: Ptr) -> f64 {
    let owner = this.addr().wrapping_add(VALUE_OWNER);
    e.vcall(owner, 0xc, &args![0x16u32]).f64()
}

// Typed from 008a5170
/// Whether bit 0 of the word at +4 is set (`00621270` with 1, the havok family's mask).
pub fn flag_bit_0(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        havok::FAMILY,
        0x0062_1270,
        havok::bodies::flags_masked(e, this.addr(), 1)
    ) != 0
}

// Typed from 008b3bd0
/// `Actor::IsPathing` (Xbox PDB): `ActorMover::IsPathing` of the actor's mover.
pub fn is_pathing(e: &mut Engine, this: Ptr) -> bool {
    let mover = e.mem.u32(this.addr().wrapping_add(MOVER));
    typed_call!(
        FAMILY,
        0x009d_cdb0,
        movement::is_pathing(e, Ptr::new(mover))
    )
}

// Typed from 008a1710
/// `Actor::GetCurrentWeapon` (Xbox PDB): without a process 0; else the process's slot 0x148 asked,
/// and when it answers an entry, asked again and that entry's form (+8).
pub fn current_weapon(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return 0;
    }
    if e.vcall(process_of(e, actor), 0x148, &[]).u32() == 0 {
        return 0;
    }
    let entry = e.vcall(process_of(e, actor), 0x148, &[]).u32();
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry))
}

// Typed from 008d9610
/// `HighProcess::GetFadeState` (Xbox PDB): `eFadeState` at +0x3e8.
pub fn fade_state(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x3e8))
}

// Typed from 008d7e00
/// The process's flag byte at +0x30 (`thiscall(process, on, mask)`, `RET 8`): `mask` set when `on`
/// is not 0, cleared otherwise.
pub fn set_low_process_flag(e: &mut Engine, this: Ptr, on: u8, mask: u8) {
    let at = this.addr().wrapping_add(0x30);
    let flags = e.mem.u8(at);
    e.mem
        .set_u8(at, if on != 0 { flags | mask } else { flags & !mask });
}

// Typed from 008d7ee0
/// `LowProcess::SetIsAggressor` (Xbox PDB): the process flag 0x4 ([`set_low_process_flag`]).
pub fn set_is_aggressor(e: &mut Engine, this: Ptr, on: u8) {
    typed_call!(FAMILY, 0x008d_7e00, set_low_process_flag(e, this, on, 4));
}

// Typed from 00950bb0
/// The player's first-person model (the word at +0x694's target, when `first_person` is not 0) or
/// the player's own 3D (`0043fcd0`; `RET 4`).
pub fn player_3d(e: &mut Engine, this: Ptr, first_person: u8) -> u32 {
    if first_person != 0 {
        let at = this.addr().wrapping_add(0x694);
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at))
    } else {
        typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, this)
        )
        .addr()
    }
}

// Typed from 008c4560
/// The actor's process's slot 0x3d8 (`AL`), 0 without a process (the process asked twice).
pub fn process_byte_3d8(e: &mut Engine, this: Ptr) -> u8 {
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) == 0 {
        return 0;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    e.vcall(process, 0x3d8, &[]).u8()
}

// Typed from 0092bf20
/// `MiddleHighProcess::ClearShootingAction` (Xbox PDB; `thiscall(process, actor)`, `RET 4`): the
/// actor's look-at target cleared (`008b3d30`), the process's slot 0x434 with 0 and its byte +0xe1
/// cleared.
pub fn clear_shooting_action(e: &mut Engine, this: Ptr, actor: u32) {
    typed_call!(
        FAMILY,
        0x008b_3d30,
        actor_pathing::clear_look_at_target(e, Ptr::new(actor))
    );
    e.vcall(this.addr(), 0x434, &args![0u32]);
    e.mem.set_u8(this.addr().wrapping_add(0xe1), 0);
}

// Typed from 00885490
/// The process's cached actor height (`fCachedActorHeight` at +0x42c, `FLD`).
pub fn cached_height(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr().wrapping_add(0x42c))
}

// Typed from 008854b0
/// The process's cached actor height stored (`FLD`/`FSTP`: a signalling NaN quieted; `RET 4`).
pub fn set_cached_height(e: &mut Engine, this: Ptr, height: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0x42c),
        x87_quiet_bits(height.to_bits()),
    );
}

// Typed from 004d6170
/// A form array's element `index` (`thiscall`, `RET 4`): the word at the element's address
/// (`00877a30`) when `index` is below the count (+0xc), else 0.
pub fn form_array_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    if index >= typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) {
        return 0;
    }
    let at = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, this, index)
    );
    e.mem.u32(at)
}

// ---- The AI task manager's thread test -----------------------------------------------------------

/// The object whose value word (`0043d4d0`: its +4) above 1 enables the test, and the global the
/// current procedure index is asked of (`0044edb0`: its +0x10).
const GATE_OBJECT: u32 = 0x011c_3ea4;
const PROCEDURE_OWNER: u32 = 0x011d_ea0c;

/// The thread table's stage of `slot` ([`thread_table`], [`thread_stage`]).
fn stage(e: &mut Engine, slot: i32) -> u32 {
    let table = typed_call!(FAMILY, 0x0071_3d80, thread_table(e));
    typed_call!(FAMILY, 0x008c_7a30, thread_stage(e, Ptr::new(table), slot))
}

// Typed from 008c7aa0
/// Whether the running thread has to be treated specially (`AL`): nothing unless the gate's value
/// is above 1 (signed) and the enabled flag is set. Then `b` is the global object's test
/// (`0087a730`), and `a`: on the thread whose id is the current procedure index, unless the second
/// flag is set, stage 0 below 11 or stage 1 below 7; on another thread, the second flag or stage 1
/// below 6; failing that, the global object's word +0xc when it is not 0 and not the thread's id.
/// The answer is `a || b`.
pub fn thread_is_special(e: &mut Engine) -> bool {
    let mut a = false;
    let mut b = false;
    let gate = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(GATE_OBJECT))
    );
    if e.mem.i32(gate) > 1 && typed_call!(FAMILY, 0x0071_3d90, enabled_flag(e)) != 0 {
        let object = typed_call!(FAMILY, 0x0045_37b0, current_object(e));
        if e.call(0x0087_a730, &args![object]).u8() != 0 {
            b = true;
        }
        let thread = typed_call!(
            dispatch::FAMILY,
            0x0040_fc90,
            dispatch::refs::current_thread(e)
        );
        let owner = e.mem.u32(PROCEDURE_OWNER);
        let procedure = typed_call!(
            facegen::FAMILY,
            0x0044_edb0,
            facegen::keyframe::word_at_10(e, Ptr::new(owner))
        );
        if thread != procedure {
            if typed_call!(FAMILY, 0x008c_7bc0, second_flag(e)) != 0 || stage(e, 1) < 6 {
                a = true;
            }
        } else if typed_call!(FAMILY, 0x008c_7bc0, second_flag(e)) == 0 {
            a = stage(e, 0) < 0xb || stage(e, 1) < 7;
        }
        if !a {
            let object = typed_call!(FAMILY, 0x0045_37b0, current_object(e));
            let value = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object));
            if value != 0 && thread != value {
                a = true;
            }
        }
    }
    a || b
}

// ---- The detection lists -----------------------------------------------------------------------

/// A list node's item (`006815c0` gives the node, its word +0 the item) and its next (+4).
fn list_item(e: &mut Engine, node: u32) -> u32 {
    let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(at)
}

fn list_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// The process's detected actors (+0x25c) and the actors who detect it (+0x260).
const DETECTED_ACTORS: u32 = 0x25c;
const WHO_DETECTS_ME: u32 = 0x260;

// Typed from 008f66e0
/// `HighProcess::RemoveDetectionActor` (Xbox PDB; `RET 8`): removes (and frees, `00401030`) every
/// detection state of `actor` from the list `which` names: 0 the detected actors, 1 the actors who
/// detect me, 3 both (the first, then the second once the first runs out). A removal after the
/// head goes through the list's removal by value (`00905330`) with the state in a stack word, at
/// the head through `0063f7b0`.
pub fn remove_detection_actor(e: &mut Engine, this: Ptr, actor: u32, which: i32) {
    let process = this.addr();
    let mut node = 0;
    let mut previous = 0;
    let mut both = false;
    if which == 0 || which == 3 {
        node = e.mem.u32(process.wrapping_add(DETECTED_ACTORS));
    } else if which == 1 {
        node = e.mem.u32(process.wrapping_add(WHO_DETECTS_ME));
    }
    if which == 3 {
        if node != 0 && list_item(e, node) != 0 {
            both = true;
        } else {
            previous = 0;
            node = e.mem.u32(process.wrapping_add(WHO_DETECTS_ME));
        }
    }
    while node != 0 && list_item(e, node) != 0 {
        let state = list_item(e, node);
        if e.mem.u32(state) == actor {
            if previous != 0 {
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), state);
                    e.call(0x0090_5330, &args![previous, slot]);
                });
                node = list_next(e, previous);
            } else {
                e.call(0x0063_f7b0, &args![node]);
            }
            e.call(0x0040_1030, &args![state]);
        } else {
            previous = node;
            node = list_next(e, node);
        }
        if (node == 0 || list_item(e, node) == 0) && both {
            previous = 0;
            node = e.mem.u32(process.wrapping_add(WHO_DETECTS_ME));
            both = false;
        }
    }
}

// ---- The actor's height and the point test -------------------------------------------------------

/// The actor's bounds' z extent times its scale (`00567400`): the slots 0x1dc (the upper corner)
/// then 0x1d8 (the lower), each with a 12-byte buffer of a 24-byte stack block; the difference is
/// one x87 subtraction kept as a double, the product with the scale's `ST0` one multiplication,
/// stored as a float.
fn scaled_bounds_height(e: &mut Engine, actor: u32) -> u32 {
    let difference = e.with_stack(24, |e, scratch| {
        let upper = e.vcall(actor, 0x1dc, &args![scratch.addr()]).u32();
        let lower = e
            .vcall(actor, 0x1d8, &args![scratch.addr().wrapping_add(12)])
            .u32();
        x87_sub(
            fld(e, upper.wrapping_add(8)),
            x87_m32(e.mem.u32(lower.wrapping_add(8))),
        )
    });
    let scale = f64::from(typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7400,
        crate::cell_refs::refr_ownership::scale(e, actor)
    ));
    x87_store32(x87_mul(scale, difference))
}

// Typed from 008853a0
/// `Actor::GetHeight` (Xbox PDB): the scaled bounds' height. With a process whose word +0x28
/// (`0045cd60`) is 0 the height is the process's cached one ([`cached_height`]), worked out and
/// stored ([`set_cached_height`]) while it is exactly 0.0; otherwise it is worked out every time.
pub fn height(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr();
    if process_of(e, actor) != 0
        && typed_call!(
            leaf::FAMILY,
            0x0045_cd60,
            leaf::word_at_28(e, process_of(e, actor))
        ) == 0
    {
        let process = Ptr::new(process_of(e, actor));
        let cached = typed_call!(FAMILY, 0x0088_5490, cached_height(e, process));
        let mut kept = x87_store32(f64::from(cached));
        // `FCOMP` with 0.0, `TEST AH, 0x44`, `JP`: only an equal value (not a NaN) works it out.
        if x87_load32(kept) == 0.0 {
            kept = scaled_bounds_height(e, actor);
            let value = f32::from_bits(pushed(kept));
            typed_call!(FAMILY, 0x0088_54b0, set_cached_height(e, process, value));
        }
        return f32::from_bits(x87_quiet_bits(kept));
    }
    f32::from_bits(x87_quiet_bits(scaled_bounds_height(e, actor)))
}

// Typed from 008b2f90
/// `Actor::IsAtPoint` (Xbox PDB; `RET 0x10`): whether `point` is within `radius` of the actor:
/// the vector from the point to the actor's position (slot 0x1f4, copied; `00439ef0`) against the
/// radius (`004b5470`, 0 or less). Its height is dropped when the character controller says so
/// (`005c0880`, unless `force_height_window`), or when the point's height lies strictly inside the
/// window from 30 below the actor to 30 above its height (`008853a0`, 128 for exactly 0). With
/// `add_actor_radius` the radius grows by the controller's (`00c6e280`, `004587d0`; doubled when its
/// flag says so (`008a5170`), at least 32), or by 32 without a controller.
pub fn is_at_point(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    radius: f32,
    add_actor_radius: bool,
    force_height_window: bool,
) -> bool {
    let actor = this.addr();
    let position = e.vcall(actor, 0x1f4, &[]).u32();
    let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    e.with_stack(0x18, |e, block| {
        let here = block.addr();
        let delta = here.wrapping_add(0xc);
        for word in 0..3u32 {
            let value = e.mem.u32(position.wrapping_add(4 * word));
            e.mem.set_u32(here.wrapping_add(4 * word), value);
        }
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, Ptr::new(here), Ptr::new(delta), point.cast())
        );
        if !force_height_window
            && controller != 0
            && e.call(0x005c_0880, &args![controller]).u32() != 0
        {
            e.mem.set_u32(delta.wrapping_add(8), 0);
        } else {
            let height = typed_call!(FAMILY, 0x0088_53a0, height(e, this));
            let mut height = x87_store32(f64::from(height));
            if x87_load32(height) == 0.0 {
                height = x87_quiet_bits(e.mem.u32(DEFAULT_HEIGHT));
            }
            let margin = double_at(e, HEIGHT_MARGIN);
            let z = fld(e, here.wrapping_add(8));
            let low = x87_store32(x87_sub(z, margin));
            let high = x87_store32(x87_add(x87_add(z, x87_m32(height)), margin));
            let point_z = fld(e, point.addr().wrapping_add(8));
            // `FCOMPP` and `TEST AH, 5` / `TEST AH, 0x41`: strictly inside, no NaN.
            if x87_load32(low) < point_z && point_z < x87_load32(high) {
                e.mem.set_u32(delta.wrapping_add(8), 0);
            }
        }
        let mut radius = radius.to_bits();
        if add_actor_radius {
            let extra = if controller != 0 {
                let own = e.call(0x00c6_e280, &args![controller]).f64();
                let grown = e.call(0x0045_87d0, &args![x87_store32(own)]).f64();
                let mut extra = x87_store32(grown);
                let flagged = typed_call!(
                    FAMILY,
                    0x008a_5170,
                    flag_bit_0(e, Ptr::new(controller.wrapping_add(0x410)))
                );
                if flagged {
                    let value = x87_load32(extra);
                    extra = x87_store32(x87_add(value, value));
                }
                if x87_load32(extra) < double_at(e, LEAST_RADIUS) {
                    extra = x87_quiet_bits(e.mem.u32(ACTOR_RADIUS));
                }
                extra
            } else {
                x87_quiet_bits(e.mem.u32(ACTOR_RADIUS))
            };
            radius = x87_store32(x87_add(x87_load32(radius), x87_m32(extra)));
        }
        let result = e.call(0x004b_5470, &args![delta, pushed(radius)]).i32();
        result <= 0
    })
}

// ---- Idles -------------------------------------------------------------------------------------

// Typed from 008b2010
/// `Actor::CanUseIdle` (Xbox PDB; `RET 4`, `AL`): whether `idle` (or, for a generic location, the
/// end of its chain of `008041a0` links) is in the idle manager's root idle array (`00600560`) or
/// its loose idle array (`00600630`) for the directory of the actor's model (`005715d0`,
/// `006007f0` into a 0x104-byte stack buffer).
pub fn can_use_idle(e: &mut Engine, this: Ptr, idle: u32) -> bool {
    if idle == 0 {
        return false;
    }
    let mut idle = idle;
    while typed_call!(
        FAMILY,
        0x0080_41a0,
        actor_frame::generic_location(e, Ptr::new(idle))
    ) != 0
    {
        idle = typed_call!(
            FAMILY,
            0x0080_41a0,
            actor_frame::generic_location(e, Ptr::new(idle))
        );
    }
    e.with_stack(264, |e, directory| {
        let model = e.call(0x0057_15d0, &args![this]).u32();
        e.call(0x0060_07f0, &args![model, directory]);
        for finder in [0x0060_0560u32, 0x0060_0630] {
            let manager = e.mem.u32(IDLE_MANAGER);
            let array = e.call(finder, &args![manager, directory]).u32();
            if array == 0 {
                continue;
            }
            let mut index = 0u32;
            while index < typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array)) {
                if typed_call!(
                    FAMILY,
                    0x004d_6170,
                    form_array_at(e, Ptr::new(array), index)
                ) == idle
                {
                    return true;
                }
                index = index.wrapping_add(1);
            }
        }
        false
    })
}

/// A package's type (`0041ca90`).
fn package_type(e: &mut Engine, package: u32) -> i32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, package)
    )
}

/// The procedure table's entry for a package's procedure type and a procedure index.
fn procedure_entry(e: &Engine, kind: u32, index: u32) -> u32 {
    let table = e
        .mem
        .u32(PROCEDURE_TABLES.wrapping_add(kind.wrapping_mul(4)));
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 008a7870
/// `Actor::IsEating` (Xbox PDB; `AL`): the process's current package (slot 0x22c) is of type 3 and
/// the procedure table's entry for its procedure type (`009611e0`) and the process's procedure
/// index (slot 0x280) is 5.
pub fn is_eating(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return false;
    }
    let package = e.vcall(process_of(e, actor), 0x22c, &[]).u32();
    if package == 0 || package_type(e, package) != 3 {
        return false;
    }
    let kind = typed_call!(
        FAMILY,
        0x0096_11e0,
        actor_frame::word_at_18(e, Ptr::new(package))
    );
    let index = e.vcall(process_of(e, actor), 0x280, &[]).u32();
    procedure_entry(e, kind, index) == 5
}

// Typed from 008dafd0
/// `HighProcess::RandomlyPlaySpecialIdles` (Xbox PDB; `thiscall(process, actor)`, `RET 4`):
/// nothing without the actor's 3D (slot 0x1d0). The running package (slot 0x27c; for type 0x1c the
/// extra data's package) and the actor's animation (slot 0x1e4) are taken; the end idles' flag
/// (slots 0x594/0x590) is cleared once the animation is idle and free (`00498f80`, `004985f0`).
/// The node's size over 64 (`0043d450`'s radius) scales the setting `011cd674`: farther from the
/// player than that, or with an idle to play (+0x350), or a package that forbids it (`005f36f0`,
/// type 0x1a), or an animation that is missing, busy or not free, an anim action (slot 0x3e4 not
/// -1), eating ([`is_eating`]) or the actor's slot 0x234: nothing more. Then the idle timer
/// (slot 0x334) below 0 with the setting `011cdd30` not 0 starts a special idle (slot 0x44 with
/// `(actor, 0, 2, 1, 0, 1)`) and resets the timer (slot 0x338) to that setting; otherwise the timer
/// runs down by the frame time.
pub fn randomly_play_special_idles(e: &mut Engine, this: Ptr, actor: Ptr) {
    let process = this.addr();
    let a = actor.addr();
    if e.vcall(a, 0x1d0, &[]).u32() == 0 {
        return;
    }
    let mut package = e.vcall(process, 0x27c, &[]).u32();
    let animation = e.vcall(a, 0x1e4, &[]).u32();
    if package != 0 && package_type(e, package) == 0x1c {
        let list = e.call(0x005d_43c0, &args![a]).u32();
        package = typed_call!(
            extra_data::FAMILY,
            0x0041_cb10,
            extra_data::packages::package(e, list)
        );
    }
    if e.vcall(process, 0x594, &[]).u8() != 0
        && e.call(0x0049_8f80, &args![animation]).u8() == 0
        && e.call(0x0049_85f0, &args![animation]).u8() != 0
    {
        e.vcall(process, 0x590, &args![0u32]);
    }
    let node = e.vcall(a, 0x1d0, &[]).u32();
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
    let size = x87_store32(fld(e, bound.wrapping_add(0xc)));
    let scale = x87_store32(x87_div(x87_load32(size), double_at(e, SIXTY_FOUR)));
    if e.mem.u32(process.wrapping_add(0x350)) != 0 {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let distance = e.call(0x0057_23b0, &args![a, player, 0u32, 1u32]).f64();
    let limit = x87_mul(
        x87_load32(setting_bits(e, SPECIAL_IDLE_DISTANCE)),
        x87_m32(scale),
    );
    // `FCOMP` with the distance, `TEST AH, 5`, `JP`: only a smaller limit (not a NaN) stops it.
    if limit < distance {
        return;
    }
    if package != 0
        && (typed_call!(
            FAMILY,
            0x005f_36f0,
            movement::word_at_34(e, Ptr::new(package))
        ) != 0
            || package_type(e, package) == 0x1a)
    {
        return;
    }
    if animation == 0
        || e.call(0x0049_8f80, &args![animation]).u8() != 0
        || e.call(0x0049_85f0, &args![animation]).u8() == 0
        || e.vcall(process, 0x3e4, &[]).i32() != -1
        || typed_call!(FAMILY, 0x008a_7870, is_eating(e, actor))
        || e.vcall(a, 0x234, &[]).u8() != 0
    {
        return;
    }
    let timer = x87_store32(e.vcall(process, 0x334, &[]).f64());
    if x87_load32(timer) < 0.0 {
        // `TEST AH, 0x44`, `JNP`: a value that is not exactly 0.0 (a NaN too) starts the idle.
        let value = x87_load32(setting_bits(e, SPECIAL_IDLE_TIMER));
        if value != 0.0 {
            e.vcall(process, 0x44, &args![a, 0u32, 2u32, 1u32, 0u32, 1u32]);
            let reset = pushed(setting_bits(e, SPECIAL_IDLE_TIMER));
            e.vcall(process, 0x338, &args![reset]);
            return;
        }
    }
    let left = x87_store32(x87_sub(x87_m32(timer), frame_time(e)));
    e.vcall(process, 0x338, &args![pushed(left)]);
}

// ---- Packages ----------------------------------------------------------------------------------

/// The actor's state (its slot 0x214).
fn actor_state(e: &mut Engine, actor: u32) -> u32 {
    e.vcall(actor, 0x214, &[]).u32()
}

/// The hour as an integer (`_ftol2`, the C runtime family's).
fn hour_as_integer(e: &mut Engine, hour: u32) -> u32 {
    let whole = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, x87_load32(hour))
    );
    crt::low_word(whole)
}

// Typed from 008da670
/// `HighProcess::CheckforNewPackage` (Xbox PDB; `thiscall(process, actor, force)`, `RET 8`, `AL`):
/// false unless the actor's state (slot 0x214, asked up to three times) is 0, 4 or 9; a run-once
/// package (slot 0x20c) blocks it unless `force`, and so do the end idles (slot 0x594). A run-once
/// package that is not of type 0x1a is cleared (slot 0x214). The current package is asked
/// (`009344a0`) and the hour taken. A script package (`00674dd0`) set as current
/// (`00881510`) whose procedure (`009611e0`, slot 0x23c) is not 0x36 ends it.
/// Unless `force`, a current package (slot 0x22c) with the timer (+0x2b4) above 0 (or a NaN) and the
/// same hour (+0xb4, `_ftol2`) keeps it; otherwise `LowProcess::CheckforNewPackage` (`0090a1a0`)
/// runs and the hour and the timer (`01017868`) are reset. The timer runs down by the frame time.
/// A change clears a run-once package that is not of type 0x1a and the shooting action.
pub fn check_for_new_package(e: &mut Engine, this: Ptr, actor: Ptr, force: u8) -> bool {
    let process = this.addr();
    let a = actor.addr();
    if actor_state(e, a) != 0 && actor_state(e, a) != 4 && actor_state(e, a) != 9 {
        return false;
    }
    if e.vcall(process, 0x20c, &[]).u32() != 0 && force == 0 {
        return false;
    }
    if e.vcall(process, 0x594, &[]).u8() != 0 {
        return false;
    }
    if e.vcall(process, 0x20c, &[]).u32() != 0 {
        let run_once = e.vcall(process, 0x20c, &[]).u32();
        if package_type(e, run_once) != 0x1a {
            e.vcall(process, 0x214, &[]);
        }
    }
    typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, a)
    );
    let hour = x87_store32(e.call(CALENDAR_HOUR, &args![CALENDAR]).f64());
    let current = typed_call!(
        FAMILY,
        0x0088_1510,
        actor_core_packages::package_set_as_current(e, Ptr::new(a))
    );
    if current != 0
        && typed_call!(
            forms::FAMILY,
            0x0067_4dd0,
            forms::package::is_script_package(e, current)
        )
    {
        let kind = typed_call!(
            FAMILY,
            0x0096_11e0,
            actor_frame::word_at_18(e, Ptr::new(current))
        );
        let index = e.vcall(process, 0x23c, &[]).u32();
        if procedure_entry(e, kind, index) != 0x36 {
            return false;
        }
    }
    let timer_at = process.wrapping_add(0x2b4);
    let hour_at = process.wrapping_add(0xb4);
    let mut keep = false;
    if force == 0 && e.vcall(process, 0x22c, &[]).u32() != 0 {
        // `FCOMP` with 0.0, `TEST AH, 0x41`, `JNP`: above 0 or a NaN asks the hour.
        let timer = fld(e, timer_at);
        if timer > double_at(e, ZERO_DOUBLE) || timer.is_nan() {
            keep = e.mem.u32(hour_at) == hour_as_integer(e, hour);
        }
    }
    let mut changed = false;
    if !keep {
        changed = e
            .call(0x0090_a1a0, &args![process, a, u32::from(force)])
            .u8()
            != 0;
        let whole = hour_as_integer(e, hour);
        e.mem.set_u32(hour_at, whole);
        let reset = x87_quiet_bits(e.mem.u32(PACKAGE_TIMER_RESET));
        e.mem.set_u32(timer_at, reset);
    }
    let frame = frame_time(e);
    let left = x87_store32(x87_sub(x87_m32(e.mem.u32(timer_at)), frame));
    e.mem.set_u32(timer_at, left);
    if changed {
        let run_once = e.vcall(process, 0x20c, &[]).u32();
        e.vcall(process, 0x22c, &[]);
        if run_once != 0 && package_type(e, run_once) != 0x1a {
            e.vcall(process, 0x214, &[]);
        }
        typed_call!(FAMILY, 0x0092_bf20, clear_shooting_action(e, this, a));
    }
    changed
}

// ---- Magic -------------------------------------------------------------------------------------

/// Which animation groups (less 0x1a, up to 0x42) keep the magic caster's slot 0x40 from running:
/// the exe's byte table at `008c3f6c` sends these to the case that clears the flag.
fn group_skips_caster(offset: u32) -> bool {
    offset <= 0x42 && (offset == 0x42 || (offset <= 0x33 && offset % 3 == 0))
}

/// `Actor::RestoreActorValue` (`0088b740`, `thiscall(actor, value, amount)`): the amount pushed as
/// `FLD`/`FSTP` push it.
fn restore_actor_value(e: &mut Engine, actor: u32, value: u32, amount: u32) {
    let amount = f32::from_bits(pushed(amount));
    typed_call!(
        FAMILY,
        0x0088_b740,
        actor_p2_sight::restore_actor_value(e, Ptr::new(actor), value, amount)
    );
}

/// The entry point handler (`005e58f0`, `cdecl`).
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;

// Typed from 0088b510
/// `Actor::RestoreHealth` (Xbox PDB; `RET 4`): the regeneration rate (`00648b00` of the health's
/// base (`008be6d0`) and the sit/sleep test `00579670`) times `amount`, plus, when the actor's slot
/// 0x360 holds, the health regeneration entry point's value (0x0c, the player's; from 0.0) times
/// `amount`; restored to actor value 0x10.
pub fn restore_health(e: &mut Engine, this: Ptr, amount: f32) {
    let actor = this.addr();
    let amount = amount.to_bits();
    let flag = e.call(0x0057_9670, &args![actor]).u8();
    let base = f64::from(typed_call!(
        FAMILY,
        0x008b_e6d0,
        actor_p6b::healing_rate(e, Ptr::new(actor))
    ));
    let rate = e
        .call(0x0064_8b00, &args![x87_store32(base), u32::from(flag)])
        .f64();
    let restored = x87_store32(x87_mul(rate, x87_m32(amount)));
    let mut bonus = 0u32;
    if e.vcall(actor, 0x360, &[]).u8() != 0 {
        let player = e.mem.u32(PLAYER);
        bonus = e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), 0);
            e.call(HANDLE_ENTRY_POINT, &args![0x0cu32, player, local]);
            e.mem.u32(local.addr())
        });
        bonus = x87_store32(x87_mul(x87_load32(bonus), x87_m32(amount)));
    }
    let total = x87_store32(x87_add(x87_load32(restored), x87_m32(bonus)));
    restore_actor_value(e, actor, 0x10, total);
}

// Typed from 0088b5a0
/// `Actor::RestoreFatigue` (Xbox PDB; `RET 4`): the endurance's rate (`00648050` of `008be7a0`)
/// times `amount` restored to actor value 0x16; when that lifts a fatigue (`00893500`) below 0 to 0
/// or above and the owner's current value (slot 0x14) is still below 0, the rest up to 1 restored
/// too.
pub fn restore_fatigue(e: &mut Engine, this: Ptr, amount: f32) {
    let actor = this.addr();
    let endurance = f64::from(typed_call!(
        FAMILY,
        0x008b_e7a0,
        actor_p6b::endurance(e, Ptr::new(actor))
    ));
    let rate = e.call(0x0064_8050, &args![x87_store32(endurance)]).f64();
    let restored = x87_store32(x87_mul(rate, x87_m32(amount.to_bits())));
    let fatigue = x87_store32(typed_call!(FAMILY, 0x0089_3500, fatigue(e, this)));
    restore_actor_value(e, actor, 0x16, restored);
    let after = x87_store32(x87_add(x87_load32(fatigue), x87_m32(restored)));
    let zero = double_at(e, ZERO_DOUBLE);
    // `TEST AH, 5`, `JP`: a fatigue below 0; then `TEST AH, 1`, `JNZ`: one still below 0 after the
    // step (or a NaN) ends it.
    let after = x87_load32(after);
    let below = x87_load32(fatigue) < zero;
    if !below || after < zero || after.is_nan() {
        return;
    }
    let owner = actor.wrapping_add(VALUE_OWNER);
    let current = x87_store32(e.vcall(owner, 0x14, &args![0x16u32]).f64());
    if x87_load32(current) < zero {
        let one = double_at(e, 0x0101_2070);
        let missing = x87_store32(x87_add(-x87_load32(current), one));
        restore_actor_value(e, actor, 0x16, missing);
    }
}

// Typed from 0088b660
/// `Actor::RestoreActionPoints` (Xbox PDB; `RET 4`): when the actor's slot 0x360 holds and the VATS
/// mode (+8 of `011f2250`) is 0: the regeneration rate (`0066dda0`) times `amount`, through the
/// action point entry point (0x27, with the weapon form the process's slot 0x148 gives, asked
/// twice), times the owner's value of actor value 0xc (slot 4); restored to actor value 0xc.
pub fn restore_action_points(e: &mut Engine, this: Ptr, amount: f32) {
    let actor = this.addr();
    if e.vcall(actor, 0x360, &[]).u8() == 0 {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_STATE)) != 0 {
        return;
    }
    let rate = e.call(0x0066_dda0, &[]).f64();
    let scaled = x87_store32(x87_mul(rate, x87_m32(amount.to_bits())));
    let mut item = 0u32;
    if process_of(e, actor) != 0 && e.vcall(process_of(e, actor), 0x148, &[]).u32() != 0 {
        let entry = e.vcall(process_of(e, actor), 0x148, &[]).u32();
        item = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
    }
    let adjusted = e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), scaled);
        e.call(HANDLE_ENTRY_POINT, &args![0x27u32, actor, item, local]);
        e.mem.u32(local.addr())
    });
    let owner = actor.wrapping_add(VALUE_OWNER);
    let multiplier = x87_store32(e.vcall(owner, 4, &args![0xcu32]).f64());
    let result = x87_store32(x87_mul(x87_load32(adjusted), x87_m32(multiplier)));
    restore_actor_value(e, actor, 0xc, result);
}

// Typed from 008c3c40
/// `Actor::UpdateMagic` (Xbox PDB; `RET 8`): nothing for a reference with the form flag 0x200000.
/// Inside the profiling scope (id 0x32, line 0x4e5): the step since the last update, from the
/// calendar's time scale (`3600 / scale`) with `use_game_time`, the fixed step with
/// `use_fixed_step`, or the process lists' clock (`0096d490`) less the actor's last one (+0x114;
/// a clock below it, or a last one below 0, restarts it: step 0, or the clock itself with +0x114
/// cleared when the clock lies strictly between 0 and the bound). The step goes to the process's
/// slot 0x700, then the magic caster (its slot 0x34; slot 0x40 with 0 unless the process's
/// animation (slot 0x3e8) is in a group the table names), the caster's step (`008c3790`) when the
/// process's byte says so, `00818b10` when the caster's word +0x8c is set, the magic target
/// (`00823c40`), and unless the actor's slot 0x22c(0): the action points (`0088b660`, slot 0x360),
/// the health (`0088b510`, process flag 0x20000000), the fatigue (`0088b5a0`, process flag
/// 0x40000000 or a fatigue below 0) and the actor's slot 0x3dc. The clock is kept at +0x114.
pub fn update_magic(e: &mut Engine, this: Ptr, use_game_time: bool, use_fixed_step: bool) {
    let actor = this.addr();
    if typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, this)) {
        return;
    }
    e.with_stack(4, |e, scope| {
        e.call(
            SCOPE_ENTER,
            &args![scope, 0x32u32, 1u32, 0x0108_5384u32, 0x4e5u32],
        );
        let clock = typed_call!(
            process::FAMILY,
            0x0096_d490,
            process::update::system_time_clock(e, Ptr::new(PROCESS_LISTS))
        );
        let clock = x87_store32(f64::from(clock));
        let zero = double_at(e, ZERO_DOUBLE);
        let clock_at = actor.wrapping_add(MAGIC_CLOCK);
        let step = if use_game_time {
            let scale = e.call(CALENDAR_TIME_SCALE, &args![CALENDAR]).f64();
            x87_store32(x87_div(double_at(e, SECONDS_PER_HOUR), scale))
        } else if use_fixed_step {
            x87_quiet_bits(e.mem.u32(FIXED_MAGIC_STEP))
        } else {
            let mut step = x87_store32(x87_sub(x87_load32(clock), x87_m32(e.mem.u32(clock_at))));
            let now = x87_load32(clock);
            // `FCOMPP`, `TEST AH, 5`, `JNP`: a clock below the last one restarts; then `JP` on the
            // last one against 0.0: one below 0 restarts too.
            if now < fld(e, clock_at) || fld(e, clock_at) < zero {
                e.mem.set_u32(clock_at, x87_quiet_bits(clock));
                step = 0;
                if now > zero && now < double_at(e, CLOCK_BOUND) {
                    e.mem.set_u32(clock_at, 0);
                    step = x87_quiet_bits(clock);
                }
            }
            step
        };
        let step = pushed(step);
        if process_of(e, actor) != 0 {
            e.vcall(process_of(e, actor), 0x700, &args![actor, step]);
        }
        let caster = actor.wrapping_add(MAGIC_CASTER);
        if e.vcall(caster, 0x34, &[]).u32() != 0 {
            let mut keep = true;
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            let animation = e.vcall(process, 0x3e8, &[]).u32();
            if animation != 0 {
                let data = e.call(0x0048_f7f0, &args![animation]).u32();
                let group = e.call(0x005f_2420, &args![data]).u32();
                if group_skips_caster(group.wrapping_sub(0x1a)) {
                    keep = false;
                }
            }
            if keep {
                e.vcall(caster, 0x40, &args![0u32]);
            }
        }
        if typed_call!(FAMILY, 0x008c_4560, process_byte_3d8(e, this)) != 0 {
            typed_call!(
                FAMILY,
                0x008c_3790,
                actor_magic::caster_step(e, Ptr::new(actor))
            );
        }
        if e.mem.u32(actor.wrapping_add(0x8c)) != 0 {
            e.call(0x0081_8b10, &args![caster, step]);
        }
        let target = Ptr::new(actor.wrapping_add(MAGIC_TARGET));
        typed_call!(
            magic::FAMILY,
            0x0082_3c40,
            magic_target::update_target(e, target, f32::from_bits(step))
        );
        if e.vcall(actor, 0x22c, &args![0u32]).u8() == 0 {
            if e.vcall(actor, 0x360, &[]).u8() != 0 {
                let amount = f32::from_bits(step);
                typed_call!(FAMILY, 0x0088_b660, restore_action_points(e, this, amount));
            }
            if process_of(e, actor) != 0
                && typed_call!(
                    FAMILY,
                    0x008a_ced0,
                    process_flag(e, Ptr::new(process_of(e, actor)), 0x2000_0000)
                )
            {
                let amount = f32::from_bits(step);
                typed_call!(FAMILY, 0x0088_b510, restore_health(e, this, amount));
            }
            let flagged = process_of(e, actor) != 0
                && typed_call!(
                    FAMILY,
                    0x008a_ced0,
                    process_flag(e, Ptr::new(process_of(e, actor)), 0x4000_0000)
                );
            // `FCOMP` with 0.0, `TEST AH, 5`, `JP`: a fatigue below 0 (not a NaN).
            if flagged || typed_call!(FAMILY, 0x0089_3500, fatigue(e, this)) < zero {
                let amount = f32::from_bits(step);
                typed_call!(FAMILY, 0x0088_b5a0, restore_fatigue(e, this, amount));
            }
            e.vcall(actor, 0x3dc, &args![step]);
        }
        e.mem.set_u32(clock_at, x87_quiet_bits(clock));
        e.call(SCOPE_LEAVE, &args![scope]);
    });
}

// ---- The timed update --------------------------------------------------------------------------

// Typed from 008b3230
/// The timed update of an actor that is not the player (`thiscall(actor, time)`, `RET 4`), inside
/// the profiling scope (id 0x2d, line 0x5d06). With a process: the elapsed time (the
/// time; when exactly 0.0 and the process type (`00931850`) is 0, the frame time, times the VATS
/// multiplier for the VATS target in VATS mode 4), times the animation's speed (`004e3d00`) when
/// the actor value owner's slot 8 answers above 0 for 0x33 and the animation (slot 0x1e4) is set,
/// goes to the mover's slot 0x14. A creature (slot 0x21c; base form kind 6 or 7, `0059f3a0`) with a
/// movement sound (`005f92d0` with 10) and 3D (slot 0x1d0) plays it while it moves (`004938e0` or
/// `008a3b30`) and is not in the state of slot 0x22c(0), stops it otherwise, and stops and releases
/// it in that state, keeping the sound handle (a 16-byte stack object) in the extra data.
pub fn timed_update(e: &mut Engine, this: Ptr, time: f32) {
    // The frame below the exception record (`SUB ESP, 0x74`): the scope at +0x74, the handle at
    // +0x54, the sound data at +0x30 and the temporary handle at +0x24.
    e.with_stack(0x84, |e, frame| {
        let scope = frame.addr().wrapping_add(0x74);
        e.call(
            SCOPE_ENTER,
            &args![scope, 0x2du32, 1u32, 0x0108_4918u32, 0x5d06u32],
        );
        timed_update_body(e, frame.addr(), this, time);
        e.call(SCOPE_LEAVE, &args![scope]);
    });
}

fn timed_update_body(e: &mut Engine, frame: u32, this: Ptr, time: f32) {
    let actor = this.addr();
    if actor == e.mem.u32(PLAYER) {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let mut elapsed = x87_quiet_bits(time.to_bits());
        // `TEST AH, 0x44`, `JP`: only exactly 0.0 takes the frame time.
        if x87_load32(elapsed) == 0.0
            && typed_call!(
                FAMILY,
                0x0093_1850,
                mobile_object::current_process_type(e, this)
            ) == 0
        {
            let mode = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_STATE));
            if mode == 4 && actor == e.mem.u32(VATS_TARGET) {
                let frame_time = frame_time(e);
                let multiplier = e.call(VATS_MULTIPLIER, &args![VATS_STATE]).f64();
                elapsed = x87_store32(x87_mul(multiplier, frame_time));
            } else {
                elapsed = x87_store32(frame_time(e));
            }
        }
        let owner = actor.wrapping_add(VALUE_OWNER);
        if e.vcall(owner, 8, &args![0x33u32]).i32() > 0 && e.vcall(actor, 0x1e4, &[]).u32() != 0 {
            let animation = e.vcall(actor, 0x1e4, &[]).u32();
            let speed = e.call(0x004e_3d00, &args![animation]).f64();
            elapsed = x87_store32(x87_mul(speed, x87_m32(elapsed)));
        }
        let mover = e.mem.u32(actor.wrapping_add(MOVER));
        e.vcall(mover, 0x14, &args![pushed(elapsed)]);
    }
    if e.vcall(actor, 0x21c, &[]).u8() == 0 {
        return;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    let kind = if base == 0 {
        -1
    } else {
        e.call(0x0059_f3a0, &args![base]).u8() as i8
    };
    if kind != 6 && kind != 7 {
        return;
    }
    let sound = if base != 0 {
        e.call(0x005f_92d0, &args![base, 0xau32]).u32()
    } else {
        0
    };
    if sound == 0 || e.vcall(actor, 0x1d0, &[]).u32() == 0 {
        return;
    }
    let moving = typed_call!(
        game_update::FAMILY,
        0x0049_38e0,
        game_update::readers::is_moving(e, actor)
    ) || typed_call!(
        FAMILY,
        0x008a_3b30,
        actor_p3::fn_008a3b30(e, Ptr::new(actor))
    ) != 0;
    let play = moving && e.vcall(actor, 0x22c, &args![0u32]).u8() == 0;
    let handle = frame.wrapping_add(0x54);
    let sound_data = frame.wrapping_add(0x30);
    let temporary = frame.wrapping_add(0x24);
    typed_call!(
        extra_data::FAMILY,
        0x0041_a250,
        extra_data::access::sound_handle_init(e, handle)
    );
    let list = e.call(0x005d_43c0, &args![actor]).u32();
    typed_call!(
        extra_data::FAMILY,
        0x0041_8980,
        extra_data::access::creature_movement_sound(e, list, handle)
    );
    let store = |e: &mut Engine| {
        let list = e.call(0x005d_43c0, &args![actor]).u32();
        typed_call!(
            extra_data::FAMILY,
            0x0041_a280,
            extra_data::access::set_creature_movement_sound(e, list, handle)
        );
    };
    let playing = |e: &mut Engine| e.call(0x00ad_8930, &args![handle]).u8() != 0;
    if play && !playing(e) {
        if e.call(0x00ad_8ce0, &args![handle]).u8() == 0 {
            let data = e.call(0x004e_75d0, &args![sound, sound_data]).u32();
            let first = e.mem.u32(data.wrapping_add(4));
            let flags = e.call(0x005e_39b0, &args![first]).u32() | 2;
            let file_name = e.call(0x0051_1840, &args![sound]).u32();
            let audio = typed_call!(
                game_update::FAMILY,
                0x0045_3a70,
                game_update::readers::audio(e)
            );
            let created = e
                .call(
                    0x00ad_7480,
                    &args![audio, temporary, file_name, flags, sound],
                )
                .u32();
            typed_call!(
                extra_data::FAMILY,
                0x0041_8900,
                extra_data::access::sound_handle_copy(e, handle, created)
            );
            // The temporary handle's destructor (`00483710`) does nothing.
            e.call(0x004f_15a0, &args![handle, 1u32]);
            store(e);
            let follow = e.vcall(actor, 0x1d0, &[]).u32();
            e.call(0x00ad_8f20, &args![handle, follow]);
        }
        if !playing(e) {
            let position = e.vcall(actor, 0x1f4, &[]).u32();
            e.call(0x0068_a7d0, &args![handle, position]);
            e.call(0x00ad_8830, &args![handle, 0u32]);
            store(e);
        }
    } else if !play && playing(e) {
        e.call(0x00ad_88f0, &args![handle]);
        store(e);
    }
    if e.vcall(actor, 0x22c, &args![0u32]).u8() != 0 && playing(e) {
        e.call(0x00ad_88f0, &args![handle]);
        e.call(0x00ad_8d10, &args![handle]);
        store(e);
    }
    // The handle's destructor (`00483710`) does nothing.
}
