//! `NiTransformData` (Xbox PDB, 0x2c bytes): a `NiObject` holding the rotation, position and scale
//! animation key lists, each a count, key type, key size and keys. This is the object itself: its
//! creation and destruction, the key lists' replacement (with and without deleting the old ones),
//! the keys' range copies (`GuaranteeKeysAtStartAndEnd`, `GetSequenceData`), the NIF load and save
//! of the lists, the equality test and the viewer strings.
//!
//! Fields as the code reads them (Xbox PDB): rotation keys (count `u16` +8, type +0x10, size byte
//! +0x1c, keys +0x20), position (+0xa, +0x14, +0x1d, +0x24) and scale (+0xc, +0x18, +0x1e, +0x28).
//!
//! **Floats.** There is no float arithmetic: times are copied and passed on. A time moved through
//! the x87 stores a signalling NaN quieted ([`x87_quiet_bits`]) where the exe loads it.

use super::animation_key;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::sync_direct::{interlocked_decrement, interlocked_increment};
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiTransformData`'s fields.
const ROT_COUNT: u32 = 0x8;
const POS_COUNT: u32 = 0xa;
const SCALE_COUNT: u32 = 0xc;
const ROT_TYPE: u32 = 0x10;
const POS_TYPE: u32 = 0x14;
const SCALE_TYPE: u32 = 0x18;
const ROT_SIZE: u32 = 0x1c;
const POS_SIZE: u32 = 0x1d;
const SCALE_SIZE: u32 = 0x1e;
const ROT_KEYS: u32 = 0x20;
const POS_KEYS: u32 = 0x24;
const SCALE_KEYS: u32 = 0x28;
/// The object's size and its vtable.
const OBJECT_SIZE: u32 = 0x2c;
const VTABLE: u32 = 0x0109_9004;
/// `NiTransformData::ms_RTTI` (the class's `NiRTTI` record).
const RTTI: u32 = 0x011f_3fbc;
/// The rotation key type whose keys are three axis key lists (Euler keys).
const EULER_KEYS: u32 = 4;

/// `operator new` (`cdecl`, the size) and the sized delete (`cdecl`, (block, size)).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
/// `NiObject`'s constructor and destructor body (`thiscall`, no stack words), its `LoadBinary`
/// (`thiscall`, the stream), `IsEqual`, `CreateDeepCopy` (the `NiPointer` slot to fill) and
/// `GetViewerStrings`; the base `SaveBinary` this class calls.
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_CREATE_DEEP_COPY: u32 = 0x00a5_d510;
const OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const BASE_SAVE_BINARY: u32 = 0x00a8_9af0;
/// `00a29ad0` (`thiscall` on the keys): what the rotation keys of type 4 go through before they
/// are deleted.
const EULER_KEYS_RELEASE: u32 = 0x00a2_9ad0;
/// `00a29680` (`cdecl`, the message): the warning the loader gives for more than 65535 keys.
const WARNING: u32 = 0x00a2_9680;
/// The animation key function tables, one word per key type: the delete functions (`cdecl`, the
/// keys) of the rotation (`011f38d0`), position (`011f38b8`) and scale (`011f38a0`) keys; the
/// create functions (`cdecl`, (stream, count), answer the keys) at `011f3de0`, `011f3dc8` and
/// `011f3db0`; the load functions (`cdecl`, (keys, count, size)) at `011f37b0`, `011f3798` and
/// `011f3780`; the equal functions (`cdecl`, two keys) at `011f3b10`, `011f3af8` and `011f3ae0`;
/// the save functions (`cdecl`, (stream, keys, count)) at `011f3a80`, `011f3a68` and `011f3a50`;
/// and the key size bytes at `011f3764`, `011f375e` and `011f3758`.
const ROT_DELETE: u32 = 0x011f_38d0;
const POS_DELETE: u32 = 0x011f_38b8;
const SCALE_DELETE: u32 = 0x011f_38a0;
const ROT_CREATE: u32 = 0x011f_3de0;
const POS_CREATE: u32 = 0x011f_3dc8;
const SCALE_CREATE: u32 = 0x011f_3db0;
const ROT_LOAD: u32 = 0x011f_37b0;
const POS_LOAD: u32 = 0x011f_3798;
const SCALE_LOAD: u32 = 0x011f_3780;
const ROT_EQUAL: u32 = 0x011f_3b10;
const POS_EQUAL: u32 = 0x011f_3af8;
const SCALE_EQUAL: u32 = 0x011f_3ae0;
const ROT_SAVE: u32 = 0x011f_3a80;
const POS_SAVE: u32 = 0x011f_3a68;
const SCALE_SAVE: u32 = 0x011f_3a50;
const ROT_SIZE_BY_TYPE: u32 = 0x011f_3764;
const POS_SIZE_BY_TYPE: u32 = 0x011f_375e;
const SCALE_SIZE_BY_TYPE: u32 = 0x011f_3758;
/// The warning messages `"Transform data loading has more than 65535 rotation keys!"`
/// (`01099104`), `"... position keys!"` (`010990c8`) and `"... scale keys!"` (`01099090`).
const TOO_MANY_ROTATION_KEYS: u32 = 0x0109_9104;
const TOO_MANY_POSITION_KEYS: u32 = 0x0109_90c8;
const TOO_MANY_SCALE_KEYS: u32 = 0x0109_9090;
/// `NiStream`'s input and output binary streams, and `NiBinaryStream`'s position, read function
/// and write function.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_POSITION: u32 = 0x4;
const BINARY_READ: u32 = 0x8;
const BINARY_WRITE: u32 = 0xc;
/// `NiGetViewerString` (`cdecl`, the text) and its `(name, unsigned short)` overload, and the
/// viewer-string array's grow (`thiscall`, the new size) and set (`thiscall`, (index, &text)).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_USHORT: u32 = 0x00a7_d490;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The viewer-string names `"m_usNumRotKeys"` (`01099164`), `"m_usNumPosKeys"` (`01099154`) and
/// `"m_usNumScaleKeys"` (`01099140`).
const NAME_ROT_KEYS: u32 = 0x0109_9164;
const NAME_POS_KEYS: u32 = 0x0109_9154;
const NAME_SCALE_KEYS: u32 = 0x0109_9140;

/// An address plus an offset.
#[inline(always)]
fn at(this: Ptr, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}

/// The low 16 bits of a count (the exe keeps key counts as `u16`).
#[allow(clippy::cast_possible_truncation)] // the exe's 16-bit store of a count.
fn low16(value: u32) -> u16 {
    value as u16
}

/// One key list: where its count (`u16`), type, key size (byte) and keys are, and the size table
/// the key type indexes.
struct Channel {
    content: u32,
    count: u32,
    kind: u32,
    size: u32,
    keys: u32,
    size_by_type: u32,
}

/// The lists in the order the class's functions visit them: rotation, position, scale.
const CHANNELS: [Channel; 3] = [
    Channel {
        content: 2,
        count: ROT_COUNT,
        kind: ROT_TYPE,
        size: ROT_SIZE,
        keys: ROT_KEYS,
        size_by_type: ROT_SIZE_BY_TYPE,
    },
    Channel {
        content: 1,
        count: POS_COUNT,
        kind: POS_TYPE,
        size: POS_SIZE,
        keys: POS_KEYS,
        size_by_type: POS_SIZE_BY_TYPE,
    },
    Channel {
        content: 0,
        count: SCALE_COUNT,
        kind: SCALE_TYPE,
        size: SCALE_SIZE,
        keys: SCALE_KEYS,
        size_by_type: SCALE_SIZE_BY_TYPE,
    },
];

/// The key list replacement a channel's keys go through: (this, keys, count, type).
type Replace = fn(&mut Engine, Ptr, u32, u32, u32);
const REPLACES: [Replace; 3] = [set_rotation_keys, set_position_keys, set_scale_keys];

/// Deletes the rotation keys through the delete function of their type (keys of type 4 first
/// through `00a29ad0`), when there are keys.
fn delete_rotation_keys(e: &mut Engine, this: Ptr) {
    let keys = e.mem.u32(at(this, ROT_KEYS));
    if keys == 0 {
        return;
    }
    if e.mem.u32(at(this, ROT_TYPE)) == EULER_KEYS {
        e.call(EULER_KEYS_RELEASE, &args![keys]);
    }
    let kind = e.mem.u32(at(this, ROT_TYPE));
    let delete = e.mem.u32(ROT_DELETE.wrapping_add(kind.wrapping_mul(4)));
    e.call(delete, &args![keys]);
}

/// Deletes the keys of one list through the delete function of their type, when there are keys.
fn delete_keys(e: &mut Engine, this: Ptr, channel: &Channel, delete_table: u32) {
    let keys = e.mem.u32(at(this, channel.keys));
    if keys == 0 {
        return;
    }
    let kind = e.mem.u32(at(this, channel.kind));
    let delete = e.mem.u32(delete_table.wrapping_add(kind.wrapping_mul(4)));
    e.call(delete, &args![keys]);
}

/// Takes a list's keys (or empties it): when `keys` and `count` are both non-zero, the count's low
/// 16 bits, the keys, the type and that type's key size; otherwise all four fields zero.
fn take_keys(e: &mut Engine, this: Ptr, channel: &Channel, keys: u32, count: u32, kind: u32) {
    if keys != 0 && count != 0 {
        e.mem.set_u16(at(this, channel.count), low16(count));
        e.mem.set_u32(at(this, channel.keys), keys);
        e.mem.set_u32(at(this, channel.kind), kind);
        let size = e.mem.u8(kind.wrapping_add(channel.size_by_type));
        e.mem.set_u8(at(this, channel.size), size);
    } else {
        e.mem.set_u16(at(this, channel.count), 0);
        e.mem.set_u32(at(this, channel.keys), 0);
        e.mem.set_u32(at(this, channel.kind), 0);
        e.mem.set_u8(at(this, channel.size), 0);
    }
}

/// Releases a counted object (`NiPointer`): its count at +4 decremented, and its slot +4 run when
/// the count reaches 0.
fn release(e: &mut Engine, object: u32) {
    if object != 0 && interlocked_decrement(e, object.wrapping_add(4)) == 0 {
        e.vcall(object, 4, &args![]);
    }
}

// Typed from 00a4df40
/// `NiTransformData::GuaranteeKeysAtStartAndEnd` (Xbox PDB; `thiscall`, (begin, end)): for each key
/// list that has keys (rotation, position, scale), `NiAnimationKey::GuaranteeKeyAtStartAndEnd`
/// ([`animation_key::guarantee_key_at_start_and_end`]) with the list's content (2, 1, 0), type,
/// keys and count in two stack words and the times; the keys and the count's low 16 bits it
/// leaves there are stored back. The times are moved through the x87 (a signalling NaN quieted).
pub fn guarantee_keys_at_start_and_end(e: &mut Engine, this: Ptr, begin: f32, end: f32) {
    let begin = f32::from_bits(x87_quiet_bits(begin.to_bits()));
    let end = f32::from_bits(x87_quiet_bits(end.to_bits()));
    // The stack locals: the count (ESP-8) and the keys (ESP-4).
    e.with_stack(8, |e, locals| {
        let count_word = locals.addr();
        let keys_word = count_word + 4;
        for channel in &CHANNELS {
            let count = e.mem.u16(at(this, channel.count));
            if count == 0 {
                continue;
            }
            let keys = e.mem.u32(at(this, channel.keys));
            e.mem.set_u32(count_word, u32::from(count));
            e.mem.set_u32(keys_word, keys);
            let kind = e.mem.u32(at(this, channel.kind));
            typed_call!(
                FAMILY,
                0x00a3_d930,
                animation_key::guarantee_key_at_start_and_end(
                    e,
                    channel.content,
                    kind,
                    Ptr::new(keys_word),
                    Ptr::new(count_word),
                    begin,
                    end
                )
            );
            let count = e.mem.u16(count_word);
            e.mem.set_u16(at(this, channel.count), count);
            let keys = e.mem.u32(keys_word);
            e.mem.set_u32(at(this, channel.keys), keys);
        }
    });
}

// Typed from 00a4e040
/// The creation function (unnamed in the engine map; by its body `NiTransformData`'s): allocates
/// 0x2c bytes (`operator new`); when that succeeds, the `NiObject` constructor, every key list
/// empty (counts, types, sizes and key pointers 0) and the vtable `01099004`. Answers the object,
/// or null.
pub fn create(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![OBJECT_SIZE]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    e.call(OBJECT_CONSTRUCT, &args![block]);
    let this = Ptr::new(block);
    e.mem.set_u16(at(this, ROT_COUNT), 0);
    e.mem.set_u32(at(this, ROT_KEYS), 0);
    e.mem.set_u32(at(this, ROT_TYPE), 0);
    e.mem.set_u8(at(this, ROT_SIZE), 0);
    e.mem.set_u32(at(this, POS_KEYS), 0);
    e.mem.set_u32(at(this, POS_TYPE), 0);
    e.mem.set_u8(at(this, POS_SIZE), 0);
    e.mem.set_u32(at(this, SCALE_KEYS), 0);
    e.mem.set_u32(at(this, SCALE_TYPE), 0);
    e.mem.set_u8(at(this, SCALE_SIZE), 0);
    e.mem.set_u32(block, VTABLE);
    e.mem.set_u16(at(this, POS_COUNT), 0);
    e.mem.set_u16(at(this, SCALE_COUNT), 0);
    this
}

// Typed from 00a4e0b0
/// Takes position keys without deleting the current ones (`thiscall`, (keys, count, type)): when
/// `keys` and `count` are both non-zero, the count's low 16 bits, the keys, `kind` and that type's
/// key size (`011f375e`); otherwise all four fields zero.
pub fn take_position_keys(e: &mut Engine, this: Ptr, keys: u32, count: u32, kind: u32) {
    take_keys(e, this, &CHANNELS[1], keys, count, kind);
}

// Typed from 00a4e0f0
/// Takes scale keys without deleting the current ones (`thiscall`, (keys, count, type)), as
/// `00a4e0b0` for the scale list (sizes `011f3758`).
pub fn take_scale_keys(e: &mut Engine, this: Ptr, keys: u32, count: u32, kind: u32) {
    take_keys(e, this, &CHANNELS[2], keys, count, kind);
}

// Typed from 00a4e130
/// `NiTransformData::IsEqual` (Xbox PDB; `thiscall`, the other object): equal when
/// `NiObject::IsEqual` (`00a5d470`) is, the three lists' counts and types and the three size
/// bytes are equal, and every key of each list equals the other's (the equal function of its
/// type: rotation `011f3b10`, position `011f3af8`, scale `011f3ae0`; `this`'s count and size).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    for channel in &CHANNELS {
        if e.mem.u16(at(this, channel.count)) != e.mem.u16(at(other, channel.count))
            || e.mem.u32(at(this, channel.kind)) != e.mem.u32(at(other, channel.kind))
        {
            return false;
        }
    }
    for channel in &CHANNELS {
        if e.mem.u8(at(this, channel.size)) != e.mem.u8(at(other, channel.size)) {
            return false;
        }
    }
    for (channel, table) in CHANNELS.iter().zip([ROT_EQUAL, POS_EQUAL, SCALE_EQUAL]) {
        let kind = e.mem.u32(at(this, channel.kind));
        let equal = e.mem.u32(table.wrapping_add(kind.wrapping_mul(4)));
        let count = u32::from(e.mem.u16(at(this, channel.count)));
        let size = u32::from(e.mem.u8(at(this, channel.size)));
        let mut i = 0u32;
        while i < count {
            let offset = size.wrapping_mul(i);
            let mine = e.mem.u32(at(this, channel.keys)).wrapping_add(offset);
            let theirs = e.mem.u32(at(other, channel.keys)).wrapping_add(offset);
            if !e.call(equal, &args![mine, theirs]).bool() {
                return false;
            }
            i += 1;
        }
    }
    true
}

// Typed from 00a4e270
/// The destructor body (unnamed in the engine map): stores the vtable
/// `01099004`, deletes the rotation, position and scale keys through their types' delete
/// functions (rotation keys of type 4 first through `00a29ad0`) and runs the `NiObject` destructor
/// body (`00a5d3d0`).
pub fn destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    delete_rotation_keys(e, this);
    delete_keys(e, this, &CHANNELS[1], POS_DELETE);
    delete_keys(e, this, &CHANNELS[2], SCALE_DELETE);
    e.call(OBJECT_DESTRUCT, &args![this]);
}

// Typed from 00a4e2e0
/// The rotation key replacement (unnamed in the engine map): deletes the current rotation keys
/// (as the destructor does) and, when `keys` and `count` are both non-zero, takes them with `kind`
/// and that type's key size (`011f3764`); otherwise the rotation list is left empty.
pub fn set_rotation_keys(e: &mut Engine, this: Ptr, keys: u32, count: u32, kind: u32) {
    delete_rotation_keys(e, this);
    take_keys(e, this, &CHANNELS[0], keys, count, kind);
}

// Typed from 00a4e350
/// The position key replacement (unnamed in the engine map): deletes the current position keys
/// through their type's delete function and, when `keys` and `count` are both non-zero, takes
/// them with `kind` and that type's key size (`011f375e`); otherwise the position list is left
/// empty.
pub fn set_position_keys(e: &mut Engine, this: Ptr, keys: u32, count: u32, kind: u32) {
    delete_keys(e, this, &CHANNELS[1], POS_DELETE);
    take_keys(e, this, &CHANNELS[1], keys, count, kind);
}

// Typed from 00a4e3b0
/// The scale key replacement (unnamed in the engine map): deletes the current scale keys through
/// their type's delete function and, when `keys` and `count` are both non-zero, takes them with
/// `kind` and that type's key size (`011f3758`); otherwise the scale list is left empty.
pub fn set_scale_keys(e: &mut Engine, this: Ptr, keys: u32, count: u32, kind: u32) {
    delete_keys(e, this, &CHANNELS[2], SCALE_DELETE);
    take_keys(e, this, &CHANNELS[2], keys, count, kind);
}

// Typed from 00a4e410
/// `NiTransformData::GetSequenceData` (Xbox PDB; `thiscall`, (begin, end, &data)): a deep copy
/// (`NiObject::CreateDeepCopy`, into a stack `NiPointer` that starts null) held as transform data
/// (counted), and for each list with keys (rotation, position, scale) the keys between the times
/// (`NiAnimationKey::CopySequence`, into two stack words) given to the copy's list (the key
/// replacements, with the list's type). The result goes to `data` (the counted `NiPointer`
/// assignment); then both stack pointers are released (the held one skipped when it is null).
pub fn get_sequence_data(e: &mut Engine, this: Ptr, begin: f32, end: f32, data: Ptr) {
    let begin = f32::from_bits(x87_quiet_bits(begin.to_bits()));
    let end = f32::from_bits(x87_quiet_bits(end.to_bits()));
    // The stack locals: the new count (ESP-0xc), the new keys (ESP-8), the copy (ESP-4).
    e.with_stack(0xc, |e, locals| {
        let count_word = locals.addr();
        let keys_word = count_word + 4;
        let copy_slot = count_word + 8;
        e.mem.set_u32(copy_slot, 0);
        e.call(OBJECT_CREATE_DEEP_COPY, &args![this, copy_slot]);
        let copy = e.mem.u32(copy_slot);
        if copy != 0 {
            interlocked_increment(e, copy.wrapping_add(4));
        }
        e.mem.set_u32(keys_word, 0);
        e.mem.set_u32(count_word, 0);
        for (channel, replace_keys) in CHANNELS.iter().zip(REPLACES) {
            let count = e.mem.u16(at(this, channel.count));
            if count == 0 {
                continue;
            }
            let kind = e.mem.u32(at(this, channel.kind));
            let keys = e.mem.u32(at(this, channel.keys));
            typed_call!(
                FAMILY,
                0x00a3_d630,
                animation_key::copy_sequence(
                    e,
                    channel.content,
                    kind,
                    Ptr::new(keys),
                    u32::from(count),
                    begin,
                    end,
                    Ptr::new(keys_word),
                    Ptr::new(count_word)
                )
            );
            let kind = e.mem.u32(at(this, channel.kind));
            let new_keys = e.mem.u32(keys_word);
            let new_count = e.mem.u32(count_word);
            replace_keys(e, Ptr::new(copy), new_keys, new_count, kind);
        }
        let old = e.mem.u32(data.addr());
        let mut release_held = true;
        if old != copy {
            release(e, old);
            e.mem.set_u32(data.addr(), copy);
            if copy == 0 {
                release_held = false;
            } else {
                interlocked_increment(e, copy.wrapping_add(4));
            }
        }
        if release_held {
            release(e, copy);
        }
        let held = e.mem.u32(copy_slot);
        release(e, held);
    });
}

// Typed from 00a4e5b0
/// `NiTransformData::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00a4e270`, then the sized delete (`00aa1460`, `(this, size)`) of 0x2c bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00a4_e270, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, OBJECT_SIZE]);
    }
    this
}

/// Reads 4 bytes from the stream's input into `destination`, the byte count word at `count` set to
/// 4 first (`function(input, destination, 4, count, 1)`; the answer is added to the input's
/// position).
fn read_word(e: &mut Engine, stream: Ptr, destination: u32, count: u32) {
    let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
    let function = e.mem.u32(input.wrapping_add(BINARY_READ));
    e.mem.set_u32(count, 4);
    let done = e
        .call(function, &args![input, destination, 4u32, count, 1u32])
        .u32();
    let position = e.mem.u32(input.wrapping_add(BINARY_POSITION));
    e.mem.set_u32(
        input.wrapping_add(BINARY_POSITION),
        position.wrapping_add(done),
    );
}

/// One key list of `LoadBinary`: the stack words it uses (the key count in the stream argument's
/// slot, the type and the byte-count word), its tables, its message and its replacement.
struct KeyList {
    kind_slot: u32,
    count_slot: u32,
    /// The local whose low byte the key size byte is stored into (the type's own slot for
    /// rotations, the byte-count word otherwise).
    size_slot: u32,
    size_by_type: u32,
    create_table: u32,
    load_table: u32,
    message: u32,
    replace_keys: Replace,
}

/// Reads one key list: its count; when not 0 its type, the keys made by the type's create
/// function (`(stream, count)`) and filled by its load function (`(keys, count, size word)`, the
/// size word being the slot the key size byte was stored into), the count cut to 65535 with a
/// warning, and the list replaced.
fn load_key_list(e: &mut Engine, this: Ptr, stream: Ptr, count_word: u32, list: &KeyList) {
    read_word(e, stream, count_word, list.count_slot);
    if e.mem.u32(count_word) == 0 {
        return;
    }
    read_word(e, stream, list.kind_slot, list.count_slot);
    let kind = e.mem.u32(list.kind_slot);
    let size = e.mem.u8(kind.wrapping_add(list.size_by_type));
    let count = e.mem.u32(count_word);
    e.mem.set_u8(list.size_slot, size);
    let create = e
        .mem
        .u32(list.create_table.wrapping_add(kind.wrapping_mul(4)));
    let keys = e.call(create, &args![stream, count]).u32();
    let size_word = e.mem.u32(list.size_slot);
    let load = e
        .mem
        .u32(list.load_table.wrapping_add(kind.wrapping_mul(4)));
    e.call(load, &args![keys, count, size_word]);
    if e.mem.u32(count_word) > 0xffff {
        e.mem.set_u32(count_word, 0xffff);
        e.call(WARNING, &args![list.message]);
    }
    let count = e.mem.u32(count_word);
    (list.replace_keys)(e, this, keys, count, kind);
}

// Typed from 00a4e5d0
/// `NiTransformData::LoadBinary` (Xbox PDB; `thiscall`, the stream): `NiObject::LoadBinary`, then
/// the rotation, position and scale key lists in turn, each as a 4-byte count and, when not 0, a
/// 4-byte key type; the keys are made and read through the key type's create and load functions
/// (`011f3de0`/`011f37b0`, `011f3dc8`/`011f3798`, `011f3db0`/`011f3780`), the count is cut to 65535
/// with a warning (`00a29680`) and the list replaced (`00a4e2e0`, `00a4e350`, `00a4e3b0`). The
/// rotation list's load function is given the key size byte over the type word's low byte; the
/// other two the size byte alone (their byte-count word was 4).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(OBJECT_LOAD_BINARY, &args![this, stream]);
    // Stack words: the stream argument's slot (the counts) and two locals.
    e.with_stack(0xc, |e, slots| {
        let count_word = slots.addr();
        let first = slots.addr() + 4;
        let second = slots.addr() + 8;
        let rotation = KeyList {
            kind_slot: second,
            count_slot: first,
            size_slot: second,
            size_by_type: ROT_SIZE_BY_TYPE,
            create_table: ROT_CREATE,
            load_table: ROT_LOAD,
            message: TOO_MANY_ROTATION_KEYS,
            replace_keys: set_rotation_keys,
        };
        let position = KeyList {
            kind_slot: first,
            count_slot: second,
            size_slot: second,
            size_by_type: POS_SIZE_BY_TYPE,
            create_table: POS_CREATE,
            load_table: POS_LOAD,
            message: TOO_MANY_POSITION_KEYS,
            replace_keys: set_position_keys,
        };
        let scale = KeyList {
            kind_slot: first,
            count_slot: second,
            size_slot: second,
            size_by_type: SCALE_SIZE_BY_TYPE,
            create_table: SCALE_CREATE,
            load_table: SCALE_LOAD,
            message: TOO_MANY_SCALE_KEYS,
            replace_keys: set_scale_keys,
        };
        load_key_list(e, this, stream, count_word, &rotation);
        load_key_list(e, this, stream, count_word, &position);
        load_key_list(e, this, stream, count_word, &scale);
    });
}

/// Writes 4 bytes from `source` to the stream's output, the byte-count word at `count` set to 4
/// first; the answer is added to the output's position.
fn write_word(e: &mut Engine, stream: Ptr, source: u32, count: u32) {
    let output = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
    let function = e.mem.u32(output.wrapping_add(BINARY_WRITE));
    e.mem.set_u32(count, 4);
    let done = e
        .call(function, &args![output, source, 4u32, count, 1u32])
        .u32();
    let position = e.mem.u32(output.wrapping_add(BINARY_POSITION));
    e.mem.set_u32(
        output.wrapping_add(BINARY_POSITION),
        position.wrapping_add(done),
    );
}

// Typed from 00a4e810
/// `NiTransformData::SaveBinary` (Xbox PDB; `thiscall`, the stream): the base `SaveBinary`
/// (`00a89af0`), then for each list (rotation, position, scale) its count as a 4-byte word (put in
/// the stream argument's stack word) and, when it is non-zero, its 4-byte type and its keys
/// through the type's save function (`011f3a80`, `011f3a68`, `011f3a50`; (stream, keys, count)).
/// The byte-count word is the one stack local.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    // The stack words: the byte-count local (ESP-4) and the stream argument.
    e.with_stack(8, |e, words| {
        let count_word = words.addr();
        let argument = count_word + 4;
        for (channel, table) in CHANNELS.iter().zip([ROT_SAVE, POS_SAVE, SCALE_SAVE]) {
            let count = u32::from(e.mem.u16(at(this, channel.count)));
            e.mem.set_u32(argument, count);
            write_word(e, stream, argument, count_word);
            if e.mem.u16(at(this, channel.count)) == 0 {
                continue;
            }
            write_word(e, stream, at(this, channel.kind), count_word);
            let count = u32::from(e.mem.u16(at(this, channel.count)));
            let keys = e.mem.u32(at(this, channel.keys));
            e.mem.set_u32(argument, count);
            let kind = e.mem.u32(at(this, channel.kind));
            let save = e.mem.u32(table.wrapping_add(kind.wrapping_mul(4)));
            e.call(save, &args![stream, keys, count]);
        }
    });
}

// Typed from 00a4e990
/// `NiTransformData::GetViewerStrings` (Xbox PDB; `thiscall`, the strings): `NiObject`'s strings
/// (`00a5d6e0`), then appended: the class name (the first word of the `NiRTTI` record at
/// `011f3fbc`, through `NiGetViewerString`) and the three key counts as `(name, count)` strings
/// (`00a7d490`): rotation, position, scale. Each append grows the array to the step (+0xE) plus
/// the size when the 16-bit size (+0xA) has reached the capacity (+0x8); each text goes in through
/// the strings argument's stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    e.call(OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let append = |e: &mut Engine, text: u32| {
            e.mem.set_u32(slot.addr(), text);
            let size = u32::from(e.mem.u16(strings + 0xa));
            if size >= u32::from(e.mem.u16(strings + 8)) {
                let step = u32::from(e.mem.u16(strings + 0xe));
                e.call(STRINGS_GROW, &args![strings, step + size]);
            }
            e.call(STRINGS_SET_AT, &args![strings, size, slot]);
        };
        let class_name = e.mem.u32(RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
        append(e, text);
        for (name, channel) in [NAME_ROT_KEYS, NAME_POS_KEYS, NAME_SCALE_KEYS]
            .iter()
            .zip(&CHANNELS)
        {
            let count = u32::from(e.mem.u16(at(this, channel.count)));
            let text = e
                .call(NI_GET_VIEWER_STRING_USHORT, &args![*name, count])
                .u32();
            append(e, text);
        }
    });
}
