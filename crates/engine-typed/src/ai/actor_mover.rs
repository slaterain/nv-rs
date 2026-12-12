//! `ActorMover` (the Xbox PDB's `fallout/ai/movement/actormover` unit): the object that walks one
//! actor along a path. It holds the current path request (+0x1c, an `NiPointer`), the solved path
//! (+0x20, an `NiPointer`), the `ActorPathHandler` that follows it (+0x24) and the path manager's
//! message queue (+0x30, an `NiPointer`); every function of the unit (batch ai-014) beside the four
//! already in [`super::movement`] and [`super::actor_frame`] (`009dcd40`, `009dcdb0`, `009ddb70`,
//! `005f36f0`) and the `NiPointer` assignment (`006e5cc0`).
//!
//! The record (0x88 bytes on the PC; Xbox PDB names, checked against the PC code by the
//! translation): `LookAtPoint` (+0x04), `CachedMoveDelta` (+0x10), `spCurrentRequest` (+0x1c),
//! `spCurrentPath` (+0x20), `pCurrentPathHandler` (+0x24), `pActor` (+0x28), `DetectionDoorID`
//! (+0x2c), `spMessageQueue` (+0x30), `uiPreferredMoveMode` (+0x34), `uiForcedMoveMode` (+0x38),
//! `iCachedLastValidMoveMode` (+0x3c), `iPreviousNode` and `iNextNode` (+0x40, +0x42, 16-bit),
//! `FailedPathDestination` (+0x44, a `PathingLocation`), `eState` (+0x6c, a dword), the flag bytes
//! +0x70 to +0x78 (`bPathingFailed`, `bForceMoveMode`, `bStopMovementNextUpdate`,
//! `bFaceTargetPoint`, `bWaitingForPath`, `bActorChangedProcessLevel`, `bInDialog`,
//! `bHaveValidDeltaThisFrame`, `bStopCurrentMoveAnim`) and the failure timing (+0x7c, +0x80,
//! +0x84).
//!
//! In place of a call (each read from the exe): an `NiPointer`'s held pointer (`00559450`, its word),
//! a reference's process (`008d8520`, +0x68), parent cell (`008d6f30`, +0x40), base form
//! (`004181e0`, +0x20), form flag 0x10 (`0050d4a0`, +8) and +0x24 block (`00430830`); a process's
//! level (`0045cd60`, +0x28) and form id (`0084e3a0`, +0xc); a request's origin (`0048d150`, +0xc),
//! destination (`006a9540`, +0x34), holder (`00984230`, +0xb0), allow-incomplete, face-target and
//! goal bytes (`006a9560` +0x9b, `00505c00` +0x99), goal angle, Z delta and target radius
//! (`00507e10` +0x8c, `0051b860` +0x70, `009b0bd0` +0x74, each an `FLD`) and its one-store setters
//! (`006e2b50` +0x98, `006e2b70` +0x9d, `006e2b90` +0x9e, `008df1c0` +0xa1, the `FLD`/`FSTP` ones
//! `006d3b00` +0x74 and `006d3ae0` +0x68, and `008e7c20`: +0x8c and the byte +0x99 set); a
//! location's world space and word +0x18 (`00441110`, `009611e0`), its flag 2 test and set
//! (`006a9520`, `006d2c00`, bit 1 of the byte +0x26), its position copied out (`005c3420`, three
//! words from +4); a path's node count (`005a4320`, the array +8's count at +0x10), its second
//! array's count (`008b6800`, +0x28), the empty test of either array (`0076b610`), its byte +0x40
//! (`006b05d0`); a node's flags test (`006e2330`, both low bits), flag 1 (`006ca830`) and location
//! (`00717e50`, +4); a cell's loaded (`00450ff0`, the byte +0x26 is 6) and interior (`00425fd0`,
//! bit 0 of +0x24) tests; the global
//! flags' bit 2 of +0x244 (`0042ce10`); the game timer's time (`00825c00`, +0x14) and frame time
//! (`0084d030`, the float +0xc); and the empty debug stub (`00483710`).
//!
//! Calls by address: `00881860` and `008ad1c0` hold an extender's seam, and `009334b0` is
//! overridable.
//!
//! Floats: the AI threads and main run this, and the arithmetic is the translation's: each sum,
//! product and quotient formed in a double and rounded once to a float where the exe stores one; a
//! float the exe copies through the x87 stack (`FLD`/`FSTP`) has a signalling NaN quieted.

use super::base_process::low_half;
use super::{
    actor_core_packages, actor_frame, actor_life_state, actor_p2_equip, actor_p3, actor_p6b,
    actor_pathing, actor_reactions, actor_steps, actor_update, mobile_object, movement, word_as,
    FAMILY,
};
use crate::{animation, crt, forms, pathing, save, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `LookAtPoint` and `CachedMoveDelta`.
const LOOK_AT_POINT: u32 = 0x04;
const CACHED_MOVE_DELTA: u32 = 0x10;
/// `spCurrentRequest`, `spCurrentPath`, `pCurrentPathHandler`, `pActor`, `DetectionDoorID`,
/// `spMessageQueue`.
const REQUEST: u32 = 0x1c;
const PATH: u32 = 0x20;
const HANDLER: u32 = 0x24;
const ACTOR: u32 = 0x28;
const DETECTION_DOOR: u32 = 0x2c;
const MESSAGE_QUEUE: u32 = 0x30;
/// `uiPreferredMoveMode`, `uiForcedMoveMode`, `iCachedLastValidMoveMode`.
const PREFERRED_MODE: u32 = 0x34;
const FORCED_MODE: u32 = 0x38;
const CACHED_MODE: u32 = 0x3c;
/// `iPreviousNode`, `iNextNode` (16-bit).
const PREVIOUS_NODE: u32 = 0x40;
const NEXT_NODE: u32 = 0x42;
/// `FailedPathDestination` (a `PathingLocation`).
const FAILED_DESTINATION: u32 = 0x44;
/// `eState`.
const STATE: u32 = 0x6c;
/// The flag bytes.
const PATHING_FAILED: u32 = 0x70;
const FORCE_MOVE_MODE: u32 = 0x71;
const STOP_NEXT_UPDATE: u32 = 0x72;
const FACE_TARGET_POINT: u32 = 0x73;
const WAITING_FOR_PATH: u32 = 0x74;
const LEVEL_CHANGED: u32 = 0x75;
const IN_DIALOG: u32 = 0x76;
const VALID_DELTA: u32 = 0x77;
const STOP_MOVE_ANIM: u32 = 0x78;
/// `iLastFailureTimeStamp`, `iFirstFailureTimeStamp`, `iContinuedFailureCount`.
const LAST_FAILURE: u32 = 0x7c;
const FIRST_FAILURE: u32 = 0x80;
const FAILURE_COUNT: u32 = 0x84;

/// `ACTOR_MOVER_STATE` (Xbox PDB): init, moving, rotating, finished, failed, failed in the process
/// update.
const STATE_INIT: u32 = 1;
const STATE_MOVING: u32 = 3;
const STATE_ROTATING: u32 = 4;
const STATE_FINISHED: u32 = 6;
const STATE_FAILED: u32 = 7;
const STATE_FAILED_PROCESS_UPDATE: u32 = 8;

/// The vtable the constructor installs.
const VTABLE: u32 = 0x0109_223c;
/// `PathingLocation`'s destructor (`thiscall(location)`: its base vtable `0102583c` back in).
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
/// The point the code copies (three words) to clear one.
const UNSET_POINT: u32 = 0x011f_426c;
/// `50.0`, `0.0`, `0.5`, `100.0`, `0.001` and `0.6` (doubles).
const FIFTY: u32 = 0x0101_e2c0;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HALF: u32 = 0x0101_1588;
const HUNDRED: u32 = 0x0101_7a40;
const MILLISECONDS_TO_SECONDS: u32 = 0x0101_6978;
const ACTOR_FLOAT_SCALE: u32 = 0x0102_90b8;
/// The failure time-outs (floats): the actor visible, hidden, the request's ends across water.
const FAILURE_TIMEOUT_VISIBLE: u32 = 0x0109_222c;
const FAILURE_TIMEOUT_HIDDEN: u32 = 0x0109_2230;
const FAILURE_TIMEOUT_WATER: u32 = 0x0109_2234;
/// The replacement request's target radius, and how far short of a path's end the actor is placed
/// (floats).
const FAILURE_TARGET_RADIUS: u32 = 0x0101_7b78;
const PATH_MARGIN_SHORT: u32 = 0x0101_e704;
const PATH_MARGIN_LONG: u32 = 0x0103_2adc;
/// The player character, the `TES` pointer and the global flags object (pointers).
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const TES_POINTER: u32 = 0x011d_ea10;
const GLOBAL_FLAGS_OBJECT: u32 = 0x011d_df38;
/// The game timer object: its time (+0x14) and frame time (+0xc).
const GLOBAL_TIMER_OBJECT: u32 = 0x011f_6394;
/// `PATHFINDING: Actor %s (0x%08x) is using a stale path (the navmesh changed), forcing a failure`.
const STALE_PATH_FORMAT: u32 = 0x0109_2278;

/// `operator new`, `operator delete` and the game heap's allocator.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const ALLOCATE: u32 = 0x00aa_13e0;
/// The message queue: its object's constructor and its `NiPointer`'s assignment.
const QUEUE_CONSTRUCT: u32 = 0x008d_f900;
const QUEUE_POINTER_SET: u32 = 0x0090_57d0;
/// `PathManager::BuildPath` (request copy, queue copy, a flag).
const BUILD_PATH: u32 = 0x006e_b9d0;
/// `PathingLocation::ClearTriangleData`, the location at an actor (`PathingLocation_ov3`) and its
/// nav mesh resolve (`ResolveNavMeshInfo`), and the nav mesh test the load makes.
const LOCATION_CLEAR_TRIANGLE: u32 = 0x006d_dbe0;
const LOCATION_FROM_ACTOR: u32 = 0x006d_cd70;
const LOCATION_RESOLVE_NAV_MESH: u32 = 0x006d_d6f0;
const LOCATION_NAV_MESH_TEST: u32 = 0x006d_d540;
/// The request classes' copy constructors not yet native (by type: 3, 4, 7, 8).
const REQUEST_COPY_3: u32 = 0x006e_5400;
const REQUEST_COPY_4: u32 = 0x006e_5640;
const REQUEST_COPY_7: u32 = 0x006e_5db0;
const REQUEST_COPY_8: u32 = 0x006e_4d20;
/// The handlers' constructors: the detailed one alone (actor, mover), and the detailed and virtual
/// ones for a path (actor, mover, the path's `NiPointer`, request); the detailed handler's
/// hand-over (`cdecl`: actor, request, handler).
const DETAILED_HANDLER_SIMPLE: u32 = 0x009d_ff40;
const DETAILED_HANDLER: u32 = 0x009e_0190;
const VIRTUAL_HANDLER: u32 = 0x009e_a770;
const HANDLER_ATTACH: u32 = 0x009e_71b0;
/// Reports to the task queue (`0087b650`: actor, position; `0087b190`: actor).
const REPORT_PATH_END: u32 = 0x0087_b650;
const REPORT_MOVE_DONE: u32 = 0x0087_b190;
/// The `TES` water height at a position in a cell, its nav mesh info map, the grid coordinates'
/// pack.
const WATER_HEIGHT_AT: u32 = 0x0045_cbc0;
const NAV_MESH_INFO_MAP: u32 = 0x0045_af00;
const PACK_GRID_COORDS: u32 = 0x0058_7410;
/// `TESObjectREFR`'s world space, relevant water height, move to a new space and location set;
/// `TESWorldSpace::GetCellFromWorldCoord`.
const GET_WORLD_SPACE: u32 = 0x0057_5d70;
const GET_WATER_HEIGHT: u32 = 0x0057_b0a0;
const MOVE_REF_TO_NEW_SPACE: u32 = 0x0057_3800;
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
const GET_CELL_FROM_WORLD_COORD: u32 = 0x0058_7550;
/// `MobileObject::GetDesiredProcessLevel` (overridable).
const GET_DESIRED_PROCESS_LEVEL: u32 = 0x0093_34b0;
/// The actor's: movement stop, furniture leave, `CanMove`, movement test, speed, `IsVisible`,
/// slot 0x218 answer, `IsFollowing_ov2`, follow fallback, a float, placement and request byte
/// setter.
const ACTOR_STOP_MOVEMENT: u32 = 0x0088_1860;
const ACTOR_SLOT_218: u32 = 0x008e_ea60;
const ACTOR_PLACE: u32 = 0x008a_d1c0;
/// The animation's delta, table element and `ShouldBeMoving`.
const ANIMATION_GET_DELTA: u32 = 0x0049_4390;
const ANIMATION_ELEMENT: u32 = 0x0049_1040;
const ANIMATION_SHOULD_BE_MOVING: u32 = 0x0049_5be0;
/// A float's rounding (`004e4450`) and `GetZAngleFromVector`.
const FLOAT_ROUND: u32 = 0x004e_4450;
const Z_ANGLE_FROM_VECTOR: u32 = 0x004b_13c0;
/// The save buffer's byte writer, the load buffer's reader and `LoadFormID_ov2`.
const SAVE_BYTES: u32 = 0x0086_5e50;
const LOAD_BYTES: u32 = 0x0086_4980;
const LOAD_FORM_ID: u32 = 0x0086_48e0;
/// The debug print (overridable).
const PRINT_LINE: u32 = 0x005b_5e40;
/// `ActorPathingMessage`'s constructor and destructor.
const MESSAGE_CONSTRUCT: u32 = 0x006e_9bd0;
const MESSAGE_DESTRUCT: u32 = 0x0080_0190;
/// `InitLoadGame`'s object holder, its value and the request's attach.
const SLOT_OBJECT_HOLDER: u32 = 0x004f_b070;
const SLOT_OBJECT_VALUE: u32 = 0x009d_9f20;
const REQUEST_ATTACH: u32 = 0x009d_9ec0;

// ---- The record and the objects it reads ---------------------------------------------------

#[inline]
fn word(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

#[inline]
fn flag(e: &Engine, mover: u32, offset: u32) -> bool {
    e.mem.u8(mover.wrapping_add(offset)) != 0
}

#[inline]
fn set_flag(e: &mut Engine, mover: u32, offset: u32, value: bool) {
    e.mem.set_u8(mover.wrapping_add(offset), u8::from(value));
}

#[inline]
fn field(e: &Engine, mover: u32, offset: u32) -> u32 {
    e.mem.u32(mover.wrapping_add(offset))
}

#[inline]
fn set_field(e: &mut Engine, mover: u32, offset: u32, value: u32) {
    e.mem.set_u32(mover.wrapping_add(offset), value);
}

#[inline]
fn node(e: &Engine, mover: u32, offset: u32) -> u16 {
    e.mem.u16(mover.wrapping_add(offset))
}

#[inline]
fn set_node(e: &mut Engine, mover: u32, offset: u32, value: u32) {
    e.mem.set_u16(mover.wrapping_add(offset), low_half(value));
}

/// The held request, path and handler, and the actor.
#[inline]
fn request(e: &Engine, mover: u32) -> u32 {
    field(e, mover, REQUEST)
}

#[inline]
fn path(e: &Engine, mover: u32) -> u32 {
    field(e, mover, PATH)
}

#[inline]
fn handler(e: &Engine, mover: u32) -> u32 {
    field(e, mover, HANDLER)
}

#[inline]
fn actor(e: &Engine, mover: u32) -> u32 {
    field(e, mover, ACTOR)
}

/// A float the exe copies through the x87 stack: a signalling NaN quieted.
#[inline]
fn fpu_copy(value: f32) -> f32 {
    f32::from_bits(x87_quiet_bits(value.to_bits()))
}

/// Twelve bytes copied as three words.
fn copy_point(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 4, 8] {
        let w = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), w);
    }
}

/// A request's origin and destination locations.
#[inline]
fn origin(request: u32) -> u32 {
    request.wrapping_add(0x0c)
}

#[inline]
fn destination(request: u32) -> u32 {
    request.wrapping_add(0x34)
}

/// A request's target radius, goal Z delta and goal angle as `FLD` loads them.
#[inline]
fn target_radius(e: &Engine, request: u32) -> f64 {
    f64::from(fpu_copy(e.mem.f32(request.wrapping_add(0x74))))
}

/// A location's flag 2 (bit 1 of the byte +0x26).
#[inline]
fn location_flag_2(e: &Engine, location: u32) -> bool {
    e.mem.u8(location.wrapping_add(0x26)) & 2 != 0
}

/// A location's position copied to `out` (`005c3420`); `out`.
fn position_of(e: &mut Engine, location: u32, out: u32) -> u32 {
    copy_point(e, location.wrapping_add(4), out);
    out
}

/// A path's node count and its second array's count.
#[inline]
fn node_count(e: &Engine, path: u32) -> u32 {
    e.mem.u32(path.wrapping_add(0x10))
}

#[inline]
fn second_count(e: &Engine, path: u32) -> u32 {
    e.mem.u32(path.wrapping_add(0x28))
}

/// A path's byte +0x40.
#[inline]
fn path_flag_40(e: &Engine, path: u32) -> bool {
    e.mem.u8(path.wrapping_add(0x40)) != 0
}

/// A reference's parent cell and process.
#[inline]
fn parent_cell(e: &Engine, reference: u32) -> u32 {
    e.mem.u32(reference.wrapping_add(0x40))
}

#[inline]
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(0x68))
}

/// A cell's loaded test (`00450ff0`) and interior test (`00425fd0`).
#[inline]
fn cell_is_loaded(e: &Engine, cell: u32) -> bool {
    e.mem.u8(cell.wrapping_add(0x26)) == 6
}

#[inline]
fn cell_is_interior(e: &Engine, cell: u32) -> bool {
    e.mem.u8(cell.wrapping_add(0x24)) & 1 != 0
}

/// The game timer's time.
#[inline]
fn timer_now(e: &Engine) -> u32 {
    e.mem.u32(GLOBAL_TIMER_OBJECT + 0x14)
}

/// `(now - stamp)` milliseconds as a float number of seconds: the 32-bit difference loaded as an
/// unsigned 64-bit integer, times `0.001`, rounded once to a float.
#[allow(clippy::cast_possible_truncation)]
fn seconds_since(e: &Engine, stamp: u32) -> f32 {
    let factor = e.mem.f64(MILLISECONDS_TO_SECONDS);
    (f64::from(timer_now(e).wrapping_sub(stamp)) * factor) as f32
}

/// The player.
#[inline]
fn player(e: &Engine) -> u32 {
    e.mem.u32(PLAYER_CHARACTER)
}

/// `PlayerCharacter::IsSleepingorResting` of the player.
fn player_sleeping(e: &mut Engine) -> bool {
    let player = player(e);
    typed_call!(
        FAMILY,
        0x0094_df60,
        movement::is_sleeping_or_resting(e, Ptr::new(player))
    )
}

/// `MobileObject::GetCurrentProcessType`.
fn process_type(e: &mut Engine, actor: u32) -> i32 {
    typed_call!(
        FAMILY,
        0x0093_1850,
        mobile_object::current_process_type(e, Ptr::new(actor))
    )
}

/// `NiPointer::operator=(T*)` (`0066b0d0`) on the `NiPointer` at `at`.
fn set_pointer(e: &mut Engine, at: u32, value: u32) {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(at), Ptr::new(value))
    );
}

/// The `NiPointer` assignment from another `NiPointer` (`006e5cc0`).
fn assign_pointer(e: &mut Engine, at: u32, from: u32) {
    typed_call!(
        FAMILY,
        0x006e_5cc0,
        movement::ni_pointer_assign(e, Ptr::new(at), Ptr::new(from))
    );
}

/// An `ActorPathHandler` deleted through its slot 0 (with 1) when there is one.
fn delete_handler(e: &mut Engine, handler: u32) {
    if handler != 0 {
        e.vcall(handler, 0x00, &args![1u32]);
    }
}

/// The message queue replaced by a new 0x1c-byte object (`00aa13e0`, `008df900`) through
/// `009057d0`.
fn reset_message_queue(e: &mut Engine, mover: u32) {
    let block = e.call(ALLOCATE, &args![0x1cu32]).u32();
    let queue = if block != 0 {
        e.call(QUEUE_CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    e.call(
        QUEUE_POINTER_SET,
        &args![mover.wrapping_add(MESSAGE_QUEUE), queue],
    );
}

/// A detailed handler for the actor alone (`operator new(0xe4)`, `009dff40`), or null.
fn new_simple_handler(e: &mut Engine, mover: u32, actor: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0xe4u32]).u32();
    if block != 0 {
        e.call(DETAILED_HANDLER_SIMPLE, &args![block, actor, mover])
            .u32()
    } else {
        0
    }
}

/// A handler for the path (`operator new(size)`, then `construct` with the actor, the mover, the
/// path's `NiPointer` and the request read after the allocation), or null.
fn new_path_handler(e: &mut Engine, mover: u32, actor: u32, size: u32, construct: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![size]).u32();
    if block != 0 {
        let request = request(e, mover);
        e.call(
            construct,
            &args![block, actor, mover, mover.wrapping_add(PATH), request],
        )
        .u32()
    } else {
        0
    }
}

/// `PathingRequest::SetActor` style lock data from the actor (`006e2b20`).
fn request_set_actor(e: &mut Engine, request: u32, actor: u32) {
    typed_call!(
        pathing::FAMILY,
        0x006e_2b20,
        pathing::requests::set_lock_data_from_actor(e, Ptr::new(request), actor)
    );
}

/// `PathingLocation::operator=` (`006dcce0`).
fn location_assign(e: &mut Engine, to: u32, from: u32) {
    typed_call!(
        pathing::FAMILY,
        0x006d_cce0,
        pathing::location::assign(e, Ptr::new(to), Ptr::new(from))
    );
}

/// `PathingLocation::GetCell` (`006dd4f0`).
fn location_cell(e: &mut Engine, location: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x006d_d4f0,
        pathing::location::cell(e, Ptr::new(location))
    )
}

/// A path's node at an index (`006e78b0`).
fn path_node(e: &mut Engine, path: u32, index: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x006e_78b0,
        pathing::search::solution_node(e, Ptr::new(path), index)
    )
}

/// `out = a - b` (`00439ef0`); `out`.
fn subtract(e: &mut Engine, a: u32, out: u32, b: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(e, Ptr::new(a), Ptr::new(out), Ptr::new(b))
    )
    .addr()
}

/// A point's `x*x + y*y` stored to a float (`00595c80`).
fn length_xy_squared(e: &mut Engine, point: u32) -> f32 {
    typed_call!(
        pathing::FAMILY,
        0x0059_5c80,
        pathing::point::length_xy_squared(e, Ptr::new(point))
    )
}

/// A request checked against a path (`006d53b0`), and from a node (`006d5420`).
fn check_path(e: &mut Engine, request: u32, path: u32) -> i32 {
    typed_call!(
        pathing::FAMILY,
        0x006d_53b0,
        pathing::pathfind_solvers_a::solve_base_no_arguments(e, Ptr::new(request), Ptr::new(path))
    ) as i32
}

fn check_path_from(e: &mut Engine, request: u32, path: u32, index: u32) -> i32 {
    typed_call!(
        pathing::FAMILY,
        0x006d_5420,
        pathing::pathfind_solvers_c::base_solver_run_with_word(
            e,
            Ptr::new(request),
            Ptr::new(path),
            index
        )
    ) as i32
}

/// A `PathingRequest` built (`006e2420`) and destroyed (`006e2620`) in place.
fn request_construct(e: &mut Engine, at: u32) {
    typed_call!(
        pathing::FAMILY,
        0x006e_2420,
        pathing::requests::request_construct(e, Ptr::new(at))
    );
}

fn request_destruct(e: &mut Engine, at: u32) {
    typed_call!(
        pathing::FAMILY,
        0x006e_2620,
        pathing::requests::request_dtor(e, Ptr::new(at))
    );
}

/// `PathingRequest`'s destination set from a location (`006d1bc0`).
fn request_set_destination(e: &mut Engine, request: u32, location: u32) {
    typed_call!(
        pathing::FAMILY,
        0x006d_1bc0,
        pathing::pathfind_accessors::set_embedded_location(
            e,
            Ptr::new(request),
            Ptr::new(location)
        )
    );
}

/// A request's float store through the x87 stack (`FLD`/`FSTP`).
fn set_request_float(e: &mut Engine, request: u32, offset: u32, value: f32) {
    e.mem.set_u32(
        request.wrapping_add(offset),
        x87_quiet_bits(value.to_bits()),
    );
}

/// The actor's base form's swim and fly flags (`005f0b50`, `005f0c40`) stored in a request
/// (`006e2b70` +0x9d, `006e2b90` +0x9e).
fn request_set_swim_and_fly(e: &mut Engine, request: u32, actor: u32) {
    let base = e.mem.u32(actor.wrapping_add(0x20));
    let can_swim = typed_call!(
        forms::FAMILY,
        0x005f_0b50,
        forms::actor_base::creature_flag_10_or_1(e, base)
    );
    e.mem.set_u8(request.wrapping_add(0x9d), u8::from(can_swim));
    let base = e.mem.u32(actor.wrapping_add(0x20));
    let can_fly = typed_call!(
        forms::FAMILY,
        0x005f_0c40,
        forms::actor_base::creature_flag_20(e, base)
    );
    e.mem.set_u8(request.wrapping_add(0x9e), u8::from(can_fly));
}

/// `_ftol2_sse`'s low word.
fn ftol(e: &mut Engine, value: f64) -> i32 {
    let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value));
    crt::signed(crt::low_word(whole))
}

/// `PathManager::BuildPath` with the request and the queue: their `NiPointer` copies built in
/// their own argument slots of `raw` (the request's at +0, the queue's at +4, the flag at +8), as
/// the exe builds them below its frame.
fn build_path(e: &mut Engine, mover: u32, raw: u32, flag: bool) -> bool {
    e.mem.set_u32(raw + 8, u32::from(flag));
    typed_call!(
        pathing::FAMILY,
        0x006e_bf30,
        pathing::path_holders::holder_copy(
            e,
            Ptr::new(raw + 4),
            Ptr::new(mover.wrapping_add(MESSAGE_QUEUE))
        )
    );
    typed_call!(
        scene::FAMILY,
        0x0055_9a40,
        scene::helpers::pointer_copy(e, Ptr::new(raw), Ptr::new(mover.wrapping_add(REQUEST)))
    );
    let manager = typed_call!(
        forms::FAMILY,
        0x0047_d0b0,
        forms::actor_base_data::path_manager_instance(e)
    );
    let queue_copy = e.mem.u32(raw + 4);
    let request_copy = e.mem.u32(raw);
    e.call(BUILD_PATH, &args![manager, request_copy, queue_copy, flag])
        .bool()
}

// ---- Construction, destruction, the current data ---------------------------------------------

// Typed from 009dad00
/// `ActorMover::ActorMover(Actor*)` (Xbox PDB): the vtable, both points cleared to the unset point,
/// the `NiPointer` members and the failed destination built, the actor stored and every state field
/// reset (`uiPreferredMoveMode` `0x101`, `SetPathingFailed(false)`). Returns `this`.
pub fn new(e: &mut Engine, this: Ptr, actor: Ptr) -> Ptr {
    let m = this.addr();
    e.mem.set_u32(m, VTABLE);
    copy_point(e, UNSET_POINT, m.wrapping_add(LOOK_AT_POINT));
    copy_point(e, UNSET_POINT, m.wrapping_add(CACHED_MOVE_DELTA));
    for at in [REQUEST, PATH] {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, Ptr::new(m.wrapping_add(at)), Ptr::NULL)
        );
    }
    typed_call!(
        pathing::FAMILY,
        0x006e_bf60,
        pathing::path_holders::holder_new(e, Ptr::new(m.wrapping_add(MESSAGE_QUEUE)), 0)
    );
    typed_call!(
        pathing::FAMILY,
        0x006d_cbb0,
        pathing::location::new(e, Ptr::new(m.wrapping_add(FAILED_DESTINATION)))
    );
    set_field(e, m, STATE, 0);
    set_field(e, m, ACTOR, actor.addr());
    set_pointer(e, m.wrapping_add(REQUEST), 0);
    set_pointer(e, m.wrapping_add(PATH), 0);
    e.call(
        QUEUE_POINTER_SET,
        &args![m.wrapping_add(MESSAGE_QUEUE), 0u32],
    );
    set_field(e, m, HANDLER, 0);
    set_field(e, m, DETECTION_DOOR, 0);
    set_field(e, m, PREFERRED_MODE, 0x101);
    typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, false));
    set_node(e, m, PREVIOUS_NODE, 0xffff);
    set_node(e, m, NEXT_NODE, 0xffff);
    for at in [
        LEVEL_CHANGED,
        VALID_DELTA,
        STOP_NEXT_UPDATE,
        WAITING_FOR_PATH,
        IN_DIALOG,
        FACE_TARGET_POINT,
        FORCE_MOVE_MODE,
        STOP_MOVE_ANIM,
    ] {
        set_flag(e, m, at, false);
    }
    for at in [
        FORCED_MODE,
        CACHED_MODE,
        LAST_FAILURE,
        FIRST_FAILURE,
        FAILURE_COUNT,
    ] {
        set_field(e, m, at, 0);
    }
    this
}

// Typed from 009daec0
/// `ActorMover`'s scalar deleting destructor (vtable slot 0): the destructor body, then the object
/// freed when bit 0 of `flags` is set. Returns `this`.
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x009d_aef0, destroy(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 009daef0
/// `ActorMover`'s destructor body: the vtable, `ClearCurrentData`, then the members destroyed (the
/// failed destination's vtable, the queue's, the path's and the request's `NiPointer`s).
pub fn destroy(e: &mut Engine, this: Ptr) {
    let m = this.addr();
    e.mem.set_u32(m, VTABLE);
    typed_call!(FAMILY, 0x009d_af80, clear_current_data(e, this));
    e.call(
        LOCATION_DESTRUCT,
        &args![m.wrapping_add(FAILED_DESTINATION)],
    );
    typed_call!(
        pathing::FAMILY,
        0x006e_bf90,
        pathing::path_holders::holder_drop(e, Ptr::new(m.wrapping_add(MESSAGE_QUEUE)))
    );
    for at in [PATH, REQUEST] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, Ptr::new(m.wrapping_add(at)))
        );
    }
}

// Typed from 009daf80
/// `ActorMover::ClearCurrentData` (Xbox PDB): finished; the request and the path dropped, the
/// handler deleted; a path being awaited abandoned with a new message queue; then the virtual
/// `ClearForcedMoveMode` (slot 0x10).
pub fn clear_current_data(e: &mut Engine, this: Ptr) {
    let m = this.addr();
    set_field(e, m, STATE, STATE_FINISHED);
    set_pointer(e, m.wrapping_add(REQUEST), 0);
    set_pointer(e, m.wrapping_add(PATH), 0);
    let handler = handler(e, m);
    if handler != 0 {
        delete_handler(e, handler);
        set_field(e, m, HANDLER, 0);
    }
    if flag(e, m, WAITING_FOR_PATH) {
        reset_message_queue(e, m);
        set_flag(e, m, WAITING_FOR_PATH, false);
    }
    e.vcall(m, 0x10, &[]);
}

// ---- Pathing requests ----------------------------------------------------------------------

// Typed from 009db090
/// Starts pathing for a request (`009dba30`'s body): the request's slot 0x0c, the state init and
/// the data cleared for it; then either the shortcut (origin and destination close, in one area
/// and above the water: finished at once, rotated to the goal angle when the request asks), or a
/// copy of the request built for its type and held, handed to the handler and to
/// `PathManager::BuildPath`: waiting for the path on success, failed otherwise.
pub fn start_pathing(e: &mut Engine, this: Ptr, request: Ptr) -> bool {
    // The exe's frame (0x114 bytes) with 0xc bytes of outgoing arguments below it for `BuildPath`.
    e.with_stack(0xc + 0x114, |e, raw| {
        start_pathing_in_frame(e, this, request.addr(), raw.addr())
    })
}

fn start_pathing_in_frame(e: &mut Engine, this: Ptr, given: u32, raw: u32) -> bool {
    let frame = raw + 0xc;
    let m = this.addr();
    e.vcall(given, 0x0c, &[]);
    set_field(e, m, STATE, STATE_INIT);
    typed_call!(
        FAMILY,
        0x009d_b950,
        clear_data_for_new_pathing_request(e, this, false)
    );
    if let Some(result) = pathing_shortcut(e, this, given, frame) {
        return result;
    }

    let kind = e.vcall(given, 0x10, &[]).u32();
    let size = match kind {
        0 => Some(0xb0u32),
        3 => Some(0xb4),
        4 => Some(0xdc),
        5 => Some(0xd8),
        6 => Some(0xbc),
        7 => Some(0xc0),
        8 => Some(0x10c),
        _ => None,
    };
    if let Some(size) = size {
        let block = e.call(ALLOCATE, &args![size]).u32();
        let object = if block != 0 {
            copy_request(e, kind, block, given)
        } else {
            0
        };
        set_pointer(e, m.wrapping_add(REQUEST), object);
    }

    let held = request(e, m);
    e.call(LOCATION_CLEAR_TRIANGLE, &args![origin(held)]);
    let held = request(e, m);
    e.call(LOCATION_CLEAR_TRIANGLE, &args![destination(held)]);
    let actor = actor(e, m);
    let held = request(e, m);
    request_set_actor(e, held, actor);
    let retry_count = field(e, m, FAILURE_COUNT).wrapping_add(3);
    let held = request(e, m);
    typed_call!(FAMILY, 0x009d_b930, set_retry_count(e, held, retry_count));

    let handler = handler(e, m);
    if !flag(e, m, PATHING_FAILED) && handler != 0 {
        let held = request(e, m);
        e.vcall(handler, 0x38, &args![held]);
    }
    let handler = self::handler(e, m);
    if handler != 0 && e.vcall(handler, 0x34, &[]).bool() {
        let held = request(e, m);
        e.call(HANDLER_ATTACH, &args![actor, held, handler]);
    } else if parent_cell(e, actor) != 0 && cell_is_loaded(e, parent_cell(e, actor)) {
        let held = request(e, m);
        e.call(HANDLER_ATTACH, &args![actor, held, 0u32]);
    }

    let sleeping = player_sleeping(e);
    if field(e, m, MESSAGE_QUEUE) == 0 {
        reset_message_queue(e, m);
    }
    if build_path(e, m, raw, !sleeping) {
        set_flag(e, m, WAITING_FOR_PATH, true);
        true
    } else {
        typed_call!(FAMILY, 0x009d_af80, clear_current_data(e, this));
        set_field(e, m, STATE, STATE_FAILED);
        typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, true));
        false
    }
}

/// The copy of the queued request for its type, built in `block`: the copy constructors already
/// native as typed calls, the others by address.
fn copy_request(e: &mut Engine, kind: u32, block: u32, given: u32) -> u32 {
    match kind {
        0 => typed_call!(
            pathing::FAMILY,
            0x006e_26a0,
            pathing::requests::request_copy_construct(e, Ptr::new(block), Ptr::new(given))
        )
        .addr(),
        5 => typed_call!(
            pathing::FAMILY,
            0x006e_5940,
            pathing::los_request::copy_new(e, Ptr::new(block), Ptr::new(given))
        )
        .addr(),
        6 => typed_call!(
            pathing::FAMILY,
            0x006e_6010,
            pathing::request::copy_new(e, Ptr::new(block), Ptr::new(given))
        )
        .addr(),
        _ => {
            let construct = match kind {
                3 => REQUEST_COPY_3,
                4 => REQUEST_COPY_4,
                7 => REQUEST_COPY_7,
                _ => REQUEST_COPY_8,
            };
            e.call(construct, &args![block, given]).u32()
        }
    }
}

/// `009db090`'s shortcut: the origin and the destination in the same area (cell, or world space
/// outdoors), both at least 50 above the actor's relevant water height, their horizontal distance
/// within the target radius and their height difference within the goal Z delta: finished at
/// once. The positions land in the exe's frame (`frame`): the origin at +0xd8, the destination at
/// +0xcc, the goal at +0xb4, the start at +0xc0, the difference at +0xe8.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // The exe's flag tests: a NaN takes the shortcut's way out.
fn pathing_shortcut(e: &mut Engine, this: Ptr, request: u32, frame: u32) -> Option<bool> {
    let m = this.addr();
    let destination = destination(request);
    if location_flag_2(e, destination) {
        return None;
    }
    let origin = origin(request);
    let origin_cell = location_cell(e, origin);
    let same_area = if origin_cell == 0 || !cell_is_interior(e, origin_cell) {
        e.mem.u32(origin + 0x1c) == e.mem.u32(destination + 0x1c)
    } else {
        origin_cell == location_cell(e, destination)
    };
    let actor = actor(e, m);
    let fifty = e.mem.f64(FIFTY);

    let origin_position = position_of(e, origin, frame + 0xd8);
    let water = e.call(GET_WATER_HEIGHT, &args![actor]).f64() + fifty;
    let origin_below = f64::from(e.mem.f32(origin_position + 8)) < water;
    let destination_position = position_of(e, destination, frame + 0xcc);
    let water = e.call(GET_WATER_HEIGHT, &args![actor]).f64() + fifty;
    let destination_below = f64::from(e.mem.f32(destination_position + 8)) < water;
    if !same_area || origin_below || destination_below {
        return None;
    }

    let goal = position_of(e, destination, frame + 0xb4);
    let start = position_of(e, origin, frame + 0xc0);
    subtract(e, start, frame + 0xe8, goal);
    let horizontal = f64::from(length_xy_squared(e, frame + 0xe8));
    let radius = target_radius(e, request);
    if !(radius * radius >= horizontal) {
        return None;
    }
    let height = fpu_copy(e.mem.f32(frame + 0xe8 + 8));
    let height = f64::from(typed_call!(
        pathing::FAMILY,
        0x0040_8840,
        pathing::point::abs(e, height)
    ));
    let z_delta = f64::from(fpu_copy(e.mem.f32(request + 0x70)));
    if !(z_delta >= height) {
        return None;
    }

    typed_call!(FAMILY, 0x009d_d1c0, finish_moving(e, this, true));
    let mut result = true;
    if e.mem.u8(request + 0x99) != 0 {
        let angle = fpu_copy(e.mem.f32(request + 0x8c));
        result = typed_call!(FAMILY, 0x009d_ce80, request_rotate(e, this, angle, 1));
    }
    Some(result)
}

// Typed from 009db930
/// A request's retry count (`PathingRequest::iRetryCount`, Xbox PDB, +0xa8).
pub fn set_retry_count(e: &mut Engine, request: u32, retry_count: u32) {
    e.mem.set_u32(request.wrapping_add(0xa8), retry_count);
}

// Typed from 009db950
/// `ActorMover::ClearDataForNewPathingRequest` (Xbox PDB): the stop request cleared, the virtual
/// `ClearForcedMoveMode` (slot 0x10), the request dropped; a path being awaited gets a new message
/// queue (and is forgotten with `clear_waiting`); the path dropped and `SetPathingFailed(false)`.
pub fn clear_data_for_new_pathing_request(e: &mut Engine, this: Ptr, clear_waiting: bool) {
    let m = this.addr();
    set_flag(e, m, STOP_NEXT_UPDATE, false);
    e.vcall(m, 0x10, &[]);
    set_pointer(e, m.wrapping_add(REQUEST), 0);
    if flag(e, m, WAITING_FOR_PATH) {
        reset_message_queue(e, m);
        if clear_waiting {
            set_flag(e, m, WAITING_FOR_PATH, false);
        }
    }
    set_pointer(e, m.wrapping_add(PATH), 0);
    typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, false));
}

// Typed from 009dba30
/// The request handed to `009db090`.
pub fn request_path(e: &mut Engine, this: Ptr, request: Ptr) -> bool {
    typed_call!(FAMILY, 0x009d_b090, start_pathing(e, this, request))
}

/// A request built on the stack (`EBP` frame of 0xc8 bytes, the request at +0xc), filled by
/// `009dbc90`, given `extra` (the request float, `008e7c20`) when there is one, and started.
#[allow(clippy::too_many_arguments)]
fn goal_request(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    cell: Ptr,
    world_space: Ptr,
    extra: Option<f32>,
    target_radius: f32,
    avoid_nodes: Ptr,
) -> bool {
    e.with_stack(0xc8, |e, frame| {
        let request = frame.addr() + 0xc;
        request_construct(e, request);
        let actor = Ptr::new(actor(e, this.addr()));
        typed_call!(
            FAMILY,
            0x009d_bc90,
            fill_request(
                e,
                actor,
                Ptr::new(request),
                position,
                cell,
                world_space,
                fpu_copy(target_radius),
                avoid_nodes
            )
        );
        if let Some(value) = extra {
            set_request_float(e, request, 0x8c, value);
            e.mem.set_u8(request + 0x99, 1);
        }
        let result = typed_call!(
            FAMILY,
            0x009d_ba30,
            request_path(e, this, Ptr::new(request))
        );
        request_destruct(e, request);
        result
    })
}

// Typed from 009dba50
/// `ActorMover::SetGoal` (Xbox PDB): a `PathingRequest` on the stack for the goal position, cell
/// and world space with the target radius and avoid node array (`009dbc90`), started.
pub fn set_goal(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    cell: Ptr,
    world_space: Ptr,
    target_radius: f32,
    avoid_nodes: Ptr,
) -> bool {
    goal_request(
        e,
        this,
        position,
        cell,
        world_space,
        None,
        target_radius,
        avoid_nodes,
    )
}

/// A reference's world space, parent cell and position (slot 0x1f4).
fn reference_goal(e: &mut Engine, target: u32) -> (Ptr, Ptr, Ptr) {
    let world_space = e.call(GET_WORLD_SPACE, &args![target]).u32();
    let cell = parent_cell(e, target);
    let position = e.vcall(target, 0x1f4, &[]).u32();
    (Ptr::new(position), Ptr::new(cell), Ptr::new(world_space))
}

// Typed from 009dbb10
/// A goal at a reference: its position (slot 0x1f4), parent cell and world space (`SetGoal`).
pub fn set_goal_at_reference(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
    target_radius: f32,
    avoid_nodes: Ptr,
) -> bool {
    let (position, cell, world_space) = reference_goal(e, target.addr());
    typed_call!(
        FAMILY,
        0x009d_ba50,
        set_goal(
            e,
            this,
            position,
            cell,
            world_space,
            target_radius,
            avoid_nodes
        )
    )
}

// Typed from 009dbb60
/// `SetGoal` with the request float (`008e7c20`: +0x8c, and +0x99 set) given before the start.
#[allow(clippy::too_many_arguments)]
pub fn set_goal_with_float(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    cell: Ptr,
    world_space: Ptr,
    request_float: f32,
    target_radius: f32,
    avoid_nodes: Ptr,
) -> bool {
    goal_request(
        e,
        this,
        position,
        cell,
        world_space,
        Some(fpu_copy(request_float)),
        target_radius,
        avoid_nodes,
    )
}

// Typed from 009dbc30
/// A goal at a reference with the float +8 of its +0x24 block as the request float (`009dbb60`).
pub fn set_goal_at_reference_with_float(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
    target_radius: f32,
    avoid_nodes: Ptr,
) -> bool {
    let request_float = e.mem.f32(target.addr().wrapping_add(0x24 + 8));
    let (position, cell, world_space) = reference_goal(e, target.addr());
    typed_call!(
        FAMILY,
        0x009d_bb60,
        set_goal_with_float(
            e,
            this,
            position,
            cell,
            world_space,
            fpu_copy(request_float),
            fpu_copy(target_radius),
            avoid_nodes
        )
    )
}

// Typed from 009dbc90
/// A `PathingRequest` filled for an actor (`cdecl`): the destination from the position, cell and
/// world space (a location built in the exe's 0x3c-byte frame at +8), the target radius (the
/// default one when not above zero), the avoid node array, and the actor's door (slot 0x21c, then
/// its base's +0x30 slot 0x28), swim and fly abilities.
#[allow(clippy::too_many_arguments)]
pub fn fill_request(
    e: &mut Engine,
    actor: Ptr,
    request: Ptr,
    position: Ptr,
    cell: Ptr,
    world_space: Ptr,
    target_radius: f32,
    avoid_nodes: Ptr,
) {
    let (actor, request) = (actor.addr(), request.addr());
    e.with_stack(0x3c, |e, frame| {
        let location = frame.addr() + 8;
        typed_call!(
            pathing::FAMILY,
            0x006d_cee0,
            pathing::location::new_at(
                e,
                Ptr::new(location),
                position.addr(),
                cell.addr(),
                world_space.addr()
            )
        );
        typed_call!(
            pathing::FAMILY,
            0x006e_29f0,
            pathing::requests::fill_from_actor(e, Ptr::new(request), actor)
        );
        request_set_destination(e, request, location);
        let radius = if f64::from(target_radius) <= e.mem.f64(ZERO_DOUBLE) {
            typed_call!(
                pathing::FAMILY,
                0x006e_25d0,
                pathing::requests::default_target_radius(e)
            )
        } else {
            target_radius
        };
        set_request_float(e, request, 0x74, radius);
        typed_call!(
            pathing::FAMILY,
            0x006d_61e0,
            pathing::pathfind_cover_objects::set_avoid_node_array(
                e,
                Ptr::new(request),
                avoid_nodes.addr()
            )
        );
        if e.vcall(actor, 0x21c, &[]).bool() {
            let base = e.mem.u32(actor + 0x20);
            let cant_open_doors = e.vcall(base + 0x30, 0x28, &[]).u8();
            e.mem.set_u8(request + 0x98, cant_open_doors);
        }
        request_set_swim_and_fly(e, request, actor);
        e.call(LOCATION_DESTRUCT, &args![location]);
    });
}

// ---- The update ----------------------------------------------------------------------------

// Typed from 009dbdc0
/// Takes over a freshly built path: the request checked against it (`006d53b0`, or `006d5420`
/// from node 0 when the path's second array is empty), the mover failed when the check says so,
/// then the handler made (a detailed one over the previous handler when the actor's process type
/// is 0 and the second array has nodes, or when it is not 0 and the array is empty; a virtual one
/// otherwise), started with `(0.0, delta_time)` and its result handled.
pub fn take_path(e: &mut Engine, this: Ptr, delta_time: f32) {
    let m = this.addr();
    let actor = actor(e, m);
    let path = path(e, m);
    let detailed;
    if second_count(e, path) != 0 {
        if process_type(e, actor) != 0 {
            detailed = false;
            let held = request(e, m);
            request_set_actor(e, held, actor);
            let verdict = check_path(e, request(e, m), self::path(e, m));
            if verdict == -1 || verdict == 0 {
                set_field(e, m, STATE, STATE_FAILED);
                typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, true));
                return;
            }
        } else {
            detailed = true;
        }
    } else if process_type(e, actor) == 0 {
        detailed = true;
        let held = request(e, m);
        request_set_actor(e, held, actor);
        let verdict = check_path_from(e, request(e, m), self::path(e, m), 0);
        if verdict == -1 || verdict == 0 {
            e.call(ACTOR_STOP_MOVEMENT, &args![actor, true]);
            set_field(e, m, STATE, STATE_FAILED);
            typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, true));
            return;
        }
    } else {
        detailed = false;
    }

    let new_handler = if detailed {
        let path = self::path(e, m);
        set_node(e, m, PREVIOUS_NODE, word(e, path + 0x18));
        set_node(e, m, NEXT_NODE, word(e, path + 0x1c));
        let previous = handler(e, m);
        let new = new_path_handler(e, m, actor, 0xe4, DETAILED_HANDLER);
        set_field(e, m, HANDLER, new);
        e.vcall(new, 0x58, &args![previous]);
        delete_handler(e, previous);
        new
    } else {
        set_node(e, m, PREVIOUS_NODE, 0);
        let count = node_count(e, self::path(e, m));
        set_node(e, m, NEXT_NODE, count.wrapping_sub(1));
        delete_handler(e, handler(e, m));
        let new = new_path_handler(e, m, actor, 0x20, VIRTUAL_HANDLER);
        set_field(e, m, HANDLER, new);
        new
    };
    let result = e
        .vcall(new_handler, 0x04, &args![0.0f32, fpu_copy(delta_time)])
        .u32();
    typed_call!(FAMILY, 0x009d_c5e0, handle_result(e, this, result));
}

// Typed from 009dc120
/// `ActorMover::Update` (Xbox PDB, vtable slot 5): a requested stop carried out; then, unless the
/// actor's slot 0x22c says it is not to move (the handler's movement cleared, slot 0x70), the path
/// handler run, the path the path manager built taken over, or the handler updated without a path;
/// finally this frame's move delta (`009ddc00`).
pub fn update(e: &mut Engine, this: Ptr, delta_time: f32) {
    let m = this.addr();
    if flag(e, m, STOP_NEXT_UPDATE) {
        set_flag(e, m, STOP_MOVE_ANIM, true);
        typed_call!(FAMILY, 0x009d_d1c0, finish_moving(e, this, true));
        set_flag(e, m, STOP_NEXT_UPDATE, false);
    }
    let actor = actor(e, m);
    if e.vcall(actor, 0x22c, &args![0u32]).bool() {
        let handler = handler(e, m);
        if handler != 0 {
            e.vcall(handler, 0x70, &[]);
        }
    } else {
        update_movement(e, this, actor, delta_time);
    }
    typed_call!(FAMILY, 0x009d_dc00, compute_move_delta(e, this));
}

/// A path that is there and usable (`009dc530`).
fn has_usable_path(e: &mut Engine, m: u32) -> bool {
    let path = path(e, m);
    path != 0 && typed_call!(FAMILY, 0x009d_c530, path_is_usable(e, path))
}

/// The middle of `Update`; a `return` is the code's jump to the move delta.
fn update_movement(e: &mut Engine, this: Ptr, actor: u32, delta_time: f32) {
    let m = this.addr();
    let process = process_of(e, actor);
    if process == 0 || e.vcall(process, 0x610, &[]).u32() == 4 {
        return;
    }
    let level = word(e, process + 0x28);
    if level != e.call(GET_DESIRED_PROCESS_LEVEL, &args![actor]).u32() {
        return;
    }
    if e.vcall(process, 0x4bc, &[]).u32() != 0
        || e.vcall(actor, 0x230, &[]).bool()
        || e.vcall(process, 0x40c, &[]).u32() != 0
        || e.vcall(process, 0x6fc, &[]).bool()
    {
        return;
    }
    if flag(e, m, LEVEL_CHANGED) {
        set_flag(e, m, LEVEL_CHANGED, false);
        typed_call!(FAMILY, 0x009d_d2d0, rebuild_handler(e, this));
    }
    if !flag(e, m, PATHING_FAILED) {
        if !flag(e, m, WAITING_FOR_PATH) {
            if has_usable_path(e, m) {
                set_field(e, m, STATE, STATE_MOVING);
                typed_call!(FAMILY, 0x009d_c590, update_handler(e, this, delta_time));
                return;
            }
        } else {
            // The exe's frame (0x34 bytes), the path message at +0x1c.
            let received = e.with_stack(0x34, |e, frame| {
                let message = frame.addr() + 0x1c;
                e.call(MESSAGE_CONSTRUCT, &args![message]);
                let queue = field(e, m, MESSAGE_QUEUE);
                let received = e.vcall(queue, 0x10, &args![message]).bool();
                if received {
                    match e.mem.u32(message) {
                        0 => {
                            set_field(e, m, STATE, STATE_MOVING);
                            set_flag(e, m, WAITING_FOR_PATH, false);
                            assign_pointer(e, m.wrapping_add(PATH), message + 4);
                            typed_call!(FAMILY, 0x009d_bdc0, take_path(e, this, delta_time));
                        }
                        1 => {
                            set_flag(e, m, WAITING_FOR_PATH, false);
                            assign_pointer(e, m.wrapping_add(PATH), message + 4);
                            path_message_error(e, this, delta_time);
                        }
                        _ => {}
                    }
                }
                e.call(MESSAGE_DESTRUCT, &args![message]);
                received
            });
            if received {
                return;
            }
        }
    }
    if has_usable_path(e, m) && !flag(e, m, PATHING_FAILED) {
        return;
    }
    let handler = handler(e, m);
    if handler != 0 {
        let result = e.vcall(handler, 0x10, &args![fpu_copy(delta_time)]).u32();
        if result == 5 {
            set_field(e, m, STATE, STATE_FINISHED);
        }
    }
}

/// `Update`'s handling of the path manager's error message: on with the incomplete path when it is
/// usable and the request allows it; otherwise failed, the path's end remembered as the failed
/// destination, the current data cleared.
fn path_message_error(e: &mut Engine, this: Ptr, delta_time: f32) {
    let m = this.addr();
    if has_usable_path(e, m) && e.mem.u8(request(e, m) + 0x9b) != 0 {
        set_field(e, m, STATE, STATE_MOVING);
        typed_call!(FAMILY, 0x009d_bdc0, take_path(e, this, delta_time));
        return;
    }
    set_field(e, m, STATE, STATE_FAILED);
    typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, true));
    let path = path(e, m);
    if path != 0 {
        let index = word(e, path + 0x1c);
        if index != 0xffff_ffff && node_count(e, path) != 0 {
            let node = path_node(e, path, index);
            if node != 0 {
                let failed = m.wrapping_add(FAILED_DESTINATION);
                location_assign(e, failed, node + 4);
                e.call(LOCATION_CLEAR_TRIANGLE, &args![failed]);
            }
        }
    }
    typed_call!(FAMILY, 0x009d_af80, clear_current_data(e, this));
}

// Typed from 009dc530
/// Whether a path (`PathingSolution`) is usable: its node array not empty and, when both loaded
/// indexes are set, its second array not empty either.
pub fn path_is_usable(e: &mut Engine, path: u32) -> bool {
    if node_count(e, path) == 0 {
        return false;
    }
    !(e.mem.i32(path + 0x18) != -1 && e.mem.i32(path + 0x1c) != -1 && second_count(e, path) == 0)
}

// Typed from 009dc590
/// The path handler's update (slot 0x0c) unless the actor is in dialog, and its result handled.
pub fn update_handler(e: &mut Engine, this: Ptr, delta_time: f32) {
    let m = this.addr();
    if flag(e, m, IN_DIALOG) {
        return;
    }
    let handler = handler(e, m);
    let result = e.vcall(handler, 0x0c, &args![fpu_copy(delta_time)]).u32();
    typed_call!(FAMILY, 0x009d_c5e0, handle_result(e, this, result));
}

// Typed from 009dc5e0
/// A path handler's result code: 1 to 4 fail the mover; 5 and 6 advance along the path
/// (`009dc980`) and fail it when the path is spent or its end too far from the actor.
pub fn handle_result(e: &mut Engine, this: Ptr, result: u32) {
    let m = this.addr();
    match result {
        1..=4 => {
            set_field(e, m, STATE, STATE_FAILED);
            typed_call!(FAMILY, 0x009d_d150, do_stop_moving(e, this));
            typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, true));
        }
        5 | 6 => {
            let status = typed_call!(FAMILY, 0x009d_c980, advance_node(e, this));
            if !path_flag_40(e, path(e, m)) {
                if result == 6 && field(e, m, STATE) != STATE_FAILED {
                    set_field(e, m, STATE, STATE_MOVING);
                }
                typed_call!(FAMILY, 0x009d_d150, do_stop_moving(e, this));
                return;
            }
            if status == 1 {
                return;
            }
            let failed = second_count(e, path(e, m)) == 0 || path_end_is_too_far(e, m);
            if failed {
                set_field(e, m, STATE, STATE_FAILED);
                typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, true));
                typed_call!(FAMILY, 0x009d_af80, clear_current_data(e, this));
                typed_call!(FAMILY, 0x009d_d150, do_stop_moving(e, this));
            }
        }
        _ => {}
    }
}

/// Whether the squared horizontal distance from the actor to the path's last loaded node exceeds
/// the request's squared target radius (unordered counts as too far). In the exe's frame (0x34
/// bytes): the node position at +0x18, the difference at +0x24.
fn path_end_is_too_far(e: &mut Engine, m: u32) -> bool {
    let actor = actor(e, m);
    let position = e.vcall(actor, 0x1f4, &[]).u32();
    let horizontal = e.with_stack(0x34, |e, frame| {
        let scratch = frame.addr() + 0x18;
        let path = path(e, m);
        let node = path_node(e, path, word(e, path + 0x1c));
        let node_position = position_of(e, node + 4, scratch);
        subtract(e, node_position, scratch + 12, position);
        f64::from(length_xy_squared(e, scratch + 12))
    });
    let radius = target_radius(e, request(e, m));
    let reach = radius * radius;
    reach < horizontal || reach.is_nan() || horizontal.is_nan()
}

// Typed from 009dc780
/// `bActorChangedProcessLevel` kept in step with the handler: cleared when it was set and the
/// handler is not a detailed one (slot 0x34), set when it is.
pub fn sync_level_changed(e: &mut Engine, this: Ptr) {
    let m = this.addr();
    let handler = handler(e, m);
    if handler == 0 {
        return;
    }
    if flag(e, m, LEVEL_CHANGED) && !e.vcall(handler, 0x34, &[]).bool() {
        set_flag(e, m, LEVEL_CHANGED, false);
        return;
    }
    if e.vcall(handler, 0x34, &[]).bool() {
        set_flag(e, m, LEVEL_CHANGED, true);
    }
}

// Typed from 009dc7f0
/// The actor's process level answered (the process's slot 0x4bc): nothing at 4 and 9; the actor
/// leaves its furniture at any other non-zero level; at 0, `bActorChangedProcessLevel` kept in step
/// with the handler (cleared once the path is past its first node), or without an unfinished path
/// the actor's movement stopped unless the global flags' bit 2 is set.
pub fn react_to_process_level(e: &mut Engine, this: Ptr) {
    let m = this.addr();
    let actor = actor(e, m);
    let mut level = e.vcall(process_of(e, actor), 0x4bc, &[]).u32();
    if level == 4 {
        return;
    }
    level = e.vcall(process_of(e, actor), 0x4bc, &[]).u32();
    if level == 9 {
        return;
    }
    if e.vcall(process_of(e, actor), 0x4bc, &[]).u32() != 0 {
        typed_call!(
            FAMILY,
            0x0088_d640,
            actor_p2_equip::get_out_of_furniture_quick(e, Ptr::new(actor))
        );
        return;
    }
    let handler = handler(e, m);
    if handler == 0 || typed_call!(FAMILY, 0x009d_cd40, movement::is_pathing_complete(e, this)) {
        let flags = e.mem.u32(GLOBAL_FLAGS_OBJECT);
        if e.mem.u32(flags + 0x244) & 2 == 0 {
            e.call(ACTOR_STOP_MOVEMENT, &args![actor, false]);
        }
        return;
    }
    if flag(e, m, LEVEL_CHANGED) && e.vcall(self::handler(e, m), 0x34, &[]).bool() {
        let path = path(e, m);
        if path == 0 {
            return;
        }
        let previous = node(e, m, PREVIOUS_NODE);
        if previous == node(e, m, NEXT_NODE)
            && u32::from(previous) < node_count(e, path).wrapping_sub(1)
        {
            return;
        }
        set_flag(e, m, LEVEL_CHANGED, false);
        return;
    }
    if !e.vcall(self::handler(e, m), 0x34, &[]).bool() {
        set_flag(e, m, LEVEL_CHANGED, true);
    }
}

// Typed from 009dc950
/// A deleted reference passed to the path handler (slot 0x5c).
pub fn handle_deleted_reference(e: &mut Engine, this: Ptr, reference: Ptr) {
    let handler = handler(e, this.addr());
    if handler != 0 {
        e.vcall(handler, 0x5c, &args![reference]);
    }
}

// Typed from 009dc980
/// The next node of the path: 2 when the mover failed (no next node, or the node is one the actor
/// can't use and its process (slot 0x610) is at level 0), 1 when the path's second array was reset,
/// 0 otherwise (the mover stopped at the path's last node).
pub fn advance_node(e: &mut Engine, this: Ptr) -> u32 {
    let m = this.addr();
    let next = node(e, m, NEXT_NODE);
    if next == 0 {
        set_field(e, m, STATE, STATE_FAILED);
        typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, true));
        typed_call!(FAMILY, 0x009d_d0a0, stop_moving(e, this));
        return 2;
    }
    set_node(e, m, PREVIOUS_NODE, u32::from(next));
    let path = path(e, m);
    if second_count(e, path) != 0 {
        let element = typed_call!(
            pathing::FAMILY,
            0x006b_05a0,
            pathing::smoother_pov::last_node(e, Ptr::new(path))
        )
        .addr();
        if e.mem.u32(element) & 3 == 3 {
            let actor = actor(e, m);
            let usable = typed_call!(
                pathing::FAMILY,
                0x006e_22f0,
                pathing::requests::activate_22f0(e, Ptr::new(element), actor)
            );
            if !usable && e.vcall(process_of(e, actor), 0x610, &[]).u32() == 0 {
                set_field(e, m, STATE, STATE_FAILED);
                typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, true));
                typed_call!(FAMILY, 0x009d_d150, do_stop_moving(e, this));
                return 2;
            }
            typed_call!(
                pathing::FAMILY,
                0x006c_93a0,
                pathing::pathbuilder::clear_loaded_range(e, Ptr::new(self::path(e, m)))
            );
            return 1;
        }
    }
    let previous = u32::from(node(e, m, PREVIOUS_NODE));
    let handler_path = word(e, handler(e, m) + 0x0c);
    if previous >= node_count(e, handler_path).wrapping_sub(1) {
        typed_call!(FAMILY, 0x009d_d150, do_stop_moving(e, this));
    }
    0
}

// Typed from 009dcab0
/// The path handler's current node index (slot 0x30), 0 without a handler.
pub fn current_node(e: &mut Engine, this: Ptr) -> u32 {
    let handler = handler(e, this.addr());
    if handler != 0 {
        e.vcall(handler, 0x30, &[]).u32()
    } else {
        0
    }
}

// Typed from 009dcae0
/// `ActorMover::IsActorInLoadedArea` (Xbox PDB): the actor's parent cell is there and loaded, and
/// the player is not sleeping or resting.
pub fn is_actor_in_loaded_area(e: &mut Engine, this: Ptr) -> bool {
    let actor = actor(e, this.addr());
    let cell = parent_cell(e, actor);
    if cell == 0 || !cell_is_loaded(e, cell) {
        return false;
    }
    !player_sleeping(e)
}

/// The handler's answer from `slot` when there is a handler and a usable path, else `default`.
fn handler_query(e: &mut Engine, this: Ptr, slot: u32, default: bool) -> bool {
    let m = this.addr();
    if handler(e, m) != 0 && has_usable_path(e, m) {
        return e.vcall(handler(e, m), slot, &[]).bool();
    }
    default
}

// Typed from 009dcb30
/// The path handler's slot 0x3c with a handler and a usable path, otherwise true.
pub fn handler_slot_3c(e: &mut Engine, this: Ptr) -> bool {
    handler_query(e, this, 0x3c, true)
}

// Typed from 009dcb90
/// The path handler's slot 0x40 with a handler and a usable path, otherwise false.
pub fn handler_slot_40(e: &mut Engine, this: Ptr) -> bool {
    handler_query(e, this, 0x40, false)
}

/// A float from the path handler's `slot` (in ST0), 0.0 without a handler.
fn handler_float(e: &mut Engine, this: Ptr, slot: u32) -> f32 {
    let handler = handler(e, this.addr());
    if handler != 0 {
        e.vcall(handler, slot, &[]).f32()
    } else {
        0.0
    }
}

// Typed from 009dcbf0
/// `ActorMover::GetCurrentPercent` (Xbox PDB): the handler's slot 0x1c, 0.0 without one.
pub fn current_percent(e: &mut Engine, this: Ptr) -> f32 {
    handler_float(e, this, 0x1c)
}

// Typed from 009dcc20
/// `ActorMover::GetDistanceTraveled` (Xbox PDB): the handler's slot 0x18, 0.0 without one.
pub fn distance_traveled(e: &mut Engine, this: Ptr) -> f32 {
    handler_float(e, this, 0x18)
}

// Typed from 009dcc50
/// `ActorMover::GetDistanceRemaining` (Xbox PDB): the handler's slot 0x28, 0.0 without one.
pub fn distance_remaining(e: &mut Engine, this: Ptr) -> f32 {
    handler_float(e, this, 0x28)
}

// Typed from 009dcc80
/// The actor's approximate location into `out`: the handler's slot 0x2c, or without one a copy of
/// the actor's position (slot 0x1f4). Returns `out`.
pub fn approximate_location(e: &mut Engine, this: Ptr, out: Ptr, value: f32) -> Ptr {
    let m = this.addr();
    let handler = handler(e, m);
    if handler != 0 {
        e.vcall(handler, 0x2c, &args![out, fpu_copy(value)]);
        return out;
    }
    let position = e.vcall(actor(e, m), 0x1f4, &[]).u32();
    copy_point(e, position, out.addr());
    out
}

// Typed from 009dccf0
/// The path handler's slot 0x44 with a usable path, otherwise false.
pub fn handler_slot_44(e: &mut Engine, this: Ptr) -> bool {
    let m = this.addr();
    if has_usable_path(e, m) {
        return e.vcall(handler(e, m), 0x44, &[]).bool();
    }
    false
}

// ---- Rotation and stops ----------------------------------------------------------------------

// Typed from 009dce20
/// `ActorMover::RequestRotateActor` (Xbox PDB) to face the point `(x, y, z)`: the Z angle of the
/// point minus the actor's position (`004b13c0`), handed to the angle overload. The point arrives
/// in its argument slots of the exe's frame (0x2c bytes from the locals: the point at +0x1c, the
/// flag after it, the difference at +8).
pub fn request_rotate_to_point(
    e: &mut Engine,
    this: Ptr,
    x: f32,
    y: f32,
    z: f32,
    flag: u8,
) -> bool {
    let position = e.vcall(actor(e, this.addr()), 0x1f4, &[]).u32();
    let angle = e.with_stack(0x2c, |e, frame| {
        let point = frame.addr() + 0x1c;
        let difference = frame.addr() + 8;
        e.mem.set_f32(point, x);
        e.mem.set_f32(point + 4, y);
        e.mem.set_f32(point + 8, z);
        e.mem.set_u8(point + 0xc, flag);
        subtract(e, point, difference, position);
        e.call(Z_ANGLE_FROM_VECTOR, &args![difference]).f32()
    });
    typed_call!(FAMILY, 0x009d_ce80, request_rotate(e, this, angle, flag))
}

// Typed from 009dce80
/// `ActorMover::RequestRotateActor` (Xbox PDB, the angle overload): any pending path dropped; a
/// move animation stopped; finished at once when the actor can't move (or its slot 0x214 says
/// so), or handed to the actor's slot 0x2c4 outside the loaded area; otherwise a rotation started
/// through a detailed handler (slot 0x08). True when finished or rotating.
pub fn request_rotate(e: &mut Engine, this: Ptr, angle: f32, flag: u8) -> bool {
    let m = this.addr();
    typed_call!(
        FAMILY,
        0x009d_b950,
        clear_data_for_new_pathing_request(e, this, true)
    );
    let actor = actor(e, m);
    if e.vcall(actor, 0x1e4, &[]).u32() != 0 {
        let animation = e.vcall(actor, 0x1e4, &[]).u32();
        if e.call(ANIMATION_SHOULD_BE_MOVING, &args![animation]).bool() {
            set_flag(e, m, STOP_MOVE_ANIM, true);
        }
    }
    let cannot_move = !typed_call!(
        FAMILY,
        0x0088_43a0,
        actor_core_packages::can_move(e, Ptr::new(actor))
    ) || e.vcall(actor, 0x214, &[]).u32() != 0;
    if cannot_move {
        set_field(e, m, STATE, STATE_FINISHED);
        return true;
    }
    if !typed_call!(FAMILY, 0x009d_cae0, is_actor_in_loaded_area(e, this)) {
        set_field(e, m, STATE, STATE_FINISHED);
        e.vcall(actor, 0x2c4, &args![fpu_copy(angle)]);
        return true;
    }
    let current = handler(e, m);
    if current != 0 && !e.vcall(current, 0x34, &[]).bool() {
        delete_handler(e, handler(e, m));
        set_field(e, m, HANDLER, 0);
    }
    if handler(e, m) == 0 {
        let new = new_simple_handler(e, m, actor);
        set_field(e, m, HANDLER, new);
    }
    if e.vcall(handler(e, m), 0x08, &args![fpu_copy(angle), flag])
        .bool()
    {
        set_field(e, m, STATE, STATE_ROTATING);
        true
    } else {
        set_field(e, m, STATE, STATE_FINISHED);
        false
    }
}

// Typed from 009dd0a0
/// `ActorMover::StopMoving` (Xbox PDB): `DoStopMoving`.
pub fn stop_moving(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x009d_d150, do_stop_moving(e, this));
}

// Typed from 009dd0c0
/// `ActorMover::ForceStopMoving` (Xbox PDB): stopped; with a stop pending, finished at once, the
/// last valid move mode cached (`009dd130`), the cached move delta cleared and marked valid.
pub fn force_stop_moving(e: &mut Engine, this: Ptr) {
    let m = this.addr();
    typed_call!(FAMILY, 0x009d_d150, do_stop_moving(e, this));
    if flag(e, m, STOP_NEXT_UPDATE) {
        set_flag(e, m, STOP_NEXT_UPDATE, false);
        typed_call!(FAMILY, 0x009d_d1c0, finish_moving(e, this, true));
        let mode = typed_call!(FAMILY, 0x009d_d130, preferred_high_mode(e, this));
        set_field(e, m, CACHED_MODE, mode);
        copy_point(e, UNSET_POINT, m.wrapping_add(CACHED_MOVE_DELTA));
        set_flag(e, m, VALID_DELTA, true);
    }
}

// Typed from 009dd130
/// The preferred move mode's high part (`uiPreferredMoveMode & 0xff00`).
pub fn preferred_high_mode(e: &mut Engine, this: Ptr) -> u32 {
    field(e, this.addr(), PREFERRED_MODE) & 0xff00
}

// Typed from 009dd150
/// `ActorMover::DoStopMoving` (Xbox PDB): unless finished, finished when the handler is not a
/// detailed one and the stop requested for the next update; a failed path requests it too; then
/// `SetPathingFailed(false)`.
pub fn do_stop_moving(e: &mut Engine, this: Ptr) {
    let m = this.addr();
    if field(e, m, STATE) != STATE_FINISHED {
        let handler = handler(e, m);
        if handler != 0 && !e.vcall(handler, 0x34, &[]).bool() {
            set_field(e, m, STATE, STATE_FINISHED);
        }
        set_flag(e, m, STOP_NEXT_UPDATE, true);
    }
    if flag(e, m, PATHING_FAILED) {
        set_flag(e, m, STOP_NEXT_UPDATE, true);
    }
    typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, false));
}

// Typed from 009dd1c0
/// `ActorMover::FinishMoving` (Xbox PDB): finished unless failed (7 or 8); the request and the path
/// dropped; with `clear_movement` the handler's movement cleared (slot 0x70); a path being awaited
/// abandoned with a new message queue; `SetPathingFailed(false)`.
pub fn finish_moving(e: &mut Engine, this: Ptr, clear_movement: bool) {
    let m = this.addr();
    let state = field(e, m, STATE) as i32;
    if !(7..=8).contains(&state) {
        set_field(e, m, STATE, STATE_FINISHED);
    }
    set_pointer(e, m.wrapping_add(REQUEST), 0);
    set_pointer(e, m.wrapping_add(PATH), 0);
    let handler = handler(e, m);
    if handler != 0 && clear_movement {
        e.vcall(handler, 0x70, &[]);
    }
    if flag(e, m, WAITING_FOR_PATH) {
        reset_message_queue(e, m);
        set_flag(e, m, WAITING_FOR_PATH, false);
    }
    typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, false));
}

// ---- The handler rebuilt after a process level change ----------------------------------------

// Typed from 009dd2d0
/// The path handler made again after the actor's process level changed. Without a request and a
/// path it is dropped and the mover finished. For a process type other than 0 the node reached is
/// worked out from the handler's percent travelled and a virtual handler started there; for 0 the
/// next node is taken from the handler, the request checked again from it and a detailed handler
/// started at the fraction of the first segment already travelled.
pub fn rebuild_handler(e: &mut Engine, this: Ptr) {
    let m = this.addr();
    let actor = actor(e, m);
    if path(e, m) == 0 || request(e, m) == 0 {
        delete_handler(e, handler(e, m));
        set_field(e, m, HANDLER, 0);
        set_field(e, m, STATE, STATE_FINISHED);
        typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, false));
        return;
    }
    if process_type(e, actor) != 0 {
        rebuild_virtual_handler(e, this, actor);
    } else {
        rebuild_detailed_handler(e, this, actor);
    }
}

/// `009dd2d0` for a process type other than 0.
#[allow(clippy::cast_possible_truncation)]
fn rebuild_virtual_handler(e: &mut Engine, this: Ptr, actor: u32) {
    let m = this.addr();
    if !e.vcall(handler(e, m), 0x34, &[]).bool() {
        return;
    }
    let next = u32::from(node(e, m, NEXT_NODE));
    let previous = u32::from(node(e, m, PREVIOUS_NODE));
    let mut target = if next == previous {
        next + 1
    } else {
        let percent = e.vcall(handler(e, m), 0x1c, &[]).f32();
        let span = next.wrapping_sub(previous) as i32;
        let steps = (f64::from(span) * f64::from(percent)) as f32;
        let rounded = e.call(FLOAT_ROUND, &args![fpu_copy(steps)]).f64();
        previous.wrapping_add(crt::unsigned(ftol(e, rounded)))
    };
    let last = node_count(e, path(e, m)).wrapping_sub(1);
    if target > last {
        target = node_count(e, path(e, m)).wrapping_sub(1);
    }
    request_set_actor(e, request(e, m), actor);
    let verdict = check_path(e, request(e, m), path(e, m));
    if verdict >= -1 {
        if verdict <= 0 {
            set_field(e, m, STATE, STATE_FAILED);
            typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, true));
            return;
        }
        if verdict == 1 {
            set_node(e, m, PREVIOUS_NODE, target);
            let count = node_count(e, path(e, m));
            set_node(e, m, NEXT_NODE, count.wrapping_sub(1));
        }
    }
    delete_handler(e, handler(e, m));
    let new = new_path_handler(e, m, actor, 0x20, VIRTUAL_HANDLER);
    set_field(e, m, HANDLER, new);
    let start = f32::from(node(e, m, PREVIOUS_NODE));
    e.vcall(new, 0x04, &args![start, 0.0f32]);
}

/// `009dd2d0` for process type 0.
fn rebuild_detailed_handler(e: &mut Engine, this: Ptr, actor: u32) {
    let m = this.addr();
    let next_index = if e.vcall(handler(e, m), 0x34, &[]).bool() {
        u32::from(node(e, m, PREVIOUS_NODE)) + 1
    } else if e.vcall(handler(e, m), 0x30, &[]).u32() != 0 {
        e.vcall(handler(e, m), 0x30, &[]).u32().wrapping_sub(1)
    } else {
        0
    };
    let last = node_count(e, path(e, m)).wrapping_sub(1);
    if next_index >= last {
        // Past the last node: where the path ends reported, then finished. In the exe's frame
        // (0xbc bytes) the position lands at +0x5c when the thread test holds, else at +0x50.
        e.with_stack(0xbc, |e, frame| {
            let test = typed_call!(FAMILY, 0x008c_7aa0, actor_update::thread_is_special(e));
            let scratch = frame.addr() + if test { 0x5c } else { 0x50 };
            let node = typed_call!(FAMILY, 0x009d_db30, last_node(e, path(e, m)));
            let position = position_of(e, node + 4, scratch);
            if test {
                let target = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
                e.call(REPORT_PATH_END, &args![target, actor, position]);
            } else {
                e.vcall(actor, 0x2a8, &args![position]);
            }
        });
        typed_call!(FAMILY, 0x009d_d1c0, finish_moving(e, this, true));
        return;
    }
    request_set_actor(e, request(e, m), actor);
    let verdict = check_path_from(e, request(e, m), path(e, m), next_index);
    if verdict == -1 || verdict == 0 {
        let usable = path_flag_40(e, path(e, m))
            && e.mem.u8(request(e, m) + 0x9b) != 0
            && second_count(e, path(e, m)) != 0;
        if !usable {
            e.call(ACTOR_STOP_MOVEMENT, &args![actor, true]);
            set_field(e, m, STATE, STATE_FAILED_PROCESS_UPDATE);
            typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, true));
            return;
        }
        set_nodes_from_path(e, m);
    } else if verdict == 2 {
        set_nodes_from_path(e, m);
    }
    if node(e, m, PREVIOUS_NODE) == node(e, m, NEXT_NODE) {
        typed_call!(FAMILY, 0x009d_d1c0, finish_moving(e, this, true));
        return;
    }
    let mut fraction = 0.0f32;
    if !e.vcall(handler(e, m), 0x34, &[]).bool() {
        fraction = first_segment_fraction(e, m);
    }
    delete_handler(e, handler(e, m));
    let new = new_path_handler(e, m, actor, 0xe4, DETAILED_HANDLER);
    set_field(e, m, HANDLER, new);
    let result = e.vcall(new, 0x04, &args![fraction, 0.0f32]).u32();
    if result == 5 || result == 6 {
        typed_call!(FAMILY, 0x009d_c5e0, handle_result(e, this, result));
        typed_call!(FAMILY, 0x009d_d1c0, finish_moving(e, this, true));
    }
}

/// `iPreviousNode` and `iNextNode` from the path's first and last loaded node indexes.
fn set_nodes_from_path(e: &mut Engine, m: u32) {
    let path = path(e, m);
    set_node(e, m, PREVIOUS_NODE, word(e, path + 0x18));
    set_node(e, m, NEXT_NODE, word(e, path + 0x1c));
}

/// The handler's distance travelled over the length of the segment between the path's first and
/// last loaded nodes, as a float. In the exe's frame (0xbc bytes): the start at +0x80, the end at
/// +0x90, their difference at +0x44.
#[allow(clippy::cast_possible_truncation)]
fn first_segment_fraction(e: &mut Engine, m: u32) -> f32 {
    let length = e.with_stack(0xbc, |e, frame| {
        let frame = frame.addr();
        let path = path(e, m);
        let node = path_node(e, path, word(e, path + 0x18));
        let start = position_of(e, node + 4, frame + 0x80);
        let path = self::path(e, m);
        let node = path_node(e, path, word(e, path + 0x1c));
        let end = position_of(e, node + 4, frame + 0x90);
        let difference = subtract(e, end, frame + 0x44, start);
        typed_call!(
            pathing::FAMILY,
            0x0045_7990,
            pathing::point::length(e, Ptr::new(difference))
        )
    });
    let travelled = e.vcall(handler(e, m), 0x18, &[]).f64();
    (travelled / f64::from(length)) as f32
}

// Typed from 009ddb30
/// A path's last node (`009dfd50` on its node array).
pub fn last_node(e: &mut Engine, path: u32) -> u32 {
    typed_call!(FAMILY, 0x009d_fd50, last_element(e, path.wrapping_add(8)))
}

// Typed from 009ddb50
/// `ActorMover::IsRotating` (Xbox PDB).
pub fn is_rotating(e: &mut Engine, this: Ptr) -> bool {
    field(e, this.addr(), STATE) == STATE_ROTATING
}

// ---- The move delta and the move modes ------------------------------------------------------

// Typed from 009ddbb0
/// `ActorMover::GetMoveDelta` (Xbox PDB, vtable slot 9): this frame's delta copied to `out` when it
/// is valid (the flag consumed); whether it was.
pub fn move_delta(e: &mut Engine, this: Ptr, out: Ptr) -> bool {
    let m = this.addr();
    if flag(e, m, VALID_DELTA) {
        set_flag(e, m, VALID_DELTA, false);
        copy_point(e, m.wrapping_add(CACHED_MOVE_DELTA), out.addr());
        true
    } else {
        false
    }
}

// Typed from 009ddc00
/// This frame's move mode flags and move delta: with a forced mode, from the actor's animation
/// (slot 0x1e4) or, without one and the actor not visible, a forward step of its speed times the
/// frame time; otherwise from the handler (slots 0x48, 0x4c), zeroed by a pending stop of the
/// move animation. Bit 0x200 needs the actor's movement test, bit 0x400 its slot 0x218 answer and,
/// to change, an animation that allows it. Stored in `iCachedLastValidMoveMode`, `CachedMoveDelta`
/// and `bHaveValidDeltaThisFrame`. In the exe's frame (0x40 bytes): the delta at +0x2c, the step
/// point at +0x14.
#[allow(clippy::cast_possible_truncation)]
pub fn compute_move_delta(e: &mut Engine, this: Ptr) {
    let m = this.addr();
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        let delta = frame + 0x2c;
        let mut flags = 0u32;
        let mut moving = false;
        copy_point(e, UNSET_POINT, delta);
        let actor = actor(e, m);
        if flag(e, m, FORCE_MOVE_MODE) {
            flags = field(e, m, FORCED_MODE);
            let animation = e.vcall(actor, 0x1e4, &[]).u32();
            if animation != 0 {
                let (first, second) = if e.mem.u32(actor + 8) & 0x10 != 0 {
                    (1u32, 0u32)
                } else {
                    (0, 1)
                };
                e.call(
                    ANIMATION_GET_DELTA,
                    &args![animation, delta, actor, first, second],
                );
            } else if !typed_call!(
                FAMILY,
                0x008b_0190,
                actor_reactions::is_visible(e, Ptr::new(actor), 7u32)
            ) {
                let speed = f64::from(typed_call!(
                    FAMILY,
                    0x008a_0b10,
                    actor_p3::actor_get_current_speed(e, Ptr::new(actor))
                ));
                let frame_time = f64::from(fpu_copy(e.mem.f32(GLOBAL_TIMER_OBJECT + 0xc)));
                let step = (frame_time * speed) as f32;
                let built = frame + 0x14;
                let step_point = typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(e, built, 0.0f32, step, 0.0f32)
                );
                copy_point(e, step_point, delta);
            }
            moving = true;
        } else if handler(e, m) != 0 {
            flags = e.vcall(handler(e, m), 0x48, &[]).u32();
            if e.vcall(handler(e, m), 0x4c, &args![delta]).bool() {
                moving = true;
            }
            if flag(e, m, STOP_MOVE_ANIM) {
                flags &= !0xf;
                copy_point(e, UNSET_POINT, delta);
                moving = true;
                let action = anim_action(e, actor);
                if (12..=14).contains(&action) {
                    set_flag(e, m, STOP_MOVE_ANIM, false);
                    moving = false;
                } else {
                    let animation = e.vcall(actor, 0x1e4, &[]).u32();
                    if animation == 0
                        || !e.call(ANIMATION_SHOULD_BE_MOVING, &args![animation]).bool()
                    {
                        set_flag(e, m, STOP_MOVE_ANIM, false);
                    }
                }
            }
        }

        if flags & 0x200 != 0
            && !typed_call!(
                FAMILY,
                0x0088_4750,
                actor_core_packages::not_blocking(e, Ptr::new(actor))
            )
        {
            flags = (flags & !0x200) | 0x100;
        }
        if flags & 0x400 != 0 && !e.call(ACTOR_SLOT_218, &args![actor]).bool() {
            flags &= !0x400;
        }
        let cached = field(e, m, CACHED_MODE);
        if flags & 0x400 != cached & 0x400 && animation_blocks_run(e, actor) {
            flags = (flags & !0x400) | (cached & 0x400);
        }
        set_field(e, m, CACHED_MODE, flags);
        copy_point(e, delta, m.wrapping_add(CACHED_MOVE_DELTA));
        set_flag(e, m, VALID_DELTA, moving);
    });
}

/// `Actor::GetAnimAction` (`008a7570`).
fn anim_action(e: &mut Engine, actor: u32) -> i32 {
    typed_call!(
        FAMILY,
        0x008a_7570,
        actor_steps::anim_action(e, Ptr::new(actor))
    )
}

/// Whether bit 0x400 keeps its cached value: no animation, an element 0, 1 or 4 of it whose entry
/// value (`008041a0`) is not 1, or an anim action other than -1.
fn animation_blocks_run(e: &mut Engine, actor: u32) -> bool {
    let animation = e.vcall(actor, 0x1e4, &[]).u32();
    if animation == 0 {
        return true;
    }
    for index in [0u32, 1, 4] {
        let element = e.call(ANIMATION_ELEMENT, &args![animation, index]).u32();
        if element != 0 {
            let element = e.call(ANIMATION_ELEMENT, &args![animation, index]).u32();
            let value = typed_call!(
                FAMILY,
                0x0080_41a0,
                actor_frame::generic_location(e, Ptr::new(element))
            );
            if value != 1 {
                return true;
            }
        }
    }
    anim_action(e, actor) != -1
}

// Typed from 009ddf60
/// `ActorMover::SetMoveModePreference` (Xbox PDB, vtable slot 1): the high part (`0xff00`) of
/// `mode`, when set, makes a detailed handler if there is none and replaces the preferred mode's
/// high part; the low part (`0x000f`), when set, replaces its low part.
pub fn set_move_mode_preference(e: &mut Engine, this: Ptr, mode: u32) {
    let m = this.addr();
    if mode & 0xff00 != 0 {
        if handler(e, m) == 0 {
            let actor = actor(e, m);
            let new = new_simple_handler(e, m, actor);
            set_field(e, m, HANDLER, new);
        }
        let preferred = field(e, m, PREFERRED_MODE);
        set_field(e, m, PREFERRED_MODE, (preferred & 0xf) | (mode & 0xff00));
    }
    if mode & 0xf != 0 {
        let preferred = field(e, m, PREFERRED_MODE);
        set_field(e, m, PREFERRED_MODE, (mode & 0xf) | (preferred & 0xff00));
    }
}

// Typed from 009de040
/// `ActorMover::ClearMoveModePreference` (Xbox PDB, vtable slot 2): `mode`'s bits cleared.
pub fn clear_move_mode_preference(e: &mut Engine, this: Ptr, mode: u32) {
    let preferred = field(e, this.addr(), PREFERRED_MODE);
    set_field(e, this.addr(), PREFERRED_MODE, !mode & preferred);
}

// Typed from 009de060
/// `ActorMover::ForceMoveMode` (Xbox PDB, vtable slot 3).
pub fn force_move_mode(e: &mut Engine, this: Ptr, mode: u32) {
    set_flag(e, this.addr(), FORCE_MOVE_MODE, true);
    set_field(e, this.addr(), FORCED_MODE, mode);
}

// Typed from 009de080
/// `ActorMover::ClearForcedMoveMode` (Xbox PDB, vtable slot 4).
pub fn clear_forced_move_mode(e: &mut Engine, this: Ptr) {
    set_flag(e, this.addr(), FORCE_MOVE_MODE, false);
    set_field(e, this.addr(), FORCED_MODE, 0);
}

// ---- Locations ---------------------------------------------------------------------------------

// Typed from 009de0a0
/// The next node's location into `out`: the handler's slot 0x20 with a path and a handler,
/// otherwise a copy of the actor's position (slot 0x1f4). Returns `out`.
pub fn next_node_location(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let m = this.addr();
    if path(e, m) == 0 || handler(e, m) == 0 {
        let position = e.vcall(actor(e, m), 0x1f4, &[]).u32();
        copy_point(e, position, out.addr());
        return out;
    }
    e.vcall(handler(e, m), 0x20, &args![out]);
    out
}

// Typed from 009de110
/// The handler's slot 0x24 (a node's location) with a path and a handler, otherwise false.
pub fn node_location(e: &mut Engine, this: Ptr, first: u32, second: u32) -> bool {
    let m = this.addr();
    if path(e, m) != 0 && handler(e, m) != 0 {
        e.vcall(handler(e, m), 0x24, &args![first, second]).bool()
    } else {
        false
    }
}

// Typed from 009de160
/// `ActorMover::SetLookAtTarget` (Xbox PDB): the point to face stored and `bFaceTargetPoint` set;
/// for an actor of process type 0 without a handler, a detailed one made.
pub fn set_look_at_target(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) {
    let m = this.addr();
    let point = m.wrapping_add(LOOK_AT_POINT);
    e.mem.set_f32(point, x);
    e.mem.set_f32(point + 4, y);
    e.mem.set_f32(point + 8, z);
    set_flag(e, m, FACE_TARGET_POINT, true);
    let actor = actor(e, m);
    if process_type(e, actor) != 0 {
        return;
    }
    if handler(e, m) == 0 {
        let new = new_simple_handler(e, m, actor);
        set_field(e, m, HANDLER, new);
    }
}

// Typed from 009de230
/// `ActorMover::ClearLookAtTarget` (Xbox PDB): the point and `bFaceTargetPoint` cleared.
pub fn clear_look_at_target(e: &mut Engine, this: Ptr) {
    copy_point(e, UNSET_POINT, this.addr().wrapping_add(LOOK_AT_POINT));
    set_flag(e, this.addr(), FACE_TARGET_POINT, false);
}

// Typed from 009de270
/// The look-at point copied to `out` when `bFaceTargetPoint` is set (`008b3d10`); whether it is.
pub fn look_at_target(e: &mut Engine, this: Ptr, out: Ptr) -> bool {
    if typed_call!(
        FAMILY,
        0x008b_3d10,
        actor_pathing::face_target_point(e, this)
    ) != 0
    {
        copy_point(e, this.addr().wrapping_add(LOOK_AT_POINT), out.addr());
        true
    } else {
        false
    }
}

/// The last node of a usable path, or 0.
fn usable_path_end(e: &mut Engine, m: u32) -> u32 {
    if !has_usable_path(e, m) {
        return 0;
    }
    typed_call!(FAMILY, 0x009d_db30, last_node(e, path(e, m)))
}

// Typed from 009de2b0
/// The position of a usable path's last node copied to `out` (through the exe's 0x14-byte frame,
/// at +4); whether there was one.
pub fn path_end_position(e: &mut Engine, this: Ptr, out: Ptr) -> bool {
    let node = usable_path_end(e, this.addr());
    if node == 0 {
        return false;
    }
    e.with_stack(0x14, |e, frame| {
        let position = position_of(e, node + 4, frame.addr() + 4);
        copy_point(e, position, out.addr());
    });
    true
}

// Typed from 009de330
/// A usable path's last node's location assigned to the `PathingLocation` at `target`; whether
/// there was one.
pub fn path_end_location(e: &mut Engine, this: Ptr, target: Ptr) -> bool {
    let node = usable_path_end(e, this.addr());
    if node == 0 {
        return false;
    }
    location_assign(e, target.addr(), node + 4);
    true
}

// Typed from 009de3a0
/// `DetectionDoorID` from a process's form id (+0xc), 0 for none.
pub fn set_detection_door(e: &mut Engine, this: Ptr, process: Ptr) {
    let id = if process.is_null() {
        0
    } else {
        word(e, process.addr() + 0xc)
    };
    set_field(e, this.addr(), DETECTION_DOOR, id);
}

// Typed from 009de3e0
/// `ActorMover::IsPathValid` (Xbox PDB): a path that is there and usable.
pub fn is_path_valid(e: &mut Engine, this: Ptr) -> bool {
    has_usable_path(e, this.addr())
}

// Typed from 009de420
/// A path that is there with its byte +0x40 set.
pub fn path_byte_40(e: &mut Engine, this: Ptr) -> bool {
    let path = path(e, this.addr());
    path != 0 && path_flag_40(e, path)
}

// Typed from 009de460
/// `ActorMover::GetFailedPathDestination` (Xbox PDB): the failed destination's address, or 0 when
/// its flag 2 is set.
pub fn failed_path_destination(e: &mut Engine, this: Ptr) -> u32 {
    let location = this.addr().wrapping_add(FAILED_DESTINATION);
    if location_flag_2(e, location) {
        0
    } else {
        location
    }
}

// ---- Pathing failures --------------------------------------------------------------------------

/// Whether a position of the held request (its destination, else its origin) lies below the water
/// height `TES` reports at it in `cell` (a NaN fails the test). The position is copied to `first`
/// for the height and again to `second` for the test.
fn request_end_below_water(
    e: &mut Engine,
    m: u32,
    destination: bool,
    cell: u32,
    first: u32,
    second: u32,
) -> bool {
    let end = |request: u32| {
        if destination {
            self::destination(request)
        } else {
            origin(request)
        }
    };
    let position = position_of(e, end(request(e, m)), first);
    let tes = e.mem.u32(TES_POINTER);
    let height = e.call(WATER_HEIGHT_AT, &args![tes, position, cell]).f64();
    let position = position_of(e, end(request(e, m)), second);
    f64::from(e.mem.f32(position + 8)) < height
}

/// The held request's origin and destination both in a cell, exactly one of them below the water
/// there. `slots` are the caller's four position locals (the origin's two, the destination's two).
fn request_ends_differ_in_water(e: &mut Engine, m: u32, slots: [u32; 4]) -> bool {
    let origin_cell = location_cell(e, origin(request(e, m)));
    let destination_cell = location_cell(e, destination(request(e, m)));
    if origin_cell == 0 || destination_cell == 0 {
        return false;
    }
    let origin_below = request_end_below_water(e, m, false, origin_cell, slots[0], slots[1]);
    let destination_below =
        request_end_below_water(e, m, true, destination_cell, slots[2], slots[3]);
    origin_below != destination_below
}

// Typed from 009de490
/// `ActorMover::SetPathingFailed` (Xbox PDB): the flag stored. Cleared: the failed destination's
/// flag 2 set, and done. Set: a process-type-3 actor outdoors in grid cell (0, 0) with no nav mesh
/// info there is placed at the request's destination (`008ad1c0`); then the failure time-out (the
/// actor visible or not, or the request's ends across water) against the seconds since the last
/// and the first failure: a fresh failure resets the count, a third one past the time-out of the
/// first runs `009de8b0` first, any other only counts. In the exe's frame (0x8c bytes): the
/// placement position at +0x60, the water test's positions at +0x54, +0x48, +0x3c, +0x30.
pub fn set_pathing_failed(e: &mut Engine, this: Ptr, failed: bool) {
    let m = this.addr();
    set_flag(e, m, PATHING_FAILED, failed);
    if !failed {
        let flags = m.wrapping_add(FAILED_DESTINATION + 0x26);
        let byte = e.mem.u8(flags);
        e.mem.set_u8(flags, byte | 2);
        return;
    }
    e.with_stack(0x8c, |e, frame| {
        let frame = frame.addr();
        let actor = actor(e, m);
        if process_type(e, actor) == 3 {
            let cell = parent_cell(e, actor);
            if cell == 0 || !cell_is_interior(e, cell) {
                place_outside_nav_mesh(e, m, actor, frame + 0x60);
            }
        }
        let visible = typed_call!(
            FAMILY,
            0x008b_0190,
            actor_reactions::is_visible(e, Ptr::new(actor), 7u32)
        );
        let mut timeout = fpu_copy(e.mem.f32(if visible {
            FAILURE_TIMEOUT_VISIBLE
        } else {
            FAILURE_TIMEOUT_HIDDEN
        }));
        if request(e, m) != 0
            && request_ends_differ_in_water(
                e,
                m,
                [frame + 0x54, frame + 0x48, frame + 0x3c, frame + 0x30],
            )
        {
            timeout = fpu_copy(e.mem.f32(FAILURE_TIMEOUT_WATER));
        }
        let since_last = seconds_since(e, field(e, m, LAST_FAILURE));
        let since_first = seconds_since(e, field(e, m, FIRST_FAILURE));
        if timeout <= since_last {
            set_field(e, m, FAILURE_COUNT, 0);
            set_field(e, m, LAST_FAILURE, timer_now(e));
            set_field(e, m, FIRST_FAILURE, timer_now(e));
        } else if timeout <= since_first && field(e, m, FAILURE_COUNT) as i32 >= 2 {
            typed_call!(FAMILY, 0x009d_e8b0, unstick(e, this));
            set_field(e, m, FAILURE_COUNT, 0);
            set_field(e, m, LAST_FAILURE, timer_now(e));
            set_field(e, m, FIRST_FAILURE, timer_now(e));
        } else {
            let count = field(e, m, FAILURE_COUNT);
            set_field(e, m, FAILURE_COUNT, count.wrapping_add(1));
            set_field(e, m, LAST_FAILURE, timer_now(e));
        }
    });
}

/// `SetPathingFailed`'s placement: an actor in grid cell (0, 0) (its position's x and y truncated
/// and shifted down by 12) of a world space with no nav mesh info there is placed at the held
/// request's destination (copied to `scratch`).
fn place_outside_nav_mesh(e: &mut Engine, m: u32, actor: u32, scratch: u32) {
    let position = e.vcall(actor, 0x1f4, &[]).u32();
    let x = f64::from(e.mem.f32(position));
    let grid_x = ftol(e, x) >> 12;
    let position = e.vcall(actor, 0x1f4, &[]).u32();
    let y = f64::from(e.mem.f32(position + 4));
    let grid_y = ftol(e, y) >> 12;
    if grid_x != 0 || grid_y != 0 {
        return;
    }
    let packed = e
        .call(
            PACK_GRID_COORDS,
            &args![
                u32::from(low_half(crt::unsigned(grid_x))),
                u32::from(low_half(crt::unsigned(grid_y)))
            ],
        )
        .u32();
    let world_space = e.call(GET_WORLD_SPACE, &args![actor]).u32();
    let tes = e.mem.u32(TES_POINTER);
    let map = e.call(NAV_MESH_INFO_MAP, &args![tes]).u32();
    let info = typed_call!(
        pathing::FAMILY,
        0x006b_7850,
        pathing::navmesh::info_in_world(e, Ptr::new(map), Ptr::new(world_space), packed)
    );
    if info != 0 {
        return;
    }
    let destination = destination(request(e, m));
    let space = word(e, destination + 0x1c);
    let word_18 = word(e, destination + 0x18);
    let position = position_of(e, destination, scratch);
    e.call(
        ACTOR_PLACE,
        &args![actor, position, 0.0f32, word_18, space, 0u32, 1u32],
    );
}

// Typed from 009de8b0
/// `SetPathingFailed`'s third failure: when the handler can warp to its next node (slot 0x74) with
/// a path, only that. Otherwise the actor is stuck when it follows the player and is farther from
/// them than twice the request's target radius, or (process type 0) the request's ends lie across
/// water or its own location doesn't resolve onto the nav mesh; a stuck actor gets a request
/// solved from its location and is placed 128 (or 256) short of that path's end, or at the first
/// point of an unsolved one (`009df010`, or for a follower in another world space
/// `MoveRefToNewSpace` and its slot 0x2a8).
pub fn unstick(e: &mut Engine, this: Ptr) {
    // The exe's frame (0x210 bytes): the follow distance's difference at +0xa4, the water test's
    // positions at +0x98, +0x8c, +0x80, +0x74, the actor's location at +0x1d0, the request at
    // +0x10c and its destination location at +0x4c, the target at +0x1c0, the path at +0xbc, the
    // path points at +0x40 and +0x34.
    e.with_stack(0x210, |e, frame| unstick_in_frame(e, this, frame.addr()));
}

fn unstick_in_frame(e: &mut Engine, this: Ptr, frame: u32) {
    let m = this.addr();
    let actor = actor(e, m);
    let handler = handler(e, m);
    if handler != 0 && word(e, handler + 0x0c) != 0 && e.vcall(handler, 0x74, &[]).bool() {
        return;
    }
    let mut stuck = false;
    if request(e, m) == 0 {
        return;
    }
    let player = player(e);
    if typed_call!(
        FAMILY,
        0x008b_c7f0,
        actor_p6b::is_following(e, Ptr::new(actor), player)
    ) {
        let handler = self::handler(e, m);
        if handler != 0
            && path(e, m) != 0
            && !e.vcall(handler, 0x34, &[]).bool()
            && !path_flag_40(e, path(e, m))
        {
            typed_call!(
                FAMILY,
                0x0089_85d0,
                actor_p3::fn_008985d0(e, Ptr::new(actor))
            );
            return;
        }
        let player_position = e.vcall(player, 0x1f4, &[]).u32();
        let actor_position = e.vcall(actor, 0x1f4, &[]).u32();
        let difference = subtract(e, actor_position, frame + 0xa4, player_position);
        let distance = f64::from(typed_call!(
            pathing::FAMILY,
            0x0058_9850,
            pathing::point::length_2d(e, Ptr::new(difference))
        ));
        let radius = target_radius(e, request(e, m));
        if radius + radius < distance {
            stuck = true;
        }
    }
    if process_type(e, actor) == 0 {
        if request_ends_differ_in_water(
            e,
            m,
            [frame + 0x98, frame + 0x8c, frame + 0x80, frame + 0x74],
        ) {
            stuck = true;
        }
        let location = frame + 0x1d0;
        e.call(LOCATION_FROM_ACTOR, &args![location, actor]);
        e.call(LOCATION_RESOLVE_NAV_MESH, &args![location, 0u32]);
        if !typed_call!(
            pathing::FAMILY,
            0x006d_d6a0,
            pathing::location::has_triangle(e, Ptr::new(location))
        ) {
            stuck = true;
        }
        e.call(LOCATION_DESTRUCT, &args![location]);
    }
    if !stuck {
        return;
    }
    replace_and_place(e, this, actor, player, frame);
}

/// `009de8b0` for a stuck actor: the request from the held one's destination to the actor's own
/// location solved, the actor placed short of its end.
#[allow(clippy::cast_possible_truncation)]
fn replace_and_place(e: &mut Engine, this: Ptr, actor: u32, player: u32, frame: u32) {
    let m = this.addr();
    let request = frame + 0x10c;
    request_construct(e, request);
    let held_destination = destination(self::request(e, m));
    typed_call!(
        pathing::FAMILY,
        0x006d_3ac0,
        pathing::pathfind_array_entries::set_origin(
            e,
            Ptr::new(request),
            Ptr::new(held_destination)
        )
    );
    let location = frame + 0x4c;
    e.call(LOCATION_FROM_ACTOR, &args![location, actor]);
    request_set_destination(e, request, location);
    e.call(LOCATION_DESTRUCT, &args![location]);
    let radius = fpu_copy(e.mem.f32(FAILURE_TARGET_RADIUS));
    set_request_float(e, request, 0x74, radius);
    let actor_float = f64::from(typed_call!(
        FAMILY,
        0x008b_e280,
        actor_p6b::width(e, Ptr::new(actor))
    ));
    let scale = e.mem.f64(ACTOR_FLOAT_SCALE);
    set_request_float(e, request, 0x68, (actor_float * scale) as f32);
    request_set_actor(e, request, actor);
    typed_call!(
        FAMILY,
        0x008a_d8f0,
        actor_life_state::set_byte_9b(e, word_as(request), 1u8)
    );
    typed_call!(
        FAMILY,
        0x009d_eff0,
        set_ignore_smoothing(e, Ptr::new(request), 1)
    );
    e.mem.set_u8(request + 0x98, 0);
    request_set_swim_and_fly(e, request, actor);
    e.mem.set_u8(request + 0xa1, 1);

    let target = frame + 0x1c0;
    let path = frame + 0xbc;
    typed_call!(
        pathing::FAMILY,
        0x006e_7650,
        pathing::search::cache_new(e, Ptr::new(path))
    );
    let solved = typed_call!(
        pathing::FAMILY,
        0x006d_0900,
        pathing::pathfind_solvers_a::solve_request(e, Ptr::new(request), Ptr::new(path))
    );
    let mut found = true;
    if solved {
        if second_count(e, path) < 2 {
            found = false;
        } else {
            let mut margin = fpu_copy(e.mem.f32(PATH_MARGIN_SHORT));
            let actor_float = f64::from(typed_call!(
                FAMILY,
                0x008b_e280,
                actor_p6b::width(e, Ptr::new(actor))
            ));
            let half = e.mem.f64(HALF);
            if actor_float * half > e.mem.f64(HUNDRED) {
                margin = fpu_copy(e.mem.f32(PATH_MARGIN_LONG));
            }
            let length = typed_call!(
                pathing::FAMILY,
                0x006e_78d0,
                pathing::solution::current_path_length(e, Ptr::new(path))
            );
            let mut distance = (f64::from(length) - f64::from(margin)) as f32;
            if f64::from(distance) < e.mem.f64(ZERO_DOUBLE) {
                distance = (f64::from(length) * half) as f32;
            }
            let point = typed_call!(
                pathing::FAMILY,
                0x006e_8790,
                pathing::solution::point_along(
                    e,
                    Ptr::new(path),
                    Ptr::new(frame + 0x40),
                    0.0f32,
                    fpu_copy(distance)
                )
            )
            .addr();
            copy_point(e, point, target);
        }
    } else if second_count(e, path) == 0 {
        found = false;
    } else {
        let element = typed_call!(
            pathing::FAMILY,
            0x006b_05a0,
            pathing::smoother_pov::last_node(e, Ptr::new(path))
        )
        .addr();
        let point = position_of(e, element + 4, frame + 0x34);
        copy_point(e, point, target);
    }
    if found {
        let follower_elsewhere = typed_call!(
            FAMILY,
            0x008b_c7f0,
            actor_p6b::is_following(e, Ptr::new(actor), player)
        ) && {
            let own_space = e.call(GET_WORLD_SPACE, &args![actor]).u32();
            own_space != e.call(GET_WORLD_SPACE, &args![player]).u32()
        };
        if follower_elsewhere {
            let space = e.call(GET_WORLD_SPACE, &args![player]).u32();
            let cell = parent_cell(e, player);
            e.call(MOVE_REF_TO_NEW_SPACE, &args![actor, cell, space]);
            e.vcall(actor, 0x2a8, &args![target]);
        } else {
            typed_call!(
                FAMILY,
                0x009d_f010,
                move_actor_to_location(e, this, Ptr::new(target))
            );
        }
    }
    typed_call!(
        pathing::FAMILY,
        0x006e_7720,
        pathing::solution::destructor(e, Ptr::new(path))
    );
    request_destruct(e, request);
}

// Typed from 009deff0
/// `PathingRequest`'s byte +0xa3 (`bIgnoreSmoothingIfFails`, Xbox PDB).
pub fn set_ignore_smoothing(e: &mut Engine, this: Ptr, flag: u32) {
    e.mem
        .set_u8(this.addr().wrapping_add(0xa3), flag.to_le_bytes()[0]);
}

// Typed from 009df010
/// `ActorMover::MoveActorToLocation` (Xbox PDB): the actor placed at the position (reported to the
/// task queue on the special thread, else its slot 0x2a8), the location set on the reference, and
/// in a world space moved to a new space when the cell at the position is not its own. True with
/// no world space, a desired process level other than 0, or the player sleeping or resting.
pub fn move_actor_to_location(e: &mut Engine, this: Ptr, position: Ptr) -> bool {
    let actor = actor(e, this.addr());
    if typed_call!(FAMILY, 0x008c_7aa0, actor_update::thread_is_special(e)) {
        let target = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
        e.call(REPORT_PATH_END, &args![target, actor, position]);
        let target = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
        e.call(REPORT_MOVE_DONE, &args![target, actor]);
    } else {
        e.vcall(actor, 0x2a8, &args![position]);
    }
    e.call(SET_LOCATION_ON_REFERENCE, &args![actor, position]);
    let world_space = e.call(GET_WORLD_SPACE, &args![actor]).u32();
    if world_space == 0 {
        return true;
    }
    let cell = parent_cell(e, actor);
    let cell_at = e
        .call(GET_CELL_FROM_WORLD_COORD, &args![world_space, position])
        .u32();
    if cell != cell_at {
        e.call(MOVE_REF_TO_NEW_SPACE, &args![actor, 0u32, world_space]);
    }
    if e.call(GET_DESIRED_PROCESS_LEVEL, &args![actor]).u32() != 0 {
        return true;
    }
    player_sleeping(e)
}

// ---- Save and load -----------------------------------------------------------------------------

/// The fields `SaveGame` writes and `LoadGame` reads first, in order, with their sizes.
const SAVED_FIELDS: [(u32, u32); 17] = [
    (PREVIOUS_NODE, 2),
    (NEXT_NODE, 2),
    (PATHING_FAILED, 1),
    (PREFERRED_MODE, 4),
    (FORCE_MOVE_MODE, 1),
    (FORCED_MODE, 4),
    (STOP_NEXT_UPDATE, 1),
    (FACE_TARGET_POINT, 1),
    (LOOK_AT_POINT, 12),
    (CACHED_MOVE_DELTA, 12),
    (CACHED_MODE, 4),
    (WAITING_FOR_PATH, 1),
    (LEVEL_CHANGED, 1),
    (VALID_DELTA, 1),
    (IN_DIALOG, 1),
    (STOP_MOVE_ANIM, 1),
    (STATE, 4),
];

fn save_bytes(e: &mut Engine, buffer: u32, address: u32, size: u32) {
    e.call(SAVE_BYTES, &args![buffer, address, size, 0u32]);
}

fn load_bytes(e: &mut Engine, buffer: u32, address: u32, size: u32) {
    e.call(LOAD_BYTES, &args![buffer, address, size]);
}

// Typed from 009df100
/// `ActorMover::SaveGame` (Xbox PDB, vtable slot 10): the node indexes, flags, move modes, points
/// and state, the time since the last failure and the failure count, the failed destination (its
/// slot 0), the detection door's form id, then a flag byte (1 request, 2 path, 4 virtual or 8
/// detailed handler) and the request (its type byte, its slot 0x18), the path (`006e8b10`) and the
/// handler (slot 0x78). In the exe's frame (0x18 bytes): the time at +0x10, the flag byte at
/// +0x17, the request type at +0xf.
pub fn save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let m = this.addr();
    let save = buffer.addr();
    for (offset, size) in SAVED_FIELDS {
        save_bytes(e, save, m.wrapping_add(offset), size);
    }
    e.with_stack(0x18, |e, frame| {
        let frame = frame.addr();
        let since = timer_now(e).wrapping_sub(field(e, m, LAST_FAILURE));
        e.mem.set_u32(frame + 0x10, since);
        save_bytes(e, save, frame + 0x10, 4);
        save_bytes(e, save, m.wrapping_add(FAILURE_COUNT), 4);
        e.vcall(m.wrapping_add(FAILED_DESTINATION), 0x00, &args![buffer]);
        let door = field(e, m, DETECTION_DOOR);
        typed_call!(
            save::FAMILY,
            0x0086_5db0,
            save::refs::save_numeric_form_id(e, buffer, door, 0)
        );
        let mut flags = 0u8;
        if request(e, m) != 0 {
            flags |= 1;
        }
        if path(e, m) != 0 {
            flags |= 2;
        }
        let handler = handler(e, m);
        if handler != 0 {
            flags |= if e.vcall(handler, 0x34, &[]).bool() {
                8
            } else {
                4
            };
        }
        e.mem.set_u8(frame + 0x17, flags);
        save_bytes(e, save, frame + 0x17, 1);
        if request(e, m) != 0 {
            let kind = e.vcall(request(e, m), 0x10, &[]).u8();
            e.mem.set_u8(frame + 0xf, kind);
            save_bytes(e, save, frame + 0xf, 1);
            e.vcall(request(e, m), 0x18, &args![buffer]);
        }
        if path(e, m) != 0 {
            let path = path(e, m);
            typed_call!(
                pathing::FAMILY,
                0x006e_8b10,
                pathing::solution::save_game(e, Ptr::new(path), buffer)
            );
        }
        let handler = self::handler(e, m);
        if handler != 0 {
            e.vcall(handler, 0x78, &args![buffer]);
        }
    });
}

// Typed from 009df3d0
/// `ActorMover::LoadGame` (Xbox PDB, vtable slot 11): what `SaveGame` wrote. The save version (the
/// buffer's slot 0) gates the failure timing (0x0e and later) and the failed destination (7 and
/// later). The request made for its type (`CreatePathingRequest`, its slot 0x1c, given the actor
/// unless the process's package flag test says not), the path loaded and its nodes checked (a node
/// with flag 1 whose location has no nav mesh makes a stale path: printed, then the current data
/// cleared and the mover failed) and the handler made (4 virtual, 8 detailed; its slot 0x7c). In
/// the exe's frame (0x4c bytes): the stored time at +0x38, the flag byte at +0x3e, the request
/// type at +0x37.
pub fn load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let m = this.addr();
    let load = buffer.addr();
    for (offset, size) in SAVED_FIELDS {
        load_bytes(e, load, m.wrapping_add(offset), size);
    }
    e.with_stack(0x4c, |e, frame| {
        let frame = frame.addr();
        let local = frame + 0x38;
        if e.vcall(load, 0x00, &[]).u8() >= 0x0e {
            e.mem.set_u32(local, 0);
            load_bytes(e, load, local, 4);
            let stored = e.mem.u32(local);
            if stored < timer_now(e) {
                set_field(e, m, LAST_FAILURE, timer_now(e).wrapping_sub(stored));
            }
            load_bytes(e, load, m.wrapping_add(FAILURE_COUNT), 4);
        }
        if e.vcall(load, 0x00, &[]).u8() >= 7 {
            e.vcall(m.wrapping_add(FAILED_DESTINATION), 0x04, &args![buffer]);
        }
        e.call(LOAD_FORM_ID, &args![load, m.wrapping_add(DETECTION_DOOR)]);
        e.mem.set_u8(frame + 0x3e, 0);
        load_bytes(e, load, frame + 0x3e, 1);
        let flags = e.mem.u8(frame + 0x3e);
        let actor = actor(e, m);
        if flags & 1 != 0 {
            load_request(e, m, buffer, actor, frame + 0x37);
        }
        let stale = flags & 2 != 0 && load_path(e, m, buffer, actor);
        if flags & 4 != 0 {
            let new = new_path_handler(e, m, actor, 0x20, VIRTUAL_HANDLER);
            set_field(e, m, HANDLER, new);
        } else if flags & 8 != 0 {
            let new = new_path_handler(e, m, actor, 0xe4, DETAILED_HANDLER);
            set_field(e, m, HANDLER, new);
        }
        let handler = handler(e, m);
        if handler != 0 {
            e.vcall(handler, 0x7c, &args![buffer]);
        }
        if stale {
            typed_call!(FAMILY, 0x009d_af80, clear_current_data(e, this));
            set_field(e, m, STATE, STATE_FAILED);
            typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, true));
        }
    });
}

/// `LoadGame`'s request: its type byte read into `kind_at`, the request made for it and held, its
/// slot 0x1c, the actor given unless its process's flag test (`008c6b00` on the process's +4)
/// answers.
fn load_request(e: &mut Engine, m: u32, buffer: Ptr, actor: u32, kind_at: u32) {
    e.mem.set_u8(kind_at, 0);
    load_bytes(e, buffer.addr(), kind_at, 1);
    let kind = u32::from(e.mem.u8(kind_at));
    let made = typed_call!(
        pathing::FAMILY,
        0x006e_2f80,
        pathing::requests::create_pathing_request(e, kind)
    )
    .addr();
    set_pointer(e, m.wrapping_add(REQUEST), made);
    e.vcall(request(e, m), 0x1c, &args![buffer]);
    if actor != 0 && process_of(e, actor) != 0 {
        let process = process_of(e, actor);
        let answer = typed_call!(
            FAMILY,
            0x008c_6b00,
            super::actor_package::flag(e, Ptr::new(process + 4), 0)
        );
        if answer & 0xff == 0 {
            request_set_actor(e, request(e, m), actor);
        }
    }
}

/// `LoadGame`'s path: made (`00aa13e0`, `006e7650`), held and loaded, then each node checked; true
/// for a stale path (printed).
fn load_path(e: &mut Engine, m: u32, buffer: Ptr, actor: u32) -> bool {
    let block = e.call(ALLOCATE, &args![0x44u32]).u32();
    let made = if block != 0 {
        typed_call!(
            pathing::FAMILY,
            0x006e_7650,
            pathing::search::cache_new(e, Ptr::new(block))
        )
        .addr()
    } else {
        0
    };
    set_pointer(e, m.wrapping_add(PATH), made);
    let held = path(e, m);
    typed_call!(
        pathing::FAMILY,
        0x006e_8d50,
        pathing::solution::load_game(e, Ptr::new(held), buffer)
    );
    let mut index = 0u32;
    while index < node_count(e, path(e, m)) {
        let node = path_node(e, path(e, m), index);
        if e.mem.u32(node) & 1 != 0 {
            let node = path_node(e, path(e, m), index);
            if e.call(LOCATION_NAV_MESH_TEST, &args![node + 4]).u32() == 0 {
                let id = word(e, actor + 0xc);
                let name = e.vcall(actor, 0x130, &[]).u32();
                e.call(PRINT_LINE, &args![STALE_PATH_FORMAT, name, id]);
                return true;
            }
        }
        index += 1;
    }
    false
}

// Typed from 009df8c0
/// `ActorMover::InitLoadGame` (Xbox PDB, vtable slot 12): the load buffer passed to the handler
/// (slot 0x80); with a request of type 5 whose actor's slot 0x428 object resolves (`004fb070`,
/// `009d9f20`), the request attached to that object through a temporary `NiPointer` (the exe's
/// 0x28-byte frame, at +0x10); then the request's slot 0x20 and the actor given to it.
pub fn init_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let m = this.addr();
    let actor = actor(e, m);
    let handler = handler(e, m);
    if handler != 0 {
        e.vcall(handler, 0x80, &args![buffer]);
    }
    if request(e, m) == 0 {
        return;
    }
    if e.vcall(request(e, m), 0x10, &[]).u32() == 5 {
        let held = request(e, m);
        let object = e.vcall(actor, 0x428, &[]).u32();
        if object != 0 && e.call(SLOT_OBJECT_HOLDER, &args![object]).u32() != 0 {
            let holder = e.call(SLOT_OBJECT_HOLDER, &args![object]).u32();
            let value = e.call(SLOT_OBJECT_VALUE, &args![holder]).u32();
            e.with_stack(0x28, |e, frame| {
                let temporary = frame.addr() + 0x10;
                typed_call!(
                    animation::FAMILY,
                    0x0063_3c90,
                    animation::queued::pointer_init(e, Ptr::new(temporary), Ptr::new(value))
                );
                e.call(REQUEST_ATTACH, &args![held, temporary]);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, Ptr::new(temporary))
                );
            });
        }
    }
    e.vcall(request(e, m), 0x20, &args![buffer]);
    request_set_actor(e, request(e, m), actor);
}

// Typed from 009dfa00
/// `ActorMover::FinishLoadGame` (Xbox PDB, vtable slot 13; its word is not read): a mover waiting
/// for a path with a request asks `PathManager::BuildPath` again (the message queue made if
/// needed); a type-5 request whose holder (+0xb0) is empty, or a refused build, fails the mover
/// and ends the wait.
pub fn finish_load_game(e: &mut Engine, this: Ptr, _unused: u32) {
    let m = this.addr();
    if !flag(e, m, WAITING_FOR_PATH) || request(e, m) == 0 {
        return;
    }
    let mut give_up = false;
    if e.vcall(request(e, m), 0x10, &[]).u32() == 5 && word(e, request(e, m) + 0xb0) == 0 {
        give_up = true;
    }
    if field(e, m, MESSAGE_QUEUE) == 0 {
        reset_message_queue(e, m);
    }
    // The exe's frame (0x48 bytes) with the `BuildPath` arguments' 0xc bytes below it.
    if !give_up && e.with_stack(0xc + 0x48, |e, raw| build_path(e, m, raw.addr(), true)) {
        return;
    }
    typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, true));
    set_flag(e, m, WAITING_FOR_PATH, false);
}

// Typed from 009dfb80
/// `ActorMover::Revert` (Xbox PDB, vtable slot 14; its word is not read): what the mover holds
/// released (a new message queue when it was waiting, the request and the path dropped, the
/// handler deleted), then the constructor's reset of the state.
pub fn revert(e: &mut Engine, this: Ptr, _unused: u32) {
    let m = this.addr();
    if flag(e, m, WAITING_FOR_PATH) {
        reset_message_queue(e, m);
    }
    set_field(e, m, STATE, 0);
    set_pointer(e, m.wrapping_add(REQUEST), 0);
    set_pointer(e, m.wrapping_add(PATH), 0);
    delete_handler(e, handler(e, m));
    set_field(e, m, HANDLER, 0);
    set_field(e, m, PREFERRED_MODE, 0x101);
    typed_call!(FAMILY, 0x009d_e490, set_pathing_failed(e, this, false));
    set_node(e, m, PREVIOUS_NODE, 0xffff);
    set_node(e, m, NEXT_NODE, 0xffff);
    for at in [LEVEL_CHANGED, STOP_NEXT_UPDATE, WAITING_FOR_PATH, IN_DIALOG] {
        set_flag(e, m, at, false);
    }
    copy_point(e, UNSET_POINT, m.wrapping_add(LOOK_AT_POINT));
    copy_point(e, UNSET_POINT, m.wrapping_add(CACHED_MOVE_DELTA));
    for at in [
        FACE_TARGET_POINT,
        FORCE_MOVE_MODE,
        STOP_MOVE_ANIM,
        VALID_DELTA,
    ] {
        set_flag(e, m, at, false);
    }
    for at in [
        FORCED_MODE,
        CACHED_MODE,
        DETECTION_DOOR,
        FAILURE_COUNT,
        LAST_FAILURE,
        FIRST_FAILURE,
    ] {
        set_field(e, m, at, 0);
    }
}

// Typed from 009dfd50
/// The last element of an array of 0x30-byte elements whose count is at +8 (`006e8f40` at
/// `count - 1`); the receiver is the array.
pub fn last_element(e: &mut Engine, array: u32) -> u32 {
    let count = e.mem.u32(array.wrapping_add(8));
    typed_call!(
        pathing::FAMILY,
        0x006e_8f40,
        pathing::solution::virtual_element(e, Ptr::new(array), count.wrapping_sub(1))
    )
    .addr()
}
