//! SpeedTreeRT's frond engine `std::vector` code (the Xbox PDB unit `SpeedTree/frondengine`),
//! native: the `CVec3` store and the `push_back` of the texture vector and of the vector of
//! float vectors.
//!
//! The vectors stay in guest memory where the game made them: the PC `std::vector` is 0x18 bytes
//! (the checked-iterator proxy at `+0`, the first, last and end pointers at `+0xc`, `+0x10`,
//! `+0x14`). The element constructors and the checked inserts are called by address, as the
//! translation calls them. The floats are copied through the x87 stack and quieted as it quiets
//! them.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

/// `_invalid_parameter_noinfo`: where the checked `std::vector` code goes on a bad index.
const INVALID_PARAMETER: u32 = 0x00ec_7c56;

/// The `std::vector` fields.
const FIRST: u32 = 0x0c;
const LAST: u32 = 0x10;
const END: u32 = 0x14;

/// An element count of the `std::vector` at `vector` whose elements are `size` bytes: `(last -
/// first) / size` by the compiler's signed `IDIV` (an arithmetic shift for a power of two).
fn vector_len(e: &Engine, vector: u32, size: i32) -> u32 {
    let bytes = e
        .mem
        .u32(vector.wrapping_add(LAST))
        .wrapping_sub(e.mem.u32(vector.wrapping_add(FIRST))) as i32;
    if size.count_ones() == 1 {
        (bytes >> size.trailing_zeros()) as u32
    } else {
        (bytes / size) as u32
    }
}

/// The capacity of a `std::vector` whose elements are `size` bytes: zero without storage, else
/// `(end - first) / size` as the compiler's signed `IDIV`.
fn vector_capacity(e: &Engine, vector: u32, size: i32) -> u32 {
    if e.mem.u32(vector.wrapping_add(FIRST)) == 0 {
        0
    } else {
        (e.mem
            .u32(vector.wrapping_add(END))
            .wrapping_sub(e.mem.u32(vector.wrapping_add(FIRST))) as i32
            / size) as u32
    }
}

/// A checked iterator at `position` of the vector at `vector`: the invalid-parameter call unless
/// the vector exists and `first <= position <= last`; the vector's proxy, which the iterator holds.
fn checked_iterator(e: &mut Engine, vector: u32, position: u32) -> u32 {
    if vector == 0
        || e.mem.u32(vector.wrapping_add(FIRST)) > position
        || position > e.mem.u32(vector.wrapping_add(LAST))
    {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(vector)
}

/// The `push_back` of the exe's `std::vector` instantiations whose elements are `size` bytes:
/// with spare capacity the element at `value` is constructed at the end by `construct`
/// (`cdecl`: destination, 1, value, the allocator at `this + 8`, two flag bytes the exe leaves
/// uninitialised and zero, passed here as zeros) and the end advanced by `size`; otherwise the
/// checked insert `insert` (`this`, an out iterator, the iterator at the end, the value) is used.
fn push_back_element(
    e: &mut Engine,
    this: Ptr,
    value: Ptr,
    size: i32,
    construct: u32,
    insert: u32,
) {
    let base = this.addr();
    let count = vector_len(e, base, size);
    let capacity = vector_capacity(e, base, size);
    if count < capacity {
        let last = e.mem.u32(base.wrapping_add(LAST));
        e.call(
            construct,
            &args![last, 1u32, value, base.wrapping_add(8), 0u32, 0u32],
        );
        e.mem
            .set_u32(base.wrapping_add(LAST), last.wrapping_add(size as u32));
    } else {
        let last = e.mem.u32(base.wrapping_add(LAST));
        let proxy = checked_iterator(e, base, last);
        e.with_stack(8, |e, out| {
            e.call(insert, &args![this, out, proxy, last, value]);
        });
    }
}

// Typed from 00b1add0
/// Stores three floats (each through the x87 stack) at the `CVec3` `this` (the engine map gives
/// it no name; the code of `00b1ada0` without the return value).
pub fn vec3_store(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) {
    let base = this.addr();
    e.mem.set_u32(base, x87_quiet_bits(x.to_bits()));
    e.mem
        .set_u32(base.wrapping_add(4), x87_quiet_bits(y.to_bits()));
    e.mem
        .set_u32(base.wrapping_add(8), x87_quiet_bits(z.to_bits()));
}

// Typed from 00b1e1e0
/// `push_back` of the texture vector (0x2C-byte elements; the engine map gives it no name):
/// constructs the element at `value` in spare capacity (`00b243a0`) or inserts it at the end
/// (`00b1f6d0`).
pub fn push_texture(e: &mut Engine, this: Ptr, value: Ptr) {
    push_back_element(e, this, value, 0x2C, 0x00b2_43a0, 0x00b1_f6d0);
}

// Typed from 00b1e640
/// `push_back` of the vector of float vectors (0x18-byte elements; the engine map gives it no
/// name): constructs the element at `value` in spare capacity (`00b24580`) or inserts it at the
/// end (`00b1fd50`).
pub fn push_float_vector(e: &mut Engine, this: Ptr, value: Ptr) {
    push_back_element(e, this, value, 0x18, 0x00b2_4580, 0x00b1_fd50);
}
