//! The path interpolator (the Xbox PDB's `NiPathInterpolator` source unit): its transform update
//! (the percentage at the time, the path segment holding it, the point there and, when the path is
//! followed, the frame's rotation), the segment searches (by the key times, or at constant speed by
//! arc length) and the arc length itself: the speed along a segment (the length of the position
//! keys' first derivative), the length of a segment up to a ratio (five-point Gauss-Legendre
//! quadrature of the speed) and the total length. The constant speed search runs the length and the
//! speed up to 32 times for each moving path each frame. Native maths at the running thread's
//! precision ([`Real`]).
//!
//! Fields as the code reads them (Xbox PDB): the interpolator's last time (+0x08), flags (+0x0c: bit
//! 4 constant speed, bit 5 follow), last path and percentage indices (+0x10, +0x14), path data
//! (+0x18, an `NiPosData`) and percentage data (+0x1c, an `NiFloatData`: count +0x8, keys +0xc, key
//! type +0x10, key size byte +0x14), partial lengths (+0x20), total length (+0x24), the kept
//! rotation (+0x3c) and position (+0x4c), and the path's last time (+0x58).
//!
//! What stays by address: `CalcRefFrame` (`00a3de50`, only for a followed path), the key types'
//! functions the animation keys family does not know, the allocator's table allocation and free.

use super::FAMILY;
use crate::anim_keys::{float_keys, pos_keys, runs_in_place};
use crate::native::{float_precision, to_float, Real};
use crate::{collision, crt};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The interpolator's fields.
const INTERPOLATOR_LAST_TIME: u32 = 0x08;
const FLAGS: u32 = 0x0c;
const LAST_PATH_INDEX: u32 = 0x10;
const LAST_PERCENT_INDEX: u32 = 0x14;
const PATH_DATA: u32 = 0x18;
const PERCENT_DATA: u32 = 0x1c;
const PARTIAL_LENGTHS: u32 = 0x20;
const TOTAL_LENGTH: u32 = 0x24;
const ROTATION: u32 = 0x3c;
const POSITION: u32 = 0x4c;
const LAST_TIME: u32 = 0x58;
/// The key data's fields.
const DATA_COUNT: u32 = 0x8;
const DATA_KEYS: u32 = 0xc;
const DATA_TYPE: u32 = 0x10;
const DATA_SIZE: u32 = 0x14;
/// The position keys' interpolations and first derivatives, one function per key type (`011f3ca8`,
/// `011f3c18`; `cdecl`, (ratio, key, next key, &vector)), and the Bezier keys' derivative (the
/// animation keys family's).
const INTERPOLATIONS: u32 = 0x011f_3ca8;
const DERIVATIVES: u32 = 0x011f_3c18;
const BEZIER_SLOPE: u32 = 0x00a2_7d60;
/// `NiFloatKey::GenInterp` (the animation keys family's; `cdecl`, (time, keys, key type, count,
/// &last index, key size), ST0).
const FLOAT_GEN_INTERP: u32 = 0x00a2_6b40;
/// `NiPathInterpolator::CalcRefFrame` (`thiscall`, (first, second, ratio, &matrix)).
const CALC_REF_FRAME: u32 = 0x00a3_de50;
/// The allocator's table allocation and free (`cdecl`, one word).
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const TABLE_FREE: u32 = 0x00aa_10f0;
/// The quadrature's five abscissas (`011a854c`) and weights (`011a8538`): read where they are.
const ABSCISSAS: u32 = 0x011a_854c;
const WEIGHTS: u32 = 0x011a_8538;
/// The arc-length search's tolerance (the float 0.0001 as a double at `01032980`), the invalid point
/// (`011a9424`, three floats) and `-FLT_MAX` (`01015f5c`); 1.0's bits.
const ARC_LENGTH_TOLERANCE: u32 = 0x0103_2980;
const INVALID_POINT: u32 = 0x011a_9424;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const ONE_BITS: u32 = 0x3f80_0000;

/// The path data's key type, key size and keys (zeros without path data).
fn path_keys(e: &Engine, this: u32) -> (u32, u32, u32) {
    let data = e.mem.u32(this.wrapping_add(PATH_DATA));
    if data == 0 {
        return (0, 0, 0);
    }
    (
        e.mem.u32(data.wrapping_add(DATA_TYPE)),
        u32::from(e.mem.u8(data.wrapping_add(DATA_SIZE))),
        e.mem.u32(data.wrapping_add(DATA_KEYS)),
    )
}

/// [`speed`] at precision `R`.
fn speed_in<R: Real>(e: &mut Engine, this: u32, first: u32, second: u32, ratio: f32) -> f32 {
    let (key_type, size, keys) = path_keys(e, this);
    let key = size.wrapping_mul(first).wrapping_add(keys);
    let next = size.wrapping_mul(second).wrapping_add(keys);
    let function = e
        .mem
        .u32(DERIVATIVES.wrapping_add(key_type.wrapping_mul(4)));
    let t = x87_quiet_bits(ratio.to_bits());
    let [x, y, z] = e.with_stack(12, |e, vector| {
        let words = args![t, key, next, vector];
        if function == BEZIER_SLOPE && runs_in_place(e, BEZIER_SLOPE, &words) {
            let slope = pos_keys::slope::<R>(e, f32::from_bits(t), key);
            for (i, word) in (0u32..).zip(slope) {
                e.mem.set_u32(vector.addr().wrapping_add(4 * i), word);
            }
        } else {
            e.call(function, &words);
        }
        [0u32, 4, 8].map(|offset| R::load(e.mem.u32(vector.addr().wrapping_add(offset))))
    });
    let squared = R::load((y * y + x * x + z * z).store());
    let root = typed_call!(
        crt::FAMILY,
        0x00ec_6040,
        crt::math::ci_sqrt(e, squared.wide())
    );
    f32::from_bits(x87_quiet_bits(to_float(root).to_bits()))
}

// Typed from 00a3e5f0
/// The path's speed between the keys `first` and `second` at `ratio` (no engine-map name;
/// `thiscall(this, first, second, ratio)`, a float in ST0): the key type's first derivative (the
/// table at `011f3c18`; the Bezier keys' in place when the animation keys family is direct) into a
/// local vector, whose length (`(y*y + x*x) + z*z` stored as a float, through `_CIsqrt`) is the
/// answer, as a float.
pub fn speed(e: &mut Engine, this: Ptr, first: u32, second: u32, ratio: f32) -> f32 {
    if float_precision() {
        speed_in::<f32>(e, this.addr(), first, second, ratio)
    } else {
        speed_in::<f64>(e, this.addr(), first, second, ratio)
    }
}

/// [`length`] at precision `R`.
fn length_in<R: Real>(e: &mut Engine, this: Ptr, first: u32, second: u32, ratio: f32) -> f32 {
    let r = R::load(ratio.to_bits());
    let mut sum = R::ZERO;
    for i in 0..5u32 {
        let abscissa = R::load(e.mem.u32(ABSCISSAS.wrapping_add(4 * i)));
        let at = f32::from_bits(x87_quiet_bits((abscissa * r).store()));
        let v = typed_call!(FAMILY, 0x00a3_e5f0, speed(e, this, first, second, at));
        let weight = R::load(e.mem.u32(WEIGHTS.wrapping_add(4 * i)));
        sum = R::load((R::load(v.to_bits()) * weight + sum).store());
    }
    f32::from_bits(x87_quiet_bits((sum * r).store()))
}

// Typed from 00a3e680
/// The path's length from the key `first` towards `second` up to `ratio` (no engine-map name;
/// `thiscall(this, first, second, ratio)`, a float in ST0): five-point Gauss-Legendre quadrature of
/// the [`speed`] at the abscissas (`011a854c`) scaled by `ratio`, each weighted (`011a8538`) and
/// summed as a float, times `ratio`.
pub fn length(e: &mut Engine, this: Ptr, first: u32, second: u32, ratio: f32) -> f32 {
    if float_precision() {
        length_in::<f32>(e, this, first, second, ratio)
    } else {
        length_in::<f64>(e, this, first, second, ratio)
    }
}

/// The path data's key count (0 without path data).
fn path_key_count(e: &Engine, this: u32) -> u32 {
    let data = e.mem.u32(this.wrapping_add(PATH_DATA));
    if data == 0 {
        0
    } else {
        e.mem.u32(data.wrapping_add(DATA_COUNT))
    }
}

/// The low byte of the flags word (the exe tests its bits through a byte read).
fn flags(e: &Engine, this: u32) -> u8 {
    e.mem.u8(this.wrapping_add(FLAGS))
}

/// Writes the segment search's answer: the two keys and the ratio's bits.
fn answer(e: &mut Engine, outs: [u32; 3], first: u32, second: u32, ratio: u32) {
    e.mem.set_u32(outs[0], first);
    e.mem.set_u32(outs[1], second);
    e.mem.set_u32(outs[2], ratio);
}

/// [`point`] at precision `R`.
fn point_in<R: Real>(e: &mut Engine, this: u32, point: u32, first: u32, second: u32, ratio: f32) {
    let (key_type, size, keys) = path_keys(e, this);
    let key = size.wrapping_mul(first).wrapping_add(keys);
    let next = size.wrapping_mul(second).wrapping_add(keys);
    let function = e
        .mem
        .u32(INTERPOLATIONS.wrapping_add(key_type.wrapping_mul(4)));
    let t = x87_quiet_bits(ratio.to_bits());
    let words = args![t, key, next, point];
    let known = [
        pos_keys::NO_INTERPOLATION,
        pos_keys::LINEAR,
        pos_keys::BEZIER,
        pos_keys::TCB,
    ];
    if known.contains(&function) && runs_in_place(e, function, &words) {
        if let Some(value) = pos_keys::interpolate::<R>(e, function, t, key, next) {
            for (i, word) in (0u32..).zip(value) {
                e.mem.set_u32(point.wrapping_add(4 * i), word);
            }
        }
    } else {
        e.call(function, &words);
    }
}

// Typed from 00a3ddf0
/// The path's point between the keys `first` and `second` at `ratio` (no engine-map name;
/// `thiscall(this, &point, first, second, ratio)`): the key type's interpolation (the table at
/// `011f3ca8`; the animation keys family's four in place when it is direct) into `point`, which it
/// answers. Without path data the key type, size and keys are 0, as the exe reads them.
pub fn point(e: &mut Engine, this: Ptr, point: Ptr, first: u32, second: u32, ratio: f32) -> Ptr {
    if float_precision() {
        point_in::<f32>(e, this.addr(), point.addr(), first, second, ratio);
    } else {
        point_in::<f64>(e, this.addr(), point.addr(), first, second, ratio);
    }
    point
}

/// [`total_length`] at precision `R`.
fn total_length_in<R: Real>(e: &mut Engine, this: Ptr) -> f32 {
    let at = this.addr();
    if R::load(e.mem.u32(at.wrapping_add(TOTAL_LENGTH))) < R::ZERO {
        let count = path_key_count(e, at);
        let old = e.mem.u32(at.wrapping_add(PARTIAL_LENGTHS));
        e.call(TABLE_FREE, &args![old]);
        let bytes = count.wrapping_mul(4);
        let lengths = e.call(TABLE_ALLOCATE, &args![bytes]).u32();
        e.mem.set_u32(at.wrapping_add(PARTIAL_LENGTHS), lengths);
        e.mem.set_u32(lengths, 0);
        let last = count.wrapping_sub(1);
        let mut index = 0u32;
        while index < last {
            let next = index.wrapping_add(1);
            let segment = typed_call!(FAMILY, 0x00a3_e680, length(e, this, index, next, 1.0));
            // The table is read again after each call, as the exe does.
            let lengths = e.mem.u32(at.wrapping_add(PARTIAL_LENGTHS));
            let slot = lengths.wrapping_add(index.wrapping_mul(4));
            let sum = R::load(e.mem.u32(slot)) + R::load(x87_quiet_bits(segment.to_bits()));
            e.mem.set_u32(slot.wrapping_add(4), sum.store());
            index = next;
        }
        let lengths = e.mem.u32(at.wrapping_add(PARTIAL_LENGTHS));
        let total = e.mem.u32(lengths.wrapping_add(bytes).wrapping_sub(4));
        e.mem
            .set_u32(at.wrapping_add(TOTAL_LENGTH), x87_quiet_bits(total));
    }
    f32::from_bits(x87_quiet_bits(e.mem.u32(at.wrapping_add(TOTAL_LENGTH))))
}

// Typed from 00a3e9a0
/// The path's total length (no engine-map name; `thiscall(this)`, a float in ST0): while the total
/// (`+0x24`) is below 0 the partial lengths (`+0x20`) are rebuilt (the old table freed, one float per
/// key allocated, the first 0, each next one the previous plus that segment's [`length`] at ratio 1)
/// and the last becomes the total. With no keys the loop runs to the count's wrap-around and the
/// total is read from the word before the table, as the exe does.
pub fn total_length(e: &mut Engine, this: Ptr) -> f32 {
    if float_precision() {
        total_length_in::<f32>(e, this)
    } else {
        total_length_in::<f64>(e, this)
    }
}

/// `_CIfmod(value, 1.0)` (the C runtime family's), as the x87 holds it.
fn fold<R: Real>(e: &mut Engine, value: R) -> f64 {
    typed_call!(
        crt::FAMILY,
        0x00ec_913a,
        crt::math::ci_fmod(e, value.wide(), 1.0)
    )
}

/// [`constant_speed_segment`] at precision `R`.
fn constant_speed_segment_in<R: Real>(e: &mut Engine, this: Ptr, time: f32, outs: [u32; 3]) {
    let at = this.addr();
    let count = path_key_count(e, at);
    let mut current = R::load(time.to_bits());
    if current == R::ZERO {
        answer(e, outs, 0, 1, 0);
        return;
    }
    if current < R::ZERO {
        let folded = R::load(to_float(fold(e, current)).to_bits());
        current = R::load((folded + R::ONE).store());
    }
    if current == R::ONE {
        answer(
            e,
            outs,
            count.wrapping_sub(2),
            count.wrapping_sub(1),
            ONE_BITS,
        );
        return;
    }
    if R::ONE < current {
        current = R::load(to_float(fold(e, current)).to_bits());
    }
    let distance = (current * R::load(e.mem.u32(at.wrapping_add(TOTAL_LENGTH)))).store();
    let (mut into, mut ratio) = (0u32, 0u32);
    let (mut first, mut second) = (0u32, 1u32);
    let last = count.wrapping_sub(1);
    if last != 0 {
        let lengths = e.mem.u32(at.wrapping_add(PARTIAL_LENGTHS));
        loop {
            let next = e
                .mem
                .u32(lengths.wrapping_add(first.wrapping_mul(4)).wrapping_add(4));
            if R::load(next) >= R::load(distance) {
                let start = R::load(e.mem.u32(lengths.wrapping_add(first.wrapping_mul(4))));
                let end = R::load(e.mem.u32(lengths.wrapping_add(second.wrapping_mul(4))));
                into = (R::load(distance) - start).store();
                ratio = (R::load(into) / (end - start)).store();
                break;
            }
            first = first.wrapping_add(1);
            second = second.wrapping_add(1);
            if first >= last {
                break;
            }
        }
    }
    // Newton's steps on the segment's length against the distance into it.
    let tolerance = e.mem.f64(ARC_LENGTH_TOLERANCE);
    for _ in 0..0x20 {
        let guess = f32::from_bits(x87_quiet_bits(ratio));
        let length = typed_call!(FAMILY, 0x00a3_e680, length(e, this, first, second, guess));
        let error = R::load((R::load(length.to_bits()) - R::load(into)).store());
        if error.wide().abs() <= tolerance {
            break;
        }
        let speed = typed_call!(FAMILY, 0x00a3_e5f0, speed(e, this, first, second, guess));
        ratio = (R::load(ratio) - error / R::load(speed.to_bits())).store();
    }
    answer(e, outs, first, second, x87_quiet_bits(ratio));
}

// Typed from 00a3ea60
/// The constant-speed segment search (no engine-map name; `thiscall(this, time, &first, &second,
/// &ratio)`): the keys and the ratio between them at which the path has covered the fraction `time`
/// of its total length (`+0x24`). Time 0 answers (0, 1, 0); a negative time is folded to
/// `_CIfmod(time, 1) + 1`; time 1 answers (count - 2, count - 1, 1); a time above 1 is folded to
/// `_CIfmod(time, 1)`. The partial lengths give the segment holding `time * total` and a linear
/// first guess (the first segment and ratio 0 when none holds it), refined by up to 32 Newton steps
/// ([`length`] against the distance into the segment, over the [`speed`]) until the error is within
/// the float 0.0001 as a double (`01032980`).
pub fn constant_speed_segment(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    first: Ptr,
    second: Ptr,
    ratio: Ptr,
) {
    let outs = [first.addr(), second.addr(), ratio.addr()];
    if float_precision() {
        constant_speed_segment_in::<f32>(e, this, time, outs);
    } else {
        constant_speed_segment_in::<f64>(e, this, time, outs);
    }
}

/// [`segment`] at precision `R`, without constant speed.
fn segment_in<R: Real>(e: &mut Engine, at: u32, time: f32, outs: [u32; 3]) {
    let count = path_key_count(e, at);
    let (_, size, keys) = path_keys(e, at);
    let time = R::load(time.to_bits());
    let key_time =
        |e: &Engine, index: u32| R::load(e.mem.u32(size.wrapping_mul(index).wrapping_add(keys)));
    if key_time(e, 0) >= time {
        answer(e, outs, 0, 1, 0);
        return;
    }
    let last = count.wrapping_sub(1);
    if key_time(e, last) <= time {
        answer(e, outs, count.wrapping_sub(2), last, ONE_BITS);
        return;
    }
    let mut first = e.mem.u32(at.wrapping_add(LAST_PATH_INDEX));
    let mut second = 0u32;
    let mut wrapped = false;
    while first < last {
        let start = key_time(e, first);
        if start == time || (start < time && key_time(e, first.wrapping_add(1)) > time) {
            second = first.wrapping_add(1);
            e.mem.set_u32(at.wrapping_add(LAST_PATH_INDEX), first);
            break;
        }
        if first == count.wrapping_sub(2) && !wrapped {
            first = 0;
            wrapped = true;
        } else {
            first = first.wrapping_add(1);
        }
    }
    let start = key_time(e, first);
    let ratio = ((time - start) / (key_time(e, second) - start)).store();
    e.mem.set_u32(outs[2], ratio);
    e.mem.set_u32(outs[0], first);
    e.mem.set_u32(outs[1], second);
}

// Typed from 00a3ec30
/// The path segment for `time` (no engine-map name; `thiscall(this, time, &first, &second,
/// &ratio)`): with constant speed (flag bit 4) the [`constant_speed_segment`], its first key kept as
/// the last path index (`+0x10`). Otherwise by the key times (each key's first float): at or before
/// the first key (0, 1, 0); at or after the last (count - 2, count - 1, 1); else from the last path
/// index on (wrapping to 0 once) the first key equal to `time` or followed by a later key, kept as
/// the last path index, and the ratio `(time - t[first]) / (t[second] - t[first])` (`second` 0 when
/// no key matched). Without path data the keys are read at address 0, as the exe does.
pub fn segment(e: &mut Engine, this: Ptr, time: f32, first: Ptr, second: Ptr, ratio: Ptr) {
    let at = this.addr();
    if (flags(e, at) >> 4) & 1 != 0 {
        typed_call!(
            FAMILY,
            0x00a3_ea60,
            constant_speed_segment(e, this, time, first, second, ratio)
        );
        let index = e.mem.u32(first.addr());
        e.mem.set_u32(at.wrapping_add(LAST_PATH_INDEX), index);
        return;
    }
    let outs = [first.addr(), second.addr(), ratio.addr()];
    if float_precision() {
        segment_in::<f32>(e, at, time, outs);
    } else {
        segment_in::<f64>(e, at, time, outs);
    }
}

/// `Update`'s copy of the kept position (three words) into the transform, and with flag bit 5 the
/// kept rotation (four words) after it.
fn copy_transform(e: &mut Engine, at: u32, transform: u32) {
    for word in 0..3u32 {
        let value = e.mem.u32(at.wrapping_add(POSITION + 4 * word));
        e.mem.set_u32(transform.wrapping_add(4 * word), value);
    }
    if (flags(e, at) >> 5) & 1 != 0 {
        for word in 0..4u32 {
            let value = e.mem.u32(at.wrapping_add(ROTATION + 4 * word));
            e.mem.set_u32(transform.wrapping_add(0xc + 4 * word), value);
        }
    }
}

/// [`update`]'s percentage at `time` (`NiFloatKey::GenInterp`, the animation keys family's, in
/// place when it is direct), stored as a float.
fn percentage(e: &mut Engine, at: u32, time: u32, data: u32) -> u32 {
    let size = u32::from(e.mem.u8(data.wrapping_add(DATA_SIZE)));
    let count = e.mem.u32(data.wrapping_add(DATA_COUNT));
    let key_type = e.mem.u32(data.wrapping_add(DATA_TYPE));
    let keys = e.mem.u32(data.wrapping_add(DATA_KEYS));
    let last = at.wrapping_add(LAST_PERCENT_INDEX);
    let words = args![time, keys, key_type, count, last, size];
    let value = if runs_in_place(e, FLOAT_GEN_INTERP, &words) {
        float_keys::gen_interp_at(e, f32::from_bits(time), keys, key_type, count, last, size)
    } else {
        e.call(FLOAT_GEN_INTERP, &words).f64()
    };
    x87_quiet_bits(to_float(value).to_bits())
}

// Typed from 00a3f120
/// `NiPathInterpolator::Update` (Xbox PDB), the transform update `thiscall(this, time, target,
/// &transform)`: at the interpolator's last time (`+0x08`) the kept position (and with flag bit 5
/// the kept rotation) is copied out, unless the position is the invalid point (`011a9424`), which
/// answers false with the transform's translation, rotation and scale marked invalid (`-FLT_MAX`
/// at +0x00, +0x10, +0x1C). Otherwise, with percentage data holding keys and path data holding
/// keys: the percentage at `time`, its path [`segment`], with bit 5 the frame's rotation
/// (`CalcRefFrame`, by address, and `NiQuaternion::FromRotation` into the kept rotation), the
/// [`point`] kept and copied out with the rotation as before, the path's last time (`+0x58`) set;
/// answers true. Without the data it answers false.
pub fn update(e: &mut Engine, this: Ptr, time: f32, _target: u32, transform: Ptr) -> bool {
    let at = this.addr();
    if f64::from(time) == f64::from(e.mem.f32(at.wrapping_add(INTERPOLATOR_LAST_TIME))) {
        let invalid = (0..3u32).all(|word| {
            e.mem.f32(INVALID_POINT.wrapping_add(4 * word))
                == e.mem.f32(at.wrapping_add(POSITION + 4 * word))
        });
        if invalid {
            let lowest = x87_quiet_bits(e.mem.u32(LOWEST_FLOAT));
            for offset in [0u32, 0x10, 0x1c] {
                e.mem.set_u32(transform.addr().wrapping_add(offset), lowest);
            }
            return false;
        }
        copy_transform(e, at, transform.addr());
        return true;
    }
    let data = e.mem.u32(at.wrapping_add(PERCENT_DATA));
    if data == 0 || e.mem.u32(data.wrapping_add(DATA_KEYS)) == 0 {
        return false;
    }
    let path = e.mem.u32(at.wrapping_add(PATH_DATA));
    if path == 0 || e.mem.u32(path.wrapping_add(DATA_KEYS)) == 0 {
        return false;
    }
    let time = x87_quiet_bits(time.to_bits());
    e.with_stack(0x40, |e, locals| {
        let ratio = locals;
        let second = locals.byte_add(4);
        let first = locals.byte_add(8);
        let point_at = locals.byte_add(0xc);
        let matrix = locals.byte_add(0x18);
        let percent = f32::from_bits(percentage(e, at, time, data));
        typed_call!(
            FAMILY,
            0x00a3_ec30,
            segment(e, this, percent, first, second, ratio)
        );
        let second = e.mem.u32(second.addr());
        let first = e.mem.u32(first.addr());
        if (flags(e, at) >> 5) & 1 != 0 {
            let r = x87_quiet_bits(e.mem.u32(ratio.addr()));
            e.call(CALC_REF_FRAME, &args![this, first, second, r, matrix]);
            let rotation = Ptr::new(at.wrapping_add(ROTATION));
            typed_call!(
                collision::FAMILY,
                0x00a6_df40,
                collision::body::quaternion_from_rotation(e, rotation, matrix)
            );
        }
        let r = f32::from_bits(x87_quiet_bits(e.mem.u32(ratio.addr())));
        let result = typed_call!(
            FAMILY,
            0x00a3_ddf0,
            point(e, this, point_at, first, second, r)
        );
        for word in 0..3u32 {
            let value = e.mem.u32(result.addr().wrapping_add(4 * word));
            e.mem.set_u32(at.wrapping_add(POSITION + 4 * word), value);
        }
    });
    copy_transform(e, at, transform.addr());
    e.mem.set_u32(at.wrapping_add(LAST_TIME), time);
    true
}
