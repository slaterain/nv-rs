//! `NiFloatData`: the object holding a float key array (the face morphs, the material and alpha
//! controllers' keys): its destructor, factory, equality, key replacement, sequence trimming and
//! binary load and save, and its viewer strings. The objects stay in guest memory (stage 1), each
//! function registered at its exe address.
//!
//! No float arithmetic: the key arrays are handled through the animation key tables in `.data`
//! (the key size, and the functions that delete, load, compare and save a key array), called by
//! address, and the two functions taking times only move them through the x87 as the exe does
//! ([`x87_quiet_bits`], a signalling NaN quieted) before handing them to the animation keys
//! family's [`copy_sequence`](super::animation_key::copy_sequence) and
//! [`guarantee_key_at_start_and_end`](super::animation_key::guarantee_key_at_start_and_end).
//!
//! Fields as the code reads them (Xbox PDB): `NiObject`, then `m_uiNumKeys` +8, `m_pkKeys` +0xc,
//! `m_eType` +0x10 and `m_ucKeySize` +0x14 (0x18 bytes).

use super::animation_key;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The vtable of `NiFloatData` (RTTI `.?AVNiFloatData@@`).
const NI_FLOAT_DATA_VTABLE: u32 = 0x0102_dabc;
/// `NiFloatData` size (Xbox PDB and the `CreateObject` allocation).
const NI_FLOAT_DATA_SIZE: u32 = 0x18;
/// `m_uiNumKeys`, `m_pkKeys`, `m_eType`, `m_ucKeySize` (Xbox PDB).
const NUM_KEYS: u32 = 0x08;
const KEYS: u32 = 0x0c;
const KEY_TYPE: u32 = 0x10;
const KEY_SIZE: u32 = 0x14;

/// The animation key tables, indexed by key type: the function deleting a key array, the key
/// sizes (one byte per type), the function reading one and the function run on it after the read.
const KEY_DELETE_TABLE: u32 = 0x011f_38a0;
const KEY_SIZE_TABLE: u32 = 0x011f_3758;
const KEY_LOAD_TABLE: u32 = 0x011f_3db0;
const KEY_AFTER_LOAD_TABLE: u32 = 0x011f_3780;
/// The float rows of the key comparison (`cdecl` `(key, other key)`, true in `AL` when equal) and
/// key save (`cdecl` `(stream, keys, count)`) tables, indexed by key type like the others.
const KEY_EQUAL_TABLE: u32 = 0x011f_3ae0;
const KEY_SAVE_TABLE: u32 = 0x011f_3a50;

/// `00aa13e0` (`cdecl`, one word): allocates from the Ni allocator.
const NI_ALLOCATE: u32 = 0x00aa_13e0;
/// `NiObject`'s constructor, destructor body, `LoadBinary`, `IsEqual`, `CreateDeepCopy` and
/// `GetViewerStrings` (the base `NiObject`'s).
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const NI_OBJECT_CREATE_DEEP_COPY: u32 = 0x00a5_d510;
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
/// `00a89af0` (`thiscall`, `RET 4`: stream; an empty body): the base `SaveBinary` call.
const BASE_SAVE_BINARY: u32 = 0x00a8_9af0;

/// The float key content (the first argument of the two animation key functions).
const FLOAT_KEY_CONTENT: u32 = 0;
/// `InterlockedIncrement` / `InterlockedDecrement` (import slots) and
/// `NiRefObject::DeleteThis` (virtual slot +0x04).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const SLOT_DELETE_THIS: u32 = 0x04;

/// `NiStream::m_pkIstr` (Xbox PDB) +0x24c, and the input stream's
/// `m_uiAbsoluteCurrentPos` (+4) and `m_pfnRead` (+8, `cdecl`
/// `(stream, buffer, size, &component size, component count)`, returns the bytes read).
/// `m_pkOstr` is +0x250 and its `m_pfnWrite` +0xc.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
const BINARY_STREAM_WRITE: u32 = 0xc;

/// `NiFloatData`'s `NiRTTI` record (its first word is the class name; the static initializer
/// `00fb4c50` builds it with `"NiFloatData"`), `NiGetViewerString` (`00a7d330`, `cdecl`: the class
/// name), `NiGetViewerString_ov8` (`00a7d510`, `cdecl`: label, value) and the viewer-string
/// array's grow (`0096ad30`; `thiscall`: new size) and store (`0096ae90`; `thiscall`: index,
/// address of the string).
const NI_FLOAT_DATA_RTTI: u32 = 0x011f_3748;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_VALUE: u32 = 0x00a7_d510;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `"m_uiNumKeys"`.
const LABEL_NUM_KEYS: u32 = 0x0109_7164;

/// Deletes the key array (when there is one) through the delete function of its current key type.
fn delete_keys(e: &mut Engine, this: u32) {
    let keys = e.mem.u32(this.wrapping_add(KEYS));
    if keys != 0 {
        let key_type = e.mem.u32(this.wrapping_add(KEY_TYPE));
        let delete = e
            .mem
            .u32(KEY_DELETE_TABLE.wrapping_add(key_type.wrapping_mul(4)));
        e.call(delete, &args![keys]);
    }
}

// Typed from 00a3cc40
/// `NiFloatData::GuaranteeKeysAtStartAndEnd` (Xbox PDB; `thiscall`, two floats):
/// `NiAnimationKey::GuaranteeKeyAtStartAndEnd` on the float keys (content 0, the key type, a stack
/// copy of the key pointer, the address of `m_uiNumKeys`, `start` and `end` copied through the
/// x87 stack); the key pointer it leaves becomes `m_pkKeys`.
pub fn ni_float_data_guarantee_keys_at_start_and_end(
    e: &mut Engine,
    this: Ptr,
    start: f32,
    end: f32,
) {
    let this = this.addr();
    let start = f32::from_bits(x87_quiet_bits(start.to_bits()));
    let end = f32::from_bits(x87_quiet_bits(end.to_bits()));
    e.with_stack(4, |e, keys| {
        let current = e.mem.u32(this.wrapping_add(KEYS));
        e.mem.set_u32(keys.addr(), current);
        let key_type = e.mem.u32(this.wrapping_add(KEY_TYPE));
        typed_call!(
            FAMILY,
            0x00a3_d930,
            animation_key::guarantee_key_at_start_and_end(
                e,
                FLOAT_KEY_CONTENT,
                key_type,
                keys,
                Ptr::new(this.wrapping_add(NUM_KEYS)),
                start,
                end
            )
        );
        let keys = e.mem.u32(keys.addr());
        e.mem.set_u32(this.wrapping_add(KEYS), keys);
    });
}

// Typed from 00a3cc80
/// `NiFloatData::~NiFloatData` (unnamed in the engine map; the destructor its scalar deleting
/// destructor `0052cf9a` calls): stores the vtable, deletes the key array through the delete
/// function of its key type, then the `NiObject` destructor (`00a5d3d0`, a tail jump).
pub fn ni_float_data_destruct(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.mem.set_u32(this, NI_FLOAT_DATA_VTABLE);
    delete_keys(e, this);
    e.call(NI_OBJECT_DESTRUCT, &args![this]);
}

// Typed from 00a3ccb0
/// Unnamed in the engine map (`thiscall`, `RET 0xC`: keys, key count, key type): like
/// `ReplaceAnim` without deleting the old array. With all three non-zero it stores them and the
/// type's key size (`011f3758`); otherwise it clears the count, keys, type and key size.
pub fn fn_00a3ccb0(e: &mut Engine, this: Ptr, keys: u32, num_keys: u32, key_type: u32) {
    let this = this.addr();
    if keys != 0 && num_keys != 0 && key_type != 0 {
        let key_size = e.mem.u8(KEY_SIZE_TABLE.wrapping_add(key_type));
        e.mem.set_u32(this.wrapping_add(KEYS), keys);
        e.mem.set_u32(this.wrapping_add(NUM_KEYS), num_keys);
        e.mem.set_u32(this.wrapping_add(KEY_TYPE), key_type);
        e.mem.set_u8(this.wrapping_add(KEY_SIZE), key_size);
    } else {
        e.mem.set_u32(this.wrapping_add(NUM_KEYS), 0);
        e.mem.set_u32(this.wrapping_add(KEYS), 0);
        e.mem.set_u32(this.wrapping_add(KEY_TYPE), 0);
        e.mem.set_u8(this.wrapping_add(KEY_SIZE), 0);
    }
}

// Typed from 00a3cd00
/// `NiFloatData::CreateObject` (the loader `00a2d8a0` registers for `"NiFloatData"`; Ghidra has
/// no function here): allocates 0x18 bytes (`00aa13e0`); when that succeeds runs the `NiObject`
/// constructor, clears the key count, keys and type and the key size byte, and stores the vtable.
/// Returns the object, or 0.
pub fn ni_float_data_create_object(e: &mut Engine) -> Ptr {
    let object = e.call(NI_ALLOCATE, &args![NI_FLOAT_DATA_SIZE]).u32();
    if object == 0 {
        return Ptr::new(0);
    }
    e.call(NI_OBJECT_CONSTRUCT, &args![object]);
    e.mem.set_u32(object.wrapping_add(NUM_KEYS), 0);
    e.mem.set_u32(object.wrapping_add(KEYS), 0);
    e.mem.set_u32(object.wrapping_add(KEY_TYPE), 0);
    e.mem.set_u8(object.wrapping_add(KEY_SIZE), 0);
    e.mem.set_u32(object, NI_FLOAT_DATA_VTABLE);
    Ptr::new(object)
}

// Typed from 00a3cd40
/// `NiFloatData::IsEqual` (Xbox PDB): `NiObject::IsEqual`, the same key count, type and key size,
/// then every key pair equal by the type's comparison function (`011f3ae0`, `(key, other key)`,
/// the stride the key size).
pub fn ni_float_data_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(NI_OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let this = this.addr();
    let other = other.addr();
    let num_keys = e.mem.u32(this.wrapping_add(NUM_KEYS));
    if num_keys != e.mem.u32(other.wrapping_add(NUM_KEYS)) {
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
    if num_keys != 0 {
        loop {
            let offset = u32::from(e.mem.u8(this.wrapping_add(KEY_SIZE))).wrapping_mul(index);
            let other_key = e.mem.u32(other.wrapping_add(KEYS)).wrapping_add(offset);
            let key = e.mem.u32(this.wrapping_add(KEYS)).wrapping_add(offset);
            if !e.call(equal, &args![key, other_key]).bool() {
                return false;
            }
            index = index.wrapping_add(1);
            if index >= e.mem.u32(this.wrapping_add(NUM_KEYS)) {
                break;
            }
        }
    }
    true
}

// Typed from 00a3cdc0
/// `NiFloatData::ReplaceAnim` (Xbox PDB): deletes the current key array (through its type's
/// delete function), then takes `keys`, `num_keys` and `key_type` with the type's key size when
/// all three are non-zero, and clears all four fields otherwise.
pub fn ni_float_data_replace_anim(
    e: &mut Engine,
    this: Ptr,
    keys: u32,
    num_keys: u32,
    key_type: u32,
) {
    let this = this.addr();
    delete_keys(e, this);
    if keys != 0 && num_keys != 0 && key_type != 0 {
        let key_size = e.mem.u8(KEY_SIZE_TABLE.wrapping_add(key_type));
        e.mem.set_u32(this.wrapping_add(KEYS), keys);
        e.mem.set_u8(this.wrapping_add(KEY_SIZE), key_size);
        e.mem.set_u32(this.wrapping_add(NUM_KEYS), num_keys);
        e.mem.set_u32(this.wrapping_add(KEY_TYPE), key_type);
    } else {
        e.mem.set_u32(this.wrapping_add(NUM_KEYS), 0);
        e.mem.set_u32(this.wrapping_add(KEYS), 0);
        e.mem.set_u8(this.wrapping_add(KEY_SIZE), 0);
        e.mem.set_u32(this.wrapping_add(KEY_TYPE), 0);
    }
}

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at `+4` and, when it
/// reaches zero, the object's `DeleteThis`.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

// Typed from 00a3ce20
/// `NiFloatData::GetSequenceData` (Xbox PDB; `RET 0xC`: start, end, address of the result
/// pointer). A deep copy (`NiObject::CreateDeepCopy` into a local pointer starting at 0), held
/// counted; with keys, `NiAnimationKey::CopySequence` (content 0, `start` and `end` copied through
/// the x87 stack) makes the keys between `start` and `end`, and the copy's `ReplaceAnim` takes
/// them with this data's type. The copy is then assigned to the result pointer (the old one
/// released, the new one counted, when they differ) and both local holds are released.
pub fn ni_float_data_get_sequence_data(
    e: &mut Engine,
    this: Ptr,
    start: f32,
    end: f32,
    result: Ptr,
) {
    let source = this.addr();
    let start = f32::from_bits(x87_quiet_bits(start.to_bits()));
    let end = f32::from_bits(x87_quiet_bits(end.to_bits()));
    // The frame: the deep copy's pointer +0, the new key count +4, the new keys +8.
    e.with_stack(12, |e, frame| {
        let deep_copy = frame.addr();
        let new_count = deep_copy + 4;
        let new_keys = deep_copy + 8;
        e.mem.set_u32(deep_copy, 0);
        e.call(NI_OBJECT_CREATE_DEEP_COPY, &args![this, deep_copy]);
        let copy = e.mem.u32(deep_copy);
        if copy != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![copy.wrapping_add(4)]);
        }
        let num_keys = e.mem.u32(source.wrapping_add(NUM_KEYS));
        if num_keys != 0 {
            let keys = e.mem.u32(source.wrapping_add(KEYS));
            e.mem.set_u32(new_keys, 0);
            e.mem.set_u32(new_count, 0);
            let key_type = e.mem.u32(source.wrapping_add(KEY_TYPE));
            typed_call!(
                FAMILY,
                0x00a3_d630,
                animation_key::copy_sequence(
                    e,
                    FLOAT_KEY_CONTENT,
                    key_type,
                    Ptr::new(keys),
                    num_keys,
                    start,
                    end,
                    Ptr::new(new_keys),
                    Ptr::new(new_count)
                )
            );
            let key_type = e.mem.u32(source.wrapping_add(KEY_TYPE));
            let count = e.mem.u32(new_count);
            let keys = e.mem.u32(new_keys);
            typed_call!(
                FAMILY,
                0x00a3_cdc0,
                ni_float_data_replace_anim(e, Ptr::new(copy), keys, count, key_type)
            );
        }
        let slot = result.addr();
        let old = e.mem.u32(slot);
        if old != copy {
            if old != 0 {
                release(e, old);
            }
            e.mem.set_u32(slot, copy);
            if copy != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![copy.wrapping_add(4)]);
            }
        }
        if copy != 0 {
            release(e, copy);
        }
        let held = e.mem.u32(deep_copy);
        if held != 0 {
            release(e, held);
        }
    });
}

/// One 4-byte read through the stream's `m_pfnRead` into `buffer`, the component size word at
/// `component_size` set to 4 first; advances the position by the bytes read.
fn read_word(e: &mut Engine, stream: u32, buffer: u32, component_size: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    e.mem.set_u32(component_size, 4);
    let bytes = e
        .call(read, &args![input, buffer, 4u32, component_size, 1u32])
        .u32();
    let position = e.mem.u32(input.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

// Typed from 00a3cf10
/// `NiFloatData::LoadBinary` (Xbox PDB): `NiObject::LoadBinary`, then the key count (4 bytes,
/// read into the argument's own stack word). With keys, the key type (4 bytes) follows; the
/// type's key size is stored, the type's load function reads the array (`(stream, count)`), the
/// type's after-load function runs on it (`(keys, count, key size)`), and `ReplaceAnim` takes it.
/// A count of 0 reads nothing more.
pub fn ni_float_data_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_OBJECT_LOAD_BINARY, &args![this, stream]);
    let stream = stream.addr();
    // The frame: the component size word +0, the key type +4, and the argument's own word (the
    // key count) +8.
    e.with_stack(12, |e, frame| {
        let component_size = frame.addr();
        let key_type_word = component_size + 4;
        let num_keys_word = component_size + 8;
        e.mem.set_u32(num_keys_word, stream);
        read_word(e, stream, num_keys_word, component_size);
        let num_keys = e.mem.u32(num_keys_word);
        if num_keys == 0 {
            return;
        }
        read_word(e, stream, key_type_word, component_size);
        let key_type = e.mem.u32(key_type_word);
        let key_size = e.mem.u8(KEY_SIZE_TABLE.wrapping_add(key_type));
        e.mem.set_u8(this.addr().wrapping_add(KEY_SIZE), key_size);
        let load = e
            .mem
            .u32(KEY_LOAD_TABLE.wrapping_add(key_type.wrapping_mul(4)));
        let keys = e.call(load, &args![stream, num_keys]).u32();
        let after_load = e
            .mem
            .u32(KEY_AFTER_LOAD_TABLE.wrapping_add(key_type.wrapping_mul(4)));
        let key_size = e.mem.u8(this.addr().wrapping_add(KEY_SIZE));
        e.call(after_load, &args![keys, num_keys, u32::from(key_size)]);
        typed_call!(
            FAMILY,
            0x00a3_cdc0,
            ni_float_data_replace_anim(e, this, keys, num_keys, key_type)
        );
    });
}

/// One 4-byte write of `buffer` through the stream's `m_pfnWrite`, the component size word at
/// `component_size` set to 4 first; advances the position by the bytes written.
fn write_word(e: &mut Engine, stream: u32, buffer: u32, component_size: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(BINARY_STREAM_WRITE));
    e.mem.set_u32(component_size, 4);
    let bytes = e
        .call(write, &args![output, buffer, 4u32, component_size, 1u32])
        .u32();
    let position = e.mem.u32(output.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

// Typed from 00a3cfd0
/// `NiFloatData::SaveBinary` (Xbox PDB): the base call (`00a89af0`), the key count (4 bytes
/// through the output stream's write function, the component size in the argument's own stack
/// word) and, with keys, the key type (4 bytes) and the keys through the type's save function
/// (`011f3a50`, `(stream, keys, count)`).
pub fn ni_float_data_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    let this = this.addr();
    let stream = stream.addr();
    e.with_stack(4, |e, component_size| {
        let component_size = component_size.addr();
        write_word(e, stream, this.wrapping_add(NUM_KEYS), component_size);
        if e.mem.u32(this.wrapping_add(NUM_KEYS)) == 0 {
            return;
        }
        write_word(e, stream, this.wrapping_add(KEY_TYPE), component_size);
        let num_keys = e.mem.u32(this.wrapping_add(NUM_KEYS));
        let keys = e.mem.u32(this.wrapping_add(KEYS));
        let key_type = e.mem.u32(this.wrapping_add(KEY_TYPE));
        let save = e
            .mem
            .u32(KEY_SAVE_TABLE.wrapping_add(key_type.wrapping_mul(4)));
        e.call(save, &args![stream, keys, num_keys]);
    });
}

/// Appends `text` to the viewer-string array at `strings`: when the 16-bit size (+0xA) has
/// reached the capacity (+0x8) the array grows to the size plus the step (+0xE) first; the string
/// goes in at the old size through a stack word holding it.
fn add_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a3d050
/// `NiFloatData::GetViewerStrings` (Xbox PDB): `NiObject::GetViewerStrings`, then the class name
/// (the `NiRTTI` record's first word through `NiGetViewerString`) and the key count
/// (`NiGetViewerString_ov8("m_uiNumKeys", count)`).
pub fn ni_float_data_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let strings = strings.addr();
    e.call(NI_OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(NI_FLOAT_DATA_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
    add_viewer_string(e, strings, text);
    let num_keys = e.mem.u32(this.addr().wrapping_add(NUM_KEYS));
    let text = e
        .call(NI_GET_VIEWER_STRING_VALUE, &args![LABEL_NUM_KEYS, num_keys])
        .u32();
    add_viewer_string(e, strings, text);
}
