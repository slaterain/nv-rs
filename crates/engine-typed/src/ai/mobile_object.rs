//! `MobileObject` (its Xbox PDB source unit): `MobileObject::Move` (`0092f260`, which
//! `Actor::Move` calls for every actor that moves, and the projectiles for themselves), the
//! character controller's small flag tests and setters it and the movement step use, the
//! controller and process level getters, the dialogue test, and the unit's one-store setters.
//!
//! **Native.** The callees other families type are typed calls (the points' sum, difference and
//! length, the matrix rotation and the Havok vector; the parent cell; the interface's dialogue
//! test); the actor's slots are answered in place or as typed calls when they hold their known
//! bodies (the character test, the reference kind test, the 3D, the location, the state and
//! knocked tests, the immobile base, the heading, the location set, the actor value); the
//! one-instruction callees are done in place (the controller's flag word at +0x410's +4 and its
//! setters, the angles at +0x24, the position at +0x30, a setting's value at +4, the world
//! translate at +0x8c, the zero vector, the timer rate, the frame timer's step). The stack frame
//! and every store into it are the exe's: the callees read those locals.
//!
//! **Threads and floats.** These run on main and on the AI threads. The step over the timer rate,
//! the controller's step setting times the frame timer's step and the raise of a point by twice
//! the controller's scaled radius are the exe's x87 steps (`engine_core::x87`, at the running
//! thread's precision); everything else is moved, compared or quieted.

use super::{actor_frame, movement, FAMILY};
use crate::game_update;
use crate::{ai_queries, dispatch, interface, pathing, slot_target};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_sub};
use engine_core::{args, typed_call, Engine};

/// The player character (the global word).
const PLAYER: u32 = 0x011d_ea3c;
/// The double an angle may not equal.
const BAD_ANGLE: u32 = 0x0102_31b0;
/// The log line for a bad angle.
const BAD_ANGLE_FORMAT: u32 = 0x0108_a7a8;
/// The physics step count setting (its value at +4), the frame's period index, the last period
/// seen and whether the controller is skipped in it.
const PHYSICS_STEPS: u32 = 0x011e_05b4;
const PERIOD_INDEX: u32 = 0x011a_2fe0;
const LAST_PERIOD: u32 = 0x011e_054c;
const PERIOD_SKIPS: u32 = 0x011e_0550;
/// The float the controller's movement test gets, and the zero vector (`00458b20`).
const MOVE_FRACTION: u32 = 0x0101_7d00;
const ZERO_VECTOR: u32 = 0x0126_7e30;
/// The warp distance setting (its value at +4: a squared distance from the camera).
const WARP_DISTANCE: u32 = 0x0126_7bd4;
/// The double that means no water.
const NO_WATER: u32 = 0x0102_41b0;
/// `TES` (the global word).
const TES: u32 = 0x011d_ea10;
/// The fade node test's float.
const FADE_REACH: u32 = 0x0103_0ff0;
/// The controller's step setting (its value at +4) and the frame timer (its step at +0xc,
/// `0084d030`).
const CONTROLLER_STEP: u32 = 0x011e_0574;
const FRAME_TIMER: u32 = 0x011f_6394;
/// The squared distance past which the reference takes its own location again, and the margin
/// past which it is raised to the ground (doubles).
const RESYNC_DISTANCE: u32 = 0x0108_a7a0;
const GROUND_MARGIN: u32 = 0x0101_db88;
/// The timer rate (`00716440`'s float).
const TIMER_RATE: u32 = 0x011a_c3a0;
/// The controller's float `00930620` copies, and the three words `009304d0` copies twice.
const CONTROLLER_FLOAT: u32 = 0x011b_014c;
const INPUT_DEFAULTS: u32 = 0x011f_426c;

/// The bodies the slots hold that are answered in place or as typed calls.
const ANSWERS_TRUE: u32 = 0x008d_0360;
const ANSWERS_FALSE: u32 = 0x0047_c850;
const ANSWERS_ZERO: u32 = 0x00ac_bb70;
const KIND_TEST: u32 = 0x0057_25b0;
const ARROW_LIST: u32 = 0x008d_8800;
const BASE_IMMOBILE: u32 = 0x0087_d750;
const LIFE_STATE_IS_1: u32 = 0x0087_d6a0;
const KNOCKED: u32 = 0x0088_4560;
const SET_LOCATION: u32 = 0x0093_1620;
const HEADING: u32 = 0x008b_d7b0;
const ACTOR_VALUE: u32 = 0x0088_0580;
const CREATURE_ACTOR_VALUE: u32 = 0x008d_4840;
const PROCESS_CHAR_CONTROLLER: u32 = 0x008d_8480;

/// The process (+0x68) and the loaded data (+0x64).
const PROCESS: u32 = 0x68;
const LOADED_DATA: u32 = 0x64;

/// A float as `FLD dword` loads it (a signalling NaN quieted).
fn quiet(value: f32) -> f32 {
    f32::from_bits(x87_quiet_bits(value.to_bits()))
}

fn process_of(e: &Engine, object: u32) -> u32 {
    e.mem.u32(object.wrapping_add(PROCESS))
}

/// Three words from `source` to `destination`.
fn copy3(e: &mut Engine, destination: u32, source: u32) {
    for i in 0..3 {
        let word = e.mem.u32(source.wrapping_add(4 * i));
        e.mem.set_u32(destination.wrapping_add(4 * i), word);
    }
}

/// The controller's flag word (+0x410's +4, `00621270`) masked.
fn controller_flags(e: &Engine, controller: u32, mask: u32) -> bool {
    e.mem.u32(controller.wrapping_add(0x414)) & mask != 0
}

/// `00629670` on the controller's +0x410: the mask set when `set`, cleared otherwise.
fn set_controller_flags(e: &mut Engine, controller: u32, mask: u32, set: bool) {
    let at = controller.wrapping_add(0x414);
    let flags = e.mem.u32(at);
    e.mem
        .set_u32(at, if set { flags | mask } else { flags & !mask });
}

// ---- The object's slots --------------------------------------------------------------------

/// Slot 0x100 (whether it is a character): in place for the constant bodies.
fn is_actor(e: &mut Engine, object: u32) -> bool {
    match slot_target(e, object, 0x100) {
        ANSWERS_TRUE => true,
        ANSWERS_FALSE => false,
        _ => e.vcall(object, 0x100, &[]).bool(),
    }
}

/// Slot 0x224 (a reference kind test): in place for its known bodies (`005725b0`: the form type,
/// the byte at +4, in 0x3d..=0x40 or 0x69).
pub(super) fn slot_224(e: &mut Engine, object: u32) -> bool {
    match slot_target(e, object, 0x224) {
        ANSWERS_TRUE => true,
        KIND_TEST => {
            let kind = e.mem.u8(object.wrapping_add(4));
            (0x3d..=0x40).contains(&kind) || kind == 0x69
        }
        _ => e.vcall(object, 0x224, &[]).bool(),
    }
}

/// Slot 0x224 asked with its answer unused: nothing for its known bodies (they only read).
fn ask_slot_224(e: &mut Engine, object: u32) {
    if !matches!(slot_target(e, object, 0x224), ANSWERS_TRUE | KIND_TEST) {
        e.vcall(object, 0x224, &[]);
    }
}

/// Slot 0x214 (the movement mode): the word at +0x1ac (`008d8800`) or 0 (`00acbb70`).
fn movement_mode(e: &mut Engine, object: u32) -> u32 {
    match slot_target(e, object, 0x214) {
        ARROW_LIST => typed_call!(
            FAMILY,
            0x008d_8800,
            actor_frame::attached_arrow_list(e, Ptr::new(object))
        ),
        ANSWERS_ZERO => 0,
        _ => e.vcall(object, 0x214, &[]).u32(),
    }
}

/// Slot 0x4b4 (an immobile base form).
fn base_immobile(e: &mut Engine, object: u32) -> bool {
    match slot_target(e, object, 0x4b4) {
        BASE_IMMOBILE => typed_call!(
            FAMILY,
            0x0087_d750,
            actor_frame::base_is_immobile(e, Ptr::new(object))
        ),
        ANSWERS_FALSE => false,
        _ => e.vcall(object, 0x4b4, &[]).bool(),
    }
}

/// Slot 0x2e8 (life state 1).
fn life_state_1(e: &mut Engine, object: u32) -> bool {
    match slot_target(e, object, 0x2e8) {
        LIFE_STATE_IS_1 => typed_call!(
            FAMILY,
            0x0087_d6a0,
            actor_frame::life_state_is_1(e, Ptr::new(object))
        ),
        ANSWERS_FALSE => false,
        _ => e.vcall(object, 0x2e8, &[]).bool(),
    }
}

/// Slot 0x230 (knocked).
fn knocked(e: &mut Engine, object: u32) -> bool {
    match slot_target(e, object, 0x230) {
        KNOCKED => typed_call!(
            FAMILY,
            0x0088_4560,
            actor_frame::knocked(e, Ptr::new(object))
        ),
        ANSWERS_FALSE => false,
        _ => e.vcall(object, 0x230, &[]).bool(),
    }
}

/// Slot 0x38c.
fn slot_38c(e: &mut Engine, object: u32) -> bool {
    slot_target(e, object, 0x38c) == ANSWERS_TRUE || e.vcall(object, 0x38c, &[]).bool()
}

/// Slot 0x2a8 (the location set): [`movement::set_location`] as a typed call.
fn set_location(e: &mut Engine, object: u32, location: u32) {
    if slot_target(e, object, 0x2a8) == SET_LOCATION {
        typed_call!(
            FAMILY,
            0x0093_1620,
            movement::set_location(e, Ptr::new(object), location)
        );
    } else {
        e.vcall(object, 0x2a8, &args![location]);
    }
}

/// The heading `Move` turns its vectors by: the player's (`0080f790`), or slot 0x2bc with 0
/// ([`movement::heading`] as a typed call).
fn heading_of(e: &mut Engine, object: u32) -> f32 {
    if object == e.mem.u32(PLAYER) {
        e.call(0x0080_f790, &args![object, 0u32]).f32()
    } else if slot_target(e, object, 0x2bc) == HEADING {
        typed_call!(
            FAMILY,
            0x008b_d7b0,
            movement::heading(e, Ptr::new(object), 0)
        )
    } else {
        e.vcall(object, 0x2bc, &args![0u32]).f32()
    }
}

/// The actor value `index` of the actor's `ActorValueOwner` (+0xa4, its slot 8).
#[allow(clippy::cast_possible_wrap)]
pub(super) fn actor_value(e: &mut Engine, object: u32, index: u32) -> i32 {
    let owner = object.wrapping_add(0xa4);
    match slot_target(e, owner, 8) {
        ACTOR_VALUE => typed_call!(
            FAMILY,
            0x0088_0580,
            actor_frame::actor_value(e, Ptr::new(owner), index)
        ) as i32,
        CREATURE_ACTOR_VALUE => typed_call!(
            FAMILY,
            0x008d_4840,
            movement::creature_actor_value(e, Ptr::new(owner), index)
        ) as i32,
        _ => e.vcall(owner, 8, &args![index]).i32(),
    }
}

// ---- The matrices --------------------------------------------------------------------------

/// The z rotation by the object's heading into `matrix` (`004a0c90`).
fn heading_matrix(e: &mut Engine, object: u32, matrix: u32) {
    let heading = heading_of(e, object);
    e.call(0x004a_0c90, &args![matrix, heading]);
}

/// `vector` turned by `matrix` (`004b4500` into `out`), back into `vector`.
fn turn(e: &mut Engine, matrix: u32, out: u32, vector: u32) {
    let turned = typed_call!(
        dispatch::FAMILY,
        0x004b_4500,
        dispatch::math::rotate(e, Ptr::new(matrix), Ptr::new(out), Ptr::new(vector))
    );
    copy3(e, vector, turned.addr());
}

/// `point += other` (`0063c8a0`).
fn add_to(e: &mut Engine, point: u32, other: u32) {
    typed_call!(
        pathing::FAMILY,
        0x0063_c8a0,
        pathing::point::add_to(e, Ptr::new(point), Ptr::new(other))
    );
}

/// `out = a - b` (`00439ef0`), answered.
fn subtract(e: &mut Engine, a: u32, out: u32, b: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(e, Ptr::new(a), Ptr::new(out), Ptr::new(b))
    )
    .addr()
}

/// The squared length of a point (`004a7290`).
fn length_squared(e: &mut Engine, point: u32) -> f32 {
    typed_call!(
        pathing::FAMILY,
        0x004a_7290,
        pathing::point::length_squared(e, Ptr::new(point))
    )
}

/// An angle `Move` refuses: the bad angle's double, or not finite (`_isnan`, `_finite`).
fn angle_invalid(e: &Engine, angle: f32) -> bool {
    f64::from(angle) == e.mem.f64(BAD_ANGLE) || !angle.is_finite()
}

// ---- MobileObject::Move --------------------------------------------------------------------

// Typed from 0092f260
/// `MobileObject::Move` (Xbox PDB): moves the reference by `input` (a vector in its own frame)
/// over the step `delta` with `flags`, and returns its character controller (0 without one). The
/// step is over the timer rate for an actor with actor value 0x33; a bad angle is logged and the
/// angles zeroed. With physics steps, a controller in a skipped period moves the 3D by the turned
/// vector at once; otherwise the vector is the 3D's move. Far from the camera (beyond the warp
/// distance) an actor that may warp is placed on the navmesh (or the water) directly. Otherwise a
/// controller with no movement mode (or one that can move) gets the step (its slot 0xc8, or
/// `00c70b60` for an immobile one) and the reference takes its position, raised to the ground when
/// it is below it; without a controller the reference moves by the vector turned by its heading.
pub fn move_by(e: &mut Engine, this: Ptr, delta: f32, input: u32, flags: u32) -> u32 {
    let object = this.addr();
    e.with_stack(0x390, |e, stack| {
        let at = |offset: u32| stack.addr() + 0x390 - offset;
        let mut delta = delta;
        let actor = is_actor(e, object);
        let controller = typed_call!(FAMILY, 0x0093_06d0, char_controller(e, this));
        ask_slot_224(e, object);
        if actor && actor_value(e, object, 0x33) > 0 {
            // `FDIVR dword` (`0092f306`): the step over the timer rate (`00716440`, in place).
            let rate = x87_load32(e.mem.u32(TIMER_RATE));
            #[allow(clippy::cast_possible_truncation)]
            {
                delta = x87_div(x87_m32(delta.to_bits()), rate) as f32;
            }
        }
        // The position (`00436aa0`: +0x30).
        copy3(e, at(0x30), object.wrapping_add(0x30));
        // The angles (`00430830`: +0x24), each quieted, into the frame downwards.
        for i in 0..3 {
            let angle = quiet(e.mem.f32(object.wrapping_add(0x24 + 4 * i)));
            e.mem.set_f32(at(0x34) - 4 * i, angle);
        }
        let invalid = (0..3).any(|i| {
            let angle = e.mem.f32(at(0x34) - 4 * i);
            angle_invalid(e, angle)
        });
        if invalid {
            // The form id (`0084e3a0`: +0xc) and the name (slot 0x130) logged; the angles set to a
            // new zero point (`00416870` at -0x48).
            let id = e.mem.u32(object.wrapping_add(0xc));
            let name = e.vcall(object, 0x130, &[]).u32();
            e.call(0x005b_5e40, &args![BAD_ANGLE_FORMAT, name, id]);
            for i in 0..3 {
                e.mem.set_u32(at(0x48) + 4 * i, 0);
            }
            e.call(0x0057_5700, &args![object, 0u32, 0u32, 0u32]);
        }
        let steps = e.mem.u32(PHYSICS_STEPS + 4);
        if steps != 0 {
            let period = e.mem.u32(PERIOD_INDEX);
            if e.mem.u32(LAST_PERIOD) != period {
                let divisor = steps.wrapping_add(1);
                e.mem.set_u8(PERIOD_SKIPS, u8::from(period % divisor != 0));
                e.mem.set_u32(LAST_PERIOD, period);
            }
            if e.mem.u8(PERIOD_SKIPS) != 0 && controller_flags(e, controller, 0x100) {
                heading_matrix(e, object, at(0x70));
                turn(e, at(0x70), at(0x7c), input);
                // The 3D's local translate (`0043c490`: +0x58) plus the vector.
                let node = actor_frame::reference_3d(e, object);
                let moved = typed_call!(
                    pathing::FAMILY,
                    0x0043_9e90,
                    pathing::point::add(
                        e,
                        Ptr::new(node.wrapping_add(0x58)),
                        Ptr::new(at(0x88)),
                        Ptr::new(input)
                    )
                );
                copy3(e, at(0x30), moved.addr());
                let node = actor_frame::reference_3d(e, object);
                e.call(0x0044_0460, &args![node, at(0x30)]);
                return controller;
            }
            let location = actor_frame::position_of(e, object);
            let node = actor_frame::reference_3d(e, object);
            subtract(e, node.wrapping_add(0x58), at(0x94), location);
            heading_matrix(e, object, at(0xb8));
            let inverse = e.call(0x004b_45b0, &args![at(0xb8), at(0xe8)]).u32();
            let turned = typed_call!(
                dispatch::FAMILY,
                0x004b_4500,
                dispatch::math::rotate(
                    e,
                    Ptr::new(inverse),
                    Ptr::new(at(0xc4)),
                    Ptr::new(at(0x94))
                )
            );
            add_to(e, input, turned.addr());
        }
        let immobile = actor && base_immobile(e, object);
        let mode = movement_mode(e, object);
        let can_move = mode != 0 && controller != 0 && {
            let fraction = quiet(e.mem.f32(MOVE_FRACTION));
            // `0089d600`: the controller's +0x450; `00458b20`: the zero vector.
            e.call(
                0x0056_1730,
                &args![controller.wrapping_add(0x450), ZERO_VECTOR, fraction],
            )
            .u32()
                != 0
        };
        let camera = e.call(0x0052_4c90, &[]).u32();
        let location = actor_frame::position_of(e, object);
        // The camera's world translate (`0045bb80`: +0x8c).
        subtract(e, location, at(0x10c), camera.wrapping_add(0x8c));
        let distance = length_squared(e, at(0x10c));
        let down = actor
            && (e.call(0x0043_7bd0, &args![object]).bool()
                || actor_frame::in_state(e, object, false)
                || life_state_1(e, object)
                || knocked(e, object));
        let warp = e.mem.f32(WARP_DISTANCE + 4);
        if distance > warp
            && !slot_224(e, object)
            && !immobile
            && !down
            && object != e.mem.u32(PLAYER)
            && warp_to_navmesh(e, object, controller, input, mode, can_move, &at)
        {
            return controller;
        }
        if mode == 0 || can_move {
            if object == e.mem.u32(PLAYER) {
                set_controller_flags(e, controller, 0x0800_0000, immobile);
            }
            if controller != 0 && !actor_frame::in_state(e, object, true) {
                controller_step(
                    e, object, controller, delta, input, flags, actor, immobile, can_move, &at,
                );
            } else {
                // `006815c0` at -0x2d8: the matrix is made in place.
                if slot_224(e, object) {
                    // `00931d70`: the looking angle (+0x24), in place.
                    let looking = quiet(e.mem.f32(object.wrapping_add(0x24)));
                    e.call(0x0052_4ac0, &args![at(0x2d8), looking]);
                    turn(e, at(0x2d8), at(0x2e4), input);
                }
                heading_matrix(e, object, at(0x2d8));
                turn(e, at(0x2d8), at(0x2f0), input);
                add_to(e, at(0x30), input);
            }
        } else if actor_frame::in_state(e, object, false) && !immobile {
            heading_matrix(e, object, at(0x314));
            turn(e, at(0x314), at(0x320), input);
            add_to(e, at(0x30), input);
        }
        if mode != 0 {
            init_step(e, at(0x348));
            e.mem.set_f32(at(0x348), quiet(delta));
            copy3(e, at(0x344), object.wrapping_add(0x24));
            copy3(e, at(0x338), input);
            e.mem.set_u32(at(0x32c), flags);
            e.mem.set_u8(at(0x324), 1);
            if can_move {
                set_controller_flags(e, controller, 0x100, true);
                e.call(0x008e_2680, &args![controller, 0u32]);
            } else {
                e.call(0x00c7_0b60, &args![controller, at(0x348), 0u32]);
            }
            heading_matrix(e, object, at(0x36c));
            turn(e, at(0x36c), at(0x378), input);
            add_to(e, at(0x30), input);
        }
        e.call(0x0057_5830, &args![object, at(0x30)]);
        controller
    })
}

/// `009304d0` in place: the step record at `at` (0x25 bytes): the step 0, the default words twice
/// (+4 and +0x10), the speed 0 and the follow byte 1.
fn init_step(e: &mut Engine, at: u32) {
    e.mem.set_u32(at, 0);
    for i in 0..3 {
        let word = e.mem.u32(INPUT_DEFAULTS + 4 * i);
        e.mem.set_u32(at + 4 + 4 * i, word);
        e.mem.set_u32(at + 0x10 + 4 * i, word);
    }
    e.mem.set_u32(at + 0x20, 0);
    e.mem.set_u8(at + 0x24, 1);
}

/// `Move`'s warp: the reference's position plus the turned vector placed on the navmesh
/// (`006d97b0` with the parent cell and the world space); when found, its height from the
/// navmesh or the water for a controller in state 5 (the loaded data's water height refreshed
/// first when it has none), the controller's ground synced (state 5 or 2 flags), the location set
/// (slot 0x2a8) and true. False when no navmesh holds it.
#[allow(clippy::too_many_arguments)]
fn warp_to_navmesh(
    e: &mut Engine,
    object: u32,
    controller: u32,
    input: u32,
    mode: u32,
    can_move: bool,
    at: &dyn Fn(u32) -> u32,
) -> bool {
    copy3(e, at(0x128), at(0x30));
    copy3(e, at(0x134), input);
    heading_matrix(e, object, at(0x158));
    let turned = typed_call!(
        dispatch::FAMILY,
        0x004b_4500,
        dispatch::math::rotate(
            e,
            Ptr::new(at(0x158)),
            Ptr::new(at(0x164)),
            Ptr::new(at(0x134))
        )
    );
    copy3(e, at(0x134), turned.addr());
    add_to(e, at(0x128), at(0x134));
    let world = e.call(0x0057_5d70, &args![object]).u32();
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, object)
    );
    if !e
        .call(0x006d_97b0, &args![at(0x128), cell, world, at(0x170)])
        .bool()
    {
        return false;
    }
    let mut height = e.mem.f32(at(0x128) + 8);
    if controller != 0 && e.call(0x005c_0880, &args![controller]).u32() == 5 {
        let loaded = e.mem.u32(object.wrapping_add(LOADED_DATA));
        if f64::from(e.mem.f32(loaded.wrapping_add(8))) == e.mem.f64(NO_WATER) {
            let location = actor_frame::position_of(e, object);
            let tes = e.mem.u32(TES);
            let water = typed_call!(
                game_update::FAMILY,
                0x0045_cbc0,
                game_update::tes_settings::water_height(
                    e,
                    Ptr::new(tes),
                    Ptr::new(location),
                    Ptr::new(0u32)
                )
            );
            let loaded = e.mem.u32(object.wrapping_add(LOADED_DATA));
            e.mem.set_f32(loaded.wrapping_add(8), quiet(water));
        }
        let water = e.call(0x0057_b0a0, &args![object]).f32();
        if f64::from(water) == e.mem.f64(NO_WATER) {
            let kind = if e.call(0x0087_f390, &args![object]).bool() {
                2
            } else {
                0
            };
            // `0088b0a0`: the controller's +0x520.
            e.mem.set_u32(controller.wrapping_add(0x520), kind);
            height = quiet(e.mem.f32(at(0x170)));
        } else if water < height {
            // Only water below the height (not equal, above or unordered) takes it.
            height = water;
        } else {
            let navmesh = e.mem.f32(at(0x170));
            if height < navmesh && navmesh < water {
                height = navmesh;
            }
        }
    } else if mode == 0 && !can_move {
        height = quiet(e.mem.f32(at(0x170)));
    }
    e.mem.set_f32(at(0x128) + 8, height);
    if controller != 0
        && e.call(0x0062_1ad0, &args![controller]).u32() != 0
        && !controller_flags(e, controller, 0x40000)
        && (controller_flags(e, controller, 0x0200_0000) || controller_flags(e, controller, 1))
    {
        // `006815c0` at -0x180 and -0x1c0: made in place.
        e.call(0x006d_cd70, &args![at(0x1a8), object]);
        e.call(0x006d_9100, &args![at(0x1a8), at(0x180)]);
        typed_call!(
            dispatch::FAMILY,
            0x004a_3e00,
            dispatch::math::havok_vector(e, Ptr::new(at(0x1c0)), Ptr::new(at(0x180)))
        );
        e.call(0x0092_8d00, &args![controller, at(0x1c0)]);
        let value = quiet(e.mem.f32(CONTROLLER_FLOAT));
        e.mem.set_f32(controller.wrapping_add(0x530), value);
        e.call(0x00c6_e820, &args![controller]);
        e.call(0x00c7_0060, &args![controller]);
        let pitch = quiet(e.mem.f32(object.wrapping_add(0x2c)));
        e.call(0x0062_40d0, &args![at(0x1e0)]);
        e.call(
            0x00cb_2450,
            &args![at(0x1e0), controller.wrapping_add(0x4c0), -pitch],
        );
        e.call(0x00c6_e420, &args![controller, at(0x1e0)]);
        e.call(0x004f_f7e0, &args![at(0x1a8)]);
    }
    set_location(e, object, at(0x128));
    if controller != 0 && e.call(0x005c_0880, &args![controller]).u32() == 2 {
        e.call(0x008e_2680, &args![controller, 0u32]);
    }
    true
}

/// `Move`'s controller step: the step record at -0x208 (the step, the angles, the vector, the
/// flags, whether a non-player actor's 3D is in reach of its fade node), the vector re-based on
/// the controller's position when the controller has flag 0x800 and cannot move by itself, the
/// controller's step float for flags 0x2000000/0x4000000, the speed, the step (slot 0xc8, or
/// `00c70b60` for an immobile actor), the reference raised by twice the controller's radius for
/// flag 0x20; without flag 0x800 the reference takes the controller's position (and heading with
/// flag 1), its own location again when far from it, and the ground's height when below it.
#[allow(clippy::too_many_arguments)]
fn controller_step(
    e: &mut Engine,
    object: u32,
    controller: u32,
    delta: f32,
    input: u32,
    flags: u32,
    actor: bool,
    immobile: bool,
    can_move: bool,
    at: &dyn Fn(u32) -> u32,
) {
    let player = e.mem.u32(PLAYER);
    init_step(e, at(0x208));
    e.mem.set_f32(at(0x208), quiet(delta));
    copy3(e, at(0x204), object.wrapping_add(0x24));
    copy3(e, at(0x1f8), input);
    e.mem.set_u32(at(0x1ec), flags);
    e.mem.set_u8(at(0x1e4), 1);
    if object != player && actor {
        let node = actor_frame::reference_3d(e, object);
        let fade = if node == 0 {
            0
        } else {
            e.vcall(node, 0x10, &[]).u32()
        };
        let in_reach = fade == 0 || {
            let reach = quiet(e.mem.f32(FADE_REACH));
            let globals = e.call(0x0052_4c90, &[]).u32();
            e.call(0x00b4_e030, &args![fade, globals, reach]).bool()
        };
        e.mem.set_u8(at(0x1e4), u8::from(in_reach));
    }
    if controller_flags(e, controller, 0x800) && !can_move {
        // `006815c0` at -0x224: made in place.
        heading_matrix(e, object, at(0x248));
        turn(e, at(0x248), at(0x254), input);
        add_to(e, at(0x30), input);
        e.call(0x0081_2b00, &args![controller, at(0x224)]);
        let change = subtract(e, at(0x30), at(0x260), at(0x224));
        copy3(e, input, change);
        let inverse = e.call(0x004b_45b0, &args![at(0x248), at(0x290)]).u32();
        let turned = typed_call!(
            dispatch::FAMILY,
            0x004b_4500,
            dispatch::math::rotate(e, Ptr::new(inverse), Ptr::new(at(0x26c)), Ptr::new(input))
        );
        copy3(e, at(0x1f8), turned.addr());
    }
    if controller_flags(e, controller, 0x0200_0000) || controller_flags(e, controller, 0x0400_0000)
    {
        set_controller_flags(e, controller, 0x20, false);
        // `0084d030`: the frame timer's step (+0xc), in place. `FMUL dword` (`0092ff48`).
        let step = x87_load32(e.mem.u32(FRAME_TIMER + 0xc));
        let setting = e.mem.u32(CONTROLLER_STEP + 4);
        #[allow(clippy::cast_possible_truncation)]
        let value = x87_mul(step, x87_m32(setting)) as f32;
        e.mem.set_f32(controller.wrapping_add(0x558), quiet(value));
    }
    let speed = if actor
        && typed_call!(
            FAMILY,
            0x0088_46e0,
            actor_frame::mover_flags(e, Ptr::new(object))
        ) & 0x3f
            != 0
    {
        e.call(0x008a_0b10, &args![object]).f32()
    } else {
        0.0
    };
    e.mem.set_f32(at(0x1e8), speed);
    if !immobile || (object != player && slot_38c(e, object)) {
        e.vcall(controller, 0xc8, &args![at(0x208)]);
    } else {
        e.call(
            0x00c7_0b60,
            &args![controller, at(0x208), u8::from(object == player)],
        );
    }
    if controller_flags(e, controller, 0x20) {
        // `006815c0` at -0x2a0: made in place.
        e.call(0x0081_2b00, &args![controller, at(0x2a0)]);
        let radius = e.call(0x00c6_e280, &args![controller]).f32();
        let scaled = e.call(0x0045_87d0, &args![radius]).f64();
        // `FADD ST0,ST0` (`00930035`) stored, then `FADD dword` (`00930043`).
        #[allow(clippy::cast_possible_truncation)]
        let doubled = x87_add(scaled, scaled) as f32;
        let z = e.mem.f32(at(0x2a0) + 8);
        #[allow(clippy::cast_possible_truncation)]
        let raised = x87_add(x87_load32(z.to_bits()), x87_m32(doubled.to_bits())) as f32;
        e.mem.set_f32(at(0x2a0) + 8, raised);
        set_location(e, object, at(0x2a0));
    }
    // The flag 0x800 read again (`00930069`): the step and the location set may change it.
    if !controller_flags(e, controller, 0x800) {
        e.call(0x0081_2b00, &args![controller, at(0x30)]);
        if controller_flags(e, controller, 1) && !immobile {
            let angle = quiet(e.mem.f32(at(0x204) + 8));
            e.vcall(object, 0x2c4, &args![angle]);
        }
        let location = actor_frame::position_of(e, object);
        let difference = subtract(e, at(0x30), at(0x2b0), location);
        let distance = f64::from(length_squared(e, difference));
        if distance > e.mem.f64(RESYNC_DISTANCE) {
            let location = actor_frame::position_of(e, object);
            copy3(e, at(0x30), location);
            set_location(e, object, at(0x30));
        }
        e.mem.set_f32(at(0x2b4), 0.0);
        let tes = e.mem.u32(TES);
        // `005f36f0`: `TES`'s +0x34, in place.
        if e.mem.u32(tes.wrapping_add(0x34)) == 0 {
            e.call(0x0045_72e0, &args![tes, at(0x30), at(0x2b4)]);
            let height = e.mem.f32(at(0x2b4));
            // `FSUB dword`, `FCOMP qword` (`0093015b`).
            if x87_sub(
                x87_load32(height.to_bits()),
                x87_m32(e.mem.u32(at(0x30) + 8)),
            ) > e.mem.f64(GROUND_MARGIN)
            {
                e.mem.set_f32(at(0x30) + 8, height);
                set_location(e, object, at(0x30));
            }
        }
    }
    if actor {
        e.call(0x008b_8f90, &args![object]);
    }
}

// ---- The controller's flags and setters ----------------------------------------------------

// Typed from 009304a0
/// The frame's period index (the global word at `011a2fe0`).
pub fn period_index(e: &mut Engine) -> u32 {
    e.mem.u32(PERIOD_INDEX)
}

// Typed from 009304b0
/// Whether flag 0x20 is set in the flag set at `this` (its word at +4).
pub fn flag_20(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(4)) & 0x20 != 0
}

// Typed from 009304d0
/// The step record at `this` made (0x25 bytes: the step 0, the three default words at +4 and
/// +0x10, 0 at +0x20, 1 at +0x24); returns `this`.
pub fn init_step_record(e: &mut Engine, this: Ptr) -> u32 {
    init_step(e, this.addr());
    this.addr()
}

// Typed from 00930540
/// The controller's flag 0x100 set (`value` not 0) or cleared.
pub fn set_flag_100(e: &mut Engine, this: Ptr, value: u8) {
    set_controller_flags(e, this.addr(), 0x100, value != 0);
}

// Typed from 00930570
/// Whether the controller has flag 0x40000.
pub fn flag_40000(e: &mut Engine, this: Ptr) -> bool {
    controller_flags(e, this.addr(), 0x40000)
}

// Typed from 009305a0
/// Whether the controller has flag 0x2000000.
pub fn flag_2000000(e: &mut Engine, this: Ptr) -> bool {
    controller_flags(e, this.addr(), 0x0200_0000)
}

// Typed from 009305d0
/// Whether the controller has flag 0x4000000.
pub fn flag_4000000(e: &mut Engine, this: Ptr) -> bool {
    controller_flags(e, this.addr(), 0x0400_0000)
}

// Typed from 00930600
/// The controller's float at +0x558 set (quieted).
pub fn set_float_558(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_f32(this.addr().wrapping_add(0x558), quiet(value));
}

// Typed from 00930620
/// The controller's float at +0x530 set from the global float at `011b014c` (quieted).
pub fn copy_float_530(e: &mut Engine, this: Ptr) {
    let value = quiet(e.mem.f32(CONTROLLER_FLOAT));
    e.mem.set_f32(this.addr().wrapping_add(0x530), value);
}

// Typed from 009306b0
/// Whether the controller's state (`005c0880`) is 5.
pub fn state_is_5(e: &mut Engine, this: Ptr) -> bool {
    e.call(0x005c_0880, &args![this]).u32() == 5
}

// Typed from 00930c50
/// Whether the word at +0x18 is set.
pub fn word_18_set(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x18)) != 0
}

// Typed from 009314d0
/// The float at +0xac set (quieted).
pub fn set_float_ac(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_f32(this.addr().wrapping_add(0xac), quiet(value));
}

// Typed from 009314f0
/// The byte at +0x97 set.
pub fn set_byte_97(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x97), value);
}

// Typed from 00931510
/// The byte at +0x96 set.
pub fn set_byte_96(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x96), value);
}

// Typed from 00931530
/// The controller's flag 0x400000 set (`value` not 0) or cleared.
pub fn set_flag_400000(e: &mut Engine, this: Ptr, value: u8) {
    set_controller_flags(e, this.addr(), 0x0040_0000, value != 0);
}

// Typed from 00931560
/// The controller's float at +0x55c set (quieted).
pub fn set_float_55c(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_f32(this.addr().wrapping_add(0x55c), quiet(value));
}

// Typed from 00931580
/// The word at +0x434 (`00559450` in place).
pub fn word_at_434(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x434))
}

// Typed from 009315a0
/// The byte at +0x241 set.
pub fn set_byte_241(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x241), value);
}

// ---- The controller, the process level, the dialogue --------------------------------------

// Typed from 009306d0
/// `MobileObject::GetCharController` (Xbox PDB): the process's slot 0x28c (its word at +0x138,
/// [`actor_frame::process_char_controller`], as a typed call when the slot holds it), 0 without
/// a process.
pub fn char_controller(e: &mut Engine, this: Ptr) -> u32 {
    match process_of(e, this.addr()) {
        0 => 0,
        process if slot_target(e, process, 0x28c) == PROCESS_CHAR_CONTROLLER => typed_call!(
            FAMILY,
            0x008d_8480,
            actor_frame::process_char_controller(e, Ptr::new(process))
        ),
        process => e.vcall(process, 0x28c, &[]).u32(),
    }
}

// Typed from 00931850
/// `MobileObject::GetCurrentProcessType` (Xbox PDB): the process's level (`0045cd60`, its word
/// at +0x28, in place), -1 without a process.
pub fn current_process_type(e: &mut Engine, this: Ptr) -> i32 {
    match process_of(e, this.addr()) {
        0 => -1,
        process => e.mem.i32(process.wrapping_add(0x28)),
    }
}

// Typed from 00933840
/// `MobileObject::IsInDialoguewithPlayer` (Xbox PDB): the interface's dialogue test (`007050d0`,
/// the interface family's), then the process's slot 0x2d8; false without a process.
pub fn in_dialogue_with_player(e: &mut Engine, this: Ptr) -> bool {
    let in_dialogue = typed_call!(
        interface::FAMILY,
        0x0070_50d0,
        interface::interface_cpp::interface_in_dialog(e)
    );
    if in_dialogue == 0 {
        return false;
    }
    match process_of(e, this.addr()) {
        0 => false,
        process => e.vcall(process, 0x2d8, &[]).bool(),
    }
}
