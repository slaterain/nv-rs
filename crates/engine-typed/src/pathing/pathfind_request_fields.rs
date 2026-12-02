//! The pathing request's radii, the point search's found point, the point at `this + 8`, the
//! straight-line wrapper, and the cover request's threat, crouch height and crouch flag.
//!
//! The floats are only moved or stored: the two radii are quieted as the x87 stack does, the
//! points are copied as words, and the cover fields are read as they are.

use super::copy_point;
use super::layout::{PathingRequest, PathingRequestCover};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, Engine};

// Typed from 006d3ae0
/// Stores the request's `fActorRadius` (+0x68), a signalling NaN quieted as the x87 stack does.
pub fn set_actor_radius(e: &mut Engine, this: Ptr<PathingRequest>, radius: f32) {
    e.set(this, PathingRequest::radius, x87_quiet(radius));
}

// Typed from 006d3b00
/// Stores the request's `fTargetRadius` (+0x74), a signalling NaN quieted as the x87 stack does.
pub fn set_target_radius(e: &mut Engine, this: Ptr<PathingRequest>, radius: f32) {
    e.set(this, PathingRequest::target_radius, x87_quiet(radius));
}

// Typed from 006d3ff0
/// Copies the point the point search found (`this + 0x20cc`, three words) to `out`.
pub fn copy_search_point(e: &mut Engine, this: Ptr, out: Ptr) {
    for i in 0..3 {
        let word = e.mem.u32(this.addr() + 0x20cc + 4 * i);
        e.mem.set_u32(out.addr() + 4 * i, word);
    }
}

// Typed from 006d61b0
/// Stores a point (three floats) at `this + 8`.
pub fn store_point(e: &mut Engine, this: Ptr, point: Ptr) {
    for i in 0..3 {
        let value = e.mem.f32(point.addr() + 4 * i);
        e.mem.set_f32(this.addr() + 8 + 4 * i, value);
    }
}

// Typed from 006d62c0
/// Calls `006d5490` with the first three words and two null pointers (no length, no output path).
/// Returns what it returned.
pub fn compute_path(e: &mut Engine, from: Ptr, to: Ptr, request: Ptr) -> bool {
    e.call(0x006d_5490, &args![from, to, request, 0u32, 0u32])
        .bool()
}

// Typed from 006d6d60
/// Copies the request's `Threat` (+0xB0, three floats) to `out`; returns `out`.
pub fn copy_threat(e: &mut Engine, this: Ptr<PathingRequestCover>, out: Ptr) -> Ptr {
    copy_point(e, this.at(PathingRequestCover::threat), out.cast());
    out
}

// Typed from 006d6d90
/// The request's `fActorCrouchHeight` (+0xC0).
pub fn crouch_height(e: &mut Engine, this: Ptr<PathingRequestCover>) -> f32 {
    e.get(this, PathingRequestCover::fActorCrouchHeight)
}

// Typed from 006d6db0
/// The request's `bCanCrouch` (+0xCC).
pub fn can_crouch(e: &mut Engine, this: Ptr<PathingRequestCover>) -> u8 {
    e.get(this, PathingRequestCover::bCanCrouch)
}
