//! The key-based interpolators: `NiTransformInterpolator::Update` (a bone's translation, rotation
//! and scale from its `NiTransformData`'s keys, the per-bone work of every animation every frame)
//! with the data's three key getters, and `NiFloatInterpolator::Update` (a float from
//! `NiFloatData`'s keys: the face morphs, material and alpha controllers). The keys' search and
//! interpolation run in place through the animation keys family's native code ([`anim_keys`]) when
//! that family is direct (at the running thread's precision), by address when it is off or replaced.
//!
//! Fields as the code reads them (Xbox PDB): `NiTransformInterpolator`'s last time (+8), its
//! transform value (`NiQuatTransform`: translation +0xc, rotation +0x18 as w, x, y, z, scale
//! +0x28), its data (+0x2c), the last translation, rotation and scale key indices (+0x30, +0x32,
//! +0x34, `u16`) and the pose flag (+0x44); `NiTransformData`'s rotation keys (count `u16` +8, type
//! +0x10, key size +0x1c, keys +0x20), translation keys (+0xa, +0x14, +0x1d, +0x24) and scale keys
//! (+0xc, +0x18, +0x1e, +0x28). `NiFloatInterpolator`'s last time (+8), value (+0xc), data (+0x10)
//! and last index (+0x14); `NiFloatData`'s key count (+8), keys (+0xc), type (+0x10) and key size
//! (+0x14).

use super::FAMILY;
use crate::anim_keys::{float_keys, pos_keys, rot_keys, runs_in_place};
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiTransformInterpolator`'s fields.
const LAST_TIME: u32 = 0x8;
const TRANSFORM: u32 = 0xc;
const TRANSLATE: u32 = 0xc;
const ROTATE: u32 = 0x18;
const ROTATE_X: u32 = 0x1c;
const SCALE: u32 = 0x28;
const DATA: u32 = 0x2c;
const LAST_TRANSLATE_INDEX: u32 = 0x30;
const LAST_ROTATE_INDEX: u32 = 0x32;
const LAST_SCALE_INDEX: u32 = 0x34;
const POSE: u32 = 0x44;
/// The unset part's value (`-FLT_MAX`, the `double` at `010241b0`).
const UNSET: f32 = f32::MIN;
/// `NiInterpolator::INVALID_FLOAT` (`0109a918`, `-FLT_MAX`): a float interpolator's value with
/// no keys.
const INVALID_FLOAT: f32 = f32::MIN;

/// One key list of an `NiTransformData`: where its count (`u16`), type, key size (byte) and keys
/// are.
#[derive(Clone, Copy)]
struct KeyList {
    count: u32,
    key_type: u32,
    size: u32,
    keys: u32,
}

const TRANSLATE_KEYS: KeyList = KeyList {
    count: 0xa,
    key_type: 0x14,
    size: 0x1d,
    keys: 0x24,
};
const ROTATE_KEYS: KeyList = KeyList {
    count: 0x8,
    key_type: 0x10,
    size: 0x1c,
    keys: 0x20,
};
const SCALE_KEYS: KeyList = KeyList {
    count: 0xc,
    key_type: 0x18,
    size: 0x1e,
    keys: 0x28,
};

/// A key list's count, type, size and keys as the getters give them (all zero without data).
fn key_list(e: &Engine, data: u32, list: KeyList) -> (u32, u32, u8, u32) {
    if data == 0 {
        return (0, 0, 0, 0);
    }
    (
        u32::from(e.mem.u16(data.wrapping_add(list.count))),
        e.mem.u32(data.wrapping_add(list.key_type)),
        e.mem.u8(data.wrapping_add(list.size)),
        e.mem.u32(data.wrapping_add(list.keys)),
    )
}

/// The getters' shape (`thiscall(this, &count, &type, &size)`, the keys answered): the
/// interpolator's data (+0x2c) read, its list's count (zero-extended), type and size byte stored
/// (zeros without data).
fn get_keys(e: &mut Engine, this: Ptr, list: KeyList, count: Ptr, kind: Ptr, size: Ptr) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    let (n, key_type, key_size, keys) = key_list(e, data, list);
    e.mem.set_u32(count.addr(), n);
    e.mem.set_u32(kind.addr(), key_type);
    e.mem.set_u8(size.addr(), key_size);
    keys
}

// Typed from 00a3f990
/// The translation keys of an interpolator's `NiTransformData` (`thiscall(this, &count, &type,
/// &size)`, the keys answered; the engine map's folded name `NiQuatTransform::IsTransformInvalid`):
/// with data (+0x2c) its `u16` count at +0xa, type at +0x14 and size byte at +0x1d stored and its
/// keys at +0x24 answered; without, zeros.
pub fn translate_keys(e: &mut Engine, this: Ptr, count: Ptr, kind: Ptr, size: Ptr) -> u32 {
    get_keys(e, this, TRANSLATE_KEYS, count, kind, size)
}

// Typed from 0058cb00
/// The rotation keys (`thiscall(this, &count, &type, &size)`; the engine map's folded name
/// `NiQuatTransform::SetTranslate`): with data (+0x2c, read plain: the exe reads it through the
/// leaf `00559450`, which runs in place, so the translation makes no call the exe's log lacks)
/// its `u16` count at +8, type at +0x10 and size byte at +0x1c stored and its keys at +0x20
/// answered (`0058cb60` on the data); without, zeros.
pub fn rotate_keys(e: &mut Engine, this: Ptr, count: Ptr, kind: Ptr, size: Ptr) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        e.mem.set_u32(count.addr(), 0);
        e.mem.set_u32(kind.addr(), 0);
        e.mem.set_u8(size.addr(), 0);
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0058_cb60,
        super::sequence_map::transform_get(e, Ptr::new(data), count, kind, size)
    )
}

// Typed from 00a3f9e0
/// The scale keys (`thiscall(this, &count, &type, &size)`; the engine map's folded name
/// `NiQuatTransform::SetRotate`): with data its `u16` count at +0xc, type at +0x18 and size byte at
/// +0x1e stored and its keys at +0x28 answered; without, zeros.
pub fn scale_keys(e: &mut Engine, this: Ptr, count: Ptr, kind: Ptr, size: Ptr) -> u32 {
    get_keys(e, this, SCALE_KEYS, count, kind, size)
}

/// `NiPosKey::GenInterp`, `NiRotKey::GenInterp` and `NiFloatKey::GenInterp`: the animation keys
/// family's.
const POS_GEN_INTERP: u32 = 0x00a2_7490;
const ROT_GEN_INTERP: u32 = 0x00a2_8740;
const FLOAT_GEN_INTERP: u32 = 0x00a2_6b40;

/// The low 16 bits of an index (the exe keeps the last key indices as `u16`).
fn low16(value: u32) -> u16 {
    let [low, high, _, _] = value.to_le_bytes();
    u16::from_le_bytes([low, high])
}

/// Copies the transform value (eight words) to `to`.
fn copy_transform(e: &mut Engine, this: u32, to: u32) {
    for i in 0..8u32 {
        let word = e.mem.u32(this.wrapping_add(TRANSFORM + 4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// Whether the scale, the rotation's `X` and the translation's first float are all unset.
fn transform_unset(e: &Engine, this: u32) -> bool {
    let unset = |offset: u32| f32::from_bits(e.mem.u32(this.wrapping_add(offset))) == UNSET;
    unset(SCALE) && unset(ROTATE_X) && unset(TRANSLATE)
}

/// The exe's locals for the three parts: the last index, the count, the key size and the key type
/// the getters fill, and the result a `GenInterp` writes.
#[derive(Clone, Copy)]
struct Locals {
    index: u32,
    count: u32,
    size: u32,
    kind: u32,
    result: u32,
}

/// One part's key list into the locals (the getter, in place): its keys, or `None` without keys.
/// With keys the part's last index (`u16` at `index_at`) goes into the index local.
fn part_keys(e: &mut Engine, this: Ptr, list: KeyList, l: Locals, index_at: u32) -> Option<u32> {
    let (count, kind, size) = (Ptr::new(l.count), Ptr::new(l.kind), Ptr::new(l.size));
    let keys = get_keys(e, this, list, count, kind, size);
    if e.mem.u32(l.count) == 0 {
        return None;
    }
    let index = u32::from(e.mem.u16(index_at));
    e.mem.set_u32(l.index, index);
    Some(keys)
}

/// The three parts from their keys, each stored with its last index as it is done. Each
/// `GenInterp` runs in place when the animation keys family is direct (at the running thread's
/// precision), else by address, with the exe's words either way.
fn interpolate_parts(e: &mut Engine, this: Ptr, time: u32) {
    let t = this.addr();
    e.with_stack(0x20, |e, frame| {
        let f = frame.addr();
        let l = Locals {
            index: f,
            count: f + 4,
            size: f + 8,
            kind: f + 0xc,
            result: f + 0x10,
        };
        let part = |e: &Engine| (e.mem.u32(l.kind), e.mem.u32(l.count), e.mem.u32(l.size));
        if let Some(keys) = part_keys(
            e,
            this,
            TRANSLATE_KEYS,
            l,
            t.wrapping_add(LAST_TRANSLATE_INDEX),
        ) {
            let (kind, n, size) = part(e);
            let words = args![l.result, time, keys, kind, n, l.index, size];
            let at = if runs_in_place(e, POS_GEN_INTERP, &words) {
                let time = f32::from_bits(time);
                pos_keys::gen_interp_at(e, l.result, time, keys, kind, n, l.index, size)
            } else {
                e.call(POS_GEN_INTERP, &words).u32()
            };
            for i in 0..3u32 {
                let word = e.mem.u32(at.wrapping_add(4 * i));
                e.mem.set_u32(t.wrapping_add(TRANSLATE + 4 * i), word);
            }
            let index = low16(e.mem.u32(l.index));
            e.mem.set_u16(t.wrapping_add(LAST_TRANSLATE_INDEX), index);
        }
        if let Some(keys) = part_keys(e, this, ROTATE_KEYS, l, t.wrapping_add(LAST_ROTATE_INDEX)) {
            let (kind, n, size) = part(e);
            let words = args![l.result, time, keys, kind, n, l.index, size];
            let at = if runs_in_place(e, ROT_GEN_INTERP, &words) {
                let time = f32::from_bits(time);
                rot_keys::gen_interp_at(e, l.result, time, keys, kind, n, l.index, size)
            } else {
                e.call(ROT_GEN_INTERP, &words).u32()
            };
            for i in 0..4u32 {
                let word = e.mem.u32(at.wrapping_add(4 * i));
                e.mem.set_u32(t.wrapping_add(ROTATE + 4 * i), word);
            }
            let index = low16(e.mem.u32(l.index));
            e.mem.set_u16(t.wrapping_add(LAST_ROTATE_INDEX), index);
        }
        if let Some(keys) = part_keys(e, this, SCALE_KEYS, l, t.wrapping_add(LAST_SCALE_INDEX)) {
            let (kind, n, size) = part(e);
            let words = args![time, keys, kind, n, l.index, size];
            let scale = if runs_in_place(e, FLOAT_GEN_INTERP, &words) {
                let time = f32::from_bits(time);
                float_keys::gen_interp_at(e, time, keys, kind, n, l.index, size)
            } else {
                e.call(FLOAT_GEN_INTERP, &words).f64()
            };
            e.mem.set_u32(t.wrapping_add(SCALE), stored(scale));
            let index = low16(e.mem.u32(l.index));
            e.mem.set_u16(t.wrapping_add(LAST_SCALE_INDEX), index);
        }
    });
}

/// `FSTP dword` of ST0: rounded to a float, a NaN quiet.
fn stored(value: f64) -> u32 {
    x87_quiet_bits(to_float(value).to_bits())
}

// Typed from 00a3fdb0
/// `NiTransformInterpolator::Update` (Xbox PDB; `thiscall(this, time, target, &transform)`, `RET
/// 0xc`; the target is not read): a pose copies its transform value out after taking `time` as its
/// last time. At the last time the value is copied out unchanged. Otherwise the translation,
/// rotation and scale are interpolated from their keys (`NiPosKey`, `NiRotKey`,
/// `NiFloatKey::GenInterp`, each from its last key index, which it updates; skipped for a list
/// without keys; the key getters in place), and the value copied out. Answers 0 when the scale, the
/// rotation's `X` and the translation's first float are all `-FLT_MAX` (an interpolation then does
/// not take the time), 1 otherwise. The time is moved through the x87 (a signalling NaN quiet).
pub fn transform_update(e: &mut Engine, this: Ptr, time: f32, _target: u32, value: Ptr) -> bool {
    let t = this.addr();
    let time_word = x87_quiet_bits(time.to_bits());
    if e.mem.u8(t.wrapping_add(POSE)) != 0 {
        e.mem.set_u32(t.wrapping_add(LAST_TIME), time_word);
        copy_transform(e, t, value.addr());
        return true;
    }
    if time == f32::from_bits(e.mem.u32(t.wrapping_add(LAST_TIME))) {
        copy_transform(e, t, value.addr());
        return !transform_unset(e, t);
    }
    interpolate_parts(e, this, time_word);
    copy_transform(e, t, value.addr());
    if transform_unset(e, t) {
        return false;
    }
    e.mem.set_u32(t.wrapping_add(LAST_TIME), time_word);
    true
}

/// `NiFloatInterpolator`'s fields and `NiFloatData`'s.
const FLOAT_LAST_TIME: u32 = 0x8;
const FLOAT_VALUE: u32 = 0xc;
const FLOAT_DATA: u32 = 0x10;
const FLOAT_LAST_INDEX: u32 = 0x14;
const DATA_COUNT: u32 = 0x8;
const DATA_KEYS: u32 = 0xc;
const DATA_TYPE: u32 = 0x10;
const DATA_SIZE: u32 = 0x14;

// Typed from 00a3c6d0
/// `NiFloatInterpolator::Update` (Xbox PDB; `thiscall(this, time, target, &value)`, `RET 0xc`): at
/// the last time the value is copied out, false when it is `INVALID_FLOAT`. Otherwise, with data
/// holding keys, the value from them (`NiFloatKey::GenInterp` from the last index, which it
/// updates; in place when the animation keys family is direct, else by address); then
/// `INVALID_FLOAT` answers false, any other value is copied out and `time` becomes the last time.
/// The value and the time are moved through the x87 (a signalling NaN quiet). The key size word the
/// exe pushes is the stack word that held `this` with its low byte replaced.
pub fn float_update(e: &mut Engine, this: Ptr, time: f32, _target: u32, out: Ptr) -> bool {
    let t = this.addr();
    let time_word = x87_quiet_bits(time.to_bits());
    let value_of = |e: &Engine| e.mem.u32(t.wrapping_add(FLOAT_VALUE));
    if time == f32::from_bits(e.mem.u32(t.wrapping_add(FLOAT_LAST_TIME))) {
        let value = value_of(e);
        e.mem.set_u32(out.addr(), x87_quiet_bits(value));
        return f32::from_bits(value) != INVALID_FLOAT;
    }
    let data = e.mem.u32(t.wrapping_add(FLOAT_DATA));
    if data != 0 {
        let count = e.mem.u32(data.wrapping_add(DATA_COUNT));
        let size = e.mem.u8(data.wrapping_add(DATA_SIZE));
        let key_type = e.mem.u32(data.wrapping_add(DATA_TYPE));
        let keys = e.mem.u32(data.wrapping_add(DATA_KEYS));
        if count != 0 {
            let size_word = (t & 0xffff_ff00) | u32::from(size);
            let index_at = t.wrapping_add(FLOAT_LAST_INDEX);
            let words = args![time_word, keys, key_type, count, index_at, size_word];
            let value = if runs_in_place(e, FLOAT_GEN_INTERP, &words) {
                let time = f32::from_bits(time_word);
                float_keys::gen_interp_at(e, time, keys, key_type, count, index_at, size_word)
            } else {
                e.call(FLOAT_GEN_INTERP, &words).f64()
            };
            e.mem.set_u32(t.wrapping_add(FLOAT_VALUE), stored(value));
        }
    }
    let value = value_of(e);
    if f32::from_bits(value) == INVALID_FLOAT {
        return false;
    }
    e.mem.set_u32(out.addr(), x87_quiet_bits(value));
    e.mem.set_u32(t.wrapping_add(FLOAT_LAST_TIME), time_word);
    true
}
