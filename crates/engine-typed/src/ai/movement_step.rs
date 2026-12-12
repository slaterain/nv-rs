//! The actor's movement step (`Actor`, its Xbox PDB source unit; `00886cb0`, the actor classes'
//! slot 0x348, which the movement pass of AI thread 2 calls for every actor each frame): the
//! swimming flag, the move along the mover's path (`Actor::Move`, slot 0x250, for an actor that
//! is not the player), the level of detail of the actor's 3D for the shader accumulator, the
//! death ragdoll or knock-down once the dead flag is set, and the collision re-sync of a turret;
//! with the bip blend step (`00886b30`), the controller's flag setters (`00886c80`, `008879d0`)
//! and the constraint handles' helpers (`00887a10` to `00887b70`).
//!
//! **Native.** `Actor::Move` and the slots that hold this family's or the dispatch family's bodies
//! (the 3D, the location, the state test, the knocked test, the immobile base, the heading, the
//! animation, the mover's move mode, the process's controller and knock state) are typed calls;
//! the parent cell, the points' sum, difference, length and scaling, the matrix rotation, the
//! controller's word, the proxy, the shader accumulator, the skeleton's minimum distance and the
//! re-sync's collision word, entry casts, loaded 3D and clamp are other families' typed calls;
//! the one-instruction callees are done in place (the empty scope marks, the process at +0x68,
//! the base form at +0x20, its form type at +4, the angles at +0x24, the position at +0x30, the
//! world translate at +0x8c, the frame timer's step and a bound's radius at +0xc, the combat byte
//! at +0x104, the turret byte at +0x1b0, the cell's load state, the player's sleep time, the
//! controller's flag word). The stack
//! frames and every store into them are the translation's: the callees read those locals.
//!
//! **Threads and floats.** AI thread 2 runs the step, and main too: the player's, and every
//! level-0 actor's each simulated hour of `FastTravel` (`0093d281`, which runs the movement pass).
//! The VATS step is a product of two floats stored as a float; the level of detail's distance less
//! the scaled radius and its quotient are the exe's x87 steps at the running thread's precision
//! (`engine_core::x87`), stored as floats; the rest is moved (a load that quiets a signalling NaN
//! where the exe loads with `FLD`) or compared.

use super::{
    actor_core, actor_frame, actor_p3, actor_p6b, actor_reactions, mobile_object, movement, FAMILY,
};
use crate::{ai_queries, dispatch, distant_terrain, game_update, pathing, slot_target};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_div, x87_load32, x87_mul, x87_quiet_bits, x87_sub};
use engine_core::{args, typed_call, Engine};

/// The player character (the global word).
const PLAYER: u32 = 0x011d_ea3c;
/// VATS' state object (its state at +8) and the actor it targets.
const VATS_STATE: u32 = 0x011f_2250;
const VATS_TARGET: u32 = 0x011f_21cc;
/// The frame timer (its step at +0xc, `0084d030`).
const FRAME_TIMER: u32 = 0x011f_6394;
/// The three words a mover's step starts from.
const STEP_DEFAULTS: u32 = 0x011f_426c;
/// The player's head targets (their world translate at +0x8c) and the eye direction.
const HEAD_TARGET_A: u32 = 0x011e_07d4;
const HEAD_TARGET_B: u32 = 0x011e_07d0;
const EYE_DIRECTION: u32 = 0x011a_9484;
/// The factor of a bound's radius the level of detail takes off the distance (a double).
const RADIUS_FACTOR: u32 = 0x0102_1798;
/// The collision entries' tables.
const ENTRY_TABLE_A: u32 = 0x0126_7e64;
const ENTRY_TABLE_B: u32 = 0x0126_83ec;

/// The actor's fields: the process, the base form, the ragdoll controller, the penetration
/// detection, the dead flag, the mover, the combat byte and the turret byte.
const PROCESS: u32 = 0x68;
const BASE_FORM: u32 = 0x20;
const RAGDOLL: u32 = 0xac;
const PENETRATION: u32 = 0xb0;
const DEAD_FLAG: u32 = 0x118;
const MOVER: u32 = 0x190;
const IN_COMBAT: u32 = 0x104;
const TURRET_BEHAVIOR: u32 = 0x1b0;
/// The player's sleep time (`0094df60`: above 0 while sleeping or resting).
const SLEEP_TIME: u32 = 0x654;

/// The bodies the slots hold that are answered as typed calls.
const ACTOR_MOVE: u32 = 0x008a_62b0;
const MOVE_MODE: u32 = 0x009d_db70;
const PROCESS_CHAR_CONTROLLER: u32 = 0x008d_8480;
const KNOCK_STATE: u32 = 0x008d_8540;
const KNOCKED: u32 = 0x0088_4560;
const BASE_IMMOBILE: u32 = 0x0087_d750;
const HEADING: u32 = 0x008b_d7b0;
/// The stub the slots of a reference that is not an actor hold: false (`0047c850`), in place.
const ANSWERS_FALSE: u32 = 0x0047_c850;

fn quiet(value: f32) -> f32 {
    f32::from_bits(x87_quiet_bits(value.to_bits()))
}

fn copy3(e: &mut Engine, destination: u32, source: u32) {
    for i in 0..3 {
        let word = e.mem.u32(source.wrapping_add(4 * i));
        e.mem.set_u32(destination.wrapping_add(4 * i), word);
    }
}

/// `00629670` on `controller + 0x410`: the mask set when `set`, cleared otherwise.
fn set_controller_flags(e: &mut Engine, controller: u32, mask: u32, set: bool) {
    let at = controller.wrapping_add(0x414);
    let flags = e.mem.u32(at);
    e.mem
        .set_u32(at, if set { flags | mask } else { flags & !mask });
}

/// The actor's slot 0x4b4 (an immobile base form; false in place for `0047c850`).
fn base_immobile(e: &mut Engine, actor: u32) -> bool {
    match slot_target(e, actor, 0x4b4) {
        BASE_IMMOBILE => typed_call!(
            FAMILY,
            0x0087_d750,
            actor_frame::base_is_immobile(e, Ptr::new(actor))
        ),
        ANSWERS_FALSE => false,
        _ => e.vcall(actor, 0x4b4, &[]).bool(),
    }
}

/// The actor's slot 0x230 (knocked; false in place for `0047c850`).
fn knocked(e: &mut Engine, actor: u32) -> bool {
    match slot_target(e, actor, 0x230) {
        KNOCKED => typed_call!(
            FAMILY,
            0x0088_4560,
            actor_frame::knocked(e, Ptr::new(actor))
        ),
        ANSWERS_FALSE => false,
        _ => e.vcall(actor, 0x230, &[]).bool(),
    }
}

/// The actor's heading (slot 0x2bc with 0).
fn heading(e: &mut Engine, actor: u32) -> f32 {
    if slot_target(e, actor, 0x2bc) == HEADING {
        typed_call!(
            FAMILY,
            0x008b_d7b0,
            movement::heading(e, Ptr::new(actor), 0)
        )
    } else {
        e.vcall(actor, 0x2bc, &args![0u32]).f32()
    }
}

/// `vector` turned by `matrix` into `out` (`004b4500`), answered.
fn rotate(e: &mut Engine, matrix: u32, out: u32, vector: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x004b_4500,
        dispatch::math::rotate(e, Ptr::new(matrix), Ptr::new(out), Ptr::new(vector))
    )
    .addr()
}

/// The character controller's proxy (`004ae750`, the dispatch family's).
fn proxy_of(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x004a_e750,
        dispatch::scene::character_proxy(e, Ptr::new(this))
    )
}

// Typed from 00886cb0
/// The actor's movement step (slot 0x348; `delta` the frame time, the second word not read): the
/// step from the frame timer (VATS' multiplier for its target) when `delta` is 0 and the process
/// is at level 0; the swimming flag (`00884990`); for an actor that is not the player, the move
/// along its mover's path; the combat update (`008b00c0`) when in combat; the level of detail of
/// its 3D and the character controller's flag for it (the process's slot 0x28c); the controller's
/// fade flag (`00810610`); the death ragdoll once the
/// dead flag is set; for a turret not in a state and not blocked, the collision re-sync of both
/// keys and slot 0x48 with 4 when a body was added.
pub fn step(e: &mut Engine, this: Ptr, delta: f32, _unused: u32) {
    let actor = this.addr();
    let player = e.mem.u32(PLAYER);
    // `00483710` on the scope object: empty.
    let mut delta = delta;
    if delta == 0.0
        && typed_call!(
            FAMILY,
            0x0093_1850,
            mobile_object::current_process_type(e, this)
        ) == 0
    {
        // `0084d030`: the frame timer's step (+0xc), in place.
        let step_bits = e.mem.u32(FRAME_TIMER + 0xc);
        if e.mem.u32(VATS_STATE + 8) == 4 && actor == e.mem.u32(VATS_TARGET) {
            let step = x87_load32(step_bits);
            let multiplier = e.call(0x009c_8d60, &args![VATS_STATE]).f64();
            #[allow(clippy::cast_possible_truncation)]
            {
                delta = (multiplier * step) as f32;
            }
        } else {
            delta = quiet(f32::from_bits(step_bits));
        }
    }
    typed_call!(FAMILY, 0x0088_4990, actor_frame::refresh_swimming(e, this));
    if actor != player {
        follow_path(e, actor, player, delta);
    }
    // `00493bb0`: the combat byte (+0x104), in place.
    if e.mem.u8(actor.wrapping_add(IN_COMBAT)) != 0 {
        typed_call!(
            FAMILY,
            0x008b_00c0,
            actor_reactions::sync_controller_flag(e, Ptr::new(actor))
        );
    }
    let process = e.mem.u32(actor.wrapping_add(PROCESS));
    let controller = match process {
        0 => 0,
        process if slot_target(e, process, 0x28c) == PROCESS_CHAR_CONTROLLER => typed_call!(
            FAMILY,
            0x008d_8480,
            actor_frame::process_char_controller(e, Ptr::new(process))
        ),
        process => e.vcall(process, 0x28c, &[]).u32(),
    };
    if actor != player {
        let skeleton = actor_frame::reference_3d(e, actor);
        if skeleton != 0 {
            level_of_detail(e, actor, player, skeleton, controller);
        }
    }
    if controller != 0 {
        let flag = e.call(0x0052_5420, &[]).u8();
        e.call(0x0081_0610, &args![controller, u32::from(flag)]);
    }
    if e.mem.u8(actor.wrapping_add(DEAD_FLAG)) != 0 && e.mem.u32(actor.wrapping_add(PROCESS)) != 0 {
        let collision = typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, this)
        )
        .addr();
        if collision != 0 {
            dead_ragdoll(e, actor, collision);
        }
    }
    // `0087eeb0`: the turret byte (+0x1b0), in place.
    if e.mem.u8(actor.wrapping_add(TURRET_BEHAVIOR)) != 0
        && !actor_frame::in_state(e, actor, false)
        && !e.call(0x0043_7bd0, &args![actor]).bool()
    {
        let skeleton = actor_frame::reference_3d(e, actor);
        let key = typed_call!(FAMILY, 0x0087_e9a0, actor_core::bip01_yaw_name(e));
        let mut added = resync_collision(e, actor, skeleton, key, false);
        let key = typed_call!(FAMILY, 0x0088_7a00, actor_frame::second_collision_key(e));
        added |= resync_collision(e, actor, skeleton, key, true);
        if added {
            e.vcall(actor, 0x48, &args![4u32]);
        }
    }
}

/// The move along the mover's path of an actor that is not the player: the step vector from the
/// defaults, unless the base is immobile or the bip blend took it, the mover's move mode (slot
/// 0x20) and its step (slot 0x24), or the animation's; then `Actor::Move` (slot 0x250), or, with
/// no loaded parent cell or the player sleeping, the location set to the position plus the vector
/// turned by the heading.
fn follow_path(e: &mut Engine, actor: u32, player: u32, delta: f32) {
    e.with_stack(0x80, |e, base| {
        let vector = base.addr();
        let matrix = base.addr() + 0x10;
        let turned = base.addr() + 0x40;
        let moved = base.addr() + 0x50;
        let mut mode = 0u32;
        copy3(e, vector, STEP_DEFAULTS);
        if !base_immobile(e, actor)
            && !typed_call!(FAMILY, 0x0088_6b30, bip_step(e, Ptr::new(actor), vector))
        {
            let mover = e.mem.u32(actor.wrapping_add(MOVER));
            mode = if slot_target(e, mover, 0x20) == MOVE_MODE {
                typed_call!(
                    FAMILY,
                    0x009d_db70,
                    actor_frame::move_mode(e, Ptr::new(mover))
                )
            } else {
                e.vcall(mover, 0x20, &[]).u32()
            };
            let mover = e.mem.u32(actor.wrapping_add(MOVER));
            if !e.vcall(mover, 0x24, &args![vector]).bool() {
                let animation = typed_call!(
                    FAMILY,
                    0x008b_70d0,
                    actor_frame::actor_animation(e, Ptr::new(actor))
                );
                if animation != 0 {
                    e.call(0x0049_4390, &args![animation, vector, actor, 0u32, 1u32]);
                }
            }
        }
        let cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, actor)
        );
        // `00450ff0`: the cell's load state (+0x26) is 6; `0094df60`: the player's sleep time.
        if cell == 0
            || e.mem.u8(cell.wrapping_add(0x26)) != 6
            || e.mem.i32(player.wrapping_add(SLEEP_TIME)) > 0
        {
            // `006815c0` on the matrix: made in place. The heading: the angles' third (+0x2c).
            let heading = quiet(e.mem.f32(actor.wrapping_add(0x2c)));
            e.call(0x004a_0c90, &args![matrix, heading]);
            let turned = rotate(e, matrix, turned, vector);
            let position = actor_frame::position_of(e, actor);
            let at = typed_call!(
                pathing::FAMILY,
                0x0043_9e90,
                pathing::point::add(e, Ptr::new(position), Ptr::new(moved), Ptr::new(turned))
            );
            e.call(0x0057_5830, &args![actor, at]);
        } else if slot_target(e, actor, 0x250) == ACTOR_MOVE {
            typed_call!(
                FAMILY,
                0x008a_62b0,
                movement::actor_move(e, Ptr::new(actor), quiet(delta), vector, mode)
            );
        } else {
            e.vcall(actor, 0x250, &args![quiet(delta), vector, mode]);
        }
    });
}

/// The level of detail of the actor's 3D: the distance from the player's head target (or eye) to
/// the 3D's bound less 1.25 radii (`0102 1798`), far when over the skeleton owner's radius times
/// the divisor of 3; the shader accumulator told (not far and the distance above 0) and the
/// controller's flag 0x40000 set for far.
fn level_of_detail(e: &mut Engine, actor: u32, player: u32, skeleton: u32, controller: u32) {
    e.with_stack(0x80, |e, base| {
        let target = base.addr();
        let scaled = base.addr() + 0x10;
        let sum = base.addr() + 0x20;
        let bound = base.addr() + 0x30;
        let difference = base.addr() + 0x40;
        // `006815c0` on the target: made in place. `0045bb80`: a world translate (+0x8c).
        let head_a = e.mem.u32(HEAD_TARGET_A);
        let source = if e.call(0x004e_af60, &args![player]).bool() && head_a != 0 {
            head_a.wrapping_add(0x8c)
        } else if e.mem.u32(HEAD_TARGET_B) != 0 {
            e.mem.u32(HEAD_TARGET_B).wrapping_add(0x8c)
        } else {
            let eye = typed_call!(
                FAMILY,
                0x008b_e940,
                actor_p6b::eye_level(e, Ptr::new(player))
            );
            let eye_vector = typed_call!(
                pathing::FAMILY,
                0x004a_3760,
                pathing::point::scaled(e, Ptr::new(scaled), eye, Ptr::new(EYE_DIRECTION))
            );
            // `00436aa0`: the player's position (+0x30).
            typed_call!(
                pathing::FAMILY,
                0x0043_9e90,
                pathing::point::add(
                    e,
                    Ptr::new(player.wrapping_add(0x30)),
                    Ptr::new(sum),
                    eye_vector
                )
            )
            .addr()
        };
        copy3(e, target, source);
        let world_bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, skeleton));
        for i in 0..4 {
            let word = e.mem.u32(world_bound + 4 * i);
            e.mem.set_u32(bound + 4 * i, word);
        }
        let offset = typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, Ptr::new(target), Ptr::new(difference), Ptr::new(bound))
        );
        let distance = f64::from(typed_call!(
            pathing::FAMILY,
            0x0045_7990,
            pathing::point::length(e, offset)
        ));
        // `0084d030` on the bound: its radius (+0xc), in place.
        let radius = x87_load32(e.mem.u32(bound + 0xc));
        // `FMUL double` (`0088705a`), `FSUBR double`, stored: two x87 steps at the thread's
        // precision (main runs this pass too, in `FastTravel`).
        #[allow(clippy::cast_possible_truncation)]
        let lod = x87_sub(distance, x87_mul(radius, e.mem.f64(RADIUS_FACTOR))) as f32;
        let mut far = false;
        let owner = e.vcall(skeleton, 0x10, &[]).u32();
        if owner != 0 {
            let divisor = e.call(0x007d_1d00, &args![3u32]).f64();
            // `FDIVR dword` (`00887099`), stored.
            #[allow(clippy::cast_possible_truncation)]
            let quotient = x87_div(x87_load32(lod.to_bits()), divisor) as f32;
            let reference = f64::from(typed_call!(
                pathing::FAMILY,
                0x006d_2c20,
                pathing::pathfind_accessors::min_distance(e, Ptr::new(owner))
            ));
            far = reference < f64::from(quotient);
        }
        let accumulator = typed_call!(
            crate::render::FAMILY,
            0x00b4_f5c0,
            crate::render::passes::shader_accumulator(e)
        );
        if accumulator != 0 && e.call(0x004b_6e70, &args![accumulator]).u32() != 0 {
            let value = !far && f64::from(lod) > 0.0;
            // `0084e3a0`: the form id (+0xc), in place.
            let id = e.mem.u32(actor.wrapping_add(0xc));
            e.call(0x00b6_5f60, &args![accumulator, id, bound, value]);
        }
        if controller != 0 {
            typed_call!(
                FAMILY,
                0x0088_79d0,
                set_flag_40000(e, Ptr::new(controller), u8::from(far))
            );
        }
    });
}

/// The death ragdoll (`collision` the actor's 3D): the ragdoll's animation stopped, the
/// penetration detection given the controller's shape, life state 1, slot 0x2a0; then a body
/// whose actor form allows it (slot 0x38c) knocked down along its heading (slot 0x48 with 4 and
/// the process's slot 0x28), or the death animation's section forced and played; the dead flag
/// cleared.
fn dead_ragdoll(e: &mut Engine, actor: u32, collision: u32) {
    let mut knock_down = true;
    // `007af430`: the base form (+0x20); `00401170`: its form type (+4).
    let form = e.mem.u32(actor.wrapping_add(BASE_FORM));
    // Slot 0x38c: in place when it holds the constant true body (`008d0360`).
    if e.mem.u8(form.wrapping_add(4)) == 0x2b
        && slot_target(e, actor, 0x38c) != 0x008d_0360
        && !e.vcall(actor, 0x38c, &[]).bool()
    {
        knock_down = false;
    }
    let ragdoll = e.mem.u32(actor.wrapping_add(RAGDOLL));
    if ragdoll != 0 && e.call(0x0055_2490, &args![ragdoll]).bool() {
        let ragdoll = e.mem.u32(actor.wrapping_add(RAGDOLL));
        e.call(0x00c7_c150, &args![ragdoll, 1u32]);
    }
    if e.mem.u32(actor.wrapping_add(PENETRATION)) != 0 {
        let shape = e.with_stack(4, |e, slot| {
            let made = typed_call!(
                FAMILY,
                0x0093_1ed0,
                movement::controller_word(e, Ptr::new(actor), slot.addr())
            );
            e.call(0x004a_3a20, &args![made]).u32()
        });
        let penetration = e.mem.u32(actor.wrapping_add(PENETRATION));
        e.call(0x00ca_2ad0, &args![penetration, collision, shape]);
    }
    e.call(0x008a_1800, &args![actor, 1u32]);
    e.vcall(actor, 0x2a0, &[]);
    if knock_down {
        e.with_stack(0x60, |e, base| {
            let matrix = base.addr();
            let direction = base.addr() + 0x24;
            let scratch = base.addr() + 0x30;
            // `006815c0` on the matrix: made in place.
            let heading = heading(e, actor);
            e.call(0x004a_0c90, &args![matrix, heading]);
            // `00416870`: the point (0, 1, 0), in place.
            e.mem.set_u32(direction, 0);
            e.mem.set_f32(direction + 4, 1.0);
            e.mem.set_u32(direction + 8, 0);
            let turned = rotate(e, matrix, scratch, direction);
            copy3(e, direction, turned);
            e.call(
                0x00c9_b670,
                &args![collision, direction, 1u32, 0.0f32, 0u32],
            );
        });
        e.vcall(actor, 0x48, &args![4u32]);
        let process = e.mem.u32(actor.wrapping_add(PROCESS));
        e.vcall(process, 0x28, &[]);
    } else {
        let animation = actor_frame::animation_of(e, actor);
        if animation != 0 && e.call(0x0049_4710, &args![animation, 0xe0u32]).bool() {
            e.call(
                0x0049_55c0,
                &args![animation, 0x14u32, 0xe0u32, u32::MAX, 0.0f32, u32::MAX],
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
        }
    }
    e.mem.set_u8(actor.wrapping_add(DEAD_FLAG), 0);
}

/// A collision object's word (`006838b0`), the dispatch family's typed call.
fn collision_word(e: &mut Engine, collision: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0068_38b0,
        dispatch::scene::collision_word(e, Ptr::new(collision))
    )
}

/// `00653270(table, word)`: the dispatch family's typed call.
fn cast_if(e: &mut Engine, table: u32, word: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0065_3270,
        dispatch::scene::cast_if(e, table, word)
    )
}

/// One pass of the turret's collision re-sync: the 3D's collision object for `key`, its entry's
/// rigid body added to the world when it is not there (true), its kind 0x1d's collision flag, the
/// body activated, then along its list the first node with an entry (the first pass: the heading's
/// rotation set on its constraint) or a constraint handle (the second: the angle at +0x24 clamped
/// to the handle's limits, the motor on); then the collision synced or queued.
fn resync_collision(e: &mut Engine, actor: u32, skeleton: u32, key: u32, second: bool) -> bool {
    let collision = e.call(0x004a_de00, &args![skeleton, key]).u32();
    if collision == 0 {
        return false;
    }
    collision_word(e, collision);
    let name = collision_word(e, collision);
    let entry = cast_if(e, ENTRY_TABLE_A, name);
    if entry == 0 {
        return false;
    }
    let mut added = false;
    let body = typed_call!(
        distant_terrain::FAMILY,
        0x006f_a820,
        distant_terrain::runs::held_at_10(e, Ptr::new(entry))
    );
    let mut list = e.call(0x007d_6bb0, &args![body]).u32();
    let shape = e.call(0x0051_7630, &args![body]).u32();
    let in_world = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), shape);
        e.call(0x00c8_cce0, &args![slot]).bool()
    });
    if !in_world {
        e.call(0x00c6_a350, &args![collision, 1u32, 1u32, 1u32, 1u32]);
        let word = e.vcall(body, 0x94, &[]).u32();
        let made = e.call(0x0062_1480, &args![word]).u32();
        e.call(0x00c8_dac0, &args![body, made]);
        added = true;
    }
    let kind = e.with_stack(4, |e, slot| {
        typed_call!(
            dispatch::FAMILY,
            0x0043_b4f0,
            dispatch::scene::loaded_3d(e, Ptr::new(body), slot)
        );
        e.call(0x0043_b4d0, &args![slot]).u32()
    });
    if kind == 0x1d {
        e.call(0x00c8_04d0, &args![skeleton, 8u32]);
    }
    e.call(0x0056_1580, &args![body, 1u32]);
    // `006815c0` and `00559450` (the list's node, its word at 0) and `00726070` (the next, +4) in
    // place.
    while list != 0 {
        let node = e.mem.u32(list);
        if node == 0 {
            break;
        }
        if !second {
            let found = cast_if(e, ENTRY_TABLE_B, node);
            if found != 0 {
                let heading = heading(e, actor);
                let first = e.call(0x005b_9e80, &args![heading, 0.0f32, 0.0f32]).f32();
                let angle = e.call(0x005c_53d0, &args![heading, first]).f32();
                e.with_stack(0x10, |e, out| {
                    e.call(0x0055_32a0, &args![out, angle, first, 0.0f32, 0.0f32]);
                    typed_call!(FAMILY, 0x0088_7b40, set_proxy_byte(e, Ptr::new(found), 1));
                    typed_call!(
                        FAMILY,
                        0x0088_7af0,
                        set_proxy_value(e, Ptr::new(found), out.addr())
                    );
                });
                break;
            }
        } else {
            let handle = e.vcall(node, 0x44, &[]).u32();
            if handle != 0 {
                let target = typed_call!(FAMILY, 0x0088_7a10, handle_target(e, Ptr::new(handle)));
                let value = quiet(e.mem.f32(actor.wrapping_add(0x24)));
                let upper = e.call(0x009a_1260, &args![target]).f32();
                let lower = e.call(0x0064_4a50, &args![target]).f32();
                let clamped = e.with_stack(4, |e, slot| {
                    e.mem.set_f32(slot.addr(), value);
                    typed_call!(
                        game_update::FAMILY,
                        0x0053_30e0,
                        game_update::image_space::clamp(
                            e,
                            slot.addr(),
                            lower.to_bits(),
                            upper.to_bits()
                        )
                    );
                    e.mem.f32(slot.addr())
                });
                // Both get the handle (they find its target themselves).
                typed_call!(FAMILY, 0x0088_7a80, set_motor(e, Ptr::new(handle), 1));
                typed_call!(
                    FAMILY,
                    0x0088_7ac0,
                    set_target_float(e, Ptr::new(handle), clamped)
                );
                break;
            }
        }
        list = e.mem.u32(list.wrapping_add(4));
    }
    if typed_call!(
        FAMILY,
        0x008c_7aa0,
        super::actor_update::thread_is_special(e)
    ) {
        let queue = typed_call!(FAMILY, 0x0045_37b0, super::actor_update::current_object(e));
        e.call(0x0087_ab50, &args![queue, actor, collision]);
    } else {
        e.call(0x00c6_c3d0, &args![collision, 2u32]);
    }
    added
}

// Typed from 00886b30
/// The bip blend step: for an actor with a process that is knocked (slot 0x230) with a knock
/// state (its process's slot 0x40c) other than 6, or in a state (slot 0x22c with 0), or whose
/// process's slot 0x6fc answers: the 3D's bip transform set to `vector` (`00c821b0`, with whether
/// it is not in a state), the controller's flag 0x1000 set, and `vector` turned by the heading
/// (the angles' third, `004b3ae0`). True when it did so.
pub fn bip_step(e: &mut Engine, this: Ptr, vector: u32) -> bool {
    let actor = this.addr();
    // `008d8520`: the process (+0x68), in place.
    if e.mem.u32(actor.wrapping_add(PROCESS)) == 0 {
        return false;
    }
    let mut proceed = false;
    if knocked(e, actor) {
        let process = e.mem.u32(actor.wrapping_add(PROCESS));
        // `008d8540` in place: the signed byte at +0x13c.
        let state = if slot_target(e, process, 0x40c) == KNOCK_STATE {
            i32::from(e.mem.i8(process.wrapping_add(0x13c)))
        } else {
            e.vcall(process, 0x40c, &[]).i32()
        };
        proceed = state != 6;
    }
    if !proceed {
        proceed = actor_frame::in_state(e, actor, false) || {
            let process = e.mem.u32(actor.wrapping_add(PROCESS));
            e.vcall(process, 0x6fc, &[]).bool()
        };
    }
    if !proceed {
        return false;
    }
    let not_in_state = !actor_frame::in_state(e, actor, false);
    let blend = typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, this)
    )
    .addr();
    e.call(0x00c8_21b0, &args![blend, vector, not_in_state]);
    let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    if controller != 0 {
        typed_call!(
            FAMILY,
            0x0088_6c80,
            set_flag_1000(e, Ptr::new(controller), 1)
        );
    }
    // `00430830`: the angles (+0x24); the heading their third.
    let heading = quiet(e.mem.f32(actor.wrapping_add(0x2c)));
    e.with_stack(0x30, |e, base| {
        let matrix = base.addr();
        let result = base.addr() + 0x24;
        // `006815c0` on the matrix: made in place.
        e.call(0x004a_0c90, &args![matrix, heading]);
        let turned = e.call(0x004b_3ae0, &args![result, vector, matrix]).u32();
        copy3(e, vector, turned);
    });
    true
}

// Typed from 00886c80
/// The controller's flag 0x1000 set (`flag` not 0) or cleared.
pub fn set_flag_1000(e: &mut Engine, this: Ptr, flag: u8) {
    set_controller_flags(e, this.addr(), 0x1000, flag != 0);
}

// Typed from 008879d0
/// The controller's flag 0x40000 set (`flag` not 0) or cleared.
pub fn set_flag_40000(e: &mut Engine, this: Ptr, flag: u8) {
    set_controller_flags(e, this.addr(), 0x40000, flag != 0);
}

// Typed from 00887a10
/// The target of a constraint handle: its proxy's form id (`004ae750`, then `0084e3a0`'s +0xc in
/// place), or without a proxy the word its link (+0xc) points at; 0 without either.
pub fn handle_target(e: &mut Engine, this: Ptr) -> u32 {
    let proxy = proxy_of(e, this.addr());
    if proxy != 0 {
        return e.mem.u32(proxy.wrapping_add(0xc));
    }
    let link = e.mem.u32(this.addr().wrapping_add(0xc));
    if link == 0 {
        0
    } else {
        e.mem.u32(link)
    }
}

// Typed from 00887a80
/// The motor of the handle's target set from `flag` (`00622570` into a stack word, then
/// `00cb8fe0` with the proxy); nothing without a target.
pub fn set_motor(e: &mut Engine, this: Ptr, flag: u8) {
    let target = typed_call!(FAMILY, 0x0088_7a10, handle_target(e, this));
    if target == 0 {
        return;
    }
    let value = e.with_stack(4, |e, slot| {
        e.call(0x0062_2570, &args![slot, flag]);
        e.mem.u32(slot.addr())
    });
    let proxy = proxy_of(e, this.addr());
    e.call(0x00cb_8fe0, &args![target, proxy, value]);
}

// Typed from 00887ac0
/// The handle's target's float at +0xac set to `value` (`009314d0`); nothing without a target.
pub fn set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    let target = typed_call!(FAMILY, 0x0088_7a10, handle_target(e, this));
    if target != 0 {
        typed_call!(
            FAMILY,
            0x0093_14d0,
            mobile_object::set_float_ac(e, Ptr::new(target), value)
        );
    }
}

// Typed from 00887af0
/// `value` handed to the proxy's sub-object at +0x40 (`00887b20`).
pub fn set_proxy_value(e: &mut Engine, this: Ptr, value: u32) {
    let proxy = proxy_of(e, this.addr());
    typed_call!(FAMILY, 0x0088_7b20, set_value_40(e, Ptr::new(proxy), value));
}

// Typed from 00887b20
/// `value` handed to the sub-object at +0x40 (`004a3f10`).
pub fn set_value_40(e: &mut Engine, this: Ptr, value: u32) {
    e.call(0x004a_3f10, &args![this.addr().wrapping_add(0x40), value]);
}

// Typed from 00887b40
/// The byte `value` stored at the proxy's +0x5c (`00887b70`).
pub fn set_proxy_byte(e: &mut Engine, this: Ptr, value: u8) {
    let proxy = proxy_of(e, this.addr());
    typed_call!(FAMILY, 0x0088_7b70, set_byte_5c(e, Ptr::new(proxy), value));
}

// Typed from 00887b70
/// The byte `value` stored at +0x5c.
pub fn set_byte_5c(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x5c), value);
}
