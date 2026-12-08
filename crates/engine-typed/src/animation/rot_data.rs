//! `NiRotData` (an Xbox PDB NiAnimation source unit): the rotation keys a rotation interpolator
//! reads, held as a `NiObject` (0x18 bytes: key count +0x08, keys +0x0C, key type +0x10, key size
//! byte +0x14). Its equality, deleting destructor, key replacement, sequence copy, binary load and
//! save and viewer strings.
//!
//! The per-key-type tables in `.data` (key sizes, and the functions that create, load, delete,
//! compare and save the keys) are read at their addresses, and the functions they hold are called
//! by address. No float maths of its own: the times are only moved through the x87 (a signalling
//! NaN quieted) into the calls that take them. Runs on both threads.

use crate::image;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

image! {
    /// `NiRotData` (Xbox PDB), 0x18 bytes on PC.
    pub struct NiRotData / NiRotDataImage: 0x18 {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `NiObject::m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `m_uiNumKeys` (Xbox PDB).
        0x08 m_uiNumKeys: u32,
        /// `m_pkKeys` (Xbox PDB): `NiRotKey*`.
        0x0C m_pkKeys: u32,
        /// `m_eType` (Xbox PDB): `NiAnimationKey::KeyType`.
        0x10 m_eType: u32,
        /// `m_ucKeySize` (Xbox PDB).
        0x14 m_ucKeySize: u8,
    }
}

/// `NiRotData`'s vtable and its class's `NiRTTI` record (its first word the class name).
const VTABLE: u32 = 0x0109_84ec;
const RTTI: u32 = 0x011f_3f50;
/// The rotation keys' tables, one entry per key type: the key size in bytes (`011f3764`, one
/// byte each) and the functions that delete an array of keys (`011f38d0`, `cdecl`, keys),
/// compare two keys (`011f3b10`, `cdecl` (key, other key), a bool), create `count` keys
/// from a stream (`011f3de0`, `cdecl` (stream, count)), load them (`011f37b0`, `cdecl`
/// (keys, count, key size)) and save them (`011f3a80`, `cdecl` (stream, keys, count)).
const KEY_SIZES: u32 = 0x011f_3764;
const KEY_DELETERS: u32 = 0x011f_38d0;
const KEY_COMPARERS: u32 = 0x011f_3b10;
const KEY_CREATORS: u32 = 0x011f_3de0;
const KEY_LOADERS: u32 = 0x011f_37b0;
const KEY_SAVERS: u32 = 0x011f_3a80;
/// `NiObject`'s destructor body (`00a5d3d0`), `IsEqual` (`00a5d470`; a bool),
/// `CreateDeepCopy` (`00a5d510`, the address of the copy's smart pointer), `LoadBinary`
/// (`00a5d610`) and `GetViewerStrings` (`00a5d6e0`), and the base `SaveBinary` `00a89af0`:
/// `thiscall`.
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_CREATE_DEEP_COPY: u32 = 0x00a5_d510;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
/// `NiAnimationKey::CopySequence` (`00a3d630`, `cdecl`, (key content, key type, keys,
/// count, start, end, &new keys, &new count)).
const COPY_SEQUENCE: u32 = 0x00a3_d630;
/// `NiRotData::ReplaceAnim` (`00a48220`), the key replacement [`get_sequence_data`] and
/// [`load_binary`] hand the new keys to.
const REPLACE_ANIM: u32 = 0x00a4_8220;
/// `InterlockedIncrement` and `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiGetViewerString` (`cdecl`, the text) and its count overload (`00a7d510`, `cdecl`,
/// (name, count)); the viewer-string array's `SetSize` (`0096ad30`) and `SetAt`
/// (`0096ae90`, (index, address of the string)); `"m_uiNumKeys"`.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_COUNT: u32 = 0x00a7_d510;
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const NUM_KEYS_NAME_TEXT: u32 = 0x0109_7164;

/// Releases a counted object (count at +4; `DeleteThis`, slot +4, at zero).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

/// The entry of a per-key-type table of functions.
fn key_function(e: &Engine, table: u32, key_type: u32) -> u32 {
    e.mem.u32(table.wrapping_add(key_type.wrapping_mul(4)))
}

/// One 4-byte transfer through the stream's input (`NiStream::m_pkIstr` +0x24C, `m_pfnRead`
/// +0x8) or output (`m_pkOstr` +0x250, `m_pfnWrite` +0xC): the component size word at
/// `size_word` set to 4, the bytes moved added to the file's position.
fn transfer_word(
    e: &mut Engine,
    (file_field, function_field): (u32, u32),
    stream: u32,
    buffer: u32,
    size_word: u32,
) {
    let file = e.mem.u32(stream.wrapping_add(file_field));
    let function = e.mem.u32(file.wrapping_add(function_field));
    e.mem.set_u32(size_word, 4);
    let done = e
        .call(function, &args![file, buffer, 4u32, size_word, 1u32])
        .u32();
    let position = e.mem.u32(file.wrapping_add(4));
    e.mem
        .set_u32(file.wrapping_add(4), position.wrapping_add(done));
}

/// The inlined `Add` of the viewer-string array: `text` into the stack word at `slot`; a
/// full array grown to size + step first; then `SetAt` at the old size with the word's
/// address.
fn add_viewer_string(e: &mut Engine, strings: u32, slot: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    e.mem.set_u32(slot, text);
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_SET_SIZE, &args![strings, step + size]);
    }
    e.call(STRINGS_SET_AT, &args![strings, size, slot]);
}

// Typed from 00a48160
/// `NiRotData::IsEqual` (Xbox PDB; `thiscall`, the other object): `NiObject::IsEqual`, the
/// key counts, types and sizes equal, then each pair of keys equal by the key type's
/// compare function (`011f3b10`).
pub fn is_equal(e: &mut Engine, this: Ptr<NiRotData>, other: Ptr<NiRotData>) -> bool {
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    if e.get(this, NiRotData::m_uiNumKeys) != e.get(other, NiRotData::m_uiNumKeys)
        || e.get(this, NiRotData::m_eType) != e.get(other, NiRotData::m_eType)
        || e.get(this, NiRotData::m_ucKeySize) != e.get(other, NiRotData::m_ucKeySize)
    {
        return false;
    }
    let compare = key_function(e, KEY_COMPARERS, e.get(this, NiRotData::m_eType));
    let mut index = 0u32;
    while index < e.get(this, NiRotData::m_uiNumKeys) {
        let offset = u32::from(e.get(this, NiRotData::m_ucKeySize)).wrapping_mul(index);
        let theirs = e.get(other, NiRotData::m_pkKeys).wrapping_add(offset);
        let mine = e.get(this, NiRotData::m_pkKeys).wrapping_add(offset);
        if !e.call(compare, &args![mine, theirs]).bool() {
            return false;
        }
        index += 1;
    }
    true
}

// Typed from 00a481e0
/// `NiRotData::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, the flags): the vtable,
/// the keys deleted by their type's deleter (`011f38d0`) when present, the `NiObject`
/// destructor body, and with bit 0 of `flags` the sized delete of 0x18 bytes. Answers
/// `this`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiRotData>,
    flags: u32,
) -> Ptr<NiRotData> {
    let keys = e.get(this, NiRotData::m_pkKeys);
    e.mem.set_u32(this.addr(), VTABLE);
    if keys != 0 {
        let deleter = key_function(e, KEY_DELETERS, e.get(this, NiRotData::m_eType));
        e.call(deleter, &args![keys]);
    }
    e.call(OBJECT_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x18u32)
        );
    }
    this
}

// Typed from 00a48220
/// `NiRotData::ReplaceAnim` (Xbox PDB; `thiscall`, (keys, count, key type), `RET 0xC`): the
/// old keys deleted by their type's deleter (`011f38d0`); with both `keys` and `count`
/// non-zero they are taken with the type and its key size (`011f3764`), otherwise all four
/// fields are cleared.
pub fn replace_anim(e: &mut Engine, this: Ptr<NiRotData>, keys: u32, count: u32, key_type: u32) {
    let old = e.get(this, NiRotData::m_pkKeys);
    if old != 0 {
        let deleter = key_function(e, KEY_DELETERS, e.get(this, NiRotData::m_eType));
        e.call(deleter, &args![old]);
    }
    if keys != 0 && count != 0 {
        let size = e.mem.u8(KEY_SIZES.wrapping_add(key_type));
        e.set(this, NiRotData::m_pkKeys, keys);
        e.set(this, NiRotData::m_ucKeySize, size);
        e.set(this, NiRotData::m_uiNumKeys, count);
        e.set(this, NiRotData::m_eType, key_type);
        return;
    }
    e.set(this, NiRotData::m_uiNumKeys, 0);
    e.set(this, NiRotData::m_pkKeys, 0);
    e.set(this, NiRotData::m_eType, 0);
    e.set(this, NiRotData::m_ucKeySize, 0);
}

// Typed from 00a48280
/// `NiRotData::GetSequenceData` (Xbox PDB; `thiscall`, (start, end, address of the result's
/// smart pointer), `RET 0xC`): a deep copy (`NiObject::CreateDeepCopy` into a local smart
/// pointer, then held in a counted temporary); with keys, `NiAnimationKey::CopySequence`
/// (key content 2) of this data's keys between the times gives the copy's keys
/// ([`replace_anim`] run on the copy, null or not); the copy is assigned (counted) to the
/// result's pointer, then the temporary and the local are released.
pub fn get_sequence_data(e: &mut Engine, this: Ptr<NiRotData>, start: f32, end: f32, result: Ptr) {
    // Locals: the deep copy's smart pointer, the new count, the new keys.
    e.with_stack(0xc, |e, locals| {
        let copy_slot = locals.addr();
        let count_slot = copy_slot + 4;
        let keys_slot = copy_slot + 8;
        e.mem.set_u32(copy_slot, 0);
        e.call(OBJECT_CREATE_DEEP_COPY, &args![this, copy_slot]);
        let copy = e.mem.u32(copy_slot);
        if copy != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![copy.wrapping_add(4)]);
        }
        let count = e.get(this, NiRotData::m_uiNumKeys);
        if count != 0 {
            e.mem.set_u32(keys_slot, 0);
            e.mem.set_u32(count_slot, 0);
            let keys = e.get(this, NiRotData::m_pkKeys);
            let key_type = e.get(this, NiRotData::m_eType);
            e.call(
                COPY_SEQUENCE,
                &args![
                    2u32,
                    key_type,
                    keys,
                    count,
                    x87_quiet_bits(start.to_bits()),
                    x87_quiet_bits(end.to_bits()),
                    keys_slot,
                    count_slot
                ],
            );
            let key_type = e.get(this, NiRotData::m_eType);
            let new_count = e.mem.u32(count_slot);
            let new_keys = e.mem.u32(keys_slot);
            e.call(
                REPLACE_ANIM,
                &args![Ptr::<NiRotData>::new(copy), new_keys, new_count, key_type],
            );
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
        // The temporary's release (skipped by the exe for a null copy).
        if copy != 0 {
            release(e, copy);
        }
        // The local smart pointer's destructor.
        let local = e.mem.u32(copy_slot);
        if local != 0 {
            release(e, local);
        }
    });
}

// Typed from 00a48380
/// `NiRotData::LoadBinary` (Xbox PDB; `thiscall`, the stream): `NiObject::LoadBinary`, the
/// key count (4 bytes, into the stream argument's own stack slot); for a non-zero count the
/// key type (4 bytes, a local), its key size (`011f3764`) stored, keys made by the type's
/// creator (`011f3de0`), loaded by its loader (`011f37b0`) and handed to `ReplaceAnim`.
pub fn load_binary(e: &mut Engine, this: Ptr<NiRotData>, stream: u32) {
    e.call(OBJECT_LOAD_BINARY, &args![this, stream]);
    // Locals: the component size word, the key type, the stream argument's slot.
    e.with_stack(0xc, |e, locals| {
        let size_word = locals.addr();
        let type_slot = size_word + 4;
        let count_slot = size_word + 8;
        transfer_word(e, (0x24c, 8), stream, count_slot, size_word);
        if e.mem.u32(count_slot) == 0 {
            return;
        }
        transfer_word(e, (0x24c, 8), stream, type_slot, size_word);
        let key_type = e.mem.u32(type_slot);
        let size = e.mem.u8(KEY_SIZES.wrapping_add(key_type));
        let count = e.mem.u32(count_slot);
        e.set(this, NiRotData::m_ucKeySize, size);
        let creator = key_function(e, KEY_CREATORS, key_type);
        let keys = e.call(creator, &args![stream, count]).u32();
        let size = u32::from(e.get(this, NiRotData::m_ucKeySize));
        let loader = key_function(e, KEY_LOADERS, key_type);
        let count = e.mem.u32(count_slot);
        e.call(loader, &args![keys, count, size]);
        let count = e.mem.u32(count_slot);
        e.call(REPLACE_ANIM, &args![this, keys, count, key_type]);
    });
}

// Typed from 00a48440
/// `NiRotData::SaveBinary` (Xbox PDB; `thiscall`, the stream): the base `SaveBinary`
/// (`00a89af0`), the key count (4 bytes); for a non-zero count the key type (4 bytes) and
/// the keys by the type's saver (`011f3a80`). The component size word is the stream
/// argument's own stack slot.
pub fn save_binary(e: &mut Engine, this: Ptr<NiRotData>, stream: u32) {
    e.call(OBJECT_SAVE_BINARY, &args![this, stream]);
    e.with_stack(4, |e, size_word| {
        let size_word = size_word.addr();
        transfer_word(e, (0x250, 0xc), stream, this.addr() + 8, size_word);
        if e.get(this, NiRotData::m_uiNumKeys) == 0 {
            return;
        }
        transfer_word(e, (0x250, 0xc), stream, this.addr() + 0x10, size_word);
        let count = e.get(this, NiRotData::m_uiNumKeys);
        let keys = e.get(this, NiRotData::m_pkKeys);
        let saver = key_function(e, KEY_SAVERS, e.get(this, NiRotData::m_eType));
        e.call(saver, &args![stream, keys, count]);
    });
}

// Typed from 00a484c0
/// `NiRotData::GetViewerStrings` (Xbox PDB; `thiscall`, the viewer-string array):
/// `NiObject::GetViewerStrings`, then the class name (the first word of the `NiRTTI` record
/// at `011f3f50`) and `"m_uiNumKeys"` with the key count appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiRotData>, strings: u32) {
    e.call(OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.mem.u32(RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
        add_viewer_string(e, strings, slot, text);
        let count = e.get(this, NiRotData::m_uiNumKeys);
        let text = e
            .call(
                NI_GET_VIEWER_STRING_COUNT,
                &args![NUM_KEYS_NAME_TEXT, count],
            )
            .u32();
        add_viewer_string(e, strings, slot, text);
    });
}
