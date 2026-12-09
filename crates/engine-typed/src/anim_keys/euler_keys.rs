//! The Euler rotation keys (the `NiAnimation` unit at `00a298f0`): the key object's constructor,
//! release, equal, copy, array, fill, insert, load and save functions and its create function. Its
//! three axis lists hold float key arrays, so the key type tables at `011f3780` (fill), `011f3810`
//! (insert), `011f38a0` (delete), `011f3930` (array), `011f39c0` (copy), `011f3a50` (save) and
//! `011f3ae0` (equal) are read, and their functions stay calls by address (the tables are filled by
//! [`super::key_tables`]).
//!
//! Layout of a 0x48-byte Euler key: time at +0, quaternion at +4, then per axis (three words each)
//! key counts at +0x14, key types at +0x20, key size bytes at +0x2c, keys at +0x30 and last indices
//! at +0x3c.

use super::key_ops::{alloc_keys, create_keys, stream_read, stream_write, VECTOR_CONSTRUCT};
use super::quaternion;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The Euler keys' fields: each axis's key count, type, key size byte, keys and last index.
const COUNTS: u32 = 0x14;
const TYPES: u32 = 0x20;
const SIZES: u32 = 0x2c;
const KEYS: u32 = 0x30;
const LAST: u32 = 0x3c;
/// The float key type tables: delete (`011f38a0`), fill (`011f3780`), insert (`011f3810`), the key
/// size bytes (`011f3758`), create (`011f3db0`), and the array (`011f3930`), copy (`011f39c0`),
/// save (`011f3a50`) and equal (`011f3ae0`) tables.
const FLOAT_KEY_DELETE: u32 = 0x011f_38a0;
const FLOAT_KEY_FILL: u32 = 0x011f_3780;
const FLOAT_KEY_INSERT: u32 = 0x011f_3810;
const FLOAT_KEY_SIZE: u32 = 0x011f_3758;
const FLOAT_KEY_CREATE: u32 = 0x011f_3db0;
const KEY_ARRAY: u32 = 0x011f_3930;
const KEY_COPY: u32 = 0x011f_39c0;
const KEY_SAVE: u32 = 0x011f_3a50;
const KEY_EQUAL: u32 = 0x011f_3ae0;

/// The field at `offset` (a word) of axis `axis`.
fn field(offset: u32, axis: u32) -> u32 {
    offset.wrapping_add(4 * axis)
}

// Typed from 00a29a70
/// The Euler rotation key's constructor (a function Ghidra did not create): the quaternion at +4
/// from four zeros (`00a6db50`), then the three axis lists empty: counts, types, keys and last
/// indices 0 and the size bytes 0. Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x00a6_db50,
        quaternion::from_floats(
            e,
            Ptr::<super::NiQuaternion>::new(this.addr() + 4),
            0.0,
            0.0,
            0.0,
            0.0,
        )
    );
    for offset in [
        0x14u32, 0x18, 0x1c, 0x30, 0x34, 0x38, 0x20, 0x24, 0x28, 0x3c, 0x40, 0x44,
    ] {
        e.mem.set_u32(this.addr() + offset, 0);
    }
    for offset in [0x2cu32, 0x2d, 0x2e] {
        e.mem.set_u8(this.addr() + offset, 0);
    }
    this
}

// Typed from 00a29ad0
/// The Euler rotation key's release (`thiscall`): for each axis list, deletes its keys through the
/// float key delete function of its type (`011f38a0`) when there are keys, then clears its keys,
/// count and type.
pub fn release(e: &mut Engine, this: Ptr) {
    for axis in 0..3u32 {
        let keys_at = this.addr() + KEYS + 4 * axis;
        let keys = e.mem.u32(keys_at);
        if keys != 0 {
            let kind = e.mem.u32(this.addr() + TYPES + 4 * axis);
            let delete = e
                .mem
                .u32(kind.wrapping_mul(4).wrapping_add(FLOAT_KEY_DELETE));
            e.call(delete, &args![keys]);
        }
        e.mem.set_u32(keys_at, 0);
        e.mem.set_u32(this.addr() + COUNTS + 4 * axis, 0);
        e.mem.set_u32(this.addr() + TYPES + 4 * axis, 0);
    }
}

// Typed from 00a29c20
/// The Euler rotation keys' equal function (`cdecl`, two keys): for each axis list the counts,
/// types and key size bytes must match, and every key pair must be equal by the type's equal
/// function (`011f3ae0`). Only the axis lists are compared.
pub fn keys_equal(e: &mut Engine, first: Ptr, second: Ptr) -> bool {
    let f = first.addr();
    let s = second.addr();
    for axis in 0..3u32 {
        let count = e.mem.u32(f + field(COUNTS, axis));
        if count != e.mem.u32(s + field(COUNTS, axis)) {
            return false;
        }
        let kind = e.mem.u32(f + field(TYPES, axis));
        if kind != e.mem.u32(s + field(TYPES, axis)) {
            return false;
        }
        let first_size = e.mem.u8(f + SIZES + axis);
        let second_size = e.mem.u8(s + SIZES + axis);
        if first_size != second_size {
            return false;
        }
        if count != 0 {
            let same = e.mem.u32(kind.wrapping_mul(4).wrapping_add(KEY_EQUAL));
            let mut i = 0u32;
            while i < e.mem.u32(f + field(COUNTS, axis)) {
                let b = u32::from(e.mem.u8(s + SIZES + axis))
                    .wrapping_mul(i)
                    .wrapping_add(e.mem.u32(s + field(KEYS, axis)));
                let a = u32::from(e.mem.u8(f + SIZES + axis))
                    .wrapping_mul(i)
                    .wrapping_add(e.mem.u32(f + field(KEYS, axis)));
                if !e.call(same, &args![a, b]).bool() {
                    return false;
                }
                i += 1;
            }
        }
    }
    true
}

// Typed from 00a29cf0
/// The Euler rotation keys' copy function (`cdecl`, (destination, source)): for each axis list the
/// count and type are copied and, with keys, a new array from the type's array function
/// (`011f3930`) whose keys are copied one by one by the type's copy function (`011f39c0`),
/// stepping by each key's own size byte. The time, quaternion, size bytes and last indices are not
/// copied.
pub fn copy(e: &mut Engine, dest: Ptr, source: Ptr) {
    let (d, s) = (dest.addr(), source.addr());
    for axis in 0..3u32 {
        let count = e.mem.u32(s + field(COUNTS, axis));
        e.mem.set_u32(d + field(COUNTS, axis), count);
        let kind = e.mem.u32(s + field(TYPES, axis));
        e.mem.set_u32(d + field(TYPES, axis), kind);
        let count = e.mem.u32(s + field(COUNTS, axis));
        if count != 0 {
            let kind = e.mem.u32(s + field(TYPES, axis));
            let array = e.mem.u32(kind.wrapping_mul(4).wrapping_add(KEY_ARRAY));
            let keys = e.call(array, &args![count]).u32();
            e.mem.set_u32(d + field(KEYS, axis), keys);
            let kind = e.mem.u32(s + field(TYPES, axis));
            let copy = e.mem.u32(kind.wrapping_mul(4).wrapping_add(KEY_COPY));
            for i in 0..count {
                let from = u32::from(e.mem.u8(s + SIZES + axis))
                    .wrapping_mul(i)
                    .wrapping_add(e.mem.u32(s + field(KEYS, axis)));
                let to = u32::from(e.mem.u8(d + SIZES + axis))
                    .wrapping_mul(i)
                    .wrapping_add(e.mem.u32(d + field(KEYS, axis)));
                e.call(copy, &args![to, from]);
            }
        }
    }
}

// Typed from 00a29db0
/// The Euler rotation keys' array function (`cdecl`, the count): `count` keys of 0x48 bytes built by
/// `00a29a70`.
pub fn array(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 0x48, Some(0x00a2_9a70))
}

// Typed from 00a29e00
/// The Euler rotation key's fill function (`cdecl`, the key): for each axis list with keys, the
/// float key fill function of its type (`011f3780`) on `(keys, count, size)`.
pub fn fill(e: &mut Engine, key: Ptr) {
    let k = key.addr();
    for axis in 0..3u32 {
        let keys = e.mem.u32(k + field(KEYS, axis));
        if keys != 0 {
            let size = u32::from(e.mem.u8(k + SIZES + axis));
            let kind = e.mem.u32(k + field(TYPES, axis));
            let count = e.mem.u32(k + field(COUNTS, axis));
            let fill = e.mem.u32(kind.wrapping_mul(4).wrapping_add(FLOAT_KEY_FILL));
            e.call(fill, &args![keys, count, size]);
        }
    }
}

// Typed from 00a29e40
/// The Euler rotation keys' insert function (`cdecl`, (time, &keys, &count)). Without keys it
/// first makes one (0x4c bytes from the memory manager, count 1, built by `00a29a70`; null when
/// the allocation fails) and sets the count to 1. Then for each axis list with keys the float
/// keys' insert function of its type (`011f3810`) on copies of its keys and count, which are stored
/// back with the last index 0. Answers whether any axis inserted.
pub fn insert(e: &mut Engine, time: f32, keys_at: Ptr, count_at: Ptr) -> bool {
    if e.mem.u32(count_at.addr()) == 0 {
        let block = e
            .call(
                super::key_ops::MEMORY_ALLOCATE,
                &args![super::key_ops::MEMORY_MANAGER, 0x4cu32],
            )
            .u32();
        let key = if block != 0 {
            e.mem.set_u32(block, 1);
            e.call(
                VECTOR_CONSTRUCT,
                &args![block + 4, 0x48u32, 1u32, 0x00a2_9a70u32],
            );
            block + 4
        } else {
            0
        };
        e.mem.set_u32(keys_at.addr(), key);
        e.mem.set_u32(count_at.addr(), 1);
    }
    let key = e.mem.u32(keys_at.addr());
    let time_bits = x87_quiet_bits(time.to_bits());
    e.with_stack(8, |e, local| {
        let keys_local = local.addr();
        let count_local = keys_local + 4;
        let mut inserted = false;
        for axis in 0..3u32 {
            let keys = e.mem.u32(key + field(KEYS, axis));
            e.mem.set_u32(keys_local, keys);
            let count = e.mem.u32(key + field(COUNTS, axis));
            e.mem.set_u32(count_local, count);
            if count != 0 {
                let kind = e.mem.u32(key + field(TYPES, axis));
                let insert = e
                    .mem
                    .u32(kind.wrapping_mul(4).wrapping_add(FLOAT_KEY_INSERT));
                if e.call(insert, &args![time_bits, keys_local, count_local])
                    .bool()
                {
                    inserted = true;
                }
                let count = e.mem.u32(count_local);
                e.mem.set_u32(key + field(COUNTS, axis), count);
                let keys = e.mem.u32(keys_local);
                e.mem.set_u32(key + field(KEYS, axis), keys);
                e.mem.set_u32(key + field(LAST, axis), 0);
            }
        }
        inserted
    })
}

// Typed from 00a29f00
/// The Euler rotation key's load function (`thiscall` on the key, the stream): files older than
/// version `0x0a010068` (`NiStream` +0xd8) start with a 4-byte word that is read and dropped. Then
/// for each axis a 4-byte key count and, when not 0, a 4-byte key type, the type's key size byte
/// (`011f3758`) and the keys made by the type's create function (`011f3db0`, `(stream, count)`).
/// The stream argument's stack word is the byte-count word.
pub fn load(e: &mut Engine, this: Ptr, stream: Ptr) {
    let k = this.addr();
    e.with_stack(8, |e, slots| {
        let count_word = slots.addr();
        let local = slots.addr() + 4;
        // NiStream::m_uiNifFileVersion (Xbox PDB) +0xd8
        if e.mem.u32(stream.addr() + 0xd8) < 0x0a01_0068 {
            stream_read(e, stream, local, 4, count_word);
        }
        for axis in 0..3u32 {
            let count_at = k + field(COUNTS, axis);
            stream_read(e, stream, count_at, 4, count_word);
            let count = e.mem.u32(count_at);
            if count != 0 {
                stream_read(e, stream, local, 4, count_word);
                let kind = e.mem.u32(local);
                e.mem.set_u32(k + field(TYPES, axis), kind);
                let size = e.mem.u8(kind.wrapping_add(FLOAT_KEY_SIZE));
                e.mem.set_u8(k + SIZES + axis, size);
                let create = e
                    .mem
                    .u32(kind.wrapping_mul(4).wrapping_add(FLOAT_KEY_CREATE));
                let count = e.mem.u32(count_at);
                let keys = e.call(create, &args![stream, count]).u32();
                e.mem.set_u32(k + field(KEYS, axis), keys);
            }
        }
    });
}

// Typed from 00a29fe0
/// The Euler rotation key's save function (`cdecl`, (stream, key)): writes for each axis list its
/// 4-byte count and, with keys, its 4-byte type and the keys through the type's save function
/// (`011f3a50`, (stream, keys, count)). The time and quaternion are not written here.
pub fn save_key(e: &mut Engine, stream: Ptr, key: Ptr) {
    e.with_stack(4, |e, count_word| {
        let count_word = count_word.addr();
        for axis in 0..3u32 {
            let count_at = key.addr() + field(COUNTS, axis);
            stream_write(e, stream, count_at, 4, count_word);
            if e.mem.u32(count_at) != 0 {
                stream_write(e, stream, count_at + 0xc, 4, count_word);
                let count = e.mem.u32(count_at);
                let keys = e.mem.u32(count_at + 0x1c);
                let kind = e.mem.u32(count_at + 0xc);
                let save = e.mem.u32(kind.wrapping_mul(4).wrapping_add(KEY_SAVE));
                e.call(save, &args![stream, keys, count]);
            }
        }
    });
}

// Typed from 00a2a0e0
/// The Euler rotation keys' save function (`cdecl`, (stream, keys, count)): `00a29fe0` on each
/// 0x48-byte key.
pub fn save_keys(e: &mut Engine, stream: Ptr, keys: Ptr, count: u32) {
    let mut key = keys.addr();
    for _ in 0..count {
        typed_call!(FAMILY, 0x00a2_9fe0, save_key(e, stream, Ptr::new(key)));
        key = key.wrapping_add(0x48);
    }
}

// Typed from 00a2a070
/// The Euler rotation keys' create function (a function Ghidra did not create; `cdecl`, (stream,
/// count)): `count` keys of 0x48 bytes built by `00a29a70` and read by `00a29f00`. Answers the keys.
pub fn create(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    create_keys(e, stream, count, 0x48, Some(0x00a2_9a70), 0x00a2_9f00)
}
