//! Tests of the viewmodel clip distance at its seam, as the frame's second draw asks it before
//! `NiCamera::SetViewFrustum`. Expectations from 5.28's `SetViewmodelFrustumHook`.

use super::*;
use crate::systems::test_forms::engine;

/// A frustum: left -1, right 1, top 0.75, bottom -0.75, near 15, far 10000, ortho 1.
fn frustum(e: &mut Engine) -> u32 {
    let f = e.mem.alloc(0x1c);
    for (i, v) in [-1.0f32, 1.0, 0.75, -0.75, 15.0, 10000.0]
        .iter()
        .enumerate()
    {
        e.mem.set_f32(f + 4 * i as u32, *v);
    }
    e.mem.set_u8(f + FRUSTUM_ORTHO, 1);
    f
}

/// A camera whose frustum is all 2s, with its least near distance `least` and ratio 3000.
fn camera(e: &mut Engine, least: f32) -> u32 {
    let c = e.mem.alloc(0x114);
    for i in 0..7 {
        e.mem.set_f32(c + CAMERA_FRUSTUM + 4 * i, 2.0);
    }
    e.mem.set_f32(c + CAMERA_MIN_NEAR, least);
    e.mem.set_f32(c + 0xfc, 3000.0);
    c
}

fn near(e: &Engine, camera: u32) -> f32 {
    e.mem.f32(camera + CAMERA_FRUSTUM + FRUSTUM_NEAR)
}

/// Not installed: the seam has no handler (the game's `SetViewFrustum` runs), while the distance
/// can still be set.
#[test]
fn not_installed_the_frustum_is_the_games() {
    let (mut e, _) = engine(false);
    set(&mut e, 5.0);
    assert_eq!(get(&e), 5.0);
    let (c, f) = (camera(&mut e, 0.0), frustum(&mut e));
    assert!(e.site_owners(SITE.addr()).is_empty());
    assert_eq!(e.site(SITE.addr(), &[c, f]), None);
    assert_eq!(near(&e, c), 2.0);
}

/// Installed with no distance above 0 (unset, 0, negative): the game's `SetViewFrustum` runs (no
/// answer, the camera untouched).
#[test]
fn without_a_distance_the_frustum_is_the_games() {
    let (mut e, _) = engine(true);
    assert_eq!(e.site_owners(SITE.addr()), vec![Owner::JohnnyGuitar]);
    assert_eq!(get(&e), 0.0);
    let (c, f) = (camera(&mut e, 0.0), frustum(&mut e));
    for distance in [None, Some(0.0), Some(-4.0), Some(f32::NAN)] {
        if let Some(d) = distance {
            set(&mut e, d);
        }
        assert_eq!(e.site(SITE.addr(), &[c, f]), None, "{distance:?}");
        assert_eq!(near(&e, c), 2.0);
    }
}

/// With a distance: the near distance is it (the far over the far-over-it ratio, the same here,
/// the camera's ratio not used), the rest of the frustum copied; answered.
#[test]
fn a_distance_sets_the_near_distance() {
    let (mut e, _) = engine(true);
    set(&mut e, 5.0);
    let (c, f) = (camera(&mut e, 0.0), frustum(&mut e));
    assert!(e.site(SITE.addr(), &[c, f]).is_some());
    let view = c + CAMERA_FRUSTUM;
    let got: Vec<f32> = (0..6).map(|i| e.mem.f32(view + 4 * i)).collect();
    assert_eq!(got, [-1.0, 1.0, 0.75, -0.75, 5.0, 10000.0]);
    assert_eq!(e.mem.u8(view + FRUSTUM_ORTHO), 1);
}

/// A distance under 0.001 is 0.001, and the camera's least near distance still wins over it.
#[test]
fn the_near_distance_has_its_floors() {
    let (mut e, _) = engine(true);
    set(&mut e, 0.000_01);
    let (c, f) = (camera(&mut e, 0.0), frustum(&mut e));
    e.site(SITE.addr(), &[c, f]);
    let far = 10000.0f32;
    assert_eq!(near(&e, c), 0.001f32.max(far / (far / 0.001)));
    let c = camera(&mut e, 8.0);
    set(&mut e, 5.0);
    e.site(SITE.addr(), &[c, f]);
    assert_eq!(near(&e, c), 8.0);
}
