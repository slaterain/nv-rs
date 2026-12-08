//! The float interpolator (`NiFloatInterpolator`, an Xbox PDB NiAnimation source unit): its
//! constructor, its channel test, its collapse, its pose value and time range, its equality, its
//! sequence interpolator, its member copy, its binary load and save, its clone and its viewer
//! strings. Its `Update` (`00a3c6d0`) is [`super::interp::float_update`] and its `GetRTTI`
//! (`00a3c380`) [`super::rtti::ni_float_interpolator_rtti`].
//!
//! Fields as the code reads them (Xbox PDB): the last update time (+8), the value (+0xc), the
//! `NiFloatData` pointer (+0x10) and the last key index (+0x14); the object is 0x18 bytes. The data
//! is reference counted (count at +4): assigning it releases the old object and keeps the new one,
//! through the interlocked operations.
//!
//! Floats are only copied and compared through the x87 (a load and a store quiet a signalling NaN),
//! so both threads' control words give the same bits. Runs on both threads.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// The class's vtable and object size (the `CreateClone` allocation).
const VTABLE: u32 = 0x0109_6f34;
const OBJECT_SIZE: u32 = 0x18;
/// The class's `NiRTTI` record, and the member names `"m_fFloatValue"` and `"m_spFloatData"`.
const RTTI: u32 = 0x011f_3738;
const NAME_FLOAT_VALUE: u32 = 0x0109_703c;
const NAME_FLOAT_DATA: u32 = 0x0109_702c;
/// The "no value" float (`-FLT_MAX`), read where it is.
const INVALID_FLOAT: u32 = 0x0109_a918;
/// The fields: value, data, last index (the last time, +8, is [`super::interp`]'s).
const VALUE: u32 = 0xc;
const FLOAT_DATA: u32 = 0x10;
const LAST_INDEX: u32 = 0x14;
/// `NiFloatData`'s fields: key count, keys, key type, key size.
const KEY_COUNT: u32 = 0x8;
const KEYS: u32 = 0xc;
const KEY_TYPE: u32 = 0x10;
const KEY_SIZE: u32 = 0x14;
/// `NiKeyBasedInterpolator`'s constructor and member copy (`00a3ca10`, `00aa0ab0`) and
/// `NiObject::IsEqual` (`00c85800`).
const KEY_BASED_CONSTRUCT: u32 = 0x00a3_ca10;
const KEY_BASED_COPY_MEMBERS: u32 = 0x00aa_0ab0;
const OBJECT_IS_EQUAL: u32 = 0x00c8_5800;
/// `NiFloatData::GuaranteeKeysAtStartAndEnd` (`00a3cc40`) and `GetSequenceData` (`00a3ce20`);
/// `NiInterpolator::GetSequenceInterpolator` (`00a57050`); `007fc2b0`, the `NiPointer` assignment
/// at +0x10.
const FLOAT_DATA_GUARANTEE_KEYS: u32 = 0x00a3_cc40;
const FLOAT_DATA_GET_SEQUENCE_DATA: u32 = 0x00a3_ce20;
const INTERPOLATOR_GET_SEQUENCE_INTERPOLATOR: u32 = 0x00a5_7050;
const SET_POINTER_AT_0X10: u32 = 0x007f_c2b0;
/// `NiStream::ResolveLinkID` (`00a64620`) and `NiNew` (`00aa13e0`).
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
/// `InterlockedIncrement` and `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// Vtable slots: an object's delete (4), the data's `IsEqual` (+0x5c), the stream's `SaveLinkID`
/// (+0x30).
const DELETE_SLOT: u32 = 4;
const SLOT_DATA_IS_EQUAL: u32 = 0x5c;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
/// `NiKeyBasedInterpolator::GetViewerStrings` (`00a3cbf0`), `NiGetViewerString`
/// (`00a7d330`), its float (`00a7d550`) and pointer (`00a7d5a0`) overloads, and the
/// viewer-string array's grow (`0096ad30`) and store (`0096ae90`).
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a3_cbf0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const NI_GET_VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The stream's input (+0x24c) and output (+0x250) files, and a file's position (+4), read (+8)
/// and write (+0xc) functions.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
const BINARY_STREAM_WRITE: u32 = 0xc;

/// Releases a reference to `object` (non-null): one off the count at +4, and at zero its vtable's
/// delete slot (4).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, DELETE_SLOT, &args![]);
    }
}

/// `m_spFloatData = data` as the `NiPointer` assignment does: when it changes, the old object is
/// released and the new one gains a reference.
fn set_data(e: &mut Engine, this: u32, data: u32) {
    let old = e.mem.u32(this.wrapping_add(FLOAT_DATA));
    if old == data {
        return;
    }
    if old != 0 {
        release(e, old);
    }
    e.mem.set_u32(this.wrapping_add(FLOAT_DATA), data);
    if data != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![data.wrapping_add(4)]);
    }
}

/// Releases the float data (when set) and clears the pointer.
fn clear_float_data(e: &mut Engine, this: u32) {
    let data = e.mem.u32(this.wrapping_add(FLOAT_DATA));
    if data != 0 {
        release(e, data);
        e.mem.set_u32(this.wrapping_add(FLOAT_DATA), 0);
    }
}

/// One read through the stream's read function into `buffer`: the word at `slot` is set to
/// `component` and passed as the component size; the position advances by the bytes read.
fn stream_read(e: &mut Engine, stream: u32, buffer: u32, size: u32, component: u32, slot: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    e.mem.set_u32(slot, component);
    let bytes = e.call(read, &args![input, buffer, size, slot, 1u32]).u32();
    let position = e.mem.u32(input.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// Appends `text` to a viewer-string array as the exe's inlined `Add` does: when the 16-bit size
/// (+0xa) has reached the capacity (+0x8) the array grows to the step (+0xe) plus the size, then
/// the string is stored at the old size through a stack slot holding it.
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step.wrapping_add(size)]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a3c390
/// `NiFloatInterpolator::NiFloatInterpolator` (Xbox PDB; `thiscall`, the pose value, `RET 4`): the
/// `NiKeyBasedInterpolator` constructor, then the value (an x87 copy: a signalling NaN is quiet),
/// the vtable, no float data and last index 0. Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr, value: f32) -> Ptr {
    let t = this.addr();
    e.call(KEY_BASED_CONSTRUCT, &args![this]);
    e.mem
        .set_u32(t.wrapping_add(VALUE), x87_quiet_bits(value.to_bits()));
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u32(t.wrapping_add(FLOAT_DATA), 0);
    e.mem.set_u32(t.wrapping_add(LAST_INDEX), 0);
    this
}

// Typed from 00a3c3f0
/// `NiFloatInterpolator::GetChannelPosed` (Xbox PDB; `thiscall`, one word, the channel, not read):
/// false with float data; otherwise whether the value differs from the "no value" float (`FUCOMPP`:
/// a NaN counts as different).
pub fn get_channel_posed(e: &mut Engine, this: Ptr, _channel: u32) -> bool {
    let t = this.addr();
    if e.mem.u32(t.wrapping_add(FLOAT_DATA)) != 0 {
        return false;
    }
    let value = x87_load32(e.mem.u32(t.wrapping_add(VALUE)));
    let invalid = x87_load32(e.mem.u32(INVALID_FLOAT));
    invalid != value
}

// Typed from 00a3c420
/// `NiFloatInterpolator::Collapse` (Xbox PDB; `thiscall`, no words): without float data nothing
/// happens. With no keys the data is released and the value becomes the "no value" float. With one
/// key, or with linear (1) or step (5) keys that all hold the first key's value (`FUCOMPP`, so a NaN
/// counts as different; the stride is the data's key size, the value at +4 of a key), the data is
/// released and the first key's value (stored once, quiet) becomes the value; any other key type, or
/// a differing key, changes nothing.
pub fn collapse(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let data = e.mem.u32(t.wrapping_add(FLOAT_DATA));
    if data == 0 {
        return;
    }
    let key_type = e.mem.u32(data.wrapping_add(KEY_TYPE));
    let key_size = e.mem.u8(data.wrapping_add(KEY_SIZE));
    let count = e.mem.u32(data.wrapping_add(KEY_COUNT));
    let keys = e.mem.u32(data.wrapping_add(KEYS));
    if count == 0 {
        release(e, data);
        e.mem.set_u32(t.wrapping_add(FLOAT_DATA), 0);
        let invalid = x87_quiet_bits(e.mem.u32(INVALID_FLOAT));
        e.mem.set_u32(t.wrapping_add(VALUE), invalid);
        return;
    }
    let first = x87_quiet_bits(e.mem.u32(keys.wrapping_add(4)));
    if count != 1 {
        if key_type != 1 && key_type != 5 {
            return;
        }
        let mut index = 1u32;
        while index < count {
            let key = u32::from(key_size)
                .wrapping_mul(index)
                .wrapping_add(keys)
                .wrapping_add(4);
            if x87_load32(first) != x87_load32(e.mem.u32(key)) {
                return;
            }
            index = index.wrapping_add(1);
        }
    }
    clear_float_data(e, t);
    e.mem.set_u32(t.wrapping_add(VALUE), first);
}

// Typed from 00a3c500
/// `NiFloatInterpolator::SetPoseValue` (Xbox PDB; `thiscall`, the value, `RET 4`): releases and
/// clears the float data when there is any, then stores the value (an x87 copy).
pub fn set_pose_value(e: &mut Engine, this: Ptr, value: f32) {
    let t = this.addr();
    clear_float_data(e, t);
    e.mem
        .set_u32(t.wrapping_add(VALUE), x87_quiet_bits(value.to_bits()));
}

// Typed from 00a3c540
/// `NiFloatInterpolator::GuaranteeTimeRange` (Xbox PDB; `thiscall`, (start, end), `RET 8`): with
/// float data, `NiFloatData::GuaranteeKeysAtStartAndEnd` on it with both times, each moved through
/// the x87 (a signalling NaN quieted).
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let data = e.mem.u32(this.addr().wrapping_add(FLOAT_DATA));
    if data == 0 {
        return;
    }
    e.call(
        FLOAT_DATA_GUARANTEE_KEYS,
        &args![
            data,
            x87_quiet_bits(start.to_bits()),
            x87_quiet_bits(end.to_bits())
        ],
    );
}

// Typed from 00a3c5e0
/// `NiFloatInterpolator::IsEqual` (Xbox PDB; `thiscall`, one word: the other object): `NiObject`'s
/// `IsEqual` (`00c85800`), equal values (`FUCOMPP`: a NaN is never equal), and either both without
/// float data or both with float data that the first's `IsEqual` (slot +0x5c) finds equal.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let t = this.addr();
    let o = other.addr();
    let value = x87_load32(e.mem.u32(t.wrapping_add(VALUE)));
    let other_value = x87_load32(e.mem.u32(o.wrapping_add(VALUE)));
    if other_value != value {
        return false;
    }
    let data = e.mem.u32(t.wrapping_add(FLOAT_DATA));
    let other_data = e.mem.u32(o.wrapping_add(FLOAT_DATA));
    if data != 0 {
        if other_data == 0 {
            return false;
        }
    } else if other_data != 0 {
        return false;
    }
    if data == 0 {
        return true;
    }
    let other_data = e.mem.u32(o.wrapping_add(FLOAT_DATA));
    e.vcall(data, SLOT_DATA_IS_EQUAL, &args![other_data]).bool()
}

// Typed from 00a3c640
/// `NiFloatInterpolator::GetSequenceInterpolator` (Xbox PDB; `thiscall`, (start, end), `RET 8`):
/// `NiInterpolator::GetSequenceInterpolator` (`00a57050`) makes the new interpolator; with float
/// data and a copy, `NiFloatData::GetSequenceData` for the times fills a stack pointer that starts
/// null, which `007fc2b0` assigns to the copy's float data; the copy's last index becomes 0 and the
/// stack pointer is released. Answers the copy. Both times are moved through the x87, start first.
pub fn get_sequence_interpolator(e: &mut Engine, this: Ptr, start: f32, end: f32) -> Ptr {
    let start = x87_quiet_bits(start.to_bits());
    let end = x87_quiet_bits(end.to_bits());
    let copy = e
        .call(
            INTERPOLATOR_GET_SEQUENCE_INTERPOLATOR,
            &args![this, start, end],
        )
        .u32();
    let data = e.mem.u32(this.addr().wrapping_add(FLOAT_DATA));
    if data == 0 || copy == 0 {
        return Ptr::new(copy);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        e.call(FLOAT_DATA_GET_SEQUENCE_DATA, &args![data, start, end, slot]);
        let sequence = e.mem.u32(slot.addr());
        e.call(SET_POINTER_AT_0X10, &args![copy, sequence]);
        let sequence = e.mem.u32(slot.addr());
        e.mem.set_u32(copy.wrapping_add(LAST_INDEX), 0);
        if sequence != 0 {
            release(e, sequence);
        }
    });
    Ptr::new(copy)
}

// Typed from 00a3c780
/// `NiFloatInterpolator::CopyMembers` (unnamed in the engine map; `thiscall`, two words: the
/// destination, the cloning process): the `NiKeyBasedInterpolator` member copy (`00aa0ab0`), then
/// the value (an x87 copy), the float data (a `NiPointer` assignment) and the last index.
pub fn copy_members(e: &mut Engine, this: Ptr, destination: Ptr, cloning: u32) {
    e.call(KEY_BASED_COPY_MEMBERS, &args![this, destination, cloning]);
    let t = this.addr();
    let d = destination.addr();
    let value = e.mem.u32(t.wrapping_add(VALUE));
    e.mem.set_u32(d.wrapping_add(VALUE), x87_quiet_bits(value));
    let data = e.mem.u32(t.wrapping_add(FLOAT_DATA));
    set_data(e, d, data);
    let index = e.mem.u32(t.wrapping_add(LAST_INDEX));
    e.mem.set_u32(d.wrapping_add(LAST_INDEX), index);
}

// Typed from 00a3c800
/// `NiFloatInterpolator::LoadBinary` (Xbox PDB; `thiscall`, one word: the stream): the base
/// `LoadBinary`, the value (4 bytes through the stream's input file: its read function at +8,
/// `cdecl (file, buffer, 4, &component size, 1)` with the component size set to 4; the result added
/// to the file's +4), then the float data resolved from its link id (`NiStream::ResolveLinkID`, a
/// `NiPointer` assignment).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00aa_0ac0,
        super::forwarding::ni_key_based_interpolator_load_binary(e, this, stream)
    );
    let t = this.addr();
    let s = stream.addr();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), s);
        stream_read(e, s, t.wrapping_add(VALUE), 4, 4, slot.addr());
    });
    let data = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
    set_data(e, t, data);
}

// Typed from 00a3c880
/// `NiFloatInterpolator::SaveBinary` (Xbox PDB; `thiscall`, one word: the stream): the base
/// `SaveBinary` (`00a95ca0`), the value (4 bytes through the stream's output file: its write
/// function at +0xc, `cdecl (file, source, 4, &component size, 1)` with the component size set to
/// 4; the result added to the file's +4), then the stream's `SaveLinkID` (slot +0x30) of the float
/// data.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a9_5ca0,
        super::forwarding::bs_grab_ik_note_link_object(e, this, stream)
    );
    let t = this.addr();
    let s = stream.addr();
    e.with_stack(4, |e, slot| {
        let output = e.mem.u32(s.wrapping_add(STREAM_OUTPUT));
        let write = e.mem.u32(output.wrapping_add(BINARY_STREAM_WRITE));
        e.mem.set_u32(slot.addr(), 4);
        let bytes = e
            .call(
                write,
                &args![output, t.wrapping_add(VALUE), 4u32, slot, 1u32],
            )
            .u32();
        let position = e.mem.u32(output.wrapping_add(BINARY_STREAM_POSITION));
        e.mem.set_u32(
            output.wrapping_add(BINARY_STREAM_POSITION),
            position.wrapping_add(bytes),
        );
    });
    let data = e.mem.u32(t.wrapping_add(FLOAT_DATA));
    e.vcall(s, SLOT_SAVE_LINK_ID, &args![data]);
}

// Typed from 00a3c8d0
/// `NiFloatInterpolator::CreateClone` (Xbox PDB; `thiscall`, one word: the cloning process):
/// allocates 0x18 bytes; when that succeeds runs the `NiKeyBasedInterpolator` constructor, stores
/// the vtable, the "no value" float (an x87 copy), no float data and last index 0. Then the member
/// copy into it, and answers it. When the allocation fails the member copy still runs, into address
/// 0, and 0 is answered.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        copy_members(e, this, Ptr::new(0), cloning);
        return Ptr::new(0);
    }
    e.call(KEY_BASED_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE);
    let invalid = e.mem.u32(INVALID_FLOAT);
    e.mem
        .set_u32(object.wrapping_add(VALUE), x87_quiet_bits(invalid));
    e.mem.set_u32(object.wrapping_add(FLOAT_DATA), 0);
    e.mem.set_u32(object.wrapping_add(LAST_INDEX), 0);
    copy_members(e, this, Ptr::new(object), cloning);
    Ptr::new(object)
}

// Typed from 00a3c940
/// `NiFloatInterpolator::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings array): the
/// `NiKeyBasedInterpolator` strings, then the class name (the first word of the `NiRTTI` record),
/// the value (`"m_fFloatValue"`, an x87 copy) and the float data pointer (`"m_spFloatData"`), each
/// appended through a stack slot.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let t = this.addr();
    let s = strings.addr();
    let class_name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, s, text);
    let value = x87_quiet_bits(e.mem.u32(t.wrapping_add(VALUE)));
    let text = e
        .call(NI_GET_VIEWER_STRING_FLOAT, &args![NAME_FLOAT_VALUE, value])
        .u32();
    push_viewer_string(e, s, text);
    let data = e.mem.u32(t.wrapping_add(FLOAT_DATA));
    let text = e
        .call(NI_GET_VIEWER_STRING_POINTER, &args![NAME_FLOAT_DATA, data])
        .u32();
    push_viewer_string(e, s, text);
}
