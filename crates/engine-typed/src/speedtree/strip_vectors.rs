//! Checked vectors of strip lengths and strips, and remapping a vertex into a texture rectangle.
//!
//! Arithmetic uses the x87 helpers at the running thread's precision (24 bits on main, 53 on
//! loaders), including the wide exponent, double rounding at float stores and NaN payload choice.

use super::FAMILY;
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::typed_call;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, Engine};

use super::branch::{INVALID_PARAMETER, OPERATOR_DELETE};
use super::parts_layout::CIndexedGeometry;
use super::parts_layout::StlVector;
use super::run_00b0eca0::CheckedIterator;
use super::run_00b32410 as vectors;

const PROXY_ALLOCATE: u32 = 0x0044_d670;

/// The element-specific operations shared by the strip vectors.
struct VectorOfVectors {
    clear: fn(&mut Engine, Ptr<StlVector>),
    construct_element: fn(&mut Engine, Ptr) -> Ptr,
    fill: fn(&mut Engine, Ptr, u32, u32),
    assign_range: fn(&mut Engine, u32, u32, u32) -> u32,
    erase_tail: fn(&mut Engine, Ptr<StlVector>, u32, u32),
    assign_into: fn(&mut Engine, u32, u32, u32),
    copy_construct: fn(&mut Engine, u32, u32, u32, u32) -> u32,
    destroy_element: fn(&mut Engine, Ptr),
}

const STRIP_LENGTHS: VectorOfVectors = VectorOfVectors {
    clear: |e, this| typed_call!(FAMILY, 0x00b3_19e0, clear_lengths(e, this)),
    construct_element: |e, local| {
        typed_call!(
            FAMILY,
            0x00b3_36a0,
            vectors::short_vector_default_construct(e, local.cast())
        )
        .cast()
    },
    fill: |e, this, count, value| {
        typed_call!(
            FAMILY,
            0x00b3_2780,
            vectors::short_vectors_construct_fill(e, this.cast(), count, value)
        );
    },
    assign_range: |e, first, last, dest| {
        typed_call!(
            FAMILY,
            0x00b3_5f60,
            vectors::short_vectors_assign_range_tagged(e, first, last, dest, 0u32, 0u32, 0u32)
        )
    },
    erase_tail: |e, this, first, last| {
        typed_call!(
            FAMILY,
            0x00b3_2bb0,
            vectors::short_vectors_destroy_range(e, this.cast(), first, last)
        );
    },
    assign_into: |e, first, last, dest| {
        typed_call!(
            FAMILY,
            0x00b3_5a90,
            vectors::short_vectors_assign_range(e, first, last, dest)
        );
    },
    copy_construct: |e, first, last, dest, allocator| {
        typed_call!(
            FAMILY,
            0x00b3_68d0,
            vectors::short_vectors_uninit_copy(e, first, last, dest, allocator, 0u32, 0u32)
        )
    },
    destroy_element: |e, this| {
        typed_call!(
            FAMILY,
            0x00b3_4d90,
            vectors::short_vector_tidy(e, this.cast())
        );
    },
};

const STRIPS: VectorOfVectors = VectorOfVectors {
    clear: |e, this| typed_call!(FAMILY, 0x00b3_2120, clear_strips(e, this)),
    construct_element: |e, local| {
        typed_call!(
            FAMILY,
            0x00b1_7db0,
            super::branch_sort::construct_word_vector(e, local)
        )
    },
    fill: |e, this, count, value| {
        typed_call!(
            FAMILY,
            0x00b3_2ce0,
            vectors::word_vectors_construct_fill(e, this.cast(), count, value)
        );
    },
    assign_range: |e, first, last, dest| {
        typed_call!(
            FAMILY,
            0x00b3_6000,
            vectors::word_vectors_assign_range_tagged(e, first, last, dest, 0u32, 0u32, 0u32)
        )
    },
    erase_tail: |e, this, first, last| {
        typed_call!(
            FAMILY,
            0x00b3_3110,
            vectors::word_vectors_destroy_range(e, this.cast(), first, last)
        );
    },
    assign_into: |e, first, last, dest| {
        typed_call!(
            FAMILY,
            0x00b3_5b60,
            vectors::word_vectors_assign_range(e, first, last, dest)
        );
    },
    copy_construct: |e, first, last, dest, allocator| {
        typed_call!(
            FAMILY,
            0x00b3_69f0,
            vectors::word_vectors_uninit_copy(e, first, last, dest, allocator, 0u32, 0u32)
        )
    },
    destroy_element: |e, this| {
        typed_call!(FAMILY, 0x00b1_7f50, super::branch_sort::tidy_words(e, this));
    },
};

/// The proxy construction every vector constructor of these units starts with: a one-element
/// proxy block (`0044d670`) whose first word is the vector, stored at the vector's start (a null
/// block stays null).
fn construct_proxy(e: &mut Engine, vector: u32) {
    let proxy = e.call(PROXY_ALLOCATE, &args![1u32, 0u32]).u32();
    let stored = if proxy == 0 {
        0
    } else {
        e.mem.set_u32(proxy, vector);
        proxy
    };
    e.mem.set_u32(vector, stored);
}

/// The sized constructor works through a separately owned temporary element.
fn construct_sized(e: &mut Engine, this: Ptr, count: u32, callees: &VectorOfVectors) {
    construct_proxy(e, this.addr());
    e.with_stack(0x18, |e, local| {
        let element = (callees.construct_element)(e, local);
        (callees.fill)(e, this, count, element.addr());
        (callees.destroy_element)(e, local);
        let proxy = e.mem.u32(local.addr());
        e.call(OPERATOR_DELETE, &args![proxy]);
    });
}

/// The number of 0x18-byte elements between two pointers (signed division).
fn elements_between(first: u32, last: u32) -> u32 {
    ((last.wrapping_sub(first)) as i32 / 0x18) as u32
}

/// `vector::clear()` as the exe inlines it: the iterators for the first and the end element are
/// checked (the vector exists and `first <= position <= last`) and `erase_range` is called with
/// them, the vector and an iterator result slot.
fn clear_with_erase(
    e: &mut Engine,
    this: Ptr<StlVector>,
    erase_range: impl FnOnce(&mut Engine, Ptr<CheckedIterator>, u32, u32, u32, u32),
) {
    let vector = this.addr();
    let last = e.mem.u32(vector + 0x10);
    if vector == 0 || e.mem.u32(vector + 0x0C) > last || last > e.mem.u32(vector + 0x10) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let last_proxy = e.mem.u32(vector);
    let first = e.mem.u32(vector + 0x0C);
    if vector == 0 || e.mem.u32(vector + 0x0C) > first || first > e.mem.u32(vector + 0x10) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let first_proxy = e.mem.u32(vector);
    e.with_stack(8, |e, out| {
        erase_range(e, out.cast(), first_proxy, first, last_proxy, last);
    });
}

/// `vector::operator=(const vector &)` of a vector of 0x18-byte elements, with the element
/// type's helpers `callees`: nothing for a self-assignment; an empty source clears; a source no
/// larger than the target is assigned over the first elements and the rest destroyed; a source
/// larger than the target but within its capacity is assigned over the existing elements and the
/// remainder copy-constructed after them; a source beyond the capacity destroys the elements,
/// frees the storage, buys new storage and copy-constructs the whole source. Returns `this`.
fn assign_vector(
    e: &mut Engine,
    this: Ptr<StlVector>,
    other: Ptr<StlVector>,
    callees: &VectorOfVectors,
) -> Ptr<StlVector> {
    let (vector, source) = (this.addr(), other.addr());
    if vector == source {
        return this;
    }
    let source_count = elements_between(e.mem.u32(source + 0x0C), e.mem.u32(source + 0x10));
    if source_count == 0 {
        (callees.clear)(e, this);
        return this;
    }
    let source_count = elements_between(e.mem.u32(source + 0x0C), e.mem.u32(source + 0x10));
    let count = elements_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10));
    if source_count > count {
        let capacity = if e.mem.u32(vector + 0x0C) == 0 {
            0
        } else {
            elements_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x14))
        };
        if source_count > capacity {
            if e.mem.u32(vector + 0x0C) != 0 {
                let last = e.mem.u32(vector + 0x10);
                let mut element = e.mem.u32(vector + 0x0C);
                while element != last {
                    (callees.destroy_element)(e, Ptr::new(element));
                    typed_call!(
                        FAMILY,
                        0x00b3_9460,
                        super::spline::fn_00b39460(e, Ptr::new(OneWord::one_word(element)))
                    );
                    element = element.wrapping_add(0x18);
                }
                let storage = e.mem.u32(vector + 0x0C);
                e.call(OPERATOR_DELETE, &args![storage]);
            }
            let wanted = elements_between(e.mem.u32(source + 0x0C), e.mem.u32(source + 0x10));
            if typed_call!(
                FAMILY,
                0x00b1_f590,
                super::vector_storage::buy_records(e, this.cast(), wanted)
            ) {
                let end = (callees.copy_construct)(
                    e,
                    e.mem.u32(source + 0x0C),
                    e.mem.u32(source + 0x10),
                    e.mem.u32(vector + 0x0C),
                    vector + 8,
                );
                e.mem.set_u32(vector + 0x10, end);
            }
        } else {
            let middle = count
                .wrapping_mul(0x18)
                .wrapping_add(e.mem.u32(source + 0x0C));
            (callees.assign_into)(
                e,
                e.mem.u32(source + 0x0C),
                middle,
                e.mem.u32(vector + 0x0C),
            );
            let end = (callees.copy_construct)(
                e,
                middle,
                e.mem.u32(source + 0x10),
                e.mem.u32(vector + 0x10),
                vector + 8,
            );
            e.mem.set_u32(vector + 0x10, end);
        }
    } else {
        let end = (callees.assign_range)(
            e,
            e.mem.u32(source + 0x0C),
            e.mem.u32(source + 0x10),
            e.mem.u32(vector + 0x0C),
        );
        (callees.erase_tail)(e, this, end, e.mem.u32(vector + 0x10));
        let new_last = elements_between(e.mem.u32(source + 0x0C), e.mem.u32(source + 0x10))
            .wrapping_mul(0x18)
            .wrapping_add(e.mem.u32(vector + 0x0C));
        e.mem.set_u32(vector + 0x10, new_last);
    }
    this
}

/// `lerp`-style blend of the x87 sequence `FLD [source]; FLD [low]; FSUBR [high]; FMULP;
/// FADD [low]`: `source * (high - low) + low`, with `low` first copied through the x87 stack
/// (`FLD`, `FSTP`, which quiets a signalling NaN); returns the float's bits.
fn blend(e: &Engine, source: u32, high: u32, low: u32) -> u32 {
    let low_bits = x87_quiet_bits(e.mem.u32(low));
    let scale = x87_load32(e.mem.u32(source));
    let span = x87_sub(x87_m32(e.mem.u32(high)), x87_load32(low_bits));
    x87_store32(x87_add(x87_mul(scale, span), x87_m32(low_bits)))
}

/// A `CIndexedGeometry` method (identified from the code; the engine map gives it no name): when
/// the texture index stored for the current vertex (`m_vTexIndices0[m_nVertexCounter]`) equals
/// `texture`, builds the vertex's texture coordinate pair from the original coordinates
/// `m_vOrigTexCoords0[2 * counter]` and `[2 * counter + 1]` and the rectangle at `rect`
/// (`u = orig_u * (rect[0] - rect[2]) + rect[2]`, `v = orig_v * (rect[1] - rect[5]) +
/// rect[5]`), negates `v` when `00b0d7a0` says so and pushes the pair with level -1
/// (`00b301f0`). An index outside either vector takes the invalid-parameter path.
// Typed from 00b31070
pub fn remap_texture_coords(e: &mut Engine, this: Ptr<CIndexedGeometry>, texture: u8, rect: Ptr) {
    let indices = this.at(CIndexedGeometry::m_vTexIndices0).addr();
    let counter = u32::from(e.get(this, CIndexedGeometry::m_nVertexCounter));
    if counter
        >= e.mem
            .u32(indices + 0x10)
            .wrapping_sub(e.mem.u32(indices + 0x0C))
    {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let stored = e.mem.u8(e.mem.u32(indices + 0x0C).wrapping_add(counter));
    if texture != stored {
        return;
    }
    let coords = this.at(CIndexedGeometry::m_vOrigTexCoords0).addr();
    let first_index = u32::from(e.get(this, CIndexedGeometry::m_nVertexCounter)) << 1;
    let count = ((e
        .mem
        .u32(coords + 0x10)
        .wrapping_sub(e.mem.u32(coords + 0x0C))) as i32
        >> 2) as u32;
    if first_index >= count {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let first_source = e
        .mem
        .u32(coords + 0x0C)
        .wrapping_add(first_index.wrapping_mul(4));
    let u_bits = blend(e, first_source, rect.addr(), rect.addr() + 8);
    let second_index = (u32::from(e.get(this, CIndexedGeometry::m_nVertexCounter)) << 1) + 1;
    let count = ((e
        .mem
        .u32(coords + 0x10)
        .wrapping_sub(e.mem.u32(coords + 0x0C))) as i32
        >> 2) as u32;
    if second_index >= count {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let second_source = e
        .mem
        .u32(coords + 0x0C)
        .wrapping_add(second_index.wrapping_mul(4));
    let mut v_bits = blend(e, second_source, rect.addr() + 4, rect.addr() + 0x14);
    if (typed_call!(FAMILY, 0x00b0_d7a0, super::geometry_access::texture_flip(e)) != 0) {
        // FLD, FCHS, FSTP: the load quiets a signalling NaN, the negation flips the sign.
        v_bits = x87_quiet_bits(v_bits) ^ 0x8000_0000;
    }
    e.with_stack(8, |e, pair| {
        e.mem.set_u32(pair.addr(), u_bits);
        e.mem.set_u32(pair.addr() + 4, v_bits);
        typed_call!(
            crate::speedtree::FAMILY,
            0x00b3_01f0,
            crate::speedtree::indexedgeometry::add_tex_coords(e, this.cast(), pair.cast(), -1i16)
        );
    });
}

/// The sized constructor of a vector of 4-byte elements (identified from the code; `this` and the
/// element count): constructs the proxy (`00b326e0`) and fills the vector with `count` copies
/// of a zero word (`00b32600`). Returns `this`.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b311b0
pub fn construct_counts(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    // `PUSH ECX` reserves the proxy constructor's by-value allocator word (`00b326e0` ends
    // with `RET 4`); the word the push leaves there is `ECX`, `this`.
    typed_call!(
        FAMILY,
        0x00b3_26e0,
        super::run_00b32410::vector_construct_proxy(e, this.cast(), this.addr())
    );
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), 0);
        typed_call!(
            FAMILY,
            0x00b3_2600,
            super::run_00b32410::word_vector_construct_fill(e, this.cast(), count, value.addr())
        );
    });
    this
}

/// The checked `operator[]` of a vector of 4-byte elements (identified from the code): the
/// address `first + index * 4`; an index not below `(last - first) >> 2` takes the
/// invalid-parameter path.
// Typed from 00b31230
pub fn word_element_at(e: &mut Engine, this: Ptr<StlVector>, index: u32) -> u32 {
    let vector = this.addr();
    let count = (e
        .mem
        .u32(vector + 0x10)
        .wrapping_sub(e.mem.u32(vector + 0x0C)) as i32
        >> 2) as u32;
    if index >= count {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(vector + 0x0C).wrapping_add(index.wrapping_mul(4))
}

/// The default constructor of a vector of 0x18-byte elements (identified from the code;
/// `fastcall`): makes the container proxy (`0044d670`; its first word is the vector) and stores
/// it at the vector's start, then sets up empty storage (`00b1f590` with a count of 0).
/// Returns `this`.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b31270
pub fn construct_rows(e: &mut Engine, this: Ptr<StlVector>) -> Ptr<StlVector> {
    construct_proxy(e, this.addr());
    typed_call!(
        FAMILY,
        0x00b1_f590,
        super::vector_storage::buy_records(e, this.cast(), 0u32)
    );
    this
}

/// The sized constructor of the strip-lengths vector (identified from the code; `this` and the
/// element count): builds the proxy, a default element at a local (`00b336a0`), fills the
/// vector with `count` copies of it (`00b32780`), destroys the local (`00b34d90`) and frees its
/// proxy. Returns `this`.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b31350
pub fn construct_lengths(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    construct_sized(e, this, count, &STRIP_LENGTHS);
    this
}

/// The destructor of the strip-lengths vector (identified from the code; `fastcall`): tidies it
/// (`00b32c60`) and frees its container proxy.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b31480
pub fn destroy_lengths(e: &mut Engine, this: Ptr<StlVector>) {
    typed_call!(
        FAMILY,
        0x00b3_2c60,
        super::run_00b32410::short_vectors_tidy(e, this.cast())
    );
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

/// `operator=` of the strip-lengths vector (identified from the code): see [`assign_vector`]
/// with the callees `00b319e0` (clear), `00b35f60`, `00b32bb0`, `00b35a90`, `00b368d0` and the
/// element destructor `00b34d90`. Returns `this`.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b314f0
pub fn assign_lengths(
    e: &mut Engine,
    this: Ptr<StlVector>,
    other: Ptr<StlVector>,
) -> Ptr<StlVector> {
    assign_vector(e, this, other, &STRIP_LENGTHS)
}

/// The checked `operator[]` of a vector of 0x18-byte elements (identified from the code): the
/// address `first + index * 0x18`; an index not below the element count takes the
/// invalid-parameter path.
// Typed from 00b319a0
pub fn row_at(e: &mut Engine, this: Ptr<StlVector>, index: u32) -> u32 {
    let vector = this.addr();
    let count = elements_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10));
    if index >= count {
        e.call(INVALID_PARAMETER, &args![]);
    }
    index
        .wrapping_mul(0x18)
        .wrapping_add(e.mem.u32(vector + 0x0C))
}

/// `clear()` of the strip-lengths vector (identified from the code; `fastcall`): erases the
/// whole range `begin()..end()` through `00b32ad0` after the iterator checks.
// Typed from 00b319e0
pub fn clear_lengths(e: &mut Engine, this: Ptr<StlVector>) {
    clear_with_erase(e, this, |e, out, first_proxy, first, last_proxy, last| {
        typed_call!(
            FAMILY,
            0x00b3_2ad0,
            vectors::short_vectors_erase(e, this.cast(), out, first_proxy, first, last_proxy, last)
        );
    });
}

/// The sized constructor of the strips vector (identified from the code; `this` and the element
/// count): the construction of `00b31350` with the element helpers `00b17db0` (default element),
/// `00b32ce0` (fill) and `00b17f50` (destroy). Returns `this`.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b31ad0
pub fn construct_strips(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    construct_sized(e, this, count, &STRIPS);
    this
}

/// The destructor of the strips vector (identified from the code; `fastcall`): tidies it
/// (`00b331c0`) and frees its container proxy.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b31c00
pub fn destroy_strips(e: &mut Engine, this: Ptr<StlVector>) {
    typed_call!(
        FAMILY,
        0x00b3_31c0,
        super::run_00b32410::word_vectors_tidy(e, this.cast())
    );
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

/// `operator=` of the strips vector (identified from the code): see [`assign_vector`] with the
/// callees `00b32120` (clear), `00b36000`, `00b33110`, `00b35b60`, `00b369f0` and the element
/// destructor `00b17f50`. Returns `this`.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b31c70
pub fn assign_strips(
    e: &mut Engine,
    this: Ptr<StlVector>,
    other: Ptr<StlVector>,
) -> Ptr<StlVector> {
    assign_vector(e, this, other, &STRIPS)
}

/// `clear()` of the strips vector (identified from the code; `fastcall`): the same as
/// `00b319e0` with the erase `00b33030`.
// Typed from 00b32120
pub fn clear_strips(e: &mut Engine, this: Ptr<StlVector>) {
    clear_with_erase(e, this, |e, out, first_proxy, first, last_proxy, last| {
        typed_call!(
            FAMILY,
            0x00b3_3030,
            vectors::word_vectors_erase(e, this.cast(), out, first_proxy, first, last_proxy, last)
        );
    });
}
