//! Tests of the camera override at its four seams, as the free camera and the player's camera ask
//! them over the node's translation and rotation, of its state's setters and of its reset by
//! xNVSE's messages. Expectations from 5.28's `CameraOverride.cpp`.

use super::*;
use crate::systems::test_forms::{class, engine, form};
use nvse::plugins::msg;
use std::cell::RefCell;
use std::rc::Rc;

const TRANSLATES: [SiteSlot; 2] = [UFO_TRANSLATE, TRANSLATE];
const ROTATES: [SiteSlot; 2] = [UFO_ROTATE, ROTATE];
const TRACKED_ID: u32 = 0x0001_2345;
/// The stand-ins of the reference's `Get3D` and `GetPos`.
const GET_3D_FN: u32 = 0x0f20_0000;
const GET_POS_FN: u32 = 0x0f20_0010;

/// JohnnyGuitar installed (or not), with the player in third person (or not).
fn game(installed: bool, third: bool) -> Engine {
    let (mut e, _) = engine(installed);
    if !e.mem.is_mapped(PLAYER) {
        e.map(PLAYER & !0xfff, 0x1000);
    }
    let player = e.mem.alloc(0x700);
    e.mem.set_u8(player + THIRD_PERSON, u8::from(third));
    e.mem.set_u32(PLAYER, player);
    e
}

/// A camera node with a camera as its first child; each one's rotation all 9s.
fn node(e: &mut Engine) -> (u32, u32) {
    let node = e.mem.alloc(0xac);
    let camera = e.mem.alloc(0x114);
    let children = e.mem.alloc(4);
    e.mem.set_u32(children, camera);
    e.mem.set_u32(node + CHILDREN, children);
    e.mem.set_u32(camera + PARENT, node);
    write_matrix(e, node + LOCAL_ROTATE, &[9.0; 9]);
    write_matrix(e, camera + LOCAL_ROTATE, &[9.0; 9]);
    (node, camera)
}

/// A point of three floats.
fn point(e: &mut Engine, p: [f32; 3]) -> u32 {
    let at = e.mem.alloc(0xc);
    for (i, v) in p.iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, *v);
    }
    at
}

fn read_point(e: &Engine, at: u32) -> [f32; 3] {
    std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32))
}

/// A matrix of nine floats.
fn matrix(e: &mut Engine, m: [f32; 9]) -> u32 {
    let at = e.mem.alloc(0x24);
    write_matrix(e, at, &m);
    at
}

/// Not installed: no seam has a handler (the game's own translation and rotation run), even with
/// the overrides set.
#[test]
fn not_installed_no_camera_seam_answers() {
    let mut e = game(false, true);
    override_point(&mut e, true, [1.0, 2.0, 3.0]);
    override_rotation(&mut e, true, AXIS_X, 90.0, 0);
    let (n, _) = node(&mut e);
    let p = point(&mut e, [0.0; 3]);
    for slot in TRANSLATES.iter().chain(&ROTATES) {
        assert!(e.site_owners(slot.addr()).is_empty(), "{:08x}", slot.addr());
        assert_eq!(e.site(slot.addr(), &[n, p]), None);
    }
    assert_eq!(read_point(&e, p), [0.0; 3]);
}

/// The translation: the caller's point is left as it is while the override is off or the player
/// is in first person, and becomes the override's point otherwise; the game's own copy into the
/// node always runs (no answer).
#[test]
fn the_point_is_overridden_in_third_person() {
    let mut e = game(true, true);
    for slot in TRANSLATES {
        assert_eq!(e.site_owners(slot.addr()), vec![Owner::JohnnyGuitar]);
    }
    let (n, _) = node(&mut e);
    for slot in TRANSLATES {
        let p = point(&mut e, [4.0, 5.0, 6.0]);
        assert_eq!(e.site(slot.addr(), &[n, p]), None);
        assert_eq!(read_point(&e, p), [4.0, 5.0, 6.0]);
    }
    override_point(&mut e, true, [1.0, 2.0, 3.0]);
    for slot in TRANSLATES {
        let p = point(&mut e, [4.0, 5.0, 6.0]);
        assert_eq!(e.site(slot.addr(), &[n, p]), None);
        assert_eq!(read_point(&e, p), [1.0, 2.0, 3.0]);
    }
    let mut e = game(true, false);
    override_point(&mut e, true, [1.0, 2.0, 3.0]);
    let (n, _) = node(&mut e);
    let p = point(&mut e, [4.0, 5.0, 6.0]);
    assert_eq!(e.site(TRANSLATE.addr(), &[n, p]), None);
    assert_eq!(read_point(&e, p), [4.0, 5.0, 6.0]);
}

/// The rotation with the override off (or in first person): the camera's own rotation is set to
/// the camera axes, the node's left to the game's own rotation (no answer).
#[test]
fn without_the_override_the_camera_gets_the_camera_axes() {
    for (third, on) in [(true, false), (false, true)] {
        let mut e = game(true, third);
        override_rotation(&mut e, on, AXIS_X, 30.0, 0);
        for slot in ROTATES {
            let (n, camera) = node(&mut e);
            let m = matrix(&mut e, IDENTITY);
            assert_eq!(e.site(slot.addr(), &[n, m]), None);
            assert_eq!(read_matrix(&e, camera + LOCAL_ROTATE), CAMERA_IDENTITY);
            assert_eq!(read_matrix(&e, n + LOCAL_ROTATE), [9.0; 9]);
        }
    }
}

/// Mode -1: the game's rotation becomes the override's (whatever the override's switch and the
/// view), and the game's own rotation runs (no answer); the camera is left alone.
#[test]
fn mode_minus_1_takes_the_games_rotation() {
    let mut e = game(true, true);
    override_rotation(&mut e, true, RESET, 0.0, 0);
    let (n, camera) = node(&mut e);
    let game_rotation = [0.5, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.5];
    let m = matrix(&mut e, game_rotation);
    assert_eq!(e.site(ROTATE.addr(), &[n, m]), None);
    assert_eq!(get(&e).rotation, game_rotation);
    assert_eq!(read_matrix(&e, camera + LOCAL_ROTATE), [9.0; 9]);
}

/// With the override on in third person: the node's rotation is the override's, answered (the
/// game's not set).
#[test]
fn the_override_rotation_is_the_nodes() {
    let mut e = game(true, true);
    override_rotation(&mut e, true, AXIS_Y, 45.0, 0);
    let rotation = get(&e).rotation;
    for slot in ROTATES {
        let (n, camera) = node(&mut e);
        let m = matrix(&mut e, IDENTITY);
        assert!(e.site(slot.addr(), &[n, m]).is_some());
        assert_eq!(read_matrix(&e, n + LOCAL_ROTATE), rotation);
        assert_eq!(read_matrix(&e, camera + LOCAL_ROTATE), [9.0; 9]);
    }
}

/// A `LookAtWorldPoint` call: the camera, its parent then, the point, the up vector.
type Look = (u32, u32, [f32; 3], [f32; 3]);

/// The world: the tracked reference (`GetFormByNumericID` answers it for its id, 0 for any other)
/// with a 3D whose world bound is centred on (1, 2, 3) with the radius `radius`, its position
/// (7, 8, 9); `LookAtWorldPoint` logged and turning the camera's rotation to all 0.25s.
fn tracked(e: &mut Engine, radius: f32) -> (u32, Rc<RefCell<Vec<Look>>>) {
    let vtable = class(e, true, false);
    e.mem.set_u32(vtable + GET_3D, GET_3D_FN);
    e.mem.set_u32(vtable + GET_POS, GET_POS_FN);
    let reference = form(e, vtable, 0x3a, TRACKED_ID);
    e.register_double(FORM_BY_ID, move |_, a| {
        let found = if a[0] == TRACKED_ID { reference } else { 0 };
        found.into_ret()
    });
    let bound = e.mem.alloc(0x10);
    for (i, v) in [1.0f32, 2.0, 3.0, radius].iter().enumerate() {
        e.mem.set_f32(bound + 4 * i as u32, *v);
    }
    let root = e.mem.alloc(0xac);
    e.mem.set_u32(root + WORLD_BOUND, bound);
    e.register_double(GET_3D_FN, move |_, _| root.into_ret());
    let position = point(e, [7.0, 8.0, 9.0]);
    e.register_double(GET_POS_FN, move |_, _| position.into_ret());
    let calls = Rc::new(RefCell::new(Vec::new()));
    let log = calls.clone();
    e.register_double(LOOK_AT_WORLD_POINT, move |e, a| {
        let parent = e.mem.u32(a[0] + PARENT);
        let call = (a[0], parent, read_point(e, a[1]), read_point(e, a[2]));
        log.borrow_mut().push(call);
        write_matrix(e, a[0] + LOCAL_ROTATE, &[0.25; 9]);
        Ret::default()
    });
    (reference, calls)
}

/// Mode -2: the camera, detached for the call, looks at the centre of the reference's world bound
/// (up Z); the node takes the camera's rotation, the camera's becomes the identity and is put back
/// under the node; answered.
#[test]
fn mode_minus_2_keeps_the_camera_on_the_reference() {
    let mut e = game(true, true);
    let (reference, calls) = tracked(&mut e, 50.0);
    override_rotation(&mut e, true, TRACK_TARGET, 0.0, reference);
    assert_eq!(get(&e).track, TRACKED_ID);
    let (n, camera) = node(&mut e);
    let m = matrix(&mut e, IDENTITY);
    assert!(e.site(ROTATE.addr(), &[n, m]).is_some());
    assert_eq!(
        calls.borrow().as_slice(),
        &[(camera, 0, [1.0, 2.0, 3.0], [0.0, 0.0, 1.0])]
    );
    assert_eq!(e.mem.u32(camera + PARENT), n);
    assert_eq!(read_matrix(&e, n + LOCAL_ROTATE), [0.25; 9]);
    assert_eq!(read_matrix(&e, camera + LOCAL_ROTATE), IDENTITY);
}

/// Mode -2 with a world bound of radius 0: the reference's position is the point; with no form
/// for the id, nothing is turned (still answered).
#[test]
fn mode_minus_2_falls_back_to_the_position() {
    let mut e = game(true, true);
    let (reference, calls) = tracked(&mut e, 0.0);
    override_rotation(&mut e, true, TRACK_TARGET, 0.0, reference);
    let (n, _) = node(&mut e);
    let m = matrix(&mut e, IDENTITY);
    assert!(e.site(UFO_ROTATE.addr(), &[n, m]).is_some());
    assert_eq!(calls.borrow()[0].2, [7.0, 8.0, 9.0]);
    lock(&mut e).track = 0x0009_9999;
    let (n, camera) = node(&mut e);
    assert!(e.site(UFO_ROTATE.addr(), &[n, m]).is_some());
    assert_eq!(calls.borrow().len(), 1);
    assert_eq!(read_matrix(&e, n + LOCAL_ROTATE), [9.0; 9]);
    assert_eq!(read_matrix(&e, camera + LOCAL_ROTATE), [9.0; 9]);
}

/// The rotation's modes: 0 puts back the identity, 1 to 3 multiply by a turn about X, Y or Z (in
/// degrees), above 3 leaves it; the reference is taken only when given.
#[test]
fn the_rotation_is_built_by_turns() {
    let mut e = game(true, true);
    override_rotation(&mut e, true, AXIS_Z, 90.0, 0);
    let a = (90.0f64 * 0.017_453_292_52) as f32;
    let z = [a.cos(), a.sin(), 0.0, -a.sin(), a.cos(), 0.0, 0.0, 0.0, 1.0];
    assert_eq!(get(&e).rotation, multiply(&IDENTITY, &z));
    override_rotation(&mut e, true, AXIS_X, 90.0, 0);
    let x = [1.0, 0.0, 0.0, 0.0, a.cos(), a.sin(), 0.0, -a.sin(), a.cos()];
    assert_eq!(get(&e).rotation, multiply(&multiply(&IDENTITY, &z), &x));
    let before = get(&e).rotation;
    override_rotation(&mut e, false, 7, 90.0, 0);
    assert_eq!(get(&e).rotation, before);
    assert_eq!(get(&e).axis, 7);
    assert!(!get(&e).rotate);
    override_rotation(&mut e, true, NONE, 90.0, 0);
    assert_eq!(get(&e).rotation, IDENTITY);
    assert_eq!(get(&e).track, 0);
}

/// The matrix product is rows by columns.
#[test]
fn the_product_is_rows_by_columns() {
    let a = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
    let b = [9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0];
    assert_eq!(
        multiply(&a, &b),
        [30.0, 24.0, 18.0, 84.0, 69.0, 54.0, 138.0, 114.0, 90.0]
    );
}

/// A new game and a load about to start turn both overrides off and put back the point and the
/// rotation; the mode and the reference are kept.
#[test]
fn a_new_game_or_a_load_resets_the_overrides() {
    for kind in [msg::NEW_GAME, msg::PRE_LOAD_GAME] {
        let mut e = game(true, true);
        let reference = form(&mut e, 0, 0x3a, TRACKED_ID);
        override_point(&mut e, true, [1.0, 2.0, 3.0]);
        override_rotation(&mut e, true, AXIS_Z, 90.0, reference);
        crate::systems::on_message(&mut e, kind);
        let c = get(&e);
        assert_eq!(
            c,
            Camera {
                axis: AXIS_Z,
                track: TRACKED_ID,
                ..Camera::default()
            }
        );
    }
}
