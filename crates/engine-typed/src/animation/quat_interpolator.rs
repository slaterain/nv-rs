//! `NiQuaternionInterpolator`'s members besides its RTTI (which is [`super::rtti`]'s): the key
//! content, the channel-posed test, the collapse, the time range and its guarantee, the binary and
//! viewer-string methods, the sequence interpolator, the update, the clone and the equality.
//!
//! Fields as the code reads them (Xbox PDB; the object is 0x24 bytes): the last time (+8), the
//! quaternion value (+0xc, four floats), the rotation data (+0x1c, a `NiPointer`) and the last key
//! index (+0x20). `NiRotData`: key count (+8), keys (+0xc), key type (+0x10) and key size (+0x14);
//! for Euler keys (type 4) the key object's axis counts (+0x14), size bytes (+0x2c) and keys (+0x30).
//!
//! **Floats.** No arithmetic: floats are copied and compared. A value the exe moves through the
//! x87 is stored with a signalling NaN quieted ([`x87_quiet_bits`]); the time range's comparisons
//! are the x87's ([`x87_load32`], [`x87_store32`]), as in the translation. Runs on both threads.

use super::{color_interp, forwarding, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::sync_direct::{interlocked_decrement, interlocked_increment};
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `NiQuaternionInterpolator`'s fields: the last time, the quaternion value, the rotation data
/// and the last key index.
const LAST_TIME: u32 = 0x8;
const QUATERNION_VALUE: u32 = 0xc;
const DATA: u32 = 0x1c;
const LAST_INDEX: u32 = 0x20;
const OBJECT_SIZE: u32 = 0x24;
/// `NiRotData`'s fields: key count, keys, key type and key size; the Euler key object's axis
/// counts, size bytes and keys.
const KEY_COUNT: u32 = 0x8;
const KEYS: u32 = 0xc;
const KEY_TYPE: u32 = 0x10;
const KEY_SIZE: u32 = 0x14;
const AXIS_COUNT: u32 = 0x14;
const AXIS_SIZE: u32 = 0x2c;
const AXIS_KEYS: u32 = 0x30;
/// The key type whose rotation keys are three axis key lists (Euler keys).
const EULER_KEYS: u32 = 4;
/// The class's vtable and its `NiRTTI` record.
const VTABLE: u32 = 0x0109_86f4;
const RTTI: u32 = 0x011f_3f60;
/// The quaternion an interpolator without keys holds (`011f4208`, four floats), `FLT_MAX`
/// (`010986e8`) and `-FLT_MAX` (`01015f5c`), and the member names `"m_kQuaternionValue"`
/// (`01098800`) and `"m_spQuaternionData"` (`010987ec`).
const DEFAULT_QUATERNION: u32 = 0x011f_4208;
const HIGHEST_FLOAT: u32 = 0x0109_86e8;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const NAME_QUATERNION_VALUE: u32 = 0x0109_8800;
const NAME_QUATERNION_DATA: u32 = 0x0109_87ec;
/// Vtable slots: an object's delete (4), the data's equality (+0x5c), the stream's save link id
/// (+0x30).
const DELETE_SLOT: u32 = 4;
const SLOT_DATA_IS_EQUAL: u32 = 0x5c;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
/// Callees called by address: the quaternion compare (`00a92660`) and difference test
/// (`0064a290`), `NiRotData`'s key guarantee (`00a48f70`) and sequence data (`00a48280`),
/// `NiRotKey::GenInterp` (`00a28740`), `NiQuaternion::SaveBinary` (`00a6e4a0`), `NiObject::IsEqual`
/// (`00c85800`), `NiInterpolator::GetSequenceInterpolator` (`00a57050`),
/// `NiKeyBasedInterpolator`'s constructor (`00a3ca10`) and `GetViewerStrings` (`00a3cbf0`),
/// `operator new` (`00aa13e0`), `NiGetViewerString` (`00a7d330`), its pointer overload
/// (`00a7d5a0`), `NiQuaternion::GetViewerString` (`00a6e190`) and the viewer-string array's grow
/// (`0096ad30`) and store (`0096ae90`).
const QUATERNION_COMPARE: u32 = 0x00a9_2660;
const QUATERNION_DIFFERS: u32 = 0x0064_a290;
const ROT_DATA_GUARANTEE_KEYS: u32 = 0x00a4_8f70;
const ROT_DATA_GET_SEQUENCE_DATA: u32 = 0x00a4_8280;
const ROT_KEY_GEN_INTERP: u32 = 0x00a2_8740;
const QUATERNION_SAVE_BINARY: u32 = 0x00a6_e4a0;
const OBJECT_IS_EQUAL: u32 = 0x00c8_5800;
const BASE_GET_SEQUENCE_INTERPOLATOR: u32 = 0x00a5_7050;
const KEY_BASED_CONSTRUCT: u32 = 0x00a3_ca10;
const KEY_BASED_GET_VIEWER_STRINGS: u32 = 0x00a3_cbf0;
const VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const QUATERNION_GET_VIEWER_STRING: u32 = 0x00a6_e190;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// Releases a counted object (count at +4): its delete slot (4) runs when the count reaches 0.
fn release(e: &mut Engine, object: u32) {
    if interlocked_decrement(e, object.wrapping_add(4)) == 0 {
        e.vcall(object, DELETE_SLOT, &args![]);
    }
}

/// Copies the four words of a quaternion.
fn copy_quaternion(e: &mut Engine, to: u32, from: u32) {
    for word in 0..4u32 {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}

// Typed from 00a487e0
/// `NiQuaternionInterpolator::GetKeyContent` (Xbox PDB; `thiscall`, the channel word, not read):
/// 2, the one key content a quaternion interpolator has.
pub fn get_key_content(_e: &mut Engine, _this: Ptr, _channel: u32) -> u32 {
    2
}

// Typed from 00a48800
/// `NiQuaternionInterpolator::GetChannelPosed` (Xbox PDB; `thiscall`, the channel word, not read):
/// false with rotation data; otherwise true when the quaternion compare (`00a92660`) of the value
/// and the quaternion at `011f4208` answers 0.
pub fn get_channel_posed(e: &mut Engine, this: Ptr, _channel: u32) -> bool {
    let t = this.addr();
    if e.mem.u32(t.wrapping_add(DATA)) != 0 {
        return false;
    }
    !e.call(
        QUATERNION_COMPARE,
        &args![t.wrapping_add(QUATERNION_VALUE), DEFAULT_QUATERNION],
    )
    .bool()
}

// Typed from 00a48820
/// `NiQuaternionInterpolator::Collapse` (Xbox PDB; `thiscall`): with rotation data, no keys
/// release the data and set the value to the quaternion at `011f4208`; otherwise the first key's
/// quaternion (key +4) becomes the value and the data is released when there is one key not of
/// type 4 (Euler), or when the type is 1 or 5 and every other key's quaternion equals the first
/// (`0064a290` says none differs, the keys the data's key size apart).
pub fn collapse(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let data = e.mem.u32(t.wrapping_add(DATA));
    if data == 0 {
        return;
    }
    let count = e.mem.u32(data.wrapping_add(KEY_COUNT));
    let size = u32::from(e.mem.u8(data.wrapping_add(KEY_SIZE)));
    let keys = e.mem.u32(data.wrapping_add(KEYS));
    let key_type = e.mem.u32(data.wrapping_add(KEY_TYPE));
    if count == 0 {
        release(e, data);
        e.mem.set_u32(t.wrapping_add(DATA), 0);
        copy_quaternion(e, t.wrapping_add(QUATERNION_VALUE), DEFAULT_QUATERNION);
        return;
    }
    e.with_stack(0x10, |e, first| {
        let first = first.addr();
        copy_quaternion(e, first, keys.wrapping_add(4));
        if count != 1 || key_type == EULER_KEYS {
            if key_type != 1 && key_type != 5 {
                return;
            }
            let mut index = 1u32;
            while index < count {
                let key = size.wrapping_mul(index).wrapping_add(keys).wrapping_add(4);
                if e.call(QUATERNION_DIFFERS, &args![key, first]).bool() {
                    return;
                }
                index += 1;
            }
        }
        let data = e.mem.u32(t.wrapping_add(DATA));
        if data != 0 {
            release(e, data);
            e.mem.set_u32(t.wrapping_add(DATA), 0);
        }
        copy_quaternion(e, t.wrapping_add(QUATERNION_VALUE), first);
    });
}

// Typed from 00a48960
/// `NiQuaternionInterpolator::GuaranteeTimeRange` (Xbox PDB; `thiscall`, (start, end), `RET 8`):
/// with rotation data, `NiRotData::GuaranteeKeysAtStartAndEnd` (`00a48f70`) on it with the two
/// times, each moved through the x87 (a signalling NaN quieted).
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        return;
    }
    e.call(
        ROT_DATA_GUARANTEE_KEYS,
        &args![
            data,
            x87_quiet_bits(start.to_bits()),
            x87_quiet_bits(end.to_bits())
        ],
    );
}

// Typed from 00a48a20
/// `NiQuaternionInterpolator::SaveBinary` (Xbox PDB; `thiscall`, the stream): the base
/// `SaveBinary` (`00a95ca0`), the value (`NiQuaternion::SaveBinary`), then the stream's
/// `SaveLinkID` (slot +0x30) of the rotation data.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00a9_5ca0,
        forwarding::bs_grab_ik_note_link_object(e, this, stream)
    );
    e.call(
        QUATERNION_SAVE_BINARY,
        &args![t.wrapping_add(QUATERNION_VALUE), stream],
    );
    let data = e.mem.u32(t.wrapping_add(DATA));
    e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![data]);
}

// Typed from 00a48a50
/// `NiQuaternionInterpolator::IsEqual` (Xbox PDB; `thiscall`, the other object): equal when
/// `NiObject::IsEqual` (`00c85800`) and the values not differing (`0064a290`) are, and both have
/// no rotation data or both have data equal by its own `IsEqual` (slot +0x5c).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (t, o) = (this.addr(), other.addr());
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    if e.call(
        QUATERNION_DIFFERS,
        &args![
            t.wrapping_add(QUATERNION_VALUE),
            o.wrapping_add(QUATERNION_VALUE)
        ],
    )
    .bool()
    {
        return false;
    }
    let own = e.mem.u32(t.wrapping_add(DATA));
    let theirs = e.mem.u32(o.wrapping_add(DATA));
    if (own == 0) != (theirs == 0) {
        return false;
    }
    if own == 0 {
        return true;
    }
    e.vcall(own, SLOT_DATA_IS_EQUAL, &args![theirs]).bool()
}

// Typed from 00a48ac0
/// `NiQuaternionInterpolator::GetActiveTimeRange` (Xbox PDB; `thiscall`, the addresses of the
/// begin and end times, `RET 8`): (0, 0) without rotation data or keys; for keys of a type other
/// than 4 the first key's time and the last key's (by the key size); for Euler keys (type 4) the
/// lowest first time and the highest last time of the three axes (the axis key arrays at key
/// +0x30, their counts at +0x14 and key sizes at +0x2c, one each), from (`FLT_MAX`, `-FLT_MAX`).
pub fn get_active_time_range(e: &mut Engine, this: Ptr, begin: Ptr, end: Ptr) {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    let (count, key_type, size, keys) = if data == 0 {
        (0, 0, 0, 0)
    } else {
        (
            e.mem.u32(data.wrapping_add(KEY_COUNT)),
            e.mem.u32(data.wrapping_add(KEY_TYPE)),
            u32::from(e.mem.u8(data.wrapping_add(KEY_SIZE))),
            e.mem.u32(data.wrapping_add(KEYS)),
        )
    };
    if data == 0 || count == 0 {
        e.mem.set_u32(begin.addr(), 0);
        e.mem.set_u32(end.addr(), 0);
        return;
    }
    if key_type != EULER_KEYS {
        e.mem.set_u32(begin.addr(), x87_quiet_bits(e.mem.u32(keys)));
        let last = count.wrapping_sub(1).wrapping_mul(size).wrapping_add(keys);
        e.mem.set_u32(end.addr(), x87_quiet_bits(e.mem.u32(last)));
        return;
    }
    let mut lowest = x87_quiet_bits(e.mem.u32(HIGHEST_FLOAT));
    let mut highest = x87_quiet_bits(e.mem.u32(LOWEST_FLOAT));
    for axis in 0..3u32 {
        let axis_keys = e.mem.u32(keys.wrapping_add(AXIS_KEYS + 4 * axis));
        let axis_count = e.mem.u32(keys.wrapping_add(AXIS_COUNT + 4 * axis));
        let axis_size = u32::from(e.mem.u8(keys.wrapping_add(AXIS_SIZE + axis)));
        let first = x87_store32(x87_load32(e.mem.u32(axis_keys)));
        if x87_load32(lowest) > x87_load32(first) {
            lowest = first;
        }
        let last = axis_count
            .wrapping_sub(1)
            .wrapping_mul(axis_size)
            .wrapping_add(axis_keys);
        let last = x87_store32(x87_load32(e.mem.u32(last)));
        if x87_load32(highest) < x87_load32(last) {
            highest = last;
        }
    }
    e.mem.set_u32(begin.addr(), x87_quiet_bits(lowest));
    e.mem.set_u32(end.addr(), x87_quiet_bits(highest));
}

// Typed from 00a48bc0
/// `NiQuaternionInterpolator::GetSequenceInterpolator` (Xbox PDB; `thiscall`, (start, end), `RET
/// 8`): `NiInterpolator::GetSequenceInterpolator` makes the new interpolator; with rotation data,
/// `NiRotData::GetSequenceData` for the times goes into a stack `NiPointer` that starts null, is
/// assigned (counted) to the new interpolator's data, whose last index is cleared, and is then
/// released. Answers the new interpolator. Both times are moved through the x87, start first.
pub fn get_sequence_interpolator(e: &mut Engine, this: Ptr, start: f32, end: f32) -> u32 {
    let start = x87_quiet_bits(start.to_bits());
    let end = x87_quiet_bits(end.to_bits());
    let sequence = e
        .call(BASE_GET_SEQUENCE_INTERPOLATOR, &args![this, start, end])
        .u32();
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        return sequence;
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        e.call(ROT_DATA_GET_SEQUENCE_DATA, &args![data, start, end, local]);
        let copy = e.mem.u32(local.addr());
        let slot = sequence.wrapping_add(DATA);
        let old = e.mem.u32(slot);
        if old != copy {
            if old != 0 {
                release(e, old);
            }
            e.mem.set_u32(slot, copy);
            if copy != 0 {
                interlocked_increment(e, copy.wrapping_add(4));
            }
        }
        e.mem.set_u32(sequence.wrapping_add(LAST_INDEX), 0);
        let copy = e.mem.u32(local.addr());
        if copy != 0 {
            release(e, copy);
        }
    });
    sequence
}

// Typed from 00a48c80
/// `NiQuaternionInterpolator::Update` (Xbox PDB; `thiscall`, (time, the target it does not read,
/// &quaternion), `RET 0xC`): at the last time (+8) the value is copied out and the answer is
/// whether the quaternion compare (`00a92660`) of it and the quaternion at `011f4208` answers 0.
/// Otherwise, with rotation data holding keys, `NiRotKey::GenInterp` at the time (into a local)
/// becomes the value; then when the compare answers 0 the value is copied out, the time kept as
/// the last time, and true answered; else false.
pub fn update(e: &mut Engine, this: Ptr, time: f32, _target: u32, value: Ptr) -> bool {
    let t = this.addr();
    let value_address = t.wrapping_add(QUATERNION_VALUE);
    if time == e.mem.f32(t.wrapping_add(LAST_TIME)) {
        copy_quaternion(e, value.addr(), value_address);
        return !e
            .call(
                QUATERNION_COMPARE,
                &args![value_address, DEFAULT_QUATERNION],
            )
            .bool();
    }
    let data = e.mem.u32(t.wrapping_add(DATA));
    if data != 0 {
        let count = e.mem.u32(data.wrapping_add(KEY_COUNT));
        let size = u32::from(e.mem.u8(data.wrapping_add(KEY_SIZE)));
        let key_type = e.mem.u32(data.wrapping_add(KEY_TYPE));
        let keys = e.mem.u32(data.wrapping_add(KEYS));
        if count != 0 {
            e.with_stack(0x10, |e, local| {
                let result = e
                    .call(
                        ROT_KEY_GEN_INTERP,
                        &args![
                            local,
                            x87_quiet_bits(time.to_bits()),
                            keys,
                            key_type,
                            count,
                            t.wrapping_add(LAST_INDEX),
                            size
                        ],
                    )
                    .u32();
                copy_quaternion(e, value_address, result);
            });
        }
    }
    if e.call(
        QUATERNION_COMPARE,
        &args![value_address, DEFAULT_QUATERNION],
    )
    .bool()
    {
        return false;
    }
    copy_quaternion(e, value.addr(), value_address);
    e.mem
        .set_u32(t.wrapping_add(LAST_TIME), x87_quiet_bits(time.to_bits()));
    true
}

// Typed from 00a48e20
/// `NiQuaternionInterpolator::CreateClone` (Xbox PDB; `thiscall`, the cloning process): a new
/// 0x24-byte interpolator (`operator new`, `NiKeyBasedInterpolator`'s constructor, the vtable
/// `010986f4`, the value from `011f4208`, no data, index 0) given this one's members
/// (`00a3c0a0`, also run with a null clone when the allocation fails). Answers the clone or null.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object != 0 {
        e.call(KEY_BASED_CONSTRUCT, &args![object]);
        e.mem.set_u32(object, VTABLE);
        copy_quaternion(e, object.wrapping_add(QUATERNION_VALUE), DEFAULT_QUATERNION);
        e.mem.set_u32(object.wrapping_add(DATA), 0);
        e.mem.set_u32(object.wrapping_add(LAST_INDEX), 0);
    }
    typed_call!(
        FAMILY,
        0x00a3_c0a0,
        color_interp::copy_members(e, this, Ptr::new(object), cloning)
    );
    Ptr::new(object)
}

/// Appends `text` to a viewer-string array as the exe's inlined `Add` does: when the 16-bit size
/// (+0xa) has reached the capacity (+0x8) the array grows to the step (+0xe) plus the size, then
/// the string is stored at the old size through the stack slot holding it.
fn push_viewer_string(e: &mut Engine, strings: u32, slot: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    e.mem.set_u32(slot, text);
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step.wrapping_add(size)]);
    }
    e.call(STRINGS_SET_AT, &args![strings, size, slot]);
}

// Typed from 00a48ea0
/// `NiQuaternionInterpolator::GetViewerStrings` (Xbox PDB; `thiscall`, the viewer-string array):
/// the base's strings (`00a3cbf0`), then the class name (the first word of the `NiRTTI` record at
/// `011f3f60`), the value's string (`"m_kQuaternionValue"`) and the data pointer's
/// (`"m_spQuaternionData"`), each appended through one stack slot.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(KEY_BASED_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.mem.u32(RTTI);
        let text = e.call(VIEWER_STRING, &args![class_name]).u32();
        push_viewer_string(e, strings.addr(), slot, text);
        let text = e
            .call(
                QUATERNION_GET_VIEWER_STRING,
                &args![
                    this.addr().wrapping_add(QUATERNION_VALUE),
                    NAME_QUATERNION_VALUE
                ],
            )
            .u32();
        push_viewer_string(e, strings.addr(), slot, text);
        let data = e.mem.u32(this.addr().wrapping_add(DATA));
        let text = e
            .call(VIEWER_STRING_POINTER, &args![NAME_QUATERNION_DATA, data])
            .u32();
        push_viewer_string(e, strings.addr(), slot, text);
    });
}
