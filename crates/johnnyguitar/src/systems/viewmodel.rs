//! JohnnyGuitar's viewmodel clip distance (`JG/internal/JG/JohnnyPatches.cpp`'s `g_viewmodel_near`
//! and `SetViewmodelFrustumHook`): `SetViewmodelClipDistance` sets the near distance of the
//! first-person view's frustum. The frame's second draw (`00875110`) sets its camera's frustum
//! through JohnnyGuitar (its call at `0x8752F2` over `NiCamera::SetViewFrustum`, `00a6faf0`):
//! with a distance above 0, the frustum's near distance is that distance (at least 0.001) and the
//! far-to-near ratio the far distance over it; with none, JohnnyGuitar's copy of the game's
//! function runs, so here the game's own does. Kept for the run, never saved or cleared.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

/// `JohnnyPatches::Install`'s `WriteRelCall(0x8752F2, SetViewmodelFrustumHook)`.
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0087_52f2);

/// An `NiFrustum`: left, right, top, bottom (+0 to +0xC), near (+0x10), far (+0x14), `m_bOrtho`
/// (+0x18).
const FRUSTUM_NEAR: u32 = 0x10;
const FRUSTUM_FAR: u32 = 0x14;
const FRUSTUM_ORTHO: u32 = 0x18;
/// An `NiCamera`'s `m_kViewFrustum` (+0xDC), `m_fMinNearPlaneDist` (+0xF8) and
/// `m_fMaxFarNearRatio` (+0xFC).
const CAMERA_FRUSTUM: u32 = 0xdc;
const CAMERA_MIN_NEAR: u32 = 0xf8;

/// `g_viewmodel_near`, as float bits (0 at the start).
#[derive(Default)]
struct Near(AtomicU32);

/// The distance and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<Near>();
    e.on_site(SITE, site);
}

/// `g_viewmodel_near = distance`.
pub fn set(e: &mut Engine, distance: f32) {
    e.ext_free::<Near>()
        .0
        .store(distance.to_bits(), Ordering::Relaxed);
}

/// `g_viewmodel_near` (0 without JohnnyGuitar's distance).
pub fn get(e: &Engine) -> f32 {
    e.ext_get::<Near>()
        .map_or(0.0, |n| f32::from_bits(n.0.load(Ordering::Relaxed)))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/JohnnyPatches.cpp:
// SetViewmodelFrustumHook.
/// The seam (words: the camera, the frustum). With no distance above 0 the hook is the game's
/// `SetViewFrustum` (the frustum's near distance and the camera's ratio), so the game's own runs
/// (none). With one: the camera's near distance the distance (at least 0.001), raised to the far
/// distance over the ratio (the far distance over that near distance, so the same near distance
/// unless rounding moves it) and to the camera's least near distance; its left, right, top,
/// bottom, far and ortho flag the frustum's; answered.
fn site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let distance = get(e);
    if distance.is_nan() || distance <= 0.0 {
        return None;
    }
    let (camera, frustum) = (w[0], w[1]);
    let view = camera + CAMERA_FRUSTUM;
    let far = e.mem.f32(frustum + FRUSTUM_FAR);
    let near = distance.max(0.001);
    let ratio = far / near;
    e.mem.set_f32(view + FRUSTUM_NEAR, near);
    let min_near = far / ratio;
    if min_near > e.mem.f32(view + FRUSTUM_NEAR) {
        e.mem.set_f32(view + FRUSTUM_NEAR, min_near);
    }
    let least = e.mem.f32(camera + CAMERA_MIN_NEAR);
    if least > e.mem.f32(view + FRUSTUM_NEAR) {
        e.mem.set_f32(view + FRUSTUM_NEAR, least);
    }
    for side in [0, 4, 8, 0xc, FRUSTUM_FAR] {
        let value = e.mem.u32(frustum + side);
        e.mem.set_u32(view + side, value);
    }
    let ortho = e.mem.u8(frustum + FRUSTUM_ORTHO);
    e.mem.set_u8(view + FRUSTUM_ORTHO, ortho);
    Some(0)
}

#[cfg(test)]
#[path = "viewmodel_tests.rs"]
mod tests;
