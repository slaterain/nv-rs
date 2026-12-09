//! Tests of `fn_math`'s commands, called through their records as `EvaluateLine` calls them.

use super::*;
use crate::test_support::*;
use crate::world_to_screen;

fn result(e: &mut Engine, opcode: u32, args: &[Vec<u8>]) -> f64 {
    let (ok, r) = call(e, opcode, args);
    assert_eq!(ok, 1);
    r
}

/// Clamp, Remap, Lerp and Sign in floats, as JohnnyGuitar computes them.
#[test]
fn the_arithmetic_commands() {
    let mut e = engine(true);
    assert_eq!(result(&mut e, CLAMP, &[num(5.0), num(0.0), num(2.0)]), 2.0);
    assert_eq!(result(&mut e, CLAMP, &[num(-1.0), num(0.0), num(2.0)]), 0.0);
    assert_eq!(result(&mut e, CLAMP, &[num(1.5), num(0.0), num(2.0)]), 1.5);
    assert_eq!(
        result(
            &mut e,
            REMAP,
            &[num(5.0), num(0.0), num(10.0), num(100.0), num(200.0)]
        ),
        150.0
    );
    // In floats: (1 - 0.1) * 0 + 0.1 * 1 rounds as an f32 does.
    let lerp = result(&mut e, LERP, &[num(0.0), num(1.0), num(0.1)]);
    assert_eq!(lerp, f64::from((1.0f32 - 0.1f32) * 0.0 + 0.1f32 * 1.0));
    assert_eq!(result(&mut e, SIGN, &[num(-3.0)]), -1.0);
    assert_eq!(result(&mut e, SIGN, &[num(3.0)]), 1.0);
    assert_eq!(result(&mut e, SIGN, &[num(0.0)]), 0.0);
}

/// GetRGBColor packs three components of at most 255; one above gives 0.
#[test]
fn rgb_color_packs_three_components() {
    let mut e = engine(true);
    assert_eq!(
        result(&mut e, GET_RGB_COLOR, &[int(0x12), int(0x34), int(0x56)]),
        f64::from(0x0012_3456u32)
    );
    assert_eq!(
        result(&mut e, GET_RGB_COLOR, &[int(256), int(0), int(0)]),
        0.0
    );
}

/// The projection: a point straight ahead lands in the middle; one behind is pulled to the edge
/// (0 and 1 for the square), and the answer is 0.
#[test]
fn a_point_is_projected_with_the_camera_copy() {
    // Camera looking down +y: x to the right, z up, w = y.
    let c = world_to_screen::CameraParams {
        world_to_cam: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
        ],
        port: [0.0, 1.0, 1.0, 0.0],
        ..Default::default()
    };
    let (on, p) =
        world_to_screen::project(&c, [0.0, 10.0, 0.0], 0, world_to_screen::ZERO_TOLERANCE);
    assert!(on);
    assert_eq!((p[0], p[1]), (0.5, 0.5));
    let (on, p) =
        world_to_screen::project(&c, [0.0, -10.0, 1.0], 0, world_to_screen::ZERO_TOLERANCE);
    assert!(!on);
    assert!((0.0..=1.0).contains(&p[0]) && (0.0..=1.0).contains(&p[1]));
}

/// The screen's y runs down from the viewport's top (JG's `fBy = m_kPort.t - fBy`): a point above
/// and right of the middle, 4 ahead, lands at x 0.625 and y 0.25 (not 0.75), depth 1, on screen.
#[test]
fn a_point_above_the_middle_is_projected_higher() {
    let c = world_to_screen::CameraParams {
        world_to_cam: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
        ],
        port: [0.0, 1.0, 1.0, 0.0],
        ..Default::default()
    };
    let (on, p) = world_to_screen::project(&c, [1.0, 4.0, 2.0], 0, world_to_screen::ZERO_TOLERANCE);
    assert!(on);
    assert_eq!(p, [0.625, 0.25, 1.0]);
}

/// Not installed: no command has a handler (as without the DLL).
#[test]
fn not_installed_nothing_answers() {
    let e = engine(false);
    assert!(e.script_tables().max_opcode <= LERP);
}

/// The world scene graph (its camera returned) and the player at a world field of view of 75,
/// for the seam at the end of `SetCameraFOV`; the camera at world position (1, 2, 3) with a
/// viewport of (0, 1, 1, 0).
fn world_camera(e: &mut Engine) -> u32 {
    let graph = e.mem.alloc(0x100);
    let camera = e.mem.alloc(0x120);
    e.mem.set_u32(graph + 0xac, camera);
    e.register_double(0x0045_c670, move |_, _| graph.into_ret());
    let player = e.mem.alloc(0x700);
    e.mem.set_f32(player + 0x670, 75.0);
    if !e.mem.is_mapped(0x011d_ea3c) {
        e.map(0x011d_e000, 0x1000);
    }
    e.mem.set_u32(0x011d_ea3c, player);
    e.register(0x0071_0ab0, |e, a| e.mem.f32(a[0] + 0x670).into_ret());
    // The camera: world position (1, 2, 3), a viewport of (0, 1, 1, 0).
    e.mem.set_f32(camera + 0x68 + 0x24, 1.0);
    e.mem.set_f32(camera + 0x68 + 0x28, 2.0);
    e.mem.set_f32(camera + 0x68 + 0x2c, 3.0);
    e.mem.set_f32(camera + 0x104, 1.0);
    e.mem.set_f32(camera + 0x108, 1.0);
    camera
}

/// The camera copy at the end of `SetCameraFOV`: taken only for the world scene graph's camera at
/// the player's world field of view; WorldToScreen then projects with it.
#[test]
fn the_camera_is_copied_for_the_world_camera_only() {
    let mut e = engine(true);
    let camera = world_camera(&mut e);
    // Another field of view: no copy.
    e.site(0x00c5_244a, &[camera, 90.0f32.to_bits()]);
    assert_eq!(
        world_to_screen::camera(&mut e),
        world_to_screen::CameraParams::default()
    );
    // Another camera: no copy.
    let other = e.mem.alloc(0x120);
    e.site(0x00c5_244a, &[other, 75.0f32.to_bits()]);
    assert_eq!(
        world_to_screen::camera(&mut e),
        world_to_screen::CameraParams::default()
    );
    e.site(0x00c5_244a, &[camera, 75.0f32.to_bits()]);
    let copy = world_to_screen::camera(&mut e);
    assert_eq!(copy.world, [1.0, 2.0, 3.0]);
    assert_eq!(copy.port, [0.0, 1.0, 1.0, 0.0]);
}

/// Real threads: the copy is made at the install, so a thread's engine (made from main's
/// afterwards) reads the copy the seam took on main, not a zero camera of its own.
#[test]
fn a_threads_engine_shares_the_camera_copy() {
    let mut e = engine(true);
    let mut thread = Engine::new();
    e.share_slots_for_test(&mut thread);
    let camera = world_camera(&mut e);
    e.site(0x00c5_244a, &[camera, 75.0f32.to_bits()]);
    let copy = world_to_screen::camera(&mut thread);
    assert_eq!(copy.world, [1.0, 2.0, 3.0]);
    assert_eq!(copy, world_to_screen::camera(&mut e));
}

/// WorldToScreen through its record, with the camera copied through the seam (looking down +y:
/// x to the right, z up, w = y): x, y and z go into the three variables, the point is the three
/// floats plus the reference's position, the seventh argument is the mode. On screen: 1 and
/// JG's `WorldToScreenPoint3` point (0.625, 0.25, 1); behind: 0, the point as projected for mode
/// 2, pulled to the square's or the circle's edge for modes 0 and 1.
#[test]
fn world_to_screen_through_its_record() {
    let mut e = engine(true);
    let camera = world_camera(&mut e);
    let rows = [
        [1.0f32, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
    ];
    for (r, row) in rows.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            e.mem
                .set_f32(camera + 0x9c + 16 * r as u32 + 4 * c as u32, *v);
        }
    }
    e.site(0x00c5_244a, &[camera, 75.0f32.to_bits()]);
    let copy = world_to_screen::camera(&mut e);
    // A reference (type 0x3A) at (1, 2, 1).
    let reference = e.mem.alloc(0x40);
    e.mem.set_u8(reference + 4, 0x3a);
    for (i, v) in [1.0f32, 2.0, 1.0].into_iter().enumerate() {
        e.mem
            .set_f32(reference + world_to_screen::REF_POSITION + 4 * i as u32, v);
    }
    script_ref(&mut e, 1, reference);
    let mut call_it = |p: [f64; 3], mode: i32, with_reference: bool| {
        set_locals(&mut e, 3);
        let mut args = vec![local_arg(1), local_arg(2), local_arg(3)];
        args.extend(p.map(num));
        args.push(int(mode));
        if with_reference {
            args.push(form_arg(1));
        }
        let r = result(&mut e, WORLD_TO_SCREEN, &args);
        (
            r,
            [local_value(&e, 1), local_value(&e, 2), local_value(&e, 3)],
        )
    };
    // (0, 2, 1) plus the reference: (1, 4, 2), on screen.
    assert_eq!(call_it([0.0, 2.0, 1.0], 0, true), (1.0, [0.625, 0.25, 1.0]));
    // Without the reference: (0, 2, 1) itself.
    assert_eq!(call_it([0.0, 2.0, 1.0], 0, false), (1.0, [0.5, 0.25, 1.0]));
    // Behind: mode 2 leaves the point as projected (in the viewport, but behind: 0).
    assert_eq!(
        call_it([1.0, -4.0, 2.0], 2, false),
        (0.0, [0.625, 0.25, 1.0])
    );
    let mut edges = Vec::new();
    for mode in [0, 1] {
        let (on, p) = world_to_screen::project(
            &copy,
            [1.0, -4.0, 2.0],
            mode,
            world_to_screen::ZERO_TOLERANCE,
        );
        assert!(!on);
        let expected = (0.0, p.map(f64::from));
        assert_eq!(call_it([1.0, -4.0, 2.0], mode, false), expected);
        edges.push(expected.1);
    }
    // The square's edge (y at 0) and the circle's differ, and both differ from mode 2's.
    assert_eq!(edges[0][1], 0.0);
    assert!(edges[0] != edges[1] && edges[1] != [0.625, 0.25, 1.0]);
}

/// The opcodes of the commands built here are their 5.28 slots' (`JG/JohnnyGuitarNVSE.cpp`'s
/// `RegisterCommands` order from 0x3100).
#[test]
fn the_opcodes_are_the_slots() {
    for (opcode, name) in [
        (GET_VECTOR_3D_DISTANCE, "GetVector3DDistance"),
        (CLAMP, "Clamp"),
        (REMAP, "Remap"),
        (LERP, "Lerp"),
        (SIGN, "Sign"),
        (WORLD_TO_SCREEN, "WorldToScreen"),
        (RGB_TO_HSV, "RGBtoHSV"),
        (HSV_TO_RGB, "HSVtoRGB"),
        (GET_RGB_COLOR, "GetRGBColor"),
        (GET_PACKED_PLAYER_FOV, "GetPackedPlayerFOV"),
        (GET_PLAYER_CAM_FOV, "GetPlayerCamFOV"),
        (GET_3D_DISTANCE_TO_NI_NODE, "Get3DDistanceToNiNode"),
        (GET_CAMERA_TRANSLATION, "GetCameraTranslation"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// An argument the reader refuses: a global by script reference 0 (none), so the read fails.
fn unreadable() -> Vec<u8> {
    vec![b'G', 0, 0]
}

/// A player with different fields of view at +0x670 (world, 75), +0x674 (first person, 55) and
/// a world scene graph at +0xBC (90): the player and the scene graph returned.
fn fov_engine() -> (Engine, u32, u32) {
    let mut e = engine(true);
    if !e.mem.is_mapped(PLAYER) {
        e.map(PLAYER & !0xfff, 0x1000);
    }
    let player = e.mem.alloc(0x700);
    e.mem.set_f32(player + PLAYER_WORLD_FOV, 75.0);
    e.mem.set_f32(player + PLAYER_FIRST_PERSON_FOV, 55.0);
    let graph = e.mem.alloc(0x100);
    e.mem.set_f32(graph + GRAPH_CURRENT_FOV, 90.0);
    e.mem.set_u32(PLAYER, player);
    e.mem.set_u32(WORLD_SCENE_GRAPH, graph);
    (e, player, graph)
}

/// GetPlayerCamFOV as 5.28 answers it: 0 the world field of view (+0x670), 1 the first-person one
/// (+0x674), 2 and up (a negative integer too: JG's `uint32_t`) the world scene graph's (+0xBC),
/// 0 without a scene graph; no player, or a failed read, 0.
#[test]
fn player_cam_fov_is_the_528_field() {
    let (mut e, _, graph) = fov_engine();
    assert_eq!(result(&mut e, GET_PLAYER_CAM_FOV, &[int(0)]), 75.0);
    assert_eq!(result(&mut e, GET_PLAYER_CAM_FOV, &[int(1)]), 55.0);
    assert_eq!(result(&mut e, GET_PLAYER_CAM_FOV, &[int(2)]), 90.0);
    assert_eq!(result(&mut e, GET_PLAYER_CAM_FOV, &[int(7)]), 90.0);
    assert_eq!(result(&mut e, GET_PLAYER_CAM_FOV, &[int(-1)]), 90.0);
    // A failed read: 0, not the world field of view of kind 0.
    assert_eq!(result(&mut e, GET_PLAYER_CAM_FOV, &[unreadable()]), 0.0);
    // No scene graph: 0 for 2, the player's fields still for 0 and 1.
    e.mem.set_u32(WORLD_SCENE_GRAPH, 0);
    assert_eq!(result(&mut e, GET_PLAYER_CAM_FOV, &[int(2)]), 0.0);
    assert_eq!(result(&mut e, GET_PLAYER_CAM_FOV, &[int(0)]), 75.0);
    assert_eq!(result(&mut e, GET_PLAYER_CAM_FOV, &[int(1)]), 55.0);
    // No player: 0 for every kind, the scene graph there or not.
    e.mem.set_u32(PLAYER, 0);
    e.mem.set_u32(WORLD_SCENE_GRAPH, graph);
    for kind in [0, 1, 2] {
        assert_eq!(result(&mut e, GET_PLAYER_CAM_FOV, &[int(kind)]), 0.0);
    }
}

/// Script locals 1 to `n` in the call's event list (`LIST` +0xC), each -1, at
/// `LIST + 0x200 + 0x10 * (id - 1)` (the value +8).
fn set_locals(e: &mut Engine, n: u32) {
    let first = LIST + 0x200;
    for i in 0..n {
        let local = first + 0x10 * i;
        e.mem.set_u32(local, i + 1);
        e.mem.set_f64(local + 8, -1.0);
        let node = LIST + 0x100 + 8 * i;
        e.mem.set_u32(node, local);
        e.mem
            .set_u32(node + 4, if i + 1 < n { node + 8 } else { 0 });
    }
    e.mem.set_u32(LIST + 0xc, LIST + 0x100);
}

fn local_value(e: &Engine, id: u32) -> f64 {
    e.mem.f64(LIST + 0x200 + 0x10 * (id - 1) + 8)
}

/// A script local argument (`f` and its id).
fn local_arg(id: u16) -> Vec<u8> {
    let mut b = vec![b'f'];
    b.extend_from_slice(&id.to_le_bytes());
    b
}

/// GetPackedPlayerFOV as 5.28 writes it: the first-person field of view into the first variable,
/// the world one into the second, the scene graph's into the third when given (0 without a scene
/// graph); the result 1. No player or a failed read: 0 and nothing written.
#[test]
fn packed_player_fov_fills_the_variables() {
    let (mut e, _, _) = fov_engine();
    set_locals(&mut e, 3);
    assert_eq!(
        result(
            &mut e,
            GET_PACKED_PLAYER_FOV,
            &[local_arg(1), local_arg(2), local_arg(3)]
        ),
        1.0
    );
    assert_eq!(
        (local_value(&e, 1), local_value(&e, 2), local_value(&e, 3)),
        (55.0, 75.0, 90.0)
    );
    // Two variables: the third is left alone.
    set_locals(&mut e, 3);
    assert_eq!(
        result(&mut e, GET_PACKED_PLAYER_FOV, &[local_arg(1), local_arg(2)]),
        1.0
    );
    assert_eq!(
        (local_value(&e, 1), local_value(&e, 2), local_value(&e, 3)),
        (55.0, 75.0, -1.0)
    );
    // No scene graph: the third variable 0.
    e.mem.set_u32(WORLD_SCENE_GRAPH, 0);
    set_locals(&mut e, 3);
    result(
        &mut e,
        GET_PACKED_PLAYER_FOV,
        &[local_arg(1), local_arg(2), local_arg(3)],
    );
    assert_eq!(local_value(&e, 3), 0.0);
    // No player: 0, nothing written.
    e.mem.set_u32(PLAYER, 0);
    set_locals(&mut e, 3);
    assert_eq!(
        result(
            &mut e,
            GET_PACKED_PLAYER_FOV,
            &[local_arg(1), local_arg(2), local_arg(3)]
        ),
        0.0
    );
    assert_eq!(
        (local_value(&e, 1), local_value(&e, 2), local_value(&e, 3)),
        (-1.0, -1.0, -1.0)
    );
}

/// Calls `opcode` with `before` left in the result (the shared `line` zeroes it): the result after.
fn result_after(e: &mut Engine, opcode: u32, args: &[Vec<u8>], before: f64) -> f64 {
    let words = line(e, opcode, args);
    e.mem.set_f64(RESULT, before);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// A value already in the result: a failed read leaves it for Clamp, Remap and Lerp (5.28 does
/// not zero it there); Sign and GetPlayerCamFOV zero it first, so a failed read, or no player,
/// leaves 0 (5.28's `*result = 0`).
#[test]
fn the_result_is_zeroed_first_only_where_528_does() {
    let (mut e, _, _) = fov_engine();
    let bad = unreadable;
    assert_eq!(
        result_after(&mut e, CLAMP, &[bad(), num(0.0), num(2.0)], 7.5),
        7.5
    );
    assert_eq!(
        result_after(
            &mut e,
            REMAP,
            &[bad(), num(0.0), num(10.0), num(100.0), num(200.0)],
            7.5
        ),
        7.5
    );
    assert_eq!(
        result_after(&mut e, LERP, &[bad(), num(1.0), num(0.1)], 7.5),
        7.5
    );
    assert_eq!(result_after(&mut e, SIGN, &[bad()], 7.5), 0.0);
    assert_eq!(result_after(&mut e, GET_PLAYER_CAM_FOV, &[bad()], 7.5), 0.0);
    // Read: the answer replaces the value.
    assert_eq!(
        result_after(&mut e, CLAMP, &[num(5.0), num(0.0), num(2.0)], 7.5),
        2.0
    );
    assert_eq!(
        result_after(&mut e, GET_PLAYER_CAM_FOV, &[int(1)], 7.5),
        55.0
    );
    // No player: read, but nothing written after the zeroing.
    e.mem.set_u32(PLAYER, 0);
    assert_eq!(
        result_after(&mut e, GET_PLAYER_CAM_FOV, &[int(0)], 7.5),
        0.0
    );
}

/// Script local `id`'s value set.
fn set_local(e: &mut Engine, id: u32, v: f64) {
    e.mem.set_f64(LIST + 0x200 + 0x10 * (id - 1) + 8, v);
}

/// A command of six variables (three in, three out) with `inputs` in the first three: the result
/// (0) checked, the three outputs returned.
fn six_vars(e: &mut Engine, opcode: u32, inputs: [f64; 3]) -> [f64; 3] {
    set_locals(e, 6);
    for (i, v) in inputs.into_iter().enumerate() {
        set_local(e, i as u32 + 1, v);
    }
    let args: Vec<Vec<u8>> = (1..=6).map(local_arg).collect();
    assert_eq!(result(e, opcode, &args), 0.0);
    [local_value(e, 4), local_value(e, 5), local_value(e, 6)]
}

/// HSVtoRGB as 5.28 converts (saturation and value 1 unless given): a hue in each sixth of the
/// circle; 360 the first sixth; -15 the first too (`(long)` truncates toward zero) and -75 the
/// default; no saturation the value's grey; a NaN hue the default sixth (MSVC converts the NaN to
/// 0x80000000), so green is the value less the saturation and blue the NaN.
#[test]
fn hsv_to_rgb_takes_each_sixth() {
    let mut e = engine(true);
    for (hue, rgb) in [
        (15.0, [255.0, 64.0, 0.0]),
        (75.0, [191.0, 255.0, 0.0]),
        (135.0, [0.0, 255.0, 64.0]),
        (195.0, [0.0, 191.0, 255.0]),
        (255.0, [64.0, 0.0, 255.0]),
        (315.0, [255.0, 0.0, 191.0]),
        (360.0, [255.0, 0.0, 0.0]),
        (-15.0, [255.0, -64.0, 0.0]),
        (-75.0, [255.0, 0.0, 319.0]),
    ] {
        assert_eq!(
            six_vars(&mut e, HSV_TO_RGB, [hue, 1.0, 1.0]),
            rgb,
            "hue {hue}"
        );
    }
    assert_eq!(
        six_vars(&mut e, HSV_TO_RGB, [200.0, 0.0, 0.5]),
        [128.0, 128.0, 128.0]
    );
    let [r, g, b] = six_vars(&mut e, HSV_TO_RGB, [f64::NAN, 0.5, 1.0]);
    assert_eq!((r, g), (255.0, 128.0));
    assert!(b.is_nan());
}

/// RGBtoHSV as 5.28 converts: grey (no spread) hue and saturation 0 with the value; a maximum not
/// above 0 the same; red, green or blue the largest each its own hue; a NaN blue (so a NaN
/// maximum and spread) 0 and 0 with the NaN value, by 5.28's `max > 0.0` test.
#[test]
fn rgb_to_hsv_takes_each_branch() {
    let mut e = engine(true);
    let fifth = 51.0 / 255.0;
    assert_eq!(
        six_vars(&mut e, RGB_TO_HSV, [100.0, 100.0, 100.0]),
        [0.0, 0.0, 100.0 / 255.0]
    );
    assert_eq!(
        six_vars(&mut e, RGB_TO_HSV, [-255.0, -510.0, -255.0]),
        [0.0, 0.0, -1.0]
    );
    assert_eq!(
        six_vars(&mut e, RGB_TO_HSV, [255.0, 0.0, 51.0]),
        [(0.0 - fifth) * 60.0 + 360.0, 1.0, 1.0]
    );
    assert_eq!(
        six_vars(&mut e, RGB_TO_HSV, [0.0, 255.0, 51.0]),
        [(2.0 + fifth) * 60.0, 1.0, 1.0]
    );
    assert_eq!(
        six_vars(&mut e, RGB_TO_HSV, [51.0, 0.0, 255.0]),
        [(4.0 + fifth) * 60.0, 1.0, 1.0]
    );
    let [h, s, v] = six_vars(&mut e, RGB_TO_HSV, [255.0, 0.0, f64::NAN]);
    assert_eq!((h, s), (0.0, 0.0));
    assert!(v.is_nan());
}

/// Calls `opcode` with `this` as the calling reference: the result.
fn result_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> f64 {
    let mut words = line(e, opcode, args);
    words[2] = this;
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// The stand-in of a reference's `Get3D` (vtable +0x1D0).
const GET_3D_FN: u32 = 0x0f20_0000;

/// A reference whose 3D holds a node named `Bip01 L Clavicle` at world position (1, 2, 3), with
/// the string table, the lookup and the release stood in: the reference and the fixed strings
/// released.
fn clavicle(e: &mut Engine) -> (u32, std::rc::Rc<std::cell::RefCell<Vec<u32>>>) {
    let root = e.mem.alloc(0x100);
    let node = e.mem.alloc(0x100);
    for (i, v) in [1.0f32, 2.0, 3.0].into_iter().enumerate() {
        e.mem.set_f32(node + WORLD_TRANSLATE + 4 * i as u32, v);
    }
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + GET_3D, GET_3D_FN);
    let refr = e.mem.alloc(0x100);
    e.mem.set_u32(refr, vtable);
    e.register_double(GET_3D_FN, move |_, _| root.into_ret());
    e.register_double(ADD_STRING, |e, a| {
        let text = e.mem.cstr(a[0]);
        let handle = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(handle, &text);
        handle.into_ret()
    });
    e.register_double(OBJECT_BY_NAME, move |e, a| {
        let name = e.mem.cstr(e.mem.u32(a[1]));
        let found = a[0] == root && a[2] == 1 && name == b"Bip01 L Clavicle";
        (if found { node } else { 0 }).into_ret()
    });
    let released = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let log = released.clone();
    e.register_double(RELEASE_STRING, move |e, a| {
        log.borrow_mut().push(e.mem.u32(a[0]));
        Ret::default()
    });
    (refr, released)
}

/// Get3DDistanceToNiNode (as `Player.Get3DDistanceToNiNode "Bip01 L Clavicle" xmI xmJ xmK`): the
/// distance from the named node's world position to the point, the name's fixed string released
/// after the lookup; a name the 3D does not hold answers 0.
#[test]
fn the_distance_to_a_named_node() {
    let mut e = engine(true);
    let (refr, released) = clavicle(&mut e);
    let point = [num(4.0), num(6.0), num(3.0)];
    let args = |name: &[u8]| [vec![s(name)], point.to_vec()].concat();
    let opcode = GET_3D_DISTANCE_TO_NI_NODE;
    assert_eq!(
        result_on(&mut e, opcode, refr, &args(b"Bip01 L Clavicle")),
        5.0
    );
    assert_eq!(released.borrow().len(), 1);
    assert_eq!(e.mem.cstr(released.borrow()[0]), b"Bip01 L Clavicle");
    assert_eq!(result_on(&mut e, opcode, refr, &args(b"Bip01 Head")), 0.0);
    assert_eq!(released.borrow().len(), 2);
}

/// The script's variables (its list at +0x4C, first node inline), each an id and a name.
fn script_vars(e: &mut Engine, vars: &[(u32, &[u8])]) {
    let mut node = SCRIPT + 0x4c;
    for (i, &(id, name)) in vars.iter().enumerate() {
        let info = e.mem.alloc(0x20);
        e.mem.set_u32(info, id);
        let text = e.mem.alloc(name.len() as u32 + 1);
        e.mem.write(text, name);
        e.mem.set_u32(info + 0x18, text);
        e.mem.set_u16(info + 0x1c, name.len() as u16);
        e.mem.set_u32(node, info);
        let next = if i + 1 < vars.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
}

/// GetCameraTranslation writes the camera copy's world position (or its local one with the
/// integer not 0) into the variables named; a variable of the name that the event list does not
/// hold is passed over for the next one of that name.
#[test]
fn the_camera_position_goes_to_the_named_variables() {
    let mut e = engine(true);
    let camera = world_camera(&mut e);
    for (i, v) in [7.0f32, 8.0, 9.0].into_iter().enumerate() {
        e.mem.set_f32(camera + 0x58 + 4 * i as u32, v);
    }
    e.site(0x00c5_244a, &[camera, 75.0f32.to_bits()]);
    set_locals(&mut e, 3);
    script_vars(
        &mut e,
        &[(9, b"fCamX"), (1, b"fCamX"), (2, b"fCamY"), (3, b"fCamZ")],
    );
    let names = [s(b"fCamX"), s(b"fCamY"), s(b"fCamZ")];
    let args = |local: i32| [names.to_vec(), vec![int(local)]].concat();
    assert_eq!(result(&mut e, GET_CAMERA_TRANSLATION, &args(0)), 0.0);
    let values = |e: &Engine| [local_value(e, 1), local_value(e, 2), local_value(e, 3)];
    assert_eq!(values(&e), [1.0, 2.0, 3.0]);
    result(&mut e, GET_CAMERA_TRANSLATION, &args(1));
    assert_eq!(values(&e), [7.0, 8.0, 9.0]);
}
