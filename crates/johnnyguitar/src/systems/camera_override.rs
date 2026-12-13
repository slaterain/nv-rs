//! JohnnyGuitar's third-person camera override (`JG/internal/JG/CameraOverride.cpp`):
//! `SetCameraTranslate` puts the camera at a point of its own, `SetCameraRotate` turns it by a
//! rotation of its own (built by turns about X, Y or Z), takes the game's rotation as its start
//! (mode -1) or keeps it on a reference (mode -2). The free camera (`PlayerCharacter::
//! UpdateUFOCamera`, `0094a8c0`) and the player's camera (`PlayerCharacter::UpdateCamera`,
//! `0094ae40`) place the camera node through JohnnyGuitar (its calls over the node's
//! `SetLocalTranslate` and `SetLocalRotate`), which applies the overrides while the player is in
//! third person; with no rotation override it also sets the camera's own rotation (the node's
//! first child) to the camera axes. A new game and a load about to start turn both overrides off
//! and put the point and the rotation back (the mode and the reference kept); nothing is saved.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::sync::{Mutex, MutexGuard};

/// `CameraOverride::Install`'s `WriteRelCall`s: `UpdateUFOCamera`'s translation (`0x94AD8A`) and
/// rotation (`0x94AD9D`), `UpdateCamera`'s translation (`0x94BDC2`) and rotation (`0x94BDD5`).
pub const UFO_TRANSLATE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0094_ad8a);
pub const UFO_ROTATE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0094_ad9d);
pub const TRANSLATE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0094_bdc2);
pub const ROTATE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0094_bdd5);

/// `CameraRotationType`: keep on a reference, take the game's rotation, none, about X, Y, Z.
pub const TRACK_TARGET: i32 = -2;
pub const RESET: i32 = -1;
pub const NONE: i32 = 0;
pub const AXIS_X: i32 = 1;
pub const AXIS_Y: i32 = 2;
pub const AXIS_Z: i32 = 3;

/// `NiMatrix3::IDENTITY` and `kCameraIdentity` (`NiMatrix3(0, 0, 1, 1, 0, 0, 0, 1, 0)`), row by
/// row.
pub const IDENTITY: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
pub const CAMERA_IDENTITY: [f32; 9] = [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];

/// The player (`PlayerCharacter::GetSingleton`) and its `bThirdPerson` (+0x64C).
const PLAYER: u32 = 0x011d_ea3c;
const THIRD_PERSON: u32 = 0x64c;
/// An `NiAVObject`'s parent (`m_pkParent`, +0x18), world bound (`m_pWorldBound`, +0x20: the
/// centre +0, the radius +0xC) and local rotation (`m_kLocal.m_kRotate`, +0x34); an `NiNode`'s
/// children's array (`m_kChildren.m_pBase`, +0xA0).
const PARENT: u32 = 0x18;
const WORLD_BOUND: u32 = 0x20;
const BOUND_RADIUS: u32 = 0xc;
const LOCAL_ROTATE: u32 = 0x34;
const CHILDREN: u32 = 0xa0;
/// `TESForm::GetFormByNumericID` (`004839C0`, `cdecl`: the id); a form's `IsReference` (vtable
/// +0xF0), a reference's `Get3D` (+0x1D0) and `GetPos` (+0x1F4, the address of its point).
const FORM_BY_ID: u32 = 0x0048_39c0;
const IS_REFERENCE: u32 = 0xf0;
const GET_3D: u32 = 0x1d0;
const GET_POS: u32 = 0x1f4;
/// `NiCamera::LookAtWorldPoint` (`00A701B0`, `thiscall`: the point's and the up vector's
/// addresses).
const LOOK_AT_WORLD_POINT: u32 = 0x00a7_01b0;

/// `CameraOverride`'s state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// `kCameraPos`.
    pub point: [f32; 3],
    /// `kCameraRot`, row by row.
    pub rotation: [f32; 9],
    /// `uiReferenceToTrack`: the form id of the reference to keep the camera on.
    pub track: u32,
    /// `bOverrideCameraPos`, `bOverrideCameraRot`.
    pub translate: bool,
    pub rotate: bool,
    /// `eAxis`.
    pub axis: i32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            point: [0.0; 3],
            rotation: IDENTITY,
            track: 0,
            translate: false,
            rotate: false,
            axis: -3,
        }
    }
}

#[derive(Default)]
struct State(Mutex<Camera>);

fn lock(e: &mut Engine) -> MutexGuard<'_, Camera> {
    e.ext_free::<State>()
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

/// The state and the seams' handlers.
pub fn install(e: &mut Engine) {
    e.ext_free::<State>();
    e.on_site(UFO_TRANSLATE, translate_site);
    e.on_site(TRANSLATE, translate_site);
    e.on_site(UFO_ROTATE, rotate_site);
    e.on_site(ROTATE, rotate_site);
}

/// The state (the start's without JohnnyGuitar's).
pub fn get(e: &Engine) -> Camera {
    e.ext_get::<State>().map_or_else(Camera::default, |s| {
        *s.0.lock().unwrap_or_else(|p| p.into_inner())
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CameraOverride.cpp: Reset.
/// Both overrides off, the point 0 and the rotation the identity. Nothing without JohnnyGuitar's
/// state.
pub fn reset(e: &mut Engine) {
    let Some(s) = e.ext_get::<State>() else {
        return;
    };
    let mut c = s.0.lock().unwrap_or_else(|p| p.into_inner());
    c.translate = false;
    c.rotate = false;
    c.point = [0.0; 3];
    c.rotation = IDENTITY;
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CameraOverride.cpp:
// OverridePos.
/// The translation override on or off; on, its point.
pub fn override_point(e: &mut Engine, on: bool, point: [f32; 3]) {
    let mut c = lock(e);
    c.translate = on;
    if on {
        c.point = point;
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CameraOverride.cpp:
// OverrideRot.
/// The rotation override on or off and its mode; mode 0 puts the rotation back to the identity,
/// modes 1 to 3 turn it by `degrees` (made radians in a double, then a float) about X, Y or Z (the
/// rotation times the turn). A reference (not 0) becomes the one to keep the camera on. A mode
/// above 3 multiplies by a matrix 5.28 never fills; here it leaves the rotation as it was.
pub fn override_rotation(e: &mut Engine, on: bool, axis: i32, degrees: f32, reference: u32) {
    let angle = (f64::from(degrees) * 0.017_453_292_52) as f32;
    let track = (reference != 0).then(|| super::form_id(e, reference));
    let mut c = lock(e);
    c.rotate = on;
    c.axis = axis;
    let turn = match axis {
        NONE => {
            c.rotation = IDENTITY;
            None
        }
        AXIS_X => Some(x_rotation(angle)),
        AXIS_Y => Some(y_rotation(angle)),
        AXIS_Z => Some(z_rotation(angle)),
        _ => None,
    };
    if let Some(turn) = turn {
        c.rotation = multiply(&c.rotation, &turn);
    }
    if let Some(id) = track {
        c.track = id;
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiMatrix3.cpp:
// NiMatrix3::MakeXRotation.
fn x_rotation(angle: f32) -> [f32; 9] {
    let (s, c) = (angle.sin(), angle.cos());
    [1.0, 0.0, 0.0, 0.0, c, s, 0.0, -s, c]
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiMatrix3.cpp:
// NiMatrix3::MakeYRotation.
fn y_rotation(angle: f32) -> [f32; 9] {
    let (s, c) = (angle.sin(), angle.cos());
    [c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c]
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiMatrix3.cpp:
// NiMatrix3::MakeZRotation.
fn z_rotation(angle: f32) -> [f32; 9] {
    let (s, c) = (angle.sin(), angle.cos());
    [c, s, 0.0, -s, c, 0.0, 0.0, 0.0, 1.0]
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiMatrix3.cpp:
// NiMatrix3::operator*.
/// `a * b`: each entry the sum, left to right, of a row of `a` by a column of `b`.
pub(crate) fn multiply(a: &[f32; 9], b: &[f32; 9]) -> [f32; 9] {
    let mut product = [0.0; 9];
    for row in 0..3 {
        for col in 0..3 {
            product[3 * row + col] =
                a[3 * row] * b[col] + a[3 * row + 1] * b[3 + col] + a[3 * row + 2] * b[6 + col];
        }
    }
    product
}

/// Whether the player is in third person (`IsThirdPerson`; 5.28 reads the player unchecked: here
/// no player is not).
fn third_person(e: &Engine) -> bool {
    let player = e.mem.u32(PLAYER);
    player != 0 && e.mem.u8(player + THIRD_PERSON) != 0
}

fn write_matrix(e: &mut Engine, at: u32, m: &[f32; 9]) {
    for (i, &v) in m.iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, v);
    }
}

fn read_matrix(e: &Engine, at: u32) -> [f32; 9] {
    std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CameraOverride.cpp:
// SetCameraTranslateHook.
/// The seams over the node's translation (words: the node, the point's address): with the
/// translation override on in third person, the caller's point becomes the override's (as 5.28
/// writes it through its reference); the game's own `SetLocalTranslate` then copies the point
/// into the node, as the hook's own copy does (none).
fn translate_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let c = get(e);
    if c.translate && third_person(e) {
        for (i, &v) in c.point.iter().enumerate() {
            e.mem.set_f32(w[1] + 4 * i as u32, v);
        }
    }
    None
}

/// The node's first child (`GetAt(0)`), the camera; 0 for a node without children (5.28 reads its
/// children's array unchecked).
fn first_child(e: &Engine, node: u32) -> u32 {
    let children = e.mem.u32(node + CHILDREN);
    if children == 0 {
        0
    } else {
        e.mem.u32(children)
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CameraOverride.cpp:
// SetCameraRotateHook.
/// The seams over the node's rotation (words: the node, the matrix's address). In mode -1 the
/// matrix becomes the override's rotation (the mode read and the rotation set under one hold of
/// the state, so a `SetCameraRotate` meanwhile is not undone), and the game's `SetLocalRotate`
/// runs (none). With the
/// rotation override on in third person: in mode -2 the node is turned to the reference
/// ([`track`]), else its rotation is the override's; answered (the game's rotation not set).
/// Otherwise the camera's own rotation is set to the camera axes (when the node has a camera;
/// 5.28 writes it unchecked) and the game's `SetLocalRotate` runs (none).
fn rotate_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let (node, matrix) = (w[0], w[1]);
    let camera = first_child(e, node);
    let c = match e.ext_get::<State>() {
        Some(s) => {
            let mut c = s.0.lock().unwrap_or_else(|p| p.into_inner());
            if c.axis == RESET {
                c.rotation = read_matrix(e, matrix);
                return None;
            }
            *c
        }
        None => Camera::default(),
    };
    if c.rotate && third_person(e) {
        if c.axis == TRACK_TARGET {
            track(e, node, camera, c.track);
        } else {
            write_matrix(e, node + LOCAL_ROTATE, &c.rotation);
        }
        return Some(0);
    }
    if camera != 0 {
        write_matrix(e, camera + LOCAL_ROTATE, &CAMERA_IDENTITY);
    }
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CameraOverride.cpp:
// SetCameraRotateHook (the `kCameraRotationType_TrackTarget` branch).
/// With the form of id `track` a reference and a camera: the point to look at is the centre of the
/// reference's 3D's world bound when it has one with a radius (its bits not 0), else the
/// reference's position. The camera, detached from the node for the call, looks at the point (up
/// Z, `LookAtWorldPoint`); the node takes the camera's rotation and the camera's own becomes the
/// identity. 5.28 asks a missing form unchecked: here none does nothing.
fn track(e: &mut Engine, node: u32, camera: u32, track: u32) {
    let form = e.call(FORM_BY_ID, &args![track]).u32();
    if form == 0 || !e.vcall(form, IS_REFERENCE, &args![]).bool() || camera == 0 {
        return;
    }
    let root = e.vcall(form, GET_3D, &args![]).u32();
    let bound = if root == 0 {
        0
    } else {
        e.mem.u32(root + WORLD_BOUND)
    };
    let point = if bound != 0 && e.mem.u32(bound + BOUND_RADIUS) != 0 {
        bound
    } else {
        e.vcall(form, GET_POS, &args![]).u32()
    };
    let point: [u32; 3] = std::array::from_fn(|i| e.mem.u32(point + 4 * i as u32));
    e.with_stack(0x18, |e, frame| {
        let at = frame.addr();
        let up = at + 0xc;
        for (i, &v) in point.iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, v);
        }
        e.mem.set_f32(up, 0.0);
        e.mem.set_f32(up + 4, 0.0);
        e.mem.set_f32(up + 8, 1.0);
        e.mem.set_u32(camera + PARENT, 0);
        e.call(LOOK_AT_WORLD_POINT, &args![camera, at, up]);
    });
    e.mem.set_u32(camera + PARENT, node);
    let turned = read_matrix(e, camera + LOCAL_ROTATE);
    write_matrix(e, node + LOCAL_ROTATE, &turned);
    write_matrix(e, camera + LOCAL_ROTATE, &IDENTITY);
}

#[cfg(test)]
#[path = "camera_override_tests.rs"]
mod tests;
