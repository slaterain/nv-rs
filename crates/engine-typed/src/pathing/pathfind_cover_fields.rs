//! The cover records of `pathfind`: the covered-move request's cover pointer, search-info
//! pointer and cover point, the `CombatCoverLocation` and `CoverReservationInfo` constructors,
//! the `CombatCoverLocation` destructor, and the `PathingCoverLocation` points.
//!
//! No floats: every function moves words or calls another function by address.

use super::super::layout::{
    CombatCoverLocation, CoverReservationInfo, PathingCoverLocation, PathingRequestCoveredMove,
};
use super::super::{copy_point, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The zero vector at `011f426c` (three words).
const ZERO_VECTOR: u32 = 0x011f_426c;
/// `006d3200`: the `PathingCoverLocation` constructor.
const COVER_LOCATION_CONSTRUCT: u32 = 0x006d_3200;
/// `006d32c0`: the `PathingCoverLocation` destructor.
const COVER_LOCATION_DESTRUCT: u32 = 0x006d_32c0;

// Typed from 006d30b0
/// Copies the point at `point` to the covered-move request's `CoverLocation` (+0xC8).
pub fn set_cover_location_point(e: &mut Engine, this: Ptr, point: Ptr) {
    copy_point(
        e,
        Ptr::new(point.addr()),
        this.cast::<PathingRequestCoveredMove>()
            .at(PathingRequestCoveredMove::cover_location),
    );
}

// Typed from 006d30e0
/// Stores the covered-move request's `pCombatCoverSearchInfo` (+0x108).
pub fn set_cover_search_info(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>, info: u32) {
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_search_info,
        Ptr::new(info),
    );
}

// Typed from 006d3100
/// Stores the covered-move request's `pCombatCoverLocation` (+0x104).
pub fn set_cover_location(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>, location: u32) {
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_location,
        Ptr::new(location),
    );
}

// Typed from 006d3120
/// Clears the covered-move request's `pCombatCoverLocation` and `pCombatCoverSearchInfo`.
pub fn clear_cover(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>) {
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_location,
        Ptr::new(0),
    );
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_search_info,
        Ptr::new(0),
    );
}

// Typed from 006d3150
/// `CombatCoverLocation` constructor: clears its flags and location, copies the zero vector into
/// `CoverSearchTargetLocation`, constructs the embedded `PathingCoverLocation` (+0x14), clears
/// the key and sets the time stamp to -1, and constructs the `CoverReservationInfo` (+0x70).
/// Returns `this`.
pub fn combat_cover_location_new(
    e: &mut Engine,
    this: Ptr<CombatCoverLocation>,
) -> Ptr<CombatCoverLocation> {
    e.set(this, CombatCoverLocation::dirty, 0);
    e.set(this, CombatCoverLocation::reserved, 0);
    e.set(this, CombatCoverLocation::cover_height, 0);
    e.set(this, CombatCoverLocation::location_key, 0);
    copy_point(
        e,
        Ptr::new(ZERO_VECTOR),
        this.at(CombatCoverLocation::search_target),
    );
    e.call(COVER_LOCATION_CONSTRUCT, &args![this.byte_add(0x14)]);
    e.set(this, CombatCoverLocation::cover_location_key, 0);
    e.set(this, CombatCoverLocation::last_moved_time_stamp, -1);
    typed_call!(
        FAMILY,
        0x006d_3280,
        cover_reservation_info_new(e, this.at(CombatCoverLocation::reservation_info))
    );
    this
}

// Typed from 006d3280
/// `CoverReservationInfo` constructor: clears its six bytes. Returns `this`.
pub fn cover_reservation_info_new(
    e: &mut Engine,
    this: Ptr<CoverReservationInfo>,
) -> Ptr<CoverReservationInfo> {
    for offset in 0..6 {
        e.mem.set_u8(this.addr() + offset, 0);
    }
    this
}

// Typed from 006d33a0
/// `CombatCoverLocation` destructor: destroys the embedded `PathingCoverLocation` (+0x14).
pub fn combat_cover_location_destruct(e: &mut Engine, this: Ptr<CombatCoverLocation>) {
    e.call(COVER_LOCATION_DESTRUCT, &args![this.byte_add(0x14)]);
}

// Typed from 006d6ee0
/// Stores the three points of a `PathingCoverLocation` (the left vertex at +0x28, the right
/// vertex at +0x34 and the edge direction at +0x40) from the three points given.
pub fn set_cover_points(
    e: &mut Engine,
    this: Ptr<PathingCoverLocation>,
    left: Ptr,
    right: Ptr,
    direction: Ptr,
) {
    copy_point(
        e,
        Ptr::new(left.addr()),
        this.at(PathingCoverLocation::point_28),
    );
    copy_point(
        e,
        Ptr::new(right.addr()),
        this.at(PathingCoverLocation::point_34),
    );
    copy_point(
        e,
        Ptr::new(direction.addr()),
        this.at(PathingCoverLocation::point_40),
    );
}
