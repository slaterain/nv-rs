//! `NiQuatTransform` (Xbox PDB, 0x20 bytes: the translation at +0, the rotation `NiQuaternion` at
//! +0xc with its `X` at +0x10, the scale at +0x1c; a part whose tested float is `-FLT_MAX` is unset):
//! the constructor, the translation's test, the rotation's address and the scale (what a bone's
//! transform controller reads for every bone it moves, every frame), the test that every part is
//! unset, the inverse, `HierInvert`, `HierApply` and the product (what the accumulation root's blend
//! makes of its transforms each frame).
//!
//! The maths is native at the running thread's precision ([`Real`]: `f32` on main, `f64` on the AI
//! threads), each float the exe stores rounded to a float; a part is unset when its float, widened,
//! equals the `double` `-FLT_MAX` (`010241b0`) exactly (a NaN is set). An unset part is written
//! with the float at `01096b8c` through the x87 (a signalling NaN there would be stored quiet).

use super::{bip, blend, FAMILY};
use crate::anim_keys::{self, quaternion};
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{typed_call, Engine};

/// The parts' offsets.
pub(super) const ROTATE: u32 = 0xc;
pub(super) const ROTATE_X: u32 = 0x10;
pub(super) const SCALE: u32 = 0x1c;
/// The value an unset part's float is compared with (the `double` at `010241b0`).
const UNSET: f64 = f32::MIN as f64;
/// `FLT_MAX` (`0101d890`), whose negation the translation's test compares with.
const LARGEST: u32 = 0x0101_d890;
/// The float an unset part is given (`01096b8c`), and the words a fresh transform or result starts
/// from: the translation (`011a8400`, three words) and the rotation (`011f3704`, four words); the
/// nine words a rotation matrix local starts as (`011a9448`, the identity).
pub(super) const UNSET_FLOAT: u32 = 0x0109_6b8c;
pub(super) const FRESH_TRANSLATE: u32 = 0x011a_8400;
pub(super) const FRESH_ROTATE: u32 = 0x011f_3704;
const IDENTITY_MATRIX: u32 = 0x011a_9448;

/// A float word as `R`.
#[inline(always)]
fn ld<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

/// A float rounded as a store and a load round it.
#[inline(always)]
fn round<R: Real>(value: R) -> R {
    R::load(value.store())
}

/// Whether the float at `at` marks its part unset.
#[inline(always)]
pub(super) fn unset_at(e: &Engine, at: u32) -> bool {
    f64::from(f32::from_bits(e.mem.u32(at))) == UNSET
}

/// The float word an unset part is given (`FLD`/`FST` of `01096b8c`).
#[inline(always)]
pub(super) fn unset_word(e: &Engine) -> u32 {
    x87_quiet_bits(e.mem.u32(UNSET_FLOAT))
}

/// Copies `n` words from `from` to `to`.
pub(super) fn copy_words(e: &mut Engine, from: u32, to: u32, n: u32) {
    for i in 0..n {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

// Typed from 00494260
/// The constructor (`thiscall(transform)`, no name in the engine map): the translation's three
/// words from `011a8400`, the rotation's four from `011f3704` (copied as words) and the scale the
/// float at `01096b8c` (through the x87). Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    copy_words(e, FRESH_TRANSLATE, t, 3);
    copy_words(e, FRESH_ROTATE, t.wrapping_add(ROTATE), 4);
    let scale = unset_word(e);
    e.mem.set_u32(t.wrapping_add(SCALE), scale);
    this
}

// Typed from 004942c0
/// The translation's test (`thiscall(transform)`, no name in the engine map): whether its first
/// float is not `-FLT_MAX` (the negated float at `0101d890`); a NaN counts as set.
pub fn translate_valid(e: &mut Engine, this: Ptr) -> bool {
    let lowest = -f32::from_bits(e.mem.u32(LARGEST));
    f32::from_bits(e.mem.u32(this.addr())) != lowest
}

// Typed from 0048d150
/// `this + 0xc` (`thiscall`, a body the exe's compiler folded for several classes: here the
/// transform's rotation, in `TESSpellList` its leveled list).
pub fn rotate_of(_e: &mut Engine, this: Ptr) -> Ptr {
    this.byte_add(ROTATE)
}

// Typed from 00495460
/// The float at +0x1c (`thiscall`, in `ST0`): the transform's scale, a sequence's weight.
pub fn scale_of(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(e.mem.u32(this.addr().wrapping_add(SCALE)))
}

// Typed from 00a39180
/// Whether every part is unset (`thiscall(transform)`, no name in the engine map): the scale, then
/// the rotation's `X`, then the translation's `x`, each `-FLT_MAX`.
pub fn all_unset(e: &mut Engine, this: Ptr) -> bool {
    all_unset_at(e, this.addr())
}

/// [`all_unset`] where the exe has it inlined.
pub(super) fn all_unset_at(e: &Engine, t: u32) -> bool {
    unset_at(e, t.wrapping_add(SCALE))
        && unset_at(e, t.wrapping_add(ROTATE_X))
        && unset_at(e, t)
}

/// [`inverse`]'s scale and translation at precision `R` (the rotation is a call between them).
fn inverse_scale<R: Real>(e: &Engine, t: u32) -> u32 {
    (R::ONE / ld::<R>(e, t.wrapping_add(SCALE))).store()
}

// Typed from 00a385d0
/// The inverse (`thiscall(transform, out)`, no name in the engine map): each part whose tested
/// float is unset is marked unset in `out` (that float only); otherwise the scale becomes
/// `1 / scale`, the rotation its unit inverse (`NiQuaternion::UnitInverse`, into a local, then
/// copied) and the translation its negation (each float through `FLD`/`FCHS`/`FSTP`).
pub fn inverse(e: &mut Engine, this: Ptr, out: Ptr) {
    let (t, o) = (this.addr(), out.addr());
    if unset_at(e, t.wrapping_add(SCALE)) {
        let unset = unset_word(e);
        e.mem.set_u32(o.wrapping_add(SCALE), unset);
    } else {
        let scale = if float_precision() {
            inverse_scale::<f32>(e, t)
        } else {
            inverse_scale::<f64>(e, t)
        };
        e.mem.set_u32(o.wrapping_add(SCALE), scale);
    }
    if unset_at(e, t.wrapping_add(ROTATE_X)) {
        let unset = unset_word(e);
        e.mem.set_u32(o.wrapping_add(ROTATE_X), unset);
    } else {
        e.with_stack(0x10, |e, local| {
            let inverse = typed_call!(
                anim_keys::FAMILY,
                0x00a6_dc00,
                quaternion::unit_inverse(e, local.cast(), Ptr::new(t.wrapping_add(ROTATE)))
            );
            copy_words(e, inverse.addr(), o.wrapping_add(ROTATE), 4);
        });
    }
    if unset_at(e, t) {
        let unset = unset_word(e);
        e.mem.set_u32(o, unset);
        return;
    }
    for i in 0..3u32 {
        let bits = x87_quiet_bits(e.mem.u32(t.wrapping_add(4 * i)));
        e.mem.set_u32(o.wrapping_add(4 * i), bits ^ 0x8000_0000);
    }
}

/// [`hier_invert`]'s translation at precision `R`: `-t` turned by the matrix at `matrix` and
/// scaled by `scale`, summed in the exe's order, each row rounded to a float before the scale.
fn inverted_translation<R: Real>(e: &Engine, t: u32, matrix: u32, scale: u32) -> [u32; 3] {
    let neg = |i: u32| round(-ld::<R>(e, t.wrapping_add(4 * i)));
    let (a, b, c) = (neg(0), neg(1), neg(2));
    let m = |i: u32| ld::<R>(e, matrix.wrapping_add(4 * i));
    let x0 = round(m(2) * c + (m(0) * a + b * m(1)));
    let x1 = round((m(3) * a + m(4) * b) + m(5) * c);
    let x2 = round(c * m(8) + (a * m(6) + b * m(7)));
    let s = R::load(scale);
    [(x0 * s).store(), (x1 * s).store(), (s * x2).store()]
}

// Typed from 00a386a0
/// `NiQuatTransform::HierInvert` (Xbox PDB; `thiscall(transform, result)`): the scale `1 / scale`
/// (stored as a float; an unset scale stays unset and counts as 1 below); the rotation the unit
/// inverse (`NiQuaternion::UnitInverse` into a local, copied into the result), whose matrix
/// (`NiQuaternion::ToRotation`) turns the translation, else only the result's `X` unset and the
/// identity matrix; the translation `-translation` turned and scaled (`x` unset when unset). Parts
/// of the result not named stay as they are.
pub fn hier_invert(e: &mut Engine, this: Ptr, result: Ptr) {
    let (t, r) = (this.addr(), result.addr());
    let unset = unset_word(e);
    let mut scale = 1.0f32.to_bits();
    if unset_at(e, t.wrapping_add(SCALE)) {
        e.mem.set_u32(r.wrapping_add(SCALE), unset);
    } else {
        scale = if float_precision() {
            inverse_scale::<f32>(e, t)
        } else {
            inverse_scale::<f64>(e, t)
        };
        e.mem.set_u32(r.wrapping_add(SCALE), scale);
    }
    e.with_stack(0x40, |e, locals| {
        let quaternion_at = locals.addr();
        let matrix = quaternion_at.wrapping_add(0x10);
        copy_words(e, IDENTITY_MATRIX, matrix, 9);
        if unset_at(e, t.wrapping_add(ROTATE_X)) {
            e.mem.set_u32(r.wrapping_add(ROTATE_X), unset);
        } else {
            let inverse = typed_call!(
                anim_keys::FAMILY,
                0x00a6_dc00,
                quaternion::unit_inverse(e, locals.cast(), Ptr::new(t.wrapping_add(ROTATE)))
            );
            copy_words(e, inverse.addr(), r.wrapping_add(ROTATE), 4);
            typed_call!(
                FAMILY,
                0x004f_0180,
                bip::to_rotation(e, Ptr::new(r.wrapping_add(ROTATE)), Ptr::new(matrix))
            );
        }
        if unset_at(e, t) {
            e.mem.set_u32(r, unset);
            return;
        }
        let words = if float_precision() {
            inverted_translation::<f32>(e, t, matrix, scale)
        } else {
            inverted_translation::<f64>(e, t, matrix, scale)
        };
        for (i, word) in (0u32..).zip(words) {
            e.mem.set_u32(r.wrapping_add(4 * i), word);
        }
    });
}

/// A result's start (as `HierApply` and the product make it): the scale unset, the translation's
/// and the rotation's words from the fresh transform's.
fn start_result(e: &mut Engine, r: u32) {
    let unset = unset_word(e);
    e.mem.set_u32(r.wrapping_add(SCALE), unset);
    copy_words(e, FRESH_TRANSLATE, r, 3);
    copy_words(e, FRESH_ROTATE, r.wrapping_add(ROTATE), 4);
}

/// The product of the two scales at precision `R`, as the float stored.
fn scale_product<R: Real>(e: &Engine, t: u32, o: u32) -> u32 {
    (ld::<R>(e, o.wrapping_add(SCALE)) * ld::<R>(e, t.wrapping_add(SCALE))).store()
}

/// `this` rotation times `other`'s (`NiQuaternion::operator*` into the local `q`) normalized
/// (`NiQuaternion::Normalize`), copied into the result's rotation.
fn rotation_product(e: &mut Engine, t: u32, o: u32, q: u32, r: u32) {
    typed_call!(
        anim_keys::FAMILY,
        0x00a2_bcf0,
        quaternion::product(
            e,
            Ptr::new(t.wrapping_add(ROTATE)),
            Ptr::new(q),
            Ptr::new(o.wrapping_add(ROTATE))
        )
    );
    typed_call!(FAMILY, 0x00a3_8560, blend::normalize(e, Ptr::new(q)));
    copy_words(e, q, r.wrapping_add(ROTATE), 4);
}

/// [`hier_apply`]'s translation at precision `R`: `this` translation plus the turned point (at
/// `turned`) scaled by `factor`.
fn applied_translation<R: Real>(e: &Engine, t: u32, turned: u32, factor: u32) -> [u32; 3] {
    let f = R::load(factor);
    let w = [
        round(f * ld::<R>(e, turned)),
        round(ld::<R>(e, turned.wrapping_add(4)) * f),
        round(f * ld::<R>(e, turned.wrapping_add(8))),
    ];
    [0u32, 1, 2].map(|i| (ld::<R>(e, t.wrapping_add(4 * i)) + w[i as usize]).store())
}

// Typed from 00a38830
/// `NiQuatTransform::HierApply` (Xbox PDB; `thiscall(transform, result, other)`, answers
/// `result`): the result starts unset; with both scales set its scale is their product; with both
/// rotations set its rotation is `this * other` normalized and this rotation's matrix
/// (`NiQuaternion::ToRotation`) turns the other translation, else only the result's `X` unset and
/// the identity matrix; with both translations set the result's translation is this translation
/// plus the turned other translation scaled by the scale product (1 when either scale is unset),
/// else its `x` unset.
pub fn hier_apply(e: &mut Engine, this: Ptr, result: Ptr, other: Ptr) -> Ptr {
    let (t, r, o) = (this.addr(), result.addr(), other.addr());
    start_result(e, r);
    let mut factor = 1.0f32.to_bits();
    if !unset_at(e, t.wrapping_add(SCALE)) && !unset_at(e, o.wrapping_add(SCALE)) {
        factor = if float_precision() {
            scale_product::<f32>(e, t, o)
        } else {
            scale_product::<f64>(e, t, o)
        };
        e.mem.set_u32(r.wrapping_add(SCALE), factor);
    } else {
        let unset = unset_word(e);
        e.mem.set_u32(r.wrapping_add(SCALE), unset);
    }
    e.with_stack(0x40, |e, locals| {
        let q = locals.addr();
        let matrix = q.wrapping_add(0x10);
        copy_words(e, IDENTITY_MATRIX, matrix, 9);
        if !unset_at(e, t.wrapping_add(ROTATE_X)) && !unset_at(e, o.wrapping_add(ROTATE_X)) {
            rotation_product(e, t, o, q, r);
            typed_call!(
                FAMILY,
                0x004f_0180,
                bip::to_rotation(e, Ptr::new(t.wrapping_add(ROTATE)), Ptr::new(matrix))
            );
        } else {
            let unset = unset_word(e);
            e.mem.set_u32(r.wrapping_add(ROTATE_X), unset);
        }
        if unset_at(e, t) || unset_at(e, o) {
            let unset = unset_word(e);
            e.mem.set_u32(r, unset);
            return;
        }
        let turned = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(e, Ptr::new(matrix), Ptr::new(q), Ptr::new(o))
        )
        .addr();
        let words = if float_precision() {
            applied_translation::<f32>(e, t, turned, factor)
        } else {
            applied_translation::<f64>(e, t, turned, factor)
        };
        for (i, word) in (0u32..).zip(words) {
            e.mem.set_u32(r.wrapping_add(4 * i), word);
        }
    });
    result
}

/// [`product`]'s translation at precision `R`: the sums of the two translations.
fn summed_translation<R: Real>(e: &Engine, t: u32, o: u32) -> [u32; 3] {
    [0u32, 1, 2].map(|i| {
        (ld::<R>(e, o.wrapping_add(4 * i)) + ld::<R>(e, t.wrapping_add(4 * i))).store()
    })
}

// Typed from 00a38a00
/// The transforms' product without turning the translation (`thiscall(transform, result, other)`,
/// no name in the engine map; answers `result`): the result starts unset; with both scales set its
/// scale is their product; with both rotations set its rotation is `this * other` normalized, else
/// its `X` unset; with both translations set its translation is their sum, else its `x` unset.
pub fn product(e: &mut Engine, this: Ptr, result: Ptr, other: Ptr) -> Ptr {
    let (t, r, o) = (this.addr(), result.addr(), other.addr());
    start_result(e, r);
    if !unset_at(e, t.wrapping_add(SCALE)) && !unset_at(e, o.wrapping_add(SCALE)) {
        let scale = if float_precision() {
            scale_product::<f32>(e, t, o)
        } else {
            scale_product::<f64>(e, t, o)
        };
        e.mem.set_u32(r.wrapping_add(SCALE), scale);
    } else {
        let unset = unset_word(e);
        e.mem.set_u32(r.wrapping_add(SCALE), unset);
    }
    if !unset_at(e, t.wrapping_add(ROTATE_X)) && !unset_at(e, o.wrapping_add(ROTATE_X)) {
        e.with_stack(0x10, |e, q| rotation_product(e, t, o, q.addr(), r));
    } else {
        let unset = unset_word(e);
        e.mem.set_u32(r.wrapping_add(ROTATE_X), unset);
    }
    if unset_at(e, t) || unset_at(e, o) {
        let unset = unset_word(e);
        e.mem.set_u32(r, unset);
        return result;
    }
    let words = if float_precision() {
        summed_translation::<f32>(e, t, o)
    } else {
        summed_translation::<f64>(e, t, o)
    };
    for (i, word) in (0u32..).zip(words) {
        e.mem.set_u32(r.wrapping_add(4 * i), word);
    }
    result
}
