//! The frond engine's `std::vector` code (`SpeedTree/frondengine`, the Xbox PDB source unit),
//! native, second group: the `push_back` of the vertex, guide and guide-lod vectors and the
//! checked `operator[]` of the 0x38-byte-element vectors.
//!
//! The family runs on both thread kinds, but these functions do no float maths: they compare
//! sizes, copy words and hand elements to the vectors' construct and insert code, so the x87 is
//! not involved.

use super::branch::{checked_iterator, vector_at, vector_len};
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `std::vector` fields: the first element, the last element and the end of storage.
const FIRST: u32 = 0x0c;
const LAST: u32 = 0x10;
const END: u32 = 0x14;

/// The element constructors and checked inserts the pushes reach, by element size: the vertex
/// vector (0x38) constructs with `00b23f60` and inserts with `00b1e840`, the guide vector (0x38)
/// with `00b24180` and `00b1dc50`, the guide-lod vector (0x18) with `00b24290` and `00b1f460`.
const VERTEX_CONSTRUCT: u32 = 0x00b2_3f60;
const VERTEX_INSERT: u32 = 0x00b1_e840;
const GUIDE_CONSTRUCT: u32 = 0x00b2_4180;
const GUIDE_INSERT: u32 = 0x00b1_dc50;
const GUIDE_LOD_CONSTRUCT: u32 = 0x00b2_4290;
const GUIDE_LOD_INSERT: u32 = 0x00b1_f460;

/// The capacity of a `std::vector` whose elements are `size` bytes: zero without storage, else
/// `(end - first) / size` as the compiler's signed `IDIV`.
fn vector_capacity(e: &Engine, vector: u32, size: i32) -> u32 {
    if e.mem.u32(vector.wrapping_add(FIRST)) == 0 {
        0
    } else {
        let bytes = e
            .mem
            .u32(vector.wrapping_add(END))
            .wrapping_sub(e.mem.u32(vector.wrapping_add(FIRST))) as i32;
        (bytes / size) as u32
    }
}

/// The `push_back` of the exe's `std::vector` instantiations whose elements are `size` bytes,
/// as the translation's helper of the same name: with spare capacity the element at `value` is
/// constructed at the end by `construct` (`cdecl`: destination, 1, value, the allocator at
/// `this + 8`, two flag bytes the exe leaves uninitialised and zero, passed here as zeros) and the
/// end advanced by `size`; otherwise the checked insert `insert` (`this`, an out iterator, the
/// iterator at the end, the value) is used.
fn push_element(e: &mut Engine, this: Ptr, value: Ptr, size: i32, construct: u32, insert: u32) {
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

// Typed from 00b1d980
/// `push_back` of the vertex vector (`std::vector<SFrondVertex>`, 0x38-byte elements; the engine
/// map gives it no name): constructs the element at `value` in spare capacity (`00b23f60`) or
/// inserts it at the end (`00b1e840`).
pub fn push_vertex(e: &mut Engine, this: Ptr, value: Ptr) {
    push_element(e, this, value, 0x38, VERTEX_CONSTRUCT, VERTEX_INSERT);
}

// Typed from 00b1db00
/// The checked `operator[]` of the 0x38-byte-element vectors (the engine map gives it no name):
/// the address of element `index`; an index not below the element count takes the
/// invalid-parameter path.
pub fn element_at(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    Ptr::new(vector_at(e, this.addr(), index, 0x38))
}

// Typed from 00b1db40
/// `push_back` of the guide vector (`std::vector<SFrondGuide>`, 0x38-byte elements; the engine
/// map gives it no name): constructs the element at `value` in spare capacity (`00b24180`) or
/// inserts it at the end (`00b1dc50`).
pub fn push_guide(e: &mut Engine, this: Ptr, value: Ptr) {
    push_element(e, this, value, 0x38, GUIDE_CONSTRUCT, GUIDE_INSERT);
}

// Typed from 00b1df80
/// `push_back` of the guide-lod vector (a vector of guide vectors, 0x18-byte elements; the engine
/// map gives it no name): constructs the element at `value` in spare capacity (`00b24290`) or
/// inserts it at the end (`00b1f460`).
pub fn push_guide_lod(e: &mut Engine, this: Ptr, value: Ptr) {
    push_element(e, this, value, 0x18, GUIDE_LOD_CONSTRUCT, GUIDE_LOD_INSERT);
}
