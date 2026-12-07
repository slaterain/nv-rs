//! `NiAnimationKey`'s common functions : an Euler
//! rotation key built from three key sequences, `CopySequence` (the keys of a time range copied
//! into a new array with their times made relative to the range's start) and
//! `GuaranteeKeyAtStartAndEnd` (a key added at both ends through the per-type table function).
//!
//! The floats go through the x87 stack ([`engine_core::x87`]), as the exe's do: a key's time is
//! loaded with `FLD dword` (a signalling NaN quieted), compared with `FCOM` (plain `f64`
//! comparisons answer the same, a NaN unordered), and a copied key's relative time is `FSUB` then
//! `FSTP dword`, rounded once by the running thread's control word. The per-key-type tables in
//! `.data` (key sizes and function pointers) are read at their addresses, and the functions they
//! hold are called by address.

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, Engine};

/// The key type the code treats as a three-sequence (Euler) rotation key.
const EULER_KEY: u32 = 4;
/// The per-key-type tables in `.data` (filled at start-up), indexed by `type + 6 * content`: the
/// key sizes (bytes, `011f3758`), the functions `GuaranteeKeyAtStartAndEnd` calls (`011f3810`,
/// `cdecl (time, &keys, &count)`), the array makers `CopySequence` calls (`011f3930`, `cdecl
/// (count)`, answering the new array) and the key copies it calls (`011f39c0`, `cdecl (&to,
/// &from)`).
const KEY_SIZES: u32 = 0x011f_3758;
const START_AND_END_FUNCTIONS: u32 = 0x011f_3810;
const ARRAY_FUNCTIONS: u32 = 0x011f_3930;
const COPY_FUNCTIONS: u32 = 0x011f_39c0;
/// The memory manager (`011f6238`) and its allocate (`00aa3e40`, `thiscall`, one word; a
/// HeapReplacer row may replace it, so it is called by address).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
/// `NiQuaternion`'s constructor from four floats (`00a6db50`, `thiscall`, `RET 0x10`).
const QUATERNION_CONSTRUCTOR: u32 = 0x00a6_db50;
/// The base constructor `00a3d540` starts with (`00a29ad0`, `thiscall`).
const ROTATION_KEY_BASE_CONSTRUCTOR: u32 = 0x00a2_9ad0;

/// `NiEulerRotKey` (Xbox PDB, 0x48 bytes; the PC code uses the same offsets): `m_quat` +4 (the
/// `NiRotKey` part), `m_uiNumKeys[3]` +0x14, `m_eType[3]` +0x20, `m_ucSizes[3]` +0x2c,
/// `m_apkKeys[3]` +0x30, `m_uiLastIdx[3]` +0x3c.
const EULER_QUATERNION: u32 = 0x4;
const EULER_NUM_KEYS: u32 = 0x14;
const EULER_TYPES: u32 = 0x20;
const EULER_SIZES: u32 = 0x2c;
const EULER_KEYS: u32 = 0x30;
const EULER_LAST_INDEX: u32 = 0x3c;
const EULER_KEY_SIZE: u32 = 0x48;

/// An address as an untyped pointer.
#[inline(always)]
fn ptr(addr: u32) -> Ptr {
    Ptr::new(addr)
}

/// A word as a signed integer.
#[inline(always)]
fn signed(word: u32) -> i32 {
    i32::from_le_bytes(word.to_le_bytes())
}

/// A table word: the entry `index` of the word table at `table`.
fn table_word(e: &Engine, table: u32, index: u32) -> u32 {
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00a3d540
/// The Euler rotation key's constructor (no Xbox PDB name; `thiscall`, nine stack words, `RET
/// 0x24`): fills an `NiEulerRotKey` from three key sequences, each given as (keys, count, type):
/// the base constructor (`00a29ad0`), the arrays, counts and types, the last indices 0, and each
/// sequence's key size from the size table by its type (0 for an empty sequence).
#[allow(clippy::too_many_arguments)]
pub fn construct_euler_rot_key(
    e: &mut Engine,
    this: Ptr,
    keys_0: u32,
    count_0: u32,
    type_0: u32,
    keys_1: u32,
    count_1: u32,
    type_1: u32,
    keys_2: u32,
    count_2: u32,
    type_2: u32,
) {
    e.call(ROTATION_KEY_BASE_CONSTRUCTOR, &args![this]);
    let at = |offset: u32| this.addr().wrapping_add(offset);
    e.mem.set_u32(at(EULER_NUM_KEYS), count_0);
    e.mem.set_u32(at(EULER_TYPES), type_0);
    e.mem.set_u32(at(EULER_KEYS), keys_0);
    e.mem.set_u32(at(EULER_KEYS + 4), keys_1);
    e.mem.set_u32(at(EULER_NUM_KEYS + 4), count_1);
    e.mem.set_u32(at(EULER_NUM_KEYS + 8), count_2);
    e.mem.set_u32(at(EULER_TYPES + 4), type_1);
    e.mem.set_u32(at(EULER_TYPES + 8), type_2);
    e.mem.set_u32(at(EULER_KEYS + 8), keys_2);
    for i in 0..3 {
        e.mem.set_u32(at(EULER_LAST_INDEX + 4 * i), 0);
    }
    for i in 0..3 {
        let size = if e.mem.u32(at(EULER_NUM_KEYS + 4 * i)) == 0 {
            0
        } else {
            let key_type = e.mem.u32(at(EULER_TYPES + 4 * i));
            e.mem.u8(KEY_SIZES.wrapping_add(key_type))
        };
        e.mem.set_u8(at(EULER_SIZES + i), size);
    }
}

/// `CopySequence`'s counting test of one key time against `begin` and `end` (x87 compares):
/// `None` when the key is after `end` (the count stops), otherwise whether it is counted (not
/// before `begin`; a NaN time is counted).
fn in_range(time: f64, begin: f64, end: f64) -> Option<bool> {
    if time < begin {
        return Some(false);
    }
    if time > end {
        return None;
    }
    Some(true)
}

// Typed from 00a3d630
/// `NiAnimationKey::CopySequence` (Xbox PDB; `cdecl (content, type, keys, count, begin, end, &new
/// keys, &new count)`): the keys from `begin` to `end` copied into a new array with their times
/// made relative to `begin`.
///
/// For an Euler rotation key (type 4), each of the three sequences of the key at `keys` is copied
/// by itself (content 0) and the results go into a new one-element `NiEulerRotKey` array from the
/// memory manager (0x4C bytes: the count word 1, then the key: its quaternion constructed from
/// four zeros, every count, type, array and last index 0 and the sizes 0; the time is not set),
/// which `00a3d540` then fills (the exe runs it on address 0 when the allocation failed); the new
/// count is 1.
///
/// Otherwise, with the key size from the size table (`type + 6 * content`), the keys are counted
/// first (four at a time while more than three are left, the count compared as signed for the
/// start; a key before `begin` is skipped, the first after `end` stops the count, a NaN time is
/// counted). No key: no array. Else the array maker makes the array, and each key in range is
/// copied (the copy function) to the next slot and its time set to `time - begin`, stopping at the
/// first after `end`.
#[allow(clippy::too_many_arguments)]
pub fn copy_sequence(
    e: &mut Engine,
    content: u32,
    key_type: u32,
    keys: Ptr,
    count: u32,
    begin: f32,
    end: f32,
    new_keys: Ptr,
    new_count: Ptr,
) {
    let begin_bits = x87_quiet_bits(begin.to_bits());
    let end_bits = x87_quiet_bits(end.to_bits());
    if key_type == EULER_KEY {
        let euler = keys.addr();
        // The exe's locals: the three types, counts and arrays.
        e.with_stack(0x24, |e, frame| {
            let types = frame.addr();
            let counts = types + 0xc;
            let arrays = types + 0x18;
            for i in 0..3 {
                let sub_type = e.mem.u32(euler + EULER_TYPES + 4 * i);
                let sub_count = e.mem.u32(euler + EULER_NUM_KEYS + 4 * i);
                let sub_keys = e.mem.u32(euler + EULER_KEYS + 4 * i);
                e.mem.set_u32(types + 4 * i, sub_type);
                copy_sequence(
                    e,
                    0,
                    sub_type,
                    ptr(sub_keys),
                    sub_count,
                    f32::from_bits(begin_bits),
                    f32::from_bits(end_bits),
                    ptr(arrays + 4 * i),
                    ptr(counts + 4 * i),
                );
            }
            let block = e
                .call(
                    MEMORY_MANAGER_ALLOCATE,
                    &args![MEMORY_MANAGER, EULER_KEY_SIZE + 4],
                )
                .u32();
            let key = if block == 0 {
                0
            } else {
                let key = block + 4;
                e.mem.set_u32(block, 1);
                e.call(
                    QUATERNION_CONSTRUCTOR,
                    &args![key + EULER_QUATERNION, 0u32, 0u32, 0u32, 0u32],
                );
                for offset in [
                    EULER_NUM_KEYS,
                    EULER_NUM_KEYS + 4,
                    EULER_NUM_KEYS + 8,
                    EULER_KEYS,
                    EULER_KEYS + 4,
                    EULER_KEYS + 8,
                    EULER_TYPES,
                    EULER_TYPES + 4,
                    EULER_TYPES + 8,
                    EULER_LAST_INDEX,
                    EULER_LAST_INDEX + 4,
                    EULER_LAST_INDEX + 8,
                ] {
                    e.mem.set_u32(key + offset, 0);
                }
                for i in 0..3 {
                    e.mem.set_u8(key + EULER_SIZES + i, 0);
                }
                key
            };
            e.mem.set_u32(new_keys.addr(), key);
            e.mem.set_u32(new_count.addr(), 1);
            let word = |e: &Engine, at: u32| e.mem.u32(at);
            let (k0, n0, t0) = (word(e, arrays), word(e, counts), word(e, types));
            let (k1, n1, t1) = (word(e, arrays + 4), word(e, counts + 4), word(e, types + 4));
            let (k2, n2, t2) = (word(e, arrays + 8), word(e, counts + 8), word(e, types + 8));
            let key = e.mem.u32(new_keys.addr());
            construct_euler_rot_key(e, ptr(key), k0, n0, t0, k1, n1, t1, k2, n2, t2);
        });
        return;
    }
    let index = key_type.wrapping_add(content.wrapping_mul(6));
    let begin = x87_load32(begin_bits);
    let end = x87_load32(end_bits);
    e.mem.set_u32(new_count.addr(), 0);
    let size = u32::from(e.mem.u8(KEY_SIZES.wrapping_add(index)));
    let time = |e: &Engine, key: u32| x87_load32(e.mem.u32(key));
    let counted = |e: &mut Engine| {
        let n = e.mem.u32(new_count.addr()).wrapping_add(1);
        e.mem.set_u32(new_count.addr(), n);
    };
    let mut i = 0u32;
    let mut stopped = false;
    if signed(count) >= 4 {
        let mut key = keys.addr();
        loop {
            for k in 0..4 {
                let at = key.wrapping_add(k * size);
                match in_range(time(e, at), begin, end) {
                    None => {
                        stopped = true;
                        break;
                    }
                    Some(true) => counted(e),
                    Some(false) => {}
                }
            }
            if stopped {
                break;
            }
            key = key.wrapping_add(4 * size);
            i = i.wrapping_add(4);
            if i >= count.wrapping_sub(3) {
                break;
            }
        }
    }
    if !stopped && i < count {
        let mut key = size.wrapping_mul(i).wrapping_add(keys.addr());
        loop {
            match in_range(time(e, key), begin, end) {
                None => break,
                Some(true) => counted(e),
                Some(false) => {}
            }
            i = i.wrapping_add(1);
            key = key.wrapping_add(size);
            if i >= count {
                break;
            }
        }
    }
    let total = e.mem.u32(new_count.addr());
    if total == 0 {
        e.mem.set_u32(new_keys.addr(), 0);
        return;
    }
    let maker = table_word(e, ARRAY_FUNCTIONS, index);
    let array = e.call(maker, &args![total]).u32();
    e.mem.set_u32(new_keys.addr(), array);
    let copy = table_word(e, COPY_FUNCTIONS, index);
    e.mem.set_u32(new_count.addr(), 0);
    let mut key = keys.addr();
    let mut i = 0u32;
    while i < count {
        let key_time = time(e, key);
        if key_time.partial_cmp(&begin) != Some(core::cmp::Ordering::Less) {
            if end < key_time {
                return;
            }
            let slot = e
                .mem
                .u32(new_count.addr())
                .wrapping_mul(size)
                .wrapping_add(e.mem.u32(new_keys.addr()));
            e.call(copy, &args![slot, key]);
            let relative = x87_sub(time(e, key), begin);
            e.mem.set_u32(slot, x87_store32(relative));
            counted(e);
        }
        i = i.wrapping_add(1);
        key = key.wrapping_add(size);
    }
}

// Typed from 00a3d930
/// `NiAnimationKey::GuaranteeKeyAtStartAndEnd` (Xbox PDB; `cdecl (content, type, &keys, &count,
/// begin, end)`): for an Euler rotation key (type 4), each non-empty sequence of the key at `*keys`
/// goes through this function itself (content 0) on a copy of its array and count, which are
/// stored back with the type, the last index 0 and the size from the size table; otherwise,
/// unless there is exactly one key and it is at `begin`, the table function for `type + 6 *
/// content` runs at `begin` and then at `end`.
pub fn guarantee_key_at_start_and_end(
    e: &mut Engine,
    content: u32,
    key_type: u32,
    keys: Ptr,
    count: Ptr,
    begin: f32,
    end: f32,
) {
    let begin_bits = x87_quiet_bits(begin.to_bits());
    let end_bits = x87_quiet_bits(end.to_bits());
    if key_type == EULER_KEY {
        let euler = e.mem.u32(keys.addr());
        // The exe's local (the sequence's array) and the type argument's stack word (its count).
        e.with_stack(8, |e, frame| {
            let sequence_keys = frame.addr();
            let sequence_count = sequence_keys + 4;
            for i in 0..3u32 {
                let sub_count = e.mem.u32(euler + EULER_NUM_KEYS + 4 * i);
                let sub_keys = e.mem.u32(euler + EULER_KEYS + 4 * i);
                let sub_type = e.mem.u32(euler + EULER_TYPES + 4 * i);
                e.mem.set_u32(sequence_keys, sub_keys);
                e.mem.set_u32(sequence_count, sub_count);
                if sub_count != 0 {
                    guarantee_key_at_start_and_end(
                        e,
                        0,
                        sub_type,
                        ptr(sequence_keys),
                        ptr(sequence_count),
                        f32::from_bits(begin_bits),
                        f32::from_bits(end_bits),
                    );
                }
                let sub_count = e.mem.u32(sequence_count);
                let sub_keys = e.mem.u32(sequence_keys);
                e.mem.set_u32(euler + EULER_KEYS + 4 * i, sub_keys);
                e.mem.set_u32(euler + EULER_NUM_KEYS + 4 * i, sub_count);
                e.mem.set_u32(euler + EULER_TYPES + 4 * i, sub_type);
                e.mem.set_u32(euler + EULER_LAST_INDEX + 4 * i, 0);
                let size = e.mem.u8(KEY_SIZES.wrapping_add(sub_type));
                e.mem.set_u8(euler + EULER_SIZES + i, size);
            }
        });
        return;
    }
    let index = key_type.wrapping_add(content.wrapping_mul(6));
    let function = table_word(e, START_AND_END_FUNCTIONS, index);
    if e.mem.u32(count.addr()) == 1 {
        let first = e.mem.u32(keys.addr());
        if x87_load32(begin_bits) == x87_load32(e.mem.u32(first)) {
            return;
        }
    }
    e.call(function, &args![begin_bits, keys, count]);
    e.call(function, &args![end_bits, keys, count]);
}
