//! SpeedTreeRT's geometry records, LOD transitions, billboards and self-shadow coordinates.
//!
//! The x87 helpers round each step at the running thread's precision (24 bits on main, 53 on
//! loaders). Float stores and copies through the x87 stack follow the executable.

use super::branch::{copy_float, ftol, vector_at, INVALID_PARAMETER};
use super::speedtreert::{
    self, fld, pushed_float, speedtree_try, CSpeedTreeRT, ALLOCATE, DEALLOCATE,
    DISCRETE_LEAF_LOD_FLAG, MEMORY_MANAGER,
};
use super::{frond_leaf_geometry, geometry_storage, FAMILY};
use crate::crt;
use crate::scene::{self, speedtree as scene_tree};
use engine_core::abi::OneWord;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_mul_store32, x87_quiet, x87_quiet_bits,
    x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine, Field, Ptr};

const CAMERA_DIRECTION: u32 = 0x011f_8eac;
const ABSOLUTE_VALUE: u32 = 0x00ec_6cde;
const POW: u32 = 0x00ec_9ac0;
const NAME_DELETE_FROND_GEOMETRY: u32 = 0x010a_537c;
const NAME_GET_GEOMETRY: u32 = 0x010a_53a0;
const NAME_GET_LEAF_LOD_SIZE_ADJUSTMENTS: u32 = 0x010a_5450;

/// A `float` memory operand of an x87 arithmetic instruction (`FMUL dword ptr [addr]`).
fn operand(e: &Engine, addr: u32) -> f64 {
    x87_m32(e.mem.u32(addr))
}

// Typed from 00b0a7a0
/// Deletes the frond geometry of a computed tree that has one, has no instance data and is the
/// only user of its shared count: the geometry's destructor
/// (`00b2e9c0`), its block freed (the exe's delete flag is the constant 1) and the tree's
/// pointer (`+0x60`) cleared.
pub fn delete_frond_geometry(e: &mut Engine, this: Ptr<CSpeedTreeRT>) {
    speedtree_try(e, NAME_DELETE_FROND_GEOMETRY, |e| {
        if e.get(this, CSpeedTreeRT::m_bTreeComputed) != 0
            && !e.get(this, CSpeedTreeRT::m_pFrondGeometry).is_null()
            && e.get(this, CSpeedTreeRT::m_pInstanceData).is_null()
            && !e.get(this, CSpeedTreeRT::m_pInstanceRefCount).is_null()
        {
            let count = e.get(this, CSpeedTreeRT::m_pInstanceRefCount);
            if e.mem.u32(count.addr()) == 1 {
                let geometry = e.get(this, CSpeedTreeRT::m_pFrondGeometry);
                if !geometry.is_null() {
                    typed_call!(
                        FAMILY,
                        0x00b2_e9c0,
                        geometry_storage::destruct(e, geometry.cast())
                    );
                    e.call(DEALLOCATE, &args![MEMORY_MANAGER, geometry]);
                }
                e.set(this, CSpeedTreeRT::m_pFrondGeometry, Ptr::NULL);
            }
        }
    });
}

// Typed from 00b0a9a0
/// The number of strips of a detail level of an indexed geometry (`this`; unnamed in the
/// engine map): 0 for a negative level, else the pointer count of the level's entry of the
/// strip vector (`+0x58`, 0x18-byte entries; the checked index), the entry's byte size shifted
/// right by 2.
pub fn strip_count(e: &mut Engine, this: Ptr, level: u16) -> u16 {
    let level = level as i16;
    if i32::from(level) > -1 {
        let strips = this.addr() + 0x58;
        let entry = vector_at(e, strips, i32::from(level) as u32, 0x18);
        let bytes = e
            .mem
            .u32(entry + 0x10)
            .wrapping_sub(e.mem.u32(entry + 0x0C)) as i32;
        crt::low_half(crt::unsigned(bytes >> 2))
    } else {
        0
    }
}

// Typed from 00b0aa20
/// The first strip length of a detail level of an indexed geometry (`this`; unnamed in the
/// engine map): null unless the level is below the geometry's level count (`+0x20`) and its
/// entry of the strip-length vector (`+0x40`, 0x18-byte entries) has elements; then the
/// address of the entry's first element.
pub fn first_strip_length(e: &mut Engine, this: Ptr, level: u16) -> u32 {
    let level = level as i16;
    if i32::from(level) >= 0 && i32::from(level) < i32::from(e.mem.u16(this.addr() + 0x20)) {
        let lengths = this.addr() + 0x40;
        let index = i32::from(level) as u32;
        let entry = vector_at(e, lengths, index, 0x18);
        let count = (e
            .mem
            .u32(entry + 0x10)
            .wrapping_sub(e.mem.u32(entry + 0x0C)) as i32)
            >> 1;
        if count == 0 {
            return 0;
        }
        let entry = vector_at(e, lengths, index, 0x18);
        let count = (e
            .mem
            .u32(entry + 0x10)
            .wrapping_sub(e.mem.u32(entry + 0x0C)) as i32)
            >> 1;
        if count == 0 {
            e.call(INVALID_PARAMETER, &args![]);
        }
        e.mem.u32(entry + 0x0C)
    } else {
        0
    }
}

// Typed from 00b0ab20
/// `CSpeedTreeRT::GetGeometry`: fills the geometry record `out`
/// for what `flags` ask: bit 0 the branches (`00b0b1d0`, with the low word of `branch_lod`),
/// bit 1 the fronds (`00b0b920`), bit 2 the leaves (`00b0bc00`), bit 3 the billboards: with the
/// 360-degree billboard flag (`+0x6C`) set and bit 4 of `flags` clear `00b0c050` (the flags),
/// else `00b0c4f0`.
pub fn get_geometry(
    e: &mut Engine,
    this: Ptr<CSpeedTreeRT>,
    out: u32,
    flags: u32,
    branch_lod: i16,
    frond_lod: i16,
    leaf_lod: i16,
) {
    speedtree_try(e, NAME_GET_GEOMETRY, |e| {
        if flags & 1 != 0 {
            typed_call!(
                FAMILY,
                0x00b0_b1d0,
                get_branch_geometry(e, this, out, branch_lod as u16)
            );
        }
        if flags & 2 != 0 {
            typed_call!(
                FAMILY,
                0x00b0_b920,
                get_frond_geometry(e, this, out, frond_lod as u16)
            );
        }
        if flags & 4 != 0 {
            typed_call!(
                FAMILY,
                0x00b0_bc00,
                get_leaf_geometry(e, this, out, leaf_lod as u16)
            );
        }
        if flags & 8 != 0 {
            if e.get(this, CSpeedTreeRT::m_b360Billboard) != 0 && flags & 0x10 == 0 {
                typed_call!(FAMILY, 0x00b0_c050, get_billboards_360(e, this, out, flags));
            } else {
                typed_call!(FAMILY, 0x00b0_c4f0, get_billboard_geometry(e, this, out));
            }
        }
    });
}

// Typed from 00b0cf90
/// `CVec3::operator+` (the sum `other + this`, unnamed in the engine map): the three sums
/// are formed first, then stored to `result` through the x87 stack. Returns `result`.
pub fn add_vec3(e: &mut Engine, this: Ptr, result: Ptr, other: Ptr) -> Ptr {
    let (a, b) = (this.addr(), other.addr());
    let mut sums = [0u32; 3];
    for (axis, slot) in sums.iter_mut().enumerate() {
        let offset = 4 * crt::small(axis);
        *slot = x87_store32(x87_add(fld(e, b + offset), operand(e, a + offset)));
    }
    for (axis, bits) in sums.into_iter().enumerate() {
        e.mem
            .set_u32(result.addr() + 4 * crt::small(axis), x87_quiet_bits(bits));
    }
    result
}

// Typed from 00b0cff0
/// `CVec3::operator*` by a scalar (`this * scalar`, unnamed in the engine map): the three
/// products are formed first, then stored to `result` through the x87 stack. Returns `result`.
pub fn scale_vec3(e: &mut Engine, this: Ptr, result: Ptr, scalar: f32) -> Ptr {
    let a = this.addr();
    let mut products = [0u32; 3];
    for (axis, slot) in products.iter_mut().enumerate() {
        let offset = 4 * crt::small(axis);
        *slot = x87_mul_store32(scalar.to_bits(), e.mem.u32(a + offset));
    }
    for (axis, bits) in products.into_iter().enumerate() {
        e.mem
            .set_u32(result.addr() + 4 * crt::small(axis), x87_quiet_bits(bits));
    }
    result
}

/// `vector.empty() ? 0 : &vector[0]` for the vector of `1 << shift`-byte elements at `vector`
/// (the element count is the byte size shifted right, arithmetically; the exe tests it for zero,
/// then again through the checked `operator[](0)`).
fn vector_front_or_null(e: &mut Engine, vector: u32, shift: u32) -> u32 {
    let count = |e: &Engine| {
        (e.mem
            .u32(vector + 0x10)
            .wrapping_sub(e.mem.u32(vector + 0x0C)) as i32)
            >> shift
    };
    if count(e) == 0 {
        return 0;
    }
    if count(e) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(vector + 0x0C)
}

// Typed from 00b0b4b0
/// The first colour of an indexed geometry (`this`; unnamed in the engine map): the address of
/// the first element of its vector at `+0x70` (`m_vColors` in the Xbox PDB; 4-byte elements), or
/// null when it is empty.
pub fn first_color(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0x70, 2)
}

// Typed from 00b0b530
/// The first coordinate of an indexed geometry (`this`; unnamed in the engine map): the first
/// element of its vector at `+0x88` (`m_vCoords`), or null when it is empty.
pub fn first_coord(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0x88, 2)
}

// Typed from 00b0b5b0
/// The first normal of an indexed geometry (`this`; unnamed in the engine map): the first
/// element of its vector at `+0xB8` (`m_vNormals`), or null when it is empty.
pub fn first_normal(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0xB8, 2)
}

// Typed from 00b0b630
/// The first binormal of an indexed geometry (`this`; unnamed in the engine map): the first
/// element of its vector at `+0xD0` (`m_vBinormals`), or null when it is empty.
pub fn first_binormal(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0xD0, 2)
}

// Typed from 00b0b6b0
/// The first tangent of an indexed geometry (`this`; unnamed in the engine map): the first
/// element of its vector at `+0xE8` (`m_vTangents`), or null when it is empty.
pub fn first_tangent(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0xE8, 2)
}

// Typed from 00b0b730
/// The first texture coordinate of an indexed geometry (`this`; unnamed in the engine map): the
/// first element of its vector at `+0x100` (`m_vTexCoords0`), or null when it is empty.
pub fn first_tex_coord(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0x100, 2)
}

// Typed from 00b0b7b0
/// The first second-set texture coordinate of an indexed geometry (`this`; unnamed in the
/// engine map): the first element of its vector at `+0x148` (`m_vTexCoords1`), or null when it
/// is empty.
pub fn first_second_tex_coord(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0x148, 2)
}

// Typed from 00b0b830
/// The first wind weight of an indexed geometry (`this`; unnamed in the engine map): the first
/// element of its vector at `+0x160` (`m_vWindWeights`), or null when it is empty.
pub fn first_wind_weight(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0x160, 2)
}

// Typed from 00b0b8b0
/// The first wind matrix index of an indexed geometry (`this`; unnamed in the engine map): the
/// first element of its byte vector at `+0x178` (`m_vWindMatrixIndices`), or null when it is
/// empty.
pub fn first_wind_matrix_index(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0x178, 0)
}

/// The leaf, billboard and level-count value `GetTransitionValues` (`00b0c8d0`) computes its
/// blends from, as the geometry getters call it: `lod` is the level-of-detail float, `count`
/// the number of discrete levels (plus one with the discrete flag at `011f8b78`), `radius`,
/// `factor` and `exponent` the transition settings, `alpha` the tree's target alpha; the
/// outputs are two floats and two level words at the given addresses.
#[allow(clippy::too_many_arguments)]
fn transition_values(
    e: &mut Engine,
    this: Ptr<CSpeedTreeRT>,
    lod: f32,
    count: u16,
    radius: f32,
    outputs: [u32; 4],
) {
    let factor = f32::from_bits(pushed_float(e, this.addr() + 0x28));
    let exponent = f32::from_bits(pushed_float(e, this.addr() + 0x20));
    let alpha = f32::from(e.get(this, CSpeedTreeRT::m_ucTargetAlphaValue));
    typed_call!(
        FAMILY,
        0x00b0_c8d0,
        get_transition_values(
            e,
            lod,
            u32::from(count),
            radius,
            factor,
            exponent,
            alpha,
            outputs[0],
            outputs[1],
            outputs[2],
            outputs[3]
        )
    );
}

/// The shared body of `GetBranchGeometry` and `GetFrondGeometry` (`00b0b1d0`, `00b0b920`):
/// `base` is the geometry record to fill (the frond's sits `0x3C` bytes into the caller's),
/// `geometry` the tree's geometry field and `discrete` the discrete-level function for a
/// level of `-1`. The record gets the vertex count (the coordinate vector's floats over 3), the
/// nine pointers of the geometry's front-of-vector getters, the discrete level, the strip count,
/// strip lengths and first strip of that level, and a blend alpha at `+0x38`: the tree's target
/// alpha, or with the discrete flag the transition value of the top two levels.
fn get_geometry_record(
    e: &mut Engine,
    this: Ptr<CSpeedTreeRT>,
    base: u32,
    geometry: Field<CSpeedTreeRT, Ptr>,
    lod: i16,
    discrete: impl FnOnce(&mut Engine, f32) -> u16,
) {
    let coords = e.get(this, geometry).addr() + 0x88;
    let floats = (e
        .mem
        .u32(coords + 0x10)
        .wrapping_sub(e.mem.u32(coords + 0x0C)) as i32)
        >> 2;
    e.mem
        .set_u16(base + 0x10, crt::low_half(crt::unsigned(floats) / 3));
    let value = typed_call!(FAMILY, 0x00b0_b4b0, first_color(e, e.get(this, geometry)));
    e.mem.set_u32(base + 0x14, value);
    let value = typed_call!(FAMILY, 0x00b0_b530, first_coord(e, e.get(this, geometry)));
    e.mem.set_u32(base + 0x24, value);
    let value = typed_call!(FAMILY, 0x00b0_b5b0, first_normal(e, e.get(this, geometry)));
    e.mem.set_u32(base + 0x18, value);
    let value = typed_call!(
        FAMILY,
        0x00b0_b630,
        first_binormal(e, e.get(this, geometry))
    );
    e.mem.set_u32(base + 0x1C, value);
    let value = typed_call!(FAMILY, 0x00b0_b6b0, first_tangent(e, e.get(this, geometry)));
    e.mem.set_u32(base + 0x20, value);
    let value = typed_call!(
        FAMILY,
        0x00b0_b730,
        first_tex_coord(e, e.get(this, geometry))
    );
    e.mem.set_u32(base + 0x28, value);
    let value = typed_call!(
        FAMILY,
        0x00b0_b7b0,
        first_second_tex_coord(e, e.get(this, geometry))
    );
    e.mem.set_u32(base + 0x2C, value);
    let value = typed_call!(
        FAMILY,
        0x00b0_b830,
        first_wind_weight(e, e.get(this, geometry))
    );
    e.mem.set_u32(base + 0x30, value);
    let value = typed_call!(
        FAMILY,
        0x00b0_b8b0,
        first_wind_matrix_index(e, e.get(this, geometry))
    );
    e.mem.set_u32(base + 0x34, value);
    let level = if lod == -1 {
        let sentinel = f32::from_bits(pushed_float(e, 0x0101_2054));
        let word = discrete(e, sentinel);
        i16::from_ne_bytes(word.to_ne_bytes())
    } else {
        lod
    };
    e.mem.set_i32(base, i32::from(level));
    let geometry_pointer = e.get(this, geometry);
    let strips = typed_call!(
        FAMILY,
        0x00b0_a9a0,
        strip_count(e, geometry_pointer, level as u16)
    );
    e.mem.set_u16(base + 4, strips);
    let geometry_pointer = e.get(this, geometry);
    let lengths = typed_call!(
        FAMILY,
        0x00b0_aa20,
        first_strip_length(e, geometry_pointer, level as u16)
    );
    e.mem.set_u32(base + 8, lengths);
    let geometry_pointer = e.get(this, geometry);
    let first = typed_call!(
        FAMILY,
        0x00b3_0730,
        super::indexedgeometry::first_strip(e, geometry_pointer, level as u16)
    )
    .addr();
    e.mem.set_u32(base + 0xC, first);
    let alpha = e.get(this, CSpeedTreeRT::m_ucTargetAlphaValue);
    if e.global::<u8>(DISCRETE_LEAF_LOD_FLAG) != 0 {
        let count = typed_call!(
            scene::FAMILY,
            0x00b0_8710,
            scene_tree::leaf_lod_levels(e, this.cast())
        )
        .wrapping_add(1);
        e.with_stack(0x10, |e, slots| {
            let (first_value, second_value) = (slots.addr(), slots.addr() + 4);
            let (first_level, second_level) = (slots.addr() + 8, slots.addr() + 10);
            e.mem.set_u32(first_value, pushed_float(e, 0x0101_2054));
            e.mem.set_u32(second_value, pushed_float(e, 0x0101_2054));
            e.mem.set_u16(first_level, 0xFFFF);
            e.mem.set_u16(second_level, 0xFFFF);
            let current = typed_call!(
                scene::FAMILY,
                0x00b0_8440,
                scene_tree::get_lod_level(e, this.cast())
            );
            let radius = f32::from_bits(pushed_float(e, this.addr() + 0x1C));
            transition_values(
                e,
                this,
                current,
                count,
                radius,
                [first_value, second_value, first_level, second_level],
            );
            let transition_level = i32::from(e.mem.i16(first_level));
            if transition_level == i32::from(count) - 2 {
                copy_float(e, base + 0x38, first_value);
            } else if transition_level == i32::from(count) - 1 {
                e.mem.set_u32(base + 0x38, pushed_float(e, 0x0102_3cd8));
                e.mem.set_i32(base, -1);
            } else {
                e.mem.set_u32(base + 0x38, x87_store32(f64::from(alpha)));
            }
        });
    } else {
        e.mem.set_u32(base + 0x38, x87_store32(f64::from(alpha)));
    }
}

// Typed from 00b0b1d0
/// `CSpeedTreeRT::GetBranchGeometry` (Xbox PDB): fills the branch part of the geometry record
/// `out` for the level `lod` (`-1`: the discrete branch level of the current level of detail;
/// see [`get_geometry_record`]); without a branch geometry reports through `SetError`.
pub fn get_branch_geometry(e: &mut Engine, this: Ptr<CSpeedTreeRT>, out: u32, lod: u16) {
    if !e.get(this, CSpeedTreeRT::m_pBranchGeometry).is_null() {
        get_geometry_record(
            e,
            this,
            out,
            CSpeedTreeRT::m_pBranchGeometry,
            lod as i16,
            |e, sentinel| {
                typed_call!(
                    scene::FAMILY,
                    0x00b0_8530,
                    scene_tree::discrete_branch_lod_level(e, this.cast(), sentinel)
                )
            },
        );
    } else {
        typed_call!(FAMILY, 0x00b0_9270, speedtreert::set_error(e, 0x010a_53c0));
    }
}

// Typed from 00b0b920
/// `CSpeedTreeRT::GetFrondGeometry` (Xbox PDB): fills the frond part (`+0x3C` into the record
/// `out`) for the level `lod` (`-1`: the discrete frond level of the current level of detail;
/// see [`get_geometry_record`]); without a frond geometry reports through `SetError`.
pub fn get_frond_geometry(e: &mut Engine, this: Ptr<CSpeedTreeRT>, out: u32, lod: u16) {
    if !e.get(this, CSpeedTreeRT::m_pFrondGeometry).is_null() {
        get_geometry_record(
            e,
            this,
            out + 0x3C,
            CSpeedTreeRT::m_pFrondGeometry,
            lod as i16,
            |e, sentinel| {
                typed_call!(
                    FAMILY,
                    0x00b0_85a0,
                    speedtreert::get_discrete_frond_lod_level(e, this, sentinel)
                )
            },
        );
    } else {
        typed_call!(FAMILY, 0x00b0_9270, speedtreert::set_error(e, 0x010a_5408));
    }
}

const ASIN: u32 = 0x00ec_9610;
const ANGLE_SCALE: u32 = 0x010a_4d90;

/// The two angles of the stored camera direction (`011f8eac`, copied through the x87 stack)
/// the leaf geometry calls take: `atan2(y, x)` and `asin(z)`,
/// each rounded to a float, times the scale double and rounded to a float; the second is
/// negated. Returns the bits of both floats.
fn camera_angles(e: &mut Engine) -> (u32, u32) {
    let scale: f64 = e.global(ANGLE_SCALE);
    let direction: [f32; 3] = std::array::from_fn(|i| {
        f32::from_bits(pushed_float(e, CAMERA_DIRECTION + 4 * crt::small(i)))
    });
    let first = typed_call!(
        crate::crt::FAMILY,
        0x00ec_9760,
        crate::crt::crt_e::atan2(e, f64::from(direction[1]), f64::from(direction[0]))
    );
    let first = x87_quiet(f32::from_bits(x87_store32(first)));
    let azimuth = x87_store32(x87_mul(f64::from(first), scale));
    let second = e.call(ASIN, &args![f64::from(direction[2])]).f64();
    let second = x87_quiet(f32::from_bits(x87_store32(second)));
    let scaled = f32::from_bits(x87_store32(x87_mul(f64::from(second), scale)));
    let elevation = x87_store32(-f64::from(scaled));
    (azimuth, elevation)
}

/// Fills the leaf geometry's record for one level with the tree's camera angles and size factor.
fn call_leaf_geometry(
    e: &mut Engine,
    this: Ptr<CSpeedTreeRT>,
    target: u32,
    level: u16,
    angles: (u32, u32),
) {
    let leaf_geometry = e.get(this, CSpeedTreeRT::m_pLeafGeometry);
    let extra = pushed_float(e, this.addr() + 0x24);
    typed_call!(
        scene::FAMILY,
        0x00b2_8e40,
        scene_tree::leaf_lod_record(
            e,
            leaf_geometry,
            Ptr::new(target),
            level,
            x87_quiet_bits(angles.0),
            x87_quiet_bits(angles.1),
            extra
        )
    );
}

/// `level != -1 && level < count` for a level word and the leaf level count.
fn level_in_range(level: i16, count: u16) -> bool {
    i32::from(level) != -1 && i32::from(level) < i32::from(count)
}

// Typed from 00b0ad00
/// The leaf geometry of the tree for a level-of-detail float (`lod`
/// below zero ends the function after the first part). `GetTransitionValues` picks the two
/// neighbouring leaf levels and their blend alphas; with the discrete flag (`011f8b78`) the
/// record's `+0xFC` alpha is the blend of the top level and `+0xF0` says whether it is not
/// `-1`; `+0x38` is the tree's target alpha or the top levels' blend. Then, by the leaf lod
/// method (`+0x18`): 1 asks the leaf geometry (`00b28e40`) for both levels (records at `+0x78`
/// and `+0xB4`, their alphas at `+0x7C` and `+0xB8`, their valid bytes), 3 for level 0 only,
/// anything else for the discrete level of `00b08610`.
pub fn get_leaf_geometry_at_lod(e: &mut Engine, this: Ptr<CSpeedTreeRT>, out: u32, lod: f32) {
    let levels = typed_call!(
        scene::FAMILY,
        0x00b0_8710,
        scene_tree::leaf_lod_levels(e, this.cast())
    );
    let flag = e.global::<u8>(DISCRETE_LEAF_LOD_FLAG) != 0;
    let total = levels.wrapping_add(u16::from(flag));
    e.with_stack(0x10, |e, slots| {
        let (first_value, second_value) = (slots.addr(), slots.addr() + 4);
        let (first_level, second_level) = (slots.addr() + 8, slots.addr() + 10);
        e.mem.set_u32(first_value, pushed_float(e, 0x0101_2054));
        e.mem.set_u32(second_value, pushed_float(e, 0x0101_2054));
        e.mem.set_u16(first_level, 0xFFFF);
        e.mem.set_u16(second_level, 0xFFFF);
        let radius = f32::from_bits(pushed_float(e, this.addr() + 0x1C));
        transition_values(
            e,
            this,
            f32::from_bits(x87_quiet_bits(lod.to_bits())),
            total,
            radius,
            [first_value, second_value, first_level, second_level],
        );
        let top = i32::from(total) - 1;
        if flag {
            e.mem.set_u32(out + 0xFC, pushed_float(e, 0x0101_2054));
            if i32::from(e.mem.i16(first_level)) == top {
                copy_float(e, out + 0xFC, first_value);
            } else if i32::from(e.mem.i16(second_level)) == top {
                copy_float(e, out + 0xFC, second_value);
            }
            let sentinel: f64 = e.global(0x0101_a6b0);
            let different = fld(e, out + 0xFC) != sentinel;
            e.mem.set_u8(out + 0xF0, u8::from(different));
        } else {
            e.mem.set_u8(out + 0xF0, 0);
        }
        let zero: f64 = e.global(0x0101_2060);
        let below_zero = x87_load32(lod.to_bits()) < zero;
        if below_zero {
            return;
        }
        let alpha = f64::from(e.get(this, CSpeedTreeRT::m_ucTargetAlphaValue));
        if flag {
            if i32::from(e.mem.i16(first_level)) == top - 1 {
                copy_float(e, out + 0x38, first_value);
            } else if i32::from(e.mem.i16(first_level)) == top {
                e.mem.set_u32(out + 0x38, pushed_float(e, 0x0102_3cd8));
            } else {
                e.mem.set_u32(out + 0x38, x87_store32(alpha));
            }
        } else {
            e.mem.set_u32(out + 0x38, x87_store32(alpha));
        }
        let angles = camera_angles(e);
        let method = e.get(this, CSpeedTreeRT::m_eLeafLodMethod);
        let alpha_bits = x87_store32(alpha);
        if method == 1 {
            call_leaf_geometry(e, this, out + 0x78, 0, angles);
            let in_range = level_in_range(e.mem.i16(first_level), levels);
            e.mem.set_u8(out + 0x78, u8::from(in_range));
            if e.mem.u8(out + 0x78) != 0 {
                let level = e.mem.u16(first_level);
                call_leaf_geometry(e, this, out + 0x78, level, angles);
                copy_float(e, out + 0x7C, first_value);
            }
            let in_range = level_in_range(e.mem.i16(second_level), levels);
            e.mem.set_u8(out + 0xB4, u8::from(in_range));
            if e.mem.u8(out + 0xB4) != 0 {
                let level = e.mem.u16(second_level);
                call_leaf_geometry(e, this, out + 0xB4, level, angles);
                copy_float(e, out + 0xB8, second_value);
            }
        } else if method == 3 {
            call_leaf_geometry(e, this, out + 0x78, 0, angles);
            e.mem.set_u8(out + 0x78, 1);
            e.mem.set_u32(out + 0x7C, alpha_bits);
            e.mem.set_u8(out + 0xB4, 0);
        } else {
            let sentinel = f32::from_bits(pushed_float(e, 0x0101_2054));
            let level = typed_call!(
                scene::FAMILY,
                0x00b0_8610,
                scene_tree::discrete_leaf_lod_level(e, this.cast(), sentinel)
            );
            if level
                < typed_call!(
                    scene::FAMILY,
                    0x00b0_8710,
                    scene_tree::leaf_lod_levels(e, this.cast())
                )
            {
                call_leaf_geometry(e, this, out + 0x78, level, angles);
                e.mem.set_u8(out + 0x78, 1);
                e.mem.set_u32(out + 0x7C, alpha_bits);
            }
            e.mem.set_u8(out + 0xB4, 0);
        }
    });
}

// Typed from 00b0bc00
/// The leaf geometry of the tree for a leaf level: asks the leaf
/// geometry (`00b288f0`, the record `out + 0x78`, the camera angles) for every leaf level in
/// turn, then, for a level of 0 or more, `00b28e40` for that level (the record valid, its alpha
/// at `+0x7C` the tree's target alpha, the second record `+0xB4` invalid); for a level of `-1`
/// by the leaf lod method (`+0x18`): 1 the two blended levels `GetTransitionValues` picks
/// (records `+0x78` and `+0xB4`, alphas `+0x7C` and `+0xB8`), 3 level 0 only, anything else
/// the discrete level of `00b08610`.
pub fn get_leaf_geometry(e: &mut Engine, this: Ptr<CSpeedTreeRT>, out: u32, level: u16) {
    let level = level as i16;
    let levels = typed_call!(
        scene::FAMILY,
        0x00b0_8710,
        scene_tree::leaf_lod_levels(e, this.cast())
    );
    let flag = e.global::<u8>(DISCRETE_LEAF_LOD_FLAG) != 0;
    let total = levels.wrapping_add(u16::from(flag));
    let angles = camera_angles(e);
    let mut index = 0u16;
    while index
        < typed_call!(
            scene::FAMILY,
            0x00b0_8710,
            scene_tree::leaf_lod_levels(e, this.cast())
        )
    {
        let leaf_geometry = e.get(this, CSpeedTreeRT::m_pLeafGeometry);
        let extra = pushed_float(e, this.addr() + 0x24);
        typed_call!(
            FAMILY,
            0x00b2_88f0,
            frond_leaf_geometry::build_corners(
                e,
                leaf_geometry.cast(),
                Ptr::new(out + 0x78),
                index,
                x87_quiet_bits(angles.0),
                x87_quiet_bits(angles.1),
                f32::from_bits(extra)
            )
        );
        index = index.wrapping_add(1);
    }
    let alpha = f64::from(e.get(this, CSpeedTreeRT::m_ucTargetAlphaValue));
    if i32::from(level) > -1 {
        call_leaf_geometry(e, this, out + 0x78, level as u16, angles);
        e.mem.set_u8(out + 0x78, 1);
        e.mem.set_u32(out + 0x7C, x87_store32(alpha));
        e.mem.set_u8(out + 0xB4, 0);
        return;
    }
    let method = e.get(this, CSpeedTreeRT::m_eLeafLodMethod);
    if method == 1 {
        e.with_stack(0x10, |e, slots| {
            let (first_value, second_value) = (slots.addr(), slots.addr() + 4);
            let (first_level, second_level) = (slots.addr() + 8, slots.addr() + 10);
            e.mem.set_u32(first_value, pushed_float(e, 0x0101_2054));
            e.mem.set_u32(second_value, pushed_float(e, 0x0101_2054));
            e.mem.set_u16(first_level, 0xFFFF);
            e.mem.set_u16(second_level, 0xFFFF);
            let current = typed_call!(
                scene::FAMILY,
                0x00b0_8440,
                scene_tree::get_lod_level(e, this.cast())
            );
            let radius = f32::from_bits(pushed_float(e, this.addr() + 0x1C));
            transition_values(
                e,
                this,
                current,
                total,
                radius,
                [first_value, second_value, first_level, second_level],
            );
            let in_range = level_in_range(e.mem.i16(first_level), levels);
            e.mem.set_u8(out + 0x78, u8::from(in_range));
            if e.mem.u8(out + 0x78) != 0 {
                let target = e.mem.u16(first_level);
                call_leaf_geometry(e, this, out + 0x78, target, angles);
                copy_float(e, out + 0x7C, first_value);
            }
            let in_range = level_in_range(e.mem.i16(second_level), levels);
            e.mem.set_u8(out + 0xB4, u8::from(in_range));
            if e.mem.u8(out + 0xB4) != 0 {
                let target = e.mem.u16(second_level);
                call_leaf_geometry(e, this, out + 0xB4, target, angles);
                copy_float(e, out + 0xB8, second_value);
            }
        });
    } else if method == 3 {
        call_leaf_geometry(e, this, out + 0x78, 0, angles);
        e.mem.set_u8(out + 0x78, 1);
        e.mem.set_u32(out + 0x7C, x87_store32(alpha));
        e.mem.set_u8(out + 0xB4, 0);
    } else {
        let sentinel = f32::from_bits(pushed_float(e, 0x0101_2054));
        let discrete = typed_call!(
            scene::FAMILY,
            0x00b0_8610,
            scene_tree::discrete_leaf_lod_level(e, this.cast(), sentinel)
        );
        if discrete
            < typed_call!(
                scene::FAMILY,
                0x00b0_8710,
                scene_tree::leaf_lod_levels(e, this.cast())
            )
        {
            call_leaf_geometry(e, this, out + 0x78, discrete, angles);
            e.mem.set_u8(out + 0x78, 1);
            e.mem.set_u32(out + 0x7C, x87_store32(alpha));
        }
        e.mem.set_u8(out + 0xB4, 0);
    }
}

// Typed from 00b0c470
/// The azimuth of the `CVec3` at `vector` in degrees (`cdecl`; unnamed in the engine map):
/// `atan2(y, x)` (`00ec9760`) rounded to a float, times the double at `010a4d90`, rounded to a
/// float.
pub fn azimuth(e: &mut Engine, vector: Ptr) -> f32 {
    let x = f32::from_bits(pushed_float(e, vector.addr()));
    let y = f32::from_bits(pushed_float(e, vector.addr() + 4));
    let angle = typed_call!(
        crate::crt::FAMILY,
        0x00ec_9760,
        crate::crt::crt_e::atan2(e, f64::from(y), f64::from(x))
    );
    let angle = x87_quiet(f32::from_bits(x87_store32(angle)));
    let scale: f64 = e.global(ANGLE_SCALE);
    f32::from_bits(x87_quiet_bits(x87_store32(x87_mul(
        f64::from(angle),
        scale,
    ))))
}

// Typed from 00b0c4f0
/// The billboard part of the geometry record `out`. Without the
/// discrete flag (`011f8b78`) the record's valid bytes (`+0xF0`, `+0x104`, `+0x118`) are cleared.
/// With it, `GetTransitionValues` gives the blend of the top level (`+0xFC`; `+0xF0` says it is
/// not `-1`), `+0xF8` the simple billboard's vertices (`00b0c780` with the tree sizes' `+0x18`
/// and `+0x14` floats) and `+0xF4` the embedded billboard texture coordinates; `+0x118` and
/// `+0x11C` to `+0x124` describe the horizontal billboard when the tree has one (`+0x6D`).
pub fn get_billboard_geometry(e: &mut Engine, this: Ptr<CSpeedTreeRT>, out: u32) {
    if e.global::<u8>(DISCRETE_LEAF_LOD_FLAG) == 0 {
        e.mem.set_u8(out + 0xF0, 0);
        e.mem.set_u8(out + 0x104, 0);
        e.mem.set_u8(out + 0x118, 0);
        return;
    }
    let total = typed_call!(
        scene::FAMILY,
        0x00b0_8710,
        scene_tree::leaf_lod_levels(e, this.cast())
    )
    .wrapping_add(1);
    e.with_stack(0x10, |e, slots| {
        let (first_value, second_value) = (slots.addr(), slots.addr() + 4);
        let (first_level, second_level) = (slots.addr() + 8, slots.addr() + 10);
        e.mem.set_u32(first_value, pushed_float(e, 0x0101_2054));
        e.mem.set_u32(second_value, pushed_float(e, 0x0101_2054));
        e.mem.set_u16(first_level, 0xFFFF);
        e.mem.set_u16(second_level, 0xFFFF);
        let current = typed_call!(
            scene::FAMILY,
            0x00b0_8440,
            scene_tree::get_lod_level(e, this.cast())
        );
        let radius = f32::from_bits(pushed_float(e, this.addr() + 0x1C));
        transition_values(
            e,
            this,
            current,
            total,
            radius,
            [first_value, second_value, first_level, second_level],
        );
        let top = i32::from(total) - 1;
        e.mem.set_u32(out + 0xFC, pushed_float(e, 0x0101_2054));
        if i32::from(e.mem.i16(first_level)) == top {
            copy_float(e, out + 0xFC, first_value);
        } else if i32::from(e.mem.i16(second_level)) == top {
            copy_float(e, out + 0xFC, second_value);
        }
        let sentinel: f64 = e.global(0x0101_a6b0);
        let different = fld(e, out + 0xFC) != sentinel;
        e.mem.set_u8(out + 0xF0, u8::from(different));
        e.mem.set_u16(out + 0x100, 0);
        if e.mem.u8(out + 0xF0) != 0 {
            let sizes = e.get(this, CSpeedTreeRT::m_pTreeSizes).addr();
            let (width, length) = (
                f32::from_bits(pushed_float(e, sizes + 0x14)),
                f32::from_bits(pushed_float(e, sizes + 0x18)),
            );
            let billboard = e.get(this, CSpeedTreeRT::m_pSimpleBillboard);
            let vertices = typed_call!(
                FAMILY,
                0x00b0_c780,
                billboard_vertices(e, billboard, length, width)
            );
            e.mem.set_u32(out + 0xF8, vertices.addr());
            let embedded = e.get(this, CSpeedTreeRT::m_pEmbeddedTexCoords);
            if !embedded.is_null() {
                let coords = e.mem.u32(embedded.addr() + 0xC);
                e.mem.set_u32(out + 0xF4, coords);
            } else {
                e.mem.set_u32(out + 0xF4, 0);
            }
        }
        e.mem.set_u8(out + 0x104, 0);
        e.mem.set_u16(out + 0x114, 0);
        if e.get(this, CSpeedTreeRT::m_bHorizontalBillboard) != 0 {
            e.mem.set_u32(out + 0x120, this.addr() + 0x70);
            let embedded = e.get(this, CSpeedTreeRT::m_pEmbeddedTexCoords);
            if !embedded.is_null() {
                let coords = e.mem.u32(embedded.addr() + 0xC);
                let billboards = e.mem.u32(embedded.addr() + 8);
                let last = billboards
                    .wrapping_mul(8)
                    .wrapping_sub(8)
                    .wrapping_mul(4)
                    .wrapping_add(coords);
                e.mem.set_u32(out + 0x11C, last);
            } else {
                e.mem.set_u32(out + 0x11C, 0);
            }
            copy_float(e, out + 0x124, out + 0xFC);
            let zero: f64 = e.global(0x0101_2060);
            let valid = fld(e, out + 0x124) >= zero;
            e.mem.set_u8(out + 0x118, u8::from(valid));
            copy_float(e, out + 0x124, 0x011a_d124);
        } else {
            e.mem.set_u8(out + 0x118, 0);
        }
        e.mem.set_u16(out + 0x128, 0);
    });
}

// Typed from 00b0c780
/// Fills the vertices of the simple billboard `this` (a `CSimpleBillboard`; unnamed in the
/// engine map) once: unless its valid byte (`+0x30`) is set, each of the four corners (12-byte
/// entries of the unit table at `011f8d08`) is scaled by `(first, first, second)` into the
/// billboard's 12 floats, and the byte is set. Returns `this`.
pub fn billboard_vertices(e: &mut Engine, this: Ptr, first: f32, second: f32) -> Ptr {
    if e.mem.u8(this.addr() + 0x30) == 0 {
        let scales = [first, first, second];
        for (corner, base) in [0x011f_8d08u32, 0x011f_8d14, 0x011f_8d20, 0x011f_8d2c]
            .into_iter()
            .enumerate()
        {
            for (axis, scale) in scales.into_iter().enumerate() {
                let offset = 4 * crt::small(axis);
                let value = x87_mul_store32(scale.to_bits(), e.mem.u32(base + offset));
                e.mem
                    .set_u32(this.addr() + 12 * crt::small(corner) + offset, value);
            }
        }
        e.mem.set_u8(this.addr() + 0x30, 1);
    }
    this
}

// Typed from 00b0c050
/// The 360-degree billboard part of the geometry record `out`: the
/// plain billboard part first (`00b0c4f0`); when that is valid and the tree has 360-degree
/// billboards (`+0x54`), the camera's azimuth (`00b0c470` of the negated direction, wrapped by
/// adding `[0103c348]` when below zero) picks the two neighbouring billboard images
/// (`GetTransitionValues` with the blend `a * (1 - 2h) + h`, `h = [01011588] / count`), the
/// levels are reversed and wrapped, and the record gets their texture coordinates (`+0xF4`,
/// `+0x108` from `+0xC` of the embedded coordinates), blend alphas (`+0xFC`, `+0x110`),
/// levels (`+0x100`, `+0x114`) and valid bytes (`+0x104`); with bit 5 of `flags` only the
/// nearer image is kept.
pub fn get_billboards_360(e: &mut Engine, this: Ptr<CSpeedTreeRT>, out: u32, flags: u32) {
    typed_call!(FAMILY, 0x00b0_c4f0, get_billboard_geometry(e, this, out));
    if e.mem.u8(out + 0xF0) == 0 {
        return;
    }
    let count = e.get(this, CSpeedTreeRT::m_usNum360Billboards);
    if count == 0 {
        return;
    }
    let alpha = f64::from(e.get(this, CSpeedTreeRT::m_ucTargetAlphaValue));
    let numerator = x87_sub(operand(e, out + 0xFC), alpha);
    let denominator = x87_sub(e.global::<f64>(0x0101_e568), alpha);
    let blend = x87_store32(x87_div(numerator, denominator));
    // The camera direction, negated, as a vector (the position copy beside it is unused).
    let negated: [u32; 3] = std::array::from_fn(|i| {
        x87_store32(-x87_load32(
            e.global::<u32>(CAMERA_DIRECTION + 4 * crt::small(i)),
        ))
    });
    let mut azimuth = e.with_stack(0xC, |e, vector| {
        for (axis, bits) in negated.into_iter().enumerate() {
            e.mem
                .set_u32(vector.addr() + 4 * crt::small(axis), x87_quiet_bits(bits));
        }
        typed_call!(FAMILY, 0x00b0_c470, azimuth(e, vector))
    });
    let zero: f64 = e.global(0x0101_2060);
    if f64::from(azimuth) < zero {
        let full_turn: f64 = e.global(0x0103_c348);
        azimuth = f32::from_bits(x87_store32(x87_add(f64::from(azimuth), full_turn)));
    }
    let half: f64 = e.global(0x0101_1588);
    let full_turn: f64 = e.global(0x0103_c348);
    let step = x87_store32(x87_div(half, f64::from(count)));
    let fraction = x87_store32(x87_div(f64::from(azimuth), full_turn));
    let complement = x87_store32(x87_sub(1.0, x87_load32(step)));
    let blended = x87_store32(x87_add(
        x87_mul(
            x87_load32(fraction),
            x87_sub(x87_m32(complement), x87_load32(step)),
        ),
        x87_m32(step),
    ));
    e.with_stack(0x10, |e, slots| {
        let (first_value, second_value) = (slots.addr(), slots.addr() + 4);
        let (first_level, second_level) = (slots.addr() + 8, slots.addr() + 10);
        e.mem.set_u32(first_value, pushed_float(e, 0x0101_2054));
        e.mem.set_u32(second_value, pushed_float(e, 0x0101_2054));
        e.mem.set_u16(first_level, 0xFFFF);
        e.mem.set_u16(second_level, 0xFFFF);
        let radius = f32::from_bits(x87_quiet_bits(step));
        transition_values(
            e,
            this,
            f32::from_bits(blended),
            count,
            radius,
            [first_value, second_value, first_level, second_level],
        );
        // The levels count down from the other end and wrap into 0..count.
        let wrap = |e: &mut Engine, slot: u32| {
            let reversed = count.wrapping_sub(1).wrapping_sub(e.mem.u16(slot));
            e.mem.set_u16(slot, reversed);
            while i32::from(e.mem.i16(slot)) >= i32::from(count) {
                let reduced = e.mem.u16(slot).wrapping_sub(count);
                e.mem.set_u16(slot, reduced);
            }
        };
        wrap(e, first_level);
        wrap(e, second_level);
        let alpha_float = f64::from(e.get(this, CSpeedTreeRT::m_ucTargetAlphaValue));
        let table = |e: &Engine, level: u32| {
            let embedded = e.mem.u32(this.addr() + 0x4C);
            let coords = e.mem.u32(embedded + 0xC);
            coords.wrapping_add((i32::from(e.mem.i16(level)) << 3).wrapping_mul(4) as u32)
        };
        // `blend * (255 - base) + base` for a float base.
        let mix = |e: &Engine, base: f64| {
            x87_store32(x87_add(
                x87_mul(x87_load32(blend), x87_sub(operand(e, 0x0102_3cd8), base)),
                base,
            ))
        };
        if flags & 0x20 != 0 {
            e.mem.set_u8(out + 0xF0, 1);
            let (first_alpha, second_alpha) = (fld(e, first_value), fld(e, second_value));
            let level = if second_alpha > first_alpha {
                first_level
            } else {
                second_level
            };
            let address = table(e, level);
            e.mem.set_u32(out + 0xF4, address);
            let base = x87_load32(x87_store32(alpha_float));
            e.mem.set_u32(out + 0xFC, mix(e, base));
            e.mem.set_u8(out + 0x104, 0);
        } else {
            if e.mem.u32(this.addr() + 0x4C) != 0 {
                let address = table(e, first_level);
                e.mem.set_u32(out + 0xF4, address);
            } else {
                e.mem.set_u32(out + 0xF4, 0);
            }
            let base = fld(e, first_value);
            e.mem.set_u32(out + 0xFC, mix(e, base));
            let level = e.mem.u16(first_level);
            e.mem.set_u16(out + 0x100, level);
            let word = e.mem.u32(out + 0xF8);
            e.mem.set_u32(out + 0x10C, word);
            if e.mem.u32(this.addr() + 0x4C) != 0 {
                let address = table(e, second_level);
                e.mem.set_u32(out + 0x108, address);
            } else {
                e.mem.set_u32(out + 0x108, 0);
            }
            let level = e.mem.u16(second_level);
            e.mem.set_u16(out + 0x114, level);
            e.mem.set_u8(out + 0x104, 1);
            let base = fld(e, second_value);
            e.mem.set_u32(out + 0x110, mix(e, base));
        }
    });
}

// Typed from 00b0c8d0
/// `CSpeedTreeRT::GetTransitionValues` (Xbox PDB), a static function (`cdecl`): from the
/// level-of-detail float `lod` (0 to 1, `1 - lod` counting up through the levels), the number of
/// levels `count`, the transition `radius`, `factor` and `exponent` and the tree's `alpha`
/// it finds the two levels to show and their blend alphas. `h = 1 / count`; `r = (1 - lod) / h`
/// is rounded to the nearest level `k`; `d = (1 - lod) - k * h` is its offset. At either end of
/// the range (`k` of 0 or `count`) or beyond the radius (`|d|` above it) the nearest level
/// alone is shown (`first_level` the level, capped at `count - 1`, `first_value` the alpha,
/// `second_value` 255 and `second_level` `-1`); otherwise two levels blend: `u = 1 - (radius -
/// d) / (radius * [01011590])`, `w = 1 - (u - factor) / (1 - factor)` and `x = u / (1 - factor)`
/// (both capped at 1 from above, a NaN becoming 1) give the levels `k - 1` and `k` the alphas
/// `pow(1 - w, exponent) * (255 - alpha) + alpha` and `pow(1 - x, exponent) * (255 - alpha) +
/// alpha`.
#[allow(clippy::too_many_arguments)]
pub fn get_transition_values(
    e: &mut Engine,
    lod: f32,
    count: u32,
    radius: f32,
    factor: f32,
    exponent: f32,
    alpha: f32,
    first_value: u32,
    second_value: u32,
    first_level: u32,
    second_level: u32,
) {
    let levels = u32::from(crt::low_half(count));
    let lod_value = x87_load32(lod.to_bits());
    let step = x87_store32(x87_div(1.0, f64::from(levels)));
    let ratio = x87_store32(x87_div(x87_sub(1.0, lod_value), x87_load32(step)));
    let mut nearest = ftol(e, x87_load32(ratio));
    let fraction = x87_store32(x87_sub(x87_m32(ratio), f64::from(nearest)));
    let half: f64 = e.global(0x0101_1588);
    if x87_load32(fraction) >= half {
        nearest = nearest.wrapping_add(1);
    }
    let level = crt::low_half(crt::unsigned(nearest));
    let offset = x87_store32(x87_sub(
        x87_sub(1.0, lod_value),
        x87_mul(f64::from(level), x87_m32(step)),
    ));
    if level != 0 && u32::from(level) != levels {
        let distance = e
            .call(ABSOLUTE_VALUE, &args![f64::from(f32::from_bits(offset))])
            .f64();
        let distance = x87_store32(distance);
        // `FCOMPP`: the single-level path is taken when the radius is below the distance.
        let beyond_radius = x87_load32(radius.to_bits()) < x87_load32(distance);
        if !beyond_radius {
            // Two levels blend.
            let numerator = x87_sub(x87_load32(radius.to_bits()), x87_m32(offset));
            let denominator = x87_mul(x87_load32(radius.to_bits()), e.global::<f64>(0x0101_1590));
            let u = x87_store32(x87_sub(1.0, x87_div(numerator, denominator)));
            let one_minus_factor = x87_sub(1.0, x87_load32(factor.to_bits()));
            let w = x87_store32(x87_sub(
                1.0,
                x87_div(
                    x87_sub(x87_load32(u), x87_m32(factor.to_bits())),
                    one_minus_factor,
                ),
            ));
            let w = if x87_load32(w) < 1.0 {
                w
            } else {
                1.0f32.to_bits()
            };
            e.mem.set_u16(first_level, level.wrapping_sub(1));
            let blend_first = blend_alpha(e, w, exponent, alpha);
            e.mem.set_u32(first_value, blend_first);
            let x = x87_store32(x87_div(
                x87_load32(u),
                x87_sub(1.0, x87_load32(factor.to_bits())),
            ));
            let x = if x87_load32(x) < 1.0 {
                x
            } else {
                1.0f32.to_bits()
            };
            e.mem.set_u16(second_level, level);
            let blend_second = blend_alpha(e, x, exponent, alpha);
            e.mem.set_u32(second_value, blend_second);
            return;
        }
    }
    // One level alone.
    e.mem.set_u32(first_value, x87_quiet_bits(alpha.to_bits()));
    let scaled = x87_mul(x87_sub(1.0, lod_value), f64::from(levels as i32));
    let chosen = crt::low_half(crt::unsigned(ftol(e, scaled)));
    let last = crt::low_half(levels.wrapping_sub(1));
    let capped =
        if i16::from_ne_bytes(chosen.to_ne_bytes()) < i16::from_ne_bytes(last.to_ne_bytes()) {
            chosen
        } else {
            last
        };
    e.mem.set_u16(first_level, capped);
    e.mem.set_u32(second_value, pushed_float(e, 0x0102_3cd8));
    e.mem.set_u16(second_level, 0xFFFF);
}

/// `pow(1 - t, exponent) * (255 - alpha) + alpha` as `GetTransitionValues` forms a blend alpha
/// (`t` the float's bits; the power is rounded to a float, `255` is the float at `01023cd8`);
/// returns the float's bits.
fn blend_alpha(e: &mut Engine, t: u32, exponent: f32, alpha: f32) -> u32 {
    let base = x87_store32(x87_sub(1.0, x87_load32(t)));
    let power = e
        .call(
            POW,
            &args![
                f64::from(f32::from_bits(base)),
                x87_load32(exponent.to_bits())
            ],
        )
        .f64();
    let power = x87_store32(power);
    let full = x87_sub(operand(e, 0x0102_3cd8), x87_load32(alpha.to_bits()));
    x87_store32(x87_add(
        x87_mul(x87_load32(power), full),
        x87_m32(alpha.to_bits()),
    ))
}

// Typed from 00b0cb10
/// The leaf lod size factors: made on first use, one float per leaf
/// level (`00b08710`) in a block of `levels * 4` bytes at `+0x2C`. Entry `i` is
/// `i * [this+0x24] + 1` (computed in a `double`, stored as a float). Returns the table.
pub fn get_leaf_lod_size_adjustments(e: &mut Engine, this: Ptr<CSpeedTreeRT>) -> u32 {
    speedtree_try(e, NAME_GET_LEAF_LOD_SIZE_ADJUSTMENTS, |e| {
        if e.get(this, CSpeedTreeRT::m_pLeafLodSizeFactors).is_null() {
            let levels = i32::from(typed_call!(
                scene::FAMILY,
                0x00b0_8710,
                scene_tree::leaf_lod_levels(e, this.cast())
            ));
            let size = (levels as u32) * 4;
            let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
            e.set(this, CSpeedTreeRT::m_pLeafLodSizeFactors, Ptr::new(block));
            let mut index = 0i32;
            while index < levels {
                let factor = x87_add(
                    x87_mul(f64::from(index), operand(e, this.addr() + 0x24)),
                    1.0,
                );
                let table = e.get(this, CSpeedTreeRT::m_pLeafLodSizeFactors).addr();
                e.mem
                    .set_u32(table.wrapping_add((index as u32) << 2), x87_store32(factor));
                index += 1;
            }
        }
    });
    e.get(this, CSpeedTreeRT::m_pLeafLodSizeFactors).addr()
}

// Typed from 00b0cdd0
/// `CSpeedTreeRT::ComputeSelfShadowTexCoords` (Xbox PDB): with branch geometry, frond geometry
/// and a projected shadow, takes the box of the tree sizes (`+0x40`: minimum, then maximum),
/// the radius `Distance(minimum, maximum) * [01011588]` and the centre `(minimum + maximum) *
/// [01016248]`, and lets the projected shadow (`00b3ea10`) compute the shadow texture
/// coordinates for the branch geometry and for the frond geometry from the centre and the
/// radius into the embedded coordinates' `+0x34` floats (null when the tree has none).
pub fn compute_self_shadow_tex_coords(e: &mut Engine, this: Ptr<CSpeedTreeRT>) {
    if e.get(this, CSpeedTreeRT::m_pBranchGeometry).is_null()
        || e.get(this, CSpeedTreeRT::m_pFrondGeometry).is_null()
        || e.get(this, CSpeedTreeRT::m_pProjectedShadow).is_null()
    {
        return;
    }
    // minimum, maximum, the sum and the centre: four vectors of 12 bytes.
    e.with_stack(0x30, |e, frame| {
        let (minimum, maximum) = (frame.addr(), frame.addr() + 0xC);
        let (sum, centre) = (frame.addr() + 0x18, frame.addr() + 0x24);
        let sizes = e.get(this, CSpeedTreeRT::m_pTreeSizes).addr();
        for axis in 0..3u32 {
            copy_float(e, minimum + 4 * axis, sizes + 4 * axis);
            copy_float(e, maximum + 4 * axis, sizes + 0xC + 4 * axis);
        }
        let distance = typed_call!(
            scene::FAMILY,
            0x00b0_4d40,
            scene_tree::distance(e, Ptr::new(minimum), Ptr::new(maximum))
        );
        let half: f64 = e.global(0x0101_1588);
        let radius = x87_store32(x87_mul(f64::from(distance), half));
        let factor = f32::from_bits(pushed_float(e, 0x0101_6248));
        let total = typed_call!(
            FAMILY,
            0x00b0_cf90,
            add_vec3(e, Ptr::new(minimum), Ptr::new(sum), Ptr::new(maximum))
        );
        typed_call!(
            FAMILY,
            0x00b0_cff0,
            scale_vec3(e, total, Ptr::new(centre), factor)
        );
        let has_embedded = !e.get(this, CSpeedTreeRT::m_pEmbeddedTexCoords).is_null();
        for geometry in [
            CSpeedTreeRT::m_pBranchGeometry,
            CSpeedTreeRT::m_pFrondGeometry,
        ] {
            let target = if has_embedded {
                e.get(this, CSpeedTreeRT::m_pEmbeddedTexCoords)
                    .addr()
                    .wrapping_add(0x34)
            } else {
                0
            };
            let shadow = e.get(this, CSpeedTreeRT::m_pProjectedShadow);
            let geometry = e.get(this, geometry);
            let centre_words: [u32; 3] =
                std::array::from_fn(|i| e.mem.u32(centre + 4 * crt::small(i)));
            typed_call!(
                FAMILY,
                0x00b3_ea10,
                super::projectedshadow::compute_tex_coords(
                    e,
                    Ptr::new(OneWord::one_word(shadow)),
                    Ptr::new(OneWord::one_word(geometry)),
                    centre_words[0],
                    centre_words[1],
                    centre_words[2],
                    f32::from_bits(radius),
                    Ptr::new(OneWord::one_word(target))
                )
            );
        }
    });
}
