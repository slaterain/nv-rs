//! Billboard leaves: construction, copy, tagged parsing, packed colours and static lighting.
//!
//! Arithmetic uses the x87 helpers at the running thread's precision (24 bits on main, 53 on
//! loaders), including the wide exponent, double rounding at float stores and NaN payload choice.

use super::{geometry, tree_file, FAMILY};
use engine_core::abi::OneWord;
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed_call;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_store32, x87_sub,
};
use engine_core::{args, Engine};

const OPERATOR_DELETE: u32 = 0x0040_1030;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const COS: u32 = 0x00ec_9f30;

const BYTE_RANGE: u32 = 0x0101_e568;
const ONE: u32 = 0x0101_2070;
const ZERO: u32 = 0x0101_2060;
const HALF: u32 = 0x0101_1588;
const BILLBOARD_LEAF_VTABLE: u32 = 0x010a_58fc;
const MESSAGE_MALFORMED: u32 = 0x010a_5904;
const MALFORMED_THROW_INFO: u32 = 0x0117_0384;

crate::image! {
    /// `CVec3` (Xbox PDB), three `float`s.
    pub struct CVec3 / CVec3Image: 0xc {
        0x0 x: f32,
        0x4 y: f32,
        0x8 z: f32,
    }

    /// `CBillboardLeaf` (Xbox PDB), 0x4c bytes; a `CIdvCamera` base (vtable,
    /// `m_cPosition`) and the leaf's own fields.
    pub struct CBillboardLeaf / CBillboardLeafImage: 0x4c {
        0x0 vtable: u32,
        0x4 m_cPosition: Inline<CVec3> = CVec3Image,
        0x10 m_ucAngleIndex: u8,
        0x11 padding_11: [u8; 3],
        0x14 m_lColor: u32,
        0x18 m_ucColorScale: u8,
        0x19 padding_19: [u8; 3],
        0x1c m_cNormal: Inline<CVec3> = CVec3Image,
        0x28 m_cTangent: Inline<CVec3> = CVec3Image,
        0x34 m_cBinormal: Inline<CVec3> = CVec3Image,
        0x40 m_ucTextureIndex: u8,
        0x41 padding_41: [u8; 3],
        0x44 m_fWindWeight: f32,
        0x48 m_nWindGroup: i32,
    }

    /// `CTreeFileAccess` (Xbox PDB `m_nIndex`, `m_vMemory`) as the PC code
    /// reads it: the read position and the byte vector's first and end
    /// pointers (the PC vector carries two more words than the Xbox one in
    /// front of them).
    pub struct CTreeFileAccess / CTreeFileAccessImage: 0x18 {
        0x0 m_nIndex: u32,
        0x4 padding_4: [u8; 12],
        0x10 m_vMemoryFirst: Ptr,
        0x14 m_vMemoryLast: Ptr,
    }
}

/// Copies the three words of a `CVec3` the way the code moves them.
fn copy_vec3(e: &mut Engine, from: u32, to: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// `CBillboardLeaf::scalar deleting destructor` (Xbox PDB): the camera
/// destructor body (the leaf adds nothing to destroy), then `operator
/// delete` when bit 0 of `flags` is set. Returns `this`.
// Typed from 00b3f070
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<CBillboardLeaf>,
    flags: u32,
) -> Ptr<CBillboardLeaf> {
    typed_call!(
        FAMILY,
        0x00b3_f0a0,
        super::camera::destroy_camera(e, this.cast())
    );
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

/// `CBillboardLeaf::CBillboardLeaf` (identified from the vtable it stores
/// and the Xbox PDB layout; the engine map has no name): the camera
/// constructor, the leaf vtable and every field cleared, the angle index 0,
/// the colour -1 (opaque white), the wind group 0. Returns `this`.
// Typed from 00b40150
pub fn construct(e: &mut Engine, this: Ptr<CBillboardLeaf>) -> Ptr<CBillboardLeaf> {
    typed_call!(
        FAMILY,
        0x00b3_f030,
        super::camera::construct_camera(e, this.cast())
    );
    e.set(this, CBillboardLeaf::vtable, BILLBOARD_LEAF_VTABLE);
    e.set(this, CBillboardLeaf::m_ucAngleIndex, 0);
    e.set(this, CBillboardLeaf::m_lColor, 0xffff_ffff);
    e.set(this, CBillboardLeaf::m_ucColorScale, 0);
    for field in [
        CBillboardLeaf::m_cNormal,
        CBillboardLeaf::m_cTangent,
        CBillboardLeaf::m_cBinormal,
    ] {
        let vector = this.at(field);
        e.set(vector, CVec3::z, 0.0);
        e.set(vector, CVec3::y, 0.0);
        e.set(vector, CVec3::x, 0.0);
    }
    e.set(this, CBillboardLeaf::m_ucTextureIndex, 0);
    e.set(this, CBillboardLeaf::m_fWindWeight, 0.0);
    e.set(this, CBillboardLeaf::m_nWindGroup, 0);
    this
}

/// `CBillboardLeaf::AdjustStaticLighting` (Xbox PDB): darkens or lightens
/// the leaf's colour by the angle between two directions. Both are
/// `vector - vector_a` (the leaf's position minus `vector_a`, and `vector_b`
/// minus `vector_a`), normalised; the factor is
/// `((cos(angle) + 1) * 0.5) * (1 - weight) + weight`, and the colour
/// (`GetColor`) is multiplied by it and stored again (`SetColor` with the
/// colour-scale flag set).
// Typed from 00b40210
pub fn adjust_static_lighting(
    e: &mut Engine,
    this: Ptr<CBillboardLeaf>,
    vector_a: Ptr,
    vector_b: Ptr,
    weight: f32,
) {
    // The exe's frame (`SUB ESP,0x80` under `EBP`): 0x80 bytes, the two directions at +0x68
    // and +0x74 (`EBP-0x18`, `EBP-0xc`), the colour at +0x54 and its scaled copy at +0x48
    // (`EBP-0x2c`, `EBP-0x38`).
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        let (first, second, color, scaled) =
            (frame + 0x68, frame + 0x74, frame + 0x54, frame + 0x48);
        typed_call!(
            crate::speedtree::FAMILY,
            0x00b1_3040,
            crate::speedtree::branch::difference_of(
                e,
                this.byte_add(4).cast(),
                Ptr::new(first),
                vector_a.cast()
            )
        );
        typed_call!(
            crate::speedtree::FAMILY,
            0x00b1_2790,
            crate::speedtree::branch::normalize(e, Ptr::new(first))
        );
        typed_call!(
            crate::speedtree::FAMILY,
            0x00b1_3040,
            crate::speedtree::branch::difference_of(
                e,
                vector_b.cast(),
                Ptr::new(second),
                vector_a.cast()
            )
        );
        typed_call!(
            crate::speedtree::FAMILY,
            0x00b1_2790,
            crate::speedtree::branch::normalize(e, Ptr::new(second))
        );
        let angle = typed_call!(
            crate::speedtree::FAMILY,
            0x00b1_2720,
            crate::speedtree::branch::angle_between(e, Ptr::new(first), Ptr::new(second))
        );
        let cosine = f32::from_bits(x87_store32(e.call(COS, &args![f64::from(angle)]).f64()));
        let one: f64 = e.global(ONE);
        let half: f64 = e.global(HALF);
        let shaped = x87_store32(x87_mul(x87_add(x87_load32(cosine.to_bits()), one), half));
        let fraction = x87_sub(1.0, x87_load32(weight.to_bits()));
        let factor = f32::from_bits(x87_store32(x87_add(
            x87_mul(x87_load32(shaped), fraction),
            x87_m32(weight.to_bits()),
        )));
        let color_ptr = typed_call!(FAMILY, 0x00b4_0430, get_color(e, this, Ptr::new(color)));
        let scaled_ptr = typed_call!(
            FAMILY,
            0x00b0_cff0,
            geometry::scale_vec3(e, color_ptr, Ptr::new(scaled), x87_quiet(factor))
        );
        typed_call!(FAMILY, 0x00b4_04c0, set_color(e, this, scaled_ptr, 1));
    });
}

/// `CBillboardLeaf::operator=` (identified from the vtable and the Xbox PDB
/// layout; the engine map has no name): unless `other` is `this`, assigns
/// the camera part (`00b3f0c0`) and copies the angle index, colour, colour
/// scale, normal, texture index, wind weight (through the x87, which quiets
/// a signalling NaN), wind group, tangent and binormal. Returns `this`.
// Typed from 00b402d0
pub fn assign(
    e: &mut Engine,
    this: Ptr<CBillboardLeaf>,
    other: Ptr<CBillboardLeaf>,
) -> Ptr<CBillboardLeaf> {
    if other != this {
        typed_call!(
            FAMILY,
            0x00b3_f0c0,
            super::camera::assign_camera_position(e, this.cast(), other.cast())
        );
        let angle = e.get(other, CBillboardLeaf::m_ucAngleIndex);
        e.set(this, CBillboardLeaf::m_ucAngleIndex, angle);
        let color = e.get(other, CBillboardLeaf::m_lColor);
        e.set(this, CBillboardLeaf::m_lColor, color);
        let scale = e.get(other, CBillboardLeaf::m_ucColorScale);
        e.set(this, CBillboardLeaf::m_ucColorScale, scale);
        copy_vec3(e, other.addr() + 0x1c, this.addr() + 0x1c);
        let texture = e.get(other, CBillboardLeaf::m_ucTextureIndex);
        e.set(this, CBillboardLeaf::m_ucTextureIndex, texture);
        let wind_weight = x87_quiet(e.get(other, CBillboardLeaf::m_fWindWeight));
        e.set(this, CBillboardLeaf::m_fWindWeight, wind_weight);
        let wind_group = e.get(other, CBillboardLeaf::m_nWindGroup);
        e.set(this, CBillboardLeaf::m_nWindGroup, wind_group);
        copy_vec3(e, other.addr() + 0x28, this.addr() + 0x28);
        copy_vec3(e, other.addr() + 0x34, this.addr() + 0x34);
    }
    this
}

/// A copy of the leaf at `this` (unnamed in the engine map): `operator new`
/// of 0x4c bytes, the constructor (`00b40150`) when the allocation worked,
/// then `operator=` from `this` into the new object, which is returned. A
/// failed allocation still runs the assignment on the null pointer, as the
/// exe does.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b403a0
pub fn clone_leaf(e: &mut Engine, this: Ptr<CBillboardLeaf>) -> Ptr<CBillboardLeaf> {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .cast::<CBillboardLeaf>();
    let copy = if memory.is_null() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00b4_0150, construct(e, memory))
    };
    typed_call!(FAMILY, 0x00b4_02d0, assign(e, copy, this));
    copy
}

/// `CBillboardLeaf::GetColor` (Xbox PDB): writes the colour's red, green and
/// blue bytes as floats in 0..1 (each divided by 255) to `result` and
/// returns it.
// Typed from 00b40430
pub fn get_color(e: &mut Engine, this: Ptr<CBillboardLeaf>, result: Ptr) -> Ptr {
    let color = e.get(this, CBillboardLeaf::m_lColor);
    let range: f64 = e.global(BYTE_RANGE);
    let red = f32::from_bits(x87_store32(x87_div(f64::from(color & 0xff), range)));
    let green = f32::from_bits(x87_store32(x87_div(
        f64::from((color & 0xff00) >> 8),
        range,
    )));
    let blue = f32::from_bits(x87_store32(x87_div(
        f64::from((color & 0xff_0000) >> 16),
        range,
    )));
    e.mem.set_f32(result.addr(), red);
    e.mem.set_f32(result.addr() + 4, green);
    e.mem.set_f32(result.addr() + 8, blue);
    result
}

/// `CBillboardLeaf::SetColor` (Xbox PDB): stores the colour at `color` (red,
/// green, blue as floats, 0..1) as `0xff` alpha and three bytes. With
/// `scaled` set the colour is first multiplied by the leaf's colour scale
/// over 255; each component is clamped to 0..1 (a NaN stays a NaN) and
/// truncated after the multiplication by 255.
// Typed from 00b404c0
pub fn set_color(e: &mut Engine, this: Ptr<CBillboardLeaf>, color: Ptr, scaled: u8) {
    // The exe's frame (`SUB ESP,0x1c` under `EBP`, one push): 0x20 bytes, the colour copy at
    // +0x14 (`EBP-0xc`).
    e.with_stack(0x20, |e, frame| {
        set_color_in_frame(e, this, color, scaled, frame.addr() + 0x14)
    });
}

/// [`set_color`] with its colour copy at `local`.
fn set_color_in_frame(
    e: &mut Engine,
    this: Ptr<CBillboardLeaf>,
    color: Ptr,
    scaled: u8,
    local: u32,
) {
    copy_vec3(e, color.addr(), local);
    let range: f64 = e.global(BYTE_RANGE);
    if scaled != 0 {
        let scale = e.get(this, CBillboardLeaf::m_ucColorScale);
        let factor = f32::from_bits(x87_store32(x87_div(f64::from(scale), range)));
        typed_call!(
            FAMILY,
            0x00b2_8440,
            super::frond_leaf_geometry::scale_vector(e, Ptr::new(local), x87_quiet(factor))
        );
    }
    let one: f64 = e.global(ONE);
    let zero: f64 = e.global(ZERO);
    for i in 0..3 {
        let slot = local + 4 * i;
        // `FCOMP` then `TEST AH,0x41; JNZ`: only a value above 1 is clamped.
        if e.mem.f32(slot) as f64 > one {
            e.mem.set_f32(slot, 1.0);
        }
        // `FCOMP` then `TEST AH,5; JP`: only a value below 0 is clamped.
        if (e.mem.f32(slot) as f64) < zero {
            e.mem.set_f32(slot, 0.0);
        }
    }
    let red_product = x87_mul(x87_load32(e.mem.u32(local)), range);
    let red = crate::crt::low_word(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, red_product)
    ));
    let green_product = x87_mul(x87_load32(e.mem.u32(local + 4)), range);
    let green = crate::crt::low_word(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, green_product)
    ));
    let blue_product = x87_mul(x87_load32(e.mem.u32(local + 8)), range);
    let blue = crate::crt::low_word(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, blue_product)
    ));
    let packed = red
        .wrapping_add(green << 8)
        .wrapping_add(blue << 16)
        .wrapping_add(0xff00_0000);
    e.set(this, CBillboardLeaf::m_lColor, packed);
}

/// `CBillboardLeaf::Parse` (Xbox PDB, cdecl). Consumes one leaf record and returns its
/// allocated leaf. The exception frame is not translated.
// Typed from 00b405c0
pub fn parse(e: &mut Engine, file: Ptr<CTreeFileAccess>) -> Ptr<CBillboardLeaf> {
    // The exe's frame (`EBP` frame, exception record, `SUB ESP,0x198`, the cookie): 0x1a8
    // bytes. The parsed vectors at +0x180 (tag 0x1b62, `EBP-0x28`) and +0x174 (tag 0x1b67,
    // `EBP-0x34`); the message string at +0x130 (`EBP-0x78`) and the exception at +0x14c
    // (`EBP-0x5c`).
    e.with_stack(0x1a8, |e, frame| parse_in_frame(e, file, frame.addr()))
}

/// [`parse`] in the exe's frame (`frame` is its lowest address).
fn parse_in_frame(e: &mut Engine, file: Ptr<CTreeFileAccess>, frame: u32) -> Ptr<CBillboardLeaf> {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .cast::<CBillboardLeaf>();
    let leaf = if memory.is_null() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00b4_0150, construct(e, memory))
    };
    let mut tag = (typed_call!(
        FAMILY,
        0x00b3_ed80,
        super::file_access::parse_int(e, file.cast())
    ) as u32);
    loop {
        // The compiler's switch: `tag - 0x1b5e` indexes a table of 11
        // entries (`00b407d0`); 0x1b61 and 0x1b66 lead to the throw too.
        match tag.wrapping_sub(0x1b5e) {
            0 => {
                let color = (typed_call!(
                    FAMILY,
                    0x00b3_ede0,
                    super::file_access::parse_int_and_skip(e, file.cast())
                ) as u32);
                e.set(leaf, CBillboardLeaf::m_lColor, color);
            }
            1 => {
                let angle = typed_call!(FAMILY, 0x00b4_0800, read_byte(e, file));
                e.set(leaf, CBillboardLeaf::m_ucAngleIndex, angle);
            }
            2 => {
                let scale = typed_call!(FAMILY, 0x00b4_0800, read_byte(e, file));
                e.set(leaf, CBillboardLeaf::m_ucColorScale, scale);
            }
            4 | 9 => {
                let vector = if tag == 0x1b62 {
                    frame + 0x180
                } else {
                    frame + 0x174
                };
                let parsed = typed_call!(
                    FAMILY,
                    0x00b3_ef80,
                    super::file_access::parse_vector(
                        e,
                        file.cast(),
                        Ptr::new(OneWord::one_word(vector))
                    )
                )
                .addr();
                let target = if tag == 0x1b62 { 0x1c } else { 4 };
                copy_vec3(e, parsed, leaf.addr().wrapping_add(target));
            }
            5 => {
                let texture = typed_call!(FAMILY, 0x00b4_0800, read_byte(e, file));
                e.set(leaf, CBillboardLeaf::m_ucTextureIndex, texture);
            }
            6 => {
                let weight = typed_call!(FAMILY, 0x00b4_0800, read_byte(e, file));
                let range: f64 = e.global(BYTE_RANGE);
                e.set(
                    leaf,
                    CBillboardLeaf::m_fWindWeight,
                    f32::from_bits(x87_store32(x87_div(f64::from(weight), range))),
                );
            }
            7 => {
                let group = typed_call!(
                    FAMILY,
                    0x00b3_ed80,
                    super::file_access::parse_int(e, file.cast())
                );
                e.set(leaf, CBillboardLeaf::m_nWindGroup, group);
            }
            10 => {
                // The float is read and dropped (`FSTP ST0`).
                typed_call!(
                    FAMILY,
                    0x00b3_ed20,
                    super::file_access::parse_float(e, file.cast())
                );
            }
            _ => {
                let (text, exception) = (frame + 0x130, frame + 0x14c);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a4c0,
                    crate::forms::debug_string::construct_from_text(e, text, MESSAGE_MALFORMED)
                );
                typed_call!(
                    FAMILY,
                    0x00b0_9480,
                    tree_file::construct_parse_error(e, Ptr::new(exception), Ptr::new(text), 0)
                );
                e.call(CXX_THROW_EXCEPTION, &args![exception, MALFORMED_THROW_INFO]);
                unreachable!("__CxxThrowException does not return (00ec7894)")
            }
        }
        tag = (typed_call!(
            FAMILY,
            0x00b3_ed80,
            super::file_access::parse_int(e, file.cast())
        ) as u32);
        if tag == 0x1b5d {
            return leaf;
        }
    }
}

/// Reads the next byte of the tree file (unnamed in the engine map): takes
/// the position, advances it, and when the position is not below the
/// vector's size calls the CRT's invalid-parameter handler (the read then
/// goes on, as the exe's does if the handler returns). Returns the byte.
// Typed from 00b40800
pub fn read_byte(e: &mut Engine, this: Ptr<CTreeFileAccess>) -> u8 {
    let index = e.get(this, CTreeFileAccess::m_nIndex);
    e.set(this, CTreeFileAccess::m_nIndex, index.wrapping_add(1));
    let first = e.get(this, CTreeFileAccess::m_vMemoryFirst).addr();
    let last = e.get(this, CTreeFileAccess::m_vMemoryLast).addr();
    if index >= last.wrapping_sub(first) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let first = e.get(this, CTreeFileAccess::m_vMemoryFirst).addr();
    e.mem.u8(first.wrapping_add(index))
}
