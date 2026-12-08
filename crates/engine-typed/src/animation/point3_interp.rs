//! The point3 interpolator (`NiPoint3Interpolator`, an Xbox PDB NiAnimation source unit) after [`super::colors`]'s `Update`: the key getters, the pose value, the time range,
//! the binary and viewer-string methods, the constructors, the collapse, the sequence interpolator,
//! the member copy, the factory, equality, the destructor and the clone. No float arithmetic of its
//! own: the point is copied as words, its lanes are compared as the x87 loads them, and the two times
//! are only moved through the x87 (a signalling NaN quieted). Runs on both threads.
//!
//! Fields as the code reads them (Xbox PDB): the point value (+0xc, three floats), the data
//! (+0x18, `NiPosData`: count +8, keys +0xc, key type +0x10, key size +0x14) and the last key
//! index (+0x1c); the object is 0x20 bytes. The data is reference counted
//! (count at +4): assigning it releases the old object and keeps the new one, through the
//! interlocked operations.

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, Engine};

/// The class's vtable and object size.
const VTABLE: u32 = 0x0109_881c;
const OBJECT_SIZE: u32 = 0x20;
/// The class's `NiRTTI` record (`011f3f70`) and the member names `"m_kPoint3Value"` and
/// `"m_spPoint3Data"`.
const RTTI: u32 = 0x011f_3f70;
const NAME_POINT3_VALUE: u32 = 0x0109_8924;
const NAME_POINT3_DATA: u32 = 0x0109_8914;
/// The "no value" point (`011a9424`, three floats).
const NO_POINT: u32 = 0x011a_9424;
/// `NiPoint3Interpolator`'s fields: point value, data, last index.
const VALUE: u32 = 0xc;
const DATA: u32 = 0x18;
const LAST_INDEX: u32 = 0x1c;
/// `NiPosData`'s fields: key count, keys, key type, key size.
const KEY_COUNT: u32 = 8;
const KEYS: u32 = 0xc;
const KEY_TYPE: u32 = 0x10;
const KEY_SIZE: u32 = 0x14;
/// Vtable slots: an object's delete (4), the data's register streamables (+0x54) and equality
/// (+0x5c), the stream's save link id (+0x30).
const DELETE_SLOT: u32 = 4;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_DATA_IS_EQUAL: u32 = 0x5c;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
/// `InterlockedIncrement` and `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiKeyBasedInterpolator`'s constructor and destructor (`00a3ca10`, `00a3ca30`).
const KEY_BASED_CONSTRUCT: u32 = 0x00a3_ca10;
const KEY_BASED_DESTRUCT: u32 = 0x00a3_ca30;
/// The base `LoadBinary` (`00aa0ac0`), `CopyMembers` (`00aa0ab0`), `RegisterStreamables`
/// (`00aa0ad0`), `SaveBinary` (`00a95ca0`) and `GetViewerStrings` (`00a3cbf0`).
const BASE_LOAD_BINARY: u32 = 0x00aa_0ac0;
const BASE_COPY_MEMBERS: u32 = 0x00aa_0ab0;
const BASE_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
const BASE_SAVE_BINARY: u32 = 0x00a9_5ca0;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a3_cbf0;
/// `NiPoint3`'s binary methods (`00a59be0`, `00a69780`).
const POINT_LOAD_BINARY: u32 = 0x00a5_9be0;
const POINT_SAVE_BINARY: u32 = 0x00a6_9780;
/// `NiStream::ResolveLinkID` (`00a64620`).
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
/// `NiPosData::GuaranteeKeysAtStartAndEnd` (`00a48f70`) and `GetSequenceData` (`00a49140`).
const POS_DATA_GUARANTEE_KEYS: u32 = 0x00a4_8f70;
const POS_DATA_GET_SEQUENCE_DATA: u32 = 0x00a4_9140;
/// `NiObject::IsEqual` (`00c85800`) and `NiInterpolator::GetSequenceInterpolator` (`00a57050`).
const OBJECT_IS_EQUAL: u32 = 0x00c8_5800;
const BASE_GET_SEQUENCE_INTERPOLATOR: u32 = 0x00a5_7050;
/// `00439090` (`thiscall` on a point, the other's address): nonzero when the two differ.
const POINT_DIFFERS: u32 = 0x0043_9090;
/// `NiGetViewerString` (`00a7d330`), its pointer overload (`00a7d5a0`), `NiPoint3`'s
/// (`00a59af0`) and the viewer-string array's grow (`0096ad30`) and store (`0096ae90`).
const VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const POINT_VIEWER_STRING: u32 = 0x00a5_9af0;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// Releases a reference to `object` (non-null): the count at +4 one less, and at zero its vtable's
/// delete slot (4).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, DELETE_SLOT, &args![]);
    }
}

/// `m_spPoint3Data = data` as the `NiPointer` assignment does: when it changes, the old object is
/// released and the new one gains a reference.
fn set_data(e: &mut Engine, this: u32, data: u32) {
    let old = e.mem.u32(this.wrapping_add(DATA));
    if old == data {
        return;
    }
    if old != 0 {
        release(e, old);
    }
    e.mem.set_u32(this.wrapping_add(DATA), data);
    if data != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![data.wrapping_add(4)]);
    }
}

/// Copies the three words of a point.
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for lane in 0..3u32 {
        let word = e.mem.u32(from.wrapping_add(4 * lane));
        e.mem.set_u32(to.wrapping_add(4 * lane), word);
    }
}

/// Whether the point at `point` is the "no value" point, lane by lane as the x87 loads them (a NaN
/// never equals).
fn is_no_point(e: &Engine, point: u32) -> bool {
    (0..3u32).all(|lane| {
        x87_load32(e.mem.u32(point.wrapping_add(4 * lane)))
            == x87_load32(e.mem.u32(NO_POINT.wrapping_add(4 * lane)))
    })
}

/// The members a new interpolator gets after the base constructor: the class vtable, the "no
/// value" point, no data and index 0.
fn init_members(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, VTABLE);
    copy_point(e, this.wrapping_add(VALUE), NO_POINT);
    e.mem.set_u32(this.wrapping_add(DATA), 0);
    e.mem.set_u32(this.wrapping_add(LAST_INDEX), 0);
}

/// The data's word at `offset` (count, keys, type or size), 0 without data.
fn data_word(e: &Engine, this: Ptr, offset: u32) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        return 0;
    }
    e.mem.u32(data.wrapping_add(offset))
}

// Typed from 00a49410
/// `NiPoint3Interpolator::GetKeyCount` (Xbox PDB; `thiscall`, one word, the channel, not read): the
/// data's key count (+8), 0 without data.
pub fn get_key_count(e: &mut Engine, this: Ptr, _channel: u32) -> u32 {
    data_word(e, this, KEY_COUNT)
}

// Typed from 00a49420
/// `NiPoint3Interpolator::GetKeyType` (Xbox PDB; `thiscall`, one word, the channel, not read): the
/// data's key type (+0x10), 0 without data.
pub fn get_key_type(e: &mut Engine, this: Ptr, _channel: u32) -> u32 {
    data_word(e, this, KEY_TYPE)
}

// Typed from 00a49430
/// `NiPoint3Interpolator::GetKeyArray` (Xbox PDB; `thiscall`, one word, the channel, not read): the
/// data's keys (+0xc), 0 without data.
pub fn get_key_array(e: &mut Engine, this: Ptr, _channel: u32) -> u32 {
    data_word(e, this, KEYS)
}

// Typed from 00a49440
/// `NiPoint3Interpolator::GetKeyStride` (Xbox PDB; `thiscall`, one word, the channel, not read; the
/// answer is the low byte): the data's key size byte (+0x14), 0 without data.
pub fn get_key_stride(e: &mut Engine, this: Ptr, _channel: u32) -> u8 {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        return 0;
    }
    e.mem.u8(data.wrapping_add(KEY_SIZE))
}

// Typed from 00a49460
/// `NiPoint3Interpolator::GetChannelPosed` (Xbox PDB; `thiscall`, one word, the channel, not read):
/// false with data; otherwise true unless the point value is the "no value" point (each lane
/// loaded through the x87, so a NaN never equals).
pub fn get_channel_posed(e: &mut Engine, this: Ptr, _channel: u32) -> bool {
    if e.mem.u32(this.addr().wrapping_add(DATA)) != 0 {
        return false;
    }
    !is_no_point(e, this.addr().wrapping_add(VALUE))
}

// Typed from 00a494b0
/// `NiPoint3Interpolator::SetPoseValue` (Xbox PDB; `thiscall`, the point by value, `RET 0xC`): the
/// data released and cleared when there is any, then the three words stored as the value.
pub fn set_pose_value(e: &mut Engine, this: Ptr, x: u32, y: u32, z: u32) {
    let t = this.addr();
    let data = e.mem.u32(t.wrapping_add(DATA));
    if data != 0 {
        release(e, data);
        e.mem.set_u32(t.wrapping_add(DATA), 0);
    }
    e.mem.set_u32(t.wrapping_add(VALUE), x);
    e.mem.set_u32(t.wrapping_add(VALUE + 4), y);
    e.mem.set_u32(t.wrapping_add(VALUE + 8), z);
}

// Typed from 00a49500
/// `NiPoint3Interpolator::GuaranteeTimeRange` (Xbox PDB; `thiscall`, (start, end), `RET 8`): with
/// data, `NiPosData::GuaranteeKeysAtStartAndEnd` on it with the two times, each moved through the
/// x87 (a signalling NaN quieted).
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        return;
    }
    e.call(
        POS_DATA_GUARANTEE_KEYS,
        &args![
            data,
            x87_quiet_bits(start.to_bits()),
            x87_quiet_bits(end.to_bits())
        ],
    );
}

// Typed from 00a49530
/// `NiPoint3Interpolator::LoadBinary` (Xbox PDB; `thiscall`, one word: the stream): the base
/// `LoadBinary`, the point value (`00a59be0`), then the data from the stream's next link
/// (`NiStream::ResolveLinkID`), assigned as a `NiPointer`.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let t = this.addr();
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    e.call(POINT_LOAD_BINARY, &args![t.wrapping_add(VALUE), stream]);
    let data = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
    set_data(e, t, data);
}

// Typed from 00a49590
/// `NiPoint3Interpolator::RegisterStreamables` (Xbox PDB; `thiscall`, one word: the stream): false
/// when the base registration answers false; otherwise the data registers itself (vtable +0x54)
/// when there is any, and the answer is true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(BASE_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data != 0 {
        e.vcall(data, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a495c0
/// `NiPoint3Interpolator::SaveBinary` (Xbox PDB; `thiscall`, one word: the stream): the base
/// `SaveBinary` (`00a95ca0`), the point value (`00a69780`), then the stream's link id (slot +0x30)
/// of the data.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let t = this.addr();
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    e.call(POINT_SAVE_BINARY, &args![t.wrapping_add(VALUE), stream]);
    let data = e.mem.u32(t.wrapping_add(DATA));
    e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![data]);
}

// Typed from 00a495f0
/// The `NiPoint3Interpolator(NiPosData*)` constructor (unnamed in the engine map; `thiscall`, one
/// word: the data): `NiKeyBasedInterpolator`'s constructor, the vtable, the "no value" point, the
/// data stored and counted, index 0. Answers `this`.
pub fn construct_with_data(e: &mut Engine, this: Ptr, data: u32) -> Ptr {
    let t = this.addr();
    e.call(KEY_BASED_CONSTRUCT, &args![this]);
    e.mem.set_u32(t, VTABLE);
    copy_point(e, t.wrapping_add(VALUE), NO_POINT);
    e.mem.set_u32(t.wrapping_add(DATA), data);
    if data != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![data.wrapping_add(4)]);
    }
    e.mem.set_u32(t.wrapping_add(LAST_INDEX), 0);
    this
}

// Typed from 00a49650
/// `NiPoint3Interpolator::NiPoint3Interpolator` (Xbox PDB; `thiscall`, the point by value, `RET
/// 0xC`): `NiKeyBasedInterpolator`'s constructor, the three words as the value, the vtable, no data,
/// index 0. Answers `this`.
pub fn construct_with_value(e: &mut Engine, this: Ptr, x: u32, y: u32, z: u32) -> Ptr {
    let t = this.addr();
    e.call(KEY_BASED_CONSTRUCT, &args![this]);
    e.mem.set_u32(t.wrapping_add(VALUE), x);
    e.mem.set_u32(t.wrapping_add(VALUE + 4), y);
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u32(t.wrapping_add(VALUE + 8), z);
    e.mem.set_u32(t.wrapping_add(DATA), 0);
    e.mem.set_u32(t.wrapping_add(LAST_INDEX), 0);
    this
}

// Typed from 00a49690
/// `NiPoint3Interpolator::Collapse` (Xbox PDB; `thiscall`, no words): with data, no keys releases
/// the data and sets the "no value" point; one key, or several of key type 1 or 5 whose points all
/// equal the first key's (`00439090` says none differs, the keys the data's key size apart),
/// releases the data and keeps the first point. Several keys of another type, or a differing
/// point, leave everything as it is.
pub fn collapse(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let data = e.mem.u32(t.wrapping_add(DATA));
    if data == 0 {
        return;
    }
    let size = u32::from(e.mem.u8(data.wrapping_add(KEY_SIZE)));
    let key_type = e.mem.u32(data.wrapping_add(KEY_TYPE));
    let count = e.mem.u32(data.wrapping_add(KEY_COUNT));
    let keys = e.mem.u32(data.wrapping_add(KEYS));
    if count == 0 {
        release(e, data);
        e.mem.set_u32(t.wrapping_add(DATA), 0);
        copy_point(e, t.wrapping_add(VALUE), NO_POINT);
        return;
    }
    e.with_stack(0xc, |e, first| {
        let first = first.addr();
        copy_point(e, first, keys.wrapping_add(4));
        if count != 1 {
            if key_type != 1 && key_type != 5 {
                return;
            }
            let mut index = 1u32;
            while index < count {
                let key = size.wrapping_mul(index).wrapping_add(keys).wrapping_add(4);
                if e.call(POINT_DIFFERS, &args![key, first]).bool() {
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
        copy_point(e, t.wrapping_add(VALUE), first);
    });
}

// Typed from 00a497b0
/// `NiPoint3Interpolator::GetSequenceInterpolator` (Xbox PDB; `thiscall`, (start, end), `RET 8`):
/// `NiInterpolator::GetSequenceInterpolator` makes the new interpolator; with data,
/// `NiPosData::GetSequenceData` for the times goes into a stack `NiPointer` that starts null, is
/// assigned (counted) to the new interpolator's data, whose last index is cleared, and is then
/// released. Answers the new interpolator. Both times are moved through the x87, start first.
pub fn get_sequence_interpolator(e: &mut Engine, this: Ptr, start: f32, end: f32) -> Ptr {
    let start = x87_quiet_bits(start.to_bits());
    let end = x87_quiet_bits(end.to_bits());
    let sequence = e
        .call(BASE_GET_SEQUENCE_INTERPOLATOR, &args![this, start, end])
        .u32();
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        return Ptr::new(sequence);
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        e.call(POS_DATA_GET_SEQUENCE_DATA, &args![data, start, end, local]);
        let copy = e.mem.u32(local.addr());
        set_data(e, sequence, copy);
        e.mem.set_u32(sequence.wrapping_add(LAST_INDEX), 0);
        let copy = e.mem.u32(local.addr());
        if copy != 0 {
            release(e, copy);
        }
    });
    Ptr::new(sequence)
}

// Typed from 00a499a0
/// `NiPoint3Interpolator::CopyMembers` (unnamed in the engine map; `thiscall`, two words: the
/// clone, the cloning process): the base `CopyMembers`, then the point, the data (as a `NiPointer`
/// assignment) and the last index into `clone`.
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    let (t, c) = (this.addr(), clone.addr());
    e.call(BASE_COPY_MEMBERS, &args![this, clone, cloning]);
    copy_point(e, c.wrapping_add(VALUE), t.wrapping_add(VALUE));
    let data = e.mem.u32(t.wrapping_add(DATA));
    set_data(e, c, data);
    let index = e.mem.u32(t.wrapping_add(LAST_INDEX));
    e.mem.set_u32(c.wrapping_add(LAST_INDEX), index);
}

// Typed from 00a49a30
/// The class's create function (no function in the engine map; read from the bytes): a 0x20-byte
/// block from the allocator (`00aa13e0`), `NiKeyBasedInterpolator`'s constructor, then the members
/// (vtable, the "no value" point, no data, index 0); null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    let this = Ptr::new(block);
    e.call(KEY_BASED_CONSTRUCT, &args![this]);
    init_members(e, block);
    this
}

// Typed from 00a49a80
/// `NiPoint3Interpolator::IsEqual` (Xbox PDB; `thiscall`, one word: the other object): the base
/// `IsEqual` (`00c85800`), the values not differing (`00439090`), and the data in both or neither,
/// with both equal by the data's own `IsEqual` (slot +0x5c).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    if e.call(
        POINT_DIFFERS,
        &args![
            this.addr().wrapping_add(VALUE),
            other.addr().wrapping_add(VALUE)
        ],
    )
    .bool()
    {
        return false;
    }
    let own = e.mem.u32(this.addr().wrapping_add(DATA));
    let theirs = e.mem.u32(other.addr().wrapping_add(DATA));
    if (own == 0) != (theirs == 0) {
        return false;
    }
    if own == 0 {
        return true;
    }
    e.vcall(own, SLOT_DATA_IS_EQUAL, &args![theirs]).bool()
}

// Typed from 00a49ae0
/// `NiPoint3Interpolator::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, one word: the
/// flags): releases the data, runs the base destructor (`00a3ca30`) and, with bit 0 of the flags,
/// frees the 0x20-byte block (`00aa1460`). Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let t = this.addr();
    let data = e.mem.u32(t.wrapping_add(DATA));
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

// Typed from 00a49b30
/// `NiPoint3Interpolator::CreateClone` (Xbox PDB; `thiscall`, one word: the cloning process): a
/// new interpolator set up as [`create`] does (null when the allocation fails), with this one's
/// members copied in by [`copy_members`] (also called, on null, when the allocation fails).
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block != 0 {
        e.call(KEY_BASED_CONSTRUCT, &args![block]);
        init_members(e, block);
    }
    copy_members(e, this, Ptr::new(block), cloning);
    Ptr::new(block)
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

// Typed from 00a49bb0
/// `NiPoint3Interpolator::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings array):
/// the base's strings (`00a3cbf0`), then the class name (the first word of the `NiRTTI` record),
/// the value's string (`"m_kPoint3Value"`) and the data pointer's (`"m_spPoint3Data"`), each
/// appended through one stack slot.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.mem.u32(RTTI);
        let text = e.call(VIEWER_STRING, &args![class_name]).u32();
        push_viewer_string(e, strings.addr(), slot, text);
        let text = e
            .call(
                POINT_VIEWER_STRING,
                &args![this.addr().wrapping_add(VALUE), NAME_POINT3_VALUE],
            )
            .u32();
        push_viewer_string(e, strings.addr(), slot, text);
        let data = e.mem.u32(this.addr().wrapping_add(DATA));
        let text = e
            .call(VIEWER_STRING_POINTER, &args![NAME_POINT3_DATA, data])
            .u32();
        push_viewer_string(e, strings.addr(), slot, text);
    });
}
