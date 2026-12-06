//! Indexed geometry construction, strip joining and extents, and copying its 0x54-byte records.

use super::parts_layout::short;
use super::FAMILY;
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::typed_call;
use engine_core::{args, Engine};

use super::branch::{INVALID_PARAMETER, OPERATOR_DELETE};
use super::parts_layout::{CIndexedGeometry, CWindEngine, StlVector};

use super::branch::copy_float;
use super::parts_layout::advance_checked_iterator;

const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const EXCEPTION_FROM_MESSAGE: u32 = 0x00ec_78f1;
const BAD_ALLOC_VTABLE: u32 = 0x0101_76f8;
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;
const STRING_NPOS: u32 = 0x0101_73f0;
const TRIVIAL_DESTRUCTOR: u32 = 0x00aa_7830;
const CONSTRUCT_POINTER_VECTOR: u32 = 0x00b1_7db0;
const CONSTRUCT_STRIP_VECTOR: u32 = 0x00b3_1270;
const CONSTRUCT_COLOR_VECTOR: u32 = 0x00ab_a4f0;
const CONSTRUCT_FLOAT_VECTOR: u32 = 0x0044_9fd0;
const CONSTRUCT_BYTE_VECTOR: u32 = 0x0065_7b50;
const TIDY_BYTE_VECTOR: u32 = 0x0065_7f60;
const TIDY_WORD_VECTOR: u32 = 0x0065_f240;
const TIDY_STRIPS: u32 = 0x00b3_31c0;
const TIDY_STRIP_LENGTHS: u32 = 0x00b3_2c60;
const TIDY_POINTER_VECTOR: u32 = 0x00b1_7f50;

const STRIP_LENGTHS_AT: u32 = 0x40;
const STRIPS_AT: u32 = 0x58;
const TRIANGLE_COUNTS_AT: u32 = 0x28;
const COORDS_AT: u32 = 0x88;

/// The number of 0x54-byte elements between two pointers (signed division).
fn elements_between(first: u32, last: u32) -> u32 {
    ((last.wrapping_sub(first)) as i32 / 0x54) as u32
}

/// The debug iterator check the vector code makes: the invalid-parameter handler runs when the
/// vector is null or `position` is outside `[first, last]`.
fn check_position(e: &mut Engine, vector: u32, position: u32) {
    if vector == 0
        || e.mem.u32(vector.wrapping_add(0x0C)) > position
        || position > e.mem.u32(vector.wrapping_add(0x10))
    {
        e.call(INVALID_PARAMETER, &args![]);
    }
}

/// Copies three words from `source` to `dest`.
fn copy_triple(e: &mut Engine, dest: u32, source: u32) {
    for word in 0..3u32 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(dest.wrapping_add(4 * word), value);
    }
}

/// The fields both element copies share, in the exe's order up to the string.
fn copy_element_head(e: &mut Engine, dest: u32, source: u32) {
    let byte = e.mem.u8(source);
    e.mem.set_u8(dest, byte);
    copy_triple(e, dest + 4, source + 4);
    copy_float(e, dest + 0x10, source + 0x10);
}

/// The string assignment `dest.string = source.string` of the element copies (the whole string:
/// position 0 and `npos`).
fn assign_element_string(e: &mut Engine, dest: u32, source: u32) {
    let npos = e.global::<u32>(STRING_NPOS);
    typed_call!(
        crate::forms::FAMILY,
        0x0044_a580,
        crate::forms::debug_string::assign_range(e, dest + 0x14, source + 0x14, 0u32, npos)
    );
}

/// The three trailing groups of three words of the element copies.
fn copy_element_tail(e: &mut Engine, dest: u32, source: u32) {
    copy_triple(e, dest + 0x30, source + 0x30);
    copy_triple(e, dest + 0x3C, source + 0x3C);
    copy_triple(e, dest + 0x48, source + 0x48);
}

/// The size of the number of strips of level `level` (as a signed 16-bit index): 0 for a
/// negative level, otherwise the element count of `strips[level]` (the pointer vector, 4-byte
/// elements) truncated to 16 bits; `00b319a0` does the checked indexing.
fn strip_count(e: &mut Engine, this: u32, level: u16) -> u16 {
    if (level as i16) > -1 {
        let row = typed_call!(
            FAMILY,
            0x00b3_19a0,
            super::strip_vectors::row_at(
                e,
                Ptr::new(this + STRIPS_AT),
                i32::from(level as i16) as u32
            )
        );
        short(((e.mem.u32(row + 0x10).wrapping_sub(e.mem.u32(row + 0x0C))) as i32 >> 2) as u32)
    } else {
        0
    }
}

/// Element `index` of the 0x18-byte-element vector at `vector` with the exe's inline check (an
/// index not below the element count is an invalid parameter); returns its address.
fn row_of(e: &mut Engine, vector: u32, index: u32) -> u32 {
    let count = ((e
        .mem
        .u32(vector + 0x10)
        .wrapping_sub(e.mem.u32(vector + 0x0C))) as i32
        / 0x18) as u32;
    if index >= count {
        e.call(INVALID_PARAMETER, &args![]);
    }
    index
        .wrapping_mul(0x18)
        .wrapping_add(e.mem.u32(vector + 0x0C))
}

/// Element `index` of a vector of unsigned shorts at `row` with the inline check.
fn short_in_row(e: &mut Engine, row: u32, index: u32) -> u16 {
    let count = ((e.mem.u32(row + 0x10).wrapping_sub(e.mem.u32(row + 0x0C))) as i32 >> 1) as u32;
    if index >= count {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem
        .u16(e.mem.u32(row + 0x0C).wrapping_add(index.wrapping_mul(2)))
}

/// Element `index` of a vector of pointers at `row` with the inline check.
fn pointer_in_row(e: &mut Engine, row: u32, index: u32) -> u32 {
    let count = ((e.mem.u32(row + 0x10).wrapping_sub(e.mem.u32(row + 0x0C))) as i32 >> 2) as u32;
    if index >= count {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem
        .u32(e.mem.u32(row + 0x0C).wrapping_add(index.wrapping_mul(4)))
}

/// The erase of a range of the 0x54-byte element vector (identified from the code; `thiscall`:
/// a result slot, the first iterator's proxy and position, and the end iterator's proxy and
/// position; the proxies are not read): both positions must be inside `[first, last]` of the
/// vector (the invalid-parameter path otherwise); when the iterators differ (`00b16830`) the
/// elements from the end position on are assigned down to the first position (`00b2e3f0`), the
/// vacated tail destroyed (`00b2e140`) and the last pointer lowered. Writes the first
/// iterator (the vector's proxy and the first position) to the result slot and returns it.
// Typed from 00b2e250
pub fn erase_elements(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr,
    _unused_1: u32,
    first_position: u32,
    _unused_3: u32,
    last_position: u32,
) -> Ptr {
    let vector = this.addr();
    check_position(e, vector, first_position);
    let first_proxy = e.mem.u32(vector);
    check_position(e, vector, last_position);
    let last_proxy = e.mem.u32(vector);
    let moved = e.with_stack(0x10, |e, iterators| {
        // The first iterator at +0 and the end iterator at +8 (a proxy and a position each).
        e.mem.set_u32(iterators.addr(), first_proxy);
        e.mem.set_u32(iterators.addr() + 4, first_position);
        e.mem.set_u32(iterators.addr() + 8, last_proxy);
        e.mem.set_u32(iterators.addr() + 12, last_position);
        typed_call!(
            FAMILY,
            0x00b1_6830,
            super::flare_vectors::iterators_differ(
                e,
                iterators.cast(),
                iterators.byte_add(8).cast()
            )
        )
    });
    if moved {
        let last = e.mem.u32(vector + 0x10);
        let new_last = typed_call!(
            FAMILY,
            0x00b2_e3f0,
            assign_range(e, last_position, last, first_position)
        );
        let last = e.mem.u32(vector + 0x10);
        typed_call!(
            FAMILY,
            0x00b2_e140,
            super::vector_storage::destroy_string_range(e, this.cast(), new_last, last)
        );
        e.mem.set_u32(vector + 0x10, new_last);
    }
    e.mem.set_u32(out.addr(), first_proxy);
    e.mem.set_u32(out.addr() + 4, first_position);
    out
}

/// The checked iterator's `operator+=(n)` for 4-byte elements (identified from the code; see
/// `00b104f0`): moves the element pointer by `n * 4` bytes; an iterator without a proxy, or a
/// target outside the container's `[first, last]`, takes the invalid-parameter path. Returns
/// `this`.
// Typed from 00b2e330
pub fn advance_words(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance_checked_iterator(e, this.addr(), count.wrapping_mul(4));
    this
}

/// Assigns the 0x54-byte elements `first..last` over the ones starting at `dest` (identified
/// from the code; `cdecl`; the element assignment is `00b2e680`) and returns `dest` plus the
/// whole elements' size.
// Typed from 00b2e3f0
pub fn assign_range(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    assign_elements(e, first, last, dest)
}

fn assign_elements(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    let end = elements_between(first, last)
        .wrapping_mul(0x54)
        .wrapping_add(dest);
    let mut destination = dest;
    let mut source = first;
    while source != last {
        typed_call!(
            FAMILY,
            0x00b2_e680,
            assign_element(e, Ptr::new(destination), Ptr::new(source))
        );
        destination = destination.wrapping_add(0x54);
        source = source.wrapping_add(0x54);
    }
    end
}

/// The allocation of the 0x54-byte element vector (identified from the code;
/// `std::_Allocate(count, hint)`, the hint unused): `operator new(count * 0x54)`. A count of 0
/// allocates 0 bytes; a count too large for the multiplication throws `std::bad_alloc`.
// Typed from 00b2e4a0
pub fn allocate_elements(e: &mut Engine, count: u32, _unused_1: u32) -> u32 {
    // A count of 0 skips the overflow test and allocates 0 bytes.
    if count != 0 && 0xFFFF_FFFFu32 / count < 0x54 {
        e.with_stack(4, |e, message| {
            e.mem.set_u32(message.addr(), 0);
            e.with_stack(0xC, |e, exception| {
                e.call(EXCEPTION_FROM_MESSAGE, &args![exception, message]);
                e.mem.set_u32(exception.addr(), BAD_ALLOC_VTABLE);
                e.call(CXX_THROW_EXCEPTION, &args![exception, BAD_ALLOC_THROW_INFO]);
            });
        });
        unreachable!("_CxxThrowException does not return (00ec7894)")
    }
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, count.wrapping_mul(0x54))
    )
    .addr()
}

/// Assigns the texture range like [`assign_range`]. The caller passes three unused words.
// Typed from 00b2e500
pub fn copy_elements(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _allocator: u32,
    _first_tag: u32,
    _second_tag: u32,
) -> u32 {
    assign_elements(e, first, last, dest)
}

/// `std::_Uninit_copy` for the 0x54-byte element (identified from the code; `cdecl`, `first`,
/// `last`, `dest`, the allocator and two tag bytes not read): copy-constructs each element of
/// `first..last` at `dest` (`00b2e740`), 0x54 bytes apart; a null destination is skipped.
/// Returns the end of the destination.
/// The exception frame is not translated (ADR-0013), including its catch-and-rethrow cleanup.
// Typed from 00b2e570
pub fn construct_range(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut source = first;
    let mut destination = dest;
    while source != last {
        if destination != 0 {
            typed_call!(
                FAMILY,
                0x00b2_e740,
                copy_element(e, Ptr::new(destination), Ptr::new(source))
            );
        }
        destination = destination.wrapping_add(0x54);
        source = source.wrapping_add(0x54);
    }
    destination
}

/// The assignment of the 0x54-byte element (identified from the code; `thiscall`): copies the
/// byte, the three words at `+4`, the float at `+0x10` (through the x87 stack), assigns the
/// string at `+0x14` (`0044a580`, the whole string) and copies the three groups of three words
/// at `+0x30`, `+0x3C` and `+0x48`. Returns `this`.
// Typed from 00b2e680
pub fn assign_element(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    copy_element_head(e, this.addr(), other.addr());
    assign_element_string(e, this.addr(), other.addr());
    copy_element_tail(e, this.addr(), other.addr());
    this
}

/// The copy construction of the 0x54-byte element (identified from the code; `thiscall`): the
/// assignment `00b2e680` with the string first set to the empty string (`0044a730` with 0 and
/// 0) instead of being assumed constructed. Returns `this`.
// Typed from 00b2e740
pub fn copy_element(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    copy_element_head(e, this.addr(), other.addr());
    typed_call!(
        crate::forms::FAMILY,
        0x0044_a730,
        crate::forms::debug_string::tidy(e, this.addr() + 0x14, false, 0u32)
    );
    assign_element_string(e, this.addr(), other.addr());
    copy_element_tail(e, this.addr(), other.addr());
    this
}

/// `CIndexedGeometry::CIndexedGeometry(wind engine, retain texture coordinates)` (identified
/// from the code and the Xbox PDB layout): stores the flag (`+0`) and the wind engine (`+4`),
/// clears the weighting and lighting flags, the wind-computed pointer, the vertex size, sets
/// `m_bValid` to 1 and the wind method to 2, clears the level and vertex counters and
/// constructs the vector members (`+0x28` the triangle counts, `+0x40` and `+0x58` the strip
/// vectors, `+0x70` the colours, `+0x88`..`+0x118` the float vectors, `+0x130` and `+0x178`
/// the byte vectors, `+0x148` and `+0x160` float vectors). Returns `this`.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b2e810
pub fn construct(
    e: &mut Engine,
    this: Ptr<CIndexedGeometry>,
    wind_engine: Ptr<CWindEngine>,
    retain_tex_coords: u8,
) -> Ptr<CIndexedGeometry> {
    e.set(
        this,
        CIndexedGeometry::m_bRetainTexCoords,
        retain_tex_coords,
    );
    e.set(this, CIndexedGeometry::m_pWindEngine, wind_engine);
    e.set(this, CIndexedGeometry::m_bVertexWeighting, 0);
    e.set(this, CIndexedGeometry::m_bManualLighting, 0);
    e.set(this, CIndexedGeometry::m_pVertexWindComputed, Ptr::NULL);
    e.set(this, CIndexedGeometry::m_nVertexSize, 0);
    e.set(this, CIndexedGeometry::m_bValid, 1);
    e.set(this, CIndexedGeometry::m_eWindMethod, 2);
    e.set(this, CIndexedGeometry::m_nNumLodLevels, 0);
    e.set(this, CIndexedGeometry::m_nVertexCounter, 0);
    e.set(this, CIndexedGeometry::m_nVertexCounterLodLevel, 0);
    e.set(this, CIndexedGeometry::m_nStripCounter, 0);
    let base = this.addr();
    for (constructor, offset) in [
        (CONSTRUCT_POINTER_VECTOR, 0x28u32),
        (CONSTRUCT_STRIP_VECTOR, 0x40),
        (CONSTRUCT_STRIP_VECTOR, 0x58),
        (CONSTRUCT_COLOR_VECTOR, 0x70),
        (CONSTRUCT_FLOAT_VECTOR, 0x88),
        (CONSTRUCT_FLOAT_VECTOR, 0xA0),
        (CONSTRUCT_FLOAT_VECTOR, 0xB8),
        (CONSTRUCT_FLOAT_VECTOR, 0xD0),
        (CONSTRUCT_FLOAT_VECTOR, 0xE8),
        (CONSTRUCT_FLOAT_VECTOR, 0x100),
        (CONSTRUCT_FLOAT_VECTOR, 0x118),
        (CONSTRUCT_BYTE_VECTOR, 0x130),
        (CONSTRUCT_FLOAT_VECTOR, 0x148),
        (CONSTRUCT_FLOAT_VECTOR, 0x160),
        (CONSTRUCT_BYTE_VECTOR, 0x178),
    ] {
        if constructor == CONSTRUCT_POINTER_VECTOR {
            typed_call!(
                FAMILY,
                0x00b1_7db0,
                super::branch_sort::construct_word_vector(e, Ptr::new(base + offset))
            );
        } else if constructor == CONSTRUCT_STRIP_VECTOR {
            typed_call!(
                FAMILY,
                0x00b3_1270,
                super::strip_vectors::construct_rows(e, Ptr::new(base + offset))
            );
        } else if constructor == CONSTRUCT_FLOAT_VECTOR {
            typed_call!(
                crate::forms::FAMILY,
                0x0044_9fd0,
                crate::forms::word_vector::word_vector_construct(e, base + offset)
            );
        } else {
            e.call(constructor, &args![base + offset]);
        }
    }
    this
}

/// `CIndexedGeometry::~CIndexedGeometry` (identified from the code; `fastcall`): frees the
/// wind-computed array (`+0xC`, set to null), resets the counters (`00b30da0`), tidies each
/// vector member from the last to the first (the byte vectors with `00657f60`, the
/// word vectors with `0065f240`, the strips with `00b331c0`) and frees its container proxy, and
/// tidies and frees the proxies of the two strip-length and triangle-count vectors
/// (`00b32c60`, `00b17f50` then `00b39460`).
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b2e9c0
pub fn destruct(e: &mut Engine, this: Ptr<CIndexedGeometry>) {
    let base = this.addr();
    let wind_computed = e.mem.u32(base + 0x0C);
    e.call(OPERATOR_DELETE, &args![wind_computed]);
    e.mem.set_u32(base + 0x0C, 0);
    typed_call!(
        FAMILY,
        0x00b3_0da0,
        super::geometry_access::release_all_strips(e, this.cast())
    );
    for (tidy, offset) in [
        (TIDY_BYTE_VECTOR, 0x178u32),
        (TIDY_WORD_VECTOR, 0x160),
        (TIDY_WORD_VECTOR, 0x148),
        (TIDY_BYTE_VECTOR, 0x130),
        (TIDY_WORD_VECTOR, 0x118),
        (TIDY_WORD_VECTOR, 0x100),
        (TIDY_WORD_VECTOR, 0xE8),
        (TIDY_WORD_VECTOR, 0xD0),
        (TIDY_WORD_VECTOR, 0xB8),
        (TIDY_WORD_VECTOR, 0xA0),
        (TIDY_WORD_VECTOR, 0x88),
        (TIDY_WORD_VECTOR, 0x70),
        (TIDY_STRIPS, 0x58),
    ] {
        if tidy == TIDY_STRIPS {
            typed_call!(
                FAMILY,
                0x00b3_31c0,
                super::run_00b32410::word_vectors_tidy(e, Ptr::new(base + offset))
            );
        } else {
            e.call(tidy, &args![base + offset]);
        }
        let proxy = e.mem.u32(base + offset);
        e.call(OPERATOR_DELETE, &args![proxy]);
    }
    for (tidy, offset) in [(TIDY_STRIP_LENGTHS, 0x40u32), (TIDY_POINTER_VECTOR, 0x28)] {
        if tidy == TIDY_POINTER_VECTOR {
            typed_call!(
                FAMILY,
                0x00b1_7f50,
                super::branch_sort::tidy_words(e, Ptr::new(base + offset))
            );
        } else {
            typed_call!(
                FAMILY,
                0x00b3_2c60,
                super::run_00b32410::short_vectors_tidy(e, Ptr::new(base + offset))
            );
        }
        typed_call!(
            FAMILY,
            0x00b3_9460,
            super::spline::fn_00b39460(e, Ptr::new(base + offset))
        );
    }
}

/// Joins strips per LOD. The byte flag controls winding parity at strip boundaries. The
/// exception frame is not translated.
// Typed from 00b2ed70
pub fn join_strips(e: &mut Engine, this: Ptr<CIndexedGeometry>, flag: u8) {
    let base = this.addr();
    let coords = base + COORDS_AT;
    let vertices = short(
        ((e.mem
            .u32(coords + 0x10)
            .wrapping_sub(e.mem.u32(coords + 0x0C))) as i32
            >> 2) as u32
            / 3,
    );
    if vertices == 0 {
        return;
    }
    let levels = u32::from(e.get(this, CIndexedGeometry::m_nNumLodLevels));
    e.with_stack(0x18, |e, lengths| {
        typed_call!(
            FAMILY,
            0x00b3_1350,
            super::strip_vectors::construct_lengths(e, lengths.cast(), levels)
        );
        e.with_stack(0x18, |e, strips| {
            typed_call!(
                FAMILY,
                0x00b3_1ad0,
                super::strip_vectors::construct_strips(e, strips.cast(), levels)
            );
            e.with_stack(0x18, |e, counts| {
                let levels = u32::from(e.get(this, CIndexedGeometry::m_nNumLodLevels));
                typed_call!(
                    FAMILY,
                    0x00b3_11b0,
                    super::strip_vectors::construct_counts(e, counts.cast(), levels)
                );
                join_levels(
                    e,
                    this,
                    flag,
                    (lengths.addr(), strips.addr(), counts.addr()),
                );
                typed_call!(
                    FAMILY,
                    0x00b3_0da0,
                    super::geometry_access::release_all_strips(e, this.cast())
                );
                typed_call!(
                    FAMILY,
                    0x00b3_14f0,
                    super::strip_vectors::assign_lengths(
                        e,
                        Ptr::new(base + STRIP_LENGTHS_AT),
                        lengths.cast()
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00b3_1c70,
                    super::strip_vectors::assign_strips(
                        e,
                        Ptr::new(base + STRIPS_AT),
                        strips.cast()
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00b3_6330,
                    super::run_00b32410::word_vector_assign(
                        e,
                        Ptr::new(base + TRIANGLE_COUNTS_AT),
                        Ptr::new(OneWord::one_word(counts))
                    )
                );
                // The destructors of the working vectors, last constructed first.
                typed_call!(
                    FAMILY,
                    0x00b1_7f50,
                    super::branch_sort::tidy_words(e, Ptr::new(OneWord::one_word(counts)))
                );
                typed_call!(
                    FAMILY,
                    0x00b3_9460,
                    super::spline::fn_00b39460(e, Ptr::new(OneWord::one_word(counts)))
                );
                typed_call!(
                    FAMILY,
                    0x00b3_31c0,
                    super::run_00b32410::word_vectors_tidy(e, Ptr::new(OneWord::one_word(strips)))
                );
                typed_call!(
                    FAMILY,
                    0x00b3_9460,
                    super::spline::fn_00b39460(e, Ptr::new(OneWord::one_word(strips)))
                );
                typed_call!(
                    FAMILY,
                    0x00b3_2c60,
                    super::run_00b32410::short_vectors_tidy(
                        e,
                        Ptr::new(OneWord::one_word(lengths))
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00b3_9460,
                    super::spline::fn_00b39460(e, Ptr::new(OneWord::one_word(lengths)))
                );
            });
        });
    });
}

/// The per-level loop of `00b2ed70`: `(lengths, strips, counts)` are the working vectors (the
/// new row of lengths and of strips per level and the count per level).
fn join_levels(e: &mut Engine, this: Ptr<CIndexedGeometry>, flag: u8, working: (u32, u32, u32)) {
    let base = this.addr();
    let (lengths, strips, counts) = working;
    let mut level: u16 = 0;
    while u32::from(level) < u32::from(e.get(this, CIndexedGeometry::m_nNumLodLevels)) {
        let mut total: u32 = 0;
        let mut strip: u16 = 0;
        while u32::from(strip) < u32::from(strip_count(e, base, level)) {
            let row = row_of(e, base + STRIP_LENGTHS_AT, u32::from(level));
            let length = short_in_row(e, row, u32::from(strip));
            total = total.wrapping_add(u32::from(length));
            strip = strip.wrapping_add(1);
        }
        if (total as i32) <= 0 {
            let row = typed_call!(
                FAMILY,
                0x00b3_19a0,
                super::strip_vectors::row_at(e, Ptr::new(lengths), u32::from(level))
            );
            typed_call!(
                FAMILY,
                0x00b3_2540,
                super::run_00b32410::short_vector_clear(e, Ptr::new(OneWord::one_word(row)))
            );
            let row = typed_call!(
                FAMILY,
                0x00b3_19a0,
                super::strip_vectors::row_at(e, Ptr::new(strips), u32::from(level))
            );
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b3_2350,
                crate::speedtree::branch::clear_ints(e, Ptr::new(row))
            );
            let slot = typed_call!(
                FAMILY,
                0x00b3_1230,
                super::strip_vectors::word_element_at(e, Ptr::new(counts), u32::from(level))
            );
            e.mem.set_u32(slot, 0);
        } else {
            if flag == 0 {
                let mut joins = u32::from(strip_count(e, base, level));
                if (joins as i32) > 0 {
                    joins = joins.wrapping_sub(1);
                }
                total = total.wrapping_add(joins.wrapping_mul(2));
            } else {
                let mut strip: u16 = 0;
                while (i32::from(strip)) < i32::from(strip_count(e, base, level)) - 1 {
                    let row = row_of(e, base + STRIP_LENGTHS_AT, u32::from(level));
                    let length = short_in_row(e, row, u32::from(strip));
                    total = total.wrapping_add(if (length & 1) == 0 { 2 } else { 3 });
                    strip = strip.wrapping_add(1);
                }
            }
            // `operator new(total * 2)`, all ones when the product overflows 32 bits.
            let bytes = u64::from(total) * 2;
            let size = if bytes >> 32 != 0 {
                0xFFFF_FFFF
            } else {
                crate::crt::low_word(bytes)
            };
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, size)
            )
            .addr();
            let mut cursor = block;
            let mut strip: u16 = 0;
            while u32::from(strip) < u32::from(strip_count(e, base, level)) {
                let row = row_of(e, base + STRIP_LENGTHS_AT, u32::from(level));
                let length = short_in_row(e, row, u32::from(strip));
                let row = row_of(e, base + STRIPS_AT, u32::from(level));
                let source = pointer_in_row(e, row, u32::from(strip));
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_44d0,
                    crate::crt::mem::memcpy(e, cursor, source, u32::from(length) << 1)
                );
                cursor = cursor.wrapping_add(u32::from(length).wrapping_mul(2));
                if i32::from(strip) < i32::from(strip_count(e, base, level)) - 1 {
                    // The last index of this strip, then the first of the next; a strip of odd
                    // length (with the flag set) repeats its last index once more.
                    let repeat_last = flag != 0 && (length & 1) != 0;
                    stitch(e, base, (level, strip, length), &mut cursor, repeat_last);
                }
                strip = strip.wrapping_add(1);
            }
            let new_length = short(total);
            let row = row_of(e, lengths, u32::from(level));
            e.with_stack(4, |e, value| {
                e.mem.set_u16(value.addr(), new_length);
                typed_call!(
                    FAMILY,
                    0x00b3_2410,
                    super::run_00b32410::short_vector_push_back(
                        e,
                        Ptr::new(OneWord::one_word(row)),
                        value.addr()
                    )
                );
            });
            let row = row_of(e, strips, u32::from(level));
            e.with_stack(4, |e, value| {
                e.mem.set_u32(value.addr(), block);
                typed_call!(
                    crate::speedtree::FAMILY,
                    0x00b1_5390,
                    crate::speedtree::branch::push_int(e, Ptr::new(row), value.cast())
                );
            });
            let count = ((e
                .mem
                .u32(counts + 0x10)
                .wrapping_sub(e.mem.u32(counts + 0x0C))) as i32
                >> 2) as u32;
            if u32::from(level) >= count {
                e.call(INVALID_PARAMETER, &args![]);
            }
            let slot = e
                .mem
                .u32(counts + 0x0C)
                .wrapping_add(u32::from(level).wrapping_mul(4));
            e.mem.set_u32(slot, total.wrapping_sub(2));
        }
        level = level.wrapping_add(1);
    }
}

/// The join of two strips: writes the last index of strip `strip` of `level` (`length` is its
/// length), once more when `repeat_last`, and then the first index of the next strip, advancing
/// `cursor` by 2 bytes for each. Each index is read through the inline checks of the strips.
fn stitch(
    e: &mut Engine,
    base: u32,
    (level, strip, length): (u16, u16, u16),
    cursor: &mut u32,
    repeat_last: bool,
) {
    let writes = if repeat_last { 2 } else { 1 };
    for _ in 0..writes {
        let row = row_of(e, base + STRIPS_AT, u32::from(level));
        let source = pointer_in_row(e, row, u32::from(strip));
        let last = e.mem.u16(
            source
                .wrapping_add(u32::from(length).wrapping_mul(2))
                .wrapping_sub(2),
        );
        e.mem.set_u16(*cursor, last);
        *cursor = cursor.wrapping_add(2);
    }
    let row = row_of(e, base + STRIPS_AT, u32::from(level));
    let next = pointer_in_row(e, row, u32::from(strip) + 1);
    let first = e.mem.u16(next);
    e.mem.set_u16(*cursor, first);
    *cursor = cursor.wrapping_add(2);
}

/// The extents of the geometry's vertices (identified from the code; the engine map gives it no
/// name): for each of the `m_vCoords` floats / 3 (truncated to 16 bits) vertices, the point
/// (its coordinates copied through the x87 stack twice) is added to the extents at `extents`
/// (`00b3caa0`, called on the extents with a 0x30-byte result slot and the point) and the
/// result slot copied over the extents; the two temporaries' empty destructors run after each
/// vertex.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b2fa30
pub fn compute_extents(e: &mut Engine, this: Ptr<CIndexedGeometry>, extents: Ptr) {
    let coords = this.addr() + COORDS_AT;
    let count = ((e
        .mem
        .u32(coords + 0x10)
        .wrapping_sub(e.mem.u32(coords + 0x0C))) as i32
        >> 2) as u32
        / 3;
    let count = u32::from(short(count));
    let mut vertex: i32 = 0;
    while vertex < count as i32 {
        let point = typed_call!(
            FAMILY,
            0x00b3_0f80,
            super::geometry_access::coordinates(e, this.cast(), vertex as u32)
        );
        e.with_stack(0xC, |e, local| {
            for axis in [0u32, 4, 8] {
                copy_float(e, local.addr() + axis, point + axis);
            }
            e.with_stack(0xC, |e, copy| {
                for axis in [0u32, 4, 8] {
                    copy_float(e, copy.addr() + axis, local.addr() + axis);
                }
                e.with_stack(0x30, |e, result| {
                    let grown = typed_call!(
                        FAMILY,
                        0x00b3_caa0,
                        super::extents::include_point(
                            e,
                            extents.cast(),
                            result.cast(),
                            copy.cast()
                        )
                    )
                    .addr();
                    for word in 0..12u32 {
                        let value = e.mem.u32(grown + 4 * word);
                        e.mem.set_u32(extents.addr() + 4 * word, value);
                    }
                    e.call(TRIVIAL_DESTRUCTOR, &args![result.addr() + 0x18]);
                    e.call(TRIVIAL_DESTRUCTOR, &args![result]);
                });
            });
        });
        vertex += 1;
    }
}
