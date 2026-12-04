//! The small fields of `pathfind`: the cover request's flag bytes, the LOS map's triangle
//! scores and navmesh count, and the LOS grid map's radius test.

use super::double_global;
use super::layout::{PathingLOSGridMap, PathingLOSMap, PathingRequestCover};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{typed_call, Engine};

/// The exe's `double` zero (`01012060`).
const ZERO_DOUBLE: u32 = 0x0101_2060;

// Typed from 006d6dd0
/// The request's `bFindBothSides` (+0xCD).
pub fn find_both_sides(e: &mut Engine, this: Ptr<PathingRequestCover>) -> u8 {
    e.get(this, PathingRequestCover::bFindBothSides)
}

// Typed from 006d6df0
/// The request's `bFindBehindTarget` (+0xCE).
pub fn find_behind_target(e: &mut Engine, this: Ptr<PathingRequestCover>) -> u8 {
    e.get(this, PathingRequestCover::bFindBehindTarget)
}

// Typed from 006d6e10
/// The request's `bSortFarthestFirst` (+0xCF).
pub fn sort_farthest_first(e: &mut Engine, this: Ptr<PathingRequestCover>) -> u8 {
    e.get(this, PathingRequestCover::bSortFarthestFirst)
}

// Typed from 006d6e30
/// The request's `bHideCover` (+0xD1).
pub fn hide_cover(e: &mut Engine, this: Ptr<PathingRequestCover>) -> u8 {
    e.get(this, PathingRequestCover::bHideCover)
}

// Typed from 006d7ee0
/// The score of triangle `index` of a `PathingLOSMap`: the byte `pTriangleScores[index]` (+0x18).
/// 0x7f marks an unscored triangle.
pub fn triangle_score(e: &mut Engine, this: Ptr<PathingLOSMap>, index: u32) -> u8 {
    let scores = e.get(this, PathingLOSMap::pTriangleScores);
    e.mem.u8(scores.wrapping_add(index))
}

// Typed from 006d7f00
/// Whether the `fRadius` (+0x44) of a `PathingLOSGridMap` is above zero, compared as a double.
pub fn radius_above_zero(e: &mut Engine, this: Ptr<PathingLOSGridMap>) -> bool {
    let radius = e.get(this, PathingLOSGridMap::fRadius);
    f64::from(radius) > double_global(e, ZERO_DOUBLE)
}

// Typed from 006d8970
/// Stores `score` as the score of triangle `index` of a `PathingLOSMap`
/// (`pTriangleScores[index]`, +0x18).
pub fn set_triangle_score(e: &mut Engine, this: Ptr<PathingLOSMap>, index: u32, score: u8) {
    let scores = e.get(this, PathingLOSMap::pTriangleScores);
    e.mem.set_u8(scores.wrapping_add(index), score);
}

// Typed from 006d8990
/// The number of navmeshes of a `PathingLOSMap`: the size of `NavMeshes` (+0x1c).
pub fn navmesh_count(e: &mut Engine, this: Ptr<PathingLOSMap>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, this.addr() + 0x1c)
    )
}
