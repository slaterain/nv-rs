//! The frame's image-space update: `Main::OnIdle_UpdateImageSpace` (`0086fd90`) and what it runs,
//! the running image-space modifier instances' expiry and apply (`ImageSpaceModifierInstance*`),
//! the modifier forms' push of their interpolated values (`TESImageSpaceModifier`), and the
//! image-space manager's per-frame steps and the setters and adders the values go through. See the
//! family's documentation ([`super`]) for the rules.
//!
//! **Floats.** A sum, difference, product or quotient the exe computes and stores goes through the
//! x87 helpers (`x87_mul_store32` and the rest) at the running thread's precision: on main (24-bit)
//! a product or quotient below the float's normal range is rounded twice, and a NaN pair keeps
//! the x87's choice of payload, as the exe does; the table's steps kept on the x87 stack (a
//! product added, a difference times the factor) too. An elapsed time compared and a difference
//! divided run over [`Real`] at the running thread's precision. A float the exe only copies
//! (`FLD`/`FSTP`) is quieted as the x87 does.

use super::FAMILY;
use crate::native::{float_precision, Real};
use crate::{animation, crt, dispatch, extra_data, pathing};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_mul_store32, x87_quiet_bits, x87_store32,
    x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The image-space manager (`004e3270` answers the word at `011f91ac`).
const MANAGER: u32 = 0x011f_91ac;
/// The game's clock (`011c96fc`, `00529990` loads it) and the frame timer (`011f6394`, its seconds
/// at +0xc: `0084d030`).
const CLOCK: u32 = 0x011c_96fc;
const FRAME_TIMER: u32 = 0x011f_6394;
/// `TES` (`011dea10`) and its list of running instances (+0x6c, `0043b5d0`).
const TES_OBJECT: u32 = 0x011d_ea10;
const TES_INSTANCES: u32 = 0x6c;
/// The byte `0086ff40` answers: whether the running instances apply.
const APPLY_ENABLED: u32 = 0x0118_abb0;
/// The doubles 0.0, 1.0 and -10000.0 the exe compares with.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const NOT_STARTED: u32 = 0x0102_d268;
/// The thread block's allocation context word (+0x2b4) the manager's entry points set to 0x27.
const TLS_CONTEXT: u32 = 0x2b4;
const CONTEXT_IMAGE_SPACE: u32 = 0x27;
/// The manager's effect array (its element block at +8).
const EFFECTS: u32 = 8;

/// An instance's class bodies: the form's and the temporary's expiry (slot 0x8c), the form's, depth
/// of field's, radial blur's and depth radial blur's apply (slot 0x90).
const SLOT_EXPIRED: u32 = 0x8c;
const SLOT_APPLY: u32 = 0x90;
const FORM_IS_EXPIRED: u32 = 0x0052_97b0;
const TEMP_IS_EXPIRED: u32 = 0x0052_a920;
const FORM_APPLY: u32 = 0x0052_97e0;
const DOF_APPLY: u32 = 0x0052_a060;
const RB_APPLY: u32 = 0x0052_a330;
const DRB_APPLY: u32 = 0x0052_a670;
/// An instance's weather byte (+8), strength (+0xc), target (+0x10, an `NiPointer`) and start time
/// (+0x14); a form instance's modifier (+0x1c), last modifier (+0x20), last strength (+0x24), last
/// target (+0x28) and transition time (+0x2c); a temporary's duration (+0x1c).
const I_WEATHER: u32 = 0x8;
const I_STRENGTH: u32 = 0xc;
const I_TARGET: u32 = 0x10;
const I_START: u32 = 0x14;
const F_MODIFIER: u32 = 0x1c;
const F_LAST_MODIFIER: u32 = 0x20;
const F_LAST_STRENGTH: u32 = 0x24;
const F_LAST_TARGET: u32 = 0x28;
const F_TRANSITION: u32 = 0x2c;
const T_DURATION: u32 = 0x1c;
/// The target's bound refresh (slot 0xbc) before its world bound is read.
const SLOT_TARGET_PREPARE: u32 = 0xbc;

/// The modifier's blend of two forms and the manager's requests with a target: by address.
const MODIFIER_BLEND: u32 = 0x0053_2220;
const MANAGER_DOF_WITH_TARGET: u32 = 0x00b8_b8d0;
const MANAGER_RB_WITH_TARGET: u32 = 0x00b8_b760;
const MANAGER_DRB_WITH_TARGET: u32 = 0x00b8_b7d0;
/// The removal of an instance that ran out: its `NiPointer`'s construction, the list's removal and
/// xNVSE's `OnRemoveIMOD` seam at that call (`0086fe75`).
const POINTER_NEW: u32 = 0x0063_3c90;
const SEAM_REMOVE_IMOD: u32 = 0x0086_fe75;

/// The interpolators' value slots: a float's (0x9c, `NiFloatInterpolator::Update` `00a3c6d0`, the
/// animation family's) and a colour's (0x90, by address).
const SLOT_FLOAT_VALUE: u32 = 0x9c;
const SLOT_COLOR_VALUE: u32 = 0x90;
const FLOAT_INTERPOLATOR_UPDATE: u32 = 0x00a3_c6d0;
/// A modifier's start-time byte (+0x20) and length (+0x24); its 21 pairs of float interpolators
/// (+0x114, 0x30 apart, the second 0x18 into each), its two colour interpolators (+0x534, +0x558),
/// its point (+0xec) and its pair flag (+0x101); the clamp of the first value (`01018f98`).
const M_TIMED: u32 = 0x20;
const M_LENGTH: u32 = 0x24;
const M_PAIRS: u32 = 0x114;
const M_COLORS: [u32; 2] = [0x534, 0x558];
const M_POINT: u32 = 0xec;
const M_USE_BOUND: u32 = 0xe8;
const M_USE_PAIR_BOUND: u32 = 0x100;
const M_PAIR_FLAG: u32 = 0x101;
const FIRST_VALUE_LIMIT: u32 = 0x0101_8f98;
const POINT_HALF: u32 = 0x0101_6248;
/// The single interpolators after the pairs and the frame slot (below the frame's top) each one's
/// value goes to, in the order the exe asks them.
const SINGLES: [(u32, u32); 11] = [
    (0x504, 0x04),
    (0x51c, 0x30),
    (0x57c, 0x2c),
    (0x594, 0x38),
    (0x5ac, 0x40),
    (0x5c4, 0x44),
    (0x5dc, 0x24),
    (0x5f4, 0x18),
    (0x60c, 0x28),
    (0x624, 0x34),
    (0x63c, 0x48),
];
/// The pushers' frame (0x90 bytes, as the exe's: what the manager's calls are handed lies at the
/// exe's places in it).
const FRAME: u32 = 0x90;
/// The modifier's scale of its point into a local (`004a4f40`) and the world bound reader's leaf.
const SCALE_INTO: u32 = 0x004a_4f40;
/// The manager's effect set-ups `00b8d020` runs on effect 4: the alternative is by address.
const EFFECT_SET_UP_ALTERNATIVE: u32 = 0x00b8_bc80;

/// A float's bits as the x87 leaves them after `FLD`/`FSTP`.
#[inline]
fn quiet(bits: u32) -> u32 {
    x87_quiet_bits(bits)
}

/// The float at `at` as an `f32` the exe compares: exact for every float.
#[inline]
fn float(e: &Engine, at: u32) -> f32 {
    f32::from_bits(e.mem.u32(at))
}

/// `FLD dword a; FMUL dword b; FSTP dword` (see the module's note on floats).
#[inline]
fn mul(a: u32, b: u32) -> u32 {
    x87_mul_store32(a, b)
}

/// `FLD dword a; FADD dword b; FSTP dword` (a NaN pair keeps the x87's choice of payload).
#[inline]
fn add(a: u32, b: u32) -> u32 {
    x87_store32(x87_add(x87_load32(a), x87_m32(b)))
}

/// `FLD dword a; FSUB dword b; FSTP dword`.
#[inline]
fn sub(a: u32, b: u32) -> u32 {
    x87_store32(x87_sub(x87_load32(a), x87_m32(b)))
}

/// `FLD dword a; FDIV dword b; FSTP dword`, at the running thread's precision.
#[inline]
fn div(a: u32, b: u32) -> u32 {
    x87_store32(x87_div(x87_load32(a), x87_m32(b)))
}

/// `a * b + c` kept on the x87 stack (`FLD a; FLD b; FMULP; FADD dword c`), stored as a float.
fn product_plus(a: u32, b: u32, c: u32) -> u32 {
    x87_store32(x87_add(x87_mul(x87_load32(a), x87_load32(b)), x87_m32(c)))
}

/// `a - b * c` kept on the x87 stack (`FLD a; FLD b; FMUL dword c; FSUBP`), stored as a float.
fn minus_product(a: u32, b: u32, c: u32) -> u32 {
    x87_store32(x87_sub(x87_load32(a), x87_mul(x87_load32(b), x87_m32(c))))
}

/// `(a - b) / c` kept on the x87 stack, stored as a float.
fn difference_over(a: u32, b: u32, c: u32) -> u32 {
    fn at<R: Real>(a: u32, b: u32, c: u32) -> u32 {
        ((R::load(a) - R::load(b)) / R::load(c)).store()
    }
    if float_precision() {
        at::<f32>(a, b, c)
    } else {
        at::<f64>(a, b, c)
    }
}

/// Whether `value < from - less`, the difference kept on the x87 stack (`FCOMPP`, `TEST AH,5`).
fn below_difference(value: u32, from: u32, less: u32) -> bool {
    fn at<R: Real>(value: u32, from: u32, less: u32) -> bool {
        R::load(value) < R::load(from) - R::load(less)
    }
    if float_precision() {
        at::<f32>(value, from, less)
    } else {
        at::<f64>(value, from, less)
    }
}

/// Whether a float is above the double (`FCOMP`, `TEST AH,0x41`: false for a NaN).
#[inline]
fn positive(value: f32, than: f64) -> bool {
    f64::from(value) > than
}

/// Whether `field < value` (`FCOMP`, `TEST AH,5`: false for a NaN).
#[inline]
fn below(field: f32, value: f32) -> bool {
    field < value
}

/// The manager, as `004e3270` answers it.
#[inline]
fn manager(e: &Engine) -> u32 {
    e.mem.u32(MANAGER)
}

/// The manager's entry guard: the thread block's context word kept, 0x27 while `body` runs.
fn in_context<R>(e: &mut Engine, body: impl FnOnce(&mut Engine) -> R) -> R {
    let at = e.tls().wrapping_add(TLS_CONTEXT);
    let saved = e.mem.u32(at);
    e.mem.set_u32(at, CONTEXT_IMAGE_SPACE);
    let result = body(e);
    e.mem.set_u32(at, saved);
    result
}

// Typed from 0086fd90
/// `Main::OnIdle_UpdateImageSpace` (Xbox PDB; `thiscall(main, running)`, `ret 4`): the manager's
/// frame starts (`00b8b500`, `00b8b9a0`), the shader time takes the frame's seconds while `running`
/// ([`add_shader_time`]), then the running instances' list (`TES` +0x6c): one that ran out (its
/// slot 0x8c) leaves the list through a held pointer (`00633c90`, the removal `00631620` with
/// xNVSE's `OnRemoveIMOD` seam at it, the pointer's release), the next item then taking its node;
/// else, while instances apply (`0118abb0`), it applies (slot 0x90). Every fourth weather instance
/// settles the manager's values (`00b8ccb0`), resetting their blend first (`00b8aea0`) while no
/// weather instance with a positive strength applied this frame; the manager finishes (`00b8d020`,
/// `00b8b440` with 0).
pub fn update_image_space(e: &mut Engine, _this: u32, running: u8) {
    let m = manager(e);
    typed_call!(FAMILY, 0x00b8_b500, manager_start_frame(e, m));
    let m = manager(e);
    typed_call!(FAMILY, 0x00b8_b9a0, manager_reset_values(e, m));
    if running != 0 {
        let seconds = f32::from_bits(quiet(e.mem.u32(FRAME_TIMER.wrapping_add(0xc))));
        typed_call!(FAMILY, 0x0086_ff50, add_shader_time(e, seconds));
    }
    let mut node = e.mem.u32(TES_OBJECT).wrapping_add(TES_INSTANCES);
    let mut counted = 0u32;
    let mut positive = 0u32;
    while node != 0 {
        let item = e.mem.u32(node);
        if item != 0 {
            if e.mem.u8(item.wrapping_add(I_WEATHER)) != 0 {
                counted += 1;
            }
            if instance_expired(e, item) {
                e.with_stack(4, |e, pointer| {
                    e.call(POINTER_NEW, &args![pointer, item]);
                    e.site(SEAM_REMOVE_IMOD, &[item]);
                    typed_call!(
                        pathing::FAMILY,
                        0x0063_1620,
                        pathing::obstacle_containers::ni_pointer_list_remove(
                            e,
                            Ptr::new(node),
                            pointer
                        )
                    );
                    typed_call!(
                        dispatch::FAMILY,
                        0x0045_cec0,
                        dispatch::refs::release_held(e, pointer)
                    );
                });
                continue;
            }
            if e.mem.u8(APPLY_ENABLED) != 0 {
                instance_apply(e, item);
                let strength = float(e, item.wrapping_add(I_STRENGTH));
                if f64::from(strength) > e.mem.f64(ZERO_DOUBLE)
                    && e.mem.u8(item.wrapping_add(I_WEATHER)) != 0
                {
                    positive += 1;
                }
            }
        }
        node = e.mem.u32(node.wrapping_add(4));
        if counted == 4 {
            if positive == 0 {
                let m = manager(e);
                typed_call!(FAMILY, 0x00b8_aea0, manager_reset_blend(e, m));
            }
            let m = manager(e);
            typed_call!(FAMILY, 0x00b8_ccb0, manager_settle(e, m));
            counted = 0;
        }
    }
    let m = manager(e);
    typed_call!(FAMILY, 0x00b8_d020, manager_hand_out(e, m));
    let m = manager(e);
    typed_call!(FAMILY, 0x00b8_b440, manager_set_globals(e, m, 0));
}

/// An instance's expiry: its class's body as a typed call, any other through the slot.
fn instance_expired(e: &mut Engine, item: u32) -> bool {
    match crate::slot_target(e, item, SLOT_EXPIRED) {
        FORM_IS_EXPIRED => typed_call!(FAMILY, 0x0052_97b0, form_instance_expired(e, item)),
        TEMP_IS_EXPIRED => typed_call!(FAMILY, 0x0052_a920, temp_instance_expired(e, item)),
        _ => e.vcall(item, SLOT_EXPIRED, &args![]).u8() != 0,
    }
}

/// An instance's apply: its class's body as a typed call, any other through the slot.
fn instance_apply(e: &mut Engine, item: u32) {
    match crate::slot_target(e, item, SLOT_APPLY) {
        FORM_APPLY => typed_call!(FAMILY, 0x0052_97e0, form_instance_apply(e, item)),
        DOF_APPLY => typed_call!(FAMILY, 0x0052_a060, dof_apply(e, item)),
        RB_APPLY => typed_call!(FAMILY, 0x0052_a330, rb_apply(e, item)),
        DRB_APPLY => typed_call!(FAMILY, 0x0052_a670, drb_apply(e, item)),
        _ => {
            e.vcall(item, SLOT_APPLY, &args![]);
        }
    }
}

// Typed from 0086ff40
/// Whether the running instances apply: the byte at `0118abb0`.
pub fn instances_apply(e: &mut Engine) -> u8 {
    e.mem.u8(APPLY_ENABLED)
}

// Typed from 0086ff50
/// `cdecl(seconds)`: adds the seconds to the clock (`011c96fc`).
pub fn add_shader_time(e: &mut Engine, seconds: f32) {
    let total = add(e.mem.u32(CLOCK), seconds.to_bits());
    e.mem.set_u32(CLOCK, total);
}

// Typed from 004e3270
/// The image-space manager: the word at `011f91ac`.
pub fn image_space_manager(e: &mut Engine) -> u32 {
    manager(e)
}

// Typed from 00529990
/// The clock (`011c96fc`) as `FLD dword` puts it in ST0.
pub fn clock(e: &mut Engine) -> f64 {
    f64::from(f32::from_bits(quiet(e.mem.u32(CLOCK))))
}

/// The start time the exe fixes before applying: below -10000.0 (not started yet) it becomes the
/// clock.
fn fix_start(e: &mut Engine, item: u32) {
    let at = item.wrapping_add(I_START);
    if f64::from(float(e, at)) < e.mem.f64(NOT_STARTED) {
        let now = quiet(e.mem.u32(CLOCK));
        e.mem.set_u32(at, now);
    }
}

// Typed from 005297b0
/// `ImageSpaceModifierInstanceForm::IsExpired` (Xbox PDB): its modifier's expiry from its start
/// time ([`modifier_is_expired`]); false without a modifier.
pub fn form_instance_expired(e: &mut Engine, this: u32) -> bool {
    let modifier = e.mem.u32(this.wrapping_add(F_MODIFIER));
    if modifier == 0 {
        return false;
    }
    let start = f32::from_bits(quiet(e.mem.u32(this.wrapping_add(I_START))));
    typed_call!(FAMILY, 0x0053_16c0, modifier_is_expired(e, modifier, start))
}

// Typed from 0052a920
/// `ImageSpaceModifierInstanceTemp::IsExpired` (Xbox PDB): with a duration (not 0.0; a NaN counts
/// as one), whether it is below the time since the start (the difference on the x87 stack).
pub fn temp_instance_expired(e: &mut Engine, this: u32) -> bool {
    let duration = e.mem.u32(this.wrapping_add(T_DURATION));
    if f64::from(f32::from_bits(duration)) == e.mem.f64(ZERO_DOUBLE) {
        return false;
    }
    let now = quiet(e.mem.u32(CLOCK));
    let start = e.mem.u32(this.wrapping_add(I_START));
    below_difference(duration, now, start)
}

// Typed from 005297e0
/// `ImageSpaceModifierInstanceForm::Apply` (Xbox PDB): while the strength or the last strength is
/// above 0.0 and there is a modifier, the start time fixed; with a last modifier, the position in
/// the transition `(clock - start) / transition` (stored as a float): below 1.0 the two modifiers
/// blend (`00532220`, by address), else the last modifier is dropped (its strength 0.0). The
/// modifier alone pushes its values as weather ([`modifier_add_values`]) or with the target
/// ([`modifier_set_values`]).
pub fn form_instance_apply(e: &mut Engine, this: u32) {
    let zero = e.mem.f64(ZERO_DOUBLE);
    if !positive(float(e, this.wrapping_add(I_STRENGTH)), zero)
        && !positive(float(e, this.wrapping_add(F_LAST_STRENGTH)), zero)
    {
        return;
    }
    if e.mem.u32(this.wrapping_add(F_MODIFIER)) == 0 {
        return;
    }
    fix_start(e, this);
    if e.mem.u32(this.wrapping_add(F_LAST_MODIFIER)) != 0 {
        let now = quiet(e.mem.u32(CLOCK));
        let start = e.mem.u32(this.wrapping_add(I_START));
        let transition = e.mem.u32(this.wrapping_add(F_TRANSITION));
        let position = difference_over(now, start, transition);
        if f64::from(f32::from_bits(position)) < e.mem.f64(ONE_DOUBLE) {
            let target = e.mem.u32(this.wrapping_add(I_TARGET));
            let last_target = e.mem.u32(this.wrapping_add(F_LAST_TARGET));
            let strength = quiet(e.mem.u32(this.wrapping_add(I_STRENGTH)));
            let last_strength = quiet(e.mem.u32(this.wrapping_add(F_LAST_STRENGTH)));
            let modifier = e.mem.u32(this.wrapping_add(F_MODIFIER));
            let last_modifier = e.mem.u32(this.wrapping_add(F_LAST_MODIFIER));
            e.call(
                MODIFIER_BLEND,
                &args![
                    quiet(position),
                    last_modifier,
                    modifier,
                    last_strength,
                    strength,
                    last_target,
                    target
                ],
            );
            return;
        }
        e.mem.set_u32(this.wrapping_add(F_LAST_MODIFIER), 0);
        e.mem.set_u32(this.wrapping_add(F_LAST_STRENGTH), 0);
    }
    let modifier = e.mem.u32(this.wrapping_add(F_MODIFIER));
    if e.mem.u8(this.wrapping_add(I_WEATHER)) != 0 {
        let strength = f32::from_bits(quiet(e.mem.u32(this.wrapping_add(I_STRENGTH))));
        let start = f32::from_bits(quiet(e.mem.u32(this.wrapping_add(I_START))));
        typed_call!(
            FAMILY,
            0x0053_1d20,
            modifier_add_values(e, modifier, start, strength)
        );
    } else {
        let target = e.mem.u32(this.wrapping_add(I_TARGET));
        let strength = f32::from_bits(quiet(e.mem.u32(this.wrapping_add(I_STRENGTH))));
        let start = f32::from_bits(quiet(e.mem.u32(this.wrapping_add(I_START))));
        typed_call!(
            FAMILY,
            0x0053_1720,
            modifier_set_values(e, modifier, start, strength, target)
        );
    }
}

/// The start of the temporary instances' apply: false unless the strength is above 0.0; then the
/// start time fixed.
fn temp_apply_starts(e: &mut Engine, this: u32) -> bool {
    if !positive(
        float(e, this.wrapping_add(I_STRENGTH)),
        e.mem.f64(ZERO_DOUBLE),
    ) {
        return false;
    }
    fix_start(e, this);
    true
}

/// The target's world bound after its slot 0xbc, when the instance has a target (`NiPointer` at
/// +0x10, read again after the slot).
fn target_bound(e: &mut Engine, this: u32) -> Option<u32> {
    let target = e.mem.u32(this.wrapping_add(I_TARGET));
    if target == 0 {
        return None;
    }
    e.vcall(target, SLOT_TARGET_PREPARE, &args![]);
    let target = e.mem.u32(this.wrapping_add(I_TARGET));
    Some(typed_call!(
        leaf::FAMILY,
        0x0043_d450,
        leaf::world_bound(e, target)
    ))
}

/// The float at `this + offset`, copied as the exe pushes it.
#[inline]
fn pushed(e: &Engine, this: u32, offset: u32) -> u32 {
    quiet(e.mem.u32(this.wrapping_add(offset)))
}

// Typed from 0052a060
/// `ImageSpaceModifierInstanceDOF::Apply` (Xbox PDB): with a positive strength, the depth of field
/// request: with a target, its bound to `00b8b8d0` (by address) with the strength, mode (+0x2c) and
/// mask (+0x28); without, [`manager_dof`] with those and the distance (+0x20) and range (+0x24).
pub fn dof_apply(e: &mut Engine, this: u32) {
    if !temp_apply_starts(e, this) {
        return;
    }
    let m = manager(e);
    if let Some(bound) = target_bound(e, this) {
        let mask = pushed(e, this, 0x28);
        let mode = e.mem.u32(this.wrapping_add(0x2c));
        let strength = pushed(e, this, I_STRENGTH);
        e.call(
            MANAGER_DOF_WITH_TARGET,
            &args![m, strength, mode, mask, bound],
        );
    } else {
        let range = pushed(e, this, 0x24);
        let distance = pushed(e, this, 0x20);
        let mask = pushed(e, this, 0x28);
        let mode = e.mem.u32(this.wrapping_add(0x2c));
        let strength = pushed(e, this, I_STRENGTH);
        let f = f32::from_bits;
        typed_call!(
            FAMILY,
            0x00b8_b0d0,
            manager_dof(e, m, f(strength), mode, f(mask), f(distance), f(range))
        );
    }
}

// Typed from 0052a330
/// `ImageSpaceModifierInstanceRB::Apply` (Xbox PDB): with a positive strength, the radial blur
/// request (rampup +0x20, start +0x24, rampdown +0x28, down start +0x2c): with a target, its bound
/// to `00b8b760` (by address); without, [`manager_radial_blur`] with the centre (+0x30).
pub fn rb_apply(e: &mut Engine, this: u32) {
    if !temp_apply_starts(e, this) {
        return;
    }
    let m = manager(e);
    let bound = target_bound(e, this);
    let down_start = pushed(e, this, 0x2c);
    let rampdown = pushed(e, this, 0x28);
    let start = pushed(e, this, 0x24);
    let rampup = pushed(e, this, 0x20);
    let strength = pushed(e, this, I_STRENGTH);
    if let Some(bound) = bound {
        e.call(
            MANAGER_RB_WITH_TARGET,
            &args![m, strength, rampup, start, rampdown, down_start, bound],
        );
    } else {
        let f = f32::from_bits;
        typed_call!(
            FAMILY,
            0x00b8_b000,
            manager_radial_blur(
                e,
                m,
                f(strength),
                f(rampup),
                f(start),
                f(rampdown),
                f(down_start),
                this.wrapping_add(0x30)
            )
        );
    }
}

// Typed from 0052a670
/// `ImageSpaceModifierInstanceDRB::Apply` (Xbox PDB): with a positive strength, the depth radial
/// blur request (rampup +0x20, start +0x24, mode +0x40): with a target, its bound to `00b8b7d0` (by
/// address); without, [`manager_depth_radial_blur`] with the distance (+0x38), range (+0x3c) and
/// centre (+0x30).
pub fn drb_apply(e: &mut Engine, this: u32) {
    if !temp_apply_starts(e, this) {
        return;
    }
    let m = manager(e);
    if let Some(bound) = target_bound(e, this) {
        let start = pushed(e, this, 0x24);
        let rampup = pushed(e, this, 0x20);
        let mode = e.mem.u32(this.wrapping_add(0x40));
        let strength = pushed(e, this, I_STRENGTH);
        e.call(
            MANAGER_DRB_WITH_TARGET,
            &args![m, strength, mode, rampup, start, bound],
        );
    } else {
        let start = pushed(e, this, 0x24);
        let rampup = pushed(e, this, 0x20);
        let range = pushed(e, this, 0x3c);
        let distance = pushed(e, this, 0x38);
        let mode = e.mem.u32(this.wrapping_add(0x40));
        let strength = pushed(e, this, I_STRENGTH);
        typed_call!(
            FAMILY,
            0x00b8_b060,
            manager_depth_radial_blur(
                e,
                m,
                strength,
                mode,
                distance,
                range,
                rampup,
                start,
                this.wrapping_add(0x30)
            )
        );
    }
}

// Typed from 005316c0
/// `TESImageSpaceModifier::IsExpired(start)` (Xbox PDB; `thiscall`, `ret 4`): false unless timed
/// (+0x20) and `start` is not below -10000.0 (a NaN goes on); then whether the length (+0x24) is
/// below the clock less `start` (the difference on the x87 stack).
pub fn modifier_is_expired(e: &mut Engine, this: u32, start: f32) -> bool {
    if e.mem.u8(this.wrapping_add(M_TIMED)) == 0 {
        return false;
    }
    if f64::from(start) < e.mem.f64(NOT_STARTED) {
        return false;
    }
    let length = e.mem.u32(this.wrapping_add(M_LENGTH));
    below_difference(length, e.mem.u32(CLOCK), start.to_bits())
}

/// The modifier's position: `(clock - start) / length` when timed, else 0.0, stored as a float.
fn modifier_position(e: &Engine, this: u32, start: u32) -> u32 {
    if e.mem.u8(this.wrapping_add(M_TIMED)) == 0 {
        return 0;
    }
    difference_over(
        e.mem.u32(CLOCK),
        start,
        e.mem.u32(this.wrapping_add(M_LENGTH)),
    )
}

/// A float interpolator's value at `t` into `out` (slot 0x9c with `(t, 0, out)`): the typed
/// `NiFloatInterpolator::Update` when the slot holds it, any other through the slot.
fn float_value(e: &mut Engine, object: u32, t: u32, out: u32) {
    if crate::slot_target(e, object, SLOT_FLOAT_VALUE) == FLOAT_INTERPOLATOR_UPDATE {
        typed_call!(
            animation::FAMILY,
            0x00a3_c6d0,
            animation::interp::float_update(
                e,
                Ptr::new(object),
                f32::from_bits(t),
                0,
                Ptr::new(out)
            )
        );
    } else {
        e.vcall(object, SLOT_FLOAT_VALUE, &args![t, 0u32, out]);
    }
}

/// The pushers' 21 pairs: both of each asked at `t`, then the pair goes to the manager's `table`
/// call: pairs 0-13 as kind 1, 14-16 as kind 0, 17-20 as kind 3 (their index in the kind), with
/// `scale`.
fn push_pairs(e: &mut Engine, this: u32, frame: u32, t: u32, m: u32, scale: u32, set: bool) {
    let buffer = frame + FRAME - 0x20;
    for index in 0..0x15u32 {
        for half in 0..2u32 {
            let object = this.wrapping_add(M_PAIRS + index * 0x30 + half * 0x18);
            float_value(e, object, t, buffer + 4 * half);
        }
        let (kind, slot) = match index {
            0..=0xd => (1, index),
            0xe..=0x10 => (0, index - 0xe),
            _ => (3, index - 0x11),
        };
        let pair = Ptr::new(buffer);
        let scale = f32::from_bits(quiet(scale));
        if set {
            typed_call!(
                FAMILY,
                0x00b8_cb30,
                manager_set_table(e, m, kind, slot, pair, scale)
            );
        } else {
            typed_call!(
                FAMILY,
                0x00b8_cc20,
                manager_add_table(e, m, kind, slot, pair, scale)
            );
        }
    }
}

/// The eleven single interpolators asked at `t` into the frame.
fn push_singles(e: &mut Engine, this: u32, frame: u32, t: u32) {
    for (offset, slot) in SINGLES {
        float_value(e, this.wrapping_add(offset), t, frame + FRAME - slot);
    }
}

/// A colour of four zero floats at `at` (`00414430`, the extra data family's).
fn zero_color(e: &mut Engine, at: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_4430,
        extra_data::records::color_new(e, at, 0.0, 0.0, 0.0, 0.0)
    );
}

// Typed from 00531720
/// The modifier's values set into the manager (`thiscall(modifier, start, scale, target)`, `ret
/// 0xc`): at its position clamped to 0..1 ([`clamp`]), the pairs ([`manager_set_table`]), the two
/// colours (slot 0x90; alpha times `scale` clamped to 0..1; [`manager_weigh_color`],
/// [`manager_weigh_color_b`]), the eleven singles: the first times `scale` clamped to
/// 0..`[01018f98]` ([`manager_keep_larger_25c`]), the second times `scale`
/// ([`manager_keep_larger_264`]); the radial blur group (the third times `scale` and four more)
/// with the target's bound (`00b8b760`, by address, after its slot 0xbc) when the bound byte
/// (+0xe8) is set and there is a target, else with a point (both halves `[01016248]` when the byte
/// is set, the modifier's +0xec otherwise; [`manager_radial_blur`]); the depth of field group (the
/// eighth times `scale`, the flag +0x101) with the bound (`00b8b8d0`) when +0x100 is set and there
/// is a target, else with 0 and 1 (byte set) or the ninth and tenth ([`manager_dof`]); the last
/// ([`manager_keep_larger_2f0`]).
pub fn modifier_set_values(e: &mut Engine, this: u32, start: f32, scale: f32, target: u32) {
    let scale = scale.to_bits();
    e.with_stack(FRAME, |e, base| {
        let frame = base.addr();
        let slot = |below: u32| frame + FRAME - below;
        let t_at = slot(0x3c);
        let t = modifier_position(e, this, start.to_bits());
        e.mem.set_u32(t_at, t);
        typed_call!(FAMILY, 0x0053_30e0, clamp(e, t_at, 0, 0x3f80_0000));
        let m = manager(e);
        let t = quiet(e.mem.u32(t_at));
        push_pairs(e, this, frame, t, m, scale, true);
        let color = slot(0x14);
        zero_color(e, color);
        for (k, offset) in M_COLORS.into_iter().enumerate() {
            let t = quiet(e.mem.u32(t_at));
            e.vcall(
                this.wrapping_add(offset),
                SLOT_COLOR_VALUE,
                &args![t, 0u32, color],
            );
            let alpha = slot(8);
            e.mem.set_u32(alpha, mul(e.mem.u32(alpha), scale));
            typed_call!(FAMILY, 0x0053_30e0, clamp(e, alpha, 0, 0x3f80_0000));
            if k == 0 {
                typed_call!(
                    FAMILY,
                    0x00b8_b540,
                    manager_weigh_color(e, m, Ptr::new(color))
                );
            } else {
                typed_call!(
                    FAMILY,
                    0x00b8_b610,
                    manager_weigh_color_b(e, m, Ptr::new(color))
                );
            }
        }
        let t = quiet(e.mem.u32(t_at));
        push_singles(e, this, frame, t);
        let value = |e: &Engine, below: u32| quiet(e.mem.u32(slot(below)));
        let scaled = |e: &Engine, below: u32| mul(e.mem.u32(slot(below)), scale);
        let first = slot(4);
        e.mem.set_u32(first, mul(e.mem.u32(first), scale));
        let limit = quiet(e.mem.u32(FIRST_VALUE_LIMIT));
        typed_call!(FAMILY, 0x0053_30e0, clamp(e, first, 0, limit));
        let first = f32::from_bits(value(e, 4));
        typed_call!(FAMILY, 0x00b8_af10, manager_keep_larger_25c(e, m, first));
        let second = f32::from_bits(scaled(e, 0x30));
        typed_call!(FAMILY, 0x00b8_afb0, manager_keep_larger_264(e, m, second));
        let use_bound = e.mem.u8(this.wrapping_add(M_USE_BOUND)) != 0;
        if use_bound && target != 0 {
            e.vcall(target, SLOT_TARGET_PREPARE, &args![]);
            let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, target));
            let group = [
                scaled(e, 0x2c),
                value(e, 0x38),
                value(e, 0x40),
                value(e, 0x44),
                value(e, 0x24),
            ];
            e.call(
                MANAGER_RB_WITH_TARGET,
                &args![m, group[0], group[1], group[2], group[3], group[4], bound],
            );
        } else {
            let point = if use_bound {
                let half = f32::from_bits(quiet(e.mem.u32(POINT_HALF)));
                typed_call!(
                    dispatch::FAMILY,
                    0x0045_2dc0,
                    dispatch::math::point2_new(e, Ptr::new(slot(0x5c)), half, half)
                )
                .addr()
            } else {
                this.wrapping_add(M_POINT)
            };
            let group = [
                scaled(e, 0x2c),
                value(e, 0x38),
                value(e, 0x40),
                value(e, 0x44),
                value(e, 0x24),
            ];
            let f = f32::from_bits;
            typed_call!(
                FAMILY,
                0x00b8_b000,
                manager_radial_blur(
                    e,
                    m,
                    f(group[0]),
                    f(group[1]),
                    f(group[2]),
                    f(group[3]),
                    f(group[4]),
                    point
                )
            );
        }
        let use_pair_bound = e.mem.u8(this.wrapping_add(M_USE_PAIR_BOUND)) != 0;
        let flag = u32::from(e.mem.u8(this.wrapping_add(M_PAIR_FLAG)));
        if use_pair_bound && target != 0 {
            e.vcall(target, SLOT_TARGET_PREPARE, &args![]);
            let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, target));
            let pair = scaled(e, 0x18);
            e.call(MANAGER_DOF_WITH_TARGET, &args![m, pair, flag, 0u32, bound]);
        } else {
            let (low, high) = if use_pair_bound {
                (0.0, 1.0)
            } else {
                (
                    f32::from_bits(value(e, 0x28)),
                    f32::from_bits(value(e, 0x34)),
                )
            };
            let pair = f32::from_bits(scaled(e, 0x18));
            typed_call!(
                FAMILY,
                0x00b8_b0d0,
                manager_dof(e, m, pair, flag, 0.0, low, high)
            );
        }
        let last = f32::from_bits(value(e, 0x48));
        typed_call!(FAMILY, 0x00b8_af60, manager_keep_larger_2f0(e, m, last));
    });
}

// Typed from 00531d20
/// The modifier's values added into the manager as weather (`thiscall(modifier, start, scale)`,
/// `ret 8`): at its position (not clamped), the pairs ([`manager_add_table`]), the two colours each
/// scaled ([`scale_color`]; [`manager_add_color`], [`manager_add_color_b`]) and the eleven singles
/// each times `scale`: [`manager_add_260`], [`manager_add_268`], the radial blur group with the
/// point (+0xec) scaled into a local (`004a4f40`, by address; [`manager_add_radial_blur`]), the
/// depth of field group with the flag (+0x101) and 0.0 ([`manager_add_dof`]) and the last
/// ([`manager_add_2f4`]).
pub fn modifier_add_values(e: &mut Engine, this: u32, start: f32, scale: f32) {
    let scale = scale.to_bits();
    e.with_stack(FRAME, |e, base| {
        let frame = base.addr();
        let slot = |below: u32| frame + FRAME - below;
        let t_at = slot(0x3c);
        let t = modifier_position(e, this, start.to_bits());
        e.mem.set_u32(t_at, t);
        let m = manager(e);
        let t = quiet(t);
        push_pairs(e, this, frame, t, m, scale, false);
        let color = slot(0x14);
        zero_color(e, color);
        for (k, offset) in M_COLORS.into_iter().enumerate() {
            e.vcall(
                this.wrapping_add(offset),
                SLOT_COLOR_VALUE,
                &args![t, 0u32, color],
            );
            typed_call!(
                FAMILY,
                0x0053_21d0,
                scale_color(e, color, f32::from_bits(quiet(scale)))
            );
            if k == 0 {
                typed_call!(
                    FAMILY,
                    0x00b8_b5c0,
                    manager_add_color(e, m, Ptr::new(color))
                );
            } else {
                typed_call!(
                    FAMILY,
                    0x00b8_b690,
                    manager_add_color_b(e, m, Ptr::new(color))
                );
            }
        }
        push_singles(e, this, frame, t);
        let scaled = |e: &Engine, below: u32| f32::from_bits(mul(e.mem.u32(slot(below)), scale));
        let first = scaled(e, 4);
        typed_call!(FAMILY, 0x00b8_af40, manager_add_260(e, m, first));
        let second = scaled(e, 0x30);
        typed_call!(FAMILY, 0x00b8_afe0, manager_add_268(e, m, second));
        let point = e
            .call(
                SCALE_INTO,
                &args![this.wrapping_add(M_POINT), slot(0x5c), quiet(scale)],
            )
            .u32();
        let v24 = scaled(e, 0x24);
        let v44 = scaled(e, 0x44);
        let v40 = scaled(e, 0x40);
        let v38 = scaled(e, 0x38);
        let v2c = scaled(e, 0x2c);
        typed_call!(
            FAMILY,
            0x00b8_b6e0,
            manager_add_radial_blur(e, m, v2c, v38, v40, v44, v24, Ptr::new(point))
        );
        let high = scaled(e, 0x34);
        let low = scaled(e, 0x28);
        let flag = u32::from(e.mem.u8(this.wrapping_add(M_PAIR_FLAG)));
        let pair = scaled(e, 0x18);
        typed_call!(
            FAMILY,
            0x00b8_b130,
            manager_add_dof(e, m, pair, flag, 0.0, low, high)
        );
        let last = scaled(e, 0x48);
        typed_call!(FAMILY, 0x00b8_af90, manager_add_2f4(e, m, last));
    });
}

// Typed from 005330e0
/// `cdecl(&value, low, high)`: the float at `value` becomes `high` when `high` is below it, else
/// `low` when `low` is above it (ordered compares; the new value copied through the x87).
pub fn clamp(e: &mut Engine, value: u32, low: u32, high: u32) {
    let held = float(e, value);
    if f32::from_bits(high) < held {
        e.mem.set_u32(value, quiet(high));
    } else if f32::from_bits(low) > held {
        e.mem.set_u32(value, quiet(low));
    }
}

// Typed from 005321d0
/// `thiscall(color, scale)`, `ret 4`: the four floats of the colour times `scale`, in place.
/// Answers the colour.
pub fn scale_color(e: &mut Engine, this: u32, scale: f32) -> u32 {
    for word in 0..4 {
        let at = this.wrapping_add(4 * word);
        e.mem.set_u32(at, mul(e.mem.u32(at), scale.to_bits()));
    }
    this
}

// Typed from 00b8b500
/// The manager's frame start (`thiscall`): its 0x98 bytes at +0x14 copied (`memcpy`) from the block
/// at +0xb0, else +0xac, else the defaults (`011ff940`); 0.0 at `01202400` and `012003d0`.
pub fn manager_start_frame(e: &mut Engine, this: u32) {
    let mut source = e.mem.u32(this.wrapping_add(0xb0));
    if source == 0 {
        source = e.mem.u32(this.wrapping_add(0xac));
        if source == 0 {
            source = 0x011f_f940;
        }
    }
    typed_call!(
        crt::FAMILY,
        0x00ec_44d0,
        crt::mem::memcpy(e, this.wrapping_add(0x14), source, 0x98)
    );
    e.mem.set_u32(0x0120_2400, 0);
    e.mem.set_u32(0x0120_03d0, 0);
}

// Typed from 00b8b9a0
/// The manager's per-frame values reset (`thiscall`): with the weight `w` (+0x94, copied): +0x234
/// takes it, +0x214..+0x21c the colour +0x88..+0x90 times it, +0x220 the weight again; the sums,
/// weights and requests from +0x224 to +0x2c0 and +0x2d0, +0x2f0, +0x2f4 0.0, the two modes 3 and
/// their bytes clear; then 0x130 bytes from +0xb4 cleared (`memset`).
pub fn manager_reset_values(e: &mut Engine, this: u32) {
    let at = |offset: u32| this.wrapping_add(offset);
    let weight = quiet(e.mem.u32(at(0x94)));
    e.mem.set_u32(at(0x234), weight);
    e.mem.set_u32(at(0x214), mul(e.mem.u32(at(0x88)), weight));
    e.mem.set_u32(at(0x218), mul(e.mem.u32(at(0x8c)), weight));
    e.mem.set_u32(at(0x21c), mul(weight, e.mem.u32(at(0x90))));
    e.mem.set_u32(at(0x220), quiet(e.mem.u32(at(0x94))));
    // Every word from +0x224 to +0x2c0 but the weight just stored at +0x234.
    for offset in (0x224..=0x2c0).step_by(4).filter(|&offset| offset != 0x234) {
        e.mem.set_u32(at(offset), 0);
    }
    for offset in [0x2d0, 0x2f0, 0x2f4] {
        e.mem.set_u32(at(offset), 0);
    }
    e.mem.set_u32(at(0x2c4), 3);
    e.mem.set_u32(at(0x2c8), 3);
    e.mem.set_u8(at(0x2cc), 0);
    e.mem.set_u8(at(0x2cd), 0);
    typed_call!(
        crt::FAMILY,
        0x00ec_61c0,
        crt::mem::memset(e, at(0xb4), 0, 0x130)
    );
}

// Typed from 00b8aea0
/// The manager's blend reset (`thiscall`): 1.0 in the 15 floats from +0xb4, the 3 from +0xf0 and
/// the 12 from +0x118; 0.0 in the 15 from +0x14c, the 3 from +0x188 and the 12 from +0x1b0.
pub fn manager_reset_blend(e: &mut Engine, this: u32) {
    const ONE: u32 = 0x3f80_0000;
    for (start, count) in [(0xb4u32, 15u32), (0xf0, 3), (0x118, 12)] {
        for k in 0..count {
            e.mem.set_u32(this.wrapping_add(start + 4 * k), ONE);
            e.mem.set_u32(this.wrapping_add(start + 0x98 + 4 * k), 0);
        }
    }
}

/// The keep-the-larger setters: the field takes `value` when it is below it (a NaN takes nothing).
fn keep_larger(e: &mut Engine, field: u32, value: f32) {
    if float(e, field) < value {
        e.mem.set_u32(field, value.to_bits());
    }
}

/// The adders: `value + field` (the sum is the same either way round).
fn add_into(e: &mut Engine, field: u32, value: u32) {
    let sum = add(value, e.mem.u32(field));
    e.mem.set_u32(field, sum);
}

// Typed from 00b8af10
/// `thiscall(value)`: +0x25c keeps the larger.
pub fn manager_keep_larger_25c(e: &mut Engine, this: u32, value: f32) {
    keep_larger(e, this.wrapping_add(0x25c), value);
}

// Typed from 00b8af40
/// `thiscall(value)`: added to +0x260.
pub fn manager_add_260(e: &mut Engine, this: u32, value: f32) {
    add_into(e, this.wrapping_add(0x260), value.to_bits());
}

// Typed from 00b8af60
/// `thiscall(value)`: +0x2f0 keeps the larger.
pub fn manager_keep_larger_2f0(e: &mut Engine, this: u32, value: f32) {
    keep_larger(e, this.wrapping_add(0x2f0), value);
}

// Typed from 00b8af90
/// `thiscall(value)`: added to +0x2f4.
pub fn manager_add_2f4(e: &mut Engine, this: u32, value: f32) {
    add_into(e, this.wrapping_add(0x2f4), value.to_bits());
}

// Typed from 00b8afb0
/// `thiscall(value)`: +0x264 keeps the larger.
pub fn manager_keep_larger_264(e: &mut Engine, this: u32, value: f32) {
    keep_larger(e, this.wrapping_add(0x264), value);
}

// Typed from 00b8afe0
/// `thiscall(value)`: added to +0x268.
pub fn manager_add_268(e: &mut Engine, this: u32, value: f32) {
    add_into(e, this.wrapping_add(0x268), value.to_bits());
}

// Typed from 00b8b000
/// The radial blur request (`thiscall(weight, four floats, &point)`, `ret 0x18`): when +0x26c is
/// below the weight it takes it, +0x270..+0x27c the four floats and +0x294, +0x298 the point's two
/// words.
#[allow(clippy::too_many_arguments)]
pub fn manager_radial_blur(
    e: &mut Engine,
    this: u32,
    weight: f32,
    first: f32,
    second: f32,
    third: f32,
    fourth: f32,
    point: u32,
) {
    if !below(float(e, this.wrapping_add(0x26c)), weight) {
        return;
    }
    e.mem.set_u32(this.wrapping_add(0x26c), weight.to_bits());
    for (offset, value) in [
        (0x270u32, first),
        (0x274, second),
        (0x278, third),
        (0x27c, fourth),
    ] {
        e.mem
            .set_u32(this.wrapping_add(offset), quiet(value.to_bits()));
    }
    let low = e.mem.u32(point);
    e.mem.set_u32(this.wrapping_add(0x294), low);
    let high = e.mem.u32(point.wrapping_add(4));
    e.mem.set_u32(this.wrapping_add(0x298), high);
}

// Typed from 00b8b060
/// The depth radial blur request without a target (`thiscall(weight, mode, four floats, &point)`,
/// `ret 0x1c`): when +0x2d0 is below the weight it takes it, +0x2d4, +0x2d8 the fifth and sixth
/// words, +0x2dc, +0x2e0 the third and fourth, +0x2e4, +0x2e8 the point's words and +0x2ec the
/// mode.
#[allow(clippy::too_many_arguments)]
pub fn manager_depth_radial_blur(
    e: &mut Engine,
    this: u32,
    weight: u32,
    mode: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
    point: u32,
) {
    if !below(float(e, this.wrapping_add(0x2d0)), f32::from_bits(weight)) {
        return;
    }
    e.mem.set_u32(this.wrapping_add(0x2d0), weight);
    e.mem.set_u32(this.wrapping_add(0x2d4), quiet(fifth));
    e.mem.set_u32(this.wrapping_add(0x2d8), quiet(sixth));
    let x = e.mem.u32(point);
    e.mem.set_u32(this.wrapping_add(0x2dc), quiet(third));
    e.mem.set_u32(this.wrapping_add(0x2e4), x);
    let y = e.mem.u32(point.wrapping_add(4));
    e.mem.set_u32(this.wrapping_add(0x2e0), quiet(fourth));
    e.mem.set_u32(this.wrapping_add(0x2e8), y);
    e.mem.set_u32(this.wrapping_add(0x2ec), mode);
}

// Typed from 00b8b0d0
/// The depth of field request (`thiscall(weight, mode, three floats)`, `ret 0x14`): when +0x2a4 is
/// below the weight it takes it, the mode goes to +0x2c4 (above 2: less 3, with the byte +0x2cc
/// set; else that byte clear) and the floats to +0x2b0, +0x2a8 and +0x2ac.
pub fn manager_dof(
    e: &mut Engine,
    this: u32,
    weight: f32,
    mode: u32,
    first: f32,
    second: f32,
    third: f32,
) {
    if !below(float(e, this.wrapping_add(0x2a4)), weight) {
        return;
    }
    e.mem.set_u32(this.wrapping_add(0x2a4), weight.to_bits());
    let far = mode > 2;
    e.mem.set_u8(this.wrapping_add(0x2cc), u8::from(far));
    let mode = if far { mode.wrapping_sub(3) } else { mode };
    e.mem.set_u32(this.wrapping_add(0x2c4), mode);
    e.mem
        .set_u32(this.wrapping_add(0x2a8), quiet(second.to_bits()));
    e.mem
        .set_u32(this.wrapping_add(0x2ac), quiet(third.to_bits()));
    e.mem
        .set_u32(this.wrapping_add(0x2b0), quiet(first.to_bits()));
}

// Typed from 00b8b130
/// The weather's depth of field sum (`thiscall(weight, mode, three floats)`, `ret 0x14`): the
/// weight added to +0x2b4, the byte +0x2cd cleared, the mode at +0x2c8, the second and third added
/// to +0x2b8 and +0x2bc and the first to +0x2c0.
pub fn manager_add_dof(
    e: &mut Engine,
    this: u32,
    weight: f32,
    mode: u32,
    first: f32,
    second: f32,
    third: f32,
) {
    let at = |offset: u32| this.wrapping_add(offset);
    let sum = add(e.mem.u32(at(0x2b4)), weight.to_bits());
    e.mem.set_u8(at(0x2cd), 0);
    e.mem.set_u32(at(0x2c8), mode);
    e.mem.set_u32(at(0x2b4), sum);
    for (offset, value) in [(0x2b8u32, second), (0x2bc, third), (0x2c0, first)] {
        let sum = add(e.mem.u32(at(offset)), value.to_bits());
        e.mem.set_u32(at(offset), sum);
    }
}

// Typed from 00b8b210
/// An effect's mode (`thiscall(effect, mode)`, `ret 4`): unless it is already the mode (+0x58), the
/// byte +5 set, the mode kept and 1.0 or 0.0 at +0x70 (modes 0 and 1) and +0x74 (modes 0 and 2).
pub fn effect_set_mode(e: &mut Engine, this: u32, mode: u32) {
    if mode == e.mem.u32(this.wrapping_add(0x58)) {
        return;
    }
    e.mem.set_u8(this.wrapping_add(5), 1);
    e.mem.set_u32(this.wrapping_add(0x58), mode);
    let one = |on: bool| if on { 0x3f80_0000 } else { 0 };
    e.mem.set_u32(this.wrapping_add(0x70), one(mode <= 1));
    e.mem
        .set_u32(this.wrapping_add(0x74), one(mode == 0 || mode == 2));
}

// Typed from 00b8b270
/// A byte array's set-at (`thiscall(array, index, &byte)`, `ret 8`; base +4, size +0xa, count of
/// set bytes +0xc): at or past the size the size becomes `index + 1` and a set byte counts; below
/// it the count follows the byte replaced. The byte is stored at the index.
#[allow(clippy::cast_possible_truncation)] // The 16-bit size store, as the exe's.
pub fn byte_array_set(e: &mut Engine, this: u32, index: u32, value: u32) {
    let byte = e.mem.u8(value);
    let count = e.mem.u16(this.wrapping_add(0xc));
    if index >= u32::from(e.mem.u16(this.wrapping_add(0xa))) {
        e.mem
            .set_u16(this.wrapping_add(0xa), index.wrapping_add(1) as u16);
        if byte != 0 {
            e.mem.set_u16(this.wrapping_add(0xc), count.wrapping_add(1));
        }
    } else {
        let held = e
            .mem
            .u8(e.mem.u32(this.wrapping_add(4)).wrapping_add(index));
        if byte != 0 && held == 0 {
            e.mem.set_u16(this.wrapping_add(0xc), count.wrapping_add(1));
        } else if byte == 0 && held != 0 {
            e.mem.set_u16(this.wrapping_add(0xc), count.wrapping_sub(1));
        }
    }
    let elements = e.mem.u32(this.wrapping_add(4));
    let byte = e.mem.u8(value);
    e.mem.set_u8(elements.wrapping_add(index), byte);
}

// Typed from 00b8bc20
/// An effect's four passes on (`thiscall(effect)`): [`byte_array_set`] on +0x58 for indices 0 to 3
/// with a stack byte set to 1, 1, 1 and 0 before each.
pub fn effect_passes_on(e: &mut Engine, this: u32) {
    let array = this.wrapping_add(0x58);
    e.with_stack(4, |e, local| {
        let flag = local.addr() + 3;
        for (index, value) in [(0u32, 1u8), (1, 1), (2, 1), (3, 0)] {
            e.mem.set_u8(flag, value);
            typed_call!(FAMILY, 0x00b8_b270, byte_array_set(e, array, index, flag));
        }
    });
}

// Typed from 00b8b440
/// The manager's values handed to the effects and globals (`thiscall(manager, keep)`, `ret 4`):
/// effects 0, 1 and 8 (the array's block +8, read again for each) get slot 0x20 with +0x50, +0x14
/// and +0x5c; effect 3 slot 0x24 with +0x78 and the word +0xa8, then slot 0x28 with +0x68. Then
/// +0x34 goes to `011ad87c` with 1.0 at `011ad880` (keep clear) or to `011ad880` alone, and +0x40,
/// +0x48, +0x44, +0x1c to `011f9190`, `011f918c`, `011f9188`, `011f9184`.
pub fn manager_set_globals(e: &mut Engine, this: u32, keep: u32) {
    let element = |e: &Engine, index: u32| {
        e.mem.u32(
            e.mem
                .u32(this.wrapping_add(EFFECTS))
                .wrapping_add(4 * index),
        )
    };
    for (index, block) in [(0u32, 0x50u32), (1, 0x14), (8, 0x5c)] {
        let effect = element(e, index);
        if effect != 0 {
            e.vcall(effect, 0x20, &args![this.wrapping_add(block)]);
        }
    }
    let effect = element(e, 3);
    if effect != 0 {
        let word = e.mem.u32(this.wrapping_add(0xa8));
        e.vcall(effect, 0x24, &args![this.wrapping_add(0x78), word]);
        let effect = element(e, 3);
        e.vcall(effect, 0x28, &args![this.wrapping_add(0x68)]);
    }
    let value = quiet(e.mem.u32(this.wrapping_add(0x34)));
    if keep & 0xff == 0 {
        e.mem.set_u32(0x011a_d87c, value);
        e.mem.set_u32(0x011a_d880, 0x3f80_0000);
    } else {
        e.mem.set_u32(0x011a_d880, value);
    }
    for (offset, global) in [
        (0x40u32, 0x011f_9190u32),
        (0x48, 0x011f_918c),
        (0x44, 0x011f_9188),
        (0x1c, 0x011f_9184),
    ] {
        let value = quiet(e.mem.u32(this.wrapping_add(offset)));
        e.mem.set_u32(global, value);
    }
}

/// The weighted colour sum (`00b8b540`, `00b8b610`): the weight at `weight` keeps the larger of
/// itself and the colour's alpha; the colour's red, green and blue become themselves times the
/// alpha, and the four are added to the sum at `sum`.
fn weigh_color(e: &mut Engine, weight: u32, sum: u32, color: u32) {
    let alpha = |e: &Engine| e.mem.u32(color.wrapping_add(0xc));
    if float(e, weight) < f32::from_bits(alpha(e)) {
        let a = alpha(e);
        e.mem.set_u32(weight, a);
    }
    let red = mul(e.mem.u32(color), alpha(e));
    e.mem.set_u32(color, red);
    let green = mul(e.mem.u32(color.wrapping_add(4)), alpha(e));
    e.mem.set_u32(color.wrapping_add(4), green);
    let blue = mul(alpha(e), e.mem.u32(color.wrapping_add(8)));
    e.mem.set_u32(color.wrapping_add(8), blue);
    e.mem.set_u32(sum, add(red, e.mem.u32(sum)));
    for k in 1..4u32 {
        let field = sum.wrapping_add(4 * k);
        let value = e.mem.u32(color.wrapping_add(4 * k));
        e.mem.set_u32(field, add(value, e.mem.u32(field)));
    }
}

// Typed from 00b8b540
/// `thiscall(manager, &color)`, `ret 4`: the weighted colour sum into +0x214 (weight +0x234).
pub fn manager_weigh_color(e: &mut Engine, this: u32, color: Ptr) {
    weigh_color(
        e,
        this.wrapping_add(0x234),
        this.wrapping_add(0x214),
        color.addr(),
    );
}

// Typed from 00b8b610
/// `thiscall(manager, &color)`, `ret 4`: the weighted colour sum into +0x238 (weight +0x258).
pub fn manager_weigh_color_b(e: &mut Engine, this: u32, color: Ptr) {
    weigh_color(
        e,
        this.wrapping_add(0x258),
        this.wrapping_add(0x238),
        color.addr(),
    );
}

/// Four floats added to the four at `field`.
fn add_four(e: &mut Engine, field: u32, values: u32) {
    for k in 0..4u32 {
        add_into(
            e,
            field.wrapping_add(4 * k),
            e.mem.u32(values.wrapping_add(4 * k)),
        );
    }
}

// Typed from 00b8b5c0
/// `thiscall(manager, &four)`, `ret 4`: the four floats added to +0x224..+0x230.
pub fn manager_add_color(e: &mut Engine, this: u32, values: Ptr) {
    add_four(e, this.wrapping_add(0x224), values.addr());
}

// Typed from 00b8b690
/// `thiscall(manager, &four)`, `ret 4`: the four floats added to +0x248..+0x254.
pub fn manager_add_color_b(e: &mut Engine, this: u32, values: Ptr) {
    add_four(e, this.wrapping_add(0x248), values.addr());
}

// Typed from 00b8b6e0
/// The weather's radial blur sum (`thiscall(five floats, &point)`, `ret 0x18`): the five added to
/// +0x280..+0x290, the point's two floats to +0x29c and +0x2a0.
#[allow(clippy::too_many_arguments)]
pub fn manager_add_radial_blur(
    e: &mut Engine,
    this: u32,
    first: f32,
    second: f32,
    third: f32,
    fourth: f32,
    fifth: f32,
    point: Ptr,
) {
    for (offset, value) in [
        (0x280u32, first),
        (0x284, second),
        (0x288, third),
        (0x28c, fourth),
        (0x290, fifth),
    ] {
        add_into(e, this.wrapping_add(offset), value.to_bits());
    }
    let point = point.addr();
    add_into(e, this.wrapping_add(0x29c), e.mem.u32(point));
    add_into(
        e,
        this.wrapping_add(0x2a0),
        e.mem.u32(point.wrapping_add(4)),
    );
}

/// The table entry of `kind` (0: +0x50, 1: +0x14, 3: +0x78) at `index`; any other kind is address
/// 0, as the exe reads it.
fn table_field(this: u32, kind: u32, index: u32) -> Option<u32> {
    let start = match kind {
        0 => 0x50,
        1 => 0x14,
        3 => 0x78,
        _ => return None,
    };
    Some(this.wrapping_add(start).wrapping_add(index.wrapping_mul(4)))
}

/// The table's blend of `field` with its two parameters: `first * field`, plus `second`, each
/// stored as a float; then `field - (field - r)` with the difference stored as a float and times
/// `factor` (the factor's step kept on the x87 stack).
fn settle_field(field: u32, first: u32, second: u32, factor: Option<u32>) -> u32 {
    let r = add(second, mul(first, field));
    let difference = sub(field, r);
    match factor {
        Some(factor) => minus_product(field, difference, factor),
        None => sub(field, difference),
    }
}

// Typed from 00b8cb30
/// The table set (`thiscall(manager, kind, index, &pair, factor)`, `ret 0x10`), in the context
/// guard: the entry of the kind blends with the pair ([`settle_field`] with `factor`).
pub fn manager_set_table(
    e: &mut Engine,
    this: u32,
    kind: u32,
    index: u32,
    values: Ptr,
    factor: f32,
) {
    in_context(e, |e| {
        let field = table_field(this, kind, index).unwrap_or(0);
        let held = quiet(e.mem.u32(field));
        let first = quiet(e.mem.u32(values.addr()));
        let second = quiet(e.mem.u32(values.addr().wrapping_add(4)));
        let settled = settle_field(held, first, second, Some(factor.to_bits()));
        e.mem.set_u32(field, settled);
    });
}

// Typed from 00b8cc20
/// The table add (`thiscall(manager, kind, index, &pair, factor)`, `ret 0x10`), in the context
/// guard: for the two blocks at +0xb4 + 4 * index and 0x98 further, the pair's n-th float times
/// `factor` added to the block's entry of the kind (+0x3c, +0 or +0x64; any other kind nothing).
pub fn manager_add_table(
    e: &mut Engine,
    this: u32,
    kind: u32,
    index: u32,
    values: Ptr,
    factor: f32,
) {
    let offset = match kind {
        0 => 0x3c,
        1 => 0,
        3 => 0x64,
        _ => {
            in_context(e, |_| {});
            return;
        }
    };
    in_context(e, |e| {
        let mut block = this.wrapping_add(0xb4).wrapping_add(index.wrapping_mul(4));
        for n in 0..2u32 {
            let field = block.wrapping_add(offset);
            let value = e.mem.u32(values.addr().wrapping_add(4 * n));
            let sum = product_plus(value, factor.to_bits(), e.mem.u32(field));
            e.mem.set_u32(field, sum);
            block = block.wrapping_add(0x98);
        }
    });
}

// Typed from 00b8ccb0
/// The manager's values settled (`thiscall`): the 15 floats from +0x14, the 3 from +0x50 and the 12
/// from +0x78, each in its own context guard, blend with their parameters 0xa0 and 0x138 further
/// ([`settle_field`]); the colour sums weighted ([`manager_weigh_color`] with +0x224,
/// [`manager_weigh_color_b`] with +0x248); +0x25c, +0x264 keep the larger of +0x260, +0x268; +0x26c
/// takes +0x280 with its request (+0x284..+0x290, the words +0x29c, +0x2a0) when below it; +0x2a4
/// takes +0x2b4 with the mode +0x2c8 (as [`manager_dof`] does), +0x2b8, +0x2bc and 0.0 when below
/// it; +0x2f0 keeps the larger of +0x2f4.
pub fn manager_settle(e: &mut Engine, this: u32) {
    let at = |offset: u32| this.wrapping_add(offset);
    for (start, count) in [(0x14u32, 15u32), (0x50, 3), (0x78, 12)] {
        for k in 0..count {
            let field = at(start + 4 * k);
            in_context(e, |e| {
                let first = quiet(e.mem.u32(field.wrapping_add(0xa0)));
                let second = quiet(e.mem.u32(field.wrapping_add(0x138)));
                let held = quiet(e.mem.u32(field));
                let settled = settle_field(held, first, second, None);
                e.mem.set_u32(field, settled);
            });
        }
    }
    typed_call!(
        FAMILY,
        0x00b8_b540,
        manager_weigh_color(e, this, Ptr::new(at(0x224)))
    );
    typed_call!(
        FAMILY,
        0x00b8_b610,
        manager_weigh_color_b(e, this, Ptr::new(at(0x248)))
    );
    for (field, source) in [(0x25cu32, 0x260u32), (0x264, 0x268)] {
        let value = quiet(e.mem.u32(at(source)));
        if float(e, at(field)) < f32::from_bits(value) {
            e.mem.set_u32(at(field), value);
        }
    }
    let value = quiet(e.mem.u32(at(0x280)));
    if float(e, at(0x26c)) < f32::from_bits(value) {
        let low = e.mem.u32(at(0x29c));
        e.mem.set_u32(at(0x26c), value);
        let copy = quiet(e.mem.u32(at(0x284)));
        let high = e.mem.u32(at(0x2a0));
        e.mem.set_u32(at(0x270), copy);
        e.mem.set_u32(at(0x294), low);
        let copy = quiet(e.mem.u32(at(0x288)));
        e.mem.set_u32(at(0x298), high);
        e.mem.set_u32(at(0x274), copy);
        let copy = quiet(e.mem.u32(at(0x28c)));
        e.mem.set_u32(at(0x278), copy);
        let copy = quiet(e.mem.u32(at(0x290)));
        e.mem.set_u32(at(0x27c), copy);
    }
    let mode = e.mem.u32(at(0x2c8));
    let weight = quiet(e.mem.u32(at(0x2b4)));
    let first = quiet(e.mem.u32(at(0x2b8)));
    let second = quiet(e.mem.u32(at(0x2bc)));
    if float(e, at(0x2a4)) < f32::from_bits(weight) {
        e.mem.set_u32(at(0x2a4), weight);
        let far = mode > 2;
        e.mem.set_u8(at(0x2cc), u8::from(far));
        e.mem
            .set_u32(at(0x2c4), if far { mode.wrapping_sub(3) } else { mode });
        e.mem.set_u32(at(0x2a8), first);
        e.mem.set_u32(at(0x2ac), second);
        e.mem.set_u32(at(0x2b0), 0);
    }
    let value = quiet(e.mem.u32(at(0x2f4)));
    if float(e, at(0x2f0)) < f32::from_bits(value) {
        e.mem.set_u32(at(0x2f0), value);
    }
}

/// A colour sum divided by its weight when the weight (`last`) is above 0.0: the three floats
/// before it and then it by the weight (copied first).
fn divide_by_weight(e: &mut Engine, last: u32) {
    if !below(0.0, float(e, last)) {
        return;
    }
    let weight = quiet(e.mem.u32(last));
    for back in [0xcu32, 8, 4] {
        let field = last.wrapping_sub(back);
        e.mem.set_u32(field, div(e.mem.u32(field), weight));
    }
    e.mem.set_u32(last, div(e.mem.u32(last), weight));
}

// Typed from 00b8d020
/// The manager's settled values handed to the effects (`thiscall`): each colour sum divided by its
/// weight when above 0.0 and copied out (+0x214.. to +0x88.., +0x238.. to +0x98..) with its new
/// weight (+0x234, +0x258); +0x264 and +0x25c to `01202400` and `012003d0`; effect 6 (the array's
/// block +8) takes the radial blur request, effect 4 the depth of field request and its passes
/// (`00b8bc80` by address with the byte +0x2cc set, else [`effect_passes_on`]), effect 5 the depth
/// radial blur request (the blur's range from the larger of its distance and its old one, then the
/// new range; [`effect_set_mode`]) and effect 12 the larger of +0x2f0. Each effect's changed byte
/// (+5) set as the exe sets it.
pub fn manager_hand_out(e: &mut Engine, this: u32) {
    let at = |offset: u32| this.wrapping_add(offset);
    let copy = |e: &mut Engine, from: u32, to: u32| {
        let value = quiet(e.mem.u32(from));
        e.mem.set_u32(to, value);
    };
    for (sums, weight, out) in [(0x214u32, 0x234u32, 0x88u32), (0x238, 0x258, 0x98)] {
        divide_by_weight(e, at(sums + 0xc));
        let w = quiet(e.mem.u32(at(weight)));
        e.mem.set_u32(at(sums + 0xc), w);
        for k in 0..3u32 {
            copy(e, at(sums + 4 * k), at(out + 4 * k));
        }
        e.mem.set_u32(at(out + 0xc), w);
    }
    copy(e, at(0x264), 0x0120_2400);
    copy(e, at(0x25c), 0x0120_03d0);
    let effect = |e: &Engine, index: u32| e.mem.u32(e.mem.u32(at(EFFECTS)).wrapping_add(4 * index));
    let blur = effect(e, 6);
    let request = [0x270u32, 0x274, 0x278, 0x27c].map(|offset| quiet(e.mem.u32(at(offset))));
    copy(e, at(0x26c), blur.wrapping_add(0x58));
    for (offset, value) in [0x5cu32, 0x60, 0x64, 0x68].into_iter().zip(request) {
        e.mem.set_u32(blur.wrapping_add(offset), value);
    }
    let low = e.mem.u32(at(0x294));
    e.mem.set_u32(blur.wrapping_add(0x6c), low);
    let high = e.mem.u32(at(0x298));
    e.mem.set_u32(blur.wrapping_add(0x70), high);
    let dof = effect(e, 4);
    copy(e, at(0x2a4), dof.wrapping_add(0x70));
    e.mem.set_u8(dof.wrapping_add(5), 1);
    copy(e, at(0x2a8), dof.wrapping_add(0x68));
    copy(e, at(0x2ac), dof.wrapping_add(0x6c));
    copy(e, at(0x2b0), dof.wrapping_add(0x78));
    let mode = e.mem.u32(at(0x2c4));
    if mode != e.mem.u32(dof.wrapping_add(0x74)) {
        e.mem.set_u32(dof.wrapping_add(0x74), mode);
    }
    if e.mem.u8(at(0x2cc)) != 0 {
        e.call(EFFECT_SET_UP_ALTERNATIVE, &args![dof]);
    } else {
        typed_call!(FAMILY, 0x00b8_bc20, effect_passes_on(e, dof));
    }
    let depth = effect(e, 5);
    e.mem.set_u8(depth.wrapping_add(5), 1);
    copy(e, at(0x2d0), depth.wrapping_add(0x6c));
    let y = quiet(e.mem.u32(at(0x2dc)));
    let x = quiet(e.mem.u32(depth.wrapping_add(0x9c)));
    let middle = if f32::from_bits(y) > f32::from_bits(x) {
        y
    } else {
        x
    };
    e.mem.set_u32(depth.wrapping_add(0x84), y);
    e.mem.set_u32(depth.wrapping_add(0x7c), sub(y, middle));
    e.mem.set_u32(depth.wrapping_add(0x80), add(middle, y));
    let z = quiet(e.mem.u32(at(0x2e0)));
    e.mem.set_u32(depth.wrapping_add(0x9c), z);
    e.mem.set_u32(depth.wrapping_add(0x7c), sub(y, z));
    e.mem.set_u32(depth.wrapping_add(0x80), add(y, z));
    let mode = e.mem.u32(at(0x2ec));
    typed_call!(FAMILY, 0x00b8_b210, effect_set_mode(e, depth, mode));
    let first = quiet(e.mem.u32(at(0x2d4)));
    let second = quiet(e.mem.u32(at(0x2d8)));
    copy(e, at(0x2d0), depth.wrapping_add(0x8c));
    e.mem.set_u32(depth.wrapping_add(0x90), first);
    e.mem.set_u32(depth.wrapping_add(0x94), second);
    let last = effect(e, 0xc);
    let value = quiet(e.mem.u32(at(0x2f0)));
    e.mem.set_u8(last.wrapping_add(5), 1);
    e.mem.set_u32(last.wrapping_add(0x58), value);
}
