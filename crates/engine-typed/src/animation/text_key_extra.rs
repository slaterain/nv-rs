//! `NiTextKeyExtraData`: the extra data that holds a text key per time, and its text key's
//! constructor, the object's creation, member copy, destructor, clone, binary load and save,
//! deleting destructor and viewer strings.
//!
//! The fields as the code reads them (Xbox PDB, same offsets on PC): `NiExtraData`'s name at +8,
//! the key count at +0xC and the key array at +0x10; a text key (8 bytes) holds its time, then
//! its text as an `NiFixedString` handle; the array's count is the word before it. A binary
//! stream has its position at +4 and its read and write functions at +8 and +0xC; `NiStream`'s
//! input and output streams are at +0x24C and +0x250.
//!
//! **Floats.** The keys' times are copied through the x87 stack as the exe does
//! ([`engine_core::x87::x87_quiet_bits`]) and compared as x87 loads them
//! ([`engine_core::x87::x87_load32`]: a NaN is never equal); no float arithmetic happens here.

use crate::image;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, Engine};

image! {
    /// `NiTextKeyExtraData` (Xbox PDB), 0x14 bytes: an `NiExtraData` (vtable, reference count,
    /// name) and its text keys (`NiTextKey`, 8 bytes each: the time, then the text as an
    /// `NiFixedString`), allocated with their count in the word before them.
    pub struct NiTextKeyExtraData / NiTextKeyExtraDataImage: 0x14 {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `NiObject::m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `NiExtraData::m_pcName` (Xbox PDB): an `NiFixedString` handle.
        0x08 m_pcName: u32,
        /// `m_uiNumKeys` (Xbox PDB).
        0x0C m_uiNumKeys: u32,
        /// `m_pKeys` (Xbox PDB): `NiTextKey *`.
        0x10 m_pKeys: u32,
    }

    /// `NiBinaryStream` (Xbox PDB), 0x10 bytes as this unit reads it: the position and the read
    /// and write function pointers.
    pub struct NiBinaryStream / NiBinaryStreamImage: 0x10 {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `m_uiAbsoluteCurrentPos` (Xbox PDB).
        0x04 m_uiAbsoluteCurrentPos: u32,
        /// `m_pfnRead` (Xbox PDB).
        0x08 m_pfnRead: u32,
        /// `m_pfnWrite` (Xbox PDB).
        0x0C m_pfnWrite: u32,
    }
}

/// The class's vtable.
const VTABLE: u32 = 0x0109_827c;
/// The word holding the handle of the empty `NiFixedString` (stored uncounted).
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
/// The class's `NiRTTI` record (`011f3f28`); its first word is the class name string.
const RTTI: u32 = 0x011f_3f28;
/// The class's size, in the allocator's calls.
const OBJECT_SIZE: u32 = 0x14;
/// The virtual slot whose answer is the object's `NiRTTI` record.
const SLOT_GET_RTTI: u32 = 8;
/// The memory manager singleton, its `Allocate` (`thiscall`, the size) and `Deallocate`
/// (`thiscall`, the block).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// The compiler's array constructor iterator (`stdcall`, (array, element size, count,
/// constructor)).
const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
/// `NiExtraData`'s constructor (`00a7b2e0`), destructor body (`00a7b300`), member copy
/// (`00a7b330`, (clone, cloning process)), `RegisterStreamables` (`00a7b290`, a bool),
/// `SaveBinary` (`00a7b2c0`), `LoadBinary` (`00a7b4a0`) and `GetViewerStrings`
/// (`00a7b580`): all `thiscall`.
const EXTRA_DATA_CONSTRUCT: u32 = 0x00a7_b2e0;
const EXTRA_DATA_DESTRUCT: u32 = 0x00a7_b300;
const EXTRA_DATA_COPY_MEMBERS: u32 = 0x00a7_b330;
const EXTRA_DATA_REGISTER_STREAMABLES: u32 = 0x00a7_b290;
const EXTRA_DATA_SAVE_BINARY: u32 = 0x00a7_b2c0;
const EXTRA_DATA_LOAD_BINARY: u32 = 0x00a7_b4a0;
const EXTRA_DATA_GET_VIEWER_STRINGS: u32 = 0x00a7_b580;
/// A text key's destructor (`00a57870`), text assignment (`00a57890`, the source fixed string),
/// `RegisterStreamables` (`00a57850`), `LoadBinary` (`00a578d0`) and `SaveBinary`
/// (`00a57930`): all `thiscall` on the key.
const TEXT_KEY_DESTRUCT: u32 = 0x00a5_7870;
const TEXT_KEY_SET_TEXT: u32 = 0x00a5_7890;
const TEXT_KEY_REGISTER_STREAMABLES: u32 = 0x00a5_7850;
const TEXT_KEY_LOAD_BINARY: u32 = 0x00a5_78d0;
const TEXT_KEY_SAVE_BINARY: u32 = 0x00a5_7930;
/// `NiObject::IsEqual` (`00a5d470`; a bool).
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
/// `NiGetViewerString` (`cdecl`, the text) and its overloads for a count (`00a7d510`), a
/// float (`00a7d550`) and a text (`00a7d5e0`), each `cdecl` (name, value): each answers a new
/// string.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_COUNT: u32 = 0x00a7_d510;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
/// The viewer-string array's `SetSize` (`0096ad30`) and `SetAt` (`0096ae90`, (index, address of
/// the string)).
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `NiSprintf` (`cdecl`: buffer, size, format, ...), the `char` allocation (`00aa1070`,
/// `cdecl`, size) and its free (`00aa10f0`, `cdecl`, pointer).
const NI_SPRINTF: u32 = 0x00a3_05b0;
const CHAR_ALLOCATE: u32 = 0x00aa_1070;
const CHAR_FREE: u32 = 0x00aa_10f0;
/// `"m_uiNumKeys"`, `"Time"`, `"Text"`, `"%s : %s"` and `"TextKey"`.
const NUM_KEYS_NAME_TEXT: u32 = 0x0109_7164;
const TIME_NAME_TEXT: u32 = 0x0109_7e74;
const TEXT_NAME_TEXT: u32 = 0x0109_8320;
const KEY_FORMAT_TEXT: u32 = 0x0109_8318;
const TEXT_KEY_NAME_TEXT: u32 = 0x0109_8310;
/// `NiStream`'s input (+0x24C) and output (+0x250) binary streams.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;

/// The low 16 bits of a word (a count the exe stores as a `u16`).
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
fn low_half(word: u32) -> u16 {
    word as u16
}

/// The byte count of an array of `count` text keys with its count word: `count * 8 + 4`, all
/// ones when either step overflows (the compiler's `SETO`/`SETC`, `NEG`, `OR`).
fn key_array_bytes(count: u32) -> u32 {
    count.saturating_mul(8).saturating_add(4)
}

/// Allocates `count` text keys from the memory manager with the count in the word before them,
/// each built by the text key's constructor at `00a46b50`; answers the keys, or null when the
/// allocation fails.
fn allocate_keys(e: &mut Engine, count: u32) -> u32 {
    let block = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, key_array_bytes(count)],
        )
        .u32();
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    e.call(
        VECTOR_CONSTRUCT,
        &args![block.wrapping_add(4), 8u32, count, 0x00a4_6b50u32],
    );
    block.wrapping_add(4)
}

/// Writes `size` bytes from `source` to the stream's output (`NiStream::m_pkOstr`): its
/// `m_pfnWrite` with the count word at `count` set to `size`, the bytes it answers added to
/// the output's position.
fn write_bytes(e: &mut Engine, stream: Ptr, source: u32, size: u32, count: u32) {
    let output = Ptr::<NiBinaryStream>::new(e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT)));
    let function = e.get(output, NiBinaryStream::m_pfnWrite);
    e.mem.set_u32(count, size);
    let done = e
        .call(function, &args![output, source, size, count, 1u32])
        .u32();
    let position = e.get(output, NiBinaryStream::m_uiAbsoluteCurrentPos);
    e.set(
        output,
        NiBinaryStream::m_uiAbsoluteCurrentPos,
        position.wrapping_add(done),
    );
}

/// The inlined `Add` of the viewer-string array (capacity +0x8, size +0xA, step +0xE): `text`
/// goes into the stack word at `slot`; a full array is grown to size + step first; then
/// `SetAt` stores the word's address at the old size.
fn append_string(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    let base = strings.addr();
    let index = u32::from(e.mem.u16(base.wrapping_add(10)));
    e.mem.set_u32(slot, text);
    if index >= u32::from(e.mem.u16(base.wrapping_add(8))) {
        let grow_by = u32::from(e.mem.u16(base.wrapping_add(14)));
        e.call(STRINGS_SET_SIZE, &args![strings, index + grow_by]);
    }
    e.call(STRINGS_SET_AT, &args![strings, index, slot]);
}

/// The inlined `strlen`: the bytes before the terminating 0.
fn string_length(e: &Engine, text: u32) -> u32 {
    let mut length = 0u32;
    while e.mem.u8(text.wrapping_add(length)) != 0 {
        length = length.wrapping_add(1);
    }
    length
}

// Typed from 00a46b10
/// `NiTextKeyExtraData::RegisterStreamables` (Xbox PDB; `thiscall`, the stream): false when
/// `NiExtraData::RegisterStreamables` says so; otherwise each key's own (`00a57850`) and true.
pub fn register_streamables(e: &mut Engine, this: Ptr<NiTextKeyExtraData>, stream: Ptr) -> bool {
    if !e
        .call(EXTRA_DATA_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let mut index = 0u32;
    while index < e.get(this, NiTextKeyExtraData::m_uiNumKeys) {
        let keys = e.get(this, NiTextKeyExtraData::m_pKeys);
        let key = keys.wrapping_add(index.wrapping_mul(8));
        e.call(TEXT_KEY_REGISTER_STREAMABLES, &args![key, stream]);
        index = index.wrapping_add(1);
    }
    true
}

// Typed from 00a46b50
/// `NiTextKey`'s default constructor (the one the key arrays are built with): the text the
/// empty fixed string (uncounted); the time is left as it is. Answers `this`.
pub fn text_key_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let empty = e.mem.u32(EMPTY_FIXED_STRING);
    e.mem.set_u32(this.addr().wrapping_add(4), empty);
    this
}

// Typed from 00a46b70
/// The creation function of `NiTextKeyExtraData`: allocates 0x14 bytes (`operator new`); when
/// that succeeds, the `NiExtraData` constructor, the class's vtable, no keys. Answers the
/// object, or null.
pub fn create(e: &mut Engine) -> Ptr<NiTextKeyExtraData> {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    e.call(EXTRA_DATA_CONSTRUCT, &args![block]);
    let this = Ptr::<NiTextKeyExtraData>::new(block);
    e.mem.set_u32(block, VTABLE);
    e.set(this, NiTextKeyExtraData::m_uiNumKeys, 0);
    e.set(this, NiTextKeyExtraData::m_pKeys, 0);
    this
}

// Typed from 00a46bb0
/// `NiTextKeyExtraData::IsEqual` (Xbox PDB; `thiscall`, the other object): false for no other
/// object or when `NiObject::IsEqual` says so; then the key counts equal and, key by key, the
/// times (`FUCOMPP`: a NaN is never equal) and the text handles equal.
pub fn is_equal(
    e: &mut Engine,
    this: Ptr<NiTextKeyExtraData>,
    other: Ptr<NiTextKeyExtraData>,
) -> bool {
    if other.is_null() || !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let count = e.get(this, NiTextKeyExtraData::m_uiNumKeys);
    if count != e.get(other, NiTextKeyExtraData::m_uiNumKeys) {
        return false;
    }
    if count == 0 {
        return true;
    }
    let theirs = e.get(other, NiTextKeyExtraData::m_pKeys);
    let mine = e.get(this, NiTextKeyExtraData::m_pKeys);
    for index in 0..count {
        let offset = index.wrapping_mul(8);
        let time = x87_load32(e.mem.u32(mine.wrapping_add(offset)));
        if !(x87_load32(e.mem.u32(theirs.wrapping_add(offset))) == time) {
            return false;
        }
        if e.mem.u32(mine.wrapping_add(offset).wrapping_add(4))
            != e.mem.u32(theirs.wrapping_add(offset).wrapping_add(4))
        {
            return false;
        }
    }
    true
}

// Typed from 00a46c20
/// The member copy: `NiExtraData`'s copy (`00a7b330`), the key count, and, when there are keys
/// and this object's `GetRTTI` (slot `+8`) is `NiTextKeyExtraData`'s, a new key array (as
/// `LoadBinary` makes one; null when the allocation fails) with each key's time copied and its
/// text assigned (`00a57890`); otherwise no keys.
pub fn copy_members(
    e: &mut Engine,
    this: Ptr<NiTextKeyExtraData>,
    clone: Ptr<NiTextKeyExtraData>,
    cloning_process: Ptr,
) {
    e.call(
        EXTRA_DATA_COPY_MEMBERS,
        &args![this, clone, cloning_process],
    );
    let count = e.get(this, NiTextKeyExtraData::m_uiNumKeys);
    e.set(clone, NiTextKeyExtraData::m_uiNumKeys, count);
    if e.get(this, NiTextKeyExtraData::m_uiNumKeys) == 0
        || e.vcall(this.addr(), SLOT_GET_RTTI, &args![]).u32() != RTTI
    {
        e.set(clone, NiTextKeyExtraData::m_pKeys, 0);
        return;
    }
    let count = e.get(this, NiTextKeyExtraData::m_uiNumKeys);
    let keys = allocate_keys(e, count);
    e.set(clone, NiTextKeyExtraData::m_pKeys, keys);
    let mut index = 0u32;
    while index < e.get(this, NiTextKeyExtraData::m_uiNumKeys) {
        let offset = index.wrapping_mul(8);
        let source = e
            .get(this, NiTextKeyExtraData::m_pKeys)
            .wrapping_add(offset);
        let target = e
            .get(clone, NiTextKeyExtraData::m_pKeys)
            .wrapping_add(offset);
        let time = x87_quiet_bits(e.mem.u32(source));
        e.mem.set_u32(target, time);
        let source = e.get(this, NiTextKeyExtraData::m_pKeys);
        let text = source.wrapping_add(offset).wrapping_add(4);
        let target = e
            .get(clone, NiTextKeyExtraData::m_pKeys)
            .wrapping_add(offset);
        e.call(TEXT_KEY_SET_TEXT, &args![target, text]);
        index = index.wrapping_add(1);
    }
}

// Typed from 00a46cf0
/// `NiTextKeyExtraData::SaveBinary` (Xbox PDB; `thiscall`, the stream):
/// `NiExtraData::SaveBinary`, the 4-byte key count (the count word being the stream
/// argument's own stack slot), then each key's `SaveBinary` (`00a57930`).
pub fn save_binary(e: &mut Engine, this: Ptr<NiTextKeyExtraData>, stream: Ptr) {
    e.call(EXTRA_DATA_SAVE_BINARY, &args![this, stream]);
    e.with_stack(4, |e, count| {
        write_bytes(
            e,
            stream,
            this.addr()
                .wrapping_add(NiTextKeyExtraData::m_uiNumKeys.off),
            4,
            count.addr(),
        );
    });
    let mut index = 0u32;
    while index < e.get(this, NiTextKeyExtraData::m_uiNumKeys) {
        let keys = e.get(this, NiTextKeyExtraData::m_pKeys);
        let key = keys.wrapping_add(index.wrapping_mul(8));
        e.call(TEXT_KEY_SAVE_BINARY, &args![key, stream]);
        index = index.wrapping_add(1);
    }
}

// Typed from 00a46d50
/// The destructor body: stores the class's vtable; when there are keys, runs each key's
/// destructor (`00a57870`), last first, for the count in the word before them, and gives the
/// block back to the memory manager; then the `NiExtraData` destructor body (`00a7b300`).
pub fn destruct(e: &mut Engine, this: Ptr<NiTextKeyExtraData>) {
    e.mem.set_u32(this.addr(), VTABLE);
    let keys = e.get(this, NiTextKeyExtraData::m_pKeys);
    if keys != 0 {
        let count = e.mem.u32(keys.wrapping_sub(4));
        let mut key = keys.wrapping_add(count.wrapping_mul(8));
        let mut remaining = count.wrapping_sub(1) as i32;
        while remaining >= 0 {
            key = key.wrapping_sub(8);
            e.call(TEXT_KEY_DESTRUCT, &args![key]);
            remaining = remaining.wrapping_sub(1);
        }
        e.call(
            MEMORY_DEALLOCATE,
            &args![MEMORY_MANAGER, keys.wrapping_sub(4)],
        );
    }
    e.call(EXTRA_DATA_DESTRUCT, &args![this]);
}

// Typed from 00a46da0
/// `NiTextKeyExtraData::CreateClone` (Xbox PDB): a new object (0x14 bytes, `operator new`,
/// built as `00a46b70` builds one; null when the allocation fails) given this one's members
/// (`00a46c20`, which runs on null too). Answers the clone.
pub fn create_clone(
    e: &mut Engine,
    this: Ptr<NiTextKeyExtraData>,
    cloning_process: Ptr,
) -> Ptr<NiTextKeyExtraData> {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block != 0 {
        e.call(EXTRA_DATA_CONSTRUCT, &args![block]);
        e.mem.set_u32(block, VTABLE);
        e.mem.set_u32(block.wrapping_add(0xc), 0);
        e.mem.set_u32(block.wrapping_add(0x10), 0);
    }
    e.call(0x00a4_6c20, &args![this, block, cloning_process]);
    Ptr::new(block)
}

// Typed from 00a46e00
/// `NiTextKeyExtraData::LoadBinary` (Xbox PDB): `NiExtraData::LoadBinary`, then a 4-byte key
/// count; when it is not 0, a key array from the memory manager (`count * 8 + 4` bytes,
/// saturating; the count in its first word, each key built by `00a46b50`; null when the
/// allocation fails), each key read by `NiTextKey::LoadBinary`, and the count and keys
/// stored. A count of 0 leaves the fields as they are.
pub fn load_binary(e: &mut Engine, this: Ptr<NiTextKeyExtraData>, stream: Ptr) {
    e.call(EXTRA_DATA_LOAD_BINARY, &args![this, stream]);
    let count = e.with_stack(8, |e, slots| {
        let count_word = slots.addr();
        let byte_count = slots.addr().wrapping_add(4);
        let input = Ptr::<NiBinaryStream>::new(e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT)));
        let function = e.get(input, NiBinaryStream::m_pfnRead);
        e.mem.set_u32(byte_count, 4);
        let done = e
            .call(function, &args![input, count_word, 4u32, byte_count, 1u32])
            .u32();
        let position = e.get(input, NiBinaryStream::m_uiAbsoluteCurrentPos);
        e.set(
            input,
            NiBinaryStream::m_uiAbsoluteCurrentPos,
            position.wrapping_add(done),
        );
        e.mem.u32(count_word)
    });
    if count == 0 {
        return;
    }
    let keys = allocate_keys(e, count);
    let mut key = keys;
    for _ in 0..count {
        e.call(TEXT_KEY_LOAD_BINARY, &args![key, stream]);
        key = key.wrapping_add(8);
    }
    e.set(this, NiTextKeyExtraData::m_uiNumKeys, count);
    e.set(this, NiTextKeyExtraData::m_pKeys, keys);
}

// Typed from 00a46ed0
/// `NiTextKeyExtraData::_scalar_deleting_destructor_` (Xbox PDB): the destructor body
/// (`00a46d50`) and, when bit 0 of `flags` is set, the sized delete of 0x14 bytes. Answers
/// `this`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiTextKeyExtraData>,
    flags: u32,
) -> Ptr<NiTextKeyExtraData> {
    e.call(0x00a4_6d50, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a46ef0
/// `NiTextKeyExtraData::GetViewerStrings` (Xbox PDB; `thiscall`, the viewer-string array):
/// `NiExtraData::GetViewerStrings`, the class name (the first word of the `NiRTTI` record at
/// `011f3f28`) and `"m_uiNumKeys"` with the count appended (`SetAt`); then for each key a
/// `"Time"` string of its time (through the x87 stack) and a `"Text"` string of its text are
/// joined as `"%s : %s"` (`NiSprintf` into a buffer of both lengths plus 4, `00aa1070`), a
/// `"TextKey"` string of that is stored at the array's size by the inlined `SetAt` (the size
/// grows past the index and the count of non-null entries follows the stored and replaced
/// pointers), and the three temporary strings are freed (`00aa10f0`).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiTextKeyExtraData>, strings: Ptr) {
    let s = strings.addr();
    e.call(EXTRA_DATA_GET_VIEWER_STRINGS, &args![this, strings]);
    // The strings argument's own stack slot holds each string, then the key index.
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
        append_string(e, strings, slot, text);
        let count = e.get(this, NiTextKeyExtraData::m_uiNumKeys);
        let text = e
            .call(
                NI_GET_VIEWER_STRING_COUNT,
                &args![NUM_KEYS_NAME_TEXT, count],
            )
            .u32();
        append_string(e, strings, slot, text);
    });
    let mut index = 0u32;
    while index < e.get(this, NiTextKeyExtraData::m_uiNumKeys) {
        let keys = e.get(this, NiTextKeyExtraData::m_pKeys);
        let time = x87_quiet_bits(e.mem.u32(keys.wrapping_add(index.wrapping_mul(8))));
        let time_text = e
            .call(NI_GET_VIEWER_STRING_FLOAT, &args![TIME_NAME_TEXT, time])
            .u32();
        let keys = e.get(this, NiTextKeyExtraData::m_pKeys);
        let key_text = e
            .mem
            .u32(keys.wrapping_add(index.wrapping_mul(8)).wrapping_add(4));
        let text_text = e
            .call(NI_GET_VIEWER_STRING_TEXT, &args![TEXT_NAME_TEXT, key_text])
            .u32();
        let size = string_length(e, text_text)
            .wrapping_add(string_length(e, time_text))
            .wrapping_add(4);
        let buffer = e.call(CHAR_ALLOCATE, &args![size]).u32();
        e.call(
            NI_SPRINTF,
            &args![buffer, size, KEY_FORMAT_TEXT, time_text, text_text],
        );
        let entry = e
            .call(
                NI_GET_VIEWER_STRING_TEXT,
                &args![TEXT_KEY_NAME_TEXT, buffer],
            )
            .u32();
        let at = u32::from(e.mem.u16(s.wrapping_add(0xa)));
        if at >= u32::from(e.mem.u16(s.wrapping_add(8))) {
            let step = u32::from(e.mem.u16(s.wrapping_add(0xe)));
            e.call(STRINGS_SET_SIZE, &args![strings, step + at]);
        }
        let array = e.mem.u32(s.wrapping_add(4));
        let held = e.mem.u16(s.wrapping_add(0xc));
        if at >= u32::from(e.mem.u16(s.wrapping_add(0xa))) {
            e.mem
                .set_u16(s.wrapping_add(0xa), low_half(at.wrapping_add(1)));
            if entry != 0 {
                e.mem.set_u16(s.wrapping_add(0xc), held.wrapping_add(1));
            }
        } else {
            let old = e.mem.u32(array.wrapping_add(at.wrapping_mul(4)));
            if entry != 0 {
                if old == 0 {
                    e.mem.set_u16(s.wrapping_add(0xc), held.wrapping_add(1));
                }
            } else if old != 0 {
                e.mem
                    .set_u16(s.wrapping_add(0xc), held.wrapping_add(0xffff));
            }
        }
        let array = e.mem.u32(s.wrapping_add(4));
        e.mem.set_u32(array.wrapping_add(at.wrapping_mul(4)), entry);
        e.call(CHAR_FREE, &args![time_text]);
        e.call(CHAR_FREE, &args![text_text]);
        e.call(CHAR_FREE, &args![buffer]);
        index = index.wrapping_add(1);
    }
}
