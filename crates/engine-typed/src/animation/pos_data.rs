//! `NiPosData` (an Xbox PDB NiAnimation source unit): the position keys a point3 or path
//! interpolator reads, held as a `NiObject` (0x18 bytes: key count +0x08, keys +0x0C, key type
//! +0x10, key size byte +0x14). Its create function, the key replacement (with and without
//! deleting the old keys), binary load and save, the destructor, the start and end keys'
//! guarantee, equality, the sequence copy and the viewer strings.
//!
//! The per-key-type tables in `.data` (key sizes, and the functions that create, load, delete,
//! compare and save the keys) are read at their addresses, and the functions they hold are called
//! by address. No float maths of its own: the times are only moved through the x87 (a signalling
//! NaN quieted) into the calls that take them. Runs on both threads.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

/// `NiPosData`'s fields (Xbox PDB): the key count, the keys, the key type and the key size byte.
const KEY_COUNT: u32 = 0x08;
const KEYS: u32 = 0x0c;
const KEY_TYPE: u32 = 0x10;
const KEY_SIZE: u32 = 0x14;
/// The object's size, the vtable the constructor and destructor store, and the class's `NiRTTI`
/// record (its first word the class name).
const OBJECT_SIZE: u32 = 0x18;
const VTABLE: u32 = 0x0109_717c;
const RTTI: u32 = 0x011f_3f68;
/// The per-key-type tables in `.data`: the key sizes (one byte each) and the functions that
/// create, load, delete, compare and save the keys (one word each).
const KEY_SIZES: u32 = 0x011f_375e;
const KEY_CREATORS: u32 = 0x011f_3dc8;
const KEY_LOADERS: u32 = 0x011f_3798;
const KEY_DELETERS: u32 = 0x011f_38b8;
const KEY_COMPARERS: u32 = 0x011f_3af8;
const KEY_SAVERS: u32 = 0x011f_3a68;
/// `NiNew` (`00aa13e0`), the `NiObject` constructor, destructor and members (`00a5d3a0`,
/// `00a5d3d0`, `00a5d610`, `00a5d470`, `00a5d510`, `00a5d6e0`), and the base `SaveBinary`
/// (`00a89af0`).
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const NI_OBJECT_CREATE_DEEP_COPY: u32 = 0x00a5_d510;
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const NI_OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
/// `NiAnimationKey`'s common functions: `GuaranteeKeyAtStartAndEnd` (`00a3d930`) and
/// `CopySequence` (`00a3d630`).
const GUARANTEE_KEY_AT_START_AND_END: u32 = 0x00a3_d930;
const COPY_SEQUENCE: u32 = 0x00a3_d630;
/// `InterlockedIncrement` and `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The stream's input (+0x24C: read function at +8, position at +4) and output (+0x250: write
/// function at +0xC, position at +4).
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
/// `NiGetViewerString` (`00a7d330`) and its count overload (`00a7d510`), the viewer-string
/// array's `SetSize` (`0096ad30`) and `SetAt` (`0096ae90`), and `"m_uiNumKeys"`.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_COUNT: u32 = 0x00a7_d510;
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const NUM_KEYS_NAME_TEXT: u32 = 0x0109_7164;

/// The function of a per-key-type table for `key_type`.
fn table_function(e: &Engine, table: u32, key_type: u32) -> u32 {
    e.mem.u32(table.wrapping_add(key_type.wrapping_mul(4)))
}

/// The key size of `key_type`, from the size table.
fn key_size(e: &Engine, key_type: u32) -> u8 {
    e.mem.u8(KEY_SIZES.wrapping_add(key_type))
}

/// Deletes the keys at +0xC (when there are any) through the deleter of the type at +0x10.
fn delete_keys(e: &mut Engine, this: u32) {
    let keys = e.mem.u32(this.wrapping_add(KEYS));
    if keys == 0 {
        return;
    }
    let key_type = e.mem.u32(this.wrapping_add(KEY_TYPE));
    let deleter = table_function(e, KEY_DELETERS, key_type);
    e.call(deleter, &args![keys]);
}

/// Reads a 4-byte word from the stream's input into `destination`, the byte-count word at
/// `count` set to 4 first, and advances the position.
fn read_word(e: &mut Engine, stream: u32, destination: u32, count: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(8));
    e.mem.set_u32(count, 4);
    let done = e
        .call(read, &args![input, destination, 4u32, count, 1u32])
        .u32();
    let position = e.mem.u32(input.wrapping_add(4)).wrapping_add(done);
    e.mem.set_u32(input.wrapping_add(4), position);
}

/// Writes a 4-byte word to the stream's output from `source`, the byte-count word at `count` set
/// to 4 first, and advances the position.
fn write_word(e: &mut Engine, stream: u32, source: u32, count: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(0xc));
    e.mem.set_u32(count, 4);
    let done = e
        .call(write, &args![output, source, 4u32, count, 1u32])
        .u32();
    let position = e.mem.u32(output.wrapping_add(4)).wrapping_add(done);
    e.mem.set_u32(output.wrapping_add(4), position);
}

/// Releases a counted object (count at +4; its vtable's delete slot, +4, at zero).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

/// Appends `text` to a viewer-string array as the exe's inlined `Add` does: the text into the
/// stack word at `slot`; a full array (its 16-bit size at +0xA reached the capacity at +8) grown
/// to the size plus the step (+0xE) first; then stored at the old size through that word.
fn add_viewer_string(e: &mut Engine, strings: u32, slot: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    e.mem.set_u32(slot, text);
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(STRINGS_SET_SIZE, &args![strings, step.wrapping_add(size)]);
    }
    e.call(STRINGS_SET_AT, &args![strings, size, slot]);
}

// Typed from 00a49020
/// The class's create function (no engine-map name; read from the bytes): allocates 0x18 bytes,
/// runs the `NiObject` constructor, clears the key fields and stores the vtable; null when the
/// allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return Ptr::new(0);
    }
    e.call(NI_OBJECT_CONSTRUCT, &args![object]);
    e.mem.set_u32(object.wrapping_add(KEY_COUNT), 0);
    e.mem.set_u32(object.wrapping_add(KEYS), 0);
    e.mem.set_u32(object.wrapping_add(KEY_TYPE), 0);
    e.mem.set_u8(object.wrapping_add(KEY_SIZE), 0);
    e.mem.set_u32(object, VTABLE);
    Ptr::new(object)
}

// Typed from 00a490e0
/// `NiPosData::ReplaceAnim` (Xbox PDB name in the engine map; `thiscall`, (keys, count, key
/// type), `RET 0xC`): deletes the old keys, then takes `keys` (`count` of the type, with that
/// type's key size) when both are non-zero, otherwise clears all four fields.
pub fn replace_anim(e: &mut Engine, this: Ptr, keys: u32, count: u32, key_type: u32) {
    let at = this.addr();
    delete_keys(e, at);
    if keys != 0 && count != 0 {
        let size = key_size(e, key_type);
        e.mem.set_u32(at.wrapping_add(KEYS), keys);
        e.mem.set_u8(at.wrapping_add(KEY_SIZE), size);
        e.mem.set_u32(at.wrapping_add(KEY_COUNT), count);
        e.mem.set_u32(at.wrapping_add(KEY_TYPE), key_type);
        return;
    }
    e.mem.set_u32(at.wrapping_add(KEY_COUNT), 0);
    e.mem.set_u32(at.wrapping_add(KEYS), 0);
    e.mem.set_u32(at.wrapping_add(KEY_TYPE), 0);
    e.mem.set_u8(at.wrapping_add(KEY_SIZE), 0);
}

// Typed from 00a49240
/// `NiPosData::LoadBinary` (Xbox PDB name in the engine map; `thiscall`, the stream):
/// `NiObject::LoadBinary`, then the key count (read into the stream argument's own stack word)
/// and, for a non-zero count, the key type, the type's key size (+0x14), new keys from the type's
/// creator, loaded by the type's loader, handed to [`replace_anim`].
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_OBJECT_LOAD_BINARY, &args![this, stream]);
    let at = this.addr();
    let stream = stream.addr();
    // The locals: the byte-count word (+0), the key type (+4), the key count (+8).
    e.with_stack(0xc, |e, locals| {
        let size_word = locals.addr();
        let type_word = size_word.wrapping_add(4);
        let count_word = size_word.wrapping_add(8);
        read_word(e, stream, count_word, size_word);
        let count = e.mem.u32(count_word);
        if count == 0 {
            return;
        }
        read_word(e, stream, type_word, size_word);
        let key_type = e.mem.u32(type_word);
        let size = key_size(e, key_type);
        e.mem.set_u8(at.wrapping_add(KEY_SIZE), size);
        let creator = table_function(e, KEY_CREATORS, key_type);
        let keys = e.call(creator, &args![stream, count]).u32();
        let size = u32::from(e.mem.u8(at.wrapping_add(KEY_SIZE)));
        let loader = table_function(e, KEY_LOADERS, key_type);
        e.call(loader, &args![keys, count, size]);
        replace_anim(e, this, keys, count, key_type);
    });
}

// Typed from 00a48fb0
/// The `NiPosData` destructor (no engine-map name; `thiscall`): stores the vtable, deletes the
/// keys and ends in the `NiObject` destructor (a tail jump; its `EAX` is returned).
pub fn destructor(e: &mut Engine, this: Ptr) -> u32 {
    let at = this.addr();
    e.mem.set_u32(at, VTABLE);
    delete_keys(e, at);
    e.call(NI_OBJECT_DESTRUCT, &args![this]).u32()
}

// Typed from 00a48f70
/// `NiPosData::GuaranteeKeysAtStartAndEnd` (Xbox PDB; `thiscall`, (start, end), `RET 8`):
/// `NiAnimationKey::GuaranteeKeyAtStartAndEnd` (key content 1, this data's type) on a local copy
/// of the keys pointer and on the key count in place; the local then becomes the keys. Both
/// times are moved through the x87 first (a signalling NaN quieted).
pub fn guarantee_keys_at_start_and_end(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let at = this.addr();
    let start = x87_quiet_bits(start.to_bits());
    let end = x87_quiet_bits(end.to_bits());
    e.with_stack(4, |e, local| {
        let local = local.addr();
        let keys = e.mem.u32(at.wrapping_add(KEYS));
        e.mem.set_u32(local, keys);
        let key_type = e.mem.u32(at.wrapping_add(KEY_TYPE));
        e.call(
            GUARANTEE_KEY_AT_START_AND_END,
            &args![
                1u32,
                key_type,
                local,
                at.wrapping_add(KEY_COUNT),
                start,
                end
            ],
        );
        let keys = e.mem.u32(local);
        e.mem.set_u32(at.wrapping_add(KEYS), keys);
    });
}

// Typed from 00a48fe0
/// `NiPosData::ReplaceAnim` without deleting the old keys (no engine-map name; `thiscall`,
/// (keys, count, key type), `RET 0xC`): with both `keys` and `count` non-zero they are taken with
/// the type and its key size, otherwise all four fields are cleared.
pub fn set_anim_keys(e: &mut Engine, this: Ptr, keys: u32, count: u32, key_type: u32) {
    let at = this.addr();
    if keys != 0 && count != 0 {
        let size = key_size(e, key_type);
        e.mem.set_u32(at.wrapping_add(KEYS), keys);
        e.mem.set_u32(at.wrapping_add(KEY_COUNT), count);
        e.mem.set_u8(at.wrapping_add(KEY_SIZE), size);
        e.mem.set_u32(at.wrapping_add(KEY_TYPE), key_type);
        return;
    }
    e.mem.set_u32(at.wrapping_add(KEY_COUNT), 0);
    e.mem.set_u32(at.wrapping_add(KEYS), 0);
    e.mem.set_u8(at.wrapping_add(KEY_SIZE), 0);
    e.mem.set_u32(at.wrapping_add(KEY_TYPE), 0);
}

// Typed from 00a49060
/// `NiPosData::IsEqual` (Xbox PDB; `thiscall`, the other object): `NiObject::IsEqual`, the key
/// counts, types and sizes equal, then each pair of keys equal by the key type's compare function.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(NI_OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let (at, theirs_at) = (this.addr(), other.addr());
    if e.mem.u32(at.wrapping_add(KEY_COUNT)) != e.mem.u32(theirs_at.wrapping_add(KEY_COUNT))
        || e.mem.u32(at.wrapping_add(KEY_TYPE)) != e.mem.u32(theirs_at.wrapping_add(KEY_TYPE))
        || e.mem.u8(at.wrapping_add(KEY_SIZE)) != e.mem.u8(theirs_at.wrapping_add(KEY_SIZE))
    {
        return false;
    }
    let key_type = e.mem.u32(at.wrapping_add(KEY_TYPE));
    let compare = table_function(e, KEY_COMPARERS, key_type);
    let mut index = 0u32;
    while index < e.mem.u32(at.wrapping_add(KEY_COUNT)) {
        let offset = u32::from(e.mem.u8(at.wrapping_add(KEY_SIZE))).wrapping_mul(index);
        let theirs = e.mem.u32(theirs_at.wrapping_add(KEYS)).wrapping_add(offset);
        let mine = e.mem.u32(at.wrapping_add(KEYS)).wrapping_add(offset);
        if !e.call(compare, &args![mine, theirs]).bool() {
            return false;
        }
        index += 1;
    }
    true
}

// Typed from 00a49140
/// `NiPosData::GetSequenceData` (Xbox PDB; `thiscall`, (start, end, address of the result's
/// smart pointer), `RET 0xC`): a deep copy (`NiObject::CreateDeepCopy` into a local smart
/// pointer, then held in a counted temporary); with keys, `NiAnimationKey::CopySequence` (key
/// content 1) of this data's keys between the times gives the copy's keys ([`replace_anim`] run
/// on the copy, null or not); the copy is assigned (counted) to the result's pointer, then the
/// temporary and the local are released. Both times are moved through the x87 first.
pub fn get_sequence_data(e: &mut Engine, this: Ptr, start: f32, end: f32, result: Ptr) {
    let at = this.addr();
    let result = result.addr();
    let start = x87_quiet_bits(start.to_bits());
    let end = x87_quiet_bits(end.to_bits());
    // The locals: the deep copy's smart pointer (+0), the new count (+4), the new keys (+8).
    e.with_stack(0xc, |e, locals| {
        let copy_slot = locals.addr();
        let count_slot = copy_slot.wrapping_add(4);
        let keys_slot = copy_slot.wrapping_add(8);
        e.mem.set_u32(copy_slot, 0);
        e.call(NI_OBJECT_CREATE_DEEP_COPY, &args![this, copy_slot]);
        let copy = e.mem.u32(copy_slot);
        if copy != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![copy.wrapping_add(4)]);
        }
        let count = e.mem.u32(at.wrapping_add(KEY_COUNT));
        if count != 0 {
            e.mem.set_u32(keys_slot, 0);
            e.mem.set_u32(count_slot, 0);
            let keys = e.mem.u32(at.wrapping_add(KEYS));
            let key_type = e.mem.u32(at.wrapping_add(KEY_TYPE));
            e.call(
                COPY_SEQUENCE,
                &args![1u32, key_type, keys, count, start, end, keys_slot, count_slot],
            );
            let key_type = e.mem.u32(at.wrapping_add(KEY_TYPE));
            let new_count = e.mem.u32(count_slot);
            let new_keys = e.mem.u32(keys_slot);
            replace_anim(e, Ptr::new(copy), new_keys, new_count, key_type);
        }
        let old = e.mem.u32(result);
        if old != copy {
            if old != 0 {
                release(e, old);
            }
            e.mem.set_u32(result, copy);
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

// Typed from 00a49300
/// `NiPosData::SaveBinary` (Xbox PDB; `thiscall`, the stream): the base `SaveBinary`
/// (`00a89af0`), the key count (4 bytes); for a non-zero count the key type (4 bytes) and the
/// keys by the type's saver. The byte-count word is the stream argument's own stack slot.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(NI_OBJECT_SAVE_BINARY, &args![this, stream]);
    let at = this.addr();
    e.with_stack(4, |e, count| {
        let count = count.addr();
        write_word(e, stream, at.wrapping_add(KEY_COUNT), count);
        if e.mem.u32(at.wrapping_add(KEY_COUNT)) == 0 {
            return;
        }
        write_word(e, stream, at.wrapping_add(KEY_TYPE), count);
        let keys_count = e.mem.u32(at.wrapping_add(KEY_COUNT));
        let keys = e.mem.u32(at.wrapping_add(KEYS));
        let key_type = e.mem.u32(at.wrapping_add(KEY_TYPE));
        let saver = table_function(e, KEY_SAVERS, key_type);
        e.call(saver, &args![stream, keys, keys_count]);
    });
}

// Typed from 00a49380
/// `NiPosData::GetViewerStrings` (Xbox PDB; `thiscall`, the viewer-string array):
/// `NiObject::GetViewerStrings`, then the class name (the first word of the `NiRTTI` record at
/// `011f3f68`) and `"m_uiNumKeys"` with the key count appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    e.call(NI_OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    let at = this.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.mem.u32(RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
        add_viewer_string(e, strings, slot, text);
        let count = e.mem.u32(at.wrapping_add(KEY_COUNT));
        let text = e
            .call(
                NI_GET_VIEWER_STRING_COUNT,
                &args![NUM_KEYS_NAME_TEXT, count],
            )
            .u32();
        add_viewer_string(e, strings, slot, text);
    });
}
