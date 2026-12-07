//! `JG/functions/fn_math.cpp` (JohnnyGuitar NVSE 5.28): the arithmetic commands (`Clamp`, `Remap`,
//! `Lerp`, `Sign`), the colour conversions (`GetRGBColor`, `HSVtoRGB`, `RGBtoHSV`), the distances
//! between two points and from a reference's node to a point (`GetVector3DDistance`,
//! `Get3DDistanceToNiNode`), the player's fields of view (`GetPlayerCamFOV`, `GetPackedPlayerFOV`),
//! and the world-to-screen projection with its camera copy (`WorldToScreen`,
//! `JGLegacyWorldToScreen`, `GetCameraTranslation`).

use super::fn_gameplay::GET_3D;
use super::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::commands::{arg_in_buffer, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (CLAMP, clamp, None),
    (REMAP, remap, None),
    (LERP, lerp, None),
    (SIGN, sign, None),
    (GET_RGB_COLOR, get_rgb_color, None),
    (HSV_TO_RGB, hsv_to_rgb, None),
    (RGB_TO_HSV, rgb_to_hsv, None),
    (GET_VECTOR_3D_DISTANCE, get_vector_3d_distance, None),
    (GET_PLAYER_CAM_FOV, get_player_cam_fov, None),
    (GET_PACKED_PLAYER_FOV, get_packed_player_fov, None),
    (WORLD_TO_SCREEN, world_to_screen, None),
    (GET_3D_DISTANCE_TO_NI_NODE, get_3d_distance_to_ni_node, None),
    (GET_CAMERA_TRANSLATION, get_camera_translation, None),
];

// The opcodes (`JG/JohnnyGuitarNVSE.cpp`'s `RegisterCommands` order from 0x3100; each pinned to
// its slot's name by a test).
pub(crate) const GET_3D_DISTANCE_TO_NI_NODE: u32 = 0x3143;
pub(crate) const GET_VECTOR_3D_DISTANCE: u32 = 0x3145;
pub(crate) const CLAMP: u32 = 0x3155;
pub(crate) const REMAP: u32 = 0x3156;
pub(crate) const LERP: u32 = 0x3157;
pub(crate) const SIGN: u32 = 0x315a;
pub(crate) const GET_CAMERA_TRANSLATION: u32 = 0x3186;
pub(crate) const WORLD_TO_SCREEN: u32 = 0x31a0;
pub(crate) const RGB_TO_HSV: u32 = 0x31ad;
pub(crate) const HSV_TO_RGB: u32 = 0x31ae;
pub(crate) const GET_RGB_COLOR: u32 = 0x31be;
pub(crate) const GET_PACKED_PLAYER_FOV: u32 = 0x31e9;
pub(crate) const GET_PLAYER_CAM_FOV: u32 = 0x31ec;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp: Cmd_Clamp_Execute.
/// The value, or the lower bound below it, or the upper bound above it (floats). A failed read
/// leaves the result as it was (5.28 does not zero it, here and in `Remap` and `Lerp`).
fn clamp(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if read.ok {
        let (value, min, max) = (read.float(0, 0.0), read.float(1, 0.0), read.float(2, 0.0));
        let r = if value < min {
            min
        } else if value > max {
            max
        } else {
            value
        };
        a.set_result(e, f64::from(r));
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp: Cmd_Remap_Execute.
/// `(value - minA) / (maxA - minA) * (maxB - minB) + minB`, in floats.
fn remap(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if read.ok {
        let v: [f32; 5] = std::array::from_fn(|i| read.float(i, 0.0));
        let r = (v[0] - v[1]) / (v[2] - v[1]) * (v[4] - v[3]) + v[3];
        a.set_result(e, f64::from(r));
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp: Cmd_Lerp_Execute.
/// `(1 - t) * start + t * end`, in floats.
fn lerp(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if read.ok {
        let (start, end, t) = (read.float(0, 0.0), read.float(1, 0.0), read.float(2, 0.0));
        a.set_result(e, f64::from((1.0 - t) * start + t * end));
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp: Cmd_Sign_Execute.
/// 1 for a positive value, -1 for a negative one, 0 for zero (or a NaN: neither compare holds,
/// and `value != 0` does, so `value > 0 ? 1 : -1` gives -1).
fn sign(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        let value = read.float(0, 0.0);
        if value != 0.0 {
            a.set_result(e, if value > 0.0 { 1.0 } else { -1.0 });
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_GetRGBColor_Execute.
/// Three components of 0 to 255 packed as `0xRRGGBB` (any above 255: 0), echoed `0x%X` in the
/// console.
fn get_rgb_color(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (r, g, b) = (read.int(0, 0), read.int(1, 0), read.int(2, 0));
    if read.ok && r <= 0xff && g <= 0xff && b <= 0xff {
        let packed = (r << 16) + (g << 8) + b;
        a.set_result(e, f64::from(packed));
        console_echo(e, "0x%X", &[packed]);
    }
    handled(true)
}

/// A script variable's value (`ScriptVar::data`, the double at +8).
fn var(e: &Engine, local: u32) -> f64 {
    e.mem.f64(local + 8)
}

fn set_var(e: &mut Engine, local: u32, value: f64) {
    e.mem.set_f64(local + 8, value);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_HSVtoRGB_Execute.
/// Hue (degrees), saturation and value (0 to 1) from three variables into red, green and blue
/// (0 to 255, rounded half away from zero) in three more; the result 0.
fn hsv_to_rgb(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let locals: [u32; 6] = std::array::from_fn(|i| read.local(i));
    let (h, s, v) = (var(e, locals[0]), var(e, locals[1]), var(e, locals[2]));
    let (r, g, b) = if s <= 0.0 {
        (v, v, v)
    } else {
        let mut hh = h;
        if hh >= 360.0 {
            hh = 0.0;
        }
        hh /= 60.0;
        // `(long)hh`: truncation toward zero (a hue of -60 or less gives a negative sector: the
        // default). A NaN, like a value past the integers, converts to MSVC's 0x80000000, also the
        // default (Rust's `as` gives 0 for a NaN and already saturates the rest to the default).
        let i = if hh.is_nan() { i32::MIN } else { hh as i32 };
        let ff = hh - f64::from(i);
        let p = v * (1.0 - s);
        let q = v * (1.0 - (s * ff));
        let t = v * (1.0 - (s * (1.0 - ff)));
        match i {
            0 => (v, t, p),
            1 => (q, v, p),
            2 => (p, v, t),
            3 => (p, q, v),
            4 => (t, p, v),
            _ => (v, p, q),
        }
    };
    set_var(e, locals[3], (r * 255.0).round());
    set_var(e, locals[4], (g * 255.0).round());
    set_var(e, locals[5], (b * 255.0).round());
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_RGBtoHSV_Execute.
/// Red, green and blue (0 to 255) from three variables into hue (degrees), saturation and value
/// (0 to 1) in three more; the result 0.
fn rgb_to_hsv(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let locals: [u32; 6] = std::array::from_fn(|i| read.local(i));
    let r = var(e, locals[0]) / 255.0;
    let g = var(e, locals[1]) / 255.0;
    let b = var(e, locals[2]) / 255.0;
    let min = if r < g { r } else { g };
    let min = if min < b { min } else { b };
    let max = if r > g { r } else { g };
    let max = if max > b { max } else { b };
    let v = max;
    let delta = max - min;
    // JG's `if (max > 0.0)`, else 0 and 0: a NaN maximum (a NaN blue) takes the else too.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    let (h, s) = if delta < 0.00001 || !(max > 0.0) {
        (0.0, 0.0)
    } else {
        let s = delta / max;
        let mut h = if r >= max {
            (g - b) / delta
        } else if g >= max {
            2.0 + (b - r) / delta
        } else {
            4.0 + (r - g) / delta
        };
        h *= 60.0;
        if h < 0.0 {
            h += 360.0;
        }
        (h, s)
    };
    set_var(e, locals[3], h);
    set_var(e, locals[4], s);
    set_var(e, locals[5], v);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_GetVector3DDistance_Execute.
/// The distance between two points ([`point_distance`]), echoed `Get3DDistance >> %f` in the
/// console.
fn get_vector_3d_distance(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        let p: [f32; 6] = std::array::from_fn(|i| read.float(i, 0.0));
        let distance = point_distance([p[0], p[1], p[2]], [p[3], p[4], p[5]]);
        a.set_result(e, f64::from(distance));
        console_echo(e, "Get3DDistance >> %f", &args![f64::from(distance)]);
    }
    handled(true)
}

/// `NiNodeComputeDistance` (5.28's `JG/internal/netimmerse.cpp`): single floats (SSE), the
/// differences squared, summed x, y, then z, and the sum's square root.
fn point_distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (dx, dy, dz) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// `NiGlobalStringTable::AddString` (`00A5B690`, `cdecl`: the text; a fixed string),
/// `~NiFixedString` (`004381B0`, `thiscall`: the fixed string's address) and
/// `BSUtilities::GetObjectByName` (`00C4B470`, `cdecl`: the root, the fixed string's address, 1);
/// `NiAVObject::m_kWorld.m_kTranslate` (+0x8C).
const ADD_STRING: u32 = 0x00a5_b690;
const RELEASE_STRING: u32 = 0x0043_81b0;
const OBJECT_BY_NAME: u32 = 0x00c4_b470;
const WORLD_TRANSLATE: u32 = 0x8c;

/// JohnnyGuitar's `MAX_PATH` buffer for a node's name, and its `VAR_NAME_SIZE` buffer for a
/// variable's.
const NODE_NAME_SIZE: usize = 260;
const VAR_NAME_SIZE: usize = 64;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.cpp:
// TESObjectREFR::GetNiBlock.
/// The block named `name` under the reference's 3D (`Get3D`): `BSUtilities::GetObjectByName` with
/// a fixed string of the name made for the call and released after it.
fn ni_block(e: &mut Engine, refr: u32, name: &[u8]) -> u32 {
    let root = e.vcall(refr, GET_3D, &args![]).u32();
    let size = (name.len() as u32 + 1).next_multiple_of(4) + 4;
    e.with_stack(size, |e, at| {
        let (fixed, text) = (at.addr(), at.addr() + 4);
        e.mem.write(text, name);
        e.mem.set_u8(text + name.len() as u32, 0);
        let handle = e.call(ADD_STRING, &args![text]).u32();
        e.mem.set_u32(fixed, handle);
        let block = e.call(OBJECT_BY_NAME, &args![root, fixed, 1u32]).u32();
        e.call(RELEASE_STRING, &args![fixed]);
        block
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_Get3DDistanceToNiNode_Execute.
/// The distance ([`point_distance`]) from the calling reference's node of the name given
/// ([`ni_block`]) to the point given, echoed `Get3DDistanceToNiNode >> %f` in the console. No
/// such node, or a failed read: 0.
fn get_3d_distance_to_ni_node(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    if a.this_obj == 0 {
        return handled(true);
    }
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let name = arg_in_buffer(e, &read, 0, NODE_NAME_SIZE, "Get3DDistanceToNiNode");
    let point = [read.float(1, 0.0), read.float(2, 0.0), read.float(3, 0.0)];
    let node = ni_block(e, a.this_obj, &name);
    if node == 0 {
        return handled(true);
    }
    let at = std::array::from_fn(|i| e.mem.f32(node + WORLD_TRANSLATE + 4 * i as u32));
    let distance = f64::from(point_distance(at, point));
    a.set_result(e, distance);
    console_echo(e, "Get3DDistanceToNiNode >> %f", &args![distance]);
    handled(true)
}

// ---- the fields of view ----

/// The player (`PlayerCharacter::GetSingleton`, `*011DEA3C`) and its fields `worldFOV` (+0x670)
/// and `firstPersonFOV` (+0x674); the world scene graph (`TESMain::GetWorldSceneGraph`,
/// `*011DEB7C`) and its `fCurrentFOV` (+0xBC). JG reads the fields directly; the exe's own getters
/// (`GetWorldFOV` `00710AB0`, `Get1stPersonFOV` `00874900`, `BSSceneGraph::GetCameraFOV`
/// `0099E040`) read the same ones.
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_WORLD_FOV: u32 = 0x670;
const PLAYER_FIRST_PERSON_FOV: u32 = 0x674;
const WORLD_SCENE_GRAPH: u32 = 0x011d_eb7c;
const GRAPH_CURRENT_FOV: u32 = 0xbc;

/// The player's field of view at `field` (+0x670 or +0x674).
fn player_fov(e: &Engine, player: u32, field: u32) -> f64 {
    f64::from(e.mem.f32(player + field))
}

/// The world scene graph's `fCurrentFOV`; 0 without a scene graph.
fn current_fov(e: &Engine) -> f64 {
    let graph = e.mem.u32(WORLD_SCENE_GRAPH);
    if graph == 0 {
        0.0
    } else {
        f64::from(e.mem.f32(graph + GRAPH_CURRENT_FOV))
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_GetPlayerCamFOV (the execute's helper).
/// `kind` (JG's `uint32_t`, so a negative integer is above 1): 0 the player's world field of view,
/// 1 its first-person one, 2 or more the world scene graph's (0 without a scene graph). No player:
/// the result is not written.
fn player_cam_fov(e: &mut Engine, kind: u32, result: u32) {
    let player = e.mem.u32(PLAYER);
    if player == 0 {
        return;
    }
    let v = match kind {
        0 => player_fov(e, player, PLAYER_WORLD_FOV),
        1 => player_fov(e, player, PLAYER_FIRST_PERSON_FOV),
        _ => current_fov(e),
    };
    e.mem.set_f64(result, v);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_GetPlayerCamFOV_Execute.
/// The result 0, then the field of view the integer read names ([`player_cam_fov`]); a failed
/// read leaves the 0.
fn get_player_cam_fov(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        player_cam_fov(e, read.int(0, 0), a.result);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_GetPackedPlayerFOV_Execute.
/// The first-person field of view into the first variable, the world one into the second (JG's
/// `worldOut` and `firstPersonOut`, named the other way round) and the world scene graph's (0
/// without one) into a third when given; the result 1. A failed read or no player: 0, nothing
/// written.
fn get_packed_player_fov(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let player = e.mem.u32(PLAYER);
    if !read.ok || player == 0 {
        return handled(true);
    }
    let (first, world, current) = (read.local(0), read.local(1), read.local(2));
    a.set_result(e, 1.0);
    let v = player_fov(e, player, PLAYER_FIRST_PERSON_FOV);
    set_var(e, first, v);
    let v = player_fov(e, player, PLAYER_WORLD_FOV);
    set_var(e, world, v);
    if current != 0 {
        let v = current_fov(e);
        set_var(e, current, v);
    }
    handled(true)
}

// ---- the projection ----

/// `TESObjectREFR::GetPosition`: the reference's position (+0x30, three floats).
const REF_POSITION: u32 = 0x30;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_WorldToScreen_Execute.
/// The point (plus the reference's position when one is given) projected with the camera copy
/// ([`crate::world_to_screen`]): 1 when on screen, else 0; the projected x, y, z into the three
/// variables either way. A failed read writes nothing.
fn world_to_screen(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let outs = [read.local(0), read.local(1), read.local(2)];
    let mut p = [read.float(3, 0.0), read.float(4, 0.0), read.float(5, 0.0)];
    let handling = read.int(6, 0) as i32;
    let reference = read.form(7);
    if reference != 0 {
        for (i, v) in p.iter_mut().enumerate() {
            *v += e.mem.f32(reference + REF_POSITION + 4 * i as u32);
        }
    }
    let camera = crate::world_to_screen::camera(e);
    let (on, out) = crate::world_to_screen::project(
        &camera,
        p,
        handling,
        crate::world_to_screen::ZERO_TOLERANCE,
    );
    a.set_result(e, if on { 1.0 } else { 0.0 });
    for (local, v) in outs.into_iter().zip(out) {
        set_var(e, local, f64::from(v));
    }
    handled(true)
}

/// `Script::varList` (+0x4C, a `tList<VariableInfo>` whose first node is inline); a
/// `VariableInfo`'s id (+0) and name (+0x18, a `BSString`: its text, then its 16-bit length,
/// 0xFFFF for "count it").
const SCRIPT_VARS: u32 = 0x4c;
const VAR_NAME: u32 = 0x18;

/// A `BSString`'s text (`BSStringT::GetLength` long).
fn bs_string(e: &Engine, at: u32) -> Vec<u8> {
    let text = e.mem.u32(at);
    match e.mem.u16(at + 4) {
        0xffff => e.mem.cstr(text),
        0 => Vec::new(),
        len => e.mem.bytes(text, u32::from(len)),
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/misc/misc.cpp: setVarByName.
/// The first variable of the script's list named exactly `name` that the event list holds gets
/// `value`; one it does not hold is passed over for a later one of the same name.
fn set_var_by_name(e: &mut Engine, a: &CommandArgs, name: &[u8], value: f32) {
    let mut node = a.script + SCRIPT_VARS;
    let mut walked = 0;
    while node != 0 && nvse::invref::list_step(e, &mut walked) {
        let info = e.mem.u32(node);
        if info != 0 && bs_string(e, info + VAR_NAME) == name {
            let local = nvse::args::event_list_variable(e, a.event_list, e.mem.u32(info));
            if local != 0 {
                set_var(e, local, f64::from(value));
                return;
            }
        }
        node = e.mem.u32(node + 4);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_math.cpp:
// Cmd_GetCameraTranslation_Execute.
/// The camera copy's position ([`crate::world_to_screen`]) into the three variables named: its
/// local translation with the integer not 0, else its world one ([`set_var_by_name`]). The result
/// 0; a failed read writes nothing.
fn get_camera_translation(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let names: [Vec<u8>; 3] =
        std::array::from_fn(|i| arg_in_buffer(e, &read, i, VAR_NAME_SIZE, "GetCameraTranslation"));
    let camera = crate::world_to_screen::camera(e);
    let position = if read.int(3, 0) != 0 {
        camera.local
    } else {
        camera.world
    };
    for (name, v) in names.iter().zip(position) {
        set_var_by_name(e, &a, name, v);
    }
    handled(true)
}

#[cfg(test)]
#[path = "fn_math_tests.rs"]
mod tests;
