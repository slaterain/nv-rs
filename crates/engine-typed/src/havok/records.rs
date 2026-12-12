//! Havok class upgrades, serialized string tables, tree storage and block matrices.
//! SSE arithmetic preserves operand order for NaNs. The inverse uses the current
//! thread's precision when dividing by a pivot.
use super::{type_info_105::release_array, FAMILY};
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn reciprocal(bits: u32) -> u32 {
    let x = 1.0 / x87_load32(bits);
    let value = if crate::native::float_precision() {
        crate::native::round_to_24_bits(x)
    } else {
        x
    };
    crate::native::to_float(value).to_bits()
}

// Typed from 00e030c0
/// No name in the engine map: reads the word at `base + [cursor]`, advances the offset stored at
/// `cursor` by 4 and returns the word. The function takes two stack words and pops none
/// (`RET`).
pub fn read_serialized_word(e: &mut Engine, base: u32, cursor: Ptr) -> u32 {
    let offset = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), offset.wrapping_add(4));
    e.mem.u32(offset.wrapping_add(base))
}

// Typed from 00e02f30
/// No name in the engine map: skips a string in a packed table. The string starts at
/// `base + [cursor]`; the offset stored at `cursor` grows by its length plus the terminator,
/// rounded up to a multiple of 4 (the terminator always counts: a length of 3 adds 4, 4 adds
/// 8). Returns the address of the string. The function takes two stack words and pops none
/// (`RET`).
pub fn read_padded_string(e: &mut Engine, base: u32, cursor: Ptr) -> u32 {
    let offset = e.mem.u32(cursor.addr());
    let string = base.wrapping_add(offset);
    let mut length: u32 = 0;
    while e.mem.u8(string.wrapping_add(length)) != 0 {
        length = length.wrapping_add(1);
    }
    length = length.wrapping_add(1);
    while length & 3 != 0 {
        length = length.wrapping_add(1);
    }
    e.mem.set_u32(cursor.addr(), offset.wrapping_add(length));
    string
}

/// The loop of `00e02f60` and `00e03010`: walks the packed table that starts at
/// `[this + start]` (`start` is the offset of the field; the field after it is the end) read
/// through `00e030c0` and `00e02f30`, appending a pair (string address, value + `shift`) to the
/// 8-byte-element array at `array` for every entry until the offset reaches the table's size or
/// `00e030c0` answers `-1`. The array grows by `00c90940` when its size equals its capacity.
fn collect_strings(e: &mut Engine, this: u32, start: u32, shift: u32, array: u32) {
    let first = e.mem.u32(this + start);
    let size = e.mem.u32(this + start + 4).wrapping_sub(first) as i32;
    let table = first.wrapping_add(shift);
    if size <= 0 {
        return;
    }
    e.with_stack(4, |e, cursor_slot| {
        e.mem.set_u32(cursor_slot.addr(), 0);
        loop {
            let value = typed_call!(
                FAMILY,
                0x00e0_30c0,
                read_serialized_word(e, table, cursor_slot)
            );
            if value == u32::MAX {
                break;
            }
            let string = typed_call!(
                FAMILY,
                0x00e0_2f30,
                read_padded_string(e, table, cursor_slot)
            );
            let heap = allocator(e);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            if e.mem.u32(array + 4) == capacity {
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    super::world::reserve_more(e, Ptr::new(heap), Ptr::new(array), 8i32)
                );
            }
            let count = e.mem.u32(array + 4);
            let slot = e.mem.u32(array).wrapping_add(count.wrapping_mul(8));
            e.mem.set_u32(array + 4, count.wrapping_add(1));
            e.mem.set_u32(slot, string);
            e.mem.set_u32(slot + 4, value.wrapping_add(shift));
            let cursor = e.mem.u32(cursor_slot.addr());
            let first = e.mem.u32(this + start);
            let remaining = e.mem.u32(this + start + 4).wrapping_sub(first) as i32;
            if (cursor as i32) >= remaining {
                break;
            }
        }
    });
}

// Typed from 00e02f60
/// No name in the engine map: reads a packed table of `(value, string)` entries between the
/// pointers at `this + 0x24` and `this + 0x28` (data base `shift` added to the first pointer) and
/// appends `(string address, value + shift)` pairs to the 8-byte-element `hkArray`-shaped array
/// at `array` (see the loop in `collect_strings`). Stops when the cursor passes the table or a
/// value of `-1` is read. The class is unconfirmed.
pub fn collect_first_table(e: &mut Engine, this: Ptr, shift: u32, array: Ptr) {
    collect_strings(e, this.addr(), 0x24, shift, array.addr());
}

// Typed from 00e03010
/// No name in the engine map: the same as `00e02f60` for the table between the pointers at
/// `this + 0x28` and `this + 0x2c`. The class is unconfirmed.
pub fn collect_second_table(e: &mut Engine, this: Ptr, shift: u32, array: Ptr) {
    collect_strings(e, this.addr(), 0x28, shift, array.addr());
}

// Typed from 00e04a60
/// Unnamed in the engine map (cdecl, one word `record`; the code in `updateMetadataInplace` at
/// `00e04d5c` stores its address): when the byte at `record + 0xc` is `0x14` and the byte at
/// `record + 0xd` is 2, they become `0x1d` and 0.
pub fn upgrade_member_kind(e: &mut Engine, record: Ptr) {
    let at = record.addr();
    if e.mem.u8(at.wrapping_add(0xc)) == 0x14 && e.mem.u8(at.wrapping_add(0xd)) == 2 {
        e.mem.set_u8(at.wrapping_add(0xc), 0x1d);
        e.mem.set_u8(at.wrapping_add(0xd), 0);
    }
}

// Typed from 00e04a80
/// Unnamed in the engine map (cdecl, one word `record`; the code in `updateMetadataInplace` at
/// `00e04d72` stores its address). The record keeps two bytes at `+0xc` and `+0xd` and a 16-bit
/// flag word at `+0x10`. When the byte at `+0xc` is `0x13`, it takes the byte at `+0xd`, that one
/// becomes 0 and bit `0x400` is set in the flag word. Then, when the byte at `+0xc` is `0x18` or
/// `0x1f`: the flag bit `8` (tested on the low byte) is cleared and the byte at `+0xd` set to 4;
/// then flag bit `0x10` is cleared and the byte at `+0xd` set to 6; then flag bit `0x20` is
/// cleared and the byte at `+0xd` set to 8; each in turn, tested on the flag byte as the earlier
/// ones left it.
pub fn upgrade_member_flags(e: &mut Engine, record: Ptr) {
    let at = record.addr();
    let flags = at.wrapping_add(0x10);
    if e.mem.u8(at.wrapping_add(0xc)) == 0x13 {
        let next = e.mem.u8(at.wrapping_add(0xd));
        e.mem.set_u8(at.wrapping_add(0xc), next);
        e.mem.set_u8(at.wrapping_add(0xd), 0);
        let word = e.mem.u16(flags) | 0x400;
        e.mem.set_u16(flags, word);
    }
    let kind = e.mem.u8(at.wrapping_add(0xc));
    if kind == 0x18 || kind == 0x1f {
        if e.mem.u8(flags) & 8 != 0 {
            e.mem.set_u8(at.wrapping_add(0xd), 4);
            let word = e.mem.u16(flags) & 0xfff7;
            e.mem.set_u16(flags, word);
        }
        if e.mem.u8(flags) & 0x10 != 0 {
            e.mem.set_u8(at.wrapping_add(0xd), 6);
            let word = e.mem.u16(flags) & 0xffef;
            e.mem.set_u16(flags, word);
        }
        if e.mem.u8(flags) & 0x20 != 0 {
            e.mem.set_u8(at.wrapping_add(0xd), 8);
            let word = e.mem.u16(flags) & 0xffdf;
            e.mem.set_u16(flags, word);
        }
    }
}

// Typed from 00e04d90
/// No name in the engine map: runs `hkClass::updateMetadataInplace` (`00e04d30`, with the
/// version `version`) over every class of a null-terminated array of class pointers (`classes`).
/// A three-word `hkMap` (`{0, 0, -1}`: no storage, no elements, hash mask `-1`) on the stack is
/// reserved first through `hkMapBase<unsigned long,unsigned long>::reserve` (`00cb1fe0`, `this`
/// = the map, the allocator and 0), passed to every update, then cleared and deallocated
/// (`00cb1a90`, `this` = the map, the allocator) and finished with `00a29680` (`this` = the map).
/// The function takes two stack words and pops none (`RET`) and returns nothing.
pub fn update_class_list(e: &mut Engine, classes: Ptr, version: u32) {
    e.with_stack(12, |e, map| {
        e.mem.set_u32(map.addr(), 0);
        e.mem.set_u32(map.addr() + 4, 0);
        e.mem.set_u32(map.addr() + 8, 0xffff_ffff);
        let heap = allocator(e);
        e.call(0x00cb_1fe0, &args![map, heap, 0u32]);
        let mut index = 0u32;
        let mut class = e.mem.u32(classes.addr());
        while class != 0 {
            e.call(0x00e0_4d30, &args![class, map, version]);
            class = e.mem.u32(classes.addr() + index * 4 + 4);
            index += 1;
        }
        let heap = allocator(e);
        e.call(0x00cb_1a90, &args![map, heap]);
        e.call(0x00a2_9680, &args![map]);
    });
}

// Typed from 00e05100
/// No name in the engine map: stores `value` at `this + 8`. The function takes two stack words
/// (`RET 8`); the second is never read. The class is unconfirmed.
pub fn set_object_value(e: &mut Engine, this: Ptr, value: u32, _unused_1: u32) {
    e.mem.set_u32(this.addr() + 8, value);
}

// Typed from 00e05c20
/// No name in the engine map: releases a node and its children (`this` in `ECX`). The node
/// holds two `hkArray`-shaped triples (data, size, capacity and flags) of pointers: the first at
/// `+0` and the second at `+0xc`. When the first array owns its storage (capacity word not
/// negative) every non-null pointer in it is returned to the allocator (slot `8`, `0x200`
/// bytes). When the second one does, every non-null pointer in it is released recursively (this
/// function on it) and then returned (`0x20` bytes). Then both arrays release their storage
/// (4-byte elements), the second one first, as `hkArray::clearAndDeallocate`. The class is
/// unconfirmed.
pub fn release_tree(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if (e.mem.u32(base + 8) as i32) >= 0 {
        let mut index = 0u32;
        while (index as i32) < (e.mem.u32(base + 4) as i32) {
            let element = e.mem.u32(e.mem.u32(base) + index * 4);
            if element != 0 {
                let heap = allocator(e);
                e.vcall(heap, 8, &args![element, 0x200u32]);
            }
            index += 1;
        }
    }
    if (e.mem.u32(base + 0x14) as i32) >= 0 {
        let mut index = 0u32;
        while (index as i32) < (e.mem.u32(base + 0x10) as i32) {
            let element = e.mem.u32(e.mem.u32(base + 0xc) + index * 4);
            if element != 0 {
                typed_call!(FAMILY, 0x00e0_5c20, release_tree(e, Ptr::new(element)));
                let heap = allocator(e);
                e.vcall(heap, 8, &args![element, 0x20u32]);
            }
            index += 1;
        }
    }
    release_array(e, base + 0xc, 4);
    release_array(e, base, 4);
}

// Typed from 00e05d10
/// No name in the engine map: a destructor (`this` in `ECX`). It writes the vtable word
/// `010d77d8`, releases the referenced objects at `+8` and `+0xc` when they are not null
/// (`00c905b0`, `this` = the object), releases the tree at `this + 0x114` (`00e05c20`) and
/// empties three `hkArray`-shaped triples: at `+0x68` (1-byte elements), `+0x5c` (32-byte
/// elements) and `+0x50` (1-byte elements); the last step is the vtable word `0102e388`. The
/// class is unconfirmed.
pub fn release_table(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010d_77d8);
    let first = e.mem.u32(base + 8);
    if first != 0 {
        e.call(0x00c9_05b0, &args![first]);
    }
    let second = e.mem.u32(base + 0xc);
    if second != 0 {
        e.call(0x00c9_05b0, &args![second]);
    }
    typed_call!(FAMILY, 0x00e0_5c20, release_tree(e, Ptr::new(base + 0x114)));
    release_array(e, base + 0x68, 1);
    release_array(e, base + 0x5c, 32);
    release_array(e, base + 0x50, 1);
    e.mem.set_u32(base, 0x0102_e388);
}

// Typed from 00e05de0
/// No name in the engine map: reverses the bytes of each of the four words (16 bytes) at
/// `words` (an endianness swap). The function takes one stack word and pops none (`RET`) and
/// returns nothing.
pub fn swap_four_words(e: &mut Engine, words: Ptr) {
    for word in 0..4 {
        let at = words.addr().wrapping_add(4 * word);
        let value = e.mem.u32(at);
        e.mem.set_u32(at, value.swap_bytes());
    }
}

// Typed from 00e0ac80
/// Deleting destructor: runs the base destructor (`0x00e0_9bd0`) on `this` and, when bit 0 of
/// `flags` is set, returns the block to the memory router's allocator (slot `8`) with the
/// 16-bit size kept at `this + 4`. Returns `this`. The class is unconfirmed.
pub fn destroy_storage(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e0_9bd0, &args![this]);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

/// The address of record `index` (`0x14` bytes each; the index is signed and the address
/// arithmetic wraps) of the array at `array`.
fn record_address(array: u32, index: i32) -> u32 {
    array.wrapping_add((index as u32).wrapping_mul(0x14))
}

/// Exchanges the five words of two records.
fn swap_records(e: &mut Engine, first: u32, second: u32) {
    let first_words: [u32; 5] = std::array::from_fn(|word| e.mem.u32(first + 4 * index_word(word)));
    let second_words: [u32; 5] =
        std::array::from_fn(|word| e.mem.u32(second + 4 * index_word(word)));
    for (word, (from_first, from_second)) in first_words.into_iter().zip(second_words).enumerate() {
        let at = 4 * index_word(word);
        e.mem.set_u32(first + at, from_second);
        e.mem.set_u32(second + at, from_first);
    }
}

// Typed from 00e0ab60
/// No name in the engine map: a recursive quicksort over `0x14`-byte records, ascending by the
/// float key at `+8`, for the index range `lo..=hi` of the array at `array` (the fourth stack
/// word `extra` is only passed on to the recursive calls). The pivot is the key of the middle
/// record (`(lo + hi) >> 1`, signed) loaded onto the x87 stack once per pass; the scans compare
/// with `FCOMP`: the left scan goes on while the key is below the pivot, the right scan while
/// the pivot is below the key (a NaN stops both). The two scans' records are exchanged whole
/// when they differ; then the left part is sorted by a recursive call when `lo < j`, and the
/// loop goes on with `lo = i` while `i < hi`. The function takes four stack words and pops none
/// (`RET`) and returns nothing.
pub fn sort_records(e: &mut Engine, array: u32, lo: i32, hi: i32, extra: u32) {
    let mut lo = lo;
    loop {
        let middle = lo.wrapping_add(hi) >> 1;
        let pivot = x87_load32(e.mem.u32(record_address(array, middle) + 8));
        let mut i = lo;
        let mut j = hi;
        loop {
            while x87_load32(e.mem.u32(record_address(array, i) + 8)) < pivot {
                i = i.wrapping_add(1);
            }
            while pivot < x87_load32(e.mem.u32(record_address(array, j) + 8)) {
                j = j.wrapping_sub(1);
            }
            if j < i {
                break;
            }
            if j != i {
                swap_records(e, record_address(array, j), record_address(array, i));
            }
            j = j.wrapping_sub(1);
            i = i.wrapping_add(1);
            if i > j {
                break;
            }
        }
        if lo < j {
            typed_call!(FAMILY, 0x00e0_ab60, sort_records(e, array, lo, j, extra));
        }
        lo = i;
        if i >= hi {
            return;
        }
    }
}

// Typed from 00e10740
/// No name in the engine map: a "less than" comparison for a sort, cdecl, two stack words (nothing
/// popped): answers 1 when the float at +4 of `b` is greater than the float at +4 of `a`
/// (`FCOMPP` with the exe's `TEST AH, 0x41` / `JNZ`: equal and unordered answer 0), else 0. Ghidra made no function here; the address is pushed at 00e0fd23.
pub fn compare_second_lane(e: &mut Engine, a: u32, b: u32) -> u32 {
    u32::from(e.mem.f32(b + 4) > e.mem.f32(a + 4))
}

// Typed from 00e10a00
/// No name in the engine map: clears the word at `this` and returns `this` (`EAX`). The class is
/// unconfirmed.
pub fn clear_pointer(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    this
}

/// `hkMatrix3_setMulMat3Mat3` (Xbox PDB, `00cd5530`): cdecl `(out, a, b)`.
const MATRIX3_SET_MUL: u32 = 0x00cd_5530;

/// Four lanes as raw bits, so that NaN payloads travel unchanged.
type Lanes = [u32; 4];

fn is_nan_bits(bits: u32) -> bool {
    bits & 0x7f80_0000 == 0x7f80_0000 && bits & 0x007f_ffff != 0
}

/// The NaN an SSE arithmetic lane (`ADDPS`, `SUBPS`, `MULPS`) gives, or `None` when neither
/// operand is a NaN (Intel SDM vol. 1, table 4-7, SSE column): a NaN in the first (destination)
/// operand wins, otherwise the second; the result is quieted.
fn sse_nan(first: u32, second: u32) -> Option<u32> {
    if is_nan_bits(first) {
        Some(x87_quiet_bits(first))
    } else if is_nan_bits(second) {
        Some(x87_quiet_bits(second))
    } else {
        None
    }
}

fn lane_add(first: u32, second: u32) -> u32 {
    sse_nan(first, second)
        .unwrap_or_else(|| (f32::from_bits(first) + f32::from_bits(second)).to_bits())
}

fn lane_sub(first: u32, second: u32) -> u32 {
    sse_nan(first, second)
        .unwrap_or_else(|| (f32::from_bits(first) - f32::from_bits(second)).to_bits())
}

fn lane_mul(first: u32, second: u32) -> u32 {
    sse_nan(first, second)
        .unwrap_or_else(|| (f32::from_bits(first) * f32::from_bits(second)).to_bits())
}

/// `ADDPS first, second`.
fn add_ps(first: Lanes, second: Lanes) -> Lanes {
    std::array::from_fn(|lane| lane_add(first[lane], second[lane]))
}

/// `SUBPS first, second`.
fn sub_ps(first: Lanes, second: Lanes) -> Lanes {
    std::array::from_fn(|lane| lane_sub(first[lane], second[lane]))
}

/// `MULPS first, second`.
fn mul_ps(first: Lanes, second: Lanes) -> Lanes {
    std::array::from_fn(|lane| lane_mul(first[lane], second[lane]))
}

/// `SHUFPS v, v, 0x00` / `0x55` / `0xaa`: lane `lane` in all four.
fn splat(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
}

fn load_lanes(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| e.mem.u32(at + 4 * index_word(lane)))
}

fn store_lanes(e: &mut Engine, at: u32, v: Lanes) {
    for (lane, bits) in v.into_iter().enumerate() {
        e.mem.set_u32(at + 4 * index_word(lane), bits);
    }
}

/// `__time64` (`00ecadda`): cdecl, a `__time64_t*` (null here); returns the
/// 64-bit time in EDX:EAX.
const TIME64: u32 = 0x00ec_adda;

// Typed from 00e29910
/// No map name. Returns `__time64(0)`.
pub fn current_time(e: &mut Engine) -> u64 {
    e.call(TIME64, &args![0u32]).u64()
}

// Typed from 00e29250
/// No name in the engine map: transposes each of the four 3x3 blocks (`0x30` bytes apart) of
/// the 6x6 matrix at `source` into the matrix at `target`, swapping the two off-diagonal
/// blocks: `hkMatrix3::setTranspose` (`00cd4ba0`, `this` = the destination, the source as the
/// stack word) on `(target, source)`, `(target + 0x30, source + 0x60)`, `(target + 0x60, source
/// + 0x30)` and `(target + 0x90, source + 0x90)`. The decompiler hides the first argument; the
/// disassembly takes `target` from the first stack word and `source` from the second. The
/// function takes two stack words and pops none (`RET`) and returns nothing.
pub fn transpose_blocks(e: &mut Engine, target: Ptr, source: Ptr) {
    let (target, source) = (target.addr(), source.addr());
    typed_call!(
        FAMILY,
        0x00cd_4ba0,
        super::maths::set_transpose(e, Ptr::new(target), Ptr::new(source))
    );
    typed_call!(
        FAMILY,
        0x00cd_4ba0,
        super::maths::set_transpose(e, Ptr::new(target + 0x30), Ptr::new(source + 0x60))
    );
    typed_call!(
        FAMILY,
        0x00cd_4ba0,
        super::maths::set_transpose(e, Ptr::new(target + 0x60), Ptr::new(source + 0x30))
    );
    typed_call!(
        FAMILY,
        0x00cd_4ba0,
        super::maths::set_transpose(e, Ptr::new(target + 0x90), Ptr::new(source + 0x90))
    );
}

// Typed from 00e29290
/// No name in the engine map: adds the twelve vectors (`0xc0` bytes) at `source` to those at
/// `target` (`ADDPS`, aligned loads). The operand order is the compiler's: vectors 0 and 3 are
/// `target + source`, the other ten `source + target`, which only matters for the NaN a lane
/// gives when both are NaNs. The function takes two stack words and pops none (`RET`) and
/// returns nothing.
pub fn add_blocks(e: &mut Engine, target: Ptr, source: Ptr) {
    for vector in 0..12u32 {
        let own = load_lanes(e, target.addr() + 0x10 * vector);
        let other = load_lanes(e, source.addr() + 0x10 * vector);
        let sum = if vector == 0 || vector == 3 {
            add_ps(own, other)
        } else {
            add_ps(other, own)
        };
        store_lanes(e, target.addr() + 0x10 * vector, sum);
    }
}

// Typed from 00e29380
/// No name in the engine map: subtracts the twelve vectors (`0xc0` bytes) at `source` from
/// those at `target` (`SUBPS` with the target as the first operand). The function takes two
/// stack words and pops none (`RET`) and returns nothing.
pub fn subtract_blocks(e: &mut Engine, target: Ptr, source: Ptr) {
    for vector in 0..12u32 {
        let own = load_lanes(e, target.addr() + 0x10 * vector);
        let other = load_lanes(e, source.addr() + 0x10 * vector);
        store_lanes(e, target.addr() + 0x10 * vector, sub_ps(own, other));
    }
}

// Typed from 00e29470
/// No name in the engine map: multiplies two 6x6 matrices stored as 2x2 blocks of 3x3 matrices
/// (`0x30` bytes each, row-major in blocks): `target(r, c) = a(r, 0) * b(0, c) + a(r, 1) *
/// b(1, c)` for the blocks at `target + 0x30 * (2r + c)`, `a + 0x60 * r + 0x30 * k` and `b + 0x60
/// * k + 0x30 * c`. Each term is `hkMatrix3_setMulMat3Mat3` (`00cd5530`, cdecl `(out, a, b)`): the
/// first into a `0x30`-byte stack temporary, the second straight into the target block; then
/// the temporary is added to the block (`ADDPS`: block + temporary for the first two vectors,
/// temporary + block for the third). The function takes three stack words and pops none
/// (`RET`) and returns nothing.
pub fn multiply_blocks(e: &mut Engine, target: Ptr, a: Ptr, b: Ptr) {
    let mut block = target.addr();
    for row in 0..2u32 {
        let left = a.addr() + 0x60 * row;
        for column in 0..2u32 {
            let right = b.addr() + 0x30 * column;
            e.with_stack(0x30, |e, temporary| {
                e.call(MATRIX3_SET_MUL, &args![temporary, left, right]);
                e.call(MATRIX3_SET_MUL, &args![block, left + 0x30, right + 0x60]);
                for vector in 0..3u32 {
                    let own = load_lanes(e, block + 0x10 * vector);
                    let extra = load_lanes(e, temporary.addr() + 0x10 * vector);
                    let sum = if vector == 2 {
                        add_ps(extra, own)
                    } else {
                        add_ps(own, extra)
                    };
                    store_lanes(e, block + 0x10 * vector, sum);
                }
            });
            block += 0x30;
        }
    }
}

// Typed from 00e29510
/// No name in the engine map: the product of a 6x6 matrix at `a` (twelve vectors: four 3x3
/// blocks of three vectors, `0x30` bytes each) with the 6-vector at `b` (two vectors, the
/// components x, y, z of each used), as two result vectors at `target`:
/// `target[0] = (b0 * A[0..3]) + (b1 * A[3..6])` and `target[1] = (b1 * A[9..12]) + (b0 *
/// A[6..9])` where `v * A[k..k + 3]` is `((v.y * A[k + 1]) + (v.x * A[k])) + (v.z * A[k + 2])`.
/// The exe reads `b[0]`, `b[1]` and the blocks again after storing `target[0]`, so the loads here
/// happen in the same order. The function takes three stack words and pops none (`RET`) and
/// returns nothing.
pub fn transform_pair(e: &mut Engine, target: Ptr, a: Ptr, b: Ptr) {
    let (target, a, b) = (target.addr(), a.addr(), b.addr());
    // Dot of the vector `v` with the three vectors at `a + 0x10 * k`.
    let combine = |e: &Engine, v: Lanes, k: u32| {
        let first = mul_ps(splat(v, 1), load_lanes(e, a + 0x10 * (k + 1)));
        let second = mul_ps(splat(v, 0), load_lanes(e, a + 0x10 * k));
        let third = mul_ps(splat(v, 2), load_lanes(e, a + 0x10 * (k + 2)));
        add_ps(add_ps(first, second), third)
    };
    let b_first = load_lanes(e, b);
    let sum_a = combine(e, b_first, 0);
    let b_second = load_lanes(e, b + 0x10);
    let sum_b = combine(e, b_second, 3);
    store_lanes(e, target, sum_b);
    let b_first = load_lanes(e, b);
    let sum_c = combine(e, b_first, 6);
    let b_second = load_lanes(e, b + 0x10);
    let sum_d = combine(e, b_second, 9);
    let first = load_lanes(e, target);
    store_lanes(e, target, add_ps(first, sum_a));
    store_lanes(e, target + 0x10, sum_d);
    let second = load_lanes(e, target + 0x10);
    store_lanes(e, target + 0x10, add_ps(second, sum_c));
}

// Typed from 00e29620
/// No name in the engine map: inverts the 6x6 matrix at `source` (`this` = `target` receives
/// the inverse; one stack word, `RET 4`) by Gauss-Jordan elimination without pivoting. The
/// matrix is twelve vectors (three components of each used): row `i < 3` is vector `i` (columns
/// 0-2) and vector `6 + i` (columns 3-5), row `3 + i` is vector `3 + i` and vector `9 + i`.
/// A working copy of the source lives on the stack; the target starts as the identity (ones at
/// vector 0 x, 1 y, 2 z, 9 x, 10 y and 11 z, everything else zero). For each pivot `(b, c)`
/// (`b` in 0..2, `c` in 0..3, the diagonal element `3b + c`, read from vector `9b + c`
/// component `c`) the four vectors of its row (`work[u]`, `work[6 + u]`, `target[u]` and
/// `target[6 + u]`, `u = 3b + c`) are multiplied by `1 / pivot` (x87 division of `1.0`, stored as
/// a `float`); then for every other row `(e, r)` the factor `-work[r + 3 * (e + 2b)][c]` times
/// the pivot row is added to row `3e + r` (`MULPS`, then `ADDPS` with the product first). The
/// reciprocal and the factor go through the x87 stack (`FLD`, `FDIVR`, `FCHS`, `FSTP`), so
/// signalling NaNs come out quiet.
pub fn invert_blocks(e: &mut Engine, this: Ptr, source: Ptr) {
    let inverse = this.addr();
    let mut work: [Lanes; 12] =
        std::array::from_fn(|vector| load_lanes(e, source.addr() + 16 * index_word(vector)));
    for word in 0..48u32 {
        e.mem.set_u32(inverse + 4 * word, 0);
    }
    for (vector, component) in [(0u32, 0u32), (1, 1), (2, 2), (9, 0), (10, 1), (11, 2)] {
        e.mem
            .set_u32(inverse + 16 * vector + 4 * component, 0x3f80_0000);
    }
    for b in 0..2usize {
        for c in 0..3usize {
            let u = 3 * b + c;
            let reciprocal = reciprocal(work[9 * b + c][c]);
            let scale = [reciprocal; 4];
            work[u] = mul_ps(scale, work[u]);
            work[6 + u] = mul_ps(scale, work[6 + u]);
            for vector in [index_word(u), 6 + index_word(u)] {
                let row = load_lanes(e, inverse + 16 * vector);
                store_lanes(e, inverse + 16 * vector, mul_ps(scale, row));
            }
            for block_row in 0..2usize {
                for r in 0..3usize {
                    if block_row == b && r == c {
                        continue;
                    }
                    let factor = x87_quiet_bits(work[r + 3 * (block_row + 2 * b)][c]) ^ 0x8000_0000;
                    let factor = [factor; 4];
                    let target = 3 * block_row + r;
                    work[target] = add_ps(mul_ps(factor, work[u]), work[target]);
                    work[6 + target] = add_ps(mul_ps(factor, work[6 + u]), work[6 + target]);
                    for (from, to) in [(u, target), (6 + u, 6 + target)] {
                        let pivot_row = load_lanes(e, inverse + 16 * index_word(from));
                        let old = load_lanes(e, inverse + 16 * index_word(to));
                        store_lanes(
                            e,
                            inverse + 16 * index_word(to),
                            add_ps(mul_ps(factor, pivot_row), old),
                        );
                    }
                }
            }
        }
    }
}

// Typed from 00e298f0
/// Thunk with two stack words: `p1` goes in `ECX` and `p2` on the stack to `00e29620` (the
/// 6x6 inverse: `this` = `p1`, source = `p2`). The function pops none (`RET`); the result in
/// `EAX` is the callee's leftover and not meaningful.
pub fn set_inverse(e: &mut Engine, this: Ptr, source: Ptr) {
    typed_call!(FAMILY, 0x00e2_9620, invert_blocks(e, this, source));
}

fn index_word(index: usize) -> u32 {
    u32::try_from(index).expect("fixed-size matrix or record index")
}
