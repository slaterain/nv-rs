//! The animation keys' shared operations (`NiAnimation`'s key arrays at `00a298f0`'s unit): the
//! create, delete, insert, copy, equal, array and save functions of the float, position, rotation,
//! 20-byte and TCB key types, and the helpers they share. Every key array is `count` keys of `size`
//! bytes with the count in the word before them, from the memory manager; the key readers, the
//! key-type tables' functions and the memory manager stay calls by address (the tables are filled
//! by the registration functions in [`super::key_tables`]).
//!
//! Floats follow ADR-0014's rule: code that runs on main and the AI threads is written once over
//! [`Real`], each operation rounded as the exe's x87 code rounds it on the running thread, and each
//! float the exe stores rounded to a float. The copy functions move float words through
//! `FLD`/`FSTP`, which quiets a signalling NaN ([`x87_quiet_bits`]).

use super::rot_keys;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

// ---- The addresses the key arrays' code calls ----

/// The memory manager singleton, its `Allocate` (`thiscall`, the size) and `Deallocate`
/// (`thiscall`, the block).
pub(crate) const MEMORY_MANAGER: u32 = 0x011f_6238;
pub(crate) const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
pub(crate) const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// The compiler's array constructor iterator (`stdcall`, (array, element size, count,
/// constructor)).
pub(crate) const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
/// The float, position and 20-byte key readers (`thiscall` on the key, the stream).
pub(crate) const READ_FLOAT_KEY: u32 = 0x00a2_6eb0;
pub(crate) const READ_POS_KEY: u32 = 0x00a2_7430;
pub(crate) const READ_KEY20: u32 = 0x00a2_9640;
/// The position key's save function (`cdecl`, (stream, key): time and position).
pub(crate) const POS_KEY_SAVE: u32 = 0x00a2_7450;
/// The position keys' equal function (`cdecl`: time and position).
pub(crate) const POS_KEYS_EQUAL: u32 = 0x00a2_7760;
/// The comparisons of three floats (`thiscall`, the other floats).
pub(crate) const THREE_FLOATS_EQUAL: u32 = 0x0043_90c0;
/// The value functions `00a26d70` (float keys, `cdecl`, (time, keys, type, count, size); in ST0)
/// and `00a276a0` (position keys, `cdecl`, (result, time, keys, type, count, size)), and
/// `00a289b0` (rotation keys, `cdecl`, (result, time, keys, type, count, size)).
pub(crate) const FLOAT_KEY_VALUE: u32 = 0x00a2_6d70;
pub(crate) const POS_KEY_VALUE: u32 = 0x00a2_76a0;
pub(crate) const ROT_KEY_VALUE: u32 = 0x00a2_89b0;
/// `00a3d5d0` (`cdecl`, (time, keys, count, &index, size byte)): the index a key at `time` goes to;
/// false when a key has that time already.
pub(crate) const INSERT_POSITION: u32 = 0x00a3_d5d0;
/// `_memcpy` (`cdecl`, (destination, source, size)).
pub(crate) const MEMCPY: u32 = 0x00ec_44d0;

/// The byte count of `count` keys of `size` bytes with the count word: `count * size + 4`, all ones
/// when either step overflows.
pub(crate) fn key_array_bytes(count: u32, size: u32) -> u32 {
    count.saturating_mul(size).saturating_add(4)
}

/// The array functions' shared body: `count` keys of `size` bytes from the memory manager (the
/// count in the word before them), built by the array constructor iterator with `constructor` when
/// there is one. Answers the keys (null when the allocation fails).
pub(crate) fn alloc_keys(e: &mut Engine, count: u32, size: u32, constructor: Option<u32>) -> u32 {
    let block = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, key_array_bytes(count, size)],
        )
        .u32();
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    if let Some(constructor) = constructor {
        e.call(
            VECTOR_CONSTRUCT,
            &args![block + 4, size, count, constructor],
        );
    }
    block + 4
}

/// The create functions' shared body: `count` keys of `size` bytes from the memory manager (the
/// count in the word before them; null when the allocation fails), built by the array constructor
/// iterator with `constructor` when there is one, then each read from the stream by the function at
/// `reader`. Answers the keys.
pub(crate) fn create_keys(
    e: &mut Engine,
    stream: Ptr,
    count: u32,
    size: u32,
    constructor: Option<u32>,
    reader: u32,
) -> u32 {
    let keys = alloc_keys(e, count, size, constructor);
    let mut key = keys;
    for _ in 0..count {
        e.call(reader, &args![key, stream]);
        key = key.wrapping_add(size);
    }
    keys
}

/// Reads `size` bytes from the stream's input into `destination`, the byte-count word at `count`
/// set to `size` first.
pub(crate) fn stream_read(e: &mut Engine, stream: Ptr, destination: u32, size: u32, count: u32) {
    // NiStream::m_pkIstr (Xbox PDB) +0x24c; the input's position +4 and read function +8.
    let input = e.mem.u32(stream.addr() + 0x24c);
    let function = e.mem.u32(input + 8);
    e.mem.set_u32(count, size);
    let done = e
        .call(function, &args![input, destination, size, count, 1u32])
        .u32();
    let position = e.mem.u32(input + 4).wrapping_add(done);
    e.mem.set_u32(input + 4, position);
}

/// Writes `size` bytes from `source` to the stream's output, the byte-count word at `count` set to
/// `size` first.
pub(crate) fn stream_write(e: &mut Engine, stream: Ptr, source: u32, size: u32, count: u32) {
    // NiStream::m_pkOstr (Xbox PDB) +0x250; the output's position +4 and write function +0xc.
    let output = e.mem.u32(stream.addr() + 0x250);
    let function = e.mem.u32(output + 0xc);
    e.mem.set_u32(count, size);
    let done = e
        .call(function, &args![output, source, size, count, 1u32])
        .u32();
    let position = e.mem.u32(output + 4).wrapping_add(done);
    e.mem.set_u32(output + 4, position);
}

/// The copy functions' shared body: the `size / 4` words of `source` to `dest` in order, the words
/// at `floats` through the x87 stack (`FLD`/`FSTP`, which quiets a signalling NaN), the others
/// moved.
pub(crate) fn copy_key(e: &mut Engine, dest: Ptr, source: Ptr, size: u32, floats: &[u32]) {
    for offset in (0..size).step_by(4) {
        let bits = e.mem.u32(source.addr() + offset);
        let bits = if floats.contains(&offset) {
            x87_quiet_bits(bits)
        } else {
            bits
        };
        e.mem.set_u32(dest.addr() + offset, bits);
    }
}

/// The insert functions' shared body (`cdecl`, (time, &keys, &count)): when `00a3d5d0` finds a
/// free index for `time` (else false), a new array of `count + 1` keys (as [`alloc_keys`]), the
/// keys before the index and those from it copied around the new one (`_memcpy`), the new key's
/// time (through the x87 stack) and the `value_bytes` bytes after it from the buffer `value` fills
/// (`value(e, time, old keys, count, buffer)`), the count one up, the old block given back (when not
/// null) and the new keys stored. Answers true.
#[allow(clippy::too_many_arguments)] // The exe's ABI hands the insert body this many parts.
pub(crate) fn insert_key(
    e: &mut Engine,
    time: f32,
    keys_at: Ptr,
    count_at: Ptr,
    size: u32,
    constructor: Option<u32>,
    value_bytes: u32,
    value: &mut dyn FnMut(&mut Engine, u32, u32, u32, u32),
) -> bool {
    let time_bits = x87_quiet_bits(time.to_bits());
    let old = e.mem.u32(keys_at.addr());
    e.with_stack(4 + value_bytes.next_multiple_of(4), |e, local| {
        let index_at = local.addr();
        let value_at = index_at + 4;
        let count = e.mem.u32(count_at.addr());
        if !e
            .call(
                INSERT_POSITION,
                &args![time_bits, old, count, index_at, size],
            )
            .bool()
        {
            return false;
        }
        let grown = e.mem.u32(count_at.addr()).wrapping_add(1);
        let new = alloc_keys(e, grown, size, constructor);
        let index = e.mem.u32(index_at);
        let before = index.wrapping_mul(size);
        e.call(MEMCPY, &args![new, old, before]);
        let count = e.mem.u32(count_at.addr());
        if count > index {
            e.call(
                MEMCPY,
                &args![
                    new.wrapping_add(before).wrapping_add(size),
                    old.wrapping_add(before),
                    (count - index).wrapping_mul(size)
                ],
            );
        }
        let count = e.mem.u32(count_at.addr());
        value(e, time_bits, old, count, value_at);
        let key = new.wrapping_add(e.mem.u32(index_at).wrapping_mul(size));
        e.mem.set_u32(key, time_bits);
        for byte in 0..value_bytes {
            let value = e.mem.u8(value_at + byte);
            e.mem.set_u8(key + 4 + byte, value);
        }
        let count = e.mem.u32(count_at.addr());
        e.mem.set_u32(count_at.addr(), count.wrapping_add(1));
        if old != 0 {
            e.call(
                MEMORY_DEALLOCATE,
                &args![MEMORY_MANAGER, old.wrapping_sub(4)],
            );
        }
        e.mem.set_u32(keys_at.addr(), new);
        true
    })
}

// ---- The functions ----

// Typed from 00a2a5a0
/// The 8-byte float keys' create function (`cdecl`, (stream, count)): [`create_keys`] with
/// `00a26eb0` reading each key. Answers the keys.
pub fn create_float_keys(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    create_keys(e, stream, count, 8, None, READ_FLOAT_KEY)
}

// Typed from 00a2a600
/// The shared key delete function (`cdecl`, the keys): gives the block (the count word before the
/// keys) back to the memory manager; nothing for null.
pub fn delete_keys(e: &mut Engine, keys: u32) {
    if keys != 0 {
        e.call(
            MEMORY_DEALLOCATE,
            &args![MEMORY_MANAGER, keys.wrapping_sub(4)],
        );
    }
}

// Typed from 00a2a620
/// The 8-byte float keys' insert function (`cdecl`, (time, &keys, &count)): [`insert_key`], the new
/// key's value from `00a26d70` on the old keys with type 1, stored as a `float`.
pub fn insert_float_key(e: &mut Engine, time: f32, keys_at: Ptr, count_at: Ptr) -> bool {
    insert_key(
        e,
        time,
        keys_at,
        count_at,
        8,
        None,
        4,
        &mut |e, time, old, count, value| {
            let v = e
                .call(FLOAT_KEY_VALUE, &args![time, old, 1u32, count, 8u32])
                .f64();
            e.mem.set_u32(value, x87_store32(v));
        },
    )
}

// Typed from 00a2a7b0
/// The 16-byte position keys' copy function (`cdecl`, (destination, source)): the time through the
/// x87 stack, the position moved.
pub fn copy_position_key(e: &mut Engine, dest: Ptr, source: Ptr) {
    copy_key(e, dest, source, 0x10, &[0]);
}

// Typed from 00a2a7e0
/// The position keys' equal function (a jump to `00a27760`): answers its answer.
pub fn equal_position_keys(e: &mut Engine, first: Ptr, second: Ptr) -> u32 {
    e.call(POS_KEYS_EQUAL, &args![first, second]).u32()
}

// Typed from 00a2a8e0
/// The 16-byte position keys' create function (`cdecl`, (stream, count)): [`create_keys`] with
/// `00a27430` reading each key. Answers the keys.
pub fn create_position_keys(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    create_keys(e, stream, count, 0x10, None, READ_POS_KEY)
}

// Typed from 00a2a940
/// The 16-byte position keys' insert function (`cdecl`, (time, &keys, &count)): [`insert_key`], the
/// new key's position from `00a276a0` on the old keys with type 1.
pub fn insert_position_key(e: &mut Engine, time: f32, keys_at: Ptr, count_at: Ptr) -> bool {
    insert_key(
        e,
        time,
        keys_at,
        count_at,
        0x10,
        None,
        12,
        &mut |e, time, old, count, value| {
            e.call(
                POS_KEY_VALUE,
                &args![value, time, old, 1u32, count, 0x10u32],
            );
        },
    )
}

// Typed from 00a2ab10
/// The 20-byte keys' copy function (`cdecl`, (destination, source)): the time through the x87
/// stack, the four words after it moved.
pub fn copy_key20(e: &mut Engine, dest: Ptr, source: Ptr) {
    copy_key(e, dest, source, 0x14, &[0]);
}

// Typed from 00a2ab40
/// The 20-byte rotation keys' array function (`cdecl`, the count): `count` keys built by
/// `00a2bdb0`.
pub fn array_rotation_keys(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 0x14, Some(0x00a2_bdb0))
}

// Typed from 00a2abc0
/// The 20-byte keys' create function (`cdecl`, (stream, count)): [`create_keys`] of 0x14-byte keys
/// built by `00a2bdb0` and read by `00a29640`. Answers the keys.
pub fn create_rotation_keys(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    create_keys(e, stream, count, 0x14, Some(0x00a2_bdb0), READ_KEY20)
}

// Typed from 00a2ac30
/// The 20-byte rotation keys' insert function (`cdecl`, (time, &keys, &count)): [`insert_key`] (keys
/// built by `00a2bdb0`), the new key's quaternion from `00a289b0` on the old keys with type 1; after
/// an insert `00a28ab0` runs on the new keys and count.
pub fn insert_rotation_key(e: &mut Engine, time: f32, keys_at: Ptr, count_at: Ptr) -> bool {
    if !insert_key(
        e,
        time,
        keys_at,
        count_at,
        0x14,
        Some(0x00a2_bdb0),
        16,
        &mut |e, time, old, count, value| {
            e.call(
                ROT_KEY_VALUE,
                &args![value, time, old, 1u32, count, 0x14u32],
            );
        },
    ) {
        return false;
    }
    let keys = e.mem.u32(keys_at.addr());
    let count = e.mem.u32(count_at.addr());
    typed_call!(
        FAMILY,
        0x00a2_8ab0,
        rot_keys::prepare(e, Ptr::new(keys), count, 0x14u8)
    );
    true
}

// Typed from 00a2ae10
/// The TCB position keys' copy function (`cdecl`, (destination, source)): the 0x4c bytes, the
/// time, tension, continuity and bias through the x87 stack, the rest moved.
pub fn copy_tcb_position_key(e: &mut Engine, dest: Ptr, source: Ptr) {
    copy_key(e, dest, source, 0x4c, &[0, 0x10, 0x14, 0x18]);
}

// Typed from 00a2ae90
/// The TCB position keys' equal function (`cdecl`, two keys): the position keys' equal function
/// (`00a27760`; its answer when false), then tension, continuity and bias compared as floats
/// (`FUCOMPP`: NaN unequal) and the four float triples from +0x1c compared by `004390c0`.
/// Answers 1 or 0.
pub fn equal_tcb_position_keys(e: &mut Engine, first: Ptr, second: Ptr) -> u32 {
    let equal = e.call(POS_KEYS_EQUAL, &args![first, second]).u32();
    if equal & 0xff == 0 {
        return equal;
    }
    let (f, s) = (first.addr(), second.addr());
    for offset in [0x10u32, 0x14, 0x18] {
        if f64::from(f32::from_bits(e.mem.u32(s + offset)))
            != f64::from(f32::from_bits(e.mem.u32(f + offset)))
        {
            return 0;
        }
    }
    for offset in [0x1cu32, 0x28, 0x34, 0x40] {
        if !e
            .call(THREE_FLOATS_EQUAL, &args![f + offset, s + offset])
            .bool()
        {
            return 0;
        }
    }
    1
}

// Typed from 00a2af30
/// The TCB position keys' array function (`cdecl`, the count): `count` keys of 0x4c bytes, not
/// constructed.
pub fn array_tcb_position_keys(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 0x4c, None)
}

// Typed from 00a2b980
/// The TCB position key's load function (`thiscall` on the key, the stream): the time and position
/// (`00a27430`), then the 4-byte tension (+0x10), continuity (+0x14) and bias (+0x18); the stream
/// argument's stack word is the byte-count word.
pub fn load_tcb_position_key(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(READ_POS_KEY, &args![this, stream]);
    e.with_stack(4, |e, count| {
        for offset in [0x10u32, 0x14, 0x18] {
            stream_read(e, stream, this.addr() + offset, 4, count.addr());
        }
    });
}

// Typed from 00a2ba10
/// The TCB position key's save function (`cdecl`, (stream, key)): the time and position
/// (`00a27450`), then the 4-byte tension (+0x10), continuity (+0x14) and bias (+0x18); the key
/// argument's stack word is the byte-count word.
pub fn save_tcb_position_key(e: &mut Engine, stream: Ptr, key: Ptr) {
    e.call(POS_KEY_SAVE, &args![stream, key]);
    e.with_stack(4, |e, count| {
        for offset in [0x10u32, 0x14, 0x18] {
            stream_write(e, stream, key.addr() + offset, 4, count.addr());
        }
    });
}

// Typed from 00a2bb00
/// The TCB position keys' create function (`cdecl`, (stream, count)): [`create_keys`] of 0x4c-byte
/// keys read by `00a2b980`. Answers the keys.
pub fn create_tcb_position_keys(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    create_keys(e, stream, count, 0x4c, None, 0x00a2_b980)
}

// Typed from 00a2bb60
/// The TCB position keys' save function (`cdecl`, (stream, keys, count)): `00a2ba10` on each
/// 0x4c-byte key.
pub fn save_tcb_position_keys(e: &mut Engine, stream: Ptr, keys: Ptr, count: u32) {
    let mut key = keys.addr();
    for _ in 0..count {
        typed_call!(
            FAMILY,
            0x00a2_ba10,
            save_tcb_position_key(e, stream, Ptr::new(key))
        );
        key = key.wrapping_add(0x4c);
    }
}

// Typed from 00a2bbf0
/// The TCB rotation keys' copy function (`cdecl`, (destination, source)): the 0x40 bytes, the
/// time, tension, continuity and bias (+0x14..+0x1c) through the x87 stack, the rest moved.
pub fn copy_tcb_rotation_key(e: &mut Engine, dest: Ptr, source: Ptr) {
    copy_key(e, dest, source, 0x40, &[0, 0x14, 0x18, 0x1c]);
}
