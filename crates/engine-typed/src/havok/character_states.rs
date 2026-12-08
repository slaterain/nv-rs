//! The character controller's states (`bhkcharacterstate*.obj`): the climbing, in-air, jumping,
//! on-ground, projectile and swimming updates, and the projectile state's type getter and
//! constructor. Each reads the controller's state, flags and movement vectors and either updates
//! the wanted state through `bhkCharacterController::UpdateState` or runs
//! `hkpCharacterMovementUtil::calculateMovement` and integrates the result.
//!
//! **Threads.** The states are updated on the game's main thread and the proxies are integrated
//! on the Havok threads too: [`Threads::Both`] as the family. **Floats.** The SSE parts compute in
//! `f32` lane by lane in the exe's operand order; every x87 value is loaded through
//! [`engine_core::x87::x87_quiet`] and every chain the translation computes in `f64` is computed
//! in `f64` here too, rounded once at the store.

use engine_core::ptr::Ptr;
use engine_core::x87::{rsqrt_estimate, x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `bhkCharacterController` fields these states read (Xbox PDB names where the PDB has them).
const FLAGS: u32 = 0x414;
const STATE_MANAGER: u32 = 0x3ec;
const CURRENT_STATE: u32 = 0x3f0;
const PHK_OBJECT: u32 = 0x008;
const SUPPORT_NORM: u32 = 0x450;
const SURFACE_VELOCITY: u32 = 0x4a0;
const UP_VEC: u32 = 0x4c0;
const FORWARD_VEC: u32 = 0x4d0;
const STEP_DELTA_TIME: u32 = 0x4e8;
const OUT_VELOCITY: u32 = 0x4f0;
const DIRECTION: u32 = 0x510;
const WANT_STATE: u32 = 0x520;
const ACROBATICS: u32 = 0x534;
const JUMP_HEIGHT: u32 = 0x540;
const FALL_START_HEIGHT: u32 = 0x544;
const FALL_TIME: u32 = 0x548;
const GRAVITY: u32 = 0x54c;
const SPEED_PCT: u32 = 0x568;
/// The airborne marker and the position saved with it (`bhkCharacterStateInAir`).
const AIRBORNE: u32 = 0x610;
const SAVED_POSITION: u32 = 0x620;

/// The float 0.0 in the exe image (`01011d78`).
const ZERO_CONSTANT: u32 = 0x0101_1d78;

fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}

fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
    for (i, lane) in value.into_iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, lane);
    }
}

fn words(e: &Engine, at: u32) -> [u32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.u32(at + 4 * i))
}

fn set_words(e: &mut Engine, at: u32, value: [u32; 4]) {
    for (i, word) in value.into_iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, word);
    }
}

/// The sum the code makes of a lane-wise product: `p2 + (p1 + p0)`.
fn sum_of_lanes(product: [f32; 4]) -> f32 {
    product[2] + (product[1] + product[0])
}

// Typed from 00cd3c20
/// `bhkCharacterStateClimbing::Update` (Xbox PDB), virtual `(this, controller)`; `this` is not
/// used. When the wanted state is not 0xB it applies it (`00c6cba0`). Otherwise it sets flag
/// 0x400 and stores `(0.0, 0.0, the word at +0x514, 0.0)` at `+0x4f0`; the zero is the float at
/// `01011d78`.
pub fn bhk_character_state_climbing_update(e: &mut Engine, _this: Ptr, controller: Ptr) {
    let c = controller.addr();
    if e.mem.u32(c + WANT_STATE) != 0xb {
        typed_call!(
            FAMILY,
            0x00c6_cba0,
            super::character_controller::bhk_character_controller_update_state(e, Ptr::new(c))
        );
        return;
    }
    let zero = e.global::<u32>(ZERO_CONSTANT);
    let flags = e.mem.u32(c + FLAGS);
    e.mem.set_u32(c + FLAGS, flags | 0x400);
    let wanted = e.mem.u32(c + 0x514);
    e.mem.set_u32(c + OUT_VELOCITY, zero);
    e.mem.set_u32(c + OUT_VELOCITY + 4, zero);
    e.mem.set_u32(c + OUT_VELOCITY + 8, wanted);
    e.mem.set_u32(c + OUT_VELOCITY + 12, zero);
}

/// The exe image's floats the in-air state reads: the acrobatics scale and offset, the vector
/// whose first lane is the target of the velocity projection, and the fall distance bound
/// (`double`).
const ACROBATICS_SCALE: u32 = 0x011b_0140;
const ACROBATICS_OFFSET: u32 = 0x0126_7bbc;
const PROJECTION_VECTOR: u32 = 0x010c_7160;
const FALL_DISTANCE_BOUND: u32 = 0x0101_ffa0;
/// `hkpCharacterMovementUtil::calculateMovement` (`00d6aef0`, cdecl `(input, output)`).
const CALCULATE_MOVEMENT: u32 = 0x00d6_aef0;
/// `bhkCharacterController::GetPosition_ov2` (`00c6e300`, `(controller, out)`).
const GET_POSITION: u32 = 0x00c6_e300;
/// `bhkCharacterController::GetFallDistance` (`00c70550`).
const GET_FALL_DISTANCE: u32 = 0x00c7_0550;

/// The test of `iFlags` bit 8 at `0xCD3FDD`. JIP LN NVSE's G29 (a fix, the row
/// `NV_JIP_GAME_PATCHES`) also takes the block for its own no-fall flag: the seam is asked with
/// the controller and the flags and its answer's low byte is the test. With the word's `FIXES`
/// bit clear: one load, the exe's test.
#[inline]
fn no_fall_test(e: &mut Engine, controller: Ptr, flags: u32) -> bool {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(answer) = e.site(0x00cd_3fdd, &[controller.addr(), flags]) {
            return answer as u8 != 0;
        }
    }
    (flags >> 8) & 1 != 0
}

// Typed from 00cd3fb0
/// `bhkCharacterStateInAir::Update` (Xbox PDB), virtual `(this, controller)`. `this` (ECX) is
/// read for a float at +8 (the limit given to `calculateMovement`). Flag bit 8 resets the wanted
/// state to 0 and sets flag 0x80. In state 0xB, once the fall time exceeds 1 and
/// `GetFallDistance` is below the bound at `0101ffa0`, the state becomes 0, the byte at +0x610
/// is set and the position (`GetPosition_ov2`) is saved at +0x620. State 1 becomes 0xB; any
/// state but 0xB ends with the fall time cleared and the state updated (`00c6cba0`). With
/// positive acrobatics, `calculateMovement` (`00d6aef0`) is run on a local input record and
/// its output velocity is made orthogonal to the up vector and then given back the up
/// component it had before. Finally the vector at +0x10 of what the controller's virtual
/// function at 0x94 returns times gravity times the step time is added to `OutVelocity`, and
/// the fall time advances (`00c6e2e0`).
pub fn bhk_character_state_in_air_update(e: &mut Engine, this: Ptr, controller: Ptr) {
    let c = controller.addr();
    let s = this.addr();
    let flags = e.mem.u32(c + FLAGS);
    if no_fall_test(e, controller, flags) {
        e.mem.set_u32(c + WANT_STATE, 0);
        let flags = e.mem.u32(c + FLAGS);
        e.mem.set_u32(c + FLAGS, flags | 0x80);
    }
    if e.mem.u32(c + WANT_STATE) == 0xb {
        let fall_time = e.mem.f32(c + FALL_TIME);
        if 1.0 < f64::from(fall_time) {
            let distance = e.call(GET_FALL_DISTANCE, &args![controller]).f32();
            if f64::from(distance) < e.mem.f64(FALL_DISTANCE_BOUND) {
                e.mem.set_u32(c + WANT_STATE, 0);
                e.mem.set_u8(c + AIRBORNE, 1);
                e.with_stack(0x10, |e, position| {
                    e.call(GET_POSITION, &args![controller, position]);
                    let saved = lanes(e, position.addr());
                    set_lanes(e, c + SAVED_POSITION, saved);
                });
            }
        }
    }
    let state = e.mem.u32(c + WANT_STATE);
    if state != 0xb {
        if state != 1 {
            e.mem.set_f32(c + FALL_TIME, 0.0);
            typed_call!(
                FAMILY,
                0x00c6_cba0,
                super::character_controller::bhk_character_controller_update_state(e, Ptr::new(c))
            );
            return;
        }
        e.mem.set_u32(c + WANT_STATE, 0xb);
    }
    let acrobatics = e.mem.f32(c + ACROBATICS);
    if 0.0 < f64::from(acrobatics) {
        let flags = e.mem.u32(c + FLAGS);
        let speed = if flags & 0x1800 != 0 {
            1.0
        } else {
            let scaled = f64::from(acrobatics) * f64::from(e.mem.f32(ACROBATICS_SCALE));
            (scaled + f64::from(e.mem.f32(ACROBATICS_OFFSET))) as f32
        };
        let limit = x87_quiet(e.mem.f32(s + 8));
        let forward = lanes(e, c + FORWARD_VEC);
        let up = lanes(e, c + UP_VEC);
        let surface = lanes(e, c + SURFACE_VELOCITY);
        let velocity = lanes(e, c + OUT_VELOCITY);
        let direction = lanes(e, c + DIRECTION);
        let across = x87_quiet(direction[0]);
        e.with_stack(0xa0, |e, frame| {
            let x = frame.addr();
            e.mem.set_f32(x + 0x20, speed);
            set_lanes(e, x + 0x30, forward);
            set_lanes(e, x + 0x40, up);
            set_lanes(e, x + 0x50, up);
            set_lanes(e, x + 0x60, velocity);
            set_lanes(e, x + 0x70, [direction[1], across, 0.0, 0.0]);
            e.mem.set_f32(x + 0x80, limit);
            set_lanes(e, x + 0x90, surface);
            e.call(CALCULATE_MOVEMENT, &args![x + 0x20, c + OUT_VELOCITY]);
            let up = lanes(e, c + UP_VEC);
            let out = lanes(e, c + OUT_VELOCITY);
            let product = [0, 1, 2, 3].map(|i| up[i] * out[i]);
            let dot = sum_of_lanes(product);
            let target = e.mem.f32(PROJECTION_VECTOR);
            let gap = target - dot;
            let out = lanes(e, c + OUT_VELOCITY);
            let adjusted = [0, 1, 2, 3].map(|i| gap * up[i] + out[i]);
            set_lanes(e, c + OUT_VELOCITY, adjusted);
            let up = lanes(e, c + UP_VEC);
            let before = lanes(e, x + 0x60);
            let product = [0, 1, 2, 3].map(|i| up[i] * before[i]);
            let dot = sum_of_lanes(product);
            let out = lanes(e, c + OUT_VELOCITY);
            let restored = [0, 1, 2, 3].map(|i| dot * up[i] + out[i]);
            set_lanes(e, c + OUT_VELOCITY, restored);
        });
    }
    e.vcall(c, 0x94, &args![]);
    let second = e.vcall(c, 0x94, &args![]).u32();
    let vector = lanes(e, second + 0x10);
    e.vcall(c, 0x94, &args![]);
    let gravity = x87_quiet(e.mem.f32(c + GRAVITY));
    let step = x87_quiet(e.mem.f32(c + STEP_DELTA_TIME));
    let out = lanes(e, c + OUT_VELOCITY);
    let moved = [0, 1, 2, 3].map(|i| (gravity * vector[i]) * step + out[i]);
    set_lanes(e, c + OUT_VELOCITY, moved);
    typed_call!(
        FAMILY,
        0x00c6_e2e0,
        super::character_controller::fn_00c6e2e0(e, Ptr::new(c))
    );
}

/// Constants of the jumping state: `0.0`, `3.0` and `0.5` (`float`) in the exe image (the
/// `RSQRTSS` refinement), the global zero vector read without a proxy (`01267e30`), and the
/// CRT square root (`00ec6040`).
const JUMP_ZERO: u32 = 0x0101_1d78;
const JUMP_THREE: u32 = 0x0101_7718;
const JUMP_HALF: u32 = 0x0101_6248;
const ZERO_VECTOR: u32 = 0x0126_7e30;
const X87_SQRT: u32 = 0x00ec_6040;
/// `bhkCharacterProxy::UnMarkRead` (`00c89720`), `hkpCharacterProxy::getLinearVelocity`
/// (`00cac950`), `00458620` (an angle extraction, `(out, input)`) and
/// `bhkCharacterController::GetCurrentState` (`00cbc510`, `(manager, state)`).
const UN_MARK_READ: u32 = 0x00c8_9720;
const GET_LINEAR_VELOCITY: u32 = 0x00ca_c950;
const EXTRACT_ANGLES: u32 = 0x0045_8620;
const GET_CURRENT_STATE: u32 = 0x00cb_c510;

/// `z*z + (y*y + x*x)`, the `MULPS` / `ADDSS` sum of squares.
fn sum_of_squares(v: [f32; 4]) -> f32 {
    let squares = v.map(|lane| lane * lane);
    squares[2] + (squares[1] + squares[0])
}

/// The `RSQRTSS` estimate refined once with the `CMPEQSS` / `ANDNPS` zero guard.
fn inverse_length(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}

/// The fall start height's store at `0xCD4468` to the state update at `0xCD4481`. JIP LN NVSE's
/// G65 (a fix, the row `NV_JIP_GAME_PATCHES`) replaces that span: the seam is asked with the
/// controller and the extracted height's bits, and an answer means JIP's ran. With the word's
/// `FIXES` bit clear: one load, false (the exe's span).
#[inline]
fn jump_height_seam(e: &mut Engine, controller: Ptr, height: u32) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x00cd_4468, &[controller.addr(), height]).is_some()
}

// Typed from 00cd4280
/// `bhkCharacterStateJumping::Update` (Xbox PDB), virtual `(this, controller)`; `this` is not
/// read. While the wanted state is 0 or 3 it just updates the state (`00c6cba0`). Otherwise it
/// sets flag 0x2000, scales the vector at +0x10 of what virtual slot 0x94 answers by the
/// gravity, and gives the character a launch velocity of `-sqrt(2 * |jump height| * L)` times
/// the unit vector (`L` the scaled vector's length); the new `OutVelocity` is the proxy's
/// linear velocity (z cleared) plus that launch velocity. It records the extracted height in
/// `fFallStartHeight` (unless JIP's seam takes it), sets the wanted state to 2, updates the
/// state, clears flags 0x20000 and 0x100, and calls the new state's virtual function at 0x20.
pub fn bhk_character_state_jumping_update(e: &mut Engine, _this: Ptr, controller: Ptr) {
    let c = controller.addr();
    let wanted = e.mem.u32(c + WANT_STATE);
    if wanted != 0xb && (wanted == 0 || wanted == 3) {
        typed_call!(
            FAMILY,
            0x00c6_cba0,
            super::character_controller::bhk_character_controller_update_state(e, Ptr::new(c))
        );
        return;
    }
    let flags = e.mem.u32(c + FLAGS);
    e.mem.set_u32(c + FLAGS, flags | 0x2000);
    e.vcall(c, 0x94, &args![]);
    let second = e.vcall(c, 0x94, &args![]).u32();
    let direction = lanes(e, second + 0x10);
    e.vcall(c, 0x94, &args![]);
    let (zero, three, half) = (
        e.mem.f32(JUMP_ZERO),
        e.mem.f32(JUMP_THREE),
        e.mem.f32(JUMP_HALF),
    );
    let gravity = x87_quiet(e.mem.f32(c + GRAVITY));
    let height = f32::from_bits(x87_quiet_bits(e.mem.f32(c + JUMP_HEIGHT).to_bits()) & 0x7fff_ffff);
    let scaled = direction.map(|lane| gravity * lane);
    let sum = sum_of_squares(scaled);
    let scale = inverse_length(sum, zero, half, three);
    let length = sum * scale;
    let product = (f64::from(height) * (f64::from(length) + f64::from(length))) as f32;
    let root = x87_quiet(e.call(X87_SQRT, &args![f64::from(product)]).f32());
    let speed = -root;
    let launch = scaled.map(|lane| speed * (scale * lane));
    let proxy = e.mem.u32(c + PHK_OBJECT);
    let mut velocity_at = ZERO_VECTOR;
    if proxy != 0 {
        e.call(UN_MARK_READ, &args![controller]);
        velocity_at = e.call(GET_LINEAR_VELOCITY, &args![proxy]).u32();
        e.call(UN_MARK_READ, &args![controller]);
    }
    let mut velocity = lanes(e, velocity_at);
    velocity[2] = 0.0;
    let out = [0, 1, 2, 3].map(|i| velocity[i] + launch[i]);
    set_lanes(e, c + OUT_VELOCITY, out);
    let height = e.with_stack(0x50, |e, frame| {
        let x = frame.addr();
        set_lanes(e, x + 0x20, velocity);
        e.call(GET_POSITION, &args![controller, x + 0x30]);
        e.call(EXTRACT_ANGLES, &args![x + 0x20, x + 0x30]);
        e.mem.u32(x + 0x28)
    });
    if !jump_height_seam(e, controller, height) {
        e.mem
            .set_f32(c + FALL_START_HEIGHT, x87_quiet(f32::from_bits(height)));
        e.mem.set_u32(c + WANT_STATE, 2);
        typed_call!(
            FAMILY,
            0x00c6_cba0,
            super::character_controller::bhk_character_controller_update_state(e, Ptr::new(c))
        );
    }
    let flags = e.mem.u32(c + FLAGS);
    e.mem.set_u32(c + FLAGS, flags & 0xfffd_feff);
    let current = e.mem.u32(c + CURRENT_STATE);
    let manager = e.mem.u32(c + STATE_MANAGER);
    let state = e.call(GET_CURRENT_STATE, &args![manager, current]).u32();
    e.vcall(state, 0x20, &args![controller]);
}

/// The on-ground state's image constants: the movement limit, the distance factor pair and
/// `0.5` as a `double`; and `00812b00`, which fills a vector (the height is read at `out + 8`).
const MOVEMENT_LIMIT: u32 = 0x0101_3d84;
const DISTANCE_FACTOR: u32 = 0x0126_86e4;
const DISTANCE_FACTOR_SCALE: u32 = 0x0102_40c0;
const HALF_DOUBLE: u32 = 0x0101_1588;
const FALL_START: u32 = 0x0081_2b00;

// Typed from 00cd4800
/// `bhkCharacterStateOnGround::Update` (Xbox PDB), virtual `(this, controller)`. `this` is
/// read for a byte at +8. With flag bit 8 clear and the airborne byte clear, the character has
/// left the ground: the up velocity is cleared when `this + 8` is set, `00812b00` fills a
/// vector whose z becomes `fFallStartHeight`, the wanted state becomes 2, the state is updated
/// and the current state's virtual function at 0x20 gets the controller. When the airborne
/// byte is set, it is cleared once the position moved by `float 012686e4 * double 010240c0`
/// from the saved one, or unless the wanted state is 0xB. Then `calculateMovement` runs on a
/// local input record; without flag bit 11 the old z velocity is restored and half the gravity
/// times the speed percentage times the step time times the vector at +0x10 of virtual slot
/// 0x94 is added to `OutVelocity`. Ends with `ApplyVelocityMod` and a state update unless the
/// wanted state is 0xB, or is 1 with flag bit 10 clear.
pub fn bhk_character_state_on_ground_update(e: &mut Engine, this: Ptr, controller: Ptr) {
    let c = controller.addr();
    let s = this.addr();
    let flags = e.mem.u32(c + FLAGS);
    let airborne = e.mem.u8(c + AIRBORNE) != 0;
    if (flags >> 8) & 1 == 0 && !airborne {
        if e.mem.u8(s + 8) != 0 {
            e.mem.set_f32(c + OUT_VELOCITY + 8, 0.0);
        }
        let height = e.with_stack(0x20, |e, out| {
            e.call(FALL_START, &args![controller, out]);
            x87_quiet(e.mem.f32(out.addr() + 8))
        });
        e.mem.set_f32(c + FALL_START_HEIGHT, height);
        e.mem.set_u32(c + WANT_STATE, 2);
        typed_call!(
            FAMILY,
            0x00c6_cba0,
            super::character_controller::bhk_character_controller_update_state(e, Ptr::new(c))
        );
        let current = e.mem.u32(c + CURRENT_STATE);
        let manager = e.mem.u32(c + STATE_MANAGER);
        let state = e.call(GET_CURRENT_STATE, &args![manager, current]).u32();
        e.vcall(state, 0x20, &args![controller]);
        return;
    }
    if airborne {
        let moved = e.with_stack(0x30, |e, frame| {
            let x = frame.addr();
            let saved = lanes(e, c + SAVED_POSITION);
            set_lanes(e, x + 0x20, saved);
            e.call(GET_POSITION, &args![controller, x + 0x10]);
            let position = lanes(e, x + 0x10);
            let difference = [0, 1, 2, 3].map(|i| position[i] - saved[i]);
            let squares = difference.map(|lane| lane * lane);
            let sum = squares[2] + (squares[1] + squares[0]);
            sum.sqrt()
        });
        let factor = e.mem.f32(DISTANCE_FACTOR);
        let bound = (f64::from(factor) * e.mem.f64(DISTANCE_FACTOR_SCALE)) as f32;
        if f64::from(bound) < f64::from(moved) || e.mem.u32(c + WANT_STATE) != 0xb {
            e.mem.set_u8(c + AIRBORNE, 0);
        }
    }
    let flags = e.mem.u32(c + FLAGS);
    let forward = lanes(e, c + FORWARD_VEC);
    let up = lanes(e, c + UP_VEC);
    let support = lanes(e, c + SUPPORT_NORM);
    let velocity = lanes(e, c + OUT_VELOCITY);
    let direction = lanes(e, c + DIRECTION);
    let surface = lanes(e, c + SURFACE_VELOCITY);
    let across = x87_quiet(direction[0]);
    let depth_axis = if (flags >> 11) & 1 != 0 {
        x87_quiet(direction[2])
    } else {
        0.0
    };
    let limit = x87_quiet(e.mem.f32(MOVEMENT_LIMIT));
    let old_z = e.with_stack(0xb0, |e, frame| {
        let x = frame.addr();
        e.mem.set_f32(x + 0x30, 1.0);
        set_lanes(e, x + 0x40, forward);
        set_lanes(e, x + 0x50, up);
        set_lanes(e, x + 0x60, support);
        set_lanes(e, x + 0x70, velocity);
        set_lanes(e, x + 0x80, [direction[1], across, depth_axis, 0.0]);
        e.mem.set_f32(x + 0x90, limit);
        set_lanes(e, x + 0xa0, surface);
        e.call(CALCULATE_MOVEMENT, &args![x + 0x30, c + OUT_VELOCITY]);
        x87_quiet(e.mem.f32(x + 0x78))
    });
    if (e.mem.u32(c + FLAGS) >> 11) & 1 == 0 {
        e.mem.set_f32(c + OUT_VELOCITY + 8, old_z);
        let vector_at = e.vcall(c, 0x94, &args![]).u32();
        let gravity = f64::from(e.mem.f32(c + GRAVITY));
        let share = f64::from(e.mem.f32(c + SPEED_PCT));
        let scale = ((gravity * e.mem.f64(HALF_DOUBLE)) * share) as f32;
        let step = x87_quiet(e.mem.f32(c + STEP_DELTA_TIME));
        let vector = lanes(e, vector_at + 0x10);
        let out = lanes(e, c + OUT_VELOCITY);
        let added = [0, 1, 2, 3].map(|i| (scale * vector[i]) * step + out[i]);
        set_lanes(e, c + OUT_VELOCITY, added);
    }
    typed_call!(
        FAMILY,
        0x00c6_d5c0,
        super::character_controller::bhk_character_controller_apply_velocity_mod(e, Ptr::new(c))
    );
    let state = e.mem.u32(c + WANT_STATE);
    let flags = e.mem.u32(c + FLAGS);
    if state != 0xb && (state != 1 || (flags >> 10) & 1 != 0) {
        typed_call!(
            FAMILY,
            0x00c6_cba0,
            super::character_controller::bhk_character_controller_update_state(e, Ptr::new(c))
        );
    }
}

/// The projectile state's image constants: the floats -1e8, 50000.0 and 0.0, the vector whose
/// first lane is 0.0, and the class vtable the constructor stores.
const NEGATIVE_LIMIT: u32 = 0x0107_0218;
const SPEED_LIMIT: u32 = 0x0101_7130;
const PROJECTILE_ZERO: u32 = 0x0101_1d78;
const PROJECTILE_VECTOR: u32 = 0x010c_7160;
const VTABLE_CLASS: u32 = 0x010c_b344;

// Typed from 00cd3c80
/// `bhkCharacterStateProjectile::getType` (Xbox PDB): takes no arguments and returns 6.
pub fn bhk_character_state_projectile_get_type(_e: &mut Engine) -> u32 {
    6
}

// Typed from 00cd3c90
/// Unnamed (the constructor, `this` only): stores 1 in the 16-bit word at `+6` and the class
/// vtable at `+0`. Answers `this`.
pub fn fn_00cd3c90(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    this
}

// Typed from 00cd3cb0
/// `bhkCharacterStateProjectile::Update` (Xbox PDB), virtual `(this, controller)`; `this` is
/// not used. Offsets are those of the controller. The input record for `calculateMovement` is
/// built from: word 0 (1.0 when the first velocity float is below -1e8, in which case that
/// float is first set to 0.0; else the float at +0x534), the vectors at +0x4d0, +0x4c0
/// (twice), the velocity before the call, the lanes (+0x514, +0x510, +0x518, 0.0) of the
/// vector at +0x510, 50000.0 and the vector at +0x4a0. When the velocity float was not below
/// -1e8: if the gravity at +0x54c is above 0 the up vector is projected out of the velocity and
/// added back from the velocity before the call; then the position's third float
/// (`GetPosition_ov2`) is compared with +0x53c, and when above it the vector at +0x10 of what
/// virtual slot 0x94 answers (second of three calls) times the gravity times the step time is
/// added to the velocity. Finally, when the wanted state is not 0xB, `UpdateState` runs.
pub fn bhk_character_state_projectile_update(e: &mut Engine, _this: Ptr, controller: Ptr) {
    let c = controller.addr();
    let velocity_at = c + OUT_VELOCITY;
    let zero = e.global::<u32>(PROJECTILE_ZERO);
    let limit = x87_quiet(e.mem.f32(NEGATIVE_LIMIT));
    let first = e.mem.f32(velocity_at);
    let below_limit = limit > first;
    let forward = words(e, c + FORWARD_VEC);
    let up = words(e, c + UP_VEC);
    let first_word = if below_limit {
        e.mem.set_f32(velocity_at, 0.0);
        1.0f32.to_bits()
    } else {
        x87_quiet_bits(e.mem.u32(c + ACROBATICS))
    };
    let velocity_before = words(e, velocity_at);
    let direction = words(e, c + DIRECTION);
    let record_direction = [
        direction[1],
        x87_quiet_bits(direction[0]),
        x87_quiet_bits(direction[2]),
        zero,
    ];
    let speed = x87_quiet_bits(e.mem.u32(SPEED_LIMIT));
    let surface = words(e, c + SURFACE_VELOCITY);
    let before = e.with_stack(0x80, |e, record| {
        let r = record.addr();
        e.mem.set_u32(r, first_word);
        set_words(e, r + 0x10, forward);
        set_words(e, r + 0x20, up);
        set_words(e, r + 0x30, up);
        set_words(e, r + 0x40, velocity_before);
        set_words(e, r + 0x50, record_direction);
        e.mem.set_u32(r + 0x60, speed);
        set_words(e, r + 0x70, surface);
        e.call(CALCULATE_MOVEMENT, &args![r, velocity_at]);
        lanes(e, r + 0x40)
    });
    if !below_limit {
        let gravity = x87_quiet(e.mem.f32(c + GRAVITY));
        if 0.0 < gravity {
            let normal = lanes(e, c + UP_VEC);
            let velocity = lanes(e, velocity_at);
            let product = [0, 1, 2, 3].map(|i| normal[i] * velocity[i]);
            let target = e.mem.f32(PROJECTILE_VECTOR);
            let gap = target - sum_of_lanes(product);
            let moved = [0, 1, 2, 3].map(|i| gap * normal[i] + velocity[i]);
            set_lanes(e, velocity_at, moved);
            let normal = lanes(e, c + UP_VEC);
            let product = [0, 1, 2, 3].map(|i| normal[i] * before[i]);
            let along = sum_of_lanes(product);
            let velocity = lanes(e, velocity_at);
            let restored = [0, 1, 2, 3].map(|i| along * normal[i] + velocity[i]);
            set_lanes(e, velocity_at, restored);
        }
        let position_height = e.with_stack(0x10, |e, position| {
            e.call(GET_POSITION, &args![controller, position]);
            x87_quiet(e.mem.f32(position.addr() + 8))
        });
        let bound = x87_quiet(e.mem.f32(c + 0x53c));
        if bound < position_height {
            e.vcall(c, 0x94, &args![]);
            let second = e.vcall(c, 0x94, &args![]).u32();
            let vector = lanes(e, second + 0x10);
            e.vcall(c, 0x94, &args![]);
            let step = x87_quiet(e.mem.f32(c + STEP_DELTA_TIME));
            let velocity = lanes(e, velocity_at);
            let moved = [0, 1, 2, 3].map(|i| (gravity * vector[i]) * step + velocity[i]);
            set_lanes(e, velocity_at, moved);
        }
    }
    if e.mem.u32(c + WANT_STATE) != 0xb {
        typed_call!(
            FAMILY,
            0x00c6_cba0,
            super::character_controller::bhk_character_controller_update_state(e, Ptr::new(c))
        );
    }
}

/// The swimming state's image constants: the movement limit, `0.5` as a `float` and as a
/// `double`, the water bound factor pair, and the global zero vector (`01267e30`).
const SWIM_MOVEMENT_LIMIT: u32 = 0x0101_6410;
const SWIM_HALF: u32 = 0x0101_6248;
const SWIM_HALF_DOUBLE: u32 = 0x0101_1588;
const WATER_FACTOR: u32 = 0x0126_86e0;
const WATER_FACTOR_SCALE: u32 = 0x0102_0758;
/// `hkpCharacterProxy::getPosition` (`00cac910`).
const GET_PROXY_POSITION: u32 = 0x00ca_c910;

/// `OutVelocity += (gravity * vector) * step` with the step already signed.
fn add_gravity(e: &mut Engine, c: u32, vector: [f32; 4], step: f32) {
    let gravity = x87_quiet(e.mem.f32(c + GRAVITY));
    let out = lanes(e, c + OUT_VELOCITY);
    let moved = [0, 1, 2, 3].map(|i| (gravity * vector[i]) * step + out[i]);
    set_lanes(e, c + OUT_VELOCITY, moved);
}

// Typed from 00cd44e0
/// `bhkCharacterStateSwimming::Update` (Xbox PDB), virtual `(this, controller)`; `this` is
/// not read. Runs `calculateMovement` (`00d6aef0`) on a local input record (speed 1, the
/// forward and up vectors, the support normal when flag bit 8 is set or the up vector, the old
/// velocity, the direction as `(y, x, z, 0)`, the limit constant and the surface velocity),
/// then measures the depth of the proxy's position below `RotCenter.z` (plus a share of the
/// height at +0x564 when +0x560 is at least 0.5), sets flag 0x400 and, by comparing the depth
/// with the float at +0x53c, either updates the state, zeroes an upward velocity, or adds
/// `gravity * vector * step time` to `OutVelocity` (the vector at +0x10 of virtual slot 0x94,
/// second call; the last case uses a negated step). Ends with `ApplyVelocityMod` and a state
/// update when the wanted state is 0.
pub fn bhk_character_state_swimming_update(e: &mut Engine, _unused_0: Ptr, controller: Ptr) {
    let c = controller.addr();
    let flags = e.mem.u32(c + FLAGS);
    let forward = lanes(e, c + FORWARD_VEC);
    let up = lanes(e, c + UP_VEC);
    let velocity = lanes(e, c + OUT_VELOCITY);
    let direction = lanes(e, c + DIRECTION);
    let surface = lanes(e, c + SURFACE_VELOCITY);
    let across = x87_quiet(direction[0]);
    let depth_axis = x87_quiet(direction[2]);
    let limit = x87_quiet(e.mem.f32(SWIM_MOVEMENT_LIMIT));
    let support = if (flags >> 8) & 1 != 0 {
        lanes(e, c + SUPPORT_NORM)
    } else {
        up
    };
    e.with_stack(0xb0, |e, frame| {
        let x = frame.addr();
        e.mem.set_f32(x + 0x30, 1.0);
        set_lanes(e, x + 0x40, forward);
        set_lanes(e, x + 0x50, up);
        set_lanes(e, x + 0x60, support);
        set_lanes(e, x + 0x70, velocity);
        set_lanes(e, x + 0x80, [direction[1], across, depth_axis, 0.0]);
        e.mem.set_f32(x + 0x90, limit);
        set_lanes(e, x + 0xa0, surface);
        e.call(CALCULATE_MOVEMENT, &args![x + 0x30, c + OUT_VELOCITY]);
    });
    let proxy = e.mem.u32(c + PHK_OBJECT);
    let mut position_at = ZERO_VECTOR;
    if proxy != 0 {
        e.call(UN_MARK_READ, &args![controller]);
        position_at = e.call(GET_PROXY_POSITION, &args![proxy]).u32();
        e.call(UN_MARK_READ, &args![controller]);
    }
    let height = e.mem.f32(position_at + 8);
    let rotation_centre = e.mem.f32(c + 0x578);
    let mut depth = (f64::from(height) - f64::from(rotation_centre)) as f32;
    let half = e.mem.f32(SWIM_HALF);
    let share = e.mem.f32(c + 0x560);
    if f64::from(half) <= f64::from(share) {
        let actor = f64::from(e.mem.f32(c + 0x564));
        let part = (actor * e.mem.f64(SWIM_HALF_DOUBLE)) * f64::from(share);
        depth = (part + f64::from(depth)) as f32;
    }
    e.vcall(c, 0x94, &args![]);
    let second = e.vcall(c, 0x94, &args![]).u32();
    let vector = lanes(e, second + 0x10);
    e.vcall(c, 0x94, &args![]);
    let flags = e.mem.u32(c + FLAGS);
    e.mem.set_u32(c + FLAGS, flags | 0x400);
    let water = e.mem.f32(c + 0x53c);
    let step = x87_quiet(e.mem.f32(c + STEP_DELTA_TIME));
    if f64::from(water) < f64::from(depth) {
        if e.mem.u32(c + WANT_STATE) == 1 {
            typed_call!(
                FAMILY,
                0x00c6_cba0,
                super::character_controller::bhk_character_controller_update_state(e, Ptr::new(c))
            );
        } else {
            let rising = e.mem.f32(c + OUT_VELOCITY + 8);
            if 0.0 < f64::from(rising) {
                e.mem.set_f32(c + OUT_VELOCITY + 8, 0.0);
            }
            add_gravity(e, c, vector, step);
        }
    } else {
        let narrow = f64::from(half) > f64::from(share);
        if !narrow {
            let gravity_is_one = f64::from(e.mem.f32(c + GRAVITY)) == 1.0;
            let flags = e.mem.u32(c + FLAGS);
            if !gravity_is_one && (flags >> 8) & 1 == 0 && (flags >> 9) & 1 == 0 {
                add_gravity(e, c, vector, step);
            }
        } else if e.mem.u32(c + WANT_STATE) == 1 && (e.mem.u32(c + FLAGS) >> 10) & 1 != 0 {
            typed_call!(
                FAMILY,
                0x00c6_cba0,
                super::character_controller::bhk_character_controller_update_state(e, Ptr::new(c))
            );
        } else {
            let factor = e.mem.f32(WATER_FACTOR);
            let bound = (f64::from(factor) * e.mem.f64(WATER_FACTOR_SCALE)) as f32;
            let lower = f64::from(water) - f64::from(bound);
            if lower > f64::from(depth) {
                add_gravity(e, c, vector, -step);
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00c6_d5c0,
        super::character_controller::bhk_character_controller_apply_velocity_mod(e, Ptr::new(c))
    );
    if e.mem.u32(c + WANT_STATE) == 0 {
        typed_call!(
            FAMILY,
            0x00c6_cba0,
            super::character_controller::bhk_character_controller_update_state(e, Ptr::new(c))
        );
    }
}
