//! Frond container operations and sorting, leaf geometry, billboard directions and lighting
//! construction from the SpeedTree unit beginning at 00b23f10.
//!
//! Objects retain the PC layouts in guest memory. Both main and loader threads run these
//! functions; every x87 operation uses the running thread's precision (24 or 53 bits), including
//! the extra rounding when a subnormal float is stored. Float copies quiet signalling NaNs;
//! word copies preserve their bits. Catch-and-rethrow and destructor-only exception frames
//! follow ADR-0013 and are not modelled.

use super::branch::{checked_iterator, copy_float};
use super::{branch, frondengine, spline, FAMILY};
use crate::{crt, forms, image, scene};
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_mul_store32, x87_quiet, x87_quiet_bits,
    x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

const OPERATOR_DELETE: u32 = 0x0040_1030;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const COS: u32 = 0x00ec_9f30;
const SIN: u32 = 0x00ec_a060;
const ANGLE_DIVISOR: u32 = 0x010a_4d90;

fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let bits = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, bits);
    }
}

fn vector_at(e: &mut Engine, vector: u32, index: u32, size: u32) -> u32 {
    let bytes = e
        .mem
        .u32(vector + 0x10)
        .wrapping_sub(e.mem.u32(vector + 0x0c)) as i32;
    let count = if size.is_power_of_two() {
        bytes >> size.trailing_zeros()
    } else {
        bytes / size as i32
    };
    if index >= count as u32 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem
        .u32(vector + 0x0c)
        .wrapping_add(index.wrapping_mul(size))
}

fn scaled_trig(e: &mut Engine, function: u32, angle: f32) -> f32 {
    let divisor: f64 = e.global(ANGLE_DIVISOR);
    let argument = f32::from_bits(x87_store32(x87_div(x87_load32(angle.to_bits()), divisor)));
    e.call(function, &args![f64::from(argument)]).f32()
}

/// `memmove_s` (`00ec7ce3`, `cdecl`: destination, size, source, count).
const MEMMOVE_S: u32 = 0x00ec_7ce3;
/// `[010173f0]`: the `npos` the string assignment takes as its count, and the string
/// `assign(source, offset, count)` (`0044a580`, `thiscall`).
const STRING_NPOS: u32 = 0x0101_73f0;
/// The guide vector's `operator=` (`00b24f40`, this file) and the float vector's helpers: its
/// default constructor (`00449fd0`), tidy (`0065f240`), `operator=` (`00b1d5d0`, `RET 4`) and
/// `push_back` (`006578e0`: this and the address of the value).
const FLOAT_VECTOR_TIDY: u32 = 0x0065_f240;
const FLOAT_VECTOR_PUSH: u32 = 0x0065_78e0;
/// The destructor the linker shares between the empty classes: it does nothing (`00aa7830`).
const TRIVIAL_DESTRUCTOR: u32 = 0x00aa_7830;
/// `[01012054]`: the float the texture coordinate is multiplied by when flipped; `[01016248]`
/// (0.5) and `[0102295c]` (a float read like it) the exe loads when it builds the billboard
/// vectors; the base pointer of the wind matrices (`[011f8d88]`); the two floats of the lighting
/// engine's first material block (`01030ff0`, `0101df44`).
const FLIP_SIGN: u32 = 0x0101_2054;
const HALF_FLOAT: u32 = 0x0101_6248;
const NEGATIVE_HALF_FLOAT: u32 = 0x0102_295c;
const WIND_MATRICES: u32 = 0x011f_8d88;
const MATERIAL_FIRST: u32 = 0x0103_0ff0;
const MATERIAL_SECOND: u32 = 0x0101_df44;
/// The statics `00b27080` fills: the guard word (`011f8d04`; bits 0 to 4 say which block has
/// run), the four direction vectors (`011f8cf8`, `011f8cec`, `011f8ce0`, `011f8cd4`), the table
/// of four vectors (`011f8ca4`) and the results (`011f8d08`, four vectors, 12 bytes apart).
const BILLBOARD_GUARD: u32 = 0x011f_8d04;
const BILLBOARD_VECTOR_A: u32 = 0x011f_8cf8;
const BILLBOARD_VECTOR_B: u32 = 0x011f_8cec;
const BILLBOARD_VECTOR_C: u32 = 0x011f_8ce0;
const BILLBOARD_VECTOR_D: u32 = 0x011f_8cd4;
const BILLBOARD_TABLE: u32 = 0x011f_8ca4;
const BILLBOARD_RESULTS: u32 = 0x011f_8d08;
/// The `SLodGeometry` constructor (`00b274a0`), destructor (`00b274d0`) and vector deleting
/// destructor (`00b277b0`), this file's, and the CRT's `eh vector constructor iterator`
/// (`00ec782f`: array, size, count, constructor, destructor) and `eh vector destructor
/// iterator` (`00ec5fce`: array, size, count, destructor).
const LOD_CONSTRUCTOR: u32 = 0x00b2_74a0;
const LOD_DESTRUCTOR: u32 = 0x00b2_74d0;
const EH_VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;

image! {
    /// `CLeafGeometry::SLodGeometry` (Xbox PDB), 0x44 bytes (the PC offsets are the same): the
    /// `CSpeedTreeRT::SGeometry::SLeaf` base up to `+0x3C`, then `m_bValid` and the original
    /// centre coordinates.
    pub struct SLodGeometry / SLodGeometryImage: 0x44 {
        /// `m_bIsActive` (Xbox PDB, `SLeaf`).
        0x00 m_bIsActive: u8,
        /// `m_fAlphaTestValue` (Xbox PDB, `SLeaf`).
        0x01 padding_active: [u8; 3],
        0x04 m_fAlphaTestValue: f32,
        /// `m_nDiscreteLodLevel` (Xbox PDB, `SLeaf`).
        0x08 m_nDiscreteLodLevel: i32,
        /// `m_usLeafCount` (Xbox PDB, `SLeaf`).
        0x0C m_usLeafCount: u16,
        /// `m_pLeafMapIndices` (Xbox PDB, `SLeaf`): one byte per leaf.
        0x0E padding_count: [u8; 2],
        0x10 m_pLeafMapIndices: Ptr,
        /// `m_pLeafClusterIndices` (Xbox PDB, `SLeaf`): one byte per leaf.
        0x14 m_pLeafClusterIndices: Ptr,
        /// `m_pCenterCoords` (Xbox PDB, `SLeaf`): three floats per leaf.
        0x18 m_pCenterCoords: Ptr,
        /// `m_pLeafMapTexCoords` (Xbox PDB, `SLeaf`).
        0x1C m_pLeafMapTexCoords: Ptr,
        /// `m_pLeafMapCoords` (Xbox PDB, `SLeaf`).
        0x20 m_pLeafMapCoords: Ptr,
        /// `m_pColors` (Xbox PDB, `SLeaf`).
        0x24 m_pColors: Ptr,
        /// `m_pNormals` (Xbox PDB, `SLeaf`).
        0x28 m_pNormals: Ptr,
        /// `m_pBinormals` (Xbox PDB, `SLeaf`).
        0x2C m_pBinormals: Ptr,
        /// `m_pTangents` (Xbox PDB, `SLeaf`).
        0x30 m_pTangents: Ptr,
        /// `m_pWindWeights` (Xbox PDB, `SLeaf`).
        0x34 m_pWindWeights: Ptr,
        /// `m_pWindMatrixIndices` (Xbox PDB, `SLeaf`).
        0x38 m_pWindMatrixIndices: Ptr,
        /// `m_bValid` (Xbox PDB).
        0x3C m_bValid: u8,
        /// `m_pOrigCenterCoords` (Xbox PDB).
        0x3D padding_valid: [u8; 3],
        0x40 m_pOrigCenterCoords: Ptr,
    }

    /// `CLeafGeometry` (Xbox PDB), 0x30 bytes (the PC offsets are the same).
    pub struct CLeafGeometry / CLeafGeometryImage: 0x30 {
        /// `m_bManualLighting` (Xbox PDB).
        0x00 m_bManualLighting: u8,
        /// `m_bVertexWeighting` (Xbox PDB).
        0x01 m_bVertexWeighting: u8,
        /// `m_pWindEngine` (Xbox PDB).
        0x02 padding_flags: [u8; 2],
        0x04 m_pWindEngine: Ptr,
        /// `m_usNumRockingGroups` (Xbox PDB).
        0x08 m_usNumRockingGroups: u16,
        /// `m_pTimeOffsets` (Xbox PDB).
        0x0A padding_groups: [u8; 2],
        0x0C m_pTimeOffsets: Ptr,
        /// `m_pLeafVertexes` (Xbox PDB): one block pointer per LOD.
        0x10 m_pLeafVertexes: Ptr,
        /// `m_pLeafTexCoords` (Xbox PDB).
        0x14 m_pLeafTexCoords: Ptr,
        /// `m_pVertexProgramTable` (Xbox PDB).
        0x18 m_pVertexProgramTable: Ptr,
        /// `m_usNumTextures` (Xbox PDB).
        0x1C m_usNumTextures: u16,
        /// `m_pLeafDimensions` (Xbox PDB): a `CVec3` per texture.
        0x1E padding_textures: [u8; 2],
        0x20 m_pLeafDimensions: Ptr,
        /// `m_pLeafOrigins` (Xbox PDB): a `CVec3` per texture.
        0x24 m_pLeafOrigins: Ptr,
        /// `m_usNumLods` (Xbox PDB).
        0x28 m_usNumLods: u16,
        /// `m_pLods` (Xbox PDB): the `SLodGeometry` array.
        0x2A padding_lods: [u8; 2],
        0x2C m_pLods: Ptr,
    }
}

/// The capacity, in elements, of the `std::vector` at `vector` whose elements are `size` bytes:
/// zero without storage, else `(end - first) / size` as the compiler's signed `IDIV`.
fn vector_capacity(e: &Engine, vector: u32, size: i32) -> u32 {
    if e.mem.u32(vector + 0x0C) == 0 {
        0
    } else {
        (e.mem
            .u32(vector + 0x14)
            .wrapping_sub(e.mem.u32(vector + 0x0C)) as i32
            / size) as u32
    }
}

/// Copies `words` consecutive words from `source` to `target` (`MOVSD`).
fn copy_range_words(e: &mut Engine, target: u32, source: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(source + 4 * word);
        e.mem.set_u32(target + 4 * word, value);
    }
}

/// The element count `(last - first) / size` as the compiler's signed `IDIV`.
fn element_count(first: u32, last: u32, size: i32) -> u32 {
    (last.wrapping_sub(first) as i32 / size) as u32
}

// Typed from 00b23f10
/// Copy-constructs the textures `first..last` at `destination` (`cdecl`, four arguments, the
/// last the allocator, which is not read): `00b25ba0` with two flag bytes the exe leaves
/// uninitialised (zeros here). Returns what it returns, the end of the destination.
pub fn copy_textures(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_5ba0,
        construct_textures(e, first, last, destination, allocator, 0, 0)
    )
}

// Typed from 00b23f60
/// Fills `count` vertices (0x38 bytes, 14 words) from `destination` on with copies of the one at
/// `value` (`cdecl`, six arguments: the allocator and two flag bytes are not read); a null
/// destination slot is skipped as in the placement `new`.
/// The exception frame is not translated (ADR-0013).
pub fn fill_vertices(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    let mut target = destination;
    let mut left = count;
    while left != 0 {
        if target != 0 {
            copy_range_words(e, target, value, 14);
        }
        target = target.wrapping_add(0x38);
        left = left.wrapping_sub(1);
    }
}

// Typed from 00b24030
/// Copy-constructs the guides `first..last` at `destination` (`cdecl`, four arguments, the last
/// the allocator, which is not read): `00b25fa0` with two flag bytes the exe leaves
/// uninitialised (zeros here). Returns what it returns, the end of the destination.
pub fn copy_guides(e: &mut Engine, first: u32, last: u32, destination: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_5fa0,
        construct_guides(e, first, last, destination, allocator, 0, 0)
    )
}

// Typed from 00b240b0
/// Assigns the guides `first..last` backwards over the guides that end at `destination_end`
/// (`cdecl`, six arguments, the last three flag bytes not read): from the last element down,
/// each destination guide is assigned the source guide (`00b249d0`). Returns the start of the
/// destination range (`destination_end` minus the element count times 0x38).
pub fn assign_guides_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination_end: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let start = destination_end.wrapping_sub(element_count(first, last, 0x38).wrapping_mul(0x38));
    let mut source = last;
    let mut target = destination_end;
    while first != source {
        source = source.wrapping_sub(0x38);
        target = target.wrapping_sub(0x38);
        typed_call!(
            FAMILY,
            0x00b2_49d0,
            assign_guide(e, Ptr::new(target), Ptr::new(source))
        );
    }
    start
}

// Typed from 00b24180
/// Fills `count` guides (0x38 bytes) from `destination` on with copy constructions of the one at
/// `value` (`00b1ff50`; `cdecl`, six arguments: the allocator and two flag bytes are not read);
/// a null destination slot is skipped as in the placement `new`.
/// The exception frame is not translated (ADR-0013).
pub fn fill_guides(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    let mut target = destination;
    let mut left = count;
    while left != 0 {
        if target != 0 {
            typed_call!(
                FAMILY,
                0x00b1_ff50,
                super::frond_vectors::copy_guide(
                    e,
                    Ptr::new(OneWord::one_word(target)),
                    Ptr::new(value)
                )
            );
        }
        target = target.wrapping_add(0x38);
        left = left.wrapping_sub(1);
    }
}

// Typed from 00b24290
/// Fills `count` guide vectors (0x18 bytes) from `destination` on with copy constructions of the
/// one at `value` (`00b231f0`; `cdecl`, six arguments: the allocator and two flag bytes are not
/// read); a null destination slot is skipped as in the placement `new`.
/// The exception frame is not translated (ADR-0013).
pub fn fill_guide_vectors(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    let mut target = destination;
    let mut left = count;
    while left != 0 {
        if target != 0 {
            typed_call!(
                FAMILY,
                0x00b2_31f0,
                super::frond_vectors::copy_guide_vector(
                    e,
                    Ptr::new(OneWord::one_word(target)),
                    Ptr::new(value)
                )
            );
        }
        target = target.wrapping_add(0x18);
        left = left.wrapping_sub(1);
    }
}

// Typed from 00b243a0
/// Fills `count` textures (0x2C bytes) from `destination` on with copy constructions of the one
/// at `value` (`00b22f80`; `cdecl`, six arguments: the allocator and two flag bytes are not
/// read); a null destination slot is skipped as in the placement `new`.
/// The exception frame is not translated (ADR-0013).
pub fn fill_textures(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    let mut target = destination;
    let mut left = count;
    while left != 0 {
        if target != 0 {
            typed_call!(
                FAMILY,
                0x00b2_2f80,
                super::frond_vectors::copy_texture(
                    e,
                    Ptr::new(OneWord::one_word(target)),
                    Ptr::new(value)
                )
            );
        }
        target = target.wrapping_add(0x2C);
        left = left.wrapping_sub(1);
    }
}

// Typed from 00b244a0
/// Fills `count` `CVec` elements (0xC bytes, three words) from `destination` on with copies of
/// the one at `value` (`cdecl`, six arguments: the allocator and two flag bytes are not read);
/// a null destination slot is skipped as in the placement `new`.
/// The exception frame is not translated (ADR-0013).
pub fn fill_vectors(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    let mut target = destination;
    let mut left = count;
    while left != 0 {
        if target != 0 {
            copy_range_words(e, target, value, 3);
        }
        target = target.wrapping_add(0xC);
        left = left.wrapping_sub(1);
    }
}

// Typed from 00b24580
/// Fills `count` float vectors (0x18 bytes) from `destination` on with copy constructions of the
/// one at `value` (`00b22ff0`; `cdecl`, six arguments: the allocator and two flag bytes are not
/// read); a null destination slot is skipped as in the placement `new`.
/// The exception frame is not translated (ADR-0013).
pub fn fill_float_vectors(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    let mut target = destination;
    let mut left = count;
    while left != 0 {
        if target != 0 {
            typed_call!(
                FAMILY,
                0x00b2_2ff0,
                super::frond_vectors::copy_float_vector(
                    e,
                    Ptr::new(OneWord::one_word(target)),
                    Ptr::new(value)
                )
            );
        }
        target = target.wrapping_add(0x18);
        left = left.wrapping_sub(1);
    }
}

// Typed from 00b24690
/// Copy-constructs the vertices `first..last` at `destination` (`cdecl`, four arguments, the
/// last the allocator, which is not read): `00b26db0` with two flag bytes the exe leaves
/// uninitialised (zeros here). Returns what it returns, the end of the destination.
pub fn copy_vertices(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_6db0,
        construct_vertices(e, first, last, destination, allocator, 0, 0)
    )
}

// Typed from 00b24710
/// Copies the vertices `first..last` backwards so that they end at `destination_end` (`cdecl`,
/// six arguments, the last three flag bytes not read): from the last element down, 14 words
/// each. Returns the start of the destination range (`destination_end` minus the element
/// count times 0x38).
pub fn copy_vertices_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination_end: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut source = last;
    let mut target = destination_end;
    while first != source {
        source = source.wrapping_sub(0x38);
        target = target.wrapping_sub(0x38);
        copy_range_words(e, target, source, 14);
    }
    destination_end.wrapping_sub(element_count(first, last, 0x38).wrapping_mul(0x38))
}

// Typed from 00b247b0
/// Copy-constructs the textures `first..last` at `destination` (`cdecl`, four arguments, the
/// last the allocator, which is not read): `00b25ba0` with two flag bytes the exe leaves
/// uninitialised (zeros here). Returns what it returns, the end of the destination.
pub fn copy_texture_range(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_5ba0,
        construct_textures(e, first, last, destination, allocator, 0, 0)
    )
}

// Typed from 00b24830
/// Assigns the textures `first..last` backwards over the textures that end at
/// `destination_end` (`cdecl`, six arguments, the last three flag bytes not read): from the last
/// element down, each destination texture is assigned the source texture (`00b24a80`). Returns
/// the start of the destination range (`destination_end` minus the element count times 0x2C).
pub fn assign_textures_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination_end: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let start = destination_end.wrapping_sub(element_count(first, last, 0x2C).wrapping_mul(0x2C));
    let mut source = last;
    let mut target = destination_end;
    while first != source {
        source = source.wrapping_sub(0x2C);
        target = target.wrapping_sub(0x2C);
        typed_call!(
            FAMILY,
            0x00b2_4a80,
            assign_texture(e, Ptr::new(target), Ptr::new(source))
        );
    }
    start
}

// Typed from 00b248c0
/// Copies the `CVec` elements `first..last` (0xC bytes) backwards so that they end at
/// `destination_end` (`cdecl`, six arguments, the last three flag bytes not read): from the last
/// element down, three words each. Returns the start of the destination range
/// (`destination_end` minus the element count times 0xC).
pub fn copy_vectors_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination_end: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let start = destination_end.wrapping_sub(element_count(first, last, 0xC).wrapping_mul(0xC));
    let mut source = last;
    let mut target = destination_end;
    while first != source {
        source = source.wrapping_sub(0xC);
        target = target.wrapping_sub(0xC);
        copy_range_words(e, target, source, 3);
    }
    start
}

// Typed from 00b24960
/// Copies the words of a checked range to `destination` (`cdecl`, six arguments: the proxies of
/// the two iterators, the first and last position, the destination and the allocator, of which
/// the proxies and the allocator are not read): the byte count `(last - first) >> 2` words is
/// moved with `memmove_s` (`00ec7ce3`) when it is not zero. Returns the destination plus four
/// bytes per word.
pub fn move_words(
    e: &mut Engine,
    _unused_0: u32,
    first: u32,
    _unused_2: u32,
    last: u32,
    destination: u32,
    _unused_5: u32,
) -> u32 {
    let words = (last.wrapping_sub(first) as i32 >> 2) as u32;
    if words != 0 {
        let bytes = words << 2;
        e.call(MEMMOVE_S, &args![destination, bytes, first, bytes]);
    }
    destination.wrapping_add(words.wrapping_mul(4))
}

// Typed from 00b249d0
/// `SFrondGuide::operator=` (the engine map gives it no name; `thiscall`, one argument): assigns
/// the vertex vector (`00b24ae0`) and copies the length, radius (floats through the x87 stack),
/// the frond map index byte, the offset angle, the surface area, the fuzzy surface area (floats)
/// and the vertex start index and vertices-per-vertex count (words). Returns `this`.
pub fn assign_guide(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    typed_call!(
        FAMILY,
        0x00b2_4ae0,
        assign_vertices(e, this.cast(), other.cast())
    );
    copy_float(e, t + 0x18, o + 0x18);
    copy_float(e, t + 0x1C, o + 0x1C);
    let index = e.mem.u8(o + 0x20);
    e.mem.set_u8(t + 0x20, index);
    copy_float(e, t + 0x24, o + 0x24);
    copy_float(e, t + 0x28, o + 0x28);
    copy_float(e, t + 0x2C, o + 0x2C);
    let word = e.mem.u32(o + 0x30);
    e.mem.set_u32(t + 0x30, word);
    let word = e.mem.u32(o + 0x34);
    e.mem.set_u32(t + 0x34, word);
    this
}

// Typed from 00b24a80
/// `SFrondTexture::operator=` (the engine map gives it no name; `thiscall`, one argument):
/// assigns the other's file name string (`0044a580`, offset 0, the `npos` count at `[010173f0]`)
/// and copies the four floats at `+0x1C` to `+0x28` through the x87 stack. Returns `this`.
pub fn assign_texture(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    let npos = e.mem.u32(STRING_NPOS);
    typed_call!(
        forms::FAMILY,
        0x0044_a580,
        forms::debug_string::assign_range(e, t, o, 0u32, npos)
    );
    for offset in [0x1Cu32, 0x20, 0x24, 0x28] {
        copy_float(e, t + offset, o + offset);
    }
    this
}

// Typed from 00b24ae0
/// `operator=` of the vertex vector (a `std::vector<SFrondVertex>`; the engine map gives it no
/// name; `thiscall`, one argument): nothing for a self-assignment; an empty source clears
/// the vector (`00b25490`). When the source has no more elements than this vector, they are
/// copied over the first ones (`00b264f0`) and the end moves to match. When it has more but they
/// fit in the capacity, the first `size` of them are copied over the existing elements
/// (`00b260c0`) and the rest constructed at the end (`00b26db0`). Otherwise the old block is
/// freed and, when `_Buy` (`00b1eb00`) gives room, all the source's elements are constructed in
/// the new block. Returns `this`.
pub fn assign_vertices(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    if t == o {
        return this;
    }
    let source_count = element_count(e.mem.u32(o + 0x0C), e.mem.u32(o + 0x10), 0x38);
    if source_count == 0 {
        typed_call!(FAMILY, 0x00b2_5490, clear_vertices(e, this));
        return this;
    }
    let own_count = element_count(e.mem.u32(t + 0x0C), e.mem.u32(t + 0x10), 0x38);
    if source_count <= own_count {
        let (first, last) = (e.mem.u32(o + 0x0C), e.mem.u32(o + 0x10));
        let storage = e.mem.u32(t + 0x0C);
        let mut element = typed_call!(
            FAMILY,
            0x00b2_64f0,
            assign_vertex_records(e, first, last, storage, 0, 0, 0)
        );
        // The loop that destroys the elements past the copy has nothing to run.
        let end = e.mem.u32(t + 0x10);
        while element != end {
            element = element.wrapping_add(0x38);
        }
        let new_end = element_count(e.mem.u32(o + 0x0C), e.mem.u32(o + 0x10), 0x38)
            .wrapping_mul(0x38)
            .wrapping_add(e.mem.u32(t + 0x0C));
        e.mem.set_u32(t + 0x10, new_end);
        return this;
    }
    let capacity = vector_capacity(e, t, 0x38);
    if capacity >= source_count {
        let middle = own_count
            .wrapping_mul(0x38)
            .wrapping_add(e.mem.u32(o + 0x0C));
        let (first, storage) = (e.mem.u32(o + 0x0C), e.mem.u32(t + 0x0C));
        typed_call!(
            FAMILY,
            0x00b2_60c0,
            assign_vertex_range(e, first, middle, storage)
        );
        let (last, own_last) = (e.mem.u32(o + 0x10), e.mem.u32(t + 0x10));
        let end = typed_call!(
            FAMILY,
            0x00b2_6db0,
            construct_vertices(e, middle, last, own_last, t + 8, 0, 0)
        );
        e.mem.set_u32(t + 0x10, end);
        return this;
    }
    if e.mem.u32(t + 0x0C) != 0 {
        // The loop that destroys the old vertices has nothing to run.
        let mut element = e.mem.u32(t + 0x0C);
        let last = e.mem.u32(t + 0x10);
        while element != last {
            element = element.wrapping_add(0x38);
        }
        let block = e.mem.u32(t + 0x0C);
        e.call(OPERATOR_DELETE, &args![block]);
    }
    let wanted = element_count(e.mem.u32(o + 0x0C), e.mem.u32(o + 0x10), 0x38);
    if typed_call!(
        FAMILY,
        0x00b1_eb00,
        super::vector_storage::buy_nested_records(e, this.cast(), wanted)
    ) {
        let (first, last, storage) = (
            e.mem.u32(o + 0x0C),
            e.mem.u32(o + 0x10),
            e.mem.u32(t + 0x0C),
        );
        let end = typed_call!(
            FAMILY,
            0x00b2_6db0,
            construct_vertices(e, first, last, storage, t + 8, 0, 0)
        );
        e.mem.set_u32(t + 0x10, end);
    }
    this
}

// Typed from 00b24f40
/// `operator=` of the guide vector (a `std::vector<SFrondGuide>`; the engine map gives it no
/// name; `thiscall`, one argument): nothing for a self-assignment; an empty source erases the
/// vector (`00b1de20`). When this vector is shorter than the source: if the capacity is too
/// small the old guides are destroyed (`00b1e970` on each, then the proxy released by
/// `00b39460`) and the block freed and, when `_Buy` (`00b1eb00`) gives room, all the source's
/// guides are copy constructed (`00b25fa0`); otherwise the first `size` guides are assigned
/// (`00b23760`) and the rest constructed at the end (`00b25fa0`). Else the source's guides are
/// assigned over the first ones (`00b253f0`), the guides past them are destroyed (`00b1ebc0`)
/// and the end moves to match. Returns `this`.
/// The exception frame is not translated (ADR-0013).
pub fn assign_guides(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    if t == o {
        return this;
    }
    let source_count = element_count(e.mem.u32(o + 0x0C), e.mem.u32(o + 0x10), 0x38);
    if source_count == 0 {
        typed_call!(FAMILY, 0x00b1_de20, frondengine::clear_guides(e, this));
        return this;
    }
    let own_count = element_count(e.mem.u32(t + 0x0C), e.mem.u32(t + 0x10), 0x38);
    if own_count < source_count {
        let capacity = vector_capacity(e, t, 0x38);
        if capacity < source_count {
            if e.mem.u32(t + 0x0C) != 0 {
                let last = e.mem.u32(t + 0x10);
                let mut element = e.mem.u32(t + 0x0C);
                while element != last {
                    typed_call!(
                        FAMILY,
                        0x00b1_e970,
                        super::vector_storage::tidy_frond_vertices(
                            e,
                            Ptr::new(OneWord::one_word(element))
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x00b3_9460,
                        spline::fn_00b39460(e, Ptr::new(element))
                    );

                    element = element.wrapping_add(0x38);
                }
                let block = e.mem.u32(t + 0x0C);
                e.call(OPERATOR_DELETE, &args![block]);
            }
            let wanted = element_count(e.mem.u32(o + 0x0C), e.mem.u32(o + 0x10), 0x38);
            if typed_call!(
                FAMILY,
                0x00b1_eb00,
                super::vector_storage::buy_nested_records(e, this.cast(), wanted)
            ) {
                let (first, last, storage) = (
                    e.mem.u32(o + 0x0C),
                    e.mem.u32(o + 0x10),
                    e.mem.u32(t + 0x0C),
                );
                let end = typed_call!(
                    FAMILY,
                    0x00b2_5fa0,
                    construct_guides(e, first, last, storage, t + 8, 0, 0)
                );
                e.mem.set_u32(t + 0x10, end);
            }
        } else {
            let middle = own_count
                .wrapping_mul(0x38)
                .wrapping_add(e.mem.u32(o + 0x0C));
            let (first, storage) = (e.mem.u32(o + 0x0C), e.mem.u32(t + 0x0C));
            typed_call!(
                FAMILY,
                0x00b2_3760,
                super::frond_vectors::assign_guides(e, first, middle, storage)
            );
            let (last, own_last) = (e.mem.u32(o + 0x10), e.mem.u32(t + 0x10));
            let end = typed_call!(
                FAMILY,
                0x00b2_5fa0,
                construct_guides(e, middle, last, own_last, t + 8, 0, 0)
            );
            e.mem.set_u32(t + 0x10, end);
        }
    } else {
        let (first, last, storage) = (
            e.mem.u32(o + 0x0C),
            e.mem.u32(o + 0x10),
            e.mem.u32(t + 0x0C),
        );
        let assigned = typed_call!(
            FAMILY,
            0x00b2_53f0,
            assign_guide_range(e, first, last, storage, 0, 0, 0)
        );
        let own_last = e.mem.u32(t + 0x10);
        typed_call!(
            FAMILY,
            0x00b1_ebc0,
            super::vector_storage::destroy_nested_range(e, this.cast(), assigned, own_last)
        );
        let new_end = element_count(e.mem.u32(o + 0x0C), e.mem.u32(o + 0x10), 0x38)
            .wrapping_mul(0x38)
            .wrapping_add(e.mem.u32(t + 0x0C));
        e.mem.set_u32(t + 0x10, new_end);
    }
    this
}

// Typed from 00b253f0
/// Assigns the guides `first..last` over the guides from `destination` on (`cdecl`, six
/// arguments, the last three flag bytes not read): `00b249d0` on each pair in order. Returns
/// the destination plus the element count times 0x38.
pub fn assign_guide_range(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let end = element_count(first, last, 0x38)
        .wrapping_mul(0x38)
        .wrapping_add(destination);
    let mut target = destination;
    let mut source = first;
    while source != last {
        typed_call!(
            FAMILY,
            0x00b2_49d0,
            assign_guide(e, Ptr::new(target), Ptr::new(source))
        );
        target = target.wrapping_add(0x38);
        source = source.wrapping_add(0x38);
    }
    end
}

// Typed from 00b25490
/// Clears the vertex vector (the engine map gives it no name; `fastcall`, `this` only): erases
/// the whole range with `00b25580`, from the checked iterator at the first element to the one
/// at the last.
pub fn clear_vertices(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let last = e.mem.u32(t + 0x10);
    let last_proxy = checked_iterator(e, t, last);
    let first = e.mem.u32(t + 0x0C);
    let first_proxy = checked_iterator(e, t, first);
    e.with_stack(8, |e, out| {
        typed_call!(
            FAMILY,
            0x00b2_5580,
            erase_vertices(e, this, out, first_proxy, first, last_proxy, last)
        );
    });
}

// Typed from 00b25580
/// The checked range erase of the vertex vector (the engine map gives it no name; `thiscall`,
/// five arguments): the iterators at `first` and `last` (their proxy words are not read) are
/// made with the range checks; when they differ the vertices from `last` to the end are copied
/// down over the erased ones (`00b260c0`), the elements left past the new end are destroyed
/// (nothing to do) and the end pointer is set to the new end. Writes the iterator at `first`
/// (proxy, position) to `out` and returns it.
pub fn erase_vertices(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _unused_2: u32,
    first: u32,
    _unused_4: u32,
    last: u32,
) -> Ptr {
    let t = this.addr();
    let first_proxy = checked_iterator(e, t, first);
    let last_proxy = checked_iterator(e, t, last);
    let differ = e.with_stack(0x10, |e, frame| {
        let a = frame.addr();
        let b = a + 8;
        e.mem.set_u32(a, first_proxy);
        e.mem.set_u32(a + 4, first);
        e.mem.set_u32(b, last_proxy);
        e.mem.set_u32(b + 4, last);
        typed_call!(
            FAMILY,
            0x00b1_6830,
            super::flare_vectors::iterators_differ(e, Ptr::new(a), Ptr::new(OneWord::one_word(b)))
        )
    });
    if differ {
        let end = e.mem.u32(t + 0x10);
        let new_end = typed_call!(
            FAMILY,
            0x00b2_60c0,
            assign_vertex_range(e, last, end, first)
        );
        let end = e.mem.u32(t + 0x10);
        let mut element = new_end;
        while element != end {
            element = element.wrapping_add(0x38);
        }
        e.mem.set_u32(t + 0x10, new_end);
    }
    e.mem.set_u32(out.addr(), first_proxy);
    e.mem.set_u32(out.addr() + 4, first);
    out
}

// Typed from 00b25680
/// The three-way partition of the guide sort (`std::_Unguarded_partition`'s relative; the engine
/// map gives it no name; `cdecl`, four arguments, the last a byte-sized empty comparison
/// object): the pivot is the middle guide, after `00b26160` has put a median of the range there.
/// Equal keys (by `<` in both directions, so also incomparable ones) around the pivot are
/// gathered next to it by swapping guides (`00b26ab0`): the equal ones below the pivot to its
/// end, the equal ones above it past the pivot's run. Writes the start and the end of the equal
/// run to `out` and returns `out`. The keys are the fuzzy surface areas at `+0x2C`.
pub fn partition_guides(e: &mut Engine, out: Ptr, first: u32, last: u32, comparison: u8) -> Ptr {
    let key = |e: &Engine, guide: u32| e.mem.f32(guide.wrapping_add(0x2C));
    let middle = (element_count(first, last, 0x38) as i32 / 2).wrapping_mul(0x38) as u32;
    let middle = middle.wrapping_add(first);
    typed_call!(
        FAMILY,
        0x00b2_6160,
        select_pivot(e, first, middle, last.wrapping_sub(0x38), comparison)
    );
    // `pivot` runs down over the keys equal to the pivot's, `run_end` up past them.
    let mut pivot = middle;
    let mut run_end = pivot.wrapping_add(0x38);
    while first < pivot {
        // The exe compares the previous guide's key (`pivot - 0xC` is `pivot - 0x38 + 0x2C`).
        if key(e, pivot) < e.mem.f32(pivot.wrapping_sub(0xC)) {
            break;
        }
        if e.mem.f32(pivot.wrapping_sub(0xC)) < key(e, pivot) {
            break;
        }
        pivot = pivot.wrapping_sub(0x38);
    }
    while run_end < last {
        if key(e, pivot) < key(e, run_end) {
            break;
        }
        if key(e, run_end) < key(e, pivot) {
            break;
        }
        run_end = run_end.wrapping_add(0x38);
    }
    let mut up = run_end;
    let mut down = pivot;
    let mut low_run = pivot;
    let mut high_run = run_end;
    // `up` scans above the run, `down` below it; `low_run` and `high_run` are the run's ends.
    loop {
        while up < last {
            if key(e, up) < key(e, low_run) {
                up = up.wrapping_add(0x38);
                continue;
            }
            if key(e, low_run) < key(e, up) {
                break;
            }
            let moved = high_run;
            high_run = high_run.wrapping_add(0x38);
            typed_call!(
                FAMILY,
                0x00b2_6ab0,
                swap_guides(e, Ptr::new(moved), Ptr::new(up))
            );
            up = up.wrapping_add(0x38);
        }
        while first < down {
            if key(e, low_run) < e.mem.f32(down.wrapping_sub(0xC)) {
                down = down.wrapping_sub(0x38);
                continue;
            }
            if e.mem.f32(down.wrapping_sub(0xC)) < key(e, low_run) {
                break;
            }
            low_run = low_run.wrapping_sub(0x38);
            typed_call!(
                FAMILY,
                0x00b2_6ab0,
                swap_guides(e, Ptr::new(low_run), Ptr::new(down.wrapping_sub(0x38)))
            );
            down = down.wrapping_sub(0x38);
        }
        if down == first && up == last {
            e.mem.set_u32(out.addr(), low_run);
            e.mem.set_u32(out.addr() + 4, high_run);
            return out;
        }
        if down == first {
            if high_run != up {
                typed_call!(
                    FAMILY,
                    0x00b2_6ab0,
                    swap_guides(e, Ptr::new(low_run), Ptr::new(high_run))
                );
            }
            high_run = high_run.wrapping_add(0x38);
            let (moved, partner) = (up, low_run);
            low_run = low_run.wrapping_add(0x38);
            up = up.wrapping_add(0x38);
            typed_call!(
                FAMILY,
                0x00b2_6ab0,
                swap_guides(e, Ptr::new(partner), Ptr::new(moved))
            );
        } else if up == last {
            down = down.wrapping_sub(0x38);
            low_run = low_run.wrapping_sub(0x38);
            if down != low_run {
                typed_call!(
                    FAMILY,
                    0x00b2_6ab0,
                    swap_guides(e, Ptr::new(down), Ptr::new(low_run))
                );
            }
            high_run = high_run.wrapping_sub(0x38);
            typed_call!(
                FAMILY,
                0x00b2_6ab0,
                swap_guides(e, Ptr::new(low_run), Ptr::new(high_run))
            );
        } else {
            down = down.wrapping_sub(0x38);
            typed_call!(
                FAMILY,
                0x00b2_6ab0,
                swap_guides(e, Ptr::new(up), Ptr::new(down))
            );
            up = up.wrapping_add(0x38);
        }
    }
}

// Typed from 00b25a90
/// Copies the 0x18-byte elements `first..last` (six words each) to uninitialised storage from
/// `destination` on (`cdecl`, six arguments: the allocator and two flag bytes are not read); a
/// null destination slot is skipped as in the placement `new`. Returns the end of the
/// destination.
/// The exception frame is not translated (ADR-0013).
pub fn copy_records(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut target = destination;
    let mut source = first;
    while source != last {
        if target != 0 {
            copy_range_words(e, target, source, 6);
        }
        target = target.wrapping_add(0x18);
        source = source.wrapping_add(0x18);
    }
    target
}

// Typed from 00b25ba0
/// Copy-constructs the textures `first..last` at uninitialised storage from `destination` on
/// (`00b22f80`; `cdecl`, six arguments: the allocator and two flag bytes are not read); a null
/// destination slot is skipped as in the placement `new`. Returns the end of the destination.
/// The exception frame is not translated (ADR-0013).
pub fn construct_textures(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut target = destination;
    let mut source = first;
    while source != last {
        if target != 0 {
            typed_call!(
                FAMILY,
                0x00b2_2f80,
                super::frond_vectors::copy_texture(
                    e,
                    Ptr::new(OneWord::one_word(target)),
                    Ptr::new(OneWord::one_word(source))
                )
            );
        }
        target = target.wrapping_add(0x2C);
        source = source.wrapping_add(0x2C);
    }
    target
}

// Typed from 00b25ca0
/// Moves the guide vectors `first..last` (0x18-byte elements) into uninitialised storage from
/// `destination` on (`cdecl`, six arguments: the allocator and two flag bytes are not read): an
/// empty guide vector is made on the stack (`00b1d8a0`); for each element a copy of it is
/// constructed at the destination slot (`00b231f0`, skipped for a null slot) and the destination
/// then exchanges its contents with the source element (`00b267a0`). The temporary is tidied
/// (`00b1ec70`) and its proxy deleted. Returns the end of the destination.
/// The exception frame is not translated (ADR-0013).
pub fn move_guide_vectors(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    e.with_stack(0x18, |e, temporary| {
        let temp = temporary.addr();
        typed_call!(
            FAMILY,
            0x00b1_d8a0,
            frondengine::construct_guide_vector(e, temporary)
        );
        let mut target = destination;
        let mut source = first;
        while source != last {
            if target != 0 {
                typed_call!(
                    FAMILY,
                    0x00b2_31f0,
                    super::frond_vectors::copy_guide_vector(
                        e,
                        Ptr::new(OneWord::one_word(target)),
                        Ptr::new(temp)
                    )
                );
            }
            typed_call!(
                FAMILY,
                0x00b2_67a0,
                swap_guide_vectors(e, Ptr::new(target), Ptr::new(source))
            );
            target = target.wrapping_add(0x18);
            source = source.wrapping_add(0x18);
        }
        typed_call!(
            FAMILY,
            0x00b1_ec70,
            super::vector_storage::tidy_nested_records(e, Ptr::new(temp))
        );
        let proxy = e.mem.u32(temp);
        e.call(OPERATOR_DELETE, &args![proxy]);
        target
    })
}

// Typed from 00b25e20
/// Moves the float vectors `first..last` (0x18-byte elements) into uninitialised storage from
/// `destination` on (`cdecl`, six arguments: the allocator and two flag bytes are not read): an
/// empty float vector is made on the stack (`00449fd0`); for each element a copy of it is
/// constructed at the destination slot (`00b22ff0`, skipped for a null slot) and the destination
/// then exchanges its contents with the source element (`00b26570`). The temporary is tidied
/// (`0065f240`) and its proxy deleted. Returns the end of the destination.
/// The exception frame is not translated (ADR-0013).
pub fn move_float_vectors(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    e.with_stack(0x18, |e, temporary| {
        let temp = temporary.addr();
        typed_call!(
            forms::FAMILY,
            0x0044_9fd0,
            forms::word_vector::word_vector_construct(e, temp)
        );
        let mut target = destination;
        let mut source = first;
        while source != last {
            if target != 0 {
                typed_call!(
                    FAMILY,
                    0x00b2_2ff0,
                    super::frond_vectors::copy_float_vector(
                        e,
                        Ptr::new(OneWord::one_word(target)),
                        Ptr::new(temp)
                    )
                );
            }
            typed_call!(
                FAMILY,
                0x00b2_6570,
                swap_float_vectors(e, Ptr::new(target), Ptr::new(source))
            );
            target = target.wrapping_add(0x18);
            source = source.wrapping_add(0x18);
        }
        e.call(FLOAT_VECTOR_TIDY, &args![temp]);
        let proxy = e.mem.u32(temp);
        e.call(OPERATOR_DELETE, &args![proxy]);
        target
    })
}

// Typed from 00b25fa0
/// Copy-constructs the guides `first..last` at uninitialised storage from `destination` on
/// (`00b1ff50`; `cdecl`, six arguments: the allocator and two flag bytes are not read); a null
/// destination slot is skipped as in the placement `new`. Returns the end of the destination.
/// The exception frame is not translated (ADR-0013).
pub fn construct_guides(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut target = destination;
    let mut source = first;
    while source != last {
        if target != 0 {
            typed_call!(
                FAMILY,
                0x00b1_ff50,
                super::frond_vectors::copy_guide(
                    e,
                    Ptr::new(OneWord::one_word(target)),
                    Ptr::new(OneWord::one_word(source))
                )
            );
        }
        target = target.wrapping_add(0x38);
        source = source.wrapping_add(0x38);
    }
    target
}

// Typed from 00b260c0
/// Copies the vertices `first..last` (0x38 bytes, 14 words) over the vertices from
/// `destination` on (`cdecl`, three arguments). Returns the destination plus the element count
/// times 0x38.
pub fn assign_vertex_range(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let mut target = destination;
    let mut source = first;
    while source != last {
        copy_range_words(e, target, source, 14);
        target = target.wrapping_add(0x38);
        source = source.wrapping_add(0x38);
    }
    element_count(first, last, 0x38)
        .wrapping_mul(0x38)
        .wrapping_add(destination)
}

// Typed from 00b26160
/// The pivot choice of the guide sort (the engine map gives it no name; `cdecl`, four arguments,
/// the last a byte-sized empty comparison object that is not read): puts the median of three
/// guides of `first`, `middle` and `last` at `middle` (`00b269d0`). Over 40 elements between
/// `first` and `last` (`last` is the last guide, not the end) it takes the median of three
/// medians of three, spaced an eighth of the range apart (`(count + 1) / 8` guides, rounded
/// toward zero).
pub fn select_pivot(e: &mut Engine, first: u32, middle: u32, last: u32, comparison: u8) {
    let comparison = u32::from(comparison);
    if element_count(first, last, 0x38) as i32 > 0x28 {
        let count = element_count(first, last, 0x38) as i32 + 1;
        // `ADD 7 if negative; SAR 3`: a division by 8 toward zero.
        let step = ((count + ((count >> 31) & 7)) >> 3).wrapping_mul(0x38) as u32;
        typed_call!(
            FAMILY,
            0x00b2_69d0,
            median_three(
                e,
                first,
                first.wrapping_add(step),
                first.wrapping_add(step.wrapping_mul(2)),
                comparison,
            )
        );
        typed_call!(
            FAMILY,
            0x00b2_69d0,
            median_three(
                e,
                middle.wrapping_sub(step),
                middle,
                middle.wrapping_add(step),
                comparison,
            )
        );
        typed_call!(
            FAMILY,
            0x00b2_69d0,
            median_three(
                e,
                last.wrapping_sub(step.wrapping_mul(2)),
                last.wrapping_sub(step),
                last,
                comparison,
            )
        );
        typed_call!(
            FAMILY,
            0x00b2_69d0,
            median_three(
                e,
                first.wrapping_add(step),
                middle,
                last.wrapping_sub(step),
                comparison,
            )
        );
    } else {
        typed_call!(
            FAMILY,
            0x00b2_69d0,
            median_three(e, first, middle, last, comparison)
        );
    }
}

// Typed from 00b26260
/// `std::make_heap` of the guide sort (the engine map gives it no name; `cdecl`, five arguments,
/// the third a byte-sized empty comparison object, the last two zeros): for each of the first
/// half of the guides, from the middle down to the first, a copy of the guide is made
/// (`00b1ff50`) in the outgoing argument area of `00b26b50`, which sifts it down and destroys it
/// there (the copy's proxy names that area).
pub fn make_heap(
    e: &mut Engine,
    first: u32,
    last: u32,
    comparison: u8,
    _unused_3: u32,
    _unused_4: u32,
) {
    let count = element_count(first, last, 0x38) as i32;
    let mut half = count / 2;
    while half > 0 {
        half -= 1;
        let element = (half.wrapping_mul(0x38) as u32).wrapping_add(first);
        // 00b2629f: `SUB ESP,0x38; MOV EDX,ESP`: the copy is built in the outgoing argument
        // area, which stays in place as `00b26b50`'s own `[EBP+0x14]` (its caller's
        // `ADD ESP,0x48` frees it).
        e.with_stack(0x38, |e, outgoing| {
            typed_call!(
                FAMILY,
                0x00b1_ff50,
                super::frond_vectors::copy_guide(
                    e,
                    Ptr::new(OneWord::one_word(outgoing)),
                    Ptr::new(OneWord::one_word(element))
                )
            ); // 00b262aa
            typed_call!(
                FAMILY,
                0x00b2_6b50,
                adjust_heap(
                    e,
                    first,
                    half,
                    count,
                    GuideArgument::from_area(e, outgoing),
                    comparison
                )
            ); // 00b262be: the area itself
        });
    }
}

// Typed from 00b262d0
/// The insertion sort of the guide sort (`std::_Insertion_sort`; the engine map gives it no
/// name; `cdecl`, four arguments, the last two not read): for each guide after the first, a copy
/// is made on the stack (`00b1ff50`); when its key (the fuzzy surface area) is greater than the
/// first guide's, the range before it is moved up by one (`00b26ce0`) and the copy assigned to
/// the first slot; otherwise the guides before it with a smaller key are moved up one by one
/// (`00b249d0`) and the copy assigned to the hole. The copy is tidied (`00b1e970`) and its proxy
/// deleted.
/// The exception frame is not translated (ADR-0013).
pub fn insertion_sort(e: &mut Engine, first: u32, last: u32, _unused_2: u32, _unused_3: u32) {
    if first == last {
        return;
    }
    let mut current = first;
    loop {
        current = current.wrapping_add(0x38);
        if current == last {
            break;
        }
        let mut hole = current;
        e.with_stack(0x38, |e, copy| {
            let temp = copy.addr();
            typed_call!(
                FAMILY,
                0x00b1_ff50,
                super::frond_vectors::copy_guide(
                    e,
                    Ptr::new(temp),
                    Ptr::new(OneWord::one_word(current))
                )
            );
            let temp_key = e.mem.f32(temp + 0x2C);
            if e.mem.f32(first.wrapping_add(0x2C)) < temp_key {
                hole = hole.wrapping_add(0x38);
                typed_call!(
                    FAMILY,
                    0x00b2_6ce0,
                    move_guides_backward(e, first, current, hole)
                );
                typed_call!(
                    FAMILY,
                    0x00b2_49d0,
                    assign_guide(e, Ptr::new(first), Ptr::new(temp))
                );
            } else {
                let mut previous = hole;
                loop {
                    hole = previous;
                    previous = previous.wrapping_sub(0x38);
                    if e.mem.f32(previous.wrapping_add(0x2C)) < temp_key {
                        typed_call!(
                            FAMILY,
                            0x00b2_49d0,
                            assign_guide(e, Ptr::new(hole), Ptr::new(previous))
                        );
                    } else {
                        break;
                    }
                }
                typed_call!(
                    FAMILY,
                    0x00b2_49d0,
                    assign_guide(e, Ptr::new(hole), Ptr::new(temp))
                );
            }
            typed_call!(
                FAMILY,
                0x00b1_e970,
                super::vector_storage::tidy_frond_vertices(e, Ptr::new(OneWord::one_word(temp)))
            );
            let proxy = e.mem.u32(temp);
            e.call(OPERATOR_DELETE, &args![proxy]);
        });
    }
}

// Typed from 00b26450
/// Copy-constructs the guides `first..last` at `destination` (`cdecl`, four arguments, the last
/// the allocator, which is not read): `00b25fa0` with two flag bytes the exe leaves
/// uninitialised (zeros here). Returns what it returns, the end of the destination.
pub fn copy_guide_range(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_5fa0,
        construct_guides(e, first, last, destination, allocator, 0, 0)
    )
}

// Typed from 00b264a0
/// Copy-constructs the vertices `first..last` at `destination` (`cdecl`, four arguments, the
/// last the allocator, which is not read): `00b26db0` with two flag bytes the exe leaves
/// uninitialised (zeros here). Returns what it returns, the end of the destination.
pub fn copy_vertex_range(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_6db0,
        construct_vertices(e, first, last, destination, allocator, 0, 0)
    )
}

// Typed from 00b264f0
/// Copies the vertices `first..last` (0x38 bytes, 14 words) over the vertices from
/// `destination` on (`cdecl`, six arguments: the last three are not read). Returns the
/// destination plus the element count times 0x38.
pub fn assign_vertex_records(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut target = destination;
    let mut source = first;
    while source != last {
        copy_range_words(e, target, source, 14);
        target = target.wrapping_add(0x38);
        source = source.wrapping_add(0x38);
    }
    element_count(first, last, 0x38)
        .wrapping_mul(0x38)
        .wrapping_add(destination)
}

// Typed from 00b26570
/// Exchanges float-vector storage and proxies, updating the proxies' owners; a self swap does nothing.
/// The exception frame is not translated (ADR-0013).
pub fn swap_float_vectors(e: &mut Engine, this: Ptr, other: Ptr) {
    swap_vector_storage(e, this, other);
}

// Typed from 00b267a0
/// Exchanges guide-vector storage and proxies, updating the proxies' owners; a self swap does nothing.
/// The exception frame is not translated (ADR-0013).
pub fn swap_guide_vectors(e: &mut Engine, this: Ptr, other: Ptr) {
    swap_vector_storage(e, this, other);
}

fn swap_words(e: &mut Engine, a: u32, b: u32) {
    if a != b {
        let (x, y) = (e.mem.u32(a), e.mem.u32(b));
        e.mem.set_u32(a, y);
        e.mem.set_u32(b, x);
    }
}

fn swap_vector_storage(e: &mut Engine, this: Ptr, other: Ptr) {
    let (a, b) = (this.addr(), other.addr());
    if a == b {
        return;
    }
    swap_words(e, a, b);
    let (pa, pb) = (e.mem.u32(a), e.mem.u32(b));
    swap_words(e, pb, pa);
    for offset in [0x0c, 0x10, 0x14] {
        swap_words(e, b + offset, a + offset);
    }
}

// Typed from 00b269d0
/// The median of three of the guide sort (the engine map gives it no name; `cdecl`, four
/// arguments, the last a byte-sized empty comparison object that is not read): orders the three
/// guides `a`, `b`, `c` by their keys (the fuzzy surface areas at `+0x2C`), swapping them
/// (`00b26ab0`) so that the key of `b` is not above `a`'s and `c`'s is not above `b`'s, in the
/// exe's three comparisons: `a < b`, then `b < c`, then `a < b` again.
pub fn median_three(e: &mut Engine, a: u32, b: u32, c: u32, _unused_3: u32) {
    if e.mem.f32(a.wrapping_add(0x2C)) < e.mem.f32(b.wrapping_add(0x2C)) {
        typed_call!(
            FAMILY,
            0x00b2_6ab0,
            swap_guides(e, Ptr::new(b), Ptr::new(a))
        );
    }
    if e.mem.f32(b.wrapping_add(0x2C)) < e.mem.f32(c.wrapping_add(0x2C)) {
        typed_call!(
            FAMILY,
            0x00b2_6ab0,
            swap_guides(e, Ptr::new(c), Ptr::new(b))
        );
    }
    if e.mem.f32(a.wrapping_add(0x2C)) < e.mem.f32(b.wrapping_add(0x2C)) {
        typed_call!(
            FAMILY,
            0x00b2_6ab0,
            swap_guides(e, Ptr::new(b), Ptr::new(a))
        );
    }
}

// Typed from 00b26ab0
/// Swaps two guides (`std::iter_swap`; the engine map gives it no name; `cdecl`, two
/// arguments): nothing when they are the same; otherwise a copy of the first is made on the
/// stack (`00b1ff50`), the first is assigned the second (`00b249d0`), the second the copy, and
/// the copy is tidied (`00b1e970`) and its proxy deleted.
/// The exception frame is not translated (ADR-0013).
pub fn swap_guides(e: &mut Engine, first: Ptr, second: Ptr) {
    if first == second {
        return;
    }
    e.with_stack(0x38, |e, copy| {
        typed_call!(
            FAMILY,
            0x00b1_ff50,
            super::frond_vectors::copy_guide(e, Ptr::new(OneWord::one_word(copy)), first.cast())
        );
        typed_call!(FAMILY, 0x00b2_49d0, assign_guide(e, first, second));
        typed_call!(FAMILY, 0x00b2_49d0, assign_guide(e, second, copy.cast()));
        typed_call!(
            FAMILY,
            0x00b1_e970,
            super::vector_storage::tidy_frond_vertices(e, Ptr::new(OneWord::one_word(copy)))
        );
        let proxy = e.mem.u32(copy.addr());
        e.call(OPERATOR_DELETE, &args![proxy]);
    });
}

/// Destroys the guide passed by value to `00b26b50` and `00b26e80` where it lies, in the
/// callee's own argument area (`[EBP+0x14]`), as both do at their end: its vertex vector tidied
/// (`00b1e970`, `LEA ECX,[EBP+0x14]`) and its proxy (the word at `+0`) deleted.
fn destroy_guide_argument(e: &mut Engine, value: Ptr) {
    typed_call!(
        FAMILY,
        0x00b1_e970,
        super::vector_storage::tidy_frond_vertices(e, value)
    );
    let proxy = e.mem.u32(value.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00b26b50
/// `std::_Adjust_heap` of the guide sort (the engine map gives it no name; `cdecl`: the first
/// guide, the hole and bottom indices, the guide `value` passed by value (14 words, copy
/// constructed by the caller) and the byte-sized empty comparison object): moves the hole down
/// by assigning to it the child with the larger key (the second child unless the first has a
/// key below it; `00b249d0`), until the hole has no children left (a lone last child is
/// assigned too); then pushes `value` up from the hole (`00b26e80`, with a fresh copy of
/// `value` built in its argument area). `value` is destroyed at the end (`00b1e970` and its
/// proxy deleted).
///
/// `value` is the address of the argument area that holds the by-value guide (the exe's
/// `[EBP+0x14]`): the caller built the copy there, so the proxy of its vertex vector names that
/// area, and it is worked on and destroyed in place.
/// The exception frame is not translated (ADR-0013).
pub fn adjust_heap(
    e: &mut Engine,
    first: u32,
    hole: i32,
    bottom: i32,
    value: GuideArgument,
    comparison: u8,
) {
    value.with_area(e, |e, value| {
        let guide = |index: i32| (index.wrapping_mul(0x38) as u32).wrapping_add(first);
        let top = hole;
        let mut hole = hole;
        let mut child = hole.wrapping_mul(2).wrapping_add(2);
        while child < bottom {
            if e.mem.f32(guide(child.wrapping_sub(1)).wrapping_add(0x2C))
                < e.mem.f32(guide(child).wrapping_add(0x2C))
            {
                child = child.wrapping_sub(1);
            }
            typed_call!(
                FAMILY,
                0x00b2_49d0,
                assign_guide(e, Ptr::new(guide(hole)), Ptr::new(guide(child)))
            );
            hole = child;
            child = child.wrapping_mul(2).wrapping_add(2);
        }
        if child == bottom {
            typed_call!(
                FAMILY,
                0x00b2_49d0,
                assign_guide(
                    e,
                    Ptr::new(guide(hole)),
                    Ptr::new(guide(bottom.wrapping_sub(1))),
                )
            );
            hole = bottom.wrapping_sub(1);
        }
        // 00b26c38: `SUB ESP,0x38; MOV ECX,ESP`: the copy of `value` is built in the outgoing
        // argument area, which stays in place as `00b26e80`'s own `[EBP+0x14]` (`ADD ESP,0x48`
        // at 00b26c5d frees it).
        e.with_stack(0x38, |e, outgoing| {
            typed_call!(
                FAMILY,
                0x00b1_ff50,
                super::frond_vectors::copy_guide(
                    e,
                    Ptr::new(OneWord::one_word(outgoing)),
                    Ptr::new(OneWord::one_word(value))
                )
            ); // 00b26c44: from [EBP+0x14]
            typed_call!(
                FAMILY,
                0x00b2_6e80,
                push_heap(
                    e,
                    first,
                    hole,
                    top,
                    GuideArgument::from_area(e, outgoing),
                    comparison
                )
            ); // 00b26c58: the area itself
        });
        destroy_guide_argument(e, value); // 00b26c6e..00b26c87: `value` at [EBP+0x14] itself
    });
}

// Typed from 00b26ca0
/// `std::pop_heap` of the guide sort (`cdecl`, three arguments, the last a byte-sized empty
/// comparison object): with more than one guide, calls `00b26f90` on the range.
pub fn pop_heap(e: &mut Engine, first: u32, last: u32, comparison: u8) {
    if element_count(first, last, 0x38) as i32 > 1 {
        typed_call!(
            FAMILY,
            0x00b2_6f90,
            pop_heap_unchecked(e, first, last, comparison, 0)
        );
    }
}

// Typed from 00b26ce0
/// Assigns the guides `first..last` backwards over the guides that end at `destination_end`
/// (`cdecl`, three arguments): from the last element down, each destination guide is assigned
/// the source guide (`00b249d0`). Returns the start of the destination range (`destination_end`
/// minus the element count times 0x38).
pub fn move_guides_backward(e: &mut Engine, first: u32, last: u32, destination_end: u32) -> u32 {
    let start = destination_end.wrapping_sub(element_count(first, last, 0x38).wrapping_mul(0x38));
    let mut source = last;
    let mut target = destination_end;
    while first != source {
        source = source.wrapping_sub(0x38);
        target = target.wrapping_sub(0x38);
        typed_call!(
            FAMILY,
            0x00b2_49d0,
            assign_guide(e, Ptr::new(target), Ptr::new(source))
        );
    }
    start
}

// Typed from 00b26db0
/// Copies the vertices `first..last` (0x38 bytes, 14 words) to uninitialised storage from
/// `destination` on (`cdecl`, six arguments: the allocator and two flag bytes are not read); a
/// null destination slot is skipped as in the placement `new`. Returns the end of the
/// destination.
/// The exception frame is not translated (ADR-0013).
pub fn construct_vertices(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut target = destination;
    let mut source = first;
    while source != last {
        if target != 0 {
            copy_range_words(e, target, source, 14);
        }
        target = target.wrapping_add(0x38);
        source = source.wrapping_add(0x38);
    }
    target
}

// Typed from 00b26e80
/// `std::_Push_heap_0` of the guide sort (the engine map gives it no name; `cdecl`: the first
/// guide, the hole and top indices, the guide `value` passed by value (14 words) and the
/// byte-sized empty comparison object): while the hole is above `top` and the parent's key
/// (`(hole - 1) / 2`, the fuzzy surface area at `+0x2C`) is greater than `value`'s, the parent
/// is assigned to the hole (`00b249d0`) and the hole moves to it; then `value` is assigned to
/// the hole and destroyed (`00b1e970`, its proxy deleted).
///
/// `value` is the address of the argument area that holds the by-value guide (the exe's
/// `[EBP+0x14]`): the caller built the copy there (`00b26c38`..`00b26c44`), so the proxy of its
/// vertex vector names that area, and it is read and destroyed in place.
/// The exception frame is not translated (ADR-0013).
pub fn push_heap(
    e: &mut Engine,
    first: u32,
    hole: i32,
    top: i32,
    value: GuideArgument,
    _comparison: u8,
) {
    value.with_area(e, |e, value| {
        let guide = |index: i32| (index.wrapping_mul(0x38) as u32).wrapping_add(first);
        let argument = value.addr(); // [EBP+0x14]: the guide is worked on where the caller built it
        let mut hole = hole;
        let mut parent = hole.wrapping_sub(1) / 2;
        while top < hole {
            if e.mem.f32(argument + 0x2C) < e.mem.f32(guide(parent).wrapping_add(0x2C)) {
                typed_call!(
                    FAMILY,
                    0x00b2_49d0,
                    assign_guide(e, Ptr::new(guide(hole)), Ptr::new(guide(parent)))
                );
                hole = parent;
                parent = hole.wrapping_sub(1) / 2;
            } else {
                break;
            }
        }
        typed_call!(
            FAMILY,
            0x00b2_49d0,
            assign_guide(e, Ptr::new(guide(hole)), value)
        ); // 00b26f2f: `LEA EAX,[EBP+0x14]`
        destroy_guide_argument(e, value); // 00b26f4f..00b26f6e: `value` at [EBP+0x14] itself
    });
}

// Typed from 00b26f90
/// `std::_Pop_heap` of the guide sort (the engine map gives it no name; `cdecl`, four arguments,
/// the third a byte-sized empty comparison object, the last not read): takes a copy of the last
/// guide (`00b1ff50`), assigns the first guide to the last slot (`00b249d0`) and sifts the copy
/// down from the root over the shortened range (`00b26b50`, with a fresh copy of it passed by
/// value, built in `00b26b50`'s argument area). The temporary is tidied (`00b1e970`) and its
/// proxy deleted.
/// The exception frame is not translated (ADR-0013).
pub fn pop_heap_unchecked(e: &mut Engine, first: u32, last: u32, comparison: u8, _unused_3: u32) {
    let last_guide = last.wrapping_sub(0x38);
    e.with_stack(0x38, |e, temporary| {
        let temp = temporary.addr();
        typed_call!(
            FAMILY,
            0x00b1_ff50,
            super::frond_vectors::copy_guide(
                e,
                Ptr::new(temp),
                Ptr::new(OneWord::one_word(last_guide))
            )
        );
        typed_call!(
            FAMILY,
            0x00b2_49d0,
            assign_guide(e, Ptr::new(last_guide), Ptr::new(first))
        );
        // 00b26fe5: `SUB ESP,0x38; MOV ECX,ESP`: the copy is built in the outgoing argument
        // area, which stays in place as `00b26b50`'s own `[EBP+0x14]` (`ADD ESP,0x48` at
        // 00b27019 frees it).
        e.with_stack(0x38, |e, outgoing| {
            typed_call!(
                FAMILY,
                0x00b1_ff50,
                super::frond_vectors::copy_guide(
                    e,
                    Ptr::new(OneWord::one_word(outgoing)),
                    Ptr::new(temp)
                )
            ); // 00b26ff1
            let count = element_count(first, last_guide, 0x38) as i32;
            typed_call!(
                FAMILY,
                0x00b2_6b50,
                adjust_heap(
                    e,
                    first,
                    0,
                    count,
                    GuideArgument::from_area(e, outgoing),
                    comparison
                )
            ); // 00b27014: the area itself
        });
        typed_call!(
            FAMILY,
            0x00b1_e970,
            super::vector_storage::tidy_frond_vertices(e, Ptr::new(OneWord::one_word(temp)))
        );
        let proxy = e.mem.u32(temp);
        e.call(OPERATOR_DELETE, &args![proxy]);
    });
}

// Typed from 00b27060
/// Clears the byte at `+0x30` of its `this` (`fastcall`; the Xbox PDB's `CSimpleBillboard`
/// has `m_bValid` there, but the engine map gives the function no name, so only the body is
/// asserted). Returns `this`.
pub fn invalidate_billboard(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u8(this.addr() + 0x30, 0);
    this
}

// Typed from 00b27080
/// Builds the four static billboard direction vectors from a direction (`cdecl`, one argument,
/// a pointer to three floats; the engine map gives it no name): the angle is
/// `atan2(direction.y, direction.x)` (`00ec9760`) rounded to a float and multiplied by the
/// double at `[010a4d90]` (57.29578; the exe stores and reloads the float, which changes
/// nothing for a float result). The static vector table the function fills on its first run
/// (guard bits 0 to 4 at `[011f8d04]`, each block run once: four unit-ish vectors at
/// `011f8cf8`, `011f8cec`, `011f8ce0` and `011f8cd4`, the table of four zeroed `CVec3`s at
/// `011f8ca4`) is copied into that table (`011f8ca4` to `011f8cd0`), an identity matrix is
/// rotated by the angle (`00b273d0`) and each of the four vectors is multiplied by it
/// (`00b12890`), the results stored to the four vectors at `011f8d08`, `011f8d14`, `011f8d20`
/// and `011f8d2c`.
pub fn billboard_directions(e: &mut Engine, direction: Ptr) {
    let d = direction.addr();
    // The direction's floats are copied through the x87 stack into locals (the third is not used).
    let x = x87_quiet(e.mem.f32(d));
    let y = x87_quiet(e.mem.f32(d + 4));
    let angle = typed_call!(
        crate::crt::FAMILY,
        0x00ec_9760,
        crate::crt::crt_e::atan2(e, f64::from(y), f64::from(x))
    );
    let angle_float = x87_load32(x87_store32(angle));
    let angle_float = x87_load32(x87_store32(angle_float));
    let scale: f64 = e.global(ANGLE_DIVISOR);
    let angle = f32::from_bits(x87_store32(x87_mul(angle_float, scale)));
    let flags = e.mem.u32(BILLBOARD_GUARD);
    if flags & 1 == 0 {
        e.mem
            .set_u32(BILLBOARD_GUARD, e.mem.u32(BILLBOARD_GUARD) | 1);
        e.mem.set_f32(BILLBOARD_VECTOR_A, 0.0);
        copy_float(e, BILLBOARD_VECTOR_A + 4, HALF_FLOAT);
        e.mem.set_f32(BILLBOARD_VECTOR_A + 8, 1.0);
    }
    if e.mem.u32(BILLBOARD_GUARD) & 2 == 0 {
        e.mem
            .set_u32(BILLBOARD_GUARD, e.mem.u32(BILLBOARD_GUARD) | 2);
        e.mem.set_f32(BILLBOARD_VECTOR_B, 0.0);
        copy_float(e, BILLBOARD_VECTOR_B + 4, NEGATIVE_HALF_FLOAT);
        e.mem.set_f32(BILLBOARD_VECTOR_B + 8, 1.0);
    }
    if e.mem.u32(BILLBOARD_GUARD) & 4 == 0 {
        e.mem
            .set_u32(BILLBOARD_GUARD, e.mem.u32(BILLBOARD_GUARD) | 4);
        e.mem.set_f32(BILLBOARD_VECTOR_C, 0.0);
        copy_float(e, BILLBOARD_VECTOR_C + 4, NEGATIVE_HALF_FLOAT);
        e.mem.set_f32(BILLBOARD_VECTOR_C + 8, 0.0);
    }
    if e.mem.u32(BILLBOARD_GUARD) & 8 == 0 {
        e.mem
            .set_u32(BILLBOARD_GUARD, e.mem.u32(BILLBOARD_GUARD) | 8);
        e.mem.set_f32(BILLBOARD_VECTOR_D, 0.0);
        copy_float(e, BILLBOARD_VECTOR_D + 4, HALF_FLOAT);
        e.mem.set_f32(BILLBOARD_VECTOR_D + 8, 0.0);
    }
    if e.mem.u32(BILLBOARD_GUARD) & 0x10 == 0 {
        e.mem
            .set_u32(BILLBOARD_GUARD, e.mem.u32(BILLBOARD_GUARD) | 0x10);
        // Four vectors of the table, three floats each, zeroed one at a time.
        let mut count = 4i32;
        let mut vector = BILLBOARD_TABLE;
        loop {
            count -= 1;
            if count < 0 {
                break;
            }
            e.mem.set_f32(vector + 8, 0.0);
            e.mem.set_f32(vector + 4, 0.0);
            e.mem.set_f32(vector, 0.0);
            vector = vector.wrapping_add(0xC);
        }
    }
    let sources = [
        BILLBOARD_VECTOR_A,
        BILLBOARD_VECTOR_B,
        BILLBOARD_VECTOR_C,
        BILLBOARD_VECTOR_D,
    ];
    for (i, source) in sources.iter().enumerate() {
        for axis in [0u32, 4, 8] {
            copy_float(e, BILLBOARD_TABLE + 0xC * small(i) + axis, source + axis);
        }
    }
    e.with_stack(0x24, |e, matrix| {
        let m = matrix.addr();
        for (i, value) in [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
            .iter()
            .enumerate()
        {
            e.mem.set_f32(m + 4 * small(i), *value);
        }
        typed_call!(
            FAMILY,
            0x00b2_73d0,
            rotate_z(e, matrix.cast(), x87_quiet(angle))
        );
        for i in 0..4u32 {
            let source = BILLBOARD_TABLE + 0xC * i;
            let product = e.with_stack(0xC, |e, slot| {
                let result = typed_call!(
                    FAMILY,
                    0x00b1_2890,
                    branch::vector_times_matrix(e, Ptr::new(source), slot, Ptr::new(m))
                )
                .addr();
                [
                    e.mem.u32(result),
                    e.mem.u32(result + 4),
                    e.mem.u32(result + 8),
                ]
            });
            for (axis, word) in product.iter().enumerate() {
                e.mem
                    .set_u32(BILLBOARD_RESULTS + 0xC * i + 4 * small(axis), *word);
            }
        }
    });
}

// Typed from 00b273d0
/// Rotates a matrix about the z axis (the engine map gives it no name; `thiscall`, one float
/// argument, `RET 4`): builds a matrix with `cos`, `sin` of `angle / [010a4d90]` (each rounded to
/// a float, through the x87 stack) as the rows `(cos, sin, 0)`, `(-sin, cos, 0)` and
/// `(0, 0, 1)` over a freshly constructed identity (`00b12af0`), multiplies it with the matrix
/// at `this` (`00b12940`, result in a local) and copies the nine words of the product to `this`.
pub fn rotate_z(e: &mut Engine, this: Ptr, angle: f32) {
    e.with_stack(0x24, |e, rotation| {
        let m = rotation.addr();
        typed_call!(FAMILY, 0x00b1_2af0, branch::identity(e, Ptr::new(m)));
        let cosine = x87_quiet(scaled_trig(e, COS, angle));
        let sine = x87_quiet(scaled_trig(e, SIN, angle));
        e.mem.set_f32(m, cosine);
        e.mem.set_f32(m + 4, sine);
        e.mem.set_f32(m + 8, 0.0);
        e.mem
            .set_u32(m + 12, x87_store32(-x87_load32(sine.to_bits())));
        e.mem.set_f32(m + 16, cosine);
        e.mem.set_f32(m + 20, 0.0);
        e.mem.set_f32(m + 24, 0.0);
        e.mem.set_f32(m + 28, 0.0);
        e.mem.set_f32(m + 32, 1.0);
        e.with_stack(0x24, |e, product| {
            let result = typed_call!(
                FAMILY,
                0x00b1_2940,
                branch::matrix_product(e, Ptr::new(m), product, this)
            )
            .addr();
            copy_words(e, this.addr(), result, 9);
        });
    });
}

// Typed from 00b274a0
/// `CLeafGeometry::SLodGeometry::SLodGeometry` (Xbox PDB layout; `fastcall`, `this` only):
/// constructs the `SLeaf` base (`00b02c90`), then clears `m_bValid` (`+0x3C`) and
/// `m_pOrigCenterCoords` (`+0x40`). Returns `this`.
pub fn construct_lod(e: &mut Engine, this: Ptr<SLodGeometry>) -> Ptr<SLodGeometry> {
    typed_call!(
        scene::FAMILY,
        0x00b0_2c90,
        scene::speedtree::leaf_new(e, this.cast())
    );
    e.set(this, SLodGeometry::m_bValid, 0);
    e.set(this, SLodGeometry::m_pOrigCenterCoords, Ptr::NULL);
    this
}

// Typed from 00b274d0
/// Frees the arrays of one `CLeafGeometry::SLodGeometry` (Xbox PDB layout; `fastcall`, `this`
/// only): the pointers at `+0x10`, `+0x14`, `+0x18`, `+0x24`, `+0x28`, `+0x2C`, `+0x30`,
/// `+0x1C`, `+0x20`, `+0x34` and `+0x38` are released with `operator delete` and cleared, in
/// that order (all released first, then all cleared), then the original centre coordinates
/// at `+0x40` are released and cleared and the `SLeaf` base destructor (`00b02d40`) runs.
pub fn destroy_lod(e: &mut Engine, this: Ptr<SLodGeometry>) {
    let t = this.addr();
    for offset in LOD_ARRAYS {
        let array = e.mem.u32(t + offset);
        e.call(OPERATOR_DELETE, &args![array]);
    }
    for offset in LOD_ARRAYS {
        e.mem.set_u32(t + offset, 0);
    }
    let original = e.mem.u32(t + 0x40);
    e.call(OPERATOR_DELETE, &args![original]);
    e.mem.set_u32(t + 0x40, 0);
    typed_call!(
        scene::FAMILY,
        0x00b0_2d40,
        scene::speedtree::leaf_drop(e, this.cast())
    );
}

/// The array pointers of an `SLodGeometry` that `00b274d0` and `00b28ed0` release, in the
/// order the exe releases them (the original centre coordinates at `+0x40` come last).
const LOD_ARRAYS: [u32; 11] = [
    0x10, 0x14, 0x18, 0x24, 0x28, 0x2C, 0x30, 0x1C, 0x20, 0x34, 0x38,
];

// Typed from 00b27660
/// `CLeafGeometry::CLeafGeometry(CWindEngine *)` (Xbox PDB layout; `thiscall`, one argument,
/// `RET 4`): clears the manual-lighting and vertex-weighting bytes, stores the wind engine, sets
/// the rocking group count to 3 and clears the time offsets, leaf vertex, texture coordinate and
/// vertex program table pointers, the texture count, the leaf dimension and origin pointers,
/// the LOD count and the LOD pointer. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr<CLeafGeometry>, wind_engine: Ptr) -> Ptr<CLeafGeometry> {
    e.set(this, CLeafGeometry::m_bManualLighting, 0);
    e.set(this, CLeafGeometry::m_bVertexWeighting, 0);
    e.set(this, CLeafGeometry::m_pWindEngine, wind_engine);
    e.set(this, CLeafGeometry::m_usNumRockingGroups, 3);
    e.set(this, CLeafGeometry::m_pTimeOffsets, Ptr::NULL);
    e.set(this, CLeafGeometry::m_pLeafVertexes, Ptr::NULL);
    e.set(this, CLeafGeometry::m_pLeafTexCoords, Ptr::NULL);
    e.set(this, CLeafGeometry::m_pVertexProgramTable, Ptr::NULL);
    e.set(this, CLeafGeometry::m_usNumTextures, 0);
    e.set(this, CLeafGeometry::m_pLeafDimensions, Ptr::NULL);
    e.set(this, CLeafGeometry::m_pLeafOrigins, Ptr::NULL);
    e.set(this, CLeafGeometry::m_usNumLods, 0);
    e.set(this, CLeafGeometry::m_pLods, Ptr::NULL);
    this
}

// Typed from 00b276f0
/// `CLeafGeometry` clean-up (the engine map gives it no name; `fastcall`, `this` only): releases
/// the leaf dimensions (`+0x20`) and origins (`+0x24`) with `operator delete`; when the LOD array
/// (`+0x2C`) exists, runs its vector deleting destructor (`00b277b0`, flag 3: destroy the
/// 0x44-byte elements and free the block, so the array's own storage is gone); releases the
/// vertex program table (`+0x18`); then clears the time offsets, texture coordinate, dimension,
/// origin, LOD and vertex program table pointers (`+0xC`, `+0x14`, `+0x20`, `+0x24`, `+0x2C`,
/// `+0x18`; `+0x10`, the leaf vertex table, is not touched).
pub fn tidy(e: &mut Engine, this: Ptr<CLeafGeometry>) {
    let t = this.addr();
    let dimensions = e.mem.u32(t + 0x20);
    e.call(OPERATOR_DELETE, &args![dimensions]);
    let origins = e.mem.u32(t + 0x24);
    e.call(OPERATOR_DELETE, &args![origins]);
    let lods = e.mem.u32(t + 0x2C);
    if lods != 0 {
        typed_call!(FAMILY, 0x00b2_77b0, delete_lods(e, Ptr::new(lods), 3u32));
    }
    let table = e.mem.u32(t + 0x18);
    e.call(OPERATOR_DELETE, &args![table]);
    for offset in [0x0Cu32, 0x14, 0x20, 0x24, 0x2C, 0x18] {
        e.mem.set_u32(t + offset, 0);
    }
}

// Typed from 00b277b0
/// The vector deleting destructor of the 0x44-byte `SLodGeometry` (`thiscall`, one argument,
/// `RET 4`): with bit 1 of `flags` set the array's element count (the word before the block) is
/// handed to the CRT's vector destructor iterator (`00ec5fce`: block, 0x44, count,
/// `00b274d0`) and, with bit 0 also set, the block `this - 4` is freed; the result is
/// `this - 4`. Without bit 1 the destructor `00b274d0` runs on the one object and, with bit 0
/// set, the object is freed; the result is `this`.
pub fn delete_lods(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let t = this.addr();
    if flags & 2 != 0 {
        let count = e.mem.u32(t.wrapping_sub(4));
        typed_call!(
            crt::FAMILY,
            0x00ec_5fce,
            crt::runtime::eh_vector_destructor_iterator(
                e,
                this,
                0x44,
                crt::signed(count),
                LOD_DESTRUCTOR
            )
        );
        if flags & 1 != 0 {
            e.call(OPERATOR_DELETE, &args![t.wrapping_sub(4)]);
        }
        Ptr::new(t.wrapping_sub(4))
    } else {
        typed_call!(FAMILY, 0x00b2_74d0, destroy_lod(e, this.cast()));
        if flags & 1 != 0 {
            e.call(OPERATOR_DELETE, &args![t]);
        }
        this
    }
}

// Typed from 00b27820
/// Marks every LOD of a `CLeafGeometry` as not valid (the engine map gives it no name;
/// `fastcall`, `this` only): with a LOD array (`+0x2C`), clears `m_bValid` (`+0x3C`) of each of
/// the `m_usNumLods` (`+0x28`) elements.
pub fn invalidate(e: &mut Engine, this: Ptr<CLeafGeometry>) {
    if e.get(this, CLeafGeometry::m_pLods).is_null() {
        return;
    }
    let mut index = 0i32;
    while index < i32::from(e.get(this, CLeafGeometry::m_usNumLods)) {
        let lod = (index.wrapping_mul(0x44) as u32)
            .wrapping_add(e.get(this, CLeafGeometry::m_pLods).addr());
        e.mem.set_u8(lod + 0x3C, 0);
        index = index.wrapping_add(1);
    }
}

// Typed from 00b28280
/// Transforms the leaf geometry by a matrix (the engine map gives it no name; `thiscall`, one
/// argument, `RET 4`: a pointer to a matrix whose first float is also the uniform scale): with
/// LODs (`+0x2C`) and leaf dimensions (`+0x20`), every leaf centre of every LOD (`+0x18` of the
/// LOD, three floats each, copied through the x87 stack) is multiplied by the matrix
/// (`00b05000`) and copied back (`memcpy`, 12 bytes); with vertex weighting (byte `+1`) the
/// original centres (`+0x40` of the LOD) likewise. Then each leaf dimension vector (`+0x20`,
/// one per texture) is scaled by the matrix's first float (`00b28440`).
pub fn transform(e: &mut Engine, this: Ptr<CLeafGeometry>, matrix: Ptr) {
    if e.get(this, CLeafGeometry::m_pLods).is_null()
        || e.get(this, CLeafGeometry::m_pLeafDimensions).is_null()
    {
        return;
    }
    let mut lod_index = 0i32;
    while lod_index < i32::from(e.get(this, CLeafGeometry::m_usNumLods)) {
        let lod = (lod_index.wrapping_mul(0x44) as u32)
            .wrapping_add(e.get(this, CLeafGeometry::m_pLods).addr());
        let mut leaf = 0i32;
        while leaf < i32::from(e.mem.u16(lod + 0x0C)) {
            let center =
                (leaf.wrapping_mul(3).wrapping_mul(4) as u32).wrapping_add(e.mem.u32(lod + 0x18));
            transform_leaf_vector(e, center, matrix);
            if e.get(this, CLeafGeometry::m_bVertexWeighting) != 0 {
                let original = (leaf.wrapping_mul(3).wrapping_mul(4) as u32)
                    .wrapping_add(e.mem.u32(lod + 0x40));
                transform_leaf_vector(e, original, matrix);
            }
            leaf = leaf.wrapping_add(1);
        }
        lod_index = lod_index.wrapping_add(1);
    }
    let scale = x87_quiet(e.mem.f32(matrix.addr()));
    let mut texture = 0i32;
    while texture < i32::from(e.get(this, CLeafGeometry::m_usNumTextures)) {
        let dimension = (texture.wrapping_mul(0xC) as u32)
            .wrapping_add(e.get(this, CLeafGeometry::m_pLeafDimensions).addr());
        typed_call!(
            FAMILY,
            0x00b2_8440,
            scale_vector(e, Ptr::new(dimension), x87_quiet(scale))
        );
        texture = texture.wrapping_add(1);
    }
}

/// Multiplies the three floats at `vector` by the matrix at `matrix` the way `00b28280` does
/// (twice through the x87 stack into a local, `00b05000`, the product copied to the local
/// word by word) and copies the local back with `memcpy`.
fn transform_leaf_vector(e: &mut Engine, vector: u32, matrix: Ptr) {
    e.with_stack(0x18, |e, frame| {
        let local = frame.addr();
        let slot = local + 0x0C;
        for axis in [0u32, 4, 8] {
            let value = x87_quiet_bits(x87_quiet_bits(e.mem.u32(vector + axis)));
            e.mem.set_u32(local + axis, value);
        }
        let result = typed_call!(
            FAMILY,
            0x00b0_5000,
            super::speedtreert::transform_point(e, frame, Ptr::new(slot), matrix)
        )
        .addr();
        for axis in [0u32, 4, 8] {
            let word = e.mem.u32(result + axis);
            e.mem.set_u32(local + axis, word);
        }
        typed_call!(
            crt::FAMILY,
            0x00ec_44d0,
            crt::mem::memcpy(e, vector, local, 0xCu32)
        );
    });
}

// Typed from 00b28440
/// Scales the three floats at `this` by `scalar` (`CVec3::operator*=`-like; the engine map gives
/// it no name; `thiscall`, one float argument, `RET 4`): each component is loaded
/// (`FLD`), multiplied by the float operand and stored. Returns `this`.
pub fn scale_vector(e: &mut Engine, this: Ptr, scalar: f32) -> Ptr {
    let t = this.addr();
    for axis in [0u32, 4, 8] {
        let bits = x87_mul_store32(e.mem.u32(t + axis), scalar.to_bits());
        e.mem.set_u32(t + axis, bits);
    }
    this
}

// Typed from 00b28480
/// Takes the leaf data of a tree's leaf engine (the engine map gives it no name; `thiscall`,
/// three arguments, `RET 0xC`: the LOD count, a second value passed on to `00b29380`, and the
/// source object): copies the rocking group count (word at `source + 0x40` to `+8`) and the
/// words at `source + 0x54`, `+0x4C`, `+0x50` to `+0xC`, `+0x10`, `+0x14`; the texture count
/// (`+0x1C`) is the element count of the source's 0x54-byte element vector at `source + 0x10`;
/// it allocates (`operator new`, an overflowing array size becomes `0xFFFFFFFF`) and zeroes two
/// arrays of that many `CVec3` (`+0x20`, `+0x24`), fills them from `source`'s elements (the
/// three words at `element + 0x48` and `element + 0x30`, with the vector's range check), and
/// allocates the vertex program table of `textures * rocking groups * 32` words (`+0x18`); then
/// calls `00b29380` with the LOD count and the second value.
pub fn set_leaf_data(
    e: &mut Engine,
    this: Ptr<CLeafGeometry>,
    lod_count: u16,
    second: u32,
    source: Ptr,
) {
    let t = this.addr();
    let s = source.addr();
    let groups = e.mem.u16(s + 0x40);
    e.set(this, CLeafGeometry::m_usNumRockingGroups, groups);
    let word = e.mem.u32(s + 0x54);
    e.mem.set_u32(t + 0x0C, word);
    let word = e.mem.u32(s + 0x4C);
    e.mem.set_u32(t + 0x10, word);
    let word = e.mem.u32(s + 0x50);
    e.mem.set_u32(t + 0x14, word);
    let elements = s + 0x10;
    let textures = low16(
        (e.mem
            .u32(elements + 0x10)
            .wrapping_sub(e.mem.u32(elements + 0x0C)) as i32
            / 0x54) as u32,
    );
    e.set(this, CLeafGeometry::m_usNumTextures, textures);
    let count = u32::from(e.get(this, CLeafGeometry::m_usNumTextures));
    let dimensions = allocate_zeroed_vectors(e, count);
    e.set(this, CLeafGeometry::m_pLeafDimensions, Ptr::new(dimensions));
    let count = u32::from(e.get(this, CLeafGeometry::m_usNumTextures));
    let origins = allocate_zeroed_vectors(e, count);
    e.set(this, CLeafGeometry::m_pLeafOrigins, Ptr::new(origins));
    let mut index = 0i32;
    while index < i32::from(e.get(this, CLeafGeometry::m_usNumTextures)) {
        let element = vector_at(e, elements, index as u32, 0x54);
        let target = (index.wrapping_mul(0xC) as u32)
            .wrapping_add(e.get(this, CLeafGeometry::m_pLeafDimensions).addr());
        copy_range_words(e, target, element + 0x48, 3);
        let element = vector_at(e, elements, index as u32, 0x54);
        let target = (index.wrapping_mul(0xC) as u32)
            .wrapping_add(e.get(this, CLeafGeometry::m_pLeafOrigins).addr());
        copy_range_words(e, target, element + 0x30, 3);
        index = index.wrapping_add(1);
    }
    let words = u32::from(e.get(this, CLeafGeometry::m_usNumTextures))
        .wrapping_mul(u32::from(e.get(this, CLeafGeometry::m_usNumRockingGroups)))
        << 1
        << 2
        << 2;
    let (bytes, overflow) = words.overflowing_mul(4);
    let size = if overflow { u32::MAX } else { bytes };
    let table = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, size)
    )
    .addr();
    e.set(this, CLeafGeometry::m_pVertexProgramTable, Ptr::new(table));
    typed_call!(FAMILY, 0x00b2_9380, build_lods(e, this, lod_count, second));
}

/// The `new CVec3[count]` of `00b28480`: `operator new` of `count * 12` bytes (`0xFFFFFFFF` when
/// the multiplication overflows) and, when it gave memory, three float zeros per element
/// (written highest first as the exe does); returns the block, or zero.
fn allocate_zeroed_vectors(e: &mut Engine, count: u32) -> u32 {
    let (bytes, overflow) = count.overflowing_mul(0xC);
    let size = if overflow { u32::MAX } else { bytes };
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, size)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    let mut left = count as i32;
    let mut vector = block;
    loop {
        left = left.wrapping_sub(1);
        if left < 0 {
            break;
        }
        e.mem.set_f32(vector + 8, 0.0);
        e.mem.set_f32(vector + 4, 0.0);
        e.mem.set_f32(vector, 0.0);
        vector = vector.wrapping_add(0xC);
    }
    block
}

// Typed from 00b28720
/// Stores the texture coordinates of one leaf into its two blocks of the leaf texture coordinate
/// table (`m_pLeafTexCoords`, `+0x14`; the engine map gives the function no name; `thiscall`, two
/// arguments, `RET 8`: the index and a pointer to eight floats): with a table and a source, the
/// sign is `1.0`, or the float at `[01012054]` when `00b0d7a0` says to flip. The block at
/// `index * 0x40` bytes gets `s0, sign*t0, s1, sign*t1, s2, sign*t2, s3, sign*t3` (the floats at
/// `source + 0, 4, ..., 0x1C`: even ones copied, odd ones multiplied by the sign), the block 32
/// bytes after it the same with the pairs swapped as `s1, sign*t0, s0, sign*t1, s3, sign*t2,
/// s2, sign*t3` (source words 2, 1, 0, 3, 6, 5, 4, 7).
pub fn set_texture_coordinates(e: &mut Engine, this: Ptr<CLeafGeometry>, index: u32, source: Ptr) {
    if e.mem.u32(this.addr() + 0x14) == 0 || source.is_null() {
        return;
    }
    let flipped = (typed_call!(FAMILY, 0x00b0_d7a0, super::geometry_access::texture_flip(e)) != 0);
    let sign = if flipped {
        x87_quiet(e.mem.f32(FLIP_SIGN))
    } else {
        1.0f32
    };
    let sign = x87_quiet(sign);
    let s = source.addr();
    let table = e.mem.u32(this.addr() + 0x14);
    let first = (index << 1 << 3).wrapping_mul(4).wrapping_add(table);
    let layout = [
        (0u32, false),
        (1, true),
        (2, false),
        (3, true),
        (4, false),
        (5, true),
        (6, false),
        (7, true),
    ];
    for (position, (word, multiplied)) in layout.iter().enumerate() {
        let target = first + 4 * small(position);
        if *multiplied {
            let product = x87_mul(x87_load32(sign.to_bits()), x87_m32(e.mem.u32(s + 4 * word)));
            e.mem.set_u32(target, x87_store32(product));
        } else {
            copy_float(e, target, s + 4 * word);
        }
    }
    let second = ((index << 1).wrapping_mul(8).wrapping_add(8))
        .wrapping_mul(4)
        .wrapping_add(table);
    let swapped = [
        (2u32, false),
        (1, true),
        (0, false),
        (3, true),
        (6, false),
        (5, true),
        (4, false),
        (7, true),
    ];
    for (position, (word, multiplied)) in swapped.iter().enumerate() {
        let target = second + 4 * small(position);
        if *multiplied {
            let product = x87_mul(x87_load32(sign.to_bits()), x87_m32(e.mem.u32(s + 4 * word)));
            e.mem.set_u32(target, x87_store32(product));
        } else {
            copy_float(e, target, s + 4 * word);
        }
    }
}

/// The result of one `FMUL float ptr [..]` or `FADD float ptr [..]` style step, `FSTP dword`:
/// the value `a op b` rounded to a float, as its bits.
fn store(value: f64) -> u32 {
    x87_store32(value)
}

// Typed from 00b288f0
/// Builds the leaf corner offsets of one LOD (the engine map gives it no name; `thiscall`, five
/// arguments, `RET 0x14`: the output structure, the LOD index, two words that are not read and a
/// float step): needs the LOD array (`+0x2C`), the index below the LOD count, the leaf vertex
/// table (`+0x10`), the origins (`+0x24`) and dimensions (`+0x20`), and the wind engine (`+4`)
/// and its value at `+0xC`; a LOD whose `m_bValid` (`+0x3C`) is clear is built: when the wind
/// engine's method (`[+4] + 0x10`) is 1 the LOD's centres are first wind-blended (`00b29190`);
/// the scale is 1, or `lod * step + 1` for a LOD above zero; for each of the `2 * textures`
/// corner sets, the origin of the texture `idx / 2` (the first float is `1 - it` for even
/// `idx`) and its dimensions give four corner vectors in the exe's order of float operations
/// (`(1 - o) * scale * d`, `-(o * d) * scale`, as `(0, a, b)`, `(0, -(o0 d0) s, b)`,
/// `(0, -(o0 d0) s, -(o1 d1) s)` and `(0, a, -(o1 d1) s)`); the four are written (`memcpy`, 12
/// bytes each, 16 bytes apart) for each rocking group `0..[+8]` into the LOD's block of the leaf
/// vertex table (`[+0x10] + lod * 4`, block `idx * groups * 64` bytes). The LOD is marked valid and
/// its 15 words copied to the output structure, whose first byte is set to 1 and its third word to
/// the LOD index.
pub fn build_corners(
    e: &mut Engine,
    this: Ptr<CLeafGeometry>,
    out: Ptr,
    lod: u16,
    _unused_3: u32,
    _unused_4: u32,
    step: f32,
) {
    let t = this.addr();
    let lod_index = u32::from(lod);
    if e.get(this, CLeafGeometry::m_pLods).is_null()
        || lod_index >= u32::from(e.get(this, CLeafGeometry::m_usNumLods))
        || e.get(this, CLeafGeometry::m_pLeafVertexes).is_null()
        || e.get(this, CLeafGeometry::m_pLeafOrigins).is_null()
        || e.get(this, CLeafGeometry::m_pLeafDimensions).is_null()
        || e.get(this, CLeafGeometry::m_pWindEngine).is_null()
        || e.mem.u32(t + 0x0C) == 0
    {
        return;
    }
    let lod_struct = lod_index
        .wrapping_mul(0x44)
        .wrapping_add(e.get(this, CLeafGeometry::m_pLods).addr());
    if e.mem.u8(lod_struct + 0x3C) == 0 {
        let wind_engine = e.get(this, CLeafGeometry::m_pWindEngine).addr();
        if e.mem.u32(wind_engine + 0x10) == 1 {
            typed_call!(FAMILY, 0x00b2_9190, blend_wind(e, this, lod));
        }
        let mut scale = 1.0f32.to_bits();
        if lod > 0 {
            // `FILD` of the LOD index, `FMUL float [step]`, `FADD 1.0`.
            let scaled = x87_mul(f64::from(lod), x87_m32(step.to_bits()));
            scale = store(x87_add(scaled, 1.0));
        }
        let groups = u32::from(e.get(this, CLeafGeometry::m_usNumRockingGroups));
        let mut corner_set = 0i32;
        while corner_set < i32::from(e.get(this, CLeafGeometry::m_usNumTextures)) << 1 {
            let texture = (corner_set / 2).wrapping_mul(0xC) as u32;
            let origin_at = e
                .get(this, CLeafGeometry::m_pLeafOrigins)
                .addr()
                .wrapping_add(texture);
            let mut origin = [
                e.mem.u32(origin_at),
                e.mem.u32(origin_at + 4),
                e.mem.u32(origin_at + 8),
            ];
            if corner_set & 1 == 0 {
                // `FLD o0; FLD1; FSUBRP; FSTP; FLD; FSTP`: `1 - o0` through a float local.
                origin[0] = x87_quiet_bits(store(x87_sub(1.0, x87_load32(origin[0]))));
            }
            let dimension_at = e
                .get(this, CLeafGeometry::m_pLeafDimensions)
                .addr()
                .wrapping_add(texture);
            let (d0, d1) = (e.mem.u32(dimension_at), e.mem.u32(dimension_at + 4));
            let one_minus = |bits: u32| x87_sub(1.0, x87_load32(bits));
            // `(1 - o) * scale * d` and `-(o * d) * scale`, one float store each.
            let a = store(x87_mul(
                x87_mul(one_minus(origin[0]), x87_m32(scale)),
                x87_m32(d0),
            ));
            let b = store(x87_mul(
                x87_mul(one_minus(origin[1]), x87_m32(scale)),
                x87_m32(d1),
            ));
            let zero = 0.0f32.to_bits();
            let f = store(x87_mul(
                -x87_mul(x87_load32(origin[0]), x87_m32(d0)),
                x87_m32(scale),
            ));
            let h = store(x87_mul(
                -x87_mul(x87_load32(origin[1]), x87_m32(d1)),
                x87_m32(scale),
            ));
            let copy = |bits: u32| x87_quiet_bits(bits);
            let vectors = [
                [zero, copy(a), copy(b)],
                [zero, copy(f), copy(b)],
                [zero, copy(f), copy(h)],
                [zero, copy(a), copy(h)],
            ];
            let leaf_vertexes = e.get(this, CLeafGeometry::m_pLeafVertexes).addr();
            let mut group = 0i32;
            while group < i32::from(e.get(this, CLeafGeometry::m_usNumRockingGroups)) {
                let block = e
                    .mem
                    .u32(leaf_vertexes.wrapping_add(lod_index.wrapping_mul(4)));
                let base = block
                    .wrapping_add(
                        (groups << 4)
                            .wrapping_mul(corner_set as u32)
                            .wrapping_mul(4),
                    )
                    .wrapping_add(((group as u32) << 4).wrapping_mul(4));
                let mut target = base;
                for vector in &vectors {
                    e.with_stack(0xC, |e, local| {
                        for (axis, word) in vector.iter().enumerate() {
                            e.mem.set_u32(local.addr() + 4 * small(axis), *word);
                        }
                        typed_call!(
                            crt::FAMILY,
                            0x00ec_44d0,
                            crt::mem::memcpy(e, target, local.addr(), 0xCu32)
                        );
                    });
                    target = target.wrapping_add(0x10);
                }
                group = group.wrapping_add(1);
            }
            corner_set = corner_set.wrapping_add(1);
        }
        e.mem.set_u8(lod_struct + 0x3C, 1);
    }
    copy_range_words(e, out.addr(), lod_struct, 15);
    e.mem.set_u8(out.addr(), 1);
    e.mem.set_u32(out.addr() + 8, lod_index);
}

// Typed from 00b28ed0
/// Frees the arrays of every LOD of a `CLeafGeometry` (the engine map gives it no name;
/// `fastcall`, `this` only): with a LOD array (`+0x2C`) and a nonzero LOD count (`+0x28`), for
/// each LOD the pointers at `+0x10`, `+0x14`, `+0x18`, `+0x24`, `+0x28`, `+0x2C`, `+0x30`,
/// `+0x1C`, `+0x20`, `+0x34` and `+0x38` are released with `operator delete` and cleared, in
/// that order (all released first), then the original centre coordinates at `+0x40` are
/// released and cleared.
pub fn free_lod_arrays(e: &mut Engine, this: Ptr<CLeafGeometry>) {
    if e.get(this, CLeafGeometry::m_pLods).is_null() || e.get(this, CLeafGeometry::m_usNumLods) == 0
    {
        return;
    }
    let mut index = 0i32;
    while index < i32::from(e.get(this, CLeafGeometry::m_usNumLods)) {
        let lod = |e: &Engine| {
            (index.wrapping_mul(0x44) as u32)
                .wrapping_add(e.get(this, CLeafGeometry::m_pLods).addr())
        };
        for offset in LOD_ARRAYS {
            let array = e.mem.u32(lod(e) + offset);
            e.call(OPERATOR_DELETE, &args![array]);
        }
        for offset in LOD_ARRAYS {
            let at = lod(e) + offset;
            e.mem.set_u32(at, 0);
        }
        let original = e.mem.u32(lod(e) + 0x40);
        e.call(OPERATOR_DELETE, &args![original]);
        let at = lod(e) + 0x40;
        e.mem.set_u32(at, 0);
        index = index.wrapping_add(1);
    }
}

// Typed from 00b29190
/// Blends the centres of one LOD with the wind matrices (the engine map gives it no name;
/// `thiscall`, one argument, `RET 4`: the LOD index): needs the wind engine (`+4`), the index
/// below the LOD count, vertex weighting (byte `+1`), the LOD array and, in the LOD, the
/// original centres (`+0x40`) and the centres (`+0x18`). For each leaf, with the wind weight `w`
/// (`+0x34`), the original centre `c` (`+0x40`) multiplied by the wind matrix
/// `[011f8d88] + matrix_index * 0x40` (`+0x38` byte; `00b05000`) gives `v`; the centre becomes
/// `c + (v - c) * w` per axis in the exe's float order (`(v - c) * w + c`), written with
/// `memcpy`.
pub fn blend_wind(e: &mut Engine, this: Ptr<CLeafGeometry>, lod: u16) {
    let lod_index = u32::from(lod);
    if e.get(this, CLeafGeometry::m_pWindEngine).is_null()
        || lod_index as i32 >= i32::from(e.get(this, CLeafGeometry::m_usNumLods))
        || e.get(this, CLeafGeometry::m_bVertexWeighting) == 0
        || e.get(this, CLeafGeometry::m_pLods).is_null()
    {
        return;
    }
    let lod_struct = lod_index
        .wrapping_mul(0x44)
        .wrapping_add(e.get(this, CLeafGeometry::m_pLods).addr());
    if lod_struct == 0 || e.mem.u32(lod_struct + 0x40) == 0 || e.mem.u32(lod_struct + 0x18) == 0 {
        return;
    }
    let mut leaf = 0i32;
    while leaf < i32::from(e.mem.u16(lod_struct + 0x0C)) {
        let index = leaf as u32;
        let weight = x87_quiet_bits(
            e.mem
                .u32(e.mem.u32(lod_struct + 0x34).wrapping_add(index * 4)),
        );
        let center = e
            .mem
            .u32(lod_struct + 0x40)
            .wrapping_add(index.wrapping_mul(12));
        let c = [
            x87_quiet_bits(e.mem.u32(center)),
            x87_quiet_bits(e.mem.u32(center + 4)),
            x87_quiet_bits(e.mem.u32(center + 8)),
        ];
        let matrix_index = u32::from(e.mem.u8(e.mem.u32(lod_struct + 0x38).wrapping_add(index)));
        let matrix = (matrix_index << 6).wrapping_add(e.mem.u32(WIND_MATRICES));
        let v = e.with_stack(0x18, |e, frame| {
            let local = frame.addr();
            for (axis, bits) in c.iter().enumerate() {
                e.mem.set_u32(local + 4 * small(axis), *bits);
            }
            let result = typed_call!(
                FAMILY,
                0x00b0_5000,
                super::speedtreert::transform_point(
                    e,
                    frame,
                    Ptr::new(local + 0xC),
                    Ptr::new(matrix)
                )
            )
            .addr();
            [
                e.mem.u32(result),
                e.mem.u32(result + 4),
                e.mem.u32(result + 8),
            ]
        });
        let blend = |v: u32, c: u32| {
            // `(v - c) * w + c` with the float operands taken from memory.
            store(x87_add(
                x87_mul(x87_sub(x87_load32(v), x87_m32(c)), x87_m32(weight)),
                x87_m32(c),
            ))
        };
        let z = blend(v[2], c[2]);
        let y = blend(v[1], c[1]);
        // `FLD w; FLD c0; FSUBR [v0]; FMULP; FADD c0`.
        let x = store(x87_add(
            x87_mul(x87_load32(weight), x87_sub(x87_m32(v[0]), x87_load32(c[0]))),
            x87_m32(c[0]),
        ));
        let result = [x87_quiet_bits(x), x87_quiet_bits(y), x87_quiet_bits(z)];
        e.with_stack(0xC, |e, local| {
            for (axis, bits) in result.iter().enumerate() {
                e.mem.set_u32(local.addr() + 4 * small(axis), *bits);
            }
            let target = e
                .mem
                .u32(lod_struct + 0x18)
                .wrapping_add(index.wrapping_mul(12));
            typed_call!(
                crt::FAMILY,
                0x00ec_44d0,
                crt::mem::memcpy(e, target, local.addr(), 0xCu32)
            );
        });
        leaf = leaf.wrapping_add(1);
    }
}

// Typed from 00b29fd0
/// The constructor of the lighting engine (the engine map gives it no name; the field offsets
/// match the Xbox PDB's `CLightingEngine`; `fastcall`, `this` only): the branch and leaf
/// lighting methods (`+0`, `+0x38`) are 0, the leaf lighting adjustment scalar (`+0x70`) is the
/// float at `[01016248]`, the static lighting style and frond method (`+0x74`, `+0x78`) are 0,
/// and the three 13-float material blocks (`+4`, `+0x3C`, `+0x7C`, `0x34` bytes each) are
/// copied (`memcpy`) from stack arrays: `[01030ff0]` three times, `[0101df44]` three times and
/// seven zeros; then `1.0` three times, `[01016248]` three times and seven zeros twice.
/// Returns `this`.
pub fn construct_lighting(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, 0);
    e.mem.set_u32(t + 0x38, 0);
    copy_float(e, t + 0x70, HALF_FLOAT);
    e.mem.set_u32(t + 0x74, 0);
    e.mem.set_u32(t + 0x78, 0);
    let first = x87_quiet_bits(e.mem.u32(MATERIAL_FIRST));
    let second = x87_quiet_bits(e.mem.u32(MATERIAL_SECOND));
    let half = x87_quiet_bits(e.mem.u32(HALF_FLOAT));
    let one = 1.0f32.to_bits();
    let zero = 0.0f32.to_bits();
    let branch = [
        first, first, first, second, second, second, zero, zero, zero, zero, zero, zero, zero,
    ];
    let other = [
        one, one, one, half, half, half, zero, zero, zero, zero, zero, zero, zero,
    ];
    e.with_stack(0x9C, |e, frame| {
        let f = frame.addr();
        for (i, word) in branch.iter().enumerate() {
            e.mem.set_u32(f + 4 * small(i), *word);
        }
        for (i, word) in other.iter().enumerate() {
            e.mem.set_u32(f + 0x34 + 4 * small(i), *word);
            e.mem.set_u32(f + 0x68 + 4 * small(i), *word);
        }
        typed_call!(
            crt::FAMILY,
            0x00ec_44d0,
            crt::mem::memcpy(e, t + 4, f, 0x34u32)
        );
        typed_call!(
            crt::FAMILY,
            0x00ec_44d0,
            crt::mem::memcpy(e, t + 0x3C, f + 0x34, 0x34u32)
        );
        typed_call!(
            crt::FAMILY,
            0x00ec_44d0,
            crt::mem::memcpy(e, t + 0x7C, f + 0x68, 0x34u32)
        );
    });
    this
}

// Typed from 00b2a180
/// The dot product of two three-float vectors (`CVec3`; the engine map gives it no name;
/// `thiscall`, one argument, `RET 4`; the result in `ST0`): `a.x * b.x + a.y * b.y + a.z * b.z`
/// in the exe's order (each product `FLD` times a float memory operand, the sum left to
/// right), stored to a float local and loaded again.
pub fn dot(e: &mut Engine, this: Ptr, other: Ptr) -> f32 {
    let (a, b) = (this.addr(), other.addr());
    let product = |e: &Engine, axis: u32| {
        x87_mul(
            x87_load32(e.mem.u32(a + axis)),
            x87_m32(e.mem.u32(b + axis)),
        )
    };
    let sum = x87_add(product(e, 0), product(e, 4));
    let sum = x87_add(sum, product(e, 8));
    f32::from_bits(x87_quiet_bits(store(sum)))
}

/// `CVec3::Distance(this, other)` (`00b04d40`, `thiscall`, `RET 4`; the distance in `ST0`) of the
/// vector at `vector` to the vector built from `point`, which is written to `scratch` first (the
/// exe builds the point on its stack just before the call).
fn distance_to(e: &mut Engine, vector: u32, scratch: u32, point: [u32; 3]) -> f64 {
    for (axis, word) in point.iter().enumerate() {
        e.mem.set_u32(scratch + 4 * small(axis), *word);
    }
    x87_load32(
        typed_call!(
            scene::FAMILY,
            0x00b0_4d40,
            scene::speedtree::distance(e, Ptr::new(vector), Ptr::new(scratch))
        )
        .to_bits(),
    )
}

// Typed from 00b27910
/// Accumulates the extents of all leaves (the engine map gives it no name; `thiscall`, one
/// argument, `RET 4`: a pointer to the 12-word extents object that receives the result; the
/// calls `00b3c930`, `00b3caa0` and `00b3c9a0` are the extents' constructor, the expansion by a
/// point and the merge; `00b3caa0` and `00b3c9a0` return the 12-word product in a slot that
/// is copied back). With the leaf dimensions (`+0x20`), origins (`+0x24`) and LODs (`+0x2C`)
/// present: first, a radius per texture (`m_usNumTextures`, `+0x1C`) is pushed to a local
/// `std::vector<float>` (`00449fd0`, `006578e0`): the largest distance (`00b04d40`; each time
/// the float `max` is below it the distance is taken again and stored) from
/// `(dimension.x * origin.x, dimension.y * origin.y, 0)` to `(0, 0, 0)`, `(dimension.x, 0, 0)`,
/// `(dimension.x, dimension.y, 0)` and `(0, dimension.y, 0)`. Then for every leaf of every LOD
/// (the LOD's `+0x0C` leaves, centres at `+0x18`, texture bytes at `+0x10`): an extents is made
/// (`00b3c930`), the radius `r` of texture `byte / 2` is read (with the vector's range check),
/// the six points `centre + (+-r, 0, 0)`, `(0, +-r, 0)`, `(0, 0, +-r)` expand the extents
/// (`00b3caa0`) and the leaf's extents are merged into the output (`00b3c9a0`); the temporaries'
/// trivial destructors (`00aa7830`) run in the exe's order. The radius vector is tidied and its
/// proxy deleted at the end.
/// The exception frame is not translated (ADR-0013).
pub fn expand_extents(e: &mut Engine, this: Ptr<CLeafGeometry>, extents: Ptr) {
    if e.get(this, CLeafGeometry::m_pLeafOrigins).is_null()
        || e.get(this, CLeafGeometry::m_pLeafDimensions).is_null()
        || e.get(this, CLeafGeometry::m_pLods).is_null()
    {
        return;
    }
    e.with_stack(0x18, |e, radii| {
        let radii = radii.addr();
        typed_call!(
            forms::FAMILY,
            0x0044_9fd0,
            forms::word_vector::word_vector_construct(e, radii)
        );
        let mut texture = 0i32;
        while texture < i32::from(e.get(this, CLeafGeometry::m_usNumTextures)) {
            let dimension = (texture.wrapping_mul(0xC) as u32)
                .wrapping_add(e.get(this, CLeafGeometry::m_pLeafDimensions).addr());
            let origin = (texture.wrapping_mul(0xC) as u32)
                .wrapping_add(e.get(this, CLeafGeometry::m_pLeafOrigins).addr());
            let a = x87_store32(x87_mul(
                x87_load32(e.mem.u32(dimension)),
                x87_m32(e.mem.u32(origin)),
            ));
            let b = x87_store32(x87_mul(
                x87_load32(e.mem.u32(dimension + 4)),
                x87_m32(e.mem.u32(origin + 4)),
            ));
            let (dx, dy) = (e.mem.u32(dimension), e.mem.u32(dimension + 4));
            let mut largest = 0.0f32.to_bits();
            e.with_stack(0x18, |e, frame| {
                let vector = frame.addr();
                let scratch = vector + 0xC;
                e.mem.set_u32(vector, x87_quiet_bits(a));
                e.mem.set_u32(vector + 4, x87_quiet_bits(b));
                e.mem.set_u32(vector + 8, 0.0f32.to_bits());
                let zero = 0.0f32.to_bits();
                let candidates = [
                    [zero, zero, zero],
                    [x87_quiet_bits(x87_quiet_bits(dx)), zero, zero],
                    [x87_quiet_bits(dx), x87_quiet_bits(dy), zero],
                    [zero, x87_quiet_bits(dy), zero],
                ];
                for point in candidates {
                    let first = distance_to(e, vector, scratch, point);
                    if x87_load32(largest) < first {
                        // The exe measures the same point again and keeps that result.
                        let again = distance_to(e, vector, scratch, point);
                        largest = x87_store32(again);
                    }
                }
            });
            e.with_stack(4, |e, value| {
                e.mem.set_u32(value.addr(), largest);
                e.call(FLOAT_VECTOR_PUSH, &args![radii, value]);
            });
            texture = texture.wrapping_add(1);
        }
        let mut lod_index = 0i32;
        while lod_index < i32::from(e.get(this, CLeafGeometry::m_usNumLods)) {
            let lod = (lod_index.wrapping_mul(0x44) as u32)
                .wrapping_add(e.get(this, CLeafGeometry::m_pLods).addr());
            let mut leaf = 0u32;
            while leaf < u32::from(e.mem.u16(lod + 0x0C)) {
                e.with_stack(0x30 * 2 + 0xC, |e, frame| {
                    let working = frame.addr();
                    let slot = working + 0x30;
                    let point = slot + 0x30;
                    typed_call!(
                        FAMILY,
                        0x00b3_c930,
                        super::extents::construct_box(e, Ptr::new(working))
                    );
                    let center = e
                        .mem
                        .u32(lod + 0x18)
                        .wrapping_add(leaf.wrapping_mul(3).wrapping_mul(4));
                    let c = [
                        x87_quiet_bits(e.mem.u32(center)),
                        x87_quiet_bits(e.mem.u32(center + 4)),
                        x87_quiet_bits(e.mem.u32(center + 8)),
                    ];
                    let texture_byte =
                        u32::from(e.mem.u8(e.mem.u32(lod + 0x10).wrapping_add(leaf)));
                    let index = (texture_byte as i32 / 2) as u32;
                    let element = vector_at(e, radii, index, 4);
                    let r = x87_quiet_bits(e.mem.u32(element));
                    let plus = |bits: u32| x87_store32(x87_add(x87_load32(r), x87_m32(bits)));
                    let minus = |bits: u32| x87_store32(x87_sub(x87_m32(bits), x87_load32(r)));
                    let points = [
                        [plus(c[0]), c[1], c[2]],
                        [minus(c[0]), c[1], c[2]],
                        [c[0], plus(c[1]), c[2]],
                        [c[0], minus(c[1]), c[2]],
                        [c[0], c[1], plus(c[2])],
                        [c[0], c[1], minus(c[2])],
                    ];
                    for coordinates in points {
                        for (axis, word) in coordinates.iter().enumerate() {
                            e.mem.set_u32(point + 4 * small(axis), *word);
                        }
                        let result = typed_call!(
                            FAMILY,
                            0x00b3_caa0,
                            super::extents::include_point(
                                e,
                                Ptr::new(working),
                                Ptr::new(OneWord::one_word(slot)),
                                Ptr::new(OneWord::one_word(point))
                            )
                        )
                        .addr();
                        copy_words(e, working, result, 12);
                        e.call(TRIVIAL_DESTRUCTOR, &args![slot + 0x18]);
                        e.call(TRIVIAL_DESTRUCTOR, &args![slot]);
                    }
                    let merged = typed_call!(
                        FAMILY,
                        0x00b3_c9a0,
                        super::extents::union_boxes(
                            e,
                            extents.cast(),
                            Ptr::new(OneWord::one_word(slot)),
                            Ptr::new(working)
                        )
                    )
                    .addr();
                    copy_words(e, extents.addr(), merged, 12);
                    e.call(TRIVIAL_DESTRUCTOR, &args![slot + 0x18]);
                    e.call(TRIVIAL_DESTRUCTOR, &args![slot]);
                    e.call(TRIVIAL_DESTRUCTOR, &args![working + 0x18]);
                    e.call(TRIVIAL_DESTRUCTOR, &args![working]);
                });
                leaf = leaf.wrapping_add(1);
            }
            lod_index = lod_index.wrapping_add(1);
        }
        e.call(FLOAT_VECTOR_TIDY, &args![radii]);
        let proxy = e.mem.u32(radii);
        e.call(OPERATOR_DELETE, &args![proxy]);
    });
}

// Typed from 00b29380
/// Builds the LOD arrays from the leaf lists (the engine map gives it no name; `thiscall`, two
/// arguments, `RET 8`: the LOD count and a pointer to that many `std::vector<CBillboardLeaf *>`,
/// 0x18 bytes each): needs the leaves, the leaf vertex table (`+0x10`), the wind engine (`+4`)
/// and the leaf texture coordinate table (`m_pLeafTexCoords`, `+0x14`). Stores the LOD count at
/// `+0x28` and allocates `4 + count * 0x44` bytes (`0xFFFFFFFF` on overflow) for the count and the
/// `SLodGeometry` elements. The CRT's `eh vector constructor iterator` (`00ec782f`) constructs
/// the elements with `00b274a0` (destructor `00b274d0`). Stores their address at `+0x2C`.
/// For each LOD: the leaf count (`+0x0C`) is the vector's element count; the arrays are
/// allocated (`operator new`, 4 bytes per leaf, 12 per vector, an overflowing size `0xFFFFFFFF`)
/// and filled leaf by leaf, each with the vector's range check:
/// `+0x20` the address in the leaf vertex table (`table[lod] + (rocking groups * 16 * texture
/// index + angle index * 16) * 4`); with vertex weighting (byte `+1`) `+0x40` the leaf
/// positions (`leaf + 4`, three floats), `+0x34` `1 - wind weight` and `+0x38` the wind matrix
/// bytes `(wind group mod span) + starting matrix` (the wind engine's `+0x28` and `+0x2C`, as
/// bytes; a zero span faults); then `+0x18` the positions, `+0x10` the texture bytes, `+0x14`
/// `groups * texture + angle` bytes, `+0x1C` `m_pLeafTexCoords + texture * 32`, `+0x24` the colour
/// words and, without manual lighting (byte `+0`), `+0x28` the normals (`leaf + 0x1C`) and `+0x30`,
/// `+0x2C` the tangents (`leaf + 0x28`) and binormals (`leaf + 0x34`).
/// The exception frame is not translated (ADR-0013).
pub fn build_lods(e: &mut Engine, this: Ptr<CLeafGeometry>, lod_count: u16, leaves: u32) {
    let t = this.addr();
    if leaves == 0 || e.mem.u32(t + 0x10) == 0 || e.mem.u32(t + 4) == 0 || e.mem.u32(t + 0x14) == 0
    {
        return;
    }
    e.set(this, CLeafGeometry::m_usNumLods, lod_count);
    let count = u32::from(lod_count);
    // `new SLodGeometry[count]`: the count word and the elements, the size checked for overflow.
    let (bytes, overflow) = count.overflowing_mul(0x44);
    let size = if overflow { u32::MAX } else { bytes };
    let (total, carry) = size.overflowing_add(4);
    let total = if carry { u32::MAX } else { total };
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, total)
    )
    .addr();
    let lods = if block != 0 {
        e.mem.set_u32(block, count);
        e.call(
            EH_VECTOR_CONSTRUCTOR_ITERATOR,
            &args![block + 4, 0x44u32, count, LOD_CONSTRUCTOR, LOD_DESTRUCTOR],
        );
        block + 4
    } else {
        0
    };
    e.set(this, CLeafGeometry::m_pLods, Ptr::new(lods));
    let mut lod_index = 0u16;
    while i32::from(lod_index) < i32::from(lod_count) {
        let lod = u32::from(lod_index)
            .wrapping_mul(0x44)
            .wrapping_add(e.get(this, CLeafGeometry::m_pLods).addr());
        let list = u32::from(lod_index).wrapping_mul(0x18).wrapping_add(leaves);
        let leaf_count =
            low16((e.mem.u32(list + 0x10).wrapping_sub(e.mem.u32(list + 0x0C)) as i32 >> 2) as u32);
        e.mem.set_u16(lod + 0x0C, leaf_count);
        let n = u32::from(e.mem.u16(lod + 0x0C));
        let array = new_array(e, n, 4);
        e.mem.set_u32(lod + 0x20, array);
        // `+0x20`: where each leaf's vertex block lies in the leaf vertex table.
        let mut i = 0i32;
        while i < i32::from(e.mem.u16(lod + 0x0C)) {
            let slot = vector_at(e, list, i as u32, 4);
            let texture = u32::from(e.mem.u8(e.mem.u32(slot) + 0x40));
            let slot = vector_at(e, list, i as u32, 4);
            let groups = u32::from(e.get(this, CLeafGeometry::m_usNumRockingGroups));
            let table = e.mem.u32(
                e.get(this, CLeafGeometry::m_pLeafVertexes)
                    .addr()
                    .wrapping_add(u32::from(lod_index) * 4),
            );
            let block = table.wrapping_add((groups << 4).wrapping_mul(texture).wrapping_mul(4));
            let angle = u32::from(e.mem.u8(e.mem.u32(slot) + 0x10));
            let value = block.wrapping_add((angle << 4).wrapping_mul(4));
            let at = e.mem.u32(lod + 0x20).wrapping_add((i as u32) * 4);
            e.mem.set_u32(at, value);
            i = i.wrapping_add(1);
        }
        if e.get(this, CLeafGeometry::m_bVertexWeighting) != 0 {
            let n = u32::from(e.mem.u16(lod + 0x0C));
            let array = new_array(e, n.wrapping_mul(3), 4);
            e.mem.set_u32(lod + 0x40, array);
            copy_leaf_floats(e, lod, list, 0x40, 0x04);
            let n = u32::from(e.mem.u16(lod + 0x0C));
            let array = new_array(e, n, 4);
            e.mem.set_u32(lod + 0x34, array);
            let mut i = 0i32;
            while i < i32::from(e.mem.u16(lod + 0x0C)) {
                let slot = vector_at(e, list, i as u32, 4);
                let weight = x87_quiet_bits(e.mem.u32(e.mem.u32(slot) + 0x44));
                let value = x87_store32(x87_sub(1.0, x87_load32(weight)));
                let at = e.mem.u32(lod + 0x34).wrapping_add((i as u32) * 4);
                e.mem.set_u32(at, value);
                i = i.wrapping_add(1);
            }
            let n = u32::from(e.mem.u16(lod + 0x0C));
            let array = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, n)
            )
            .addr();
            e.mem.set_u32(lod + 0x38, array);
            let mut i = 0i32;
            while i < i32::from(e.mem.u16(lod + 0x0C)) {
                let slot = vector_at(e, list, i as u32, 4);
                let group = u32::from(e.mem.u8(e.mem.u32(slot) + 0x48));
                let wind_engine = e.mem.u32(t + 4);
                let start = e.mem.u32(wind_engine + 0x28);
                let span = e.mem.u32(wind_engine + 0x2C);
                let divisor = (span & 0xFF) as i32;
                let remainder = (group as i32) % divisor;
                let matrix = low8(start).wrapping_add(low8(remainder as u32));
                let at = e.mem.u32(lod + 0x38).wrapping_add(i as u32);
                e.mem.set_u8(at, matrix);
                i = i.wrapping_add(1);
            }
        }
        let n = u32::from(e.mem.u16(lod + 0x0C));
        let array = new_array(e, n.wrapping_mul(3), 4);
        e.mem.set_u32(lod + 0x18, array);
        copy_leaf_floats(e, lod, list, 0x18, 0x04);
        let n = u32::from(e.mem.u16(lod + 0x0C));
        let array = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, n)
        )
        .addr();
        e.mem.set_u32(lod + 0x10, array);
        let mut i = 0u32;
        while i < u32::from(e.mem.u16(lod + 0x0C)) {
            let slot = vector_at(e, list, i, 4);
            let texture = e.mem.u8(e.mem.u32(slot) + 0x40);
            let at = e.mem.u32(lod + 0x10).wrapping_add(i);
            e.mem.set_u8(at, texture);
            i = i.wrapping_add(1);
        }
        let n = u32::from(e.mem.u16(lod + 0x0C));
        let array = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, n)
        )
        .addr();
        e.mem.set_u32(lod + 0x14, array);
        let mut i = 0u32;
        while i < u32::from(e.mem.u16(lod + 0x0C)) {
            let slot = vector_at(e, list, i, 4);
            let texture = u32::from(e.mem.u8(e.mem.u32(slot) + 0x40));
            let slot = vector_at(e, list, i, 4);
            let groups = u32::from(e.get(this, CLeafGeometry::m_usNumRockingGroups));
            let angle = u32::from(e.mem.u8(e.mem.u32(slot) + 0x10));
            let value = low8(groups.wrapping_mul(texture).wrapping_add(angle));
            let at = e.mem.u32(lod + 0x14).wrapping_add(i);
            e.mem.set_u8(at, value);
            i = i.wrapping_add(1);
        }
        let n = u32::from(e.mem.u16(lod + 0x0C));
        let array = new_array(e, n, 4);
        e.mem.set_u32(lod + 0x1C, array);
        let mut i = 0u32;
        while i < u32::from(e.mem.u16(lod + 0x0C)) {
            let slot = vector_at(e, list, i, 4);
            let texture = u32::from(e.mem.u8(e.mem.u32(slot) + 0x40));
            let value = e
                .mem
                .u32(t + 0x14)
                .wrapping_add((texture << 3).wrapping_mul(4));
            let at = e.mem.u32(lod + 0x1C).wrapping_add(i * 4);
            e.mem.set_u32(at, value);
            i = i.wrapping_add(1);
        }
        let n = u32::from(e.mem.u16(lod + 0x0C));
        let array = new_array(e, n, 4);
        e.mem.set_u32(lod + 0x24, array);
        let mut i = 0u32;
        while i < u32::from(e.mem.u16(lod + 0x0C)) {
            let slot = vector_at(e, list, i, 4);
            let color = e.mem.u32(e.mem.u32(slot) + 0x14);
            let at = e.mem.u32(lod + 0x24).wrapping_add(i * 4);
            e.mem.set_u32(at, color);
            i = i.wrapping_add(1);
        }
        if e.get(this, CLeafGeometry::m_bManualLighting) == 0 {
            let n = u32::from(e.mem.u16(lod + 0x0C));
            let array = new_array(e, n.wrapping_mul(3), 4);
            e.mem.set_u32(lod + 0x28, array);
            copy_leaf_floats(e, lod, list, 0x28, 0x1C);
        }
        if e.get(this, CLeafGeometry::m_bManualLighting) == 0 {
            let n = u32::from(e.mem.u16(lod + 0x0C));
            let array = new_array(e, n.wrapping_mul(3), 4);
            e.mem.set_u32(lod + 0x30, array);
            let n = u32::from(e.mem.u16(lod + 0x0C));
            let array = new_array(e, n.wrapping_mul(3), 4);
            e.mem.set_u32(lod + 0x2C, array);
            let mut i = 0u32;
            while i < u32::from(e.mem.u16(lod + 0x0C)) {
                let slot = vector_at(e, list, i, 4);
                let leaf = e.mem.u32(slot);
                let target = e
                    .mem
                    .u32(lod + 0x30)
                    .wrapping_add(i.wrapping_mul(3).wrapping_mul(4));
                copy_three_floats(e, target, leaf + 0x28);
                let slot = vector_at(e, list, i, 4);
                let leaf = e.mem.u32(slot);
                let target = e
                    .mem
                    .u32(lod + 0x2C)
                    .wrapping_add(i.wrapping_mul(3).wrapping_mul(4));
                copy_three_floats(e, target, leaf + 0x34);
                i = i.wrapping_add(1);
            }
        }
        lod_index = lod_index.wrapping_add(1);
    }
}

/// `new float[count]`-style allocation: `operator new(count * element)`, `0xFFFFFFFF` when the
/// multiplication overflows (the exe tests the carry of `MUL`).
fn new_array(e: &mut Engine, count: u32, element: u32) -> u32 {
    let (bytes, overflow) = count.overflowing_mul(element);
    let size = if overflow { u32::MAX } else { bytes };
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, size)
    )
    .addr()
}

/// Copies three floats from `from` to `to` through the x87 stack (`FLD`/`FSTP`, so a signalling
/// NaN is quieted).
fn copy_three_floats(e: &mut Engine, to: u32, from: u32) {
    for axis in [0u32, 4, 8] {
        copy_float(e, to + axis, from + axis);
    }
}

/// For each leaf `i` of the leaf list at `list` (the exe's range check on the list, then three
/// floats copied from `leaf + offset` to the LOD's array at `lod + array` plus 12 bytes per
/// leaf).
fn copy_leaf_floats(e: &mut Engine, lod: u32, list: u32, array: u32, offset: u32) {
    let mut i = 0i32;
    while i < i32::from(e.mem.u16(lod + 0x0C)) {
        let slot = vector_at(e, list, i as u32, 4);
        let leaf = e.mem.u32(slot);
        let target = e
            .mem
            .u32(lod + array)
            .wrapping_add(i.wrapping_mul(3).wrapping_mul(4) as u32);
        copy_three_floats(e, target, leaf + offset);
        i = i.wrapping_add(1);
    }
}

/// A guide passed by value (14 words). A direct caller keeps the constructed copy in its outgoing
/// argument area. A uniform call recovers that area through the vector proxy; standalone words
/// are materialized in a local image. A caller-constructed object is destroyed where it was built.
#[derive(Clone, Copy)]
pub struct GuideArgument {
    words: [u32; 14],
    area: Option<Ptr>,
}

impl GuideArgument {
    fn from_area(e: &Engine, area: Ptr) -> Self {
        Self {
            words: std::array::from_fn(|i| e.mem.u32(area.addr() + 4 * small(i))),
            area: Some(area),
        }
    }

    fn with_area(self, e: &mut Engine, body: impl FnOnce(&mut Engine, Ptr)) {
        if let Some(area) = self
            .area
            .or_else(|| engine_core::abi::recover_stl_argument_area(e, &self.words))
        {
            body(e, area);
        } else {
            e.with_stack(0x38, |e, area| {
                for (i, word) in (0u32..).zip(self.words) {
                    e.mem.set_u32(area.addr() + 4 * i, word);
                }
                body(e, area);
            });
        }
    }
}

impl engine_core::abi::Arg for GuideArgument {
    const WORDS: usize = 14;

    fn take(words: &[u32], index: &mut usize) -> Self {
        let value = Self {
            words: words[*index..*index + 14]
                .try_into()
                .expect("by-value guide"),
            area: None,
        };
        *index += 14;
        value
    }

    fn put(self, words: &mut Vec<u32>) {
        words.extend_from_slice(&self.words);
    }
}

/// A bounded local array index as a guest word.
#[allow(clippy::cast_possible_truncation)]
fn small(value: usize) -> u32 {
    value as u32
}

/// The low word/byte of a guest integer, as MOVZX after a word/byte store reads it.
#[allow(clippy::cast_possible_truncation)]
fn low16(value: u32) -> u16 {
    value as u16
}
#[allow(clippy::cast_possible_truncation)]
fn low8(value: u32) -> u8 {
    value as u8
}
