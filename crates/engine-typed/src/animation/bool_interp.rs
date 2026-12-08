//! The bool interpolator (the Xbox PDB's `NiBoolInterpolator` source unit): a bool from bool keys,
//! its key getters, its collapse, pose and sequence methods, its constructors, factory, clone and
//! destructor, and its binary and viewer-string methods.
//!
//! Fields as the code reads them (Xbox PDB): `NiInterpolator`'s last time (+8), the value byte
//! (+0xc), the data (+0x10, `NiBoolData`: count +8, keys +0xc, key type +0x10, key size +0x14) and the
//! last key index (+0x14); the object is 0x18 bytes. The data is reference counted (count at +4):
//! assigning it releases the old object and keeps the new one, through the interlocked operations.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

/// `NiBoolInterpolator`'s vtable and size.
const VTABLE: u32 = 0x0109_a0b4;
const OBJECT_SIZE: u32 = 0x18;
/// The class's fields.
const VALUE: u32 = 0xc;
const DATA: u32 = 0x10;
const LAST_INDEX: u32 = 0x14;
/// The byte that marks an unset bool (`0109a914`): read where it is.
const INVALID_BOOL: u32 = 0x0109_a914;
/// `NiBoolInterpolator::ms_RTTI` and the names `"m_bBoolValue"` and `"m_spBoolData"`.
const RTTI: u32 = 0x011f_404c;
const NAME_BOOL_VALUE: u32 = 0x0109_a1bc;
const NAME_BOOL_DATA: u32 = 0x0109_a1ac;
/// `NiKeyBasedInterpolator`'s constructor and destructor (`00a3ca10`, `00a3ca30`).
const KEY_BASED_INTERPOLATOR_CONSTRUCTOR: u32 = 0x00a3_ca10;
const KEY_BASED_INTERPOLATOR_DESTRUCTOR: u32 = 0x00a3_ca30;
/// `InterlockedIncrement` and `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiKeyBasedInterpolator::LoadBinary` (`00aa0ac0`), the base `CopyMembers` (`00aa0ab0`), the base
/// `SaveBinary` (`00a95ca0`), `RegisterStreamables` (`00aa0ad0`) and `GetViewerStrings` (`00a3cbf0`).
const BASE_LOAD_BINARY: u32 = 0x00aa_0ac0;
const BASE_COPY_MEMBERS: u32 = 0x00aa_0ab0;
const BASE_SAVE_BINARY: u32 = 0x00a9_5ca0;
const BASE_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a3_cbf0;
/// `NiObject::IsEqual` (`00c85800`) and `NiInterpolator::GetSequenceInterpolator` (`00a57050`).
const OBJECT_IS_EQUAL: u32 = 0x00c8_5800;
const BASE_GET_SEQUENCE_INTERPOLATOR: u32 = 0x00a5_7050;
/// `NiStream::ResolveLinkID` (`00a64620`).
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
/// `NiBoolData::GuaranteeKeysAtStartAndEnd` (`00a537a0`) and `GetSequenceData` (`00a53910`).
const BOOL_DATA_GUARANTEE_KEYS: u32 = 0x00a5_37a0;
const BOOL_DATA_GET_SEQUENCE_DATA: u32 = 0x00a5_3910;
/// `NiGetViewerString` (`00a7d330`) and its `bool` (`00a7d410`) and pointer (`00a7d5a0`)
/// overloads; the viewer-string array's grow (`0096ad30`) and store (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d410;
const NI_GET_VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The vtable slot that deletes a released object, and the data's `IsEqual` and
/// `RegisterStreamables` slots.
const DELETE_SLOT: u32 = 4;
const SLOT_DATA_IS_EQUAL: u32 = 0x5c;
const SLOT_DATA_REGISTER_STREAMABLES: u32 = 0x54;

/// Releases a reference-counted object: one off the count at +4, and at zero its vtable's delete
/// slot (4) runs.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, DELETE_SLOT, &args![]);
    }
}

/// `m_spBoolData = data` as the `NiPointer` assignment does: when it changes, the old object is
/// released and the new one gains a reference.
fn set_bool_data(e: &mut Engine, this: u32, data: u32) {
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

/// The unset bool byte.
fn invalid(e: &Engine) -> u8 {
    e.mem.u8(INVALID_BOOL)
}

// Typed from 00a3c3c0
/// `NiBoolInterpolator::GetKeyType` (Xbox PDB; `thiscall`, one word, the channel, not read): the
/// data's key type (+0x10), 0 without data.
pub fn get_key_type(e: &mut Engine, this: Ptr, _channel: u32) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        return 0;
    }
    e.mem.u32(data.wrapping_add(0x10))
}

// Typed from 00a3c3d0
/// `NiBoolInterpolator::GetKeyStride` (Xbox PDB; `thiscall`, one word, the channel, not read): the
/// data's key size byte (+0x14), 0 without data.
pub fn get_key_stride(e: &mut Engine, this: Ptr, _channel: u32) -> u8 {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        return 0;
    }
    e.mem.u8(data.wrapping_add(0x14))
}

// Typed from 00a3c5b0
/// `NiBoolInterpolator::RegisterStreamables` (Xbox PDB; `thiscall`, one word: the stream): false
/// when the base registration answers false; otherwise the data registers itself (vtable +0x54)
/// and the answer is true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(BASE_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data != 0 {
        e.vcall(data, SLOT_DATA_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a53070
/// `NiBoolInterpolator::GetKeyContent` (Xbox PDB; `thiscall`, one word, the channel, not read):
/// always 5, the key content the exe returns for bool keys.
pub fn get_key_content(_e: &mut Engine, _this: Ptr, _channel: u32) -> u32 {
    5
}

// Typed from 00a53080
/// `NiBoolInterpolator::GetKeyCount` (Xbox PDB; `thiscall`, one word, the channel, not read): the
/// data's key count (+8), 0 without data.
pub fn get_key_count(e: &mut Engine, this: Ptr, _channel: u32) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        return 0;
    }
    e.mem.u32(data.wrapping_add(8))
}

// Typed from 00a53090
/// `NiBoolInterpolator::GetKeyArray` (Xbox PDB; `thiscall`, one word, the channel, not read): the
/// data's keys (+0xc), null without data.
pub fn get_key_array(e: &mut Engine, this: Ptr, _channel: u32) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        return 0;
    }
    e.mem.u32(data.wrapping_add(0xc))
}

// Typed from 00a530c0
/// `NiBoolInterpolator::Collapse` (Xbox PDB; `thiscall`, no words): with data, no keys drops the
/// data and sets the unset value; one key, or several of key type 1 or 5 that all hold the first
/// key's value (the byte at +4 of each key, the keys the data's key size apart), drops the data and
/// keeps that value. Several keys of another type, or differing values, leave everything as it is.
pub fn collapse(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let data = e.mem.u32(t.wrapping_add(DATA));
    if data == 0 {
        return;
    }
    let key_type = e.mem.u32(data.wrapping_add(0x10));
    let key_size = e.mem.u8(data.wrapping_add(0x14));
    let count = e.mem.u32(data.wrapping_add(8));
    let keys = e.mem.u32(data.wrapping_add(0xc));
    if count == 0 {
        release(e, data);
        e.mem.set_u32(t.wrapping_add(DATA), 0);
        let unset = invalid(e);
        e.mem.set_u8(t.wrapping_add(VALUE), unset);
        return;
    }
    let first = e.mem.u8(keys.wrapping_add(4));
    if count != 1 {
        if key_type != 1 && key_type != 5 {
            return;
        }
        let mut index = 1u32;
        while index < count {
            let offset = u32::from(key_size).wrapping_mul(index);
            let same = e.mem.u8(keys.wrapping_add(offset).wrapping_add(4)) == first;
            index += 1;
            if !same {
                return;
            }
        }
    }
    let data = e.mem.u32(t.wrapping_add(DATA));
    if data != 0 {
        release(e, data);
        e.mem.set_u32(t.wrapping_add(DATA), 0);
    }
    e.mem.set_u8(t.wrapping_add(VALUE), first);
}

// Typed from 00a531a0
/// `NiBoolInterpolator::SetPoseValue` (Xbox PDB; `thiscall`, one word: the value): releases and
/// clears the data when there is any, then stores the value byte.
pub fn set_pose_value(e: &mut Engine, this: Ptr, value: u8) {
    let t = this.addr();
    let data = e.mem.u32(t.wrapping_add(DATA));
    if data != 0 {
        release(e, data);
        e.mem.set_u32(t.wrapping_add(DATA), 0);
    }
    e.mem.set_u8(t.wrapping_add(VALUE), value);
}

// Typed from 00a531f0
/// `NiBoolInterpolator::GuaranteeTimeRange` (Xbox PDB; `thiscall`, two words: start, end): with
/// data, its `GuaranteeKeysAtStartAndEnd` (`00a537a0`) on both times, moved through the x87 (end
/// first, then start).
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        return;
    }
    let end = x87_quiet_bits(end.to_bits());
    let start = x87_quiet_bits(start.to_bits());
    e.call(BOOL_DATA_GUARANTEE_KEYS, &args![data, start, end]);
}

// Typed from 00a53220
/// `NiBoolInterpolator::IsEqual` (Xbox PDB; `thiscall`, one word: the other object): `NiObject::
/// IsEqual`, the same value byte, and either both without data or both with data that the data's
/// own `IsEqual` (vtable +0x5c) finds equal.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let t = this.addr();
    let o = other.addr();
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    if e.mem.u8(t.wrapping_add(VALUE)) != e.mem.u8(o.wrapping_add(VALUE)) {
        return false;
    }
    let data = e.mem.u32(t.wrapping_add(DATA));
    let other_data = e.mem.u32(o.wrapping_add(DATA));
    if data != 0 {
        if other_data == 0 {
            return false;
        }
    } else {
        return other_data == 0;
    }
    e.vcall(data, SLOT_DATA_IS_EQUAL, &args![other_data]).bool()
}

// Typed from 00a53280
/// `NiBoolInterpolator::NiBoolInterpolator(NiBoolData*)` (Xbox PDB; `thiscall`, one word): the
/// base constructor, the vtable, the unset value, the data (a reference added) and index 0.
/// Answers `this`.
pub fn construct_with_data(e: &mut Engine, this: Ptr, data: u32) -> Ptr {
    let t = this.addr();
    e.call(KEY_BASED_INTERPOLATOR_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(t, VTABLE);
    let unset = invalid(e);
    e.mem.set_u8(t.wrapping_add(VALUE), unset);
    e.mem.set_u32(t.wrapping_add(DATA), data);
    if data != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![data.wrapping_add(4)]);
    }
    e.mem.set_u32(t.wrapping_add(LAST_INDEX), 0);
    this
}

// Typed from 00a532d0
/// `NiBoolInterpolator::NiBoolInterpolator(bool)` (Xbox PDB; `thiscall`, one word): the base
/// constructor, the value, the vtable, no data and index 0. Answers `this`.
pub fn construct_with_value(e: &mut Engine, this: Ptr, value: u8) -> Ptr {
    let t = this.addr();
    e.call(KEY_BASED_INTERPOLATOR_CONSTRUCTOR, &args![this]);
    e.mem.set_u8(t.wrapping_add(VALUE), value);
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u32(t.wrapping_add(DATA), 0);
    e.mem.set_u32(t.wrapping_add(LAST_INDEX), 0);
    this
}

// Typed from 00a53300
/// `NiBoolInterpolator::GetSequenceInterpolator` (Xbox PDB; `thiscall`, two words: start, end):
/// the base's new interpolator (`00a57050`); with data, the data's sequence data for the range
/// (`NiBoolData::GetSequenceData`, `00a53910`, into a stack `NiPointer` that starts null) becomes
/// the new interpolator's data (a `NiPointer` assignment), its last index 0, and the stack pointer
/// is released. Answers the new interpolator. Both times are moved through the x87, start first.
pub fn get_sequence_interpolator(e: &mut Engine, this: Ptr, start: f32, end: f32) -> Ptr {
    let start_bits = x87_quiet_bits(start.to_bits());
    let end_bits = x87_quiet_bits(end.to_bits());
    let sequence = e
        .call(
            BASE_GET_SEQUENCE_INTERPOLATOR,
            &args![this, start_bits, end_bits],
        )
        .ptr::<()>();
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    if data == 0 {
        return sequence;
    }
    let new_data = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        e.call(
            BOOL_DATA_GET_SEQUENCE_DATA,
            &args![data, start_bits, end_bits, slot],
        );
        e.mem.u32(slot.addr())
    });
    set_bool_data(e, sequence.addr(), new_data);
    e.mem.set_u32(sequence.addr().wrapping_add(LAST_INDEX), 0);
    if new_data != 0 {
        release(e, new_data);
    }
    sequence
}

// Typed from 00a53480
/// `NiBoolInterpolator::CopyMembers` (Xbox PDB; `thiscall`, two words: dest, cloning): the base
/// `CopyMembers`, then the value, the data (as a `NiPointer` assignment) and the last index into
/// `dest`.
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, cloning: u32) {
    let t = this.addr();
    let d = dest.addr();
    e.call(BASE_COPY_MEMBERS, &args![this, dest, cloning]);
    let value = e.mem.u8(t.wrapping_add(VALUE));
    e.mem.set_u8(d.wrapping_add(VALUE), value);
    let data = e.mem.u32(t.wrapping_add(DATA));
    set_bool_data(e, d, data);
    let index = e.mem.u32(t.wrapping_add(LAST_INDEX));
    e.mem.set_u32(d.wrapping_add(LAST_INDEX), index);
}

// Typed from 00a53500
/// The class's `CreateObject` (Xbox PDB; `cdecl`, no words): a 0x18-byte block from `NiNew`
/// (`00aa13e0`) set up as a `NiBoolInterpolator` (base constructor, vtable, the unset value, no
/// data, index 0), or null when the allocation fails.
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
    e.call(KEY_BASED_INTERPOLATOR_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(block, VTABLE);
    let unset = invalid(e);
    e.mem.set_u8(block.wrapping_add(VALUE), unset);
    e.mem.set_u32(block.wrapping_add(DATA), 0);
    e.mem.set_u32(block.wrapping_add(LAST_INDEX), 0);
    this
}

// Typed from 00a53540
/// `NiBoolInterpolator::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, one word: flags):
/// releases the data, runs the base destructor (`00a3ca30`) and with flag bit 0 frees the
/// 0x18-byte block (`00aa1460`). Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let t = this.addr();
    let data = e.mem.u32(t.wrapping_add(DATA));
    if data != 0 {
        release(e, data);
    }
    e.call(KEY_BASED_INTERPOLATOR_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a53590
/// `NiBoolInterpolator::CreateClone` (Xbox PDB; `thiscall`, one word: the cloning process): a new
/// interpolator set up as [`create`] does (null when the allocation fails), with this one's
/// members copied in by [`copy_members`] (also called, on null, when the allocation fails).
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    let clone = Ptr::new(block);
    if block != 0 {
        e.call(KEY_BASED_INTERPOLATOR_CONSTRUCTOR, &args![clone]);
        e.mem.set_u32(block, VTABLE);
        let unset = invalid(e);
        e.mem.set_u8(block.wrapping_add(VALUE), unset);
        e.mem.set_u32(block.wrapping_add(DATA), 0);
        e.mem.set_u32(block.wrapping_add(LAST_INDEX), 0);
    }
    copy_members(e, this, clone, cloning);
    clone
}

// Typed from 00a53600
/// `NiBoolInterpolator::LoadBinary` (Xbox PDB; `thiscall`, one word: the stream): the base
/// `LoadBinary`, one byte into the value through the stream's file (+0x24c: its read function at
/// +8, `cdecl (file, buffer, 1, &count, 1)` with the count word set to 1; the result added to the
/// file's +4), then the data from the stream's next link id (`NiStream::ResolveLinkID`, a
/// `NiPointer` assignment).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let t = this.addr();
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    let file = e.mem.u32(stream.addr().wrapping_add(0x24c));
    let read = e.mem.u32(file.wrapping_add(8));
    let got = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 1);
        e.call(read, &args![file, t.wrapping_add(VALUE), 1u32, count, 1u32])
            .u32()
    });
    let position = e.mem.u32(file.wrapping_add(4));
    e.mem
        .set_u32(file.wrapping_add(4), position.wrapping_add(got));
    let data = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
    set_bool_data(e, t, data);
}

// Typed from 00a53680
/// `NiBoolInterpolator::SaveBinary` (Xbox PDB; `thiscall`, one word: the stream): the base
/// `SaveBinary` (`00a95ca0`), the value byte through the stream's output file (+0x250: its write
/// function at +0xc, `cdecl (file, source, 1, &count, 1)` with the count word set to 1; the result
/// added to the file's +4), then the data's link id (the stream's vtable +0x30).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let t = this.addr();
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    let file = e.mem.u32(stream.addr().wrapping_add(0x250));
    let write = e.mem.u32(file.wrapping_add(0xc));
    let written = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 1);
        e.call(
            write,
            &args![file, t.wrapping_add(VALUE), 1u32, count, 1u32],
        )
        .u32()
    });
    let position = e.mem.u32(file.wrapping_add(4));
    e.mem
        .set_u32(file.wrapping_add(4), position.wrapping_add(written));
    let data = e.mem.u32(t.wrapping_add(DATA));
    e.vcall(stream.addr(), 0x30, &args![data]);
}

/// Appends `text` to a viewer-string array as the exe's inlined `Add` does: when the 16-bit size
/// (+0xa) has reached the capacity (+0x8) the array grows to the step (+0xe) plus the size, then
/// the string is stored at the old size (through a stack slot holding it).
fn push_viewer_string(e: &mut Engine, strings: Ptr, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step.wrapping_add(size)]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a536d0
/// `NiBoolInterpolator::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings array): the
/// base's strings (`00a3cbf0`), then the class name (the first word of the `NiRTTI` record),
/// `m_bBoolValue` and `m_spBoolData`, each appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let value = u32::from(e.mem.u8(this.addr().wrapping_add(VALUE)));
    let text = e
        .call(NI_GET_VIEWER_STRING_BOOL, &args![NAME_BOOL_VALUE, value])
        .u32();
    push_viewer_string(e, strings, text);
    let data = e.mem.u32(this.addr().wrapping_add(DATA));
    let text = e
        .call(NI_GET_VIEWER_STRING_POINTER, &args![NAME_BOOL_DATA, data])
        .u32();
    push_viewer_string(e, strings, text);
}
