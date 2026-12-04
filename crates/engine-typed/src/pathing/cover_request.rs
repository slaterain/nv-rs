//! The cover pathing request (`PathingRequestCover`) and the cover location (`PathingCoverLocation`):
//! the request's constructor, `CopyTo`, the destructor and setters (Xbox PDB names), and the cover
//! location's assignment, height set-up, key, owner tests, right-vertex test and save/load.
//!
//! The floats are only stored (`fstps`), so they are set plain; everything else is words.

use super::layout::PathingRequestCover;
use super::{copy_point, FAMILY};
use crate::culling::layout::{NiPoint3, NiPoint3Image};
use crate::image;
use crate::{dispatch, extra_data};
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

image! {
    /// `PathingCoverLocation` (Xbox PDB), 0x54 bytes: a `PathingLocation` (0x28 bytes) and the
    /// cover edge.
    pub struct PathingCoverLocation / PathingCoverLocationImage: 0x54 {
        /// The `PathingLocation` base.
        0x00 head: [u32; 10],
        /// `LeftVertex` (Xbox PDB): an `NiPoint3`.
        0x28 left_vertex: Inline<NiPoint3> = NiPoint3Image,
        /// `RightVertex` (Xbox PDB): an `NiPoint3`.
        0x34 right_vertex: Inline<NiPoint3> = NiPoint3Image,
        /// `EdgeDirection` (Xbox PDB): an `NiPoint3`.
        0x40 edge_direction: Inline<NiPoint3> = NiPoint3Image,
        /// `cCoverHeight` (Xbox PDB).
        0x4c cover_height: u8,
        /// `bStandCover` (Xbox PDB).
        0x4d stand_cover: u8,
        /// `bHigherThanCrouch` (Xbox PDB).
        0x4e higher_than_crouch: u8,
        /// `bLeftEdgeOpen` (Xbox PDB).
        0x4f left_edge_open: u8,
        /// `bRightEdgeOpen` (Xbox PDB).
        0x50 right_edge_open: u8,
        /// `cEdge` (Xbox PDB).
        0x51 edge: u8,
        /// `cState` (Xbox PDB).
        0x52 state: u8,
    }
}

/// `006dad70`: the destructor body (the `PathingRequest` chain).
const DTOR_BODY: u32 = 0x006d_ad70;
/// `00aa1460(block, size)` (cdecl): frees a block through the memory manager.
const DEALLOCATE: u32 = 0x00aa_1460;

/// The `PathingRequestCover` vtable (by its RTTI).
const COVER_VTABLE: u32 = 0x0106_d29c;
/// `PathingRequest::PathingRequest` (Xbox PDB) and `PathingRequest::CopyTo` (Xbox PDB).
const REQUEST_CONSTRUCT: u32 = 0x006e_2420;
const REQUEST_COPY_TO: u32 = 0x006e_2750;
/// The constructor's defaults (`float`s, through the x87 stack): actor radius `0104e0e8`, actor
/// height `0101e704`, crouch height `0101e6ec`, cover distance `010236e0`, height change
/// `0106b158`; and the zero point (`NiPoint3`, `011f426c`).
const DEFAULT_ACTOR_RADIUS: u32 = 0x0104_e0e8;
const DEFAULT_ACTOR_HEIGHT: u32 = 0x0101_e704;
const DEFAULT_CROUCH_HEIGHT: u32 = 0x0101_e6ec;
const DEFAULT_COVER_DISTANCE: u32 = 0x0102_36e0;
const DEFAULT_HEIGHT_CHANGE: u32 = 0x0106_b158;
const ZERO_POINT: u32 = 0x011f_426c;
/// The setters `CopyTo` calls on the other request outside this unit: the threat (`006dad40`, a
/// point), the crouch height (`005076c0`, a float) and the result count (`004030d0`).
const SET_THREAT: u32 = 0x006d_ad40;
const SET_CROUCH_HEIGHT: u32 = 0x0050_76c0;
const SET_MAX_RESULTS: u32 = 0x0040_30d0;
/// `PathingLocation::SaveGame` / `LoadGame` (engine map), `RET 4`.
const LOCATION_SAVE_GAME: u32 = 0x006d_ef40;
const LOCATION_LOAD_GAME: u32 = 0x006d_f010;
/// `00633c90`: the `NiPointer` from a pointer.
const NI_POINTER_FROM: u32 = 0x0063_3c90;
/// `BGSSaveGameBuffer` raw save (`00865e50`: data, size, 0) and `BGSLoadGameBuffer` raw load
/// (`00864980`: data, size).
const SAVE_DATA: u32 = 0x0086_5e50;
const LOAD_DATA: u32 = 0x0086_4980;

/// `FLD float [address]; FSTP float [..]`: the bits (a signalling NaN goes quiet).
fn float_copy(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(address))
}

// Typed from 006e41e0
/// `PathingRequestCover` scalar deleting destructor (Xbox PDB): runs the destructor body
/// (`006dad70`) and frees the 0xec bytes only when `flags & 1` is set. Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this, 0xecu32]);
    }
    this
}

// Typed from 006e4320
/// Sets `fMaxCoverDistance` (+0xBC).
pub fn set_max_cover_distance(e: &mut Engine, this: Ptr<PathingRequestCover>, value: f32) {
    e.set(this, PathingRequestCover::fMaxCoverDistance, value);
}

// Typed from 006e4340
/// Sets `fMaxHeightChange` (+0xC4).
pub fn set_max_height_change(e: &mut Engine, this: Ptr<PathingRequestCover>, value: f32) {
    e.set(this, PathingRequestCover::fMaxHeightChange, value);
}

// Typed from 006e4360
/// Sets `bFindBothSides` (+0xCD).
pub fn set_find_both_sides(e: &mut Engine, this: Ptr<PathingRequestCover>, value: u8) {
    e.set(this, PathingRequestCover::bFindBothSides, value);
}

// Typed from 006e4380
/// Sets `bFindBehindTarget` (+0xCE).
pub fn set_find_behind_target(e: &mut Engine, this: Ptr<PathingRequestCover>, value: u8) {
    e.set(this, PathingRequestCover::bFindBehindTarget, value);
}

// Typed from 006e43a0
/// Sets `bSortFarthestFirst` (+0xCF).
pub fn set_sort_farthest_first(e: &mut Engine, this: Ptr<PathingRequestCover>, value: u8) {
    e.set(this, PathingRequestCover::bSortFarthestFirst, value);
}

// Typed from 006e43c0
/// Sets `bSortDistanceFromTarget` (+0xD0).
pub fn set_sort_distance_from_target(e: &mut Engine, this: Ptr<PathingRequestCover>, value: u8) {
    e.set(this, PathingRequestCover::bSortDistanceFromTarget, value);
}

// Typed from 006e43e0
/// Sets `bHideCover` (+0xD1).
pub fn set_hide_cover(e: &mut Engine, this: Ptr<PathingRequestCover>, value: u8) {
    e.set(this, PathingRequestCover::bHideCover, value);
}

// Typed from 006e4400
/// Sets `DistanceProjectionVector` (+0xD4) from the three words at `vector`.
pub fn set_projection_vector(e: &mut Engine, this: Ptr<PathingRequestCover>, vector: u32) {
    copy_point(
        e,
        Ptr::<NiPoint3>::new(vector),
        this.at(PathingRequestCover::distance_projection_vector),
    );
}

// Typed from 006e4080
/// `PathingRequestCover::PathingRequestCover` (Xbox PDB): the `PathingRequest` base, the vtable, the
/// three points, then the defaults: actor radius and height, crouch height, cover distance and
/// height change from the constants, 50 results, `bCanCrouch` set and the other flags clear, the
/// projection vector and the actor location zero. Returns `this`.
pub fn cover_request_new(
    e: &mut Engine,
    this: Ptr<PathingRequestCover>,
) -> Ptr<PathingRequestCover> {
    let base = this.addr();
    e.call(REQUEST_CONSTRUCT, &args![this]);
    e.mem.set_u32(base, COVER_VTABLE);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0xb0));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0xd4));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0xe0));
    for (offset, constant) in [
        (0x68u32, DEFAULT_ACTOR_RADIUS),
        (0x6c, DEFAULT_ACTOR_HEIGHT),
        (0xc0, DEFAULT_CROUCH_HEIGHT),
        (0xbc, DEFAULT_COVER_DISTANCE),
        (0xc4, DEFAULT_HEIGHT_CHANGE),
    ] {
        let value = float_copy(e, constant);
        e.mem.set_u32(base + offset, value);
    }
    e.set(this, PathingRequestCover::iMaxResults, 0x32);
    e.set(this, PathingRequestCover::bCanCrouch, 1);
    e.set(this, PathingRequestCover::bFindBothSides, 0);
    e.set(this, PathingRequestCover::bFindBehindTarget, 0);
    e.set(this, PathingRequestCover::bSortFarthestFirst, 0);
    e.set(this, PathingRequestCover::bSortDistanceFromTarget, 0);
    e.set(this, PathingRequestCover::bHideCover, 0);
    for point in [0xd4u32, 0xe0] {
        for i in 0..3 {
            let word = e.mem.u32(ZERO_POINT + 4 * i);
            e.mem.set_u32(base + point + 4 * i, word);
        }
    }
    this
}

// Typed from 006e4220
/// `PathingRequestCover::CopyTo` (Xbox PDB): the `PathingRequest` part (`PathingRequest::CopyTo`),
/// then the threat, crouch height, cover distance, height change, result count, the flags from
/// `bFindBothSides` to `bHideCover` and the projection vector through the other request's setters
/// (`bCanCrouch` and the actor location are not copied; floats go through the x87 stack).
pub fn cover_copy_to(e: &mut Engine, this: Ptr<PathingRequestCover>, other: Ptr) {
    let base = this.addr();
    e.call(REQUEST_COPY_TO, &args![this, other]);
    e.call(SET_THREAT, &args![other, base + 0xb0]);
    let crouch = float_copy(e, base + 0xc0);
    e.call(SET_CROUCH_HEIGHT, &args![other, crouch]);
    let distance = f32::from_bits(float_copy(e, base + 0xbc));
    typed_call!(
        FAMILY,
        0x006e_4320,
        set_max_cover_distance(e, other.cast(), distance)
    );
    let change = f32::from_bits(float_copy(e, base + 0xc4));
    typed_call!(
        FAMILY,
        0x006e_4340,
        set_max_height_change(e, other.cast(), change)
    );
    let results = e.get(this, PathingRequestCover::iMaxResults);
    e.call(SET_MAX_RESULTS, &args![other, results]);
    let other = other.cast::<PathingRequestCover>();
    let flag = e.get(this, PathingRequestCover::bFindBothSides);
    typed_call!(FAMILY, 0x006e_4360, set_find_both_sides(e, other, flag));
    let flag = e.get(this, PathingRequestCover::bFindBehindTarget);
    typed_call!(FAMILY, 0x006e_4380, set_find_behind_target(e, other, flag));
    let flag = e.get(this, PathingRequestCover::bSortFarthestFirst);
    typed_call!(FAMILY, 0x006e_43a0, set_sort_farthest_first(e, other, flag));
    let flag = e.get(this, PathingRequestCover::bSortDistanceFromTarget);
    typed_call!(
        FAMILY,
        0x006e_43c0,
        set_sort_distance_from_target(e, other, flag)
    );
    let flag = e.get(this, PathingRequestCover::bHideCover);
    typed_call!(FAMILY, 0x006e_43e0, set_hide_cover(e, other, flag));
    typed_call!(
        FAMILY,
        0x006e_4400,
        set_projection_vector(e, other, base + 0xd4)
    );
}

// Typed from 006e4430
/// The `PathingCoverLocation` assignment: the location part (`PathingLocation::operator=`), the
/// three edge points (word copies) and the bytes from `cCoverHeight` to `cState`. Returns `this`.
pub fn cover_location_assign(
    e: &mut Engine,
    this: Ptr<PathingCoverLocation>,
    other: Ptr<PathingCoverLocation>,
) -> Ptr<PathingCoverLocation> {
    typed_call!(
        FAMILY,
        0x006d_cce0,
        super::location::assign(e, this.cast(), other.cast())
    );
    for offset in [0x28u32, 0x34, 0x40] {
        for i in 0..3 {
            let word = e.mem.u32(other.addr() + offset + 4 * i);
            e.mem.set_u32(this.addr() + offset + 4 * i, word);
        }
    }
    for offset in 0x4cu32..=0x52 {
        let byte = e.mem.u8(other.addr() + offset);
        e.mem.set_u8(this.addr() + offset, byte);
    }
    this
}

// Typed from 006e4500
/// `PathingCoverLocation` (`RET 0x18`): `cCoverHeight` is the low byte of `height`; `bStandCover`
/// whether `height >= stand_height` and `bHigherThanCrouch` whether `height > crouch_height` (16-bit,
/// unsigned); the two edge flags and `cEdge` as given; `cState` 0.
#[allow(clippy::too_many_arguments)]
pub fn cover_location_set_heights(
    e: &mut Engine,
    this: Ptr<PathingCoverLocation>,
    height: u16,
    stand_height: u16,
    crouch_height: u16,
    left_edge_open: u8,
    right_edge_open: u8,
    edge: u8,
) {
    e.set(
        this,
        PathingCoverLocation::cover_height,
        crate::crt::low_byte(u32::from(height)),
    );
    e.set(
        this,
        PathingCoverLocation::stand_cover,
        u8::from(height >= stand_height),
    );
    e.set(
        this,
        PathingCoverLocation::higher_than_crouch,
        u8::from(height > crouch_height),
    );
    e.set(this, PathingCoverLocation::left_edge_open, left_edge_open);
    e.set(this, PathingCoverLocation::right_edge_open, right_edge_open);
    e.set(this, PathingCoverLocation::edge, edge);
    e.set(this, PathingCoverLocation::state, 0);
}

// Typed from 006e4630
/// A cover key (`cdecl`): `(nav_mesh_key << 16) + 4 * triangle + edge` (wrapping).
pub fn cover_key(_e: &mut Engine, nav_mesh_key: u32, triangle: u16, edge: u8) -> u32 {
    (nav_mesh_key << 16)
        .wrapping_add(u32::from(triangle) * 4)
        .wrapping_add(u32::from(edge))
}

// Typed from 006e4570
/// `PathingCoverLocation`: the cover's key ([`cover_key`] of the navmesh's key, the triangle and
/// `cEdge`) when the location has a navmesh and triangle (`PathingLocation::GetNavMeshAndTriangle`),
/// else 0.
pub fn cover_location_key(e: &mut Engine, this: Ptr<PathingCoverLocation>) -> u32 {
    e.with_stack(8, |e, locals| {
        let nav_mesh = locals;
        let triangle = locals.addr() + 4;
        typed_call!(
            extra_data::FAMILY,
            0x0042_fb00,
            extra_data::arrays::navmesh_ptr_null(e, nav_mesh.addr())
        );
        e.mem.set_u16(triangle, 0);
        let key = if typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(e, this.cast(), nav_mesh, Ptr::new(triangle))
        ) {
            let edge = e.get(this, PathingCoverLocation::edge);
            let triangle = e.mem.u16(triangle);
            let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, nav_mesh));
            let mesh_key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, mesh));
            typed_call!(FAMILY, 0x006e_4630, cover_key(e, mesh_key, triangle, edge))
        } else {
            0
        };
        typed_call!(
            extra_data::FAMILY,
            0x0042_fa40,
            extra_data::arrays::navmesh_ptr_drop(e, nav_mesh.addr())
        );
        key
    })
}

/// The cover object of the location's triangle into `cover` (the location's navmesh, `006dd610`,
/// `006df760`, `006997b0`); `None` without a navmesh.
fn triangle_cover(e: &mut Engine, this: Ptr, nav_mesh: Ptr, cover: Ptr) -> Option<bool> {
    if !typed_call!(
        FAMILY,
        0x006d_d610,
        super::location::mesh(e, this.cast(), nav_mesh)
    ) {
        return None;
    }
    e.call(NI_POINTER_FROM, &args![cover, 0u32]);
    let triangle = typed_call!(
        FAMILY,
        0x006d_f760,
        super::mark_set::index_getter_f760(e, this)
    );
    let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, nav_mesh));
    Some(typed_call!(
        FAMILY,
        0x0069_97b0,
        super::navmesh_misc::obstacle_map_lookup(e, Ptr::new(mesh), triangle, cover)
    ))
}

// Typed from 006e4650
/// `PathingCoverLocation`: whether the cover object of the location's triangle has `owner` at its
/// +0x70 (false without a navmesh or a cover object).
pub fn cover_owner_is(e: &mut Engine, this: Ptr<PathingCoverLocation>, owner: u32) -> bool {
    e.with_stack(8, |e, locals| {
        let nav_mesh = locals;
        let cover = locals.byte_add(4);
        typed_call!(
            extra_data::FAMILY,
            0x0042_fb00,
            extra_data::arrays::navmesh_ptr_null(e, nav_mesh.addr())
        );
        let result = match triangle_cover(e, this.cast(), nav_mesh, cover) {
            None => false,
            Some(found) => {
                let result = if found {
                    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cover));
                    e.mem.u32(object + 0x70) == owner
                } else {
                    false
                };
                typed_call!(
                    dispatch::FAMILY,
                    0x0045_cec0,
                    dispatch::refs::release_held(e, cover)
                );
                result
            }
        };
        typed_call!(
            extra_data::FAMILY,
            0x0042_fa40,
            extra_data::arrays::navmesh_ptr_drop(e, nav_mesh.addr())
        );
        result
    })
}

// Typed from 006e4740
/// `PathingCoverLocation`: the word at +0x70 of the cover object of the location's triangle,
/// `0xFFFFFFFF` without a navmesh or a cover object.
pub fn cover_owner_word(e: &mut Engine, this: Ptr<PathingCoverLocation>) -> u32 {
    e.with_stack(8, |e, locals| {
        let nav_mesh = locals;
        let cover = locals.byte_add(4);
        typed_call!(
            extra_data::FAMILY,
            0x0042_fb00,
            extra_data::arrays::navmesh_ptr_null(e, nav_mesh.addr())
        );
        let result = match triangle_cover(e, this.cast(), nav_mesh, cover) {
            None => 0xffff_ffff,
            Some(found) => {
                let result = if found {
                    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cover));
                    e.mem.u32(object + 0x70)
                } else {
                    0xffff_ffff
                };
                typed_call!(
                    dispatch::FAMILY,
                    0x0045_cec0,
                    dispatch::refs::release_held(e, cover)
                );
                result
            }
        };
        typed_call!(
            extra_data::FAMILY,
            0x0042_fa40,
            extra_data::arrays::navmesh_ptr_drop(e, nav_mesh.addr())
        );
        result
    })
}

// Typed from 006e4820
/// `PathingCoverLocation`: whether `cCoverHeight` is 2.
pub fn cover_height_is_2(e: &mut Engine, this: Ptr<PathingCoverLocation>) -> bool {
    e.get(this, PathingCoverLocation::cover_height) == 2
}

// Typed from 006e4840
/// `PathingCoverLocation`: whether the right vertex is farther from `point` than the left one
/// (`004a7290` lengths of the differences; false when equal or NaN).
pub fn right_vertex_farther(e: &mut Engine, this: Ptr<PathingCoverLocation>, point: u32) -> bool {
    e.with_stack(0x18, |e, locals| {
        let left = locals.addr();
        let right = locals.addr() + 0xc;
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                this.byte_add(0x28).cast(),
                Ptr::<NiPoint3>::new(left),
                Ptr::<NiPoint3>::new(point)
            )
        );
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                this.byte_add(0x34).cast(),
                Ptr::<NiPoint3>::new(right),
                Ptr::<NiPoint3>::new(point)
            )
        );
        let left_length = f64::from(typed_call!(
            FAMILY,
            0x004a_7290,
            super::point::length_squared(e, Ptr::<NiPoint3>::new(left))
        ));
        let right_length = f64::from(typed_call!(
            FAMILY,
            0x004a_7290,
            super::point::length_squared(e, Ptr::<NiPoint3>::new(right))
        ));
        // FCOMP; TEST AH,0x41; JNZ: true only when ST0 is above the stored value (ordered).
        right_length > left_length
    })
}

// Typed from 006e48a0
/// `PathingCoverLocation::SaveGame` (Xbox PDB): the location part (`PathingLocation::SaveGame`),
/// the three edge points (0xC bytes each) and the bytes from `cCoverHeight` to `cState`.
pub fn cover_location_save(e: &mut Engine, this: Ptr<PathingCoverLocation>, buffer: u32) {
    let base = this.addr();
    e.call(LOCATION_SAVE_GAME, &args![this, buffer]);
    for offset in [0x28u32, 0x34, 0x40] {
        e.call(SAVE_DATA, &args![buffer, base + offset, 0xcu32, 0u32]);
    }
    for offset in 0x4cu32..=0x52 {
        e.call(SAVE_DATA, &args![buffer, base + offset, 1u32, 0u32]);
    }
}

// Typed from 006e4980
/// `PathingCoverLocation::LoadGame` (Xbox PDB): the reverse of [`cover_location_save`].
pub fn cover_location_load(e: &mut Engine, this: Ptr<PathingCoverLocation>, buffer: u32) {
    let base = this.addr();
    e.call(LOCATION_LOAD_GAME, &args![this, buffer]);
    for offset in [0x28u32, 0x34, 0x40] {
        e.call(LOAD_DATA, &args![buffer, base + offset, 0xcu32]);
    }
    for offset in 0x4cu32..=0x52 {
        e.call(LOAD_DATA, &args![buffer, base + offset, 1u32]);
    }
}
