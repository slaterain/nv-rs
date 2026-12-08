//! `NiTransformInterpolator`'s members besides `Update` (which is [`super::interp`]'s): the key
//! getters, the active time range, the channel-posed test, the binary and viewer-string methods, the
//! data setter, the constructor and factory, the sequence interpolator, the collapse, the member
//! copy, the destructor and the clone.
//!
//! Fields as the code reads them (Xbox PDB; the object is 0x48 bytes): the last time (+8), the
//! transform value (`NiQuatTransform`: translation +0xc, rotation +0x18 as w, x, y, z with `X` at
//! +0x1c, scale +0x28), the data (+0x2c, a `NiPointer`), the last translation, rotation and scale
//! key indices (+0x30, +0x32, +0x34, `u16`), the original translation (+0x38) and the pose flag
//! (+0x44). `NiTransformData`: rotation keys (count `u16` +8, type +0x10, key size +0x1c, keys
//! +0x20), translation keys (+0xa, +0x14, +0x1d, +0x24) and scale keys (+0xc, +0x18, +0x1e, +0x28).
//!
//! **Floats.** The file has no arithmetic: floats are copied and compared. A copy through the x87
//! into memory (the time range's words, the times a callee takes, a scale through the x87) stores a
//! signalling NaN quieted ([`x87_quiet_bits`]); comparisons are plain (x87 and Rust agree on
//! `-0 == +0` and on a NaN being unequal), so they are the same under both control words.

use engine_core::ptr::Ptr;
use engine_core::sync_direct::{interlocked_decrement, interlocked_increment};
use engine_core::x87::{x87_load32, x87_load64, x87_quiet_bits};
use engine_core::{args, Engine};

/// `NiTransformInterpolator`'s fields.
const TRANSFORM: u32 = 0xc;
const TRANSLATE: u32 = 0xc;
const ROTATE: u32 = 0x18;
const ROTATE_X: u32 = 0x1c;
const SCALE: u32 = 0x28;
const DATA: u32 = 0x2c;
const LAST_TRANSLATE_INDEX: u32 = 0x30;
const LAST_ROTATE_INDEX: u32 = 0x32;
const LAST_SCALE_INDEX: u32 = 0x34;
const ORIGINAL_TRANSLATE: u32 = 0x38;
const POSE: u32 = 0x44;
const OBJECT_SIZE: u32 = 0x48;

/// `NiTransformData`'s fields.
const ROTATE_COUNT: u32 = 0x8;
const TRANSLATE_COUNT: u32 = 0xa;
const SCALE_COUNT: u32 = 0xc;
const ROTATE_TYPE: u32 = 0x10;
const TRANSLATE_TYPE: u32 = 0x14;
const SCALE_TYPE: u32 = 0x18;
const ROTATE_SIZE: u32 = 0x1c;
const TRANSLATE_SIZE: u32 = 0x1d;
const SCALE_SIZE: u32 = 0x1e;
const ROTATE_KEYS: u32 = 0x20;
const TRANSLATE_KEYS: u32 = 0x24;
const SCALE_KEYS: u32 = 0x28;
/// The type whose rotation keys are three axis key lists (Euler keys): the axis counts at +0x14,
/// sizes at +0x2c and keys at +0x30.
const EULER_KEYS: u32 = 4;

/// The class's vtable, and the `NiRTTI` record whose first word is its name.
const VTABLE: u32 = 0x0109_7314;
const RTTI: u32 = 0x011f_3e50;
/// The double `-FLT_MAX` an unset part holds (compared as such).
const UNSET_DOUBLE: u32 = 0x0102_41b0;
/// The floats a time range starts from: `01097308` (begin) and `-FLT_MAX` (`01015f5c`, end).
const RANGE_BEGIN_FLOAT: u32 = 0x0109_7308;
const RANGE_END_FLOAT: u32 = 0x0101_5f5c;
/// The words a collapse starts its transform from: the translation (`011a8400`), the rotation
/// (`011f3704`, `w x y z`) and the scale float (`01096b8c`).
const DEFAULT_TRANSLATE: u32 = 0x011a_8400;
const DEFAULT_ROTATE: u32 = 0x011f_3704;
const DEFAULT_SCALE: u32 = 0x0109_6b8c;

/// `NiKeyBasedInterpolator`'s constructor and destructor body (`thiscall`, no stack words), its
/// `LoadBinary` (`00aa0ac0`, the stream) and its member copy (`00aa0ab0`, (clone, cloning process)).
const KEY_BASED_CONSTRUCT: u32 = 0x00a3_ca10;
const KEY_BASED_DESTRUCT: u32 = 0x00a3_ca30;
const KEY_BASED_LOAD_BINARY: u32 = 0x00aa_0ac0;
const KEY_BASED_COPY_MEMBERS: u32 = 0x00aa_0ab0;
/// `NiQuatTransform::LoadBinary` and `SaveBinary` (`thiscall` on the transform, the stream), and
/// its `operator==` and `GetViewerStrings`.
const QUAT_TRANSFORM_LOAD_BINARY: u32 = 0x00a3_8bb0;
const QUAT_TRANSFORM_SAVE_BINARY: u32 = 0x00a3_8b60;
const QUAT_TRANSFORM_EQUAL: u32 = 0x00a3_91c0;
const QUAT_TRANSFORM_GET_VIEWER_STRINGS: u32 = 0x00a3_8cb0;
/// `NiStream::ResolveLinkID` (`thiscall`, no stack words).
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
/// The constructor from transform data (`00a3fa30`, `thiscall`, the data).
const CONSTRUCT_FROM_DATA: u32 = 0x00a3_fa30;
/// `NiObject`'s `RegisterStreamables` (`00aa0ad0`), `SaveBinary` (`00a95ca0`) and `IsEqual`
/// (`00c85800`), each `thiscall` with one word; `NiKeyBasedInterpolator::GetViewerStrings`
/// (`00a3cbf0`) and `NiInterpolator::GetSequenceInterpolator` (`00a57050`, (begin, end)).
const OBJECT_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
const OBJECT_SAVE_BINARY: u32 = 0x00a9_5ca0;
const OBJECT_IS_EQUAL: u32 = 0x00c8_5800;
const KEY_BASED_GET_VIEWER_STRINGS: u32 = 0x00a3_cbf0;
const INTERPOLATOR_GET_SEQUENCE_INTERPOLATOR: u32 = 0x00a5_7050;
/// `NiTransformData`'s `GuaranteeKeysAtStartAndEnd` (`00a4df40`) and `GetSequenceData`
/// (`00a4e410`, (begin, end, &data)); its key replacements (keys, count, type), which empty the
/// list: rotation (`00a4e2e0`), position (`00a4e350`) and scale (`00a4e3b0`).
const DATA_GUARANTEE_KEYS: u32 = 0x00a4_df40;
const DATA_GET_SEQUENCE_DATA: u32 = 0x00a4_e410;
const DATA_SET_ROTATION_KEYS: u32 = 0x00a4_e2e0;
const DATA_SET_POSITION_KEYS: u32 = 0x00a4_e350;
const DATA_SET_SCALE_KEYS: u32 = 0x00a4_e3b0;
/// `NiGetViewerString` (`00a7d330`, `cdecl`, the text) and the viewer-string array's grow
/// (`0096ad30`, `thiscall`, the new size) and set (`0096ae90`, `thiscall`, (index, &text)).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `00439090` (`thiscall` on a point, the other point): whether the points differ.
const POINTS_DIFFER: u32 = 0x0043_9090;
/// The interpolator's virtual slot the posed test asks first (`thiscall`, the channel word; a
/// non-zero answer means the channel is not posed).
const SLOT_CHANNEL_KEYED: u32 = 0xe0;

/// The data pointer at +0x2c.
#[inline(always)]
fn data_of(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(DATA))
}

/// Releases a counted object (count at `+4`): its slot `+4` runs when the count reaches 0.
fn release(e: &mut Engine, object: u32) {
    if interlocked_decrement(e, object.wrapping_add(4)) == 0 {
        e.vcall(object, 4, &args![]);
    }
}

/// The compiler's `NiPointer` assignment of `new` to the word at `slot`.
fn assign_pointer(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old == new {
        return;
    }
    if old != 0 {
        release(e, old);
    }
    e.mem.set_u32(slot, new);
    if new != 0 {
        interlocked_increment(e, new.wrapping_add(4));
    }
}

/// Copies the eight words of the transform value (+0xc) to `destination` (`REP MOVSD`).
fn copy_transform(e: &mut Engine, t: u32, destination: u32) {
    for word in 0..8u32 {
        let value = e.mem.u32(t.wrapping_add(TRANSFORM + 4 * word));
        e.mem.set_u32(destination.wrapping_add(4 * word), value);
    }
}

/// Whether the scale, the rotation's `m_fX` and the translation's first float are all the unset
/// double `-FLT_MAX` (`010241b0`), compared in that order.
fn transform_unset(e: &Engine, t: u32) -> bool {
    let unset = x87_load64(e.mem.u64(UNSET_DOUBLE));
    x87_load32(e.mem.u32(t.wrapping_add(SCALE))) == unset
        && x87_load32(e.mem.u32(t.wrapping_add(ROTATE_X))) == unset
        && x87_load32(e.mem.u32(t.wrapping_add(TRANSLATE))) == unset
}

// Typed from 00a3f570
/// `NiTransformInterpolator::GetKeyContent` (Xbox PDB; `thiscall`, the channel's low 16 bits;
/// `this` is not read): 1 for channel 0, 2 for channel 1, 0 for channel 2 and 6 for any other (the
/// compiler's `SETZ`/`DEC`/`AND 6`).
pub fn get_key_content(_e: &mut Engine, _this: u32, channel: u16) -> u32 {
    match channel {
        0 => 1,
        1 => 2,
        _ => u32::from(channel == 2).wrapping_sub(1) & 6,
    }
}

// Typed from 00a3f5b0
/// `NiTransformInterpolator::GetKeyCount` (Xbox PDB; `thiscall`, the channel's low 16 bits): the
/// data's position (channel 0), rotation (1) or scale (2) key count; 0 without data or for another
/// channel.
pub fn get_key_count(e: &mut Engine, this: Ptr, channel: u16) -> u32 {
    let field = match channel {
        0 => TRANSLATE_COUNT,
        1 => ROTATE_COUNT,
        2 => SCALE_COUNT,
        _ => return 0,
    };
    let data = data_of(e, this);
    if data == 0 {
        return 0;
    }
    u32::from(e.mem.u16(data.wrapping_add(field)))
}

// Typed from 00a3f600
/// `NiTransformInterpolator::GetKeyType` (Xbox PDB; `thiscall`, the channel's low 16 bits): the
/// data's position (channel 0), rotation (1) or scale (2) key type; 0 without data or for another
/// channel.
pub fn get_key_type(e: &mut Engine, this: Ptr, channel: u16) -> u32 {
    let field = match channel {
        0 => TRANSLATE_TYPE,
        1 => ROTATE_TYPE,
        2 => SCALE_TYPE,
        _ => return 0,
    };
    let data = data_of(e, this);
    if data == 0 {
        return 0;
    }
    e.mem.u32(data.wrapping_add(field))
}

// Typed from 00a3f650
/// `NiTransformInterpolator::GetKeyArray` (Xbox PDB; `thiscall`, the channel's low 16 bits): the
/// data's position (channel 0), rotation (1) or scale (2) keys; null without data or for another
/// channel.
pub fn get_key_array(e: &mut Engine, this: Ptr, channel: u16) -> u32 {
    let field = match channel {
        0 => TRANSLATE_KEYS,
        1 => ROTATE_KEYS,
        2 => SCALE_KEYS,
        _ => return 0,
    };
    let data = data_of(e, this);
    if data == 0 {
        return 0;
    }
    e.mem.u32(data.wrapping_add(field))
}

// Typed from 00a3f6a0
/// `NiTransformInterpolator::GetKeyStride` (Xbox PDB; `thiscall`, the channel's low 16 bits; a
/// byte in `AL`): the data's position (channel 0), rotation (1) or scale (2) key size; 0 without
/// data or for another channel.
pub fn get_key_stride(e: &mut Engine, this: Ptr, channel: u16) -> u8 {
    let field = match channel {
        0 => TRANSLATE_SIZE,
        1 => ROTATE_SIZE,
        2 => SCALE_SIZE,
        _ => return 0,
    };
    let data = data_of(e, this);
    if data == 0 {
        return 0;
    }
    e.mem.u8(data.wrapping_add(field))
}

// Typed from 00a3f6f0
/// `NiTransformInterpolator::GuaranteeTimeRange` (Xbox PDB; `thiscall`, (begin, end)): with data,
/// `NiTransformData::GuaranteeKeysAtStartAndEnd` (`00a4df40`) on it with the two times (moved
/// through the x87).
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, begin: f32, end: f32) {
    let data = data_of(e, this);
    if data == 0 {
        return;
    }
    e.call(
        DATA_GUARANTEE_KEYS,
        &args![
            data,
            x87_quiet_bits(begin.to_bits()),
            x87_quiet_bits(end.to_bits())
        ],
    );
}

// Typed from 00a3f720
/// `NiTransformInterpolator::GetChannelPosed` (Xbox PDB; `thiscall`, the channel word): for
/// channel 0, 1 or 2 (the low 16 bits) with data, a non-zero answer of the interpolator's slot
/// +0xe0 (given the whole word) means not posed; otherwise the channel is posed when its value
/// (translation x +0xc, rotation x +0x1c, scale +0x28) is not the unset double `-FLT_MAX`
/// (`010241b0`; a NaN counts as posed). Any other channel is not posed.
pub fn get_channel_posed(e: &mut Engine, this: Ptr, channel: u32) -> bool {
    let t = this.addr();
    let value = match channel & 0xffff {
        0 => TRANSLATE,
        1 => ROTATE_X,
        2 => SCALE,
        _ => return false,
    };
    if data_of(e, this) != 0 && e.vcall(t, SLOT_CHANNEL_KEYED, &args![channel]).u32() != 0 {
        return false;
    }
    let unset = x87_load64(e.mem.u64(UNSET_DOUBLE));
    x87_load32(e.mem.u32(t.wrapping_add(value))) != unset
}

// Typed from 00a3f7b0
/// `NiTransformInterpolator::LoadBinary` (Xbox PDB): `NiKeyBasedInterpolator::LoadBinary`, the
/// transform value (`NiQuatTransform::LoadBinary`), its translation kept as the original
/// translation, the data from the stream's link id (`NiStream::ResolveLinkID`, counted). `bPose`
/// is set when there is no data and the scale, the rotation's `m_fX` or the translation's first
/// float is not `-FLT_MAX` (the double at `010241b0`); cleared otherwise.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let t = this.addr();
    e.call(KEY_BASED_LOAD_BINARY, &args![this, stream]);
    e.call(
        QUAT_TRANSFORM_LOAD_BINARY,
        &args![t.wrapping_add(TRANSFORM), stream],
    );
    for word in 0..3u32 {
        let value = e.mem.u32(t.wrapping_add(TRANSLATE + 4 * word));
        e.mem
            .set_u32(t.wrapping_add(ORIGINAL_TRANSLATE + 4 * word), value);
    }
    let data = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
    assign_pointer(e, t.wrapping_add(DATA), data);
    let pose = data_of(e, this) == 0 && !transform_unset(e, t);
    e.mem.set_u8(t.wrapping_add(POSE), u8::from(pose));
}

// Typed from 00a3f870
/// `NiTransformInterpolator::RegisterStreamables` (Xbox PDB; `thiscall`, the stream): false when
/// `NiObject::RegisterStreamables` (`00aa0ad0`) is; otherwise the data's own (its slot +0x54) when
/// there is data, and true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> bool {
    if !e
        .call(OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let data = data_of(e, this);
    if data != 0 {
        e.vcall(data, 0x54, &args![stream]);
    }
    true
}

// Typed from 00a3f8a0
/// `NiTransformInterpolator::SaveBinary` (Xbox PDB; `thiscall`, the stream): the base
/// `SaveBinary` (`00a95ca0`), the transform value (`NiQuatTransform::SaveBinary`) and the data's
/// link (the stream's slot +0x30 with the data).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let t = this.addr();
    e.call(OBJECT_SAVE_BINARY, &args![this, stream]);
    e.call(
        QUAT_TRANSFORM_SAVE_BINARY,
        &args![t.wrapping_add(TRANSFORM), stream],
    );
    let data = data_of(e, this);
    e.vcall(stream, 0x30, &args![data]);
}

// Typed from 00a3f8d0
/// `NiTransformInterpolator::IsEqual` (Xbox PDB; `thiscall`, the other object): equal when
/// `NiObject::IsEqual` (`00c85800`) and the transform values (`NiQuatTransform::operator==`) are,
/// and both have no data or both have data that is equal (the data's slot +0x5c).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (t, o) = (this.addr(), other.addr());
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    if !e
        .call(
            QUAT_TRANSFORM_EQUAL,
            &args![t.wrapping_add(TRANSFORM), o.wrapping_add(TRANSFORM)],
        )
        .bool()
    {
        return false;
    }
    let mine = data_of(e, this);
    let theirs = e.mem.u32(o.wrapping_add(DATA));
    if (mine == 0) != (theirs == 0) {
        return false;
    }
    if mine == 0 {
        return true;
    }
    e.vcall(mine, 0x5c, &args![theirs]).bool()
}

// Typed from 00a3f930
/// The data setter (unnamed in the engine map; `thiscall`, the data): the data pointer takes
/// `data` (the compiler's `NiPointer` assignment, counted) and the last rotation, scale and
/// translation key indices are reset to 0.
pub fn set_data(e: &mut Engine, this: Ptr, data: u32) {
    let t = this.addr();
    assign_pointer(e, t.wrapping_add(DATA), data);
    e.mem.set_u16(t.wrapping_add(LAST_ROTATE_INDEX), 0);
    e.mem.set_u16(t.wrapping_add(LAST_SCALE_INDEX), 0);
    e.mem.set_u16(t.wrapping_add(LAST_TRANSLATE_INDEX), 0);
}

// Typed from 00a3fae0
/// `NiTransformInterpolator::NiTransformInterpolator` (Xbox PDB; `thiscall`, the
/// `NiQuatTransform` by value, `RET 0x20`): the `NiKeyBasedInterpolator` constructor, the eight
/// words of the transform as the transform value, the vtable `01097314`, no data, no pose and the
/// last key indices 0. Answers `this`.
#[allow(clippy::too_many_arguments)]
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    translate_x: u32,
    translate_y: u32,
    translate_z: u32,
    rotate_w: u32,
    rotate_x: u32,
    rotate_y: u32,
    rotate_z: u32,
    scale: u32,
) -> Ptr {
    let t = this.addr();
    e.call(KEY_BASED_CONSTRUCT, &args![this]);
    let words = [
        translate_x,
        translate_y,
        translate_z,
        rotate_w,
        rotate_x,
        rotate_y,
        rotate_z,
        scale,
    ];
    for (i, word) in (0u32..).zip(words) {
        e.mem.set_u32(t.wrapping_add(TRANSFORM + 4 * i), word);
    }
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u32(t.wrapping_add(DATA), 0);
    e.mem.set_u8(t.wrapping_add(POSE), 0);
    e.mem.set_u16(t.wrapping_add(LAST_TRANSLATE_INDEX), 0);
    e.mem.set_u16(t.wrapping_add(LAST_ROTATE_INDEX), 0);
    e.mem.set_u16(t.wrapping_add(LAST_SCALE_INDEX), 0);
    this
}

/// Widens `[*begin, *end]` by the first and last keys' times (the first float of a key) of
/// `count` keys of `size` bytes at `keys`; each time through the x87 (a signalling NaN quieted).
fn widen_range(e: &mut Engine, begin: u32, end: u32, keys: u32, count: u32, size: u32) {
    let first = f32::from_bits(x87_quiet_bits(e.mem.u32(keys)));
    if f32::from_bits(e.mem.u32(begin)) > first {
        e.mem.set_u32(begin, first.to_bits());
    }
    let at = count.wrapping_sub(1).wrapping_mul(size).wrapping_add(keys);
    let last = f32::from_bits(x87_quiet_bits(e.mem.u32(at)));
    if f32::from_bits(e.mem.u32(end)) < last {
        e.mem.set_u32(end, last.to_bits());
    }
}

// Typed from 00a3fb20
/// `NiTransformInterpolator::GetActiveTimeRange` (Xbox PDB): the range starts at the float
/// `01097308` (begin) and `-FLT_MAX` (`01015f5c`, end) and is widened by the first and last key of
/// each key list of the data (`NiTransformData`): the translation keys, the rotation keys (for
/// type 4, Euler keys, the three axis lists of the Euler key object: counts at +0x14, size bytes
/// at +0x2c, keys at +0x30), the scale keys. Without data or keys the range is `[0, 0]`.
pub fn get_active_time_range(e: &mut Engine, this: Ptr, begin: Ptr, end: Ptr) {
    let (b, n) = (begin.addr(), end.addr());
    e.mem
        .set_u32(b, x87_quiet_bits(e.mem.u32(RANGE_BEGIN_FLOAT)));
    e.mem.set_u32(n, x87_quiet_bits(e.mem.u32(RANGE_END_FLOAT)));
    let mut found = false;
    let data = data_of(e, this);
    if data != 0 {
        let count = u32::from(e.mem.u16(data.wrapping_add(TRANSLATE_COUNT)));
        let size = u32::from(e.mem.u8(data.wrapping_add(TRANSLATE_SIZE)));
        let keys = e.mem.u32(data.wrapping_add(TRANSLATE_KEYS));
        if count != 0 {
            widen_range(e, b, n, keys, count, size);
            found = true;
        }
        let count = u32::from(e.mem.u16(data.wrapping_add(ROTATE_COUNT)));
        let kind = e.mem.u32(data.wrapping_add(ROTATE_TYPE));
        let size = u32::from(e.mem.u8(data.wrapping_add(ROTATE_SIZE)));
        let keys = e.mem.u32(data.wrapping_add(ROTATE_KEYS));
        if count != 0 {
            if kind == EULER_KEYS {
                for axis in 0..3u32 {
                    let axis_count = e.mem.u32(keys.wrapping_add(0x14 + 4 * axis));
                    if axis_count != 0 {
                        let axis_keys = e.mem.u32(keys.wrapping_add(0x30 + 4 * axis));
                        let axis_size = u32::from(e.mem.u8(keys.wrapping_add(0x2c + axis)));
                        widen_range(e, b, n, axis_keys, axis_count, axis_size);
                        found = true;
                    }
                }
            } else {
                widen_range(e, b, n, keys, count, size);
                found = true;
            }
        }
        let count = u32::from(e.mem.u16(data.wrapping_add(SCALE_COUNT)));
        let size = u32::from(e.mem.u8(data.wrapping_add(SCALE_SIZE)));
        let keys = e.mem.u32(data.wrapping_add(SCALE_KEYS));
        if count != 0 {
            widen_range(e, b, n, keys, count, size);
            return;
        }
    }
    if !found {
        e.mem.set_u32(b, 0);
        e.mem.set_u32(n, 0);
    }
}

// Typed from 00a3fd10
/// `NiTransformInterpolator::GetSequenceInterpolator` (Xbox PDB; `thiscall`, (begin, end)): the
/// base's sequence interpolator (`NiInterpolator::GetSequenceInterpolator`, `00a57050`); when
/// there is one and this interpolator has data, it gets the data's keys between the times
/// (`NiTransformData::GetSequenceData`, `00a4e410`, into a stack `NiPointer` that starts null)
/// through [`set_data`], its last key indices are reset (again), and the stack pointer is
/// released. Answers the interpolator.
pub fn get_sequence_interpolator(e: &mut Engine, this: Ptr, begin: f32, end: f32) -> u32 {
    let begin = x87_quiet_bits(begin.to_bits());
    let end = x87_quiet_bits(end.to_bits());
    let interpolator = e
        .call(
            INTERPOLATOR_GET_SEQUENCE_INTERPOLATOR,
            &args![this, begin, end],
        )
        .u32();
    if interpolator == 0 {
        return 0;
    }
    let data = data_of(e, this);
    if data == 0 {
        return interpolator;
    }
    e.with_stack(4, |e, slot| {
        e.call(DATA_GET_SEQUENCE_DATA, &args![data, begin, end, slot]);
        let sequence_data = e.mem.u32(slot.addr());
        let target = Ptr::new(interpolator);
        set_data(e, target, sequence_data);
        e.mem
            .set_u16(interpolator.wrapping_add(LAST_ROTATE_INDEX), 0);
        e.mem
            .set_u16(interpolator.wrapping_add(LAST_TRANSLATE_INDEX), 0);
        e.mem
            .set_u16(interpolator.wrapping_add(LAST_SCALE_INDEX), 0);
        let held = e.mem.u32(slot.addr());
        if held != 0 {
            release(e, held);
        }
    });
    interpolator
}

/// Whether the four floats at `a` and `b` are equal (`FUCOMPP` each, a NaN unequal), in order,
/// stopping at the first that is not.
fn quaternions_equal(e: &Engine, a: u32, b: u32) -> bool {
    (0..4u32).all(|i| {
        f32::from_bits(e.mem.u32(a.wrapping_add(4 * i)))
            == f32::from_bits(e.mem.u32(b.wrapping_add(4 * i)))
    })
}

// Typed from 00a3ffd0
/// `NiTransformInterpolator::Collapse` (Xbox PDB; `thiscall`, no stack words): with data, each
/// key list that holds one value is folded into a transform built on the stack (from the
/// translation `011a8400`, rotation `011f3704` and scale `01096b8c`), which then replaces the
/// transform value. Per part, in the order translation, rotation, scale: no keys clears the
/// data's list (`00a4e350`, `00a4e2e0`, `00a4e3b0` with null keys) and keeps the interpolator's
/// own value when it is set (not the double `-FLT_MAX` at `010241b0`); one key (for rotation: of a
/// type other than 4), or keys of type 1 or 5 that all hold the first key's value (points
/// compared by `00439090`, quaternions and floats `==`), also clears the list but takes that
/// value; anything else keeps the own value when set. When all three lists are then empty the
/// data is released and the pointer cleared.
pub fn collapse(e: &mut Engine, this: Ptr) {
    if data_of(e, this) == 0 {
        return;
    }
    let t = this.addr();
    let unset = x87_load64(e.mem.u64(UNSET_DOUBLE));
    let own_set = |e: &Engine, offset: u32| x87_load32(e.mem.u32(t.wrapping_add(offset))) != unset;
    let mut transform = [0u32; 8];
    for i in 0..3u32 {
        transform[i as usize] = e.mem.u32(DEFAULT_TRANSLATE.wrapping_add(4 * i));
    }
    for i in 0..4u32 {
        transform[3 + i as usize] = e.mem.u32(DEFAULT_ROTATE.wrapping_add(4 * i));
    }
    transform[7] = x87_quiet_bits(e.mem.u32(DEFAULT_SCALE));
    e.with_stack(0x10, |e, first| {
        let f = first.addr();
        // Translation.
        let data = data_of(e, this);
        let count = u32::from(e.mem.u16(data.wrapping_add(TRANSLATE_COUNT)));
        let keys = e.mem.u32(data.wrapping_add(TRANSLATE_KEYS));
        let kind = e.mem.u32(data.wrapping_add(TRANSLATE_TYPE));
        let mut keep_own = true;
        if count == 0 {
            e.call(DATA_SET_POSITION_KEYS, &args![data, 0u32, 0u32, 0u32]);
        } else {
            for i in 0..3u32 {
                let word = e.mem.u32(keys.wrapping_add(4 + 4 * i));
                e.mem.set_u32(f.wrapping_add(4 * i), word);
            }
            let fold = if count == 1 {
                true
            } else if kind == 1 || kind == 5 {
                let mut same = true;
                let mut i = 1u32;
                while i < count {
                    let size = u32::from(e.mem.u8(data.wrapping_add(TRANSLATE_SIZE)));
                    let value = size.wrapping_mul(i).wrapping_add(keys).wrapping_add(4);
                    if e.call(POINTS_DIFFER, &args![value, f]).bool() {
                        same = false;
                    }
                    i += 1;
                    if !same {
                        break;
                    }
                }
                same
            } else {
                false
            };
            if fold {
                e.call(DATA_SET_POSITION_KEYS, &args![data, 0u32, 0u32, 0u32]);
                for i in 0..3u32 {
                    transform[i as usize] = e.mem.u32(f.wrapping_add(4 * i));
                }
                keep_own = false;
            }
        }
        if keep_own && own_set(e, TRANSLATE) {
            for i in 0..3u32 {
                transform[i as usize] = e.mem.u32(t.wrapping_add(TRANSLATE + 4 * i));
            }
        }
        // Rotation.
        let data = data_of(e, this);
        let count = u32::from(e.mem.u16(data.wrapping_add(ROTATE_COUNT)));
        let kind = e.mem.u32(data.wrapping_add(ROTATE_TYPE));
        let keys = e.mem.u32(data.wrapping_add(ROTATE_KEYS));
        let mut keep_own = true;
        if count == 0 {
            e.call(DATA_SET_ROTATION_KEYS, &args![data, 0u32, 0u32, 0u32]);
        } else {
            for i in 0..4u32 {
                let word = e.mem.u32(keys.wrapping_add(4 + 4 * i));
                e.mem.set_u32(f.wrapping_add(4 * i), word);
            }
            let fold = if count == 1 && kind != EULER_KEYS {
                true
            } else if kind == 1 || kind == 5 {
                let mut same = true;
                let mut i = 1u32;
                while i < count {
                    let size = u32::from(e.mem.u8(data.wrapping_add(ROTATE_SIZE)));
                    let value = size.wrapping_mul(i).wrapping_add(keys).wrapping_add(4);
                    if !quaternions_equal(e, f, value) {
                        same = false;
                    }
                    i += 1;
                    if !same {
                        break;
                    }
                }
                same
            } else {
                false
            };
            if fold {
                e.call(DATA_SET_ROTATION_KEYS, &args![data, 0u32, 0u32, 0u32]);
                for i in 0..4u32 {
                    transform[3 + i as usize] = e.mem.u32(f.wrapping_add(4 * i));
                }
                keep_own = false;
            }
        }
        if keep_own && own_set(e, ROTATE_X) {
            for i in 0..4u32 {
                transform[3 + i as usize] = e.mem.u32(t.wrapping_add(ROTATE + 4 * i));
            }
        }
        // Scale.
        let data = data_of(e, this);
        let count = u32::from(e.mem.u16(data.wrapping_add(SCALE_COUNT)));
        let kind = e.mem.u32(data.wrapping_add(SCALE_TYPE));
        let keys = e.mem.u32(data.wrapping_add(SCALE_KEYS));
        let mut keep_own = true;
        if count == 0 {
            e.call(DATA_SET_SCALE_KEYS, &args![data, 0u32, 0u32, 0u32]);
        } else {
            let value = x87_quiet_bits(e.mem.u32(keys.wrapping_add(4)));
            let fold = if count == 1 {
                true
            } else if kind == 1 || kind == 5 {
                let mut same = true;
                let mut i = 1u32;
                while i < count {
                    let size = u32::from(e.mem.u8(data.wrapping_add(SCALE_SIZE)));
                    let at_key = size.wrapping_mul(i).wrapping_add(keys).wrapping_add(4);
                    if f32::from_bits(e.mem.u32(at_key)) != f32::from_bits(value) {
                        same = false;
                    }
                    i += 1;
                    if !same {
                        break;
                    }
                }
                same
            } else {
                false
            };
            if fold {
                e.call(DATA_SET_SCALE_KEYS, &args![data, 0u32, 0u32, 0u32]);
                transform[7] = value;
                keep_own = false;
            }
        }
        if keep_own && own_set(e, SCALE) {
            transform[7] = x87_quiet_bits(e.mem.u32(t.wrapping_add(SCALE)));
        }
    });
    let data = data_of(e, this);
    if e.mem.u16(data.wrapping_add(TRANSLATE_COUNT)) == 0
        && e.mem.u16(data.wrapping_add(ROTATE_COUNT)) == 0
        && e.mem.u16(data.wrapping_add(SCALE_COUNT)) == 0
        && data != 0
    {
        release(e, data);
        e.mem.set_u32(t.wrapping_add(DATA), 0);
    }
    for (i, word) in (0u32..).zip(transform) {
        e.mem.set_u32(t.wrapping_add(TRANSFORM + 4 * i), word);
    }
}

// Typed from 00a40360
/// The member copy (unnamed in the engine map): `00aa0ab0` (the key-based interpolator's copy),
/// then the transform value, the original translation, the data (counted) and the last key
/// indices into `clone`.
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning_process: Ptr) {
    let (t, c) = (this.addr(), clone.addr());
    e.call(KEY_BASED_COPY_MEMBERS, &args![this, clone, cloning_process]);
    copy_transform(e, t, c.wrapping_add(TRANSFORM));
    for word in 0..3u32 {
        let value = e.mem.u32(t.wrapping_add(ORIGINAL_TRANSLATE + 4 * word));
        e.mem
            .set_u32(c.wrapping_add(ORIGINAL_TRANSLATE + 4 * word), value);
    }
    let data = data_of(e, this);
    assign_pointer(e, c.wrapping_add(DATA), data);
    for field in [LAST_TRANSLATE_INDEX, LAST_ROTATE_INDEX, LAST_SCALE_INDEX] {
        let value = e.mem.u16(t.wrapping_add(field));
        e.mem.set_u16(c.wrapping_add(field), value);
    }
}

// Typed from 00a403f0
/// The creation function of `NiTransformInterpolator` (unnamed in the engine map; a function
/// Ghidra did not make): allocates 0x48 bytes (`operator new`) and, when that succeeds, runs the
/// constructor from data (`00a3fa30`) with no data on them, answering its result; null otherwise.
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    e.call(CONSTRUCT_FROM_DATA, &args![block, 0u32]).ptr()
}

// Typed from 00a40410
/// `NiTransformInterpolator::_scalar_deleting_destructor_` (Xbox PDB): releases the data (when
/// there is one; the word is left as it is), runs the `NiKeyBasedInterpolator` destructor body
/// (`00a3ca30`) and, when bit 0 of `flags` is set, the sized delete of 0x48 bytes. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let data = data_of(e, this);
    if data != 0 {
        release(e, data);
    }
    e.call(KEY_BASED_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a40460
/// `NiTransformInterpolator::CreateClone` (Xbox PDB): a new interpolator (0x48 bytes,
/// `operator new`, the constructor from data `00a3fa30` with no data; null when the allocation
/// fails) given this one's members (`00a40360`, which runs on null too). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    let clone = if block != 0 {
        e.call(CONSTRUCT_FROM_DATA, &args![block, 0u32]).u32()
    } else {
        0
    };
    copy_members(e, this, Ptr::new(clone), cloning_process);
    Ptr::new(clone)
}

// Typed from 00a404b0
/// `NiTransformInterpolator::GetViewerStrings` (Xbox PDB; `thiscall`, the strings): the parent's
/// strings (`NiKeyBasedInterpolator::GetViewerStrings`, `00a3cbf0`), the class name (the first
/// word of the `NiRTTI` record at `011f3e50`, through `NiGetViewerString`) appended (growing the
/// array to the step +0xE plus the size when the 16-bit size +0xA has reached the capacity +0x8;
/// the text goes in through the strings argument's stack word), the transform value's strings
/// (`NiQuatTransform::GetViewerStrings`) and, with data, the data's (its slot +0x60).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let t = this.addr();
    e.call(KEY_BASED_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
    e.call(
        QUAT_TRANSFORM_GET_VIEWER_STRINGS,
        &args![t.wrapping_add(TRANSFORM), strings],
    );
    let data = data_of(e, this);
    if data != 0 {
        e.vcall(data, 0x60, &args![strings]);
    }
}
