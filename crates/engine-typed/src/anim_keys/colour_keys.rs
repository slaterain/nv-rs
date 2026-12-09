//! The colour keys (the `NiAnimation` unit at `00a298f0`): the colour key value at a time, the
//! 20-byte keys' equal function and its jump, their array, create and insert functions. The colour
//! key interpolation (`00a296c0`), the time comparison (`00a3d520`), the four-float comparison
//! (`004a4cc0`) and the array constructor (`0052d160`) stay calls by address.

use super::key_ops::{alloc_keys, create_keys, insert_key, READ_KEY20};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `NiColorKey::GenInterp` (`cdecl`, (result, time, keys, type, count, &last index, size)).
const COLOR_KEY_GEN_INTERP: u32 = 0x00a2_96c0;
/// The four floats `00a298f0` answers without keys (`011f3680`).
const COLOR_KEY_DEFAULT: u32 = 0x011f_3680;
/// `00a3d520` (`cdecl`, two keys): whether their times are equal.
const TIMES_EQUAL: u32 = 0x00a3_d520;
/// The comparison of four floats (`004a4cc0`, `thiscall`, the other floats).
const FOUR_FLOATS_EQUAL: u32 = 0x004a_4cc0;
/// The constructor the 20-byte colour keys' arrays are built with (`0052d160`).
const COLOR_KEY_CONSTRUCT: u32 = 0x0052_d160;

// Typed from 00a298f0
/// The colour keys' value at `time` (`cdecl`, (result, time, keys, type, count, size)), four words
/// at `result`: the default (`011f3680`) without keys, the first key's (+4) when its time is after
/// `time`, the last key's when its time is before `time`, otherwise `NiColorKey::GenInterp` from
/// index 0. Answers `result`.
pub fn colour_value(
    e: &mut Engine,
    result: Ptr,
    time: f32,
    keys: Ptr,
    kind: u32,
    count: u32,
    size: u32,
) -> Ptr {
    let r = result.addr();
    let copy = |e: &mut Engine, from: u32| {
        for word in 0..4 {
            let bits = e.mem.u32(from + 4 * word);
            e.mem.set_u32(r + 4 * word, bits);
        }
    };
    if count == 0 {
        copy(e, COLOR_KEY_DEFAULT);
        return result;
    }
    let k = keys.addr();
    let t = x87_load32(time.to_bits());
    if x87_load32(e.mem.u32(k)) > t {
        copy(e, k + 4);
        return result;
    }
    let last = k.wrapping_add(count.wrapping_sub(1).wrapping_mul(size & 0xff));
    if x87_load32(e.mem.u32(last)) < t {
        copy(e, last + 4);
        return result;
    }
    e.with_stack(4, |e, index| {
        e.mem.set_u32(index.addr(), 0);
        e.call(
            COLOR_KEY_GEN_INTERP,
            &args![result, x87_store32(t), keys, kind, count, index, size],
        );
    });
    result
}

// Typed from 00a299c0
/// The 20-byte keys' equal function (`cdecl`, two keys): the times (`00a3d520`), then the four
/// floats at +4 (`004a4cc0`). Answers what the last of them answers (its low byte), or the time
/// comparison's whole answer when the times differ.
pub fn equal_20(e: &mut Engine, first: Ptr, second: Ptr) -> u32 {
    let same_time = e.call(TIMES_EQUAL, &args![first, second]).u32();
    if same_time & 0xff == 0 {
        return same_time;
    }
    e.call(
        FOUR_FLOATS_EQUAL,
        &args![first.addr() + 4, second.addr() + 4],
    )
    .u32()
}

// Typed from 00a2a1a0
/// A jump to `00a299c0` (a function Ghidra did not create): the 20-byte keys' equal function.
pub fn equal_20_jump(e: &mut Engine, first: Ptr, second: Ptr) -> u32 {
    typed_call!(FAMILY, 0x00a2_99c0, equal_20(e, first, second))
}

// Typed from 00a2a1b0
/// The 20-byte colour keys' array function (`cdecl`, the count): `count` keys built by `0052d160`.
pub fn array(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 0x14, Some(COLOR_KEY_CONSTRUCT))
}

// Typed from 00a2a320
/// The 20-byte colour keys' create function (`cdecl`, (stream, count)): `count` keys built by
/// `0052d160` and read by `00a29640`. Answers the keys.
pub fn create(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    create_keys(
        e,
        stream,
        count,
        0x14,
        Some(COLOR_KEY_CONSTRUCT),
        READ_KEY20,
    )
}

// Typed from 00a2a390
/// The 20-byte colour keys' insert function (`cdecl`, (time, &keys, &count)): [`insert_key`] (keys
/// built by `0052d160`), the new key's colour from `00a298f0` on the old keys with type 1.
pub fn insert(e: &mut Engine, time: f32, keys_at: Ptr, count_at: Ptr) -> bool {
    insert_key(
        e,
        time,
        keys_at,
        count_at,
        0x14,
        Some(COLOR_KEY_CONSTRUCT),
        16,
        &mut |e, time, old, count, value| {
            typed_call!(
                FAMILY,
                0x00a2_98f0,
                colour_value(
                    e,
                    Ptr::new(value),
                    f32::from_bits(time),
                    Ptr::new(old),
                    1,
                    count,
                    0x14
                )
            );
        },
    )
}
