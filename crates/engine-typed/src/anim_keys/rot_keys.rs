//! The rotation keys (the Xbox PDB's `NiRotKey` source unit, and the unit at `00a289b0`):
//! `NiRotKey::GenInterp`, the key types' interpolation functions it reaches through the table at
//! `011f3cc0` (none: the identity; linear: `Slerp`; Bezier and TCB: the spherical quadrangle
//! interpolation; step), and the preparation of a rotation key array (the exact x87 helpers).
//!
//! `GenInterp` runs for every animated bone every frame: the key search ([`super::search`]), the
//! ratio at the running thread's precision, and the interpolation of a known key type in place,
//! with no call (`Slerp`, the quadrangle interpolation and the normalisation native,
//! [`quaternion`]; the Euler keys, type 4, with their angles' sines and cosines in `f64`). A table
//! word this does not know stays a call by address.

use super::float_keys;
use super::quaternion;
use super::search::{ratio, search, LOWEST_TIME};
use super::{Keys, NiQuaternion, FAMILY};
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The rotation keys' interpolation functions, one word per key type (`011f3cc0`; each `cdecl`,
/// (ratio or time, key, next key, &result)).
const INTERPOLATIONS: u32 = 0x011f_3cc0;
/// The key type `GenInterp` hands the time and the whole key array (4).
const WHOLE_ARRAY_TYPE: u32 = 4;
/// The functions the table holds (`00a289b0`'s, `00a298f0`'s and `00a2bde0`'s registrations): the
/// identity (key type 0), linear (1), Bezier (2), TCB (3) and step (5).
const NO_INTERPOLATION: u32 = 0x00a2_86e0;
const LINEAR: u32 = 0x00a2_ab90;
const BEZIER: u32 = 0x00a2_8d90;
const TCB: u32 = 0x00a2_bc60;
const STEP: u32 = 0x00a2_cf20;
/// The Euler keys' function (`00a298f0`'s registration, key type 4).
const EULER: u32 = 0x00a2_9b10;
/// 1.0, the identity's `W`.
const ONE: u32 = 0x3f80_0000;
/// `float` 0.0 (`01011d78`), the sign test of the dot product, and -1.0 (`01012054`), the lower
/// clamp of `W`.
const ZERO_FLOAT: u32 = 0x0101_1d78;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;

/// What the key type's function `function` writes for the ratio `t` between `key` and `next`, done
/// in place; `None` for a function this does not know.
fn interpolate(e: &mut Engine, function: u32, t: u32, key: u32, next: u32) -> Option<[u32; 4]> {
    let at = |base: u32, offset: u32| base.wrapping_add(offset);
    Some(match function {
        NO_INTERPOLATION => [ONE, 0, 0, 0],
        LINEAR => {
            let p = quaternion::words(e, at(key, 4));
            let q = quaternion::words(e, at(next, 4));
            let time = f32::from_bits(t);
            if float_precision() {
                quaternion::slerp_value::<f32>(e, time, p, q)
            } else {
                quaternion::slerp_value::<f64>(e, time, p, q)
            }
        }
        BEZIER => quaternion::squad_of(
            e,
            f32::from_bits(t),
            at(key, 4),
            at(key, 0x14),
            at(next, 0x14),
            at(next, 4),
        ),
        TCB => quaternion::squad_of(
            e,
            f32::from_bits(t),
            at(key, 4),
            at(key, 0x20),
            at(next, 0x30),
            at(next, 4),
        ),
        STEP => {
            let chosen = if 1.0 > f32::from_bits(t) { key } else { next };
            quaternion::words(e, at(chosen, 4))
        }
        EULER => {
            if float_precision() {
                euler_value::<f32>(e, f32::from_bits(t), key)
            } else {
                euler_value::<f64>(e, f32::from_bits(t), key)
            }
        }
        _ => return None,
    })
}

/// The key type's function `function` for `(t, key, next)`: in place when known, else called by
/// address into a stack quaternion.
fn interpolated(e: &mut Engine, function: u32, t: u32, key: u32, next: u32) -> [u32; 4] {
    if let Some(q) = interpolate(e, function, t, key, next) {
        return q;
    }
    e.with_stack(0x10, |e, local| {
        e.call(function, &args![t, key, next, local]);
        quaternion::words(e, local.addr())
    })
}

// Typed from 00a28740
/// `NiRotKey::GenInterp` (Xbox PDB, `cdecl`, the quaternion returned through `result`): for key
/// type 4, always the type's function (`011f3cc0`) with the time itself, the key array and a null
/// next key, into a stack quaternion copied to `result` (the last index untouched). Otherwise, with
/// one key or at time `-FLT_MAX`, the first key's quaternion (+4); else the key search and the
/// type's function between the keys `index` and `next_index` with the ratio, the last index
/// becoming `index` (a search running off the end still interpolates, towards the key past the
/// array). Answers `result`. The exe keeps the key times it loads, and the ratio, in its own
/// `count` argument's slot once it has read the count; this keeps them in locals and leaves the
/// argument words as they came (`cdecl`: the caller drops them).
#[allow(clippy::too_many_arguments)]
pub fn gen_interp(
    e: &mut Engine,
    result: Ptr<NiQuaternion>,
    time: f32,
    keys: Ptr,
    key_type: u32,
    count: u32,
    last_index: Ptr,
    key_size: u8,
) -> Ptr<NiQuaternion> {
    let size = u32::from(key_size);
    let (at, keys, last_index) = (result.addr(), keys.addr(), last_index.addr());
    gen_interp_at(e, at, time, keys, key_type, count, last_index, size);
    result
}

/// [`gen_interp`] on plain words (the key size its low byte), for a caller that does it in place
/// with the call noted. Answers `result`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn gen_interp_at(
    e: &mut Engine,
    result: u32,
    time: f32,
    keys: u32,
    key_type: u32,
    count: u32,
    last_index: u32,
    key_size: u32,
) -> u32 {
    let searched = key_type != WHOLE_ARRAY_TYPE && count != 1 && time != LOWEST_TIME;
    let mut last = if searched { e.mem.u32(last_index) } else { 0 };
    let [size, ..] = key_size.to_le_bytes();
    let rotation = rotation(e, time, keys, key_type, count, &mut last, size);
    if searched {
        e.mem.set_u32(last_index, last);
    }
    quaternion::set_words(e, result, rotation);
    result
}

/// [`gen_interp`]'s quaternion, updating `last_index` as it does (callers that keep the index in a
/// field of their own hand it in and store it back).
pub(crate) fn rotation(
    e: &mut Engine,
    time: f32,
    keys: u32,
    key_type: u32,
    count: u32,
    last_index: &mut u32,
    key_size: u8,
) -> [u32; 4] {
    let keys = Keys::new(keys, u32::from(key_size));
    let function = e
        .mem
        .u32(INTERPOLATIONS.wrapping_add(key_type.wrapping_mul(4)));
    if key_type == WHOLE_ARRAY_TYPE {
        return interpolated(e, function, time.to_bits(), keys.at(0), 0);
    }
    if count == 1 || time == LOWEST_TIME {
        return quaternion::words(e, keys.at(0).wrapping_add(4));
    }
    let time = f64::from(time);
    let found = search(e, time, keys, count, *last_index);
    let t = if float_precision() {
        ratio::<f32>(time, &found)
    } else {
        ratio::<f64>(time, &found)
    };
    *last_index = found.index;
    interpolated(
        e,
        function,
        t,
        keys.at(found.index),
        keys.at(found.next_index),
    )
}

/// One of the table's functions as the exe registers it, the quaternion stored at `result`.
fn interpolation(e: &mut Engine, function: u32, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    if let Some(q) = interpolate(e, function, t.to_bits(), key.addr(), next.addr()) {
        quaternion::set_words(e, result.addr(), q);
    }
}

// Typed from 00a286e0
/// The rotation keys' function for no interpolation (`cdecl`, (ratio, key, next key, &result)): the
/// identity quaternion (1, 0, 0, 0) at `result` (the exe builds it on its stack with `00a6db50`);
/// the other words are not read.
pub fn identity(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    interpolation(e, NO_INTERPOLATION, t, key, next, result);
}

// Typed from 00a2ab90
/// The linear rotation keys' interpolation (`cdecl`, (ratio, key, next key, &result)): `Slerp` into
/// `result` of the two keys' quaternions (+4) at the ratio, done in place. Answers `Slerp`'s `EAX`,
/// 0.
pub fn linear(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) -> u32 {
    quaternion::slerp_at(e, result.addr(), t, key.addr() + 4, next.addr() + 4);
    0
}

// Typed from 00a28d90
/// The Bezier rotation keys' interpolation (`cdecl`, (ratio, key, next key, &result)): the
/// quadrangle interpolation ([`quaternion::squad`], in place) at `result` of the key's quaternion
/// (+4) and intermediate (+0x14) and the next key's intermediate and quaternion.
pub fn bezier(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    interpolation(e, BEZIER, t, key, next, result);
}

// Typed from 00a2bc60
/// The TCB rotation keys' interpolation (`cdecl`, (ratio, key, next key, &result)): the quadrangle
/// interpolation ([`quaternion::squad`], in place) at `result` of the key's quaternion (+4) and
/// outgoing tangent quaternion (+0x20) and the next key's incoming tangent quaternion (+0x30) and
/// quaternion (+4). Answers the quadrangle interpolation's `EAX`, 0.
pub fn tcb(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) -> u32 {
    interpolation(e, TCB, t, key, next, result);
    0
}

// Typed from 00a2cf20
/// The step rotation keys' interpolation (`cdecl`, (ratio, key, next key, &result)): the key's
/// quaternion (+4) while 1.0 is above the ratio, else the next key's, at `result`.
pub fn step(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    interpolation(e, STEP, t, key, next, result);
}

/// Clamps the `float` at `at` as the exe's clamp blocks do: the value (through `FLD`/`FSTP`/`FLD`
/// of a local) below `low` stores `low`, otherwise above 1 stores 1; NaN stores nothing.
fn clamp_w(e: &mut Engine, at: u32, low: f64) {
    let v = x87_load32(x87_store32(x87_load32(e.mem.u32(at))));
    if v < low {
        e.mem.set_u32(at, x87_store32(low));
    } else if v > 1.0 {
        e.mem.set_u32(at, x87_store32(1.0));
    }
}

// Typed from 00a28ab0
/// The preparation of `count` rotation keys of `size` bytes (`cdecl`, no Xbox PDB name; each key's
/// quaternion at +4, `W` first): each key's quaternion whose dot product with the previous key's is
/// negative is negated ([`quaternion::negate`] into a stack quaternion, copied back), so neighbours
/// lie in one hemisphere; then every key's `W` is clamped to `[-1, 1]`, four keys at a time and
/// then the rest. As in the exe, the first loop runs `count - 1` times without a guard for `count
/// == 0`.
pub fn prepare(e: &mut Engine, keys: Ptr, count: u32, size: u8) {
    let keys = Keys::new(keys.addr(), u32::from(size));
    let zero = x87_m32(e.global::<u32>(ZERO_FLOAT));
    let mut remaining = count.wrapping_sub(1);
    let mut k = 1u32;
    while remaining != 0 {
        // The products in the exe's order: X, W, Y, Z (this key's operand loaded, the previous
        // key's the memory operand, but for W).
        let ld = |e: &Engine, key: u32, offset: u32| x87_load32(keys.word(e, key, offset));
        let m = |e: &Engine, key: u32, offset: u32| x87_m32(keys.word(e, key, offset));
        let previous = k.wrapping_sub(1);
        let x = x87_mul(ld(e, k, 8), m(e, previous, 8));
        let w = x87_mul(ld(e, previous, 4), m(e, k, 4));
        let sum = x87_add(x, w);
        let y = x87_mul(ld(e, k, 0xc), m(e, previous, 0xc));
        let sum = x87_add(sum, y);
        let z = x87_mul(ld(e, k, 0x10), m(e, previous, 0x10));
        let dot = x87_load32(x87_store32(x87_add(sum, z)));
        // FCOMP 0.0; TEST AH,0x5; JP: only "below" negates.
        if dot < zero {
            let at = keys.at(k).wrapping_add(4);
            e.with_stack(0x10, |e, scratch| {
                let this: Ptr<NiQuaternion> = Ptr::new(at);
                let result: Ptr<NiQuaternion> = scratch.cast();
                let negated = typed_call!(FAMILY, 0x00a6_dbd0, quaternion::negate(e, this, result));
                for i in 0..4u32 {
                    let word = e.mem.u32(negated.addr().wrapping_add(4 * i));
                    e.mem.set_u32(at.wrapping_add(4 * i), word);
                }
            });
        }
        k = k.wrapping_add(1);
        remaining = remaining.wrapping_sub(1);
    }
    let low = x87_load32(e.global::<u32>(MINUS_ONE_FLOAT));
    let w = |k: u32| keys.at(k).wrapping_add(4);
    let mut done = 0u32;
    if count as i32 >= 4 {
        let mut groups = (count.wrapping_sub(4) >> 2).wrapping_add(1);
        done = groups.wrapping_mul(4);
        let mut first = 0u32;
        while groups != 0 {
            for step in 0..4u32 {
                clamp_w(e, w(first.wrapping_add(step)), low);
            }
            first = first.wrapping_add(4);
            groups = groups.wrapping_sub(1);
        }
    }
    let mut k = done;
    while k < count {
        clamp_w(e, w(k), low);
        k += 1;
    }
}

/// The Euler keys' fields: each axis's key count (+0x14), type (+0x20), key size byte (+0x2c),
/// keys (+0x30) and last index (+0x3c), one word (or byte) per axis.
const EULER_COUNTS: u32 = 0x14;
const EULER_TYPES: u32 = 0x20;
const EULER_SIZES: u32 = 0x2c;
const EULER_KEYS: u32 = 0x30;
const EULER_LAST: u32 = 0x3c;

/// A double's `FSTP dword`, loaded back at precision `R`.
fn stored<R: Real>(value: f64) -> R {
    R::load(to_float(value).to_bits())
}

/// The Euler keys' quaternion at `time` at precision `R` (see [`euler`]).
fn euler_value<R: Real>(e: &mut Engine, time: f32, key: u32) -> [u32; 4] {
    let time = f32::from_bits(x87_quiet_bits(time.to_bits()));
    let field = |offset: u32, axis: u32| key.wrapping_add(offset + 4 * axis);
    let mut sines = [R::ZERO; 3];
    let mut cosines = [R::ZERO; 3];
    for axis in 0..3u32 {
        let count = e.mem.u32(field(EULER_COUNTS, axis));
        let angle = if count == 0 {
            0.0
        } else {
            let size = u32::from(e.mem.u8(key.wrapping_add(EULER_SIZES + axis)));
            let keys = e.mem.u32(field(EULER_KEYS, axis));
            let kind = e.mem.u32(field(EULER_TYPES, axis));
            let last = field(EULER_LAST, axis);
            float_keys::gen_interp_at(e, time, keys, kind, count, last, size)
        };
        let half = stored::<R>(angle) * R::load(0.5f32.to_bits());
        let halved = f64::from(f32::from_bits(half.store()));
        sines[axis as usize] = stored(halved.sin());
        cosines[axis as usize] = stored(halved.cos());
    }
    let ([s0, s1, s2], [c0, c1, c2]) = (sines, cosines);
    let (s2s1, c2c1) = (s2 * s1, c2 * c1);
    let w = c0 * c2c1 + s0 * s2s1;
    let x = c2c1 * s0 - s2s1 * c0;
    let (s2c1, s1c2) = (s2 * c1, s1 * c2);
    let y = c0 * s1c2 + s0 * s2c1;
    let z = s2c1 * c0 - s0 * s1c2;
    [w.store(), x.store(), y.store(), z.store()]
}

// Typed from 00a29b10
/// The Euler rotation keys' function (no engine-map name; `cdecl`, (time, key, next key (not read),
/// &result)): each axis's angle at `time` from its float keys (`NiFloatKey::GenInterp` in place,
/// from and updating the axis's last index; 0 for an axis without keys), then the quaternion of
/// the three rotations from the half angles' sines and cosines (`FSINCOS`, each stored as a float)
/// at `result` (`w x y z`). At the running thread's precision; the sines and cosines in `f64`, as
/// the translation computes them. Out of `FSINCOS`'s range (a half angle of 2^63 or more) the exe
/// differs from both: it leaves the half angle as the cosine and stores the empty stack's NaN as the
/// sine (the Diff cannot see it: the translation computes as this does).
pub fn euler(e: &mut Engine, time: f32, key: Ptr, _next: u32, result: Ptr) {
    let q = if float_precision() {
        euler_value::<f32>(e, time, key.addr())
    } else {
        euler_value::<f64>(e, time, key.addr())
    };
    quaternion::set_words(e, result.addr(), q);
}
