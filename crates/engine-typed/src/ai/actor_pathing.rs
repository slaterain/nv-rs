//! The actor's thunks to its `ActorMover` (`Actor` in its Xbox PDB source unit, `008b30f0` to
//! `008b3d50`): the mover's creation and destruction, the goals and requests the path finding
//! hands it, the move mode, stop, look-at and path state calls, and the one-byte reads and the
//! clear of the mover's own flags.
//!
//! **Native.** The mover (+0x190) is read afresh where the exe reads it, and every call into the
//! `ActorMover` (the `009d...` and `009e...` bodies of the mover unit) is a typed call, but the
//! five whose thunks here return the call's `EAX` (`009dd0a0`, `009dd0c0`, `009de160`, `009de230`
//! and `009de3a0`: the native bodies return nothing); those, the actor's own callees outside this
//! module and the mover's virtual slots (`vcall`) stay calls by address. `Actor::SetMoveMode`
//! (`008b39f0`) is overridable (ITR), so every native caller reaches it by address too. The
//! process is fetched through `008d8520` (a typed call of the leaves), as the exe fetches it. The
//! thunks over the mover's flag bytes and the request builder call their callees in this module
//! as typed calls.
//!
//! **Threads and floats.** These run on main and on the AI threads. Floats are only moved to the
//! mover's callees as the words they are; the one compare (`008b3b30`'s length against 0.0) is
//! the exe's `FCOMP` of the loaded float, false for a NaN.

use super::{actor_life_state, actor_mover, movement, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The actor's mover.
const MOVER: u32 = 0x190;
/// The mover's flag bytes: `bStopMovementNextUpdate`, `bFaceTargetPoint`, `bWaitingForPath`.
const STOP_MOVEMENT_NEXT_UPDATE: u32 = 0x72;
const FACE_TARGET_POINT: u32 = 0x73;
const WAITING_FOR_PATH: u32 = 0x74;
/// `operator new` and the actor's in-combat byte (`00493bb0`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const IS_IN_COMBAT: u32 = 0x0049_3bb0;
/// 0.0 as a double (`01012060`).
const ZERO_DOUBLE: u32 = 0x0101_2060;

/// The actor's mover.
fn mover_of(e: &Engine, actor: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(actor.addr().wrapping_add(MOVER)))
}

/// The actor's process through `008d8520`.
fn process_of(e: &mut Engine, actor: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor.addr()))
}

/// The path finding's last argument: `value`, or when that is 0 the process's (`008d8520`) slot
/// 0x254 answer for the actor.
fn default_last(e: &mut Engine, actor: Ptr, value: u32) -> u32 {
    if value != 0 {
        return value;
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x254, &args![actor]).u32()
}

// Typed from 008b30f0
/// Creates the actor's `ActorMover` (0x88 bytes, `009dad00`) and stores it in the mover word.
pub fn create_mover(e: &mut Engine, this: Ptr) {
    let memory = e.call(OPERATOR_NEW, &args![0x88u32]).u32();
    let mover = if memory != 0 {
        typed_call!(
            FAMILY,
            0x009d_ad00,
            actor_mover::new(e, Ptr::new(memory), this)
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(this.addr().wrapping_add(MOVER), mover);
}

// Typed from 008b3180
/// `Actor::DestroyActorMover` (Xbox PDB): when the actor has extra data (`005d43c0`), tells the
/// path manager to forget the inventory pointers of the actor's container changes (`00418520`,
/// `0047d0b0`, `006ebd10`); then deletes the mover (virtual destructor, slot 0, with the delete
/// flag) and clears the word.
pub fn destroy_mover(e: &mut Engine, this: Ptr) {
    if e.call(0x005d_43c0, &args![this]).u32() != 0 {
        let extra = e.call(0x005d_43c0, &args![this]).u32();
        let changes = e.call(0x0041_8520, &args![extra]).u32();
        let manager = e.call(0x0047_d0b0, &args![]).u32();
        e.call(0x006e_bd10, &args![manager, changes]);
    }
    let mover = mover_of(e, this);
    if !mover.is_null() {
        e.vcall(mover.addr(), 0, &args![1u32]);
        e.mem.set_u32(this.addr().wrapping_add(MOVER), 0);
    }
}

// Typed from 008b3200
/// Passes `value` on to the mover (`009dc950`) when there is one.
pub fn pass_to_mover(e: &mut Engine, this: Ptr, value: u32) {
    let mover = mover_of(e, this);
    if !mover.is_null() {
        typed_call!(
            FAMILY,
            0x009d_c950,
            actor_mover::handle_deleted_reference(e, mover, Ptr::new(value))
        );
    }
}

// Typed from 008b3630
/// `Actor::SetPathfindingGoal` (Xbox PDB): for a goal that fails `0069e390`, passes the process's
/// (`008d8520`) slot 0x254 answer to `006d61e0` of the goal; then hands the goal to the mover
/// (`009dba30`) and answers its low byte.
pub fn set_pathfinding_goal(e: &mut Engine, this: Ptr, goal: u32) -> bool {
    if goal != 0 && e.call(0x0069_e390, &args![goal]).u32() == 0 {
        let process = process_of(e, this);
        let value = e.vcall(process, 0x254, &args![this]).u32();
        e.call(0x006d_61e0, &args![goal, value]);
    }
    let mover = mover_of(e, this);
    typed_call!(
        FAMILY,
        0x009d_ba30,
        actor_mover::request_path(e, mover, Ptr::new(goal))
    )
}

// Typed from 008b3690
/// `Actor::SetPathfindingGoal_ov2` (Xbox PDB): the mover's `009dba50` with `last` defaulting to
/// the process's slot 0x254 answer; answers its low byte.
pub fn set_pathfinding_goal_ov2(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: f32,
    last: u32,
) -> bool {
    let last = default_last(e, this, last);
    let mover = mover_of(e, this);
    typed_call!(
        FAMILY,
        0x009d_ba50,
        actor_mover::set_goal(
            e,
            mover,
            Ptr::new(first),
            Ptr::new(second),
            Ptr::new(third),
            fourth,
            Ptr::new(last)
        )
    )
}

// Typed from 008b36f0
/// `Actor::SetPathfindingGoal_ov3` (Xbox PDB): the mover's `009dbb10` with `last` defaulting to
/// the process's slot 0x254 answer; answers its low byte.
pub fn set_pathfinding_goal_ov3(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: f32,
    last: u32,
) -> bool {
    let last = default_last(e, this, last);
    let mover = mover_of(e, this);
    typed_call!(
        FAMILY,
        0x009d_bb10,
        actor_mover::set_goal_at_reference(e, mover, Ptr::new(first), second, Ptr::new(last))
    )
}

// Typed from 008b3750
/// The mover's `009dbb60` with `last` defaulting to the process's slot 0x254 answer; answers its
/// low byte.
#[allow(clippy::too_many_arguments)]
pub fn set_pathfinding_goal_with_float(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: f32,
    fifth: f32,
    last: u32,
) -> bool {
    let last = default_last(e, this, last);
    let mover = mover_of(e, this);
    typed_call!(
        FAMILY,
        0x009d_bb60,
        actor_mover::set_goal_with_float(
            e,
            mover,
            Ptr::new(first),
            Ptr::new(second),
            Ptr::new(third),
            fourth,
            fifth,
            Ptr::new(last)
        )
    )
}

// Typed from 008b37c0
/// The mover's `009dbc30` with `last` defaulting to the process's slot 0x254 answer.
pub fn set_pathfinding_goal_at_reference_with_float(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: f32,
    last: u32,
) {
    let last = default_last(e, this, last);
    let mover = mover_of(e, this);
    typed_call!(
        FAMILY,
        0x009d_bc30,
        actor_mover::set_goal_at_reference_with_float(
            e,
            mover,
            Ptr::new(first),
            second,
            Ptr::new(last)
        )
    );
}

// Typed from 008b3820
/// `Actor::GetCurrentPathingRequest` (Xbox PDB): `006838b0` of the mover.
pub fn current_pathing_request(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    e.call(0x0068_38b0, &args![mover]).u32()
}

// Typed from 008b3840
/// `Actor::GetCurrentPathfindingGoal` (Xbox PDB): `009de2b0` of the mover.
pub fn current_pathfinding_goal(e: &mut Engine, this: Ptr, goal: u32) -> u32 {
    let mover = mover_of(e, this);
    u32::from(typed_call!(
        FAMILY,
        0x009d_e2b0,
        actor_mover::path_end_position(e, mover, Ptr::new(goal))
    ))
}

// Typed from 008b3860
/// `009de330` of the mover.
pub fn path_end_location(e: &mut Engine, this: Ptr, argument: u32) -> u32 {
    let mover = mover_of(e, this);
    u32::from(typed_call!(
        FAMILY,
        0x009d_e330,
        actor_mover::path_end_location(e, mover, Ptr::new(argument))
    ))
}

// Typed from 008b3880
/// `Actor::BuildRequest` (Xbox PDB): `009dbc90` with the actor as its first word; when the actor's
/// in-combat byte (`00493bb0`) is set, `008ad8f0(target, 0)` follows.
#[allow(clippy::too_many_arguments)]
pub fn build_request(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    second: u32,
    third: u32,
    fourth: u32,
    value: f32,
    last: u32,
) {
    typed_call!(
        FAMILY,
        0x009d_bc90,
        actor_mover::fill_request(
            e,
            this,
            Ptr::new(target),
            Ptr::new(second),
            Ptr::new(third),
            Ptr::new(fourth),
            value,
            Ptr::new(last)
        )
    );
    if e.call(IS_IN_COMBAT, &args![this]).u8() != 0 {
        typed_call!(
            FAMILY,
            0x008a_d8f0,
            actor_life_state::set_byte_9b(e, Ptr::new(target), 0u8)
        );
    }
}

// Typed from 008b38d0
/// `Actor::BuildRequest_ov2` (Xbox PDB): resolves the cell and world space from `place` (the
/// actor's own, `008d6f30` and `00575d70`, when 0; `place` itself when its form kind (`00401170`)
/// is 0x39 for the first or 0x41 for the second) and builds the request ([`build_request`]).
pub fn build_request_ov2(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    second: u32,
    place: u32,
    value: f32,
    last: u32,
) {
    let mut first_place = 0;
    let mut second_place = 0;
    if place == 0 {
        first_place = e.call(0x008d_6f30, &args![this]).u32();
        second_place = e.call(0x0057_5d70, &args![this]).u32();
    } else if e.call(0x0040_1170, &args![place]).u32() == 0x39 {
        first_place = place;
    } else if e.call(0x0040_1170, &args![place]).u32() == 0x41 {
        second_place = place;
    }
    typed_call!(
        FAMILY,
        0x008b_3880,
        build_request(
            e,
            this,
            target,
            second,
            first_place,
            second_place,
            value,
            last
        )
    );
}

// Typed from 008b3960
/// `Actor::IsPathValid` (Xbox PDB): `009de3e0` of the mover.
pub fn is_path_valid(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    u32::from(typed_call!(
        FAMILY,
        0x009d_e3e0,
        actor_mover::is_path_valid(e, mover)
    ))
}

// Typed from 008b3980
/// `009dcab0` of the mover.
pub fn current_path_node(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    typed_call!(FAMILY, 0x009d_cab0, actor_mover::current_node(e, mover))
}

// Typed from 008b39a0
/// `009de110` of the mover.
pub fn path_node_location(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    let mover = mover_of(e, this);
    u32::from(typed_call!(
        FAMILY,
        0x009d_e110,
        actor_mover::node_location(e, mover, first, second)
    ))
}

// Typed from 008b39d0
/// `Actor::GetFailedPathDestination` (Xbox PDB): `009de460` of the mover.
pub fn failed_path_destination(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    typed_call!(
        FAMILY,
        0x009d_e460,
        actor_mover::failed_path_destination(e, mover)
    )
}

// Typed from 008b39f0
/// `Actor::SetMoveMode` (Xbox PDB): slot 4 of the mover (`SetMoveModePreference`). Overridable
/// (ITR): native callers reach it by address.
pub fn set_move_mode(e: &mut Engine, this: Ptr, mode: u32) -> u32 {
    let mover = mover_of(e, this);
    e.vcall(mover.addr(), 0x4, &args![mode]).u32()
}

// Typed from 008b3a20
/// `Actor::ForceMoveMode` (Xbox PDB): slot 0xc of the mover.
pub fn force_move_mode(e: &mut Engine, this: Ptr, mode: u32) -> u32 {
    let mover = mover_of(e, this);
    e.vcall(mover.addr(), 0xc, &args![mode]).u32()
}

// Typed from 008b3a50
/// `Actor::ClearForcedMoveMode` (Xbox PDB): slot 0x10 of the mover.
pub fn clear_forced_move_mode(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    e.vcall(mover.addr(), 0x10, &args![]).u32()
}

// Typed from 008b3ab0
/// `Actor::StopMoving` (Xbox PDB): `009dd0a0` of the mover.
pub fn stop_moving(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    e.call(0x009d_d0a0, &args![mover]).u32()
}

// Typed from 008b3ad0
/// `Actor::ForceStopMoving` (Xbox PDB): `009dd0c0` of the mover.
pub fn force_stop_moving(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    e.call(0x009d_d0c0, &args![mover]).u32()
}

// Typed from 008b3af0
/// Runs [`clear_stop_movement`] on the actor's mover.
pub fn clear_stop_movement_of_actor(e: &mut Engine, this: Ptr) {
    let mover = mover_of(e, this);
    typed_call!(FAMILY, 0x008b_3b10, clear_stop_movement(e, mover));
}

// Typed from 008b3b10
/// The mover's `bStopMovementNextUpdate` (+0x72) cleared.
pub fn clear_stop_movement(e: &mut Engine, this: Ptr) {
    e.mem
        .set_u8(this.addr().wrapping_add(STOP_MOVEMENT_NEXT_UPDATE), 0);
}

// Typed from 008b3b30
/// Writes a 12-byte vector to `out` and returns `out`: with `value <= 0.0` the 12 bytes `00436aa0`
/// of the actor returns, otherwise the result of `009dcc80(mover, out, value)`.
pub fn vector_at(e: &mut Engine, this: Ptr, out: Ptr, value: f32) -> Ptr {
    let zero = f64::from_bits(e.mem.u64(ZERO_DOUBLE));
    if f64::from(value) <= zero {
        let source = e.call(0x0043_6aa0, &args![this]).u32();
        for offset in [0, 4, 8] {
            let word = e.mem.u32(source.wrapping_add(offset));
            e.mem.set_u32(out.addr().wrapping_add(offset), word);
        }
    } else {
        let mover = mover_of(e, this);
        typed_call!(
            FAMILY,
            0x009d_cc80,
            actor_mover::approximate_location(e, mover, out, value)
        );
    }
    out
}

// Typed from 008b3b90
/// `0097f2f0` of the mover.
pub fn is_pathing_failed(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    e.call(0x0097_f2f0, &args![mover]).u32()
}

// Typed from 008b3bb0
/// `Actor::IsPathingComplete` (Xbox PDB): `009dcd40` of the mover.
pub fn is_pathing_complete(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    u32::from(typed_call!(
        FAMILY,
        0x009d_cd40,
        movement::is_pathing_complete(e, mover)
    ))
}

// Typed from 008b3bf0
/// `Actor::IsWaitingOnPath` (Xbox PDB): [`waiting_for_path`] of the actor's mover.
pub fn is_waiting_on_path(e: &mut Engine, this: Ptr) -> u8 {
    let mover = mover_of(e, this);
    typed_call!(FAMILY, 0x008b_3c10, waiting_for_path(e, mover))
}

// Typed from 008b3c10
/// The mover's `bWaitingForPath` (+0x74).
pub fn waiting_for_path(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(WAITING_FOR_PATH))
}

// Typed from 008b3c30
/// `Actor::IsRotating` (Xbox PDB): `009ddb50` of the mover.
pub fn is_rotating(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    u32::from(typed_call!(
        FAMILY,
        0x009d_db50,
        actor_mover::is_rotating(e, mover)
    ))
}

// Typed from 008b3c50
/// `009dcb30` of the mover.
pub fn path_handler_slot_3c(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    u32::from(typed_call!(
        FAMILY,
        0x009d_cb30,
        actor_mover::handler_slot_3c(e, mover)
    ))
}

// Typed from 008b3c70
/// [`stop_movement_next_update`] of the actor's mover.
pub fn stop_movement_next_update_of_actor(e: &mut Engine, this: Ptr) -> u8 {
    let mover = mover_of(e, this);
    typed_call!(FAMILY, 0x008b_3c90, stop_movement_next_update(e, mover))
}

// Typed from 008b3c90
/// The mover's `bStopMovementNextUpdate` (+0x72).
pub fn stop_movement_next_update(e: &mut Engine, this: Ptr) -> u8 {
    e.mem
        .u8(this.addr().wrapping_add(STOP_MOVEMENT_NEXT_UPDATE))
}

// Typed from 008b3cb0
/// `009de3a0` of the mover.
pub fn set_detection_door(e: &mut Engine, this: Ptr, argument: u32) -> u32 {
    let mover = mover_of(e, this);
    e.call(0x009d_e3a0, &args![mover, argument]).u32()
}

// Typed from 008b3cd0
/// `Actor::SetLookAtTarget` (Xbox PDB): `009de160` of the mover with the point's three floats.
pub fn set_look_at_target(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) -> u32 {
    let mover = mover_of(e, this);
    e.call(0x009d_e160, &args![mover, x, y, z]).u32()
}

// Typed from 008b3d10
/// The mover's `bFaceTargetPoint` (+0x73).
pub fn face_target_point(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(FACE_TARGET_POINT))
}

// Typed from 008b3d30
/// `Actor::ClearLookAtTarget` (Xbox PDB): `009de230` of the mover.
pub fn clear_look_at_target(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    e.call(0x009d_e230, &args![mover]).u32()
}

// Typed from 008b3d50
/// `00460140` of the mover.
pub fn cached_move_delta(e: &mut Engine, this: Ptr) -> u32 {
    let mover = mover_of(e, this);
    e.call(0x0046_0140, &args![mover]).u32()
}
