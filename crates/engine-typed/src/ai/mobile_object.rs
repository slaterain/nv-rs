//! `MobileObject` (its Xbox PDB source unit): `MobileObject::Move` (`0092f260`, which
//! `Actor::Move` calls for every actor that moves, and the projectiles for themselves), the
//! character controller's small flag tests and setters it and the movement step use, the
//! controller and process level getters, the dialogue test, and the unit's one-store setters;
//! and the rest of the unit up to `00933890` (batch ai-047's first half): the constructor and
//! destructors, `CleanUpOtherMobileObjects`, `SetDelete`, the controller's scale, world, display,
//! velocity, size, chase bip and state, the parent cell, the process level changes
//! (`ReplaceWithHighProcess`, `ChangeProcessLevel`, the level set and the process's deletion), the
//! heading and looking steps, the save and load (`SaveGame`, `LoadGame`, `InitLoadGame`,
//! `FinishInitLoadGame` and the form buffer's save and last steps), the sounds, `Load3D`,
//! `IsinDialogue` and the dialogue change.
//!
//! Left translated in the unit: the three a fix of the `fixes` preset registers over
//! (`crates/engine-core/data/overridable.tsv`: `LoadGame` for a form buffer `00932a00`, its
//! `InitLoadGame` `00932b70`, `GetDesiredProcessLevel` `009334b0`), which no family on by default
//! may hold and which the typed code calls by address; and `MobileObject::InitHavok`
//! (`00930c70`), which holds two of JIP LN's seams (`00931384`, `009313ec`).
//!
//! **Native.** The callees other families type are typed calls (the points' sum, difference and
//! length, the matrix rotation and the Havok vector; the parent cell; the interface's dialogue
//! test; the process lock, the 3D, the position and the small reference words; `operator new`
//! and `__RTDynamicCast`, `operator delete`; the process lists' array; the form's and the form
//! buffer's save and load words; the controller's velocity; the bound extra data; the float
//! settings, the temporary form test, the data handler's clearing byte, the cell's Havok world and
//! load test, the save's loading bit, the angles, the talking actor and say-to extra data, the
//! audio manager and the sound handles; the reference's package start location and 3D load; the
//! current package and its type); the actor's slots are answered in place or as typed calls when
//! they hold their known bodies (the character test, the reference kind test, the 3D, the
//! location, the state and knocked tests, the immobile base, the heading, the location set, the
//! actor value), and called through the vtable everywhere else; the one-instruction callees of
//! `Move` are done in place (the controller's flag word at +0x410's +4 and its setters, the angles
//! at +0x24, the position at +0x30, a setting's value at +4, the world translate at +0x8c, the zero
//! vector, the timer rate, the frame timer's step). The stack frames and every store into them are
//! the exe's: the callees read those locals.
//!
//! **Threads and floats.** These run on main and on the AI threads. The step over the timer rate,
//! the controller's step setting times the frame timer's step and the raise of a point by twice
//! the controller's scaled radius are the exe's x87 steps (`engine_core::x87`, at the running
//! thread's precision); the controller's scale (a product of two floats stored as a float), the
//! heading and looking steps (a sum stored as a float) and the hours less 0.5 stored as a float
//! are one double operation rounded once, the exe's result at either precision for the
//! float-valued operands they get; everything else is moved, compared or quieted.

use super::{
    actor_core, actor_core_values, actor_frame, actor_magic, actor_p3, actor_p6, actor_p7,
    actor_step, mobile_object_dialogue, movement, process_lists, FAMILY,
};
use crate::{
    ai_queries, animation, cell_refs, crt, dispatch, draw, draw_f, extra_data, forms, game_update,
    interface, pathing, process, save, scene, slot_target,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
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
                typed_call!(
                    FAMILY,
                    0x008e_2680,
                    actor_p7::set_word_3f0(e, Ptr::new(controller), 0u32)
                );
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
            let kind = if typed_call!(
                FAMILY,
                0x0087_f390,
                actor_core_values::base_flag_20(e, Ptr::new(object))
            ) {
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
        typed_call!(
            FAMILY,
            0x008e_2680,
            actor_p7::set_word_3f0(e, Ptr::new(controller), 0u32)
        );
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
        typed_call!(
            FAMILY,
            0x008a_0b10,
            actor_p3::actor_get_current_speed(e, Ptr::new(object))
        )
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
        typed_call!(
            FAMILY,
            0x008b_8f90,
            actor_p6::controller_contacts(e, Ptr::new(object))
        );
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

// ---- Construction, destruction and the other mobile objects --------------------------------

/// `MobileObject`'s two vtables (the second at +0x18).
const MOBILE_OBJECT_VTABLE: u32 = 0x0108_a49c;
const MOBILE_OBJECT_VTABLE_18: u32 = 0x0108_a490;
/// `ProcessLists` (the global object), the lock around the process changes and the data handler
/// (the global word).
const PROCESS_LISTS: u32 = 0x011e_0e80;
const PROCESS_LOCK: u32 = 0x011f_11a0;
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// `TESSaveLoadGame` and `BGSSaveLoadGame` (the global words), the calendar and the double 0.5.
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const BGS_SAVE_LOAD_GAME: u32 = 0x011d_df38;
const CALENDAR: u32 = 0x011d_e7b8;
const HALF: u32 = 0x0101_1588;
/// The type descriptors `__RTDynamicCast` gets.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_MOBILE_OBJECT: u32 = 0x0118_4920;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_MAGIC_PROJECTILE: u32 = 0x011a_0e88;
const TYPE_MAGIC_CASTER: u32 = 0x011a_1224;
const TYPE_TES_MAGIC_CASTER_FORM: u32 = 0x0118_a690;
/// The settings `00930640` scales the controller by (`00403e20` answers their value's address).
const CONTROLLER_SCALE_SETTING: u32 = 0x011d_0274;
const CONTROLLER_STATE_5_SETTING: u32 = 0x011d_13a4;
/// The float `009308f0` gives the reference's slot 0x2e0.
const CHASE_AMOUNT: u32 = 0x0101_e2bc;
/// The process classes' sizes and constructors, by level (high, middle high, middle low, low).
const PROCESS_SIZES: [u32; 4] = [0x46c, 0x25c, 0xc8, 0xb4];
const PROCESS_CONSTRUCTORS: [u32; 4] = [0x008d_7510, 0x0091_3fe0, 0x0092_c950, 0x0090_6dc0];
/// The reference's slots that move it to a level (0 to 3).
const LEVEL_SLOTS: [u32; 4] = [0x240, 0x24c, 0x248, 0x244];

fn at(base: u32, offset: u32) -> u32 {
    base.wrapping_add(offset)
}

fn lock_processes(e: &mut Engine) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, Ptr::new(PROCESS_LOCK), 0)
    );
}

fn unlock_processes(e: &mut Engine) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, Ptr::new(PROCESS_LOCK))
    );
}

/// The process's level (`0045cd60`).
fn level_of(e: &mut Engine, process: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process))
}

/// An actor's process (`008d8520`).
fn process_word(e: &mut Engine, object: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, object))
}

/// The reference taken out of the process lists' level `level` (`0096d470`).
fn leave_level(e: &mut Engine, object: u32, level: u32) {
    e.call(0x0096_d470, &args![PROCESS_LISTS, object, level]);
}

/// `__RTDynamicCast(object, 0, source, target, 0)`.
fn runtime_cast(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, object, 0, source, target, 0)
    )
}

/// A new process of `level`'s class (null when the allocation, `operator new`, fails).
fn new_process(e: &mut Engine, level: usize) -> u32 {
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, PROCESS_SIZES[level])
    );
    if block.is_null() {
        0
    } else {
        e.call(PROCESS_CONSTRUCTORS[level], &args![block]).u32()
    }
}

/// The reference's 3D (`0043fcd0`, the function, not the slot).
fn loaded_3d(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, Ptr::new(object))
    )
    .addr()
}

/// The reference's parent cell (`008d6f30`).
fn parent_cell(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, object)
    )
}

/// Whether `TES` lets the cell hold a process of `level` (`004511e0`).
fn cell_allows(e: &mut Engine, cell: u32, level: u8) -> bool {
    let tes = e.mem.u32(TES);
    typed_call!(
        cell_refs::FAMILY,
        0x0045_11e0,
        cell_refs::attach::is_cell_loaded(e, tes, cell, level)
    )
}

/// A float setting's value (`00403e20`).
fn setting_value(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    )
}

/// The cell's Havok world (`004543c0`).
fn havok_world(e: &mut Engine, cell: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0045_43c0,
        game_update::cell_frame::cell_havok_world(e, cell)
    )
}

/// Whether the save loads (`0042ce10`, bit 1 of the save and load game's word +0x244).
fn save_loading(e: &mut Engine, save_load: u32) -> bool {
    typed_call!(
        extra_data::FAMILY,
        0x0042_ce10,
        extra_data::classes::flag_2_of_244(e, save_load)
    )
}

/// The sound handle at `source` copied to `at` (`00418900`).
fn copy_sound(e: &mut Engine, at: u32, source: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_8900,
        extra_data::access::sound_handle_copy(e, at, source)
    );
}

/// Under the process lock: the reference out of its level's list, its process deleted (its slot
/// 0 with 1), the lock given back, the word cleared.
fn delete_process_locked(e: &mut Engine, object: u32) {
    lock_processes(e);
    let process = process_of(e, object);
    let level = level_of(e, process);
    leave_level(e, object, level);
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0, &args![1u32]);
    }
    unlock_processes(e);
    e.mem.set_u32(at(object, PROCESS), 0);
}

// Typed from 0092eb50
/// `MobileObject::MobileObject` (Xbox PDB): the reference's constructor (`0055a2f0`), the two
/// vtables, then no talking activator, process or dialogue item target; speaking, the sound and
/// voice files done and the emotion used; the sound callback unset (0xff) and the rest cleared.
pub fn constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let object = this.addr();
    e.call(0x0055_a2f0, &args![object]);
    e.mem.set_u32(object, MOBILE_OBJECT_VTABLE);
    e.mem.set_u32(at(object, 0x18), MOBILE_OBJECT_VTABLE_18);
    e.mem.set_u32(at(object, 0x6c), 0);
    e.mem.set_u32(at(object, PROCESS), 0);
    e.mem.set_u32(at(object, 0x70), 0);
    for (offset, value) in [
        (0x7c, 1u8),
        (0x7d, 0),
        (0x7e, 0),
        (0x84, 0xff),
        (0x85, 0),
        (0x7f, 1),
        (0x80, 1),
        (0x86, 1),
        (0x81, 0),
        (0x82, 0),
        (0x87, 0),
    ] {
        e.mem.set_u8(at(object, offset), value);
    }
    e.mem.set_f32(at(object, 0x78), 0.0);
    e.mem.set_u8(at(object, 0x83), 0);
    this
}

// Typed from 0092ec10
/// `MobileObject`'s scalar deleting destructor: [`destructor`], then `this` freed (`00401030`)
/// when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0092_ec40, destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this.cast())
        );
    }
    this
}

// Typed from 0092ec40
/// `MobileObject::~MobileObject` (Xbox PDB): the two vtables; under the process lock a reference
/// not being deleted (`004077c0`) leaves the process lists (`0096f400`), its cell's movers unless
/// the data handler is closing (`004226e0`, `00576760`) and, with a process, its level's list
/// (`0096d470`); the process is deleted (its slot 0 with 1, the word kept); a talking activator's
/// word +0x40 cleared; then the reference's destructor (`0055a430`). The SEH frame is not
/// modelled.
pub fn destructor(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, MOBILE_OBJECT_VTABLE);
    e.mem.set_u32(at(object, 0x18), MOBILE_OBJECT_VTABLE_18);
    lock_processes(e);
    if !typed_call!(
        game_update::FAMILY,
        0x0040_77c0,
        game_update::changes::form_temporary(e, object)
    ) {
        e.call(0x0096_f400, &args![PROCESS_LISTS, object]);
        let handler = e.mem.u32(DATA_HANDLER);
        if typed_call!(
            extra_data::FAMILY,
            0x0042_26e0,
            extra_data::followers::clearing_data(e, handler)
        ) == 0
        {
            e.call(0x0057_6760, &args![object]);
        }
        let process = process_of(e, object);
        if process != 0 {
            let level = level_of(e, process);
            leave_level(e, object, level);
        }
    }
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0, &args![1u32]);
    }
    unlock_processes(e);
    if e.mem.u8(at(object, 0x81)) != 0 {
        e.mem.set_u32(at(object, 0x40), 0);
    }
    e.call(0x0055_a430, &args![object]);
}

/// The actor's process's target (its slot 0x3d0) cleared (slot 0x3d4 with 0) when it is `this`'s
/// (`this`'s slot 0x19c); the process read again for the clear.
fn clear_matching_target(e: &mut Engine, actor: u32, this: u32) {
    let process = process_word(e, actor);
    let target = e.vcall(process, 0x3d0, &[]).u32();
    let own = e.vcall(this, 0x19c, &[]).u32();
    if target == own {
        let process = process_word(e, actor);
        e.vcall(process, 0x3d4, &args![0u32]);
    }
}

/// `other` as a magic projectile, told `this`'s reference (slot 0x198) is gone (its slot 0x314).
fn notify_projectile(e: &mut Engine, other: u32, this: u32) {
    let projectile = runtime_cast(e, other, TYPE_MOBILE_OBJECT, TYPE_MAGIC_PROJECTILE);
    if projectile != 0 {
        let reference = e.vcall(this, 0x198, &[]).u32();
        e.vcall(projectile, 0x314, &args![reference]);
    }
}

/// The actor's magic told `this`'s reference (slot 0x198) is gone (`008c4f10`).
fn notify_actor(e: &mut Engine, actor: u32, this: u32) {
    let reference = e.vcall(this, 0x198, &[]).u32();
    typed_call!(
        FAMILY,
        0x008c_4f10,
        actor_magic::target_list_slot_38(e, Ptr::new(actor), reference)
    );
}

// Typed from 0092ed60
/// `MobileObject::CleanUpOtherMobileObjects` (Xbox PDB): every other mobile object of the high
/// level (the process lists' array, `00717e50`, from 0 to its level 0 tail): an actor's process
/// forgets `this` (its slot 0x664), with `notify` its magic is told, and its target is cleared when
/// it is `this`; a projectile (slot 0x224, `009c4c80`) or an explosion (slot 0x220, `009b28a0`)
/// lets go of it; anything else, with `notify`, is told as a magic projectile. Then the levels from
/// 1 on: an actor as above, anything else as a magic projectile. Last the player, as an actor,
/// whose dialogue target ([`word_at_d2c`]) is closed (`00524d70`) when it is `this`.
pub fn clean_up_other_mobile_objects(e: &mut Engine, this: Ptr, notify: u8) {
    let object = this.addr();
    let lists = e.call(0x0071_7e50, &args![PROCESS_LISTS]).u32();
    let array = Ptr::new(lists);
    let mut index = 0;
    while index
        < typed_call!(
            process::FAMILY,
            0x005b_e5c0,
            process::array::level_tail(e, array, 0)
        )
    {
        let other = typed_call!(
            dispatch::FAMILY,
            0x0096_8670,
            dispatch::refs::array_item(e, array, index)
        );
        if other != object {
            if e.vcall(other, 0x100, &[]).bool() {
                let process = process_word(e, other);
                e.vcall(process, 0x664, &args![object]);
                if notify != 0 {
                    notify_actor(e, other, object);
                }
                clear_matching_target(e, other, object);
            } else if e.vcall(other, 0x224, &[]).bool() {
                e.call(0x009c_4c80, &args![other, object]);
            } else if e.vcall(other, 0x220, &[]).bool() {
                e.call(0x009b_28a0, &args![other, object]);
            } else if notify != 0 {
                notify_projectile(e, other, object);
            }
        }
        index += 1;
    }
    let mut index = typed_call!(
        process::FAMILY,
        0x005d_e0f0,
        process::array::level_head(e, array, 1)
    );
    while index
        < typed_call!(
            process::FAMILY,
            0x005b_e5c0,
            process::array::level_tail(e, array, 1)
        )
    {
        let other = typed_call!(
            dispatch::FAMILY,
            0x0096_8670,
            dispatch::refs::array_item(e, array, index)
        );
        if other != object {
            let actor = runtime_cast(e, other, TYPE_MOBILE_OBJECT, TYPE_ACTOR);
            if actor != 0 {
                if notify != 0 {
                    notify_actor(e, actor, object);
                }
                clear_matching_target(e, actor, object);
            } else if notify != 0 {
                notify_projectile(e, other, object);
            }
        }
        index += 1;
    }
    if e.mem.u32(PLAYER) == 0 {
        return;
    }
    let player = e.mem.u32(PLAYER);
    if process_word(e, player) != 0 {
        let player = e.mem.u32(PLAYER);
        let process = process_word(e, player);
        e.vcall(process, 0x664, &args![object]);
    }
    if notify != 0 {
        let reference = e.vcall(object, 0x198, &[]).u32();
        let player = e.mem.u32(PLAYER);
        typed_call!(
            FAMILY,
            0x008c_4f10,
            actor_magic::target_list_slot_38(e, Ptr::new(player), reference)
        );
    }
    let player = e.mem.u32(PLAYER);
    if process_word(e, player) != 0 {
        let player = e.mem.u32(PLAYER);
        let process = process_word(e, player);
        let target = e.vcall(process, 0x3d0, &[]).u32();
        let own = e.vcall(object, 0x19c, &[]).u32();
        if target == own {
            let player = e.mem.u32(PLAYER);
            let process = process_word(e, player);
            e.vcall(process, 0x3d4, &args![0u32]);
        }
    }
    let player = e.mem.u32(PLAYER);
    if player != 0 && typed_call!(FAMILY, 0x0092_f140, word_at_d2c(e, Ptr::new(player))) == object {
        e.call(0x0052_4d70, &args![player]);
    }
}

// Typed from 0092f140
/// The word at +0xd2c (the player's dialogue target).
pub fn word_at_d2c(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(at(this.addr(), 0xd2c))
}

// Typed from 0092f160
/// `MobileObject::IsTalking` (Xbox PDB): the process's slot 0x4b8 with `this` (no process test).
pub fn is_talking(e: &mut Engine, this: Ptr) -> u8 {
    let process = process_of(e, this.addr());
    e.vcall(process, 0x4b8, &args![this]).u8()
}

// Typed from 0092f190
/// The process's slot 0x28, with a process.
pub fn process_slot_28(e: &mut Engine, this: Ptr) {
    let process = process_of(e, this.addr());
    if process != 0 {
        e.vcall(process, 0x28, &[]);
    }
}

// Typed from 0092f1c0
/// The reference's slot 0x140 and the process's slot 0x10 with `this`; then a reference with its
/// flag test (`00574900`) that is not in dialogue ([`is_in_dialogue`]) has its extra data's next
/// step run (`005e3fa0`, `005d43c0`, `0042e130`), leaves the high level's list and goes on the
/// temporary change list ([`process_lists::add_to_temp_change_list`]). Its stack word is unused.
pub fn drop_to_temp_change_list(e: &mut Engine, this: Ptr, _unused: u32) {
    let object = this.addr();
    e.vcall(object, 0x140, &[]);
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0x10, &args![object]);
    }
    if e.call(0x0057_4900, &args![object]).bool()
        && !typed_call!(FAMILY, 0x0093_36c0, is_in_dialogue(e, this))
    {
        let value = e.call(0x005e_3fa0, &args![object]).u32();
        if value != 0 {
            let next = e.call(0x005d_43c0, &args![value]).u32();
            typed_call!(
                extra_data::FAMILY,
                0x0042_e130,
                extra_data::more_setters::remove_talking_actor(e, next)
            );
        }
        leave_level(e, object, 0);
        typed_call!(
            FAMILY,
            0x0096_e870,
            process_lists::add_to_temp_change_list(e, Ptr::new(PROCESS_LISTS), object)
        );
    }
}

// ---- The character controller -------------------------------------------------------------

// Typed from 00930640
/// The controller's scale (`00c6d4b0`): the reference's scale (`00567400`) times a setting's float,
/// times a second one's in the controller's state 5 ([`state_is_5`]); each product of two floats
/// stored as a float, which a double product rounded once is at either precision. Answers the
/// controller (0 without one: nothing set).
pub fn scale_controller(e: &mut Engine, this: Ptr) -> u32 {
    let controller = typed_call!(FAMILY, 0x0093_06d0, char_controller(e, this));
    if controller != 0 {
        let setting = setting_value(e, CONTROLLER_SCALE_SETTING);
        let scale = e.call(0x0056_7400, &args![this]).f32();
        #[allow(clippy::cast_possible_truncation)]
        let mut value = (f64::from(scale) * f64::from(e.mem.f32(setting))) as f32;
        if typed_call!(FAMILY, 0x0093_06b0, state_is_5(e, Ptr::new(controller))) {
            let setting = setting_value(e, CONTROLLER_STATE_5_SETTING);
            #[allow(clippy::cast_possible_truncation)]
            {
                value = (f64::from(value) * f64::from(e.mem.f32(setting))) as f32;
            }
        }
        e.call(0x00c6_d4b0, &args![controller, value]);
    }
    controller
}

// Typed from 00930700
/// The parent cell set to `cell` (`00575bb0`) when it changes; then, in a cell, without the flag
/// test (`00574900`) and with a controller, the controller takes the water height (`0057b0a0`,
/// `0057b1d0`); a swimmer (`0087f390`) whose controller is in state 5 (`005c0880`) with no water has
/// its loaded data's +8 set to the height `TES` gives its location (`0045cbc0`, quieted).
pub fn set_parent_cell(e: &mut Engine, this: Ptr, cell: Ptr) {
    let object = this.addr();
    if parent_cell(e, object) == cell.addr() {
        return;
    }
    e.call(0x0057_5bb0, &args![object, cell]);
    if cell.is_null() || e.call(0x0057_4900, &args![object]).bool() {
        return;
    }
    let controller = typed_call!(FAMILY, 0x0093_06d0, char_controller(e, this));
    if controller == 0 {
        return;
    }
    let height = e.call(0x0057_b0a0, &args![object]).f32();
    e.call(0x0057_b1d0, &args![controller, height]);
    if typed_call!(
        FAMILY,
        0x0087_f390,
        actor_core_values::base_flag_20(e, Ptr::new(object))
    ) && e.call(0x005c_0880, &args![controller]).u32() == 5
        && f64::from(e.call(0x0057_b0a0, &args![object]).f32()) == e.mem.f64(NO_WATER)
    {
        let loaded = e.mem.u32(at(object, LOADED_DATA));
        if loaded != 0 {
            let location = e.vcall(object, 0x1f4, &[]).u32();
            let tes = e.mem.u32(TES);
            let height = e.call(0x0045_cbc0, &args![tes, location, 0u32]).f32();
            e.mem.set_f32(at(loaded, 8), quiet(height));
        }
    }
}

// Typed from 009307d0
/// The controller's display geometry removed (`00c6ffc0`) and its world cleared (`00c70c90` with
/// 0); whether there was a controller.
pub fn remove_controller_display(e: &mut Engine, this: Ptr) -> bool {
    let controller = typed_call!(FAMILY, 0x0093_06d0, char_controller(e, this));
    if controller == 0 {
        return false;
    }
    e.call(0x00c6_ffc0, &args![controller]);
    e.call(0x00c7_0c90, &args![controller, 0u32]);
    true
}

// Typed from 00930810
/// The reference's slot 0x2a0 (the controller removed), then the process's slot 0x290 with a null
/// pointer made in the argument word (`00633c90`); answers the slot's byte.
pub fn remove_controller(e: &mut Engine, this: Ptr) -> u8 {
    let object = this.addr();
    let removed = e.vcall(object, 0x2a0, &[]).u8();
    let process = process_of(e, object);
    if process != 0 {
        e.with_stack(4, |e, slot| {
            typed_call!(
                animation::FAMILY,
                0x0063_3c90,
                animation::queued::pointer_init(e, slot, Ptr::NULL)
            );
            let value = e.mem.u32(slot.addr());
            e.vcall(process, 0x290, &args![value]);
        });
    }
    removed
}

// Typed from 00930870
/// A high process lets its Havok go (`008e56b0`); answers the reference's slot 0x2a0's byte, with
/// bit 0 set when there is a 3D and its bodies are removed (`00c69ee0` with 1, 0).
pub fn release_havok(e: &mut Engine, this: Ptr) -> u8 {
    let object = this.addr();
    let process = process_of(e, object);
    if process != 0 && level_of(e, process) == 0 {
        let process = process_of(e, object);
        e.call(0x008e_56b0, &args![process]);
    }
    let mut result = e.vcall(object, 0x2a0, &[]).u8();
    let node = loaded_3d(e, object);
    if node != 0 {
        e.call(0x00c6_9ee0, &args![node, 1u32, 0u32]);
        result |= 1;
    }
    result
}

// Typed from 009308f0
/// The controller kept with the reference's cell. In a new world: its world unset (`0088b0a0`),
/// the cell's water height (`005471e0`, quieted; 0 without a cell) given (`0057b1d0`), the world
/// set (`00c70c90`, not for an actor whose word +0x108 is 2), its position set (`005620e0`), and a
/// high-process actor that is not the player, has a base form (`004181e0`) and is no turret has
/// its process's Havok set up (`008e4e50`). The controller's object set to the 3D (`00c6d7a0`)
/// when it differs; the 3D's bodies removed from an old world (`00c69ee0`); with a world, added
/// to the new one (its slot 0xd0 with the controller's filter, `0070c440` and `004a3a20`, the
/// world locked around it, `00c66300` and `00c6b540`, while it is not [`word_18_set`]) or kept in
/// the same one (`00c69f50`). An actor's ragdoll (+0xac, `0087ea20`) is reset (`00c7d810`) unless
/// its slot 0x22c answers, and held for a turret (`00c7c150`); a reference with a movement mode
/// whose process's slot 0x2b4 accepts its weapon chases its bip (slot 0x2e0 with `0101e2bc`'s
/// float, [`set_chase_bip`], the controller's flag 0x8000000). Its stack word is unused.
pub fn sync_controller_world(e: &mut Engine, this: Ptr, _unused: u32) {
    let object = this.addr();
    let controller = typed_call!(FAMILY, 0x0093_06d0, char_controller(e, this));
    if controller == 0 {
        return;
    }
    e.with_stack(0x50, |e, stack| {
        let local = |offset: u32| stack.addr() + 0x50 - offset;
        let actor = e.vcall(object, 0x100, &[]).bool();
        let special = actor
            && typed_call!(
                dispatch::FAMILY,
                0x004f_8960,
                dispatch::refs::word_108(e, this)
            ) == 2;
        let cell = parent_cell(e, object);
        let world = if cell == 0 { 0 } else { havok_world(e, cell) };
        let old_world = e.call(0x0062_1ad0, &args![controller]).u32();
        if world != old_world {
            e.call(0x0088_b0a0, &args![controller, 0u32]);
            let height = if cell == 0 {
                0.0
            } else {
                quiet(e.call(0x0054_71e0, &args![cell]).f32())
            };
            e.call(0x0057_b1d0, &args![controller, height]);
            if !special {
                e.call(0x00c7_0c90, &args![controller, world]);
            }
            let position = typed_call!(
                dispatch::FAMILY,
                0x0043_6aa0,
                dispatch::refs::position(e, this)
            );
            e.call(0x0056_20e0, &args![controller, position]);
            let process = process_of(e, object);
            if level_of(e, process) == 0
                && object != e.mem.u32(PLAYER)
                && actor
                && typed_call!(
                    extra_data::FAMILY,
                    0x0041_81e0,
                    extra_data::access::save_form(e, object)
                ) != 0
                && typed_call!(FAMILY, 0x0087_eeb0, movement::turret_behavior(e, this)) == 0
            {
                let process = process_of(e, object);
                e.call(0x008e_4e50, &args![process, object]);
            }
        }
        let held = e.call(0x0081_0660, &args![controller]).u32();
        let node = loaded_3d(e, object);
        if held != node {
            e.call(0x00c6_d7a0, &args![controller, node]);
        }
        let changed = old_world != world;
        if changed && old_world != 0 {
            e.call(0x00c6_9ee0, &args![node, 1u32, 0u32]);
        }
        if world == 0 {
            return;
        }
        if changed {
            e.call(0x0070_c440, &args![controller, local(0x34)]);
            let filter = e.call(0x004a_3a20, &args![local(0x34)]).u32();
            let active = typed_call!(FAMILY, 0x0093_0c50, word_18_set(e, Ptr::new(world)));
            if !active {
                e.call(0x00c6_6300, &args![world]);
            }
            e.vcall(world, 0xd0, &args![node, 1u32, 0u32, filter, 0u32]);
            if !active {
                e.call(0x00c6_b540, &args![world, 0u32]);
            }
        } else {
            e.call(0x00c6_9f50, &args![node, 1u32, 0u32]);
        }
        if actor {
            let ragdoll = e.mem.u32(at(object, 0xac));
            if ragdoll != 0
                && (typed_call!(
                    FAMILY,
                    0x0087_ea20,
                    actor_core::controller_init_flag(e, Ptr::new(ragdoll))
                ) != 0)
            {
                if !e.vcall(object, 0x22c, &args![0u32]).bool() {
                    let ragdoll = e.mem.u32(at(object, 0xac));
                    e.call(0x00c7_d810, &args![ragdoll]);
                }
                if typed_call!(FAMILY, 0x0087_eeb0, movement::turret_behavior(e, this)) != 0 {
                    let ragdoll = e.mem.u32(at(object, 0xac));
                    e.call(0x00c7_c150, &args![ragdoll, 1u32]);
                }
            }
        }
        if e.vcall(object, 0x214, &[]).u32() != 0 && process_word(e, object) != 0 {
            let first = process_word(e, object);
            let second = process_word(e, object);
            let third = process_word(e, object);
            let source = e.vcall(first, 0x4d4, &[]).u32();
            let lookup = e.call(0x0050_94b0, &args![source]).u32();
            let selected = e.vcall(second, 0x4c8, &[]).u32();
            if e.vcall(third, 0x2b4, &args![selected, lookup]).bool() {
                let amount = quiet(e.mem.f32(CHASE_AMOUNT));
                e.vcall(object, 0x2e0, &args![amount]);
                typed_call!(FAMILY, 0x0093_1fb0, set_chase_bip(e, this, 1));
                e.call(
                    0x0062_9670,
                    &args![at(controller, 0x410), 0x0800_0000u32, 1u32],
                );
            }
        }
    });
}

// Typed from 009315c0
/// The controller's display geometry shown (its slot 0xd0 with 0, its object's wireframe set
/// recursively, `00b6b910`) or, with `show` 0, removed (`00c6ffc0`).
pub fn show_controller(e: &mut Engine, this: Ptr, show: u8) {
    let controller = typed_call!(FAMILY, 0x0093_06d0, char_controller(e, this));
    if controller == 0 {
        return;
    }
    if show == 0 {
        e.call(0x00c6_ffc0, &args![controller]);
    } else {
        e.vcall(controller, 0xd0, &args![0u32]);
        let node = e.call(0x0081_0660, &args![controller]).u32();
        e.call(0x00b6_b910, &args![node, 1u32]);
    }
}

// Typed from 00931f30
/// The controller's linear velocity into `output`
/// ([`scene::tree_contacts::character_velocity`]), or the three default words at `011f426c`
/// without a controller.
pub fn controller_velocity(e: &mut Engine, this: Ptr, output: Ptr) {
    let controller = typed_call!(FAMILY, 0x0093_06d0, char_controller(e, this));
    if controller == 0 {
        copy3(e, output.addr(), INPUT_DEFAULTS);
    } else {
        typed_call!(
            scene::FAMILY,
            0x0066_ca00,
            scene::tree_contacts::character_velocity(e, Ptr::new(controller), output.addr())
        );
    }
}

// Typed from 00931f80
/// The controller's size set (`00c708a0`, quieted), with a controller.
pub fn set_controller_size(e: &mut Engine, this: Ptr, size: f32) {
    let controller = typed_call!(FAMILY, 0x0093_06d0, char_controller(e, this));
    if controller != 0 {
        e.call(0x00c7_08a0, &args![controller, quiet(size)]);
    }
}

// Typed from 00931fb0
/// `MobileObject::SetChaseBip` (Xbox PDB): the controller's flag 0x800 set or cleared
/// (`00629670` on its +0x410), with a controller.
pub fn set_chase_bip(e: &mut Engine, this: Ptr, enabled: u8) {
    let controller = typed_call!(FAMILY, 0x0093_06d0, char_controller(e, this));
    if controller != 0 {
        e.call(
            0x0062_9670,
            &args![at(controller, 0x410), 0x800u32, u32::from(enabled)],
        );
    }
}

// Typed from 009337b0
/// Whether the controller's state ([`controller_state`]) is 2 (its slot 0xc); false without a
/// controller or a state.
pub fn controller_state_is_2(e: &mut Engine, this: Ptr) -> bool {
    let controller = typed_call!(FAMILY, 0x0093_06d0, char_controller(e, this));
    if controller == 0
        || typed_call!(
            FAMILY,
            0x0093_3810,
            controller_state(e, Ptr::new(controller))
        ) == 0
    {
        return false;
    }
    let state = typed_call!(
        FAMILY,
        0x0093_3810,
        controller_state(e, Ptr::new(controller))
    );
    e.vcall(state, 0xc, &[]).u32() == 2
}

// Typed from 00933810
/// The controller's state object: its state manager (+0x3ec) asked for its state (+0x3f0,
/// `00cbc510`).
pub fn controller_state(e: &mut Engine, this: Ptr) -> u32 {
    let controller = this.addr();
    let manager = e.mem.u32(at(controller, 0x3ec));
    let state = e.mem.u32(at(controller, 0x3f0));
    typed_call!(
        FAMILY,
        0x00cb_c510,
        mobile_object_dialogue::controller_current_state(e, Ptr::new(manager), state)
    )
}

// ---- The process level ---------------------------------------------------------------------

// Typed from 009316c0
/// `MobileObject::SetPackageStartLocationFromCurrentLocation` (Xbox PDB): the package start
/// location set (`0056ae10`) from the world space (`00575d70`), the cell, the location (slot
/// 0x1f4) and the float at +8 of `00430830`'s answer (quieted).
pub fn set_package_start_location(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    let angles = typed_call!(
        extra_data::FAMILY,
        0x0043_0830,
        extra_data::objects::angles_of(e, object)
    );
    let z = quiet(e.mem.f32(at(angles, 8)));
    let location = e.vcall(object, 0x1f4, &[]).u32();
    let cell = parent_cell(e, object);
    let world = e.call(0x0057_5d70, &args![object]).u32();
    typed_call!(
        cell_refs::FAMILY,
        0x0056_ae10,
        cell_refs::refr_members::set_package_start_location(e, object, world, cell, location, z)
    );
}

// Typed from 00931710
/// `MobileObject::ReplaceWithHighProcess` (Xbox PDB): under the process lock the reference leaves
/// its level's list; a new high process (0x46c bytes, `008d7510`) copies the old one (its slot 4,
/// called even when the allocation failed), the old one is deleted, the new one installed and
/// the reference added to the high level (`0096d450`); then the reference's slot 0x1fc with 0 and
/// the new process's slot 0x48. Answers true. The SEH frame is not modelled.
pub fn replace_with_high_process(e: &mut Engine, this: Ptr) -> bool {
    let object = this.addr();
    let current = process_of(e, object);
    let level = level_of(e, current);
    lock_processes(e);
    leave_level(e, object, level);
    let replacement = new_process(e, 0);
    let old = process_of(e, object);
    e.vcall(replacement, 4, &args![old]);
    let old = process_of(e, object);
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    e.mem.set_u32(at(object, PROCESS), replacement);
    e.call(
        0x0096_d450,
        &args![PROCESS_LISTS, object, 0u32, 0u32, 0u32, 0u32],
    );
    unlock_processes(e);
    e.vcall(object, 0x1fc, &args![0u32]);
    let installed = process_of(e, object);
    e.vcall(installed, 0x48, &[]);
    true
}

/// `00931880`'s and `00931920`'s body: with a 3D (slot 0x1d0) and a cell that may hold `level`, a
/// process past the high level moves to it (slot 0x240, true) and a high one deletes the reference
/// (slot 0x10 with 1, false); true otherwise.
fn move_to_level(e: &mut Engine, object: u32, level: u8) -> bool {
    if e.vcall(object, 0x1d0, &[]).u32() == 0 {
        return true;
    }
    let cell = parent_cell(e, object);
    if !cell_allows(e, cell, level) {
        return true;
    }
    let process = process_of(e, object);
    if level_of(e, process) != 0 {
        e.vcall(object, 0x240, &[]);
        true
    } else {
        if object != 0 {
            e.vcall(object, 0x10, &args![1u32]);
        }
        false
    }
}

// Typed from 00931880
/// [`change_process_level`] for level 1.
pub fn change_to_level_1(e: &mut Engine, this: Ptr) -> bool {
    move_to_level(e, this.addr(), 1)
}

// Typed from 00931920
/// `MobileObject::ChangeProcessLevel` (Xbox PDB): with a 3D (slot 0x1d0) and a cell `TES` lets
/// hold `level` (`004511e0`), a process past the high level moves to the high one (slot 0x240,
/// true) and a high one deletes the reference (slot 0x10 with 1, false); true otherwise.
pub fn change_process_level(e: &mut Engine, this: Ptr, level: u8) -> bool {
    move_to_level(e, this.addr(), level)
}

// Typed from 009319c0
/// The process set to `level`: -1 deletes it under the process lock (after it left its level's
/// list) and answers whether there was one. Otherwise a reference without one gets a low process
/// (0xb4 bytes, `00906dc0`); at that level already it answers false; levels 0 to 3 move through
/// the reference's slots 0x240, 0x24c, 0x248, 0x244 (their answer); others answer false. The SEH
/// frame is not modelled.
pub fn set_process_level(e: &mut Engine, this: Ptr, level: i32) -> bool {
    let object = this.addr();
    if level == -1 {
        lock_processes(e);
        let process = process_of(e, object);
        let had = process != 0;
        if had {
            let level = level_of(e, process);
            leave_level(e, object, level);
            let process = process_of(e, object);
            if process != 0 {
                e.vcall(process, 0, &args![1u32]);
            }
            e.mem.set_u32(at(object, PROCESS), 0);
        }
        unlock_processes(e);
        return had;
    }
    if process_of(e, object) == 0 {
        let process = new_process(e, 3);
        e.mem.set_u32(at(object, PROCESS), process);
    }
    if typed_call!(FAMILY, 0x0093_1850, current_process_type(e, this)) == level {
        return false;
    }
    match usize::try_from(level) {
        Ok(index @ 0..=3) => e.vcall(object, LEVEL_SLOTS[index], &[]).bool(),
        _ => false,
    }
}

// Typed from 00931e80
/// The process deleted (its slot 0 with 1), with one, and the word cleared.
pub fn delete_process(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0, &args![1u32]);
    }
    e.mem.set_u32(at(object, PROCESS), 0);
}

// ---- The heading and the looking angle -----------------------------------------------------

// Typed from 00931cc0
/// The heading set (slot 0x2c4) towards `other`: the angle (`004b13c0`, stored as a float) of its
/// location (slot 0x1f4) less this one's.
pub fn face_reference(e: &mut Engine, this: Ptr, other: Ptr) {
    let object = this.addr();
    let origin = e.vcall(object, 0x1f4, &[]).u32();
    e.with_stack(12, |e, delta| {
        let destination = e.vcall(other.addr(), 0x1f4, &[]).u32();
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, Ptr::new(destination), delta.cast(), Ptr::new(origin))
        );
        #[allow(clippy::cast_possible_truncation)]
        let angle = e.call(0x004b_13c0, &args![delta]).f64() as f32;
        e.vcall(object, 0x2c4, &args![angle]);
    });
}

// Typed from 00931d30
/// The heading (slot 0x2bc with 0) plus `increment`, set (slot 0x2c4): a sum stored as a float,
/// one double sum rounded once.
pub fn turn_by(e: &mut Engine, this: Ptr, increment: f32) {
    let object = this.addr();
    let heading = e.vcall(object, 0x2bc, &args![0u32]).f64();
    #[allow(clippy::cast_possible_truncation)]
    let updated = (heading + f64::from(increment)) as f32;
    e.vcall(object, 0x2c4, &args![updated]);
}

// Typed from 00931e50
/// The looking angle ([`movement::looking`]) plus `increment`, set ([`movement::set_looking`]):
/// a sum stored as a float, one double sum rounded once.
pub fn look_by(e: &mut Engine, this: Ptr, increment: f32) {
    let angle = typed_call!(FAMILY, 0x0093_1d70, movement::looking(e, this));
    #[allow(clippy::cast_possible_truncation)]
    let updated = (angle + f64::from(increment)) as f32;
    typed_call!(FAMILY, 0x0093_1d90, movement::set_looking(e, this, updated));
}

// ---- The save and the load -----------------------------------------------------------------

/// The process's level as the save stores it: 0xff without a process.
#[allow(clippy::cast_possible_truncation)]
fn saved_level(e: &mut Engine, object: u32) -> u8 {
    let process = process_of(e, object);
    if process == 0 {
        0xff
    } else {
        level_of(e, process) as u8
    }
}

/// A reference moved to a lower level (its slot `slot`), its process's hour set to the game hours
/// passed (`00867da0` on the calendar) less 0.5 ([`dispatch::refs::set_hour`]: a difference stored
/// as a float, one double difference rounded once) and the reference put back on the process
/// lists (`0096f400`).
fn demote(e: &mut Engine, object: u32, slot: u32) {
    e.vcall(object, slot, &[]);
    let hours = e.call(0x0086_7da0, &args![CALENDAR]).f64();
    #[allow(clippy::cast_possible_truncation)]
    let elapsed = (hours - e.mem.f64(HALF)) as f32;
    let process = process_of(e, object);
    typed_call!(
        dispatch::FAMILY,
        0x0069_3d50,
        dispatch::refs::set_hour(e, Ptr::new(process), elapsed)
    );
    e.call(0x0096_f400, &args![PROCESS_LISTS, object]);
}

/// Whether the high or middle-high level holds the process (its level read twice, as the exe).
fn high_level(e: &mut Engine, object: u32) -> bool {
    let process = process_of(e, object);
    level_of(e, process) == 0 || {
        let process = process_of(e, object);
        level_of(e, process) == 1
    }
}

// Typed from 00931ff0
/// The save's size: 1, the reference's (`0055e730`) and the process's (its slot 0x548), as a word.
pub fn save_size(e: &mut Engine, this: Ptr, output: Ptr) -> u16 {
    let object = this.addr();
    let base = e.call(0x0055_e730, &args![object, output]).u16();
    let mut count = 1u16.wrapping_add(base);
    let process = process_of(e, object);
    if process != 0 {
        let extra = e.vcall(process, 0x548, &args![output, object]).u16();
        count = count.wrapping_add(extra);
    }
    count
}

// Typed from 00932070
/// `MobileObject::SaveGame` (Xbox PDB): the level byte ([`forms::tesform::save_game_data_old`]),
/// the reference's save (`0055e940`) and the process's (its slot 0x550).
pub fn save_game(e: &mut Engine, this: Ptr, output: Ptr) {
    let object = this.addr();
    let level = saved_level(e, object);
    e.with_stack(1, |e, byte| {
        e.mem.set_u8(byte.addr(), level);
        typed_call!(
            forms::FAMILY,
            0x0048_4ce0,
            forms::tesform::save_game_data_old(e, object, byte.addr(), 1)
        );
    });
    e.call(0x0055_e940, &args![object, output]);
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0x550, &args![output, object]);
    }
}

// Typed from 009320e0
/// `MobileObject::LoadGame` (Xbox PDB): the level byte read
/// ([`forms::tesform::load_game_data_old`]): -1 deletes the process under the process lock (after
/// it left its level's list); 0 to 3 make one of that level's class without one (added to the
/// level, `0096d450`) or move a process at another level (the level's slot). A reference with a 3D
/// (slot 0x1d0) whose cell may not hold the high level, or saved past it, gets its slot 0x1cc with
/// 0, 1. Then the reference's load (`0055ec40`) and the process's (its slot 0x558). The SEH frame
/// is not modelled.
pub fn load_game(e: &mut Engine, this: Ptr, input: Ptr, flags: Ptr) {
    let object = this.addr();
    let byte = e.with_stack(1, |e, byte| {
        typed_call!(
            forms::FAMILY,
            0x0048_4d00,
            forms::tesform::load_game_data_old(e, object, byte.addr(), 1)
        );
        e.mem.u8(byte.addr())
    });
    if byte == 0xff {
        if process_of(e, object) != 0 {
            delete_process_locked(e, object);
        }
    } else if byte <= 3 {
        let level = usize::from(byte);
        let process = process_of(e, object);
        if process == 0 {
            let process = new_process(e, level);
            e.mem.set_u32(at(object, PROCESS), process);
            e.call(
                0x0096_d450,
                &args![PROCESS_LISTS, object, u32::from(byte), 0u32, 0u32, 0u32],
            );
        } else if level_of(e, process) != u32::from(byte) {
            e.vcall(object, LEVEL_SLOTS[level], &[]);
        }
    }
    if e.vcall(object, 0x1d0, &[]).u32() != 0 {
        let cell = parent_cell(e, object);
        if !cell_allows(e, cell, 0) || byte != 0 {
            e.vcall(object, 0x1cc, &args![0u32, 1u32]);
        }
    }
    e.call(0x0055_ec40, &args![object, input, flags]);
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0x558, &args![input, flags, object]);
    }
}

// Typed from 00932490
/// `MobileObject::InitLoadGame` (Xbox PDB): the reference's (`0055f5f0`), then the process's (its
/// slot 0x560).
pub fn init_load_game(e: &mut Engine, this: Ptr, input: Ptr, flags: Ptr) {
    let object = this.addr();
    e.call(0x0055_f5f0, &args![object, input, flags]);
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0x560, &args![input, flags, object]);
    }
}

// Typed from 00932520
/// `MobileObject::FinishInitLoadGame` (Xbox PDB): the reference's (`0055f780`); an actor whose word
/// +0x108 is 2 or 1 loses its controller (slot 0x2a0); otherwise with `flags & 6` the controller
/// takes the cell's world (`00c70c90`) and, unless its state test (`005c0860`) answers, a copy of
/// the position (`005620e0`). With a process, under the process lock: a disabled or deleted
/// reference (form flags 0x20, 0x800) loses it (after it left its level's list); one without its 3D
/// that is not the player, at the high or middle-high level, moves to the middle-low one
/// ([`demote`] through slot 0x248). Then the process's (its slot 0x564).
pub fn finish_init_load_game(e: &mut Engine, this: Ptr, flags: u32, input: Ptr) {
    let object = this.addr();
    e.call(0x0055_f780, &args![object, flags, input]);
    let actor = Ptr::new(runtime_cast(e, object, TYPE_MOBILE_OBJECT, TYPE_ACTOR));
    let ragdolled = !actor.is_null()
        && (typed_call!(
            dispatch::FAMILY,
            0x004f_8960,
            dispatch::refs::word_108(e, actor)
        ) == 2
            || typed_call!(
                dispatch::FAMILY,
                0x004f_8960,
                dispatch::refs::word_108(e, actor)
            ) == 1);
    if ragdolled {
        e.vcall(object, 0x2a0, &[]);
    } else if flags & 6 != 0 {
        let controller = typed_call!(FAMILY, 0x0093_06d0, char_controller(e, this));
        if controller != 0 && parent_cell(e, object) != 0 {
            let cell = parent_cell(e, object);
            let world = havok_world(e, cell);
            e.call(0x00c7_0c90, &args![controller, world]);
        }
        if controller != 0 && !e.call(0x005c_0860, &args![controller]).bool() {
            let position = typed_call!(
                dispatch::FAMILY,
                0x0043_6aa0,
                dispatch::refs::position(e, this)
            );
            e.with_stack(12, |e, copied| {
                copy3(e, copied.addr(), position.addr());
                e.call(0x0056_20e0, &args![controller, copied]);
            });
        }
    }
    if process_of(e, object) == 0 {
        return;
    }
    lock_processes(e);
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, object))
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, object))
    {
        let process = process_of(e, object);
        let level = level_of(e, process);
        leave_level(e, object, level);
        let process = process_of(e, object);
        if process != 0 {
            e.vcall(process, 0, &args![1u32]);
        }
        e.mem.set_u32(at(object, PROCESS), 0);
    } else if loaded_3d(e, object) == 0 && object != e.mem.u32(PLAYER) && high_level(e, object) {
        demote(e, object, 0x248);
    }
    unlock_processes(e);
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0x564, &args![flags, input, object]);
    }
}

// Typed from 00932750
/// With `flags & 0x20` the reference's weapon state removed (`00571b50`, with the empty callees
/// after it); the reference's (`0055f240`) and the process's (its slot 0x56c); then, while a save
/// loads (`0055f5b0`) and its test (`0047c850`) answers, with a process, a disabled or deleted
/// reference (form flags 0x800, 0x20) loses it under the process lock (after it left its level's
/// list).
pub fn reset_from_flags(e: &mut Engine, this: Ptr, flags: u32) {
    let object = this.addr();
    if flags & 0x20 != 0 {
        e.call(0x0057_1b50, &args![object]);
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, object)
        );
        typed_call!(
            dispatch::FAMILY,
            0x0045_34f0,
            dispatch::refs::nothing_2(e, object, 0)
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, object)
        );
    }
    e.call(0x0055_f240, &args![object, flags]);
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0x56c, &args![flags, object]);
    }
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if !e.call(0x0055_f5b0, &args![save_load]).bool() {
        return;
    }
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if !typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, save_load)
    ) || process_of(e, object) == 0
    {
        return;
    }
    if !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, object))
        && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, object))
    {
        return;
    }
    lock_processes(e);
    let level = typed_call!(FAMILY, 0x0093_1850, current_process_type(e, this));
    e.call(0x0096_d470, &args![PROCESS_LISTS, object, level]);
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0, &args![1u32]);
    }
    e.mem.set_u32(at(object, PROCESS), 0);
    unlock_processes(e);
}

// Typed from 00932880
/// `MobileObject::SaveGame` for a form buffer (Xbox PDB `SaveGame_ov2`): the level byte
/// (`00865e50`), the reference's (`00562230`), the mobile object's fields (+0x84, +0x85, +0x7c,
/// +0x7f, +0x80, +0x7d, +0x7e, +0x86, the words +0x74 and +0x78, +0x81, +0x83), the talking
/// activator's and the dialogue item target's form ids ([`save::refs::save_form_id`]) and the
/// process's (its slot 0x54c).
pub fn save_game_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let object = this.addr();
    let level = saved_level(e, object);
    e.with_stack(1, |e, byte| {
        e.mem.set_u8(byte.addr(), level);
        e.call(0x0086_5e50, &args![buffer, byte, 1u32, 0u32]);
    });
    e.call(0x0056_2230, &args![object, buffer]);
    for (offset, size) in [
        (0x84, 1u32),
        (0x85, 1),
        (0x7c, 1),
        (0x7f, 1),
        (0x80, 1),
        (0x7d, 1),
        (0x7e, 1),
        (0x86, 1),
        (0x74, 4),
        (0x78, 4),
        (0x81, 1),
        (0x83, 1),
    ] {
        e.call(0x0086_5e50, &args![buffer, at(object, offset), size, 0u32]);
    }
    for offset in [0x6c, 0x70] {
        let form = Ptr::new(e.mem.u32(at(object, offset)));
        typed_call!(
            save::FAMILY,
            0x0086_5df0,
            save::refs::save_form_id(e, buffer, form, 0)
        );
    }
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0x54c, &args![buffer]);
    }
}

// Typed from 00932d60
/// The form buffer's last load step: the reference's (`005627c0`) and the process's (its slot
/// 0x570); a reference being deleted (`00437b90`) loses its process under the process lock (after
/// it left its level's list); one without its 3D that is not the player, at the high or
/// middle-high level, whose desired level (`009334b0`) is 2 or 3 moves there ([`demote`]) while
/// the save loads (`0042ce10`), or else goes on the temporary change list. A voice not done whose
/// extra data has none (`0042ede0`) is stopped (`00936ac0` with the form id). While the save loads,
/// a reference not being deleted goes to its desired level ([`set_process_level`]).
pub fn finish_load_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let object = this.addr();
    e.call(0x0056_27c0, &args![object, buffer]);
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0x570, &args![buffer]);
        if e.call(0x0043_7b90, &args![object]).bool() {
            delete_process_locked(e, object);
        } else if loaded_3d(e, object) == 0 && object != e.mem.u32(PLAYER) && high_level(e, object)
        {
            let desired = e.call(0x0093_34b0, &args![object]).i32();
            if desired == 2 || desired == 3 {
                let save_load = e.mem.u32(BGS_SAVE_LOAD_GAME);
                if save_loading(e, save_load) {
                    demote(e, object, if desired == 2 { 0x248 } else { 0x244 });
                } else {
                    typed_call!(
                        FAMILY,
                        0x0096_e870,
                        process_lists::add_to_temp_change_list(e, Ptr::new(PROCESS_LISTS), object)
                    );
                }
            }
        }
    }
    if e.mem.u8(at(object, 0x80)) == 0 {
        let extra = e.call(0x005d_43c0, &args![object]).u32();
        if typed_call!(
            extra_data::FAMILY,
            0x0042_ede0,
            extra_data::more_setters::say_to_extra(e, extra)
        ) == 0
        {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object));
            typed_call!(
                FAMILY,
                0x0093_6ac0,
                mobile_object_dialogue::dialogue_done_callback(e, id, 1u8)
            );
        }
    }
    let save_load = e.mem.u32(BGS_SAVE_LOAD_GAME);
    if save_loading(e, save_load) && !e.call(0x0043_7b90, &args![object]).bool() {
        let desired = e.call(0x0093_34b0, &args![object]).i32();
        typed_call!(FAMILY, 0x0093_19c0, set_process_level(e, this, desired));
    }
}

// Typed from 00932f60
/// The form buffer's step after the load: the reference's (`005629a0`) and the process's (its slot
/// 0x568); the chase bip cleared ([`set_chase_bip`]) and the speech fields reset (the sound
/// callback unset, speaking, the sound and voice files done, the emotion used, the rest cleared).
pub fn reset_voice_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let object = this.addr();
    e.call(0x0056_29a0, &args![object, buffer]);
    let process = process_of(e, object);
    if process != 0 {
        e.vcall(process, 0x568, &args![buffer]);
    }
    typed_call!(FAMILY, 0x0093_1fb0, set_chase_bip(e, this, 0));
    for (offset, value) in [
        (0x84, 0xffu8),
        (0x85, 0),
        (0x7c, 1),
        (0x7f, 1),
        (0x80, 1),
        (0x7d, 0),
        (0x7e, 0),
        (0x86, 1),
    ] {
        e.mem.set_u8(at(object, offset), value);
    }
    e.mem.set_u32(at(object, 0x74), 0);
    e.mem.set_f32(at(object, 0x78), 0.0);
    e.mem.set_u8(at(object, 0x83), 0);
}

// ---- The sounds ----------------------------------------------------------------------------

/// The sound handle placed at the reference's location (slot 0x1f4, each float quieted,
/// `00ad8b60`).
fn place_sound(e: &mut Engine, object: u32, handle: Ptr) {
    let position = e.vcall(object, 0x1f4, &[]).u32();
    let x = quiet(e.mem.f32(position));
    let y = quiet(e.mem.f32(at(position, 4)));
    let z = quiet(e.mem.f32(at(position, 8)));
    e.call(0x00ad_8b60, &args![handle, x, y, z]);
}

/// A sound made through the audio manager (`00453a70`) into a temporary by `make`, assigned to
/// `handle` (`00418900`), the temporary dropped (`00483710`).
fn make_sound(e: &mut Engine, handle: Ptr, make: impl FnOnce(&mut Engine, u32, Ptr) -> u32) {
    e.with_stack(12, |e, instance| {
        let audio = typed_call!(
            game_update::FAMILY,
            0x0045_3a70,
            game_update::readers::audio(e)
        );
        let created = make(e, audio, instance);
        copy_sound(e, handle.addr(), created);
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, instance.addr())
        );
    });
}

/// The handle assigned to `output` (`00418900`) and dropped (`00483710`).
fn hand_over_sound(e: &mut Engine, handle: Ptr, output: Ptr) {
    copy_sound(e, output.addr(), handle.addr());
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handle.addr())
    );
}

// Typed from 00933010
/// A sound handle for the file `filename` with `flags` (`00ad7480`), placed on the reference's 3D
/// (slot 0x1d0, `00ad8f20`) with `flags & 2`, played with `play` (`00ad8830`) and assigned to
/// `output`; answers `output`. The SEH frame is not modelled.
pub fn play_sound_file(
    e: &mut Engine,
    this: Ptr,
    output: Ptr,
    filename: Ptr,
    play: u8,
    flags: u32,
) -> Ptr {
    let object = this.addr();
    e.with_stack(12, |e, handle| {
        typed_call!(
            extra_data::FAMILY,
            0x0041_a250,
            extra_data::access::sound_handle_init(e, handle.addr())
        );
        make_sound(e, handle, |e, audio, instance| {
            e.call(0x00ad_7480, &args![audio, instance, filename, flags, 0u32])
                .u32()
        });
        if e.vcall(object, 0x1d0, &[]).u32() != 0 && flags & 2 != 0 {
            place_sound(e, object, handle);
            let node = e.vcall(object, 0x1d0, &[]).u32();
            e.call(0x00ad_8f20, &args![handle, node]);
        }
        e.call(0x00ad_8830, &args![handle, u32::from(play)]);
        hand_over_sound(e, handle, output);
    });
    output
}

// Typed from 00933150
/// A sound handle for the sound id `sound_id` with `flags` (`00ad73b0`), placed on the reference's
/// 3D (`0043fcd0`, `00ad8f20`) with `flags & 2`, played with `play` (`00ad8830`) and assigned to
/// `output`; answers `output`. Its fifth stack word is unused. The SEH frame is not modelled.
pub fn play_sound_id(
    e: &mut Engine,
    this: Ptr,
    output: Ptr,
    sound_id: u32,
    play: u8,
    flags: u32,
    _unused: u32,
) -> Ptr {
    let object = this.addr();
    e.with_stack(12, |e, handle| {
        typed_call!(
            extra_data::FAMILY,
            0x0041_a250,
            extra_data::access::sound_handle_init(e, handle.addr())
        );
        make_sound(e, handle, |e, audio, instance| {
            e.call(0x00ad_73b0, &args![audio, instance, sound_id, flags])
                .u32()
        });
        if loaded_3d(e, object) != 0 && flags & 2 != 0 {
            place_sound(e, object, handle);
            let node = loaded_3d(e, object);
            e.call(0x00ad_8f20, &args![handle, node]);
        }
        e.call(0x00ad_8830, &args![handle, u32::from(play)]);
        hand_over_sound(e, handle, output);
    });
    output
}

// Typed from 00933270
/// `MobileObject::PlaySoundByEditorName` (Xbox PDB): with a 3D (slot 0x1d0), the sound record of
/// that editor name (`004616c0` on the data handler) made into a handle by its form id with
/// `flags` (`00ad73b0`), placed on the 3D (`00ad8f20`) with `flags & 2`, its volume set to 1.0
/// (`00ad89e0`) and played with `play` (`00ad8830`); the handle (empty without one) assigned to
/// `output`. Answers `output`. Its fifth stack word is unused. The SEH frame is not modelled.
pub fn play_sound_by_editor_name(
    e: &mut Engine,
    this: Ptr,
    output: Ptr,
    editor_name: Ptr,
    play: u8,
    flags: u32,
    _unused: u32,
) -> Ptr {
    let object = this.addr();
    e.with_stack(12, |e, handle| {
        typed_call!(
            extra_data::FAMILY,
            0x0041_a250,
            extra_data::access::sound_handle_init(e, handle.addr())
        );
        if e.vcall(object, 0x1d0, &[]).u32() != 0 {
            let handler = e.mem.u32(DATA_HANDLER);
            let sound = e.call(0x0046_16c0, &args![handler, editor_name]).u32();
            if sound != 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
                make_sound(e, handle, |e, audio, instance| {
                    e.call(0x00ad_73b0, &args![audio, instance, id, flags])
                        .u32()
                });
                if flags & 2 != 0 {
                    place_sound(e, object, handle);
                    let node = e.vcall(object, 0x1d0, &[]).u32();
                    e.call(0x00ad_8f20, &args![handle, node]);
                }
                e.call(0x00ad_89e0, &args![handle, 1.0f32]);
                e.call(0x00ad_8830, &args![handle, u32::from(play)]);
            }
        }
        hand_over_sound(e, handle, output);
    });
    output
}

// ---- The deletion, the 3D, the dialogue ----------------------------------------------------

// Typed from 009333e0
/// `MobileObject::SetDelete` (Xbox PDB): the reference's (`00564930`), then the temporary change
/// list ([`process_lists::add_to_temp_change_list`]); when deleted, the other mobile objects let go
/// of it ([`clean_up_other_mobile_objects`], their magic told when it is a magic caster or a magic
/// caster form) and its slot 0x2fc.
pub fn set_delete(e: &mut Engine, this: Ptr, delete: u8) {
    let object = this.addr();
    e.call(0x0056_4930, &args![object, u32::from(delete)]);
    typed_call!(
        FAMILY,
        0x0096_e870,
        process_lists::add_to_temp_change_list(e, Ptr::new(PROCESS_LISTS), object)
    );
    if delete != 0 {
        let caster = runtime_cast(e, object, TYPE_MOBILE_OBJECT, TYPE_MAGIC_CASTER);
        let notify = caster != 0 || typed_call!(FAMILY, 0x0093_3480, is_magic_caster_form(e, this));
        typed_call!(
            FAMILY,
            0x0092_ed60,
            clean_up_other_mobile_objects(e, this, u8::from(notify))
        );
        e.vcall(object, 0x2fc, &[]);
    }
}

// Typed from 00933480
/// Whether `object` is a `TESMagicCasterForm` (`__RTDynamicCast` from `TESForm`).
pub fn is_magic_caster_form(e: &mut Engine, object: Ptr) -> bool {
    runtime_cast(e, object.addr(), TYPE_TES_FORM, TYPE_TES_MAGIC_CASTER_FORM) != 0
}

// Typed from 009335b0
/// `MobileObject::Load3D` (Xbox PDB): the reference's 3D loaded (`0056b2d0` with `load`), the
/// target noticed ([`actor_step::notice_target`] with 0); with a 3D and a process, its bound extra
/// data ([`scene::extra::get_extra_data`] by [`forms::object::bound_extra_data_name`]) goes to the
/// process (its slot 0x5f4). Answers the 3D.
pub fn load_3d(e: &mut Engine, this: Ptr, load: u8) -> u32 {
    let object = this.addr();
    let model = typed_call!(
        cell_refs::FAMILY,
        0x0056_b2d0,
        cell_refs::load_3d::load_3d(e, object, load)
    );
    typed_call!(FAMILY, 0x0093_6f50, actor_step::notice_target(e, object, 0));
    if model != 0 && process_of(e, object) != 0 {
        let name = typed_call!(
            forms::FAMILY,
            0x0050_ea90,
            forms::object::bound_extra_data_name(e)
        );
        let extra = typed_call!(
            scene::FAMILY,
            0x00a5_bdd0,
            scene::extra::get_extra_data(e, Ptr::new(model), Ptr::new(name))
        );
        if !extra.is_null() {
            let process = process_of(e, object);
            e.vcall(process, 0x5f4, &args![extra]);
        }
    }
    model
}

// Typed from 009336c0
/// `MobileObject::IsinDialogue` (Xbox PDB): whether the current package (`009344a0`) is of type
/// 0x1c (`0041ca90`).
pub fn is_in_dialogue(e: &mut Engine, this: Ptr) -> bool {
    let package = typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, this.addr())
    );
    package != 0
        && typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, package)
        ) == 0x1c
}

// Typed from 00933790
/// Answers 0; its stack word is unused.
pub fn answers_zero(_e: &mut Engine, _this: Ptr, _unused: u32) -> u32 {
    0
}

// Typed from 00933890
/// The process told the dialogue changed (its slot 0x2dc with `active`); when the process's third
/// dialogue object (slot 0x7a0) has its own (+0x18) and the first two (slots 0x790, 0x798) are
/// there, each of the three is updated (`004902f0` with 1); with `active`, the process's slot 0x660
/// and its slot 0x634 with the player.
pub fn dialogue_changed(e: &mut Engine, this: Ptr, active: u8) {
    let object = this.addr();
    if process_of(e, object) == 0 {
        return;
    }
    let process = process_of(e, object);
    e.vcall(process, 0x2dc, &args![u32::from(active)]);
    let process = process_of(e, object);
    let first = e.vcall(process, 0x790, &[]).u32();
    let process = process_of(e, object);
    let second = e.vcall(process, 0x798, &[]).u32();
    let process = process_of(e, object);
    let third = e.vcall(process, 0x7a0, &[]).u32();
    if third != 0
        && typed_call!(
            FAMILY,
            0x0096_11e0,
            actor_frame::word_at_18(e, Ptr::new(third))
        ) != 0
        && first != 0
        && second != 0
    {
        let changed = typed_call!(
            FAMILY,
            0x0096_11e0,
            actor_frame::word_at_18(e, Ptr::new(third))
        );
        e.call(0x0049_02f0, &args![changed, 1u32]);
        e.call(0x0049_02f0, &args![first, 1u32]);
        e.call(0x0049_02f0, &args![second, 1u32]);
    }
    if active != 0 {
        let process = process_of(e, object);
        e.vcall(process, 0x660, &[]);
        let player = e.mem.u32(PLAYER);
        let process = process_of(e, object);
        e.vcall(process, 0x634, &args![player]);
    }
}
