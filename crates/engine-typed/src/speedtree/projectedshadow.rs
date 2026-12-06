//! Tree-file shadow projection and the second texture coordinates of its geometry.

use super::{
    branch,
    file_access::{self, FileAccess},
    geometry_access, indexedgeometry, FAMILY,
};
use crate::forms::{self, debug_string};
use crate::scene;
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The offset of `m_strSelfShadowMap` (Xbox PDB), the shadow map's name.
const SELF_SHADOW_MAP: u32 = 0x24;

/// Constructs a `CIdvFilename` from the 0x1C bytes of a string passed by value.
const FILENAME_CONSTRUCT: u32 = 0x00b0_9ef0;
/// `std::string::npos`, loaded when assigning the basename.
const STRING_NPOS: u32 = 0x0101_73f0;
/// The format of the unknown-chunk error (`010a558c`), the parse-error exception constructor
/// (`00b09480`: the message string and the errno flag), `_CxxThrowException` and the parse
/// error's throw info (`01170384`).
const UNKNOWN_CHUNK_FORMAT: u32 = 0x010a_558c;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const PARSE_THROW_INFO: u32 = 0x0117_0384;

/// The chunk ids of the projected shadow's tree-file section: the end marker, the three axes and
/// the shadow map name.
const CHUNK_END: i32 = 0x4651;
const CHUNK_RIGHT: i32 = 0x4652;
const CHUNK_UP: i32 = 0x4653;
const CHUNK_OUT: i32 = 0x4654;
const CHUNK_SHADOW_MAP: i32 = 0x4655;

/// Reads a vector chunk (`ParseVector3` into a local) and copies its three floats through the
/// x87 stack to `target`.
fn parse_axis(e: &mut Engine, file: Ptr<FileAccess>, target: u32) {
    e.with_stack(0x0C, |e, local| {
        let parsed = typed_call!(
            FAMILY,
            0x00b3_ef80,
            file_access::parse_vector(e, file, local)
        )
        .addr();
        for axis in [0u32, 4, 8] {
            let bits = x87_quiet_bits(e.mem.u32(parsed + axis));
            e.mem.set_u32(target + axis, bits);
        }
    });
}

/// Throws the error for an unknown chunk id: the message (`IdvFormatString` with the format and
/// the chunk id), the error object (`00b09480`, errno not used) built from it, and
/// `_CxxThrowException` with the parse error's throw info.
fn throw_unknown_chunk(e: &mut Engine, chunk: i32) -> ! {
    e.with_stack(0x1C, |e, text| {
        let formatted = typed_call!(
            FAMILY,
            0x00b1_8860,
            super::frondengine::format_string(
                e,
                Ptr::new(OneWord::one_word(text)),
                Ptr::new(UNKNOWN_CHUNK_FORMAT),
                chunk as u32
            )
        )
        .addr();
        e.with_stack(0x28, |e, error| {
            typed_call!(
                FAMILY,
                0x00b0_9480,
                super::tree_file::construct_parse_error(
                    e,
                    Ptr::new(OneWord::one_word(error)),
                    Ptr::new(OneWord::one_word(formatted)),
                    0u32
                )
            );
            e.call(CXX_THROW_EXCEPTION, &args![error, PARSE_THROW_INFO]);
        });
    });
    unreachable!("_CxxThrowException does not return (00ec7894)")
}

// Typed from 00b3e750
/// `CProjectedShadow::Parse` (Xbox PDB). Reads the projected axes and optional filename, using
/// the filename without its directory.
pub fn parse(e: &mut Engine, this: Ptr, file: Ptr<FileAccess>) {
    let base = this.addr();
    let mut chunk = typed_call!(FAMILY, 0x00b3_ed80, file_access::parse_int(e, file));
    loop {
        match chunk {
            CHUNK_RIGHT => parse_axis(e, file, base),
            CHUNK_UP => parse_axis(e, file, base + 0x0C),
            CHUNK_OUT => parse_axis(e, file, base + 0x18),
            CHUNK_SHADOW_MAP => {
                // The string is built in the argument area of the filename constructor.
                e.with_stack(0x1C, |e, name| {
                    typed_call!(
                        FAMILY,
                        0x00b3_ee40,
                        file_access::parse_string(e, file, name)
                    );
                    e.with_stack(0x1C, |e, filename| {
                        let mut words = vec![filename.addr()];
                        for word in 0..7u32 {
                            words.push(e.mem.u32(name.addr() + 4 * word));
                        }
                        e.call(FILENAME_CONSTRUCT, &words);
                        e.with_stack(0x1C, |e, no_path| {
                            let shortened = typed_call!(
                                FAMILY,
                                0x00b0_9f90,
                                super::tree_file::filename_no_path(
                                    e,
                                    Ptr::new(OneWord::one_word(filename)),
                                    Ptr::new(OneWord::one_word(no_path))
                                )
                            )
                            .addr();
                            let npos = e.global::<u32>(STRING_NPOS);
                            typed_call!(
                                forms::FAMILY,
                                0x0044_a580,
                                debug_string::assign_range(
                                    e,
                                    base + SELF_SHADOW_MAP,
                                    shortened,
                                    0,
                                    npos
                                )
                            );
                            typed_call!(
                                forms::FAMILY,
                                0x0044_a730,
                                debug_string::tidy(e, no_path.addr(), true, 0)
                            );
                        });
                        typed_call!(
                            forms::FAMILY,
                            0x0044_a730,
                            debug_string::tidy(e, filename.addr(), true, 0)
                        );
                    });
                });
            }
            _ => throw_unknown_chunk(e, chunk),
        }
        chunk = typed_call!(FAMILY, 0x00b3_ed80, file_access::parse_int(e, file));
        if chunk == CHUNK_END {
            break;
        }
    }
}

// Typed from 00b3ec40
/// `CProjectedShadow::ClosestPoint` (Xbox PDB; `thiscall`, `this` unused: a result vector, the
/// line's two points and the point): when the two points are equal (all three coordinates
/// ordered-equal: an `FUCOMPP` flag test, so a NaN is unequal) the result is the first point
/// (copied word by word); otherwise the direction `b - a` (`00b13040`) is normalized
/// (`00b12790`), the distance along it of `p - a` is its dot product with the direction
/// (`00b2a180`, stored as a float), and the result is `a + direction * distance` (`00b0cff0`,
/// `00b0cf90`): the closest point on the whole line through the two points. Returns the result
/// vector.
pub fn closest_point(e: &mut Engine, _this: Ptr, out: Ptr, a: Ptr, b: Ptr, p: Ptr) -> Ptr {
    let mut equal = true;
    for axis in [0u32, 4, 8] {
        let first = x87_load32(e.mem.u32(a.addr() + axis));
        let second = x87_load32(e.mem.u32(b.addr() + axis));
        if first != second {
            equal = false;
            break;
        }
    }
    if equal {
        for axis in [0u32, 4, 8] {
            let word = e.mem.u32(a.addr() + axis);
            e.mem.set_u32(out.addr() + axis, word);
        }
        return out;
    }
    e.with_stack(0x24, |e, frame| {
        let (direction, offset, scaled) = (frame, frame.byte_add(0x0C), frame.byte_add(0x18));
        typed_call!(
            FAMILY,
            0x00b1_3040,
            branch::difference_of(e, b, direction, a)
        );
        typed_call!(FAMILY, 0x00b1_2790, branch::normalize(e, direction));
        typed_call!(FAMILY, 0x00b1_3040, branch::difference_of(e, p, offset, a));
        let dot = (typed_call!(
            FAMILY,
            0x00b2_a180,
            super::frond_leaf_geometry::dot(
                e,
                Ptr::new(OneWord::one_word(offset)),
                Ptr::new(OneWord::one_word(direction))
            )
        ) as f64);
        let along = x87_quiet_bits(x87_store32(dot));
        let product = typed_call!(
            FAMILY,
            0x00b0_cff0,
            super::geometry::scale_vec3(
                e,
                Ptr::new(OneWord::one_word(direction)),
                Ptr::new(OneWord::one_word(scaled)),
                f32::from_bits(along)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x00b0_cf90,
            super::geometry::add_vec3(
                e,
                a.cast(),
                out.cast(),
                Ptr::new(OneWord::one_word(product))
            )
        );
    });
    out
}

/// `source * (high - low) + low` as the x87 sequence `FLD [source]; FLD [low]; FSUBR [high];
/// FMULP; FADD [low]` (the memory operands `high` and `low` as floats); `low` was first copied
/// through the x87 stack by the caller. Returns the float's bits.
fn blend(e: &Engine, source: u32, high: u32, low: u32) -> u32 {
    let low_bits = x87_quiet_bits(e.mem.u32(low));
    let scale = x87_load32(e.mem.u32(source));
    let span = x87_sub(x87_m32(e.mem.u32(high)), x87_load32(low_bits));
    x87_store32(x87_add(x87_mul(scale, span), x87_m32(low_bits)))
}

// Typed from 00b3ea10
/// `CProjectedShadow::ComputeTexCoords` (Xbox PDB; `thiscall`: the geometry, the centre (a `CVec3`
/// passed by value, three words), the radius and an optional rectangle of six floats): builds
/// the end points of the right axis and of the up axis around the centre (`centre - axis *
/// radius` and `centre + axis * radius`, through `00b0cff0`, `00b13040` and `00b0cf90`), resets
/// the geometry's vertex counter (`+0x22`) and, for each vertex (`m_vCoords` floats / 3,
/// truncated to 16 bits), finds the closest point of each axis line (`ClosestPoint`), takes its
/// distance (`00b04d40`) from the line's first end point, divides by twice the radius, maps
/// the first through the rectangle (`u = x * (rect[0] - rect[2]) + rect[2]`) and the second
/// (`v = y * (rect[1] - rect[5]) + rect[5]`) when a rectangle is given, and adds the pair as
/// the vertex's second texture coordinates (`AddVertexTexCoord1`, `00b304f0`).
#[allow(clippy::too_many_arguments)]
pub fn compute_tex_coords(
    e: &mut Engine,
    this: Ptr,
    geometry: Ptr,
    centre_x: u32,
    centre_y: u32,
    centre_z: u32,
    radius: f32,
    rectangle: Ptr,
) {
    let radius_bits = x87_quiet_bits(radius.to_bits());
    e.with_stack(0x6C, |e, frame| {
        let at = |offset: u32| frame.addr() + offset;
        // The centre as an argument vector at +0x00; the end points at +0x0C (right, minus),
        // +0x18 (right, plus), +0x24 (up, minus), +0x30 (up, plus); scratch at +0x3C...
        let centre_at = at(0);
        for (offset, word) in [0, 4, 8].into_iter().zip([centre_x, centre_y, centre_z]) {
            e.mem.set_u32(centre_at + offset, word);
        }
        let (right_minus, right_plus) = (at(0x0C), at(0x18));
        let (up_minus, up_plus) = (at(0x24), at(0x30));
        let right = this.addr();
        let up = this.addr() + 0x0C;
        let scaled = typed_call!(
            FAMILY,
            0x00b0_cff0,
            super::geometry::scale_vec3(
                e,
                Ptr::new(right),
                Ptr::new(OneWord::one_word(at(0x3C))),
                f32::from_bits(radius_bits)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x00b1_3040,
            branch::difference_of(
                e,
                Ptr::new(centre_at),
                Ptr::new(right_minus),
                Ptr::new(scaled)
            )
        );
        let scaled = typed_call!(
            FAMILY,
            0x00b0_cff0,
            super::geometry::scale_vec3(
                e,
                Ptr::new(right),
                Ptr::new(OneWord::one_word(at(0x48))),
                f32::from_bits(radius_bits)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x00b0_cf90,
            super::geometry::add_vec3(
                e,
                Ptr::new(OneWord::one_word(centre_at)),
                Ptr::new(OneWord::one_word(right_plus)),
                Ptr::new(OneWord::one_word(scaled))
            )
        );
        let scaled = typed_call!(
            FAMILY,
            0x00b0_cff0,
            super::geometry::scale_vec3(
                e,
                Ptr::new(up),
                Ptr::new(OneWord::one_word(at(0x54))),
                f32::from_bits(radius_bits)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x00b1_3040,
            branch::difference_of(e, Ptr::new(centre_at), Ptr::new(up_minus), Ptr::new(scaled))
        );
        let scaled = typed_call!(
            FAMILY,
            0x00b0_cff0,
            super::geometry::scale_vec3(
                e,
                Ptr::new(up),
                Ptr::new(OneWord::one_word(at(0x60))),
                f32::from_bits(radius_bits)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x00b0_cf90,
            super::geometry::add_vec3(
                e,
                Ptr::new(OneWord::one_word(centre_at)),
                Ptr::new(OneWord::one_word(up_plus)),
                Ptr::new(OneWord::one_word(scaled))
            )
        );
        e.mem.set_u16(geometry.addr() + 0x22, 0);
        let mut vertex: u16 = 0;
        loop {
            let coords = geometry.addr() + 0x88;
            let [low, high, ..] = (branch::vector_len(e, coords, 4) / 3).to_le_bytes();
            let count = u16::from_le_bytes([low, high]);
            if i32::from(vertex) >= i32::from(count) {
                break;
            }
            let pointer = typed_call!(
                FAMILY,
                0x00b3_0f80,
                geometry_access::coordinates(e, geometry, u32::from(vertex))
            );
            // The vertex's coordinates, copied through the x87 stack twice.
            e.with_stack(0x24, |e, work| {
                let (first, second, point) = (work.addr(), work.addr() + 0x0C, work.addr() + 0x18);
                for axis in [0u32, 4, 8] {
                    let bits = x87_quiet_bits(e.mem.u32(pointer + axis));
                    e.mem.set_u32(first + axis, bits);
                }
                for axis in [0u32, 4, 8] {
                    let bits = x87_quiet_bits(e.mem.u32(first + axis));
                    e.mem.set_u32(second + axis, bits);
                }
                for axis in [0u32, 4, 8] {
                    let word = e.mem.u32(second + axis);
                    e.mem.set_u32(point + axis, word);
                }
                e.with_stack(0x20, |e, result| {
                    let (closest_u, closest_v, pair) =
                        (result.addr(), result.addr() + 0x0C, result.addr() + 0x18);
                    typed_call!(
                        FAMILY,
                        0x00b3_ec40,
                        closest_point(
                            e,
                            this,
                            Ptr::new(closest_u),
                            Ptr::new(right_minus),
                            Ptr::new(right_plus),
                            Ptr::new(point),
                        )
                    );
                    let distance = typed_call!(
                        scene::FAMILY,
                        0x00b0_4d40,
                        scene::speedtree::distance(e, Ptr::new(right_minus), Ptr::new(closest_u))
                    );
                    let twice = x87_add(x87_load32(radius_bits), x87_load32(radius_bits));
                    let mut u_bits = x87_store32(x87_div(x87_load32(distance.to_bits()), twice));
                    e.mem.set_u32(pair, u_bits);
                    if !rectangle.is_null() {
                        u_bits = blend(e, pair, rectangle.addr(), rectangle.addr() + 8);
                        e.mem.set_u32(pair, u_bits);
                    }
                    typed_call!(
                        FAMILY,
                        0x00b3_ec40,
                        closest_point(
                            e,
                            this,
                            Ptr::new(closest_v),
                            Ptr::new(up_minus),
                            Ptr::new(up_plus),
                            Ptr::new(point),
                        )
                    );
                    let distance = typed_call!(
                        scene::FAMILY,
                        0x00b0_4d40,
                        scene::speedtree::distance(e, Ptr::new(up_minus), Ptr::new(closest_v))
                    );
                    let twice = x87_add(x87_load32(radius_bits), x87_load32(radius_bits));
                    let mut v_bits = x87_store32(x87_div(x87_load32(distance.to_bits()), twice));
                    e.mem.set_u32(pair + 4, v_bits);
                    if !rectangle.is_null() {
                        v_bits = blend(e, pair + 4, rectangle.addr() + 4, rectangle.addr() + 0x14);
                        e.mem.set_u32(pair + 4, v_bits);
                    }
                    typed_call!(
                        FAMILY,
                        0x00b3_04f0,
                        indexedgeometry::add_tex_coord1(e, geometry, Ptr::new(pair))
                    );
                });
            });
            vertex = vertex.wrapping_add(1);
        }
    });
}
