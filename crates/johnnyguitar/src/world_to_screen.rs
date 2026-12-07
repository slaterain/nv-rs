//! JohnnyGuitar NVSE's world-to-screen projection (5.28: the projection in
//! `JG/misc/WorldToScreen.cpp`, the camera copy `CopyNiCamera` in
//! `JG/internal/JG/JohnnyPatches.cpp`): at the end of every `BSSceneGraph::SetCameraFOV`
//! (`00C52020`, JG's jump at `0xC5244A`) it copies the world scene graph's camera (its local and
//! world positions, its world-to-camera matrix and its viewport) when the call was for that camera
//! at the player's world field of view;
//! `WorldToScreen` and `JGLegacyWorldToScreen` project a point with the copy,
//! `GetCameraTranslation` reads its positions. The copy is the game's state: one for the run, in a
//! lock-free slot.

use engine_core::prelude::*;
use std::sync::Mutex;

/// The projection's zero tolerance (`WorldToScreen`'s default argument `0.0000099999997f`, which as
/// a float is the same value as `1e-5f`).
pub const ZERO_TOLERANCE: f32 = 1.0e-5;

/// The camera copy's tolerance: 5.28 compares the float difference with the double
/// `0.0000099999997` (the projection's is the float `0.0000099999997f`, a hair larger).
const COPY_TOLERANCE: f64 = 0.000_009_999_999_7;

/// `WorldToScreen::CameraParams`: the camera's world and local positions, its world-to-camera
/// matrix (row by row) and its viewport (left, right, top, bottom).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraParams {
    pub world: [f32; 3],
    pub local: [f32; 3],
    pub world_to_cam: [[f32; 4]; 4],
    pub port: [f32; 4],
}

/// JG's `JGGameCamera` (its two blocks, `CamPos` and `WorldMatrx`, are allocated uninitialised at
/// JG's load; here it is zero until the first copy). Made at the install, before the threads
/// start, so every thread's engine shares the one copy.
#[derive(Default)]
pub struct CameraData(pub Mutex<CameraParams>);

/// The camera's fields JG copies (5.28's `JGCameraPosition` and `JGWorldToScreenMatrix`,
/// `JG/misc/WorldToScreen.h`, laid over `NiCamera` from +0x34 and +0x9C): the local and world
/// translations (`m_localTranslate` +0x58, `m_worldTranslate` +0x8C), `m_aafWorldToCam` (+0x9C)
/// and `m_kPort` (+0x100). The commands read only these.
const LOCAL_TRANSLATE: u32 = 0x34 + 0x24;
const WORLD_TRANSLATE: u32 = 0x68 + 0x24;
const WORLD_TO_CAM: u32 = 0x9c;
const PORT: u32 = 0x100;

/// The world scene graph (`0045C670` returns `*011DEB7C`, which 5.28 reads directly),
/// `SceneGraph::spCamera` (+0xAC, as `SetCameraFOV` reads its own camera); the player
/// (`*011DEA3C`) and its world field of view (`PlayerCharacter::GetWorldFOV`, `00710AB0`,
/// `thiscall`: the field `worldFOV` +0x670, which 5.28 reads directly).
const WORLD_SCENE_GRAPH: u32 = 0x0045_c670;
const SCENE_CAMERA: u32 = 0xac;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_WORLD_FOV: u32 = 0x0071_0ab0;

fn f32s<const N: usize>(e: &Engine, at: u32) -> [f32; N] {
    std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/JohnnyPatches.cpp:
// CopyNiCamera (NiCameraGetAltHook's call, `WriteRelJump(0xC5244A, NiCameraGetAltHook)`).
/// The seam at the end of `SetCameraFOV` (words: the camera it set, the field of view's bits):
/// with a world scene graph and a player, the copy of that camera when it is the scene graph's
/// and the field of view is the player's world one (5.28: `fabs(fov - worldFOV) >
/// 0.0000099999997`, the float difference against that double, refuses it). The exe goes on.
pub fn camera_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let (camera, fov) = (w[0], f32::from_bits(w[1]));
    let graph = e.call(WORLD_SCENE_GRAPH, &args![]).u32();
    let player = e.mem.u32(PLAYER);
    if graph == 0 || player == 0 {
        return None;
    }
    let world_fov = e.call(PLAYER_WORLD_FOV, &args![player]).f32();
    if camera != e.mem.u32(graph + SCENE_CAMERA)
        || f64::from((fov - world_fov).abs()) > COPY_TOLERANCE
    {
        return None;
    }
    let mut copy = CameraParams {
        local: f32s(e, camera + LOCAL_TRANSLATE),
        world: f32s(e, camera + WORLD_TRANSLATE),
        port: f32s(e, camera + PORT),
        ..CameraParams::default()
    };
    for (r, row) in copy.world_to_cam.iter_mut().enumerate() {
        *row = f32s(e, camera + WORLD_TO_CAM + 16 * r as u32);
    }
    *e.ext_free::<CameraData>()
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = copy;
    None
}

/// The copy as it is now.
pub fn camera(e: &mut Engine) -> CameraParams {
    *e.ext_free::<CameraData>()
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

/// `TESObjectREFR::pos` (+0x30, three floats).
pub const REF_POSITION: u32 = 0x30;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp: the projection
// `Cmd_WorldToScreen_Execute` and `Cmd_JGLegacyWorldToScreen_Execute` share.
/// The point, plus the reference's position when one is given, projected with the camera copy
/// ([`project`] with its default zero tolerance).
pub fn project_point(
    e: &mut Engine,
    mut p: [f32; 3],
    offscreen: i32,
    reference: u32,
) -> (bool, [f32; 3]) {
    if reference != 0 {
        for (i, v) in p.iter_mut().enumerate() {
            *v += e.mem.f32(reference + REF_POSITION + 4 * i as u32);
        }
    }
    project(&camera(e), p, offscreen, ZERO_TOLERANCE)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/misc/WorldToScreen.cpp:
// WorldToScreenPoint3.
/// The point projected with the camera: `true` and the screen point (x, y from 0 to 1 on the
/// viewport, y from its top, z the depth over w) when it is on screen in front; otherwise `false`
/// and the point, pulled onto the screen's edge for `offscreen` 0 (a square) or 1 (a circle), as
/// computed for 2 and up. `w` zero: `false` with x and y as projected and z untouched (0).
pub fn project(
    c: &CameraParams,
    p: [f32; 3],
    offscreen: i32,
    zero_tolerance: f32,
) -> (bool, [f32; 3]) {
    let m = &c.world_to_cam;
    let row = |r: usize| p[0] * m[r][0] + p[1] * m[r][1] + p[2] * m[r][2] + m[r][3];
    let fw = row(3);
    let mut out = [row(0), row(1), 0.0];
    if fw == 0.0 {
        return (false, out);
    }
    let mut inv_w = 1.0 / fw;
    out[2] = row(2) * inv_w;
    let mut behind = false;
    // JG's `!(fW > afZeroTolerance)`: a NaN w counts as behind too.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    let not_ahead = !(fw > zero_tolerance);
    if not_ahead {
        behind = true;
        inv_w *= -1.0;
    }
    out[0] *= inv_w;
    out[1] *= inv_w;
    let [left, right, top, bottom] = c.port;
    out[0] *= (right - left) * 0.5;
    out[1] *= (top - bottom) * 0.5;
    out[0] += (right + left) * 0.5;
    out[1] += (top + bottom) * 0.5;
    out[1] = top - out[1];
    if out[0] >= left && out[0] <= right && out[1] >= bottom && out[1] <= top && !behind {
        return (true, out);
    }
    if offscreen < 2 {
        let (mut x2, mut y2) = (right / 2.0, top / 2.0);
        let d = ((out[0] - x2) * (out[0] - x2) + (out[1] - y2) * (out[1] - y2)).sqrt();
        let r = y2 / d;
        out[0] = r * out[0] + (1.0 - r) * x2;
        out[1] = r * out[1] + (1.0 - r) * y2;
        if offscreen == 0 {
            x2 = out[0] - 0.5;
            y2 = out[1] - 0.5;
            let divider = if y2 * y2 > 0.125 { y2.abs() } else { x2.abs() };
            out[0] = 0.5 * ((x2 / divider) + 1.0);
            out[1] = 0.5 * ((y2 / divider) + 1.0);
        }
        // C's `a > 0.f ? (a < 1.f ? a : 1.f) : 0.f` (a NaN gives 0).
        let clamp01 = |a: f32| {
            if a > 0.0 {
                if a < 1.0 {
                    a
                } else {
                    1.0
                }
            } else {
                0.0
            }
        };
        out[0] = clamp01(out[0]);
        out[1] = clamp01(out[1]);
    }
    (false, out)
}
