//! `NiBoolData`: a key array of bools (the Xbox PDB's NiAnimation source unit), the data every
//! bool interpolator reads. This module has its key replacement, binary load and save, equality,
//! the range copy, the start-and-end guarantee and the viewer strings. The key arrays are
//! handled through the bool-key tables in the exe's data, indexed by the key type; the range
//! copy and the guarantee are [`super::animation_key`]'s.
//!
//! Fields as the code reads them (Xbox PDB): `NiObject`, then the key count (+8), the key array
//! (+0xc), the key type (+0x10) and the key size byte (+0x14).
//!
//! **Floats.** The animation runs on the AI threads as well as main: every float the exe moves
//! through the x87 stack is quieted as its `FLD`/`FSTP` does
//! ([`engine_core::x87::x87_quiet_bits`]). Nothing here does float arithmetic.

use super::{animation_key, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// Key count, key array, key type and key size byte.
const NUM_KEYS: u32 = 0x08;
const KEYS: u32 = 0x0c;
const KEY_TYPE: u32 = 0x10;
const KEY_SIZE: u32 = 0x14;

/// The bool-key tables, indexed by key type: the delete function, the key size, the loader and
/// the function run after a load.
const KEY_DELETE_TABLE: u32 = 0x011f_3918;
const KEY_SIZE_TABLE: u32 = 0x011f_3776;
const KEY_LOAD_TABLE: u32 = 0x011f_3e28;
const KEY_AFTER_LOAD_TABLE: u32 = 0x011f_37f8;

/// `NiObject::LoadBinary` (`00a5d610`) and `NiObject::IsEqual` (`00a5d470`),
/// `NiObject::CreateDeepCopy` (`00a5d510`), the base `SaveBinary` (`00a89af0`) and
/// `NiObject::GetViewerStrings` (`00a5d6e0`).
const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const NI_OBJECT_CREATE_DEEP_COPY: u32 = 0x00a5_d510;
const NI_OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;

/// The key content the exe passes for bool keys (`PUSH 5`).
const BOOL_KEY_CONTENT: u32 = 5;

/// `NiStream::m_uiNifFileVersion` (+0xd8) and `m_pkIstr` (+0x24c) / `m_pkOstr` (+0x250); the
/// stream's position (+4), read function (+8) and write function (+0xc).
const STREAM_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
const BINARY_STREAM_WRITE: u32 = 0xc;
/// The first file version whose bool data stores its key type (`CMP [stream+0xd8],
/// 0x0a010068`; older files use type 5).
const VERSION_WITH_KEY_TYPE: u32 = 0x0a01_0068;
const OLD_FILE_KEY_TYPE: u32 = 5;

/// `NiBoolData::ms_RTTI` (`011f4054`), the bool-key equality table (`011f3b58`) and save table
/// (`011f3ac8`), indexed by key type.
const NI_BOOL_DATA_RTTI: u32 = 0x011f_4054;
const KEY_EQUAL_TABLE: u32 = 0x011f_3b58;
const KEY_SAVE_TABLE: u32 = 0x011f_3ac8;

/// `InterlockedIncrement` / `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// `NiGetViewerString` (`00a7d330`) and its unsigned overload (`00a7d510`); the viewer-string
/// array's grow (`0096ad30`) and store (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `"m_uiNumKeys"`.
const NAME_NUM_KEYS: u32 = 0x0109_7164;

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

/// One write through the stream's output: `size` bytes from `source`, the component size
/// `component` in a stack word; the output's position (+4) advances by the bytes written.
fn stream_write(e: &mut Engine, stream: u32, source: u32, size: u32, component: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(BINARY_STREAM_WRITE));
    let bytes = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), component);
        e.call(write, &args![output, source, size, slot, 1u32])
            .u32()
    });
    let position = e.mem.u32(output.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// The key replacement's body, shared by [`replace_anim`] and the functions the exe calls it
/// from: deletes the current key array through its type's delete function, then takes `keys`,
/// `num_keys` and `key_type` with the type's key size when `keys` and `num_keys` are non-zero,
/// and clears all four fields otherwise.
fn replace_keys(e: &mut Engine, this: u32, keys: u32, num_keys: u32, key_type: u32) {
    let old = e.mem.u32(this.wrapping_add(KEYS));
    if old != 0 {
        let old_type = e.mem.u32(this.wrapping_add(KEY_TYPE));
        let delete = e
            .mem
            .u32(KEY_DELETE_TABLE.wrapping_add(old_type.wrapping_mul(4)));
        e.call(delete, &args![old]);
    }
    if keys != 0 && num_keys != 0 {
        let key_size = e.mem.u8(KEY_SIZE_TABLE.wrapping_add(key_type));
        e.mem.set_u32(this.wrapping_add(KEYS), keys);
        e.mem.set_u8(this.wrapping_add(KEY_SIZE), key_size);
        e.mem.set_u32(this.wrapping_add(NUM_KEYS), num_keys);
        e.mem.set_u32(this.wrapping_add(KEY_TYPE), key_type);
    } else {
        e.mem.set_u32(this.wrapping_add(NUM_KEYS), 0);
        e.mem.set_u32(this.wrapping_add(KEYS), 0);
        e.mem.set_u32(this.wrapping_add(KEY_TYPE), 0);
        e.mem.set_u8(this.wrapping_add(KEY_SIZE), 0);
    }
}

// Typed from 00a538b0
/// `NiBoolData::ReplaceAnim` (Xbox PDB): deletes the current key array (when there is one)
/// through its type's delete function, then takes `keys`, `num_keys` and `key_type` with the
/// type's key size when `keys` and `num_keys` are non-zero, and clears all four fields
/// otherwise.
pub fn replace_anim(e: &mut Engine, this: Ptr, keys: u32, num_keys: u32, key_type: u32) {
    replace_keys(e, this.addr(), keys, num_keys, key_type);
}

// Typed from 00a53a50
/// `NiBoolData::LoadBinary` (Xbox PDB): `NiObject::LoadBinary`, then the key count (4 bytes,
/// read into the argument's own stack word). With keys, the key type follows (4 bytes) from file
/// version `0x0a010068` on (type 5 before); the type's key size is stored, the type's load
/// function reads the array (`(stream, count)`), the type's after-load function runs on it
/// (`(keys, count, key size)`) and the key replacement takes it. A count of 0 reads nothing
/// more.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_OBJECT_LOAD_BINARY, &args![this, stream]);
    let stream = stream.addr();
    // The frame: the component size word +0, the key type +4, and the argument's own word (the
    // key count) +8.
    e.with_stack(12, |e, frame| {
        let component_size = frame.addr();
        let key_type_word = component_size + 4;
        let num_keys_word = component_size + 8;
        e.mem.set_u32(num_keys_word, stream);
        stream_read(e, stream, num_keys_word, 4, 4, component_size);
        let num_keys = e.mem.u32(num_keys_word);
        if num_keys == 0 {
            return;
        }
        let mut key_type = OLD_FILE_KEY_TYPE;
        if e.mem.u32(stream.wrapping_add(STREAM_VERSION)) >= VERSION_WITH_KEY_TYPE {
            stream_read(e, stream, key_type_word, 4, 4, component_size);
            key_type = e.mem.u32(key_type_word);
        }
        let key_size = e.mem.u8(KEY_SIZE_TABLE.wrapping_add(key_type));
        e.mem.set_u8(this.addr().wrapping_add(KEY_SIZE), key_size);
        let load = e
            .mem
            .u32(KEY_LOAD_TABLE.wrapping_add(key_type.wrapping_mul(4)));
        let keys = e.call(load, &args![stream, num_keys]).u32();
        let key_size = e.mem.u8(this.addr().wrapping_add(KEY_SIZE));
        let after_load = e
            .mem
            .u32(KEY_AFTER_LOAD_TABLE.wrapping_add(key_type.wrapping_mul(4)));
        e.call(after_load, &args![keys, num_keys, u32::from(key_size)]);
        replace_keys(e, this.addr(), keys, num_keys, key_type);
    });
}

// Typed from 00a537a0
/// `NiBoolData::GuaranteeKeysAtStartAndEnd` (Xbox PDB, matched by the engine map; `thiscall
/// (this; start, end)`): `NiAnimationKey::GuaranteeKeyAtStartAndEnd(5, type, &keys, &count,
/// start, end)` ([`super::animation_key`]) on a stack copy of the key array pointer and the
/// count field itself; the copy is stored back as the key array.
pub fn guarantee_keys_at_start_and_end(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let this = this.addr();
    let end = x87_quiet_bits(end.to_bits());
    let start = x87_quiet_bits(start.to_bits());
    let keys = e.with_stack(4, |e, slot| {
        let keys = e.mem.u32(this.wrapping_add(KEYS));
        e.mem.set_u32(slot.addr(), keys);
        let key_type = e.mem.u32(this.wrapping_add(KEY_TYPE));
        typed_call!(
            FAMILY,
            0x00a3_d930,
            animation_key::guarantee_key_at_start_and_end(
                e,
                BOOL_KEY_CONTENT,
                key_type,
                slot,
                Ptr::new(this.wrapping_add(NUM_KEYS)),
                f32::from_bits(start),
                f32::from_bits(end)
            )
        );
        e.mem.u32(slot.addr())
    });
    e.mem.set_u32(this.wrapping_add(KEYS), keys);
}

// Typed from 00a53830
/// `NiBoolData::IsEqual` (Xbox PDB, matched by the engine map; `thiscall`, one word: the other
/// object): `NiObject::IsEqual` (`00a5d470`), the same count, key type and key size, then every
/// key pair (keys a key size apart) equal by the type's equality function (`011f3b58`); true for
/// no keys.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(NI_OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let this = this.addr();
    let other = other.addr();
    let count = e.mem.u32(this.wrapping_add(NUM_KEYS));
    if count != e.mem.u32(other.wrapping_add(NUM_KEYS)) {
        return false;
    }
    let key_type = e.mem.u32(this.wrapping_add(KEY_TYPE));
    if key_type != e.mem.u32(other.wrapping_add(KEY_TYPE)) {
        return false;
    }
    if e.mem.u8(this.wrapping_add(KEY_SIZE)) != e.mem.u8(other.wrapping_add(KEY_SIZE)) {
        return false;
    }
    let equal = e
        .mem
        .u32(KEY_EQUAL_TABLE.wrapping_add(key_type.wrapping_mul(4)));
    let mut index = 0u32;
    if count != 0 {
        loop {
            let offset = u32::from(e.mem.u8(this.wrapping_add(KEY_SIZE))).wrapping_mul(index);
            let theirs = e.mem.u32(other.wrapping_add(KEYS)).wrapping_add(offset);
            let ours = e.mem.u32(this.wrapping_add(KEYS)).wrapping_add(offset);
            if !e.call(equal, &args![ours, theirs]).bool() {
                return false;
            }
            index += 1;
            if index >= e.mem.u32(this.wrapping_add(NUM_KEYS)) {
                break;
            }
        }
    }
    true
}

/// Releases a reference-counted object (`InterlockedDecrement` of +4, its vtable +4 deleting it
/// at zero).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

// Typed from 00a53910
/// `NiBoolData::GetSequenceData` (Xbox PDB, matched by the engine map; `thiscall (this; start,
/// end, &result)`, `result` a `NiPointer`): a deep copy (`NiObject::CreateDeepCopy` into a stack
/// `NiPointer`, then held by a second reference); with keys, `NiAnimationKey::CopySequence(5,
/// type, keys, count, start, end, &new keys, &new count)` ([`super::animation_key`]) and the
/// copy's key replacement takes them (on the copy as the exe has it, null included). The copy is
/// assigned to `*result` (a `NiPointer` assignment) and both stack references are released.
pub fn get_sequence_data(e: &mut Engine, this: Ptr, start: f32, end: f32, result: Ptr) {
    let this = this.addr();
    // The frame: the deep copy's `NiPointer` +0, the new count +4 and the new keys +8.
    e.with_stack(12, |e, frame| {
        let copy_slot = frame.addr();
        let count_slot = copy_slot + 4;
        let keys_slot = copy_slot + 8;
        e.mem.set_u32(copy_slot, 0);
        e.call(NI_OBJECT_CREATE_DEEP_COPY, &args![this, copy_slot]);
        let copy = e.mem.u32(copy_slot);
        if copy != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![copy.wrapping_add(4)]);
        }
        let count = e.mem.u32(this.wrapping_add(NUM_KEYS));
        if count != 0 {
            let keys = e.mem.u32(this.wrapping_add(KEYS));
            let end = x87_quiet_bits(end.to_bits());
            e.mem.set_u32(keys_slot, 0);
            let start = x87_quiet_bits(start.to_bits());
            e.mem.set_u32(count_slot, 0);
            let key_type = e.mem.u32(this.wrapping_add(KEY_TYPE));
            typed_call!(
                FAMILY,
                0x00a3_d630,
                animation_key::copy_sequence(
                    e,
                    BOOL_KEY_CONTENT,
                    key_type,
                    Ptr::new(keys),
                    count,
                    f32::from_bits(start),
                    f32::from_bits(end),
                    Ptr::new(keys_slot),
                    Ptr::new(count_slot)
                )
            );
            let key_type = e.mem.u32(this.wrapping_add(KEY_TYPE));
            let new_count = e.mem.u32(count_slot);
            let new_keys = e.mem.u32(keys_slot);
            replace_keys(e, copy, new_keys, new_count, key_type);
        }
        let old = e.mem.u32(result.addr());
        if old != copy {
            if old != 0 {
                release(e, old);
            }
            e.mem.set_u32(result.addr(), copy);
            if copy != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![copy.wrapping_add(4)]);
            }
        }
        if copy != 0 {
            release(e, copy);
        }
        let held = e.mem.u32(copy_slot);
        if held != 0 {
            release(e, held);
        }
    });
}

// Typed from 00a53b20
/// `NiBoolData::SaveBinary` (Xbox PDB, matched by the engine map; `thiscall`, one word: the
/// stream): the base `SaveBinary` (`00a89af0`), the key count (4 bytes); with keys, the key type
/// (4 bytes) and the type's save function (`011f3ac8`, `(stream, keys, count)`).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_OBJECT_SAVE_BINARY, &args![this, stream]);
    let this = this.addr();
    let stream = stream.addr();
    stream_write(e, stream, this.wrapping_add(NUM_KEYS), 4, 4);
    if e.mem.u32(this.wrapping_add(NUM_KEYS)) == 0 {
        return;
    }
    stream_write(e, stream, this.wrapping_add(KEY_TYPE), 4, 4);
    let count = e.mem.u32(this.wrapping_add(NUM_KEYS));
    let keys = e.mem.u32(this.wrapping_add(KEYS));
    let key_type = e.mem.u32(this.wrapping_add(KEY_TYPE));
    let save = e
        .mem
        .u32(KEY_SAVE_TABLE.wrapping_add(key_type.wrapping_mul(4)));
    e.call(save, &args![stream, keys, count]);
}

/// Appends `text` to a viewer-string array as the exe's inlined `Add` does: when the 16-bit size
/// (+0xa) has reached the capacity (+8) the array grows to the step (+0xe) plus the size, then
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

// Typed from 00a53ba0
/// `NiBoolData::GetViewerStrings` (Xbox PDB, matched by the engine map; `thiscall`, one word:
/// the strings array): `NiObject::GetViewerStrings` (`00a5d6e0`), then the class name (the first
/// word of the `NiRTTI` record) and `m_uiNumKeys`, each appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(NI_OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name: u32 = e.global(NI_BOOL_DATA_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let count = e.mem.u32(this.addr().wrapping_add(NUM_KEYS));
    let text = e
        .call(NI_GET_VIEWER_STRING_UNSIGNED, &args![NAME_NUM_KEYS, count])
        .u32();
    push_viewer_string(e, strings, text);
}
