//! `NiBlendAccumTransformInterpolator`: the accumulation root's transform (an actor's movement
//! from its animation) each frame, from one interpolator or several blended by their weights,
//! each item keeping its last value, its delta since and a reference frame (`AccumArrayItem`, 0x68
//! bytes on PC: the last time +0, the last value +4, the delta +0x24, the reference frame's matrix
//! +0x44), and the accumulated transform (+0x30) the deltas are applied onto. Its fields as the
//! code reads them (`NiBlendInterpolator`, Xbox PDB): the last time (+8), the flags (+0xc, bit 0:
//! manager controlled), the array size (+0xd), the interpolator count (+0xe), the single index
//! (+0xf), the item array (+0x14, 0x18 bytes each: the interpolator, the normalized weight +8, the
//! update time +0x14), the single time (+0x20); the accumulation array (+0x50) and the reset mark
//! (+0x54).
//!
//! The blend is native maths at the running thread's precision ([`Real`]), each float the exe
//! stores rounded to a float; the rotations' negation and weighting are done in place (the exe calls
//! `NiQuaternion::operator-` and its scaling `00a39120` on locals). The transforms' algebra
//! (`HierApply`, `HierInvert`, the product and the inverse) and the quaternions' are this family's
//! and the keys family's, called directly; each interpolator's own `Update` (slot +0x8c) and active
//! range (slot +0xc0) stay virtual calls; `ComputeNormalizedWeights` and the blend itself (`00a39960`)
//! are called by address from `Update`, since kNVSE replaces both (`overridable.tsv`). The locals
//! the exe hands its callees sit where its frame has them, so the callees see the same words.

use super::transform::{self, all_unset_at, copy_words, unset_at, ROTATE, SCALE};
use super::{bip, FAMILY};
use crate::anim_keys::{self, quaternion};
use crate::native::{float_precision, Real};
use crate::{crt, dispatch};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The fields.
const LAST_TIME: u32 = 0x8;
const FLAGS: u32 = 0xc;
const MANAGER_CONTROLLED: u8 = 1;
const ARRAY_SIZE: u32 = 0xd;
const INTERP_COUNT: u32 = 0xe;
const SINGLE_INDEX: u32 = 0xf;
const INTERP_ARRAY: u32 = 0x14;
const SINGLE_TIME: u32 = 0x20;
const ITEM_SIZE: u32 = 0x18;
const ITEM_NORMALIZED_WEIGHT: u32 = 0x8;
const ITEM_UPDATE_TIME: u32 = 0x14;
const ACCUMULATED: u32 = 0x30;
const ACCUM_ARRAY: u32 = 0x50;
const RESET: u32 = 0x54;
const ACCUM_ITEM_SIZE: u32 = 0x68;
const LAST_VALUE: u32 = 0x4;
const DELTA_VALUE: u32 = 0x24;
const REF_FRAME: u32 = 0x44;
/// `NiInterpolator::INVALID_FLOAT` (`0109696c`, `-FLT_MAX`), the smallest weight the blend takes
/// (`010718c0`, the float 1e-5) and the float 0.0 its dot products are compared with (`01011d78`).
const INVALID_FLOAT: u32 = 0x0109_696c;
const SMALL_WEIGHT: u32 = 0x0107_18c0;
const ZERO: u32 = 0x0101_1d78;
/// Words copied as they are: the zero translation (`011f426c`, three) and the identity rotation
/// (`011a9ea4`, four).
const ZERO_TRANSLATE: u32 = 0x011f_426c;
const IDENTITY_ROTATE: u32 = 0x011a_9ea4;
/// The interpolators' transform `Update` (slot +0x8c, `(time, object, transform)`) and
/// `GetActiveTimeRange` (slot +0xc0, `(&begin, &end)`).
const SLOT_UPDATE_TRANSFORM: u32 = 0x8c;
const SLOT_ACTIVE_TIME_RANGE: u32 = 0xc0;
/// `NiBlendInterpolator::ComputeNormalizedWeights` (`00a37260`) and the blend (`00a39960`): by
/// address, since kNVSE replaces both.
const COMPUTE_NORMALIZED_WEIGHTS: u32 = 0x00a3_7260;
const BLEND: u32 = 0x00a3_9960;

fn byte(e: &Engine, this: u32, offset: u32) -> u8 {
    e.mem.u8(this.wrapping_add(offset))
}

/// The accumulation item of base item `index`.
fn accum_item(e: &Engine, this: u32, index: u32) -> u32 {
    e.mem
        .u32(this.wrapping_add(ACCUM_ARRAY))
        .wrapping_add(index.wrapping_mul(ACCUM_ITEM_SIZE))
}

/// The base item `index`'s interpolator.
fn interpolator(e: &Engine, this: u32, index: u32) -> u32 {
    let array = e.mem.u32(this.wrapping_add(INTERP_ARRAY));
    e.mem.u32(array.wrapping_add(index.wrapping_mul(ITEM_SIZE)))
}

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

/// Two float words' values compared as the x87 compares them (a NaN equals nothing).
#[inline(always)]
fn same(a: u32, b: u32) -> bool {
    f32::from_bits(a) == f32::from_bits(b)
}

/// The interpolator's transform at `time` into `out` (slot +0x8c).
fn update_child(e: &mut Engine, child: u32, time: u32, object: u32, out: u32) {
    e.vcall(child, SLOT_UPDATE_TRANSFORM, &args![time, object, out]);
}

/// A fresh transform at `at` ([`transform::construct`]).
fn construct(e: &mut Engine, at: u32) {
    typed_call!(FAMILY, 0x0049_4260, transform::construct(e, Ptr::new(at)));
}

/// `this` transform combined with `other` by `HierApply` into a local, its eight words copied to
/// `to`.
fn hier_apply_into(e: &mut Engine, this: u32, other: u32, to: u32) {
    e.with_stack(0x20, |e, result| {
        let answer = typed_call!(
            FAMILY,
            0x00a3_8830,
            transform::hier_apply(e, Ptr::new(this), result, Ptr::new(other))
        );
        copy_words(e, answer.addr(), to, 8);
    });
}

/// `this` transform times `other` (the product, `00a38a00`) into a local, copied to `to`.
fn product_into(e: &mut Engine, this: u32, other: u32, to: u32) {
    e.with_stack(0x20, |e, result| {
        let answer = typed_call!(
            FAMILY,
            0x00a3_8a00,
            transform::product(e, Ptr::new(this), result, Ptr::new(other))
        );
        copy_words(e, answer.addr(), to, 8);
    });
}

// Typed from 00a39530
/// The single interpolator's step of `StoreSingleValue` (`thiscall(this, time, object)`, no name in
/// the engine map): unless `time` is the single accumulation item's last time, when time went back
/// (the last time is after `time`) the item's delta is made once (while every part of it is unset)
/// from the interpolator's active range: its transform at the end combined (`HierApply`) with the
/// inverse (`HierInvert`) of its transform at the begin; and the delta is applied onto the
/// accumulated transform when that is set. Then the item's last value is the interpolator's
/// transform at `time`. The last time becomes `time`.
pub fn single_step(e: &mut Engine, this: Ptr, time: f32, object: Ptr) {
    let t = this.addr();
    let index = u32::from(byte(e, t, SINGLE_INDEX));
    let item = accum_item(e, t, index);
    let child = interpolator(e, t, index);
    let time_bits = x87_quiet_bits(time.to_bits());
    let last_time = e.mem.u32(item);
    if !same(time_bits, last_time) {
        if f32::from_bits(last_time) > f32::from_bits(time_bits) {
            let delta = item.wrapping_add(DELTA_VALUE);
            if all_unset_at(e, delta) {
                e.with_stack(0x90, |e, frame| {
                    let frame = frame.addr();
                    let (end, begin) = (frame, frame + 4);
                    let at_begin = frame + 0x8;
                    let at_end = frame + 0x28;
                    let inverse = frame + 0x48;
                    let result = frame + 0x68;
                    e.vcall(child, SLOT_ACTIVE_TIME_RANGE, &args![begin, end]);
                    construct(e, at_begin);
                    let begin_time = x87_quiet_bits(e.mem.u32(begin));
                    update_child(e, child, begin_time, object.addr(), at_begin);
                    construct(e, at_end);
                    let end_time = x87_quiet_bits(e.mem.u32(end));
                    update_child(e, child, end_time, object.addr(), at_end);
                    construct(e, inverse);
                    typed_call!(
                        FAMILY,
                        0x00a3_86a0,
                        transform::hier_invert(e, Ptr::new(at_begin), Ptr::new(inverse))
                    );
                    let answer = typed_call!(
                        FAMILY,
                        0x00a3_8830,
                        transform::hier_apply(
                            e,
                            Ptr::new(at_end),
                            Ptr::new(result),
                            Ptr::new(inverse)
                        )
                    );
                    copy_words(e, answer.addr(), delta, 8);
                });
            }
            let accumulated = t.wrapping_add(ACCUMULATED);
            if !all_unset_at(e, accumulated) {
                hier_apply_into(e, accumulated, delta, accumulated);
            }
        }
        update_child(
            e,
            child,
            time_bits,
            object.addr(),
            item.wrapping_add(LAST_VALUE),
        );
    }
    e.mem.set_u32(item, time_bits);
}

// Typed from 00a397b0
/// `NiBlendAccumTransformInterpolator::StoreSingleValue` (Xbox PDB; `thiscall(this, time, object,
/// out)`): false at the invalid time (the single time when manager controlled). Otherwise the
/// single step ([`single_step`]); when marked for reset or the accumulated transform is unset, the
/// accumulated transform becomes the inverse (`HierInvert`) of the single item's last value (applied
/// onto the accumulated transform when that is set) and the reset mark is cleared. False while the
/// accumulated transform is unset; otherwise `out` is the accumulated transform applied to the last
/// value (`HierApply`), true.
pub fn store_single_value(e: &mut Engine, this: Ptr, time: f32, object: Ptr, out: Ptr) -> bool {
    let t = this.addr();
    let mut time_bits = time.to_bits();
    if byte(e, t, FLAGS) & MANAGER_CONTROLLED != 0 {
        time_bits = e.mem.u32(t.wrapping_add(SINGLE_TIME));
    }
    let time_bits = x87_quiet_bits(time_bits);
    if same(e.mem.u32(INVALID_FLOAT), time_bits) {
        return false;
    }
    typed_call!(
        FAMILY,
        0x00a3_9530,
        single_step(e, this, f32::from_bits(time_bits), object)
    );
    let accumulated = t.wrapping_add(ACCUMULATED);
    let unset = |e: &Engine| all_unset_at(e, accumulated);
    if byte(e, t, RESET) != 0 || unset(e) {
        e.with_stack(0x40, |e, frame| {
            let inverse = frame.addr();
            let result = inverse + 0x20;
            copy_words(e, transform::FRESH_TRANSLATE, inverse, 3);
            copy_words(e, transform::FRESH_ROTATE, inverse + ROTATE, 4);
            let scale = transform::unset_word(e);
            e.mem.set_u32(inverse + SCALE, scale);
            let index = u32::from(byte(e, t, SINGLE_INDEX));
            let last = accum_item(e, t, index).wrapping_add(LAST_VALUE);
            typed_call!(
                FAMILY,
                0x00a3_86a0,
                transform::hier_invert(e, Ptr::new(last), Ptr::new(inverse))
            );
            let source = if unset(e) {
                inverse
            } else {
                typed_call!(
                    FAMILY,
                    0x00a3_8830,
                    transform::hier_apply(
                        e,
                        Ptr::new(accumulated),
                        Ptr::new(result),
                        Ptr::new(inverse)
                    )
                )
                .addr()
            };
            copy_words(e, source, accumulated, 8);
        });
        e.mem.set_u8(t.wrapping_add(RESET), 0);
    }
    if unset(e) {
        return false;
    }
    let index = u32::from(byte(e, t, SINGLE_INDEX));
    let last = accum_item(e, t, index).wrapping_add(LAST_VALUE);
    hier_apply_into(e, accumulated, last, out.addr());
    true
}

// Typed from 00a39f60
/// One item's step of `Update` (`thiscall(this, index, time, object)`, no name in the engine map;
/// the index is the low byte of the word): without an interpolator, or at its last time, the
/// item's delta becomes the identity (zero translation, identity rotation, scale 1) and its last
/// time `time`. Otherwise, when marked for reset or its last value is unset, the last value is the
/// interpolator's transform at `time` and the reference frame the matrix (`ToRotation`) of the
/// accumulated rotation (the identity when unset) times the unit inverse of the last rotation (the
/// identity when unset). Unless time went back without a reset, the delta is the inverse of the
/// last value times the new value at `time`, its translation turned by the reference frame (when
/// set). When time went back the delta runs across the loop: from the last value to the range's
/// end, the reference frame made again from the begin transform, the last value becoming the
/// begin's inverse times the new value (translation turned), and the delta then times it. Either
/// way the new value becomes the last value, the reset mark is cleared and the last time is `time`.
pub fn item_step(e: &mut Engine, this: Ptr, index: u32, time: f32, object: Ptr) {
    let t = this.addr();
    let object = object.addr();
    let index = index & 0xff;
    let item = accum_item(e, t, index);
    let child = interpolator(e, t, index);
    let time_bits = x87_quiet_bits(time.to_bits());
    if child == 0 || same(time_bits, e.mem.u32(item)) {
        copy_words(e, ZERO_TRANSLATE, item.wrapping_add(DELTA_VALUE), 3);
        copy_words(
            e,
            IDENTITY_ROTATE,
            item.wrapping_add(DELTA_VALUE + ROTATE),
            4,
        );
        e.mem
            .set_u32(item.wrapping_add(DELTA_VALUE + SCALE), 1.0f32.to_bits());
        e.mem.set_u32(item, time_bits);
        return;
    }
    let last = item.wrapping_add(LAST_VALUE);
    let delta = item.wrapping_add(DELTA_VALUE);
    let frame_matrix = item.wrapping_add(REF_FRAME);
    let accumulated_rotate = t.wrapping_add(ACCUMULATED + ROTATE);
    e.with_stack(0xe0, |e, frame| {
        let frame = frame.addr();
        // The exe's locals, where its frame has them.
        let point = frame + 0x14;
        let first_quaternion = frame + 0x24;
        let range_begin = frame + 0x34;
        let range_end = frame + 0x38;
        let product = frame + 0x3c;
        let now = frame + 0x4c;
        let scratch = frame + 0x6c;
        let at_end = frame + 0x8c;
        let at_begin = frame + 0xac;
        let result = frame + 0xcc;
        // The accumulated rotation (the identity when unset) times the unit inverse of the rotation
        // at `inverse_of` (the identity when unset), through the locals `left` and `right`, its
        // matrix the reference frame.
        let reference_frame = |e: &mut Engine, inverse_of: u32, left: u32, right: u32| {
            copy_words(e, IDENTITY_ROTATE, left, 4);
            if !unset_at(e, accumulated_rotate + 4) {
                copy_words(e, accumulated_rotate, left, 4);
            }
            copy_words(e, IDENTITY_ROTATE, right, 4);
            if !unset_at(e, inverse_of + 4) {
                let answer = typed_call!(
                    anim_keys::FAMILY,
                    0x00a6_dc00,
                    quaternion::unit_inverse(e, Ptr::new(result), Ptr::new(inverse_of))
                );
                copy_words(e, answer.addr(), right, 4);
            }
            typed_call!(
                anim_keys::FAMILY,
                0x00a2_bcf0,
                quaternion::product(e, Ptr::new(left), Ptr::new(product), Ptr::new(right))
            );
            typed_call!(
                FAMILY,
                0x004f_0180,
                bip::to_rotation(e, Ptr::new(product), Ptr::new(frame_matrix))
            );
        };
        // The translation of the transform at `at` turned by the reference frame, when set.
        let turn = |e: &mut Engine, at: u32| {
            if !unset_at(e, at) {
                let answer = typed_call!(
                    dispatch::FAMILY,
                    0x004b_4500,
                    dispatch::math::rotate(
                        e,
                        Ptr::new(frame_matrix),
                        Ptr::new(point),
                        Ptr::new(at)
                    )
                );
                copy_words(e, answer.addr(), at, 3);
            }
        };
        let inverse = |e: &mut Engine, of: u32, out: u32| {
            typed_call!(
                FAMILY,
                0x00a3_85d0,
                transform::inverse(e, Ptr::new(of), Ptr::new(out))
            );
        };
        if byte(e, t, RESET) != 0
            || typed_call!(FAMILY, 0x00a3_9180, transform::all_unset(e, Ptr::new(last)))
        {
            update_child(e, child, time_bits, object, last);
            reference_frame(e, last + ROTATE, first_quaternion, point);
        }
        let went_back = f32::from_bits(e.mem.u32(item)) > f32::from_bits(time_bits);
        if !went_back || byte(e, t, RESET) != 0 {
            construct(e, now);
            update_child(e, child, time_bits, object, now);
            construct(e, at_end);
            inverse(e, last, at_end);
            product_into(e, at_end, now, delta);
            turn(e, delta);
        } else {
            e.vcall(
                child,
                SLOT_ACTIVE_TIME_RANGE,
                &args![range_begin, range_end],
            );
            construct(e, at_end);
            let end_time = x87_quiet_bits(e.mem.u32(range_end));
            update_child(e, child, end_time, object, at_end);
            construct(e, at_begin);
            let begin_time = x87_quiet_bits(e.mem.u32(range_begin));
            update_child(e, child, begin_time, object, at_begin);
            construct(e, now);
            update_child(e, child, time_bits, object, now);
            construct(e, scratch);
            inverse(e, last, scratch);
            product_into(e, scratch, at_end, delta);
            turn(e, delta);
            reference_frame(e, at_begin + ROTATE, point, first_quaternion);
            inverse(e, at_begin, scratch);
            product_into(e, scratch, now, last);
            turn(e, last);
            product_into(e, delta, last, delta);
        }
        copy_words(e, now, last, 8);
    });
    e.mem.set_u8(t.wrapping_add(RESET), 0);
    e.mem.set_u32(item, time_bits);
}

/// The blend's running sums.
struct Sums<R> {
    translate: [R; 3],
    rotate: [R; 4],
    scale: R,
    translate_weight: R,
    scale_weight: R,
    translated: bool,
    rotated: bool,
    scaled: bool,
    first_rotation: bool,
}

/// One item's transform (`part`, eight words) added to the sums with its weight `w` (the exe reads
/// it again for each part; nothing writes it between).
fn add_part<R: Real>(e: &Engine, s: &mut Sums<R>, part: [u32; 8], w: R) {
    let v = part.map(R::load);
    if unset_bits(part[0]) {
        s.translate_weight = round(s.translate_weight - w);
    } else {
        s.translated = true;
        let p = [round(v[0] * w), round(v[1] * w), round(w * v[2])];
        s.translate[0] = round(p[0] + s.translate[0]);
        s.translate[1] = round(s.translate[1] + p[1]);
        s.translate[2] = round(s.translate[2] + p[2]);
    }
    if !unset_bits(part[4]) {
        let mut q = [v[3], v[4], v[5], v[6]];
        if s.first_rotation {
            s.first_rotation = false;
        } else {
            let r = &s.rotate;
            let dot = round(((q[1] * r[1] + q[0] * r[0]) + q[2] * r[2]) + q[3] * r[3]);
            if dot < ld::<R>(e, ZERO) {
                // `NiQuaternion::operator-` into a local, copied back.
                q = q.map(|c| -c);
            }
        }
        // The quaternion times the weight (`00a39120`: each component rounded to a float), then
        // added to the sum, each stored as a float.
        let scaled = [
            round(q[0] * w),
            round(q[1] * w),
            round(q[2] * w),
            round(q[3] * w),
        ];
        for (sum, value) in s.rotate.iter_mut().zip(scaled) {
            *sum = round(value + *sum);
        }
        s.rotated = true;
    }
    if unset_bits(part[7]) {
        s.scale_weight = round(s.scale_weight - w);
    } else {
        s.scaled = true;
        s.scale = round(v[7] * w + s.scale);
    }
}

/// Whether a part's float word is unset (`-FLT_MAX`).
#[inline(always)]
fn unset_bits(word: u32) -> bool {
    f64::from(f32::from_bits(word)) == f64::from(f32::MIN)
}

/// The C runtime's root of a float (`_CIsqrt`, typed), at precision `R`, rounded to a float.
fn root<R: Real>(e: &mut Engine, value: R) -> R {
    let wide = value.wide();
    let answer = typed_call!(crt::FAMILY, 0x00ec_6040, crt::math::ci_sqrt(e, wide));
    round(R::narrow(answer))
}

/// [`blend`] at precision `R`.
fn blend_at<R: Real>(e: &mut Engine, this: u32, out: u32) -> bool {
    let words = |e: &Engine, at: u32| [0u32, 1, 2].map(|i| e.mem.u32(at.wrapping_add(4 * i)));
    let mut s = Sums {
        translate: words(e, ZERO_TRANSLATE).map(R::load),
        rotate: [R::ZERO; 4],
        scale: R::ZERO,
        translate_weight: R::ONE,
        scale_weight: R::ONE,
        translated: false,
        rotated: false,
        scaled: false,
        first_rotation: true,
    };
    e.with_stack(0xa0, |e, frame| {
        let frame = frame.addr();
        let fresh = frame + 0x60;
        let product = frame + 0x80;
        let accumulated = this.wrapping_add(ACCUMULATED);
        let was_reset = all_unset_at(e, accumulated);
        if was_reset {
            copy_words(e, ZERO_TRANSLATE, accumulated, 3);
            copy_words(e, IDENTITY_ROTATE, accumulated + ROTATE, 4);
            e.mem.set_u32(accumulated + SCALE, 1.0f32.to_bits());
        }
        let small = f32::from_bits(e.mem.u32(SMALL_WEIGHT));
        let mut index = 0u32;
        while index < u32::from(byte(e, this, ARRAY_SIZE)) {
            let entry = e
                .mem
                .u32(this.wrapping_add(INTERP_ARRAY))
                .wrapping_add(index * ITEM_SIZE);
            let accum = accum_item(e, this, index);
            index += 1;
            if e.mem.u32(entry) == 0 {
                continue;
            }
            let weight = e.mem.u32(entry.wrapping_add(ITEM_NORMALIZED_WEIGHT));
            if small.partial_cmp(&f32::from_bits(weight)) != Some(core::cmp::Ordering::Less) {
                continue;
            }
            let source = accum.wrapping_add(if was_reset { LAST_VALUE } else { DELTA_VALUE });
            let mut part = [0u32; 8];
            for (i, word) in (0u32..).zip(part.iter_mut()) {
                *word = e.mem.u32(source.wrapping_add(4 * i));
            }
            add_part(e, &mut s, part, R::load(weight));
        }
        if !s.translated && !s.rotated && !s.scaled {
            return false;
        }
        let unset = transform::unset_word(e);
        e.mem.set_u32(fresh + SCALE, unset);
        copy_words(e, transform::FRESH_TRANSLATE, fresh, 3);
        copy_words(e, transform::FRESH_ROTATE, fresh + ROTATE, 4);
        if s.translated {
            let reciprocal = round(R::ONE / s.translate_weight);
            let t = s.translate;
            e.mem.set_u32(fresh, (reciprocal * t[0]).store());
            e.mem.set_u32(fresh + 4, (t[1] * reciprocal).store());
            e.mem.set_u32(fresh + 8, (reciprocal * t[2]).store());
        }
        if s.rotated {
            let [qw, qx, qy, qz] = s.rotate;
            let length = round(((qx * qx + qw * qw) + qy * qy) + qz * qz);
            let length = root(e, length);
            let reciprocal = round(R::ONE / length);
            let q = [
                reciprocal * qw,
                qx * reciprocal,
                qy * reciprocal,
                reciprocal * qz,
            ];
            for (i, value) in (0u32..).zip(q) {
                e.mem.set_u32(fresh + ROTATE + 4 * i, value.store());
            }
        }
        if s.scaled && s.scale_weight > R::load(small.to_bits()) {
            let scale = R::ONE / s.scale_weight * s.scale;
            e.mem.set_u32(fresh + SCALE, scale.store());
        }
        product_into_at(e, accumulated, fresh, product);
        if all_unset_at(e, accumulated) {
            return false;
        }
        copy_words(e, accumulated, out, 8);
        true
    })
}

/// `this` times `other` (the product) into the local `result`, copied over `this`.
fn product_into_at(e: &mut Engine, this: u32, other: u32, result: u32) {
    let answer = typed_call!(
        FAMILY,
        0x00a3_8a00,
        transform::product(e, Ptr::new(this), Ptr::new(result), Ptr::new(other))
    );
    copy_words(e, answer.addr(), this, 8);
}

// Typed from 00a39960
/// The blend of `Update` (`thiscall(this, time, object, out)`, no name in the engine map; the time
/// and object are not read; kNVSE replaces it, so `Update` calls it by address): when the
/// accumulated transform is unset it becomes the identity, and the items' last values are blended
/// instead of their deltas. Every item with an interpolator and a normalized weight above 1e-5 adds
/// its weighted transform: the translation (else its weight comes off the translation total, from
/// 1), the rotation (each after the first negated when its dot product with the running sum is
/// negative), the scale (else its weight comes off the scale total). Nothing summed: false.
/// Otherwise a fresh transform gets the translation divided by its total, the rotation sum
/// normalized (`1 / sqrt` of its squared length, `_CIsqrt`), the scale sum divided by its total when
/// that is above 1e-5; the accumulated transform becomes itself times that transform (`00a38a00`),
/// and the answer is whether it is set, copied to `out` when it is.
pub fn blend(e: &mut Engine, this: Ptr, _time: u32, _object: u32, out: Ptr) -> bool {
    if float_precision() {
        blend_at::<f32>(e, this.addr(), out.addr())
    } else {
        blend_at::<f64>(e, this.addr(), out.addr())
    }
}

// Typed from 00a3a580
/// `NiBlendAccumTransformInterpolator::Update` (Xbox PDB; `thiscall(this, time, object, out)`):
/// with one interpolator [`store_single_value`]; with more `ComputeNormalizedWeights` (by address),
/// then each item with an interpolator and a weight that is not 0 steps its accumulation
/// ([`item_step`], at its update time when manager controlled, unless that is the invalid time),
/// then the blend (`00a39960`, by address); with none false. The last time becomes `time`. The word
/// [`item_step`] gets as its index is the exe's local: `this`'s upper three bytes with the index in
/// the low byte.
pub fn update(e: &mut Engine, this: Ptr, time: f32, object: Ptr, out: Ptr) -> bool {
    let t = this.addr();
    let time_bits = x87_quiet_bits(time.to_bits());
    let count = byte(e, t, INTERP_COUNT);
    let answer = if count == 1 {
        typed_call!(
            FAMILY,
            0x00a3_97b0,
            store_single_value(e, this, f32::from_bits(time_bits), object, out)
        )
    } else if count > 0 {
        e.call(COMPUTE_NORMALIZED_WEIGHTS, &args![this]);
        let mut index = 0u8;
        while index < byte(e, t, ARRAY_SIZE) {
            let entry = e
                .mem
                .u32(t.wrapping_add(INTERP_ARRAY))
                .wrapping_add(u32::from(index) * ITEM_SIZE);
            let weight = f32::from_bits(e.mem.u32(entry.wrapping_add(ITEM_NORMALIZED_WEIGHT)));
            if e.mem.u32(entry) != 0 && weight != 0.0 {
                let mut item_time = time_bits;
                if byte(e, t, FLAGS) & MANAGER_CONTROLLED != 0 {
                    item_time = x87_quiet_bits(e.mem.u32(entry.wrapping_add(ITEM_UPDATE_TIME)));
                }
                if !same(e.mem.u32(INVALID_FLOAT), item_time) {
                    let word = (t & 0xffff_ff00) | u32::from(index);
                    typed_call!(
                        FAMILY,
                        0x00a3_9f60,
                        item_step(e, this, word, f32::from_bits(item_time), object)
                    );
                }
            }
            index = index.wrapping_add(1);
        }
        e.call(BLEND, &args![this, time_bits, object, out]).bool()
    } else {
        false
    };
    e.mem.set_u32(t.wrapping_add(LAST_TIME), time_bits);
    answer
}
