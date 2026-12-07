//! JohnnyGuitar's camera shake without the HUD shudder (`JG/internal/JG/CustomCameraShake.cpp`,
//! put in by `JohnnyFixes::Install`): `SetCameraShakeNoHUDShudder` sets its strength and time.
//! `PlayerCharacter::UpdateCamera` (`0094ae40`) shakes the camera by the game's own shake
//! (`008d1b30` on the strength and time at `0x11DFED4` and `0x11DFED8`), then the HUD. Where the
//! game's shake has nothing left, JohnnyGuitar's call at `0x94BCF6` (over the test of what is left)
//! runs the same shake on its own strength and time instead, and turns the camera by it without
//! the HUD shudder. While the game's own shake runs, its strength and time are set to 0.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

/// `CustomCameraShake::Hook`'s `WriteRelCall(0x94BCF6, asm_CameraShakeHook)`: `UpdateCamera`'s
/// `fnstsw ax; test ah, 0x41` after it compared the game's shake with 0.
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0094_bcf6);

/// The game's shake strength and time (floats).
const SHAKE_STRENGTH: u32 = 0x011d_fed4;
const SHAKE_TIME: u32 = 0x011d_fed8;
/// The actor's animation data (`008b70d0`, `thiscall`) and its time step (+0xD0, `flt0D0`).
const ANIMATION_DATA: u32 = 0x008b_70d0;
const ANIMATION_TIME: u32 = 0xd0;
/// The game's shake (`008d1b30`, `cdecl`: the time step, the matrix it fills; answers what is
/// left, a double).
const SHAKE: u32 = 0x008d_1b30;
/// `NiMatrix3::ToEulerAnglesXYZ` (`00a592c0`, `thiscall`: the three angles' addresses),
/// `NiMatrix3::FromEulerAnglesXYZ` (`00a59540`, `thiscall`: the three angles) and
/// `NiMatrix3::operator*` (`0043f8d0`, `thiscall`: the result's address, the other matrix).
const TO_EULER: u32 = 0x00a5_92c0;
const FROM_EULER: u32 = 0x00a5_9540;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
/// An `NiMatrix3`'s size.
const MATRIX_SIZE: u32 = 0x24;

/// `CustomCameraShake::mult` and `duration`, as float bits.
#[derive(Default)]
struct Shake {
    strength: AtomicU32,
    time: AtomicU32,
}

/// The strength and time, and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<Shake>();
    e.on_site(SITE, site);
}

/// `CustomCameraShake::mult = strength; duration = time`.
pub fn set(e: &mut Engine, strength: f32, time: f32) {
    let s = e.ext_free::<Shake>();
    s.strength.store(strength.to_bits(), Ordering::Relaxed);
    s.time.store(time.to_bits(), Ordering::Relaxed);
}

/// The strength and time (0 and 0 without JohnnyGuitar's shake).
pub fn get(e: &Engine) -> (f32, f32) {
    e.ext_get::<Shake>().map_or((0.0, 0.0), |s| {
        (
            f32::from_bits(s.strength.load(Ordering::Relaxed)),
            f32::from_bits(s.time.load(Ordering::Relaxed)),
        )
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CustomCameraShake.cpp:
// asm_CameraShakeHook.
/// The seam (words: the player, the camera's rotation matrix, 1 when the game's shake has
/// something left): with the game's shake running, JohnnyGuitar's strength and time set to 0;
/// without, its own shake ([`shake`]). The game's code goes on either way (none).
fn site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    if w[2] != 0 {
        set(e, 0.0, 0.0);
    } else {
        shake(e, w[0], w[1]);
    }
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CustomCameraShake.cpp:
// fn_camAltShakeHook.
/// With the actor's animation data: the game's shake on JohnnyGuitar's strength and time (put in
/// the game's places for the call and the game's own put back after it, JohnnyGuitar's taking what
/// the call left there), and, when something is left, the shake's angles scaled by it and
/// `rotation` turned by them in place.
fn shake(e: &mut Engine, actor: u32, rotation: u32) {
    let animation = e.call(ANIMATION_DATA, &args![actor]).u32();
    if animation == 0 {
        return;
    }
    let step = e.mem.u32(animation + ANIMATION_TIME);
    e.with_stack(MATRIX_SIZE + 0xc, |e, frame| {
        let matrix = frame.addr();
        let angles = matrix + MATRIX_SIZE;
        for i in 0..MATRIX_SIZE / 4 + 3 {
            e.mem.set_u32(matrix + 4 * i, 0);
        }
        let game = (e.mem.u32(SHAKE_STRENGTH), e.mem.u32(SHAKE_TIME));
        let (strength, time) = get(e);
        e.mem.set_u32(SHAKE_STRENGTH, strength.to_bits());
        e.mem.set_u32(SHAKE_TIME, time.to_bits());
        let left = e.call(SHAKE, &args![step, matrix]).f64() as f32;
        let after = (e.mem.f32(SHAKE_STRENGTH), e.mem.f32(SHAKE_TIME));
        set(e, after.0, after.1);
        e.mem.set_u32(SHAKE_STRENGTH, game.0);
        e.mem.set_u32(SHAKE_TIME, game.1);
        if left > 0.0 {
            e.call(TO_EULER, &args![matrix, angles, angles + 4, angles + 8]);
            let x = e.mem.f32(angles) * left;
            let y = e.mem.f32(angles + 4) * left;
            let z = e.mem.f32(angles + 8) * left;
            e.call(FROM_EULER, &args![matrix, x, y, z]);
            e.call(MATRIX_MULTIPLY, &args![rotation, rotation, matrix]);
        }
    });
}
