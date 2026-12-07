//! Tests of `navmesh`'s commands, called through their records, with the game functions they
//! call stood in and the cells, navmeshes and grid built here.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{int, line, num, RESULT};
use nvse::vars::{Container, Data};
use std::cell::RefCell;
use std::rc::Rc;

/// The calls a stand-in saw: its address and words.
type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

/// The opcodes are their slots' commands.
#[test]
fn the_opcodes_are_their_slots() {
    let name = |op| crate::table::slot(op).unwrap().name;
    assert_eq!(name(ADD_NAVMESH_OBSTACLE), "AddNavmeshObstacle");
    assert_eq!(name(REMOVE_NAVMESH_OBSTACLE), "RemoveNavmeshObstacle");
    assert_eq!(name(GET_LAND_TEXTURE_UNDER_FEET), "GetLandTextureUnderFeet");
    assert_eq!(name(GET_POINT_IN_NAV_MESH), "GetPointInNavMesh");
    assert_eq!(
        name(GET_NEAREST_NAV_MESH_TRIANGLE),
        "GetNearestNavMeshTriangle"
    );
    assert_eq!(name(PATH_TO_REF), "PathToRef");
    assert_eq!(name(PATH_TO_POINT), "PathToPoint");
}

/// Calls `opcode` on `this` with `args`, the result 9 before: the handler's `al` and the result.
fn call_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> (u32, f64) {
    let mut words = line(e, opcode, args);
    words[2] = this;
    e.mem.set_f64(RESULT, 9.0);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    (ok, e.mem.f64(RESULT))
}

/// An argument the reader refuses: a global by script reference 0 (none), so the read fails.
fn unreadable() -> Vec<u8> {
    vec![b'G', 0, 0]
}

/// `addr` stood in: each call logged, `answer` answered.
fn stand_in(e: &mut Engine, log: &Log, addr: u32, answer: u32) {
    let log = log.clone();
    e.register_double(addr, move |_, a| {
        log.borrow_mut().push((addr, a.to_vec()));
        answer.into_ret()
    });
}

/// The words of the calls to `addr`.
fn calls(log: &Log, addr: u32) -> Vec<Vec<u32>> {
    log.borrow()
        .iter()
        .filter(|(at, _)| *at == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

/// Each print's format and its doubles.
type Prints = Rc<RefCell<Vec<(Vec<u8>, Vec<f64>)>>>;

/// Console mode on, each print's format and its doubles (one per `%f`) kept.
fn console(e: &mut Engine) -> Prints {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let format = e.mem.cstr(a[1]);
        let count = format.windows(2).filter(|w| *w == b"%f").count() as u32;
        let values = (0..count).map(|i| e.mem.f64(a[2] + 8 * i)).collect();
        p.borrow_mut().push((format, values));
        Ret::default()
    });
    printed
}

/// The numbers of the array a result names.
fn numbers(e: &Engine, id: f64) -> Vec<f64> {
    let array = nvse::vars::array(e, id as u32).expect("an array");
    match &array.elements {
        Container::Array(v) => v
            .iter()
            .map(|x| match x.data {
                Data::Number(n) => n,
                ref other => panic!("{other:?}"),
            })
            .collect(),
        _ => panic!("a packed array"),
    }
}

/// AddNavmeshObstacle and RemoveNavmeshObstacle: the manager's add or remove with the calling
/// reference; the result 1 over what was there.
#[test]
fn the_obstacle_manager_takes_the_reference() {
    let (mut e, _) = engine(true);
    let log = Log::default();
    stand_in(&mut e, &log, OBSTACLE_MANAGER, 0x0700_0000);
    stand_in(&mut e, &log, ADD_OBSTACLE, 0);
    stand_in(&mut e, &log, REMOVE_OBSTACLE, 0);
    let other = class(&mut e, true, false);
    let reference = form(&mut e, other, 0x3a, 0x0010_0001);
    assert_eq!(
        call_on(&mut e, ADD_NAVMESH_OBSTACLE, reference, &[]),
        (1, 1.0)
    );
    assert_eq!(calls(&log, OBSTACLE_MANAGER), [Vec::<u32>::new()]);
    assert_eq!(calls(&log, ADD_OBSTACLE), [vec![0x0700_0000, reference]]);
    assert!(calls(&log, REMOVE_OBSTACLE).is_empty());
    assert_eq!(
        call_on(&mut e, REMOVE_NAVMESH_OBSTACLE, reference, &[]),
        (1, 1.0)
    );
    assert_eq!(calls(&log, REMOVE_OBSTACLE), [vec![0x0700_0000, reference]]);
    assert_eq!(calls(&log, ADD_OBSTACLE).len(), 1);
}

/// A reference whose `GetPos` (+0x1F4) answers `position`, in `cell`.
fn placed(e: &mut Engine, cell: u32, position: u32) -> u32 {
    let vtable = class(e, true, true);
    e.register_double(0x0f10_0100, move |_, _| position.into_ret());
    e.mem.set_u32(vtable + GET_POS, 0x0f10_0100);
    let reference = form(e, vtable, 0x3b, 0x0010_0002);
    e.mem.set_u32(reference + REFR_PARENT_CELL, cell);
    reference
}

/// GetLandTextureUnderFeet in an exterior: the cell's land, its coordinates of the position
/// (the out record, the position's address, forced to a vertex), the texture of `iBlock` and
/// `iVertIdx` as whole words; the texture's form id over the result's low word, the high word
/// the 0 written first.
#[test]
fn the_texture_under_an_exterior_reference() {
    let (mut e, _) = engine(true);
    let log = Log::default();
    let cell = e.mem.alloc(0x100);
    let position = e.mem.alloc(12);
    let land = e.mem.alloc(0x40);
    let other = class(&mut e, false, false);
    let texture = form(&mut e, other, 0x2e, 0x0012_3456);
    stand_in(&mut e, &log, CELL_GET_LAND, land);
    let l = log.clone();
    e.register_double(LAND_GET_COORD_DATA, move |e, a| {
        l.borrow_mut().push((LAND_GET_COORD_DATA, a.to_vec()));
        e.mem.set_u32(a[1] + COORD_BLOCK, 0x0001_0002);
        e.mem.set_u32(a[1] + COORD_VERTEX, 0x0003_0123);
        1u32.into_ret()
    });
    stand_in(&mut e, &log, LAND_MAIN_TEXTURE, texture);
    let reference = placed(&mut e, cell, position);
    let (ok, _) = call_on(&mut e, GET_LAND_TEXTURE_UNDER_FEET, reference, &[]);
    assert_eq!(ok, 1);
    assert_eq!((e.mem.u32(RESULT), e.mem.u32(RESULT + 4)), (0x0012_3456, 0));
    assert_eq!(calls(&log, CELL_GET_LAND), [vec![cell]]);
    let coord = calls(&log, LAND_GET_COORD_DATA);
    assert_eq!(coord.len(), 1);
    assert_eq!([coord[0][0], coord[0][2], coord[0][3]], [land, position, 1]);
    assert_eq!(
        calls(&log, LAND_MAIN_TEXTURE),
        [vec![land, 0x0001_0002, 0x0003_0123]]
    );
}

/// GetLandTextureUnderFeet without a cell of its own: the `ExtraPersistentCell`'s (asked of the
/// extra list for type 0x0C); with neither, an interior, no land or no texture, the result 0
/// and nothing further asked.
#[test]
fn the_texture_under_feet_fails_to_0() {
    let (mut e, _) = engine(true);
    let log = Log::default();
    let cell = e.mem.alloc(0x100);
    let extra = e.mem.alloc(0x10);
    e.mem.set_u32(extra + PERSISTENT_CELL, cell);
    let land_answer = Rc::new(RefCell::new(0u32));
    let answer = land_answer.clone();
    let l = log.clone();
    e.register_double(CELL_GET_LAND, move |_, a| {
        l.borrow_mut().push((CELL_GET_LAND, a.to_vec()));
        (*answer.borrow()).into_ret()
    });
    stand_in(&mut e, &log, EXTRA_GET_BY_TYPE, extra);
    let position = e.mem.alloc(12);
    let reference = placed(&mut e, 0, position);
    let (_, result) = call_on(&mut e, GET_LAND_TEXTURE_UNDER_FEET, reference, &[]);
    assert_eq!(result, 0.0);
    assert_eq!(
        calls(&log, EXTRA_GET_BY_TYPE),
        [vec![reference + REFR_EXTRA_LIST, 0x0c]]
    );
    assert_eq!(calls(&log, CELL_GET_LAND), [vec![cell]]);
    let land = e.mem.alloc(0x40);
    *land_answer.borrow_mut() = land;
    stand_in(&mut e, &log, LAND_GET_COORD_DATA, 1);
    stand_in(&mut e, &log, LAND_MAIN_TEXTURE, 0);
    let (_, result) = call_on(&mut e, GET_LAND_TEXTURE_UNDER_FEET, reference, &[]);
    assert_eq!(result, 0.0);
    assert_eq!(calls(&log, LAND_MAIN_TEXTURE).len(), 1);
    e.mem.set_u8(cell + CELL_FLAGS, CELL_INTERIOR);
    let (_, result) = call_on(&mut e, GET_LAND_TEXTURE_UNDER_FEET, reference, &[]);
    assert_eq!(result, 0.0);
    assert_eq!(calls(&log, CELL_GET_LAND).len(), 2);
    stand_in(&mut e, &log, EXTRA_GET_BY_TYPE, 0);
    let (_, result) = call_on(&mut e, GET_LAND_TEXTURE_UNDER_FEET, reference, &[]);
    assert_eq!(result, 0.0);
    assert_eq!(calls(&log, CELL_GET_LAND).len(), 2);
}

/// A navmesh of `vertices` and `triangles` (vertex indexes and flags), with a `pNavMeshInfo` or
/// without.
fn nav_mesh(e: &mut Engine, vertices: &[Point], triangles: &[([u16; 3], u32)], info: bool) -> u32 {
    let mesh = e.mem.alloc(0x108);
    let buffer = e.mem.alloc(VERTEX_SIZE * vertices.len() as u32);
    for (at, v) in (buffer..).step_by(12).zip(vertices) {
        for (i, c) in (0u32..).zip(v) {
            e.mem.set_f32(at + 4 * i, *c);
        }
    }
    e.mem
        .set_u32(mesh + NAV_MESH_VERTICES + ARRAY_BUFFER, buffer);
    e.mem
        .set_u32(mesh + NAV_MESH_VERTICES + ARRAY_SIZE, vertices.len() as u32);
    let buffer = e.mem.alloc(TRIANGLE_SIZE * triangles.len() as u32);
    for (at, (indexes, flags)) in (buffer..).step_by(16).zip(triangles) {
        for (i, index) in (0u32..).zip(indexes) {
            e.mem.set_u16(at + 2 * i, *index);
        }
        e.mem.set_u32(at + TRIANGLE_FLAGS, *flags);
    }
    e.mem
        .set_u32(mesh + NAV_MESH_TRIANGLES + ARRAY_BUFFER, buffer);
    e.mem.set_u32(
        mesh + NAV_MESH_TRIANGLES + ARRAY_SIZE,
        triangles.len() as u32,
    );
    if info {
        let info = e.mem.alloc(0x60);
        e.mem.set_u32(mesh + NAV_MESH_INFO, info);
    }
    mesh
}

/// A cell whose navmesh array holds `meshes` (none for no array).
fn cell_of(e: &mut Engine, meshes: Option<&[u32]>) -> u32 {
    let cell = e.mem.alloc(0x100);
    if let Some(meshes) = meshes {
        let array = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(4 * meshes.len() as u32 + 4);
        for (at, mesh) in (buffer..).step_by(4).zip(meshes) {
            e.mem.set_u32(at, *mesh);
        }
        e.mem.set_u32(array + ARRAY_BUFFER, buffer);
        e.mem.set_u32(array + ARRAY_SIZE, meshes.len() as u32);
        e.mem.set_u32(cell + CELL_NAV_MESHES, array);
    }
    cell
}

/// `TES` with `interior` current and a grid of `dimension` (its slots `slots`, x + y *
/// dimension), `uGridsToLoad` being `grids`.
fn world(e: &mut Engine, interior: u32, dimension: u32, slots: &[u32], grids: u32) -> u32 {
    for page in [TES & !0xfff, GRIDS_TO_LOAD & !0xfff] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    let tes = e.mem.alloc(0xc4);
    e.mem.set_u32(TES, tes);
    e.mem.set_u32(tes + TES_CURRENT_INTERIOR, interior);
    let grid = e.mem.alloc(0x28);
    let cells = e.mem.alloc(4 * slots.len() as u32 + 4);
    for (at, cell) in (cells..).step_by(4).zip(slots) {
        e.mem.set_u32(at, *cell);
    }
    e.mem.set_u32(grid + GRID_DIMENSION, dimension);
    e.mem.set_u32(grid + GRID_CELLS, cells);
    e.mem.set_u32(tes + TES_GRID, grid);
    e.mem.set_u32(GRIDS_TO_LOAD + SETTING_VALUE, grids);
    tes
}

/// The test vertices: a 3 by 3 right triangle at the origin (centre (1, 1, 0)), a 6 by 6 one
/// (centre (2, 2, 0)), a 9 by 9 one (centre (3, 3, 0)) and a 3 by 3 one at (10, 10, `z`)
/// (centre (11, 11, `z`)).
fn vertices(z: f32) -> Vec<Point> {
    vec![
        [0.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [0.0, 3.0, 0.0],
        [6.0, 0.0, 0.0],
        [0.0, 6.0, 0.0],
        [9.0, 0.0, 0.0],
        [0.0, 9.0, 0.0],
        [10.0, 10.0, z],
        [13.0, 10.0, z],
        [10.0, 13.0, z],
    ]
}
const SMALL: [u16; 3] = [0, 1, 2];
const MIDDLE: [u16; 3] = [0, 3, 4];
const LARGE: [u16; 3] = [0, 5, 6];
const FAR: [u16; 3] = [7, 8, 9];

/// The distance JohnnyGuitar's float maths gives from `p` to `c`.
fn dist(p: Point, c: Point) -> f64 {
    let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
    f64::from((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt())
}

/// The navmesh-search arguments.
fn point_args(p: Point, check_disabled: i32, z_limit: Option<f64>) -> Vec<Vec<u8>> {
    let mut args = vec![
        num(f64::from(p[0])),
        num(f64::from(p[1])),
        num(f64::from(p[2])),
        int(check_disabled),
    ];
    args.extend(z_limit.map(num));
    args
}

/// GetPointInNavMesh in an interior: the first triangle holding the point, past a null navmesh
/// and one without `pNavMeshInfo`; a disabled one counted unless `checkDisabled`; one whose
/// centre is beyond `zLimit` in z passed over. The array of its centre and distance, the command
/// answering true, echoed; none: an empty array, answering false, echoed "not found".
#[test]
fn the_point_lies_in_an_interior_triangle() {
    let (mut e, _) = engine(true);
    let printed = console(&mut e);
    let no_info = nav_mesh(&mut e, &vertices(0.0), &[(LARGE, 0)], false);
    let mesh = nav_mesh(
        &mut e,
        &vertices(0.0),
        &[(FAR, 0), (MIDDLE, TRIANGLE_DISABLED), (SMALL, 0)],
        true,
    );
    let interior = cell_of(&mut e, Some(&[0, no_info, mesh]));
    world(&mut e, interior, 0, &[], 0);
    let p = [0.5, 0.5, 0.0];
    let (ok, id) = call_on(&mut e, GET_POINT_IN_NAV_MESH, 0, &point_args(p, 0, None));
    assert_eq!(ok, 1);
    assert_eq!(numbers(&e, id), [2.0, 2.0, 0.0, dist(p, [2.0, 2.0, 0.0])]);
    let (ok, id) = call_on(&mut e, GET_POINT_IN_NAV_MESH, 0, &point_args(p, 1, None));
    assert_eq!(ok, 1);
    let small = dist(p, [1.0, 1.0, 0.0]);
    assert_eq!(numbers(&e, id), [1.0, 1.0, 0.0, small]);
    let high = [0.5, 0.5, 5.0];
    let (ok, id) = call_on(
        &mut e,
        GET_POINT_IN_NAV_MESH,
        0,
        &point_args(high, 1, Some(4.0)),
    );
    assert_eq!(ok, 0);
    assert!(numbers(&e, id).is_empty());
    let (ok, id) = call_on(
        &mut e,
        GET_POINT_IN_NAV_MESH,
        0,
        &point_args(high, 1, Some(6.0)),
    );
    assert_eq!(ok, 1);
    assert_eq!(numbers(&e, id)[..3], [1.0, 1.0, 0.0]);
    let found = b"GetPointInNavMesh >> Point found at (%f, %f, %f) with distance %f".to_vec();
    let printed = printed.borrow();
    assert_eq!(printed.len(), 4);
    assert_eq!(printed[1], (found, vec![1.0, 1.0, 0.0, small]));
    assert_eq!(
        printed[2],
        (b"GetPointInNavMesh >> Point not found.".to_vec(), vec![])
    );
}

/// GetPointInNavMesh outside: the loaded grid's cells (y the inner loop) until one holds the
/// point, a slot past the grid's dimension (`uGridsToLoad` larger) and an empty slot passed
/// over, a cell without a navmesh array too. A failed read: the result 0, answering true.
#[test]
fn the_point_lies_in_a_loaded_cells_triangle() {
    let (mut e, _) = engine(true);
    let bare = cell_of(&mut e, None);
    let mesh = nav_mesh(&mut e, &vertices(0.0), &[(SMALL, 0)], true);
    let first = cell_of(&mut e, Some(&[mesh]));
    let mesh = nav_mesh(&mut e, &vertices(0.0), &[(MIDDLE, 0)], true);
    let second = cell_of(&mut e, Some(&[mesh]));
    world(&mut e, 0, 2, &[bare, second, first, 0], 3);
    let p = [0.5, 0.5, 0.0];
    let (ok, id) = call_on(&mut e, GET_POINT_IN_NAV_MESH, 0, &point_args(p, 0, None));
    assert_eq!(ok, 1);
    assert_eq!(numbers(&e, id)[..3], [1.0, 1.0, 0.0]);
    let (ok, id) = call_on(
        &mut e,
        GET_POINT_IN_NAV_MESH,
        0,
        &point_args([20.0, 20.0, 0.0], 0, None),
    );
    assert_eq!(ok, 0);
    assert!(numbers(&e, id).is_empty());
    let mut args = point_args(p, 0, None);
    args[0] = unreadable();
    assert_eq!(call_on(&mut e, GET_POINT_IN_NAV_MESH, 0, &args), (1, 0.0));
}

/// GetNearestNavMeshTriangle: the triangle whose centre is nearest, across an interior's
/// navmeshes, a disabled one counted unless `checkDisabled`, one beyond `zLimit` passed over;
/// echoed with its centre and distance.
#[test]
fn the_nearest_interior_triangle() {
    let (mut e, _) = engine(true);
    let printed = console(&mut e);
    let far = nav_mesh(&mut e, &vertices(3.0), &[(FAR, TRIANGLE_DISABLED)], true);
    let near = nav_mesh(&mut e, &vertices(3.0), &[(SMALL, 0), (MIDDLE, 0)], true);
    let interior = cell_of(&mut e, Some(&[far, near]));
    world(&mut e, interior, 0, &[], 0);
    let p = [10.5, 10.5, 0.0];
    let (ok, id) = call_on(
        &mut e,
        GET_NEAREST_NAV_MESH_TRIANGLE,
        0,
        &point_args(p, 0, None),
    );
    assert_eq!(ok, 1);
    let far_dist = dist(p, [11.0, 11.0, 3.0]);
    assert_eq!(numbers(&e, id), [11.0, 11.0, 3.0, far_dist]);
    let middle = [2.0, 2.0, 0.0, dist(p, [2.0, 2.0, 0.0])];
    let (_, id) = call_on(
        &mut e,
        GET_NEAREST_NAV_MESH_TRIANGLE,
        0,
        &point_args(p, 1, None),
    );
    assert_eq!(numbers(&e, id), middle);
    let (_, id) = call_on(
        &mut e,
        GET_NEAREST_NAV_MESH_TRIANGLE,
        0,
        &point_args(p, 0, Some(2.5)),
    );
    assert_eq!(numbers(&e, id), middle);
    let printed = printed.borrow();
    let format = b"GetClosestNavMeshTriangle >> Point found at (%f, %f, %f) with distance %f";
    assert_eq!(
        printed[0],
        (format.to_vec(), vec![11.0, 11.0, 3.0, far_dist])
    );
    assert_eq!(printed.len(), 3);
}

/// GetNearestNavMeshTriangle outside: the nearest across every loaded cell; none (an empty
/// grid) leaves all four `FLT_MAX`. A failed read: the result 0.
#[test]
fn the_nearest_loaded_cells_triangle() {
    let (mut e, _) = engine(true);
    let mesh = nav_mesh(&mut e, &vertices(0.0), &[(FAR, 0)], true);
    let far = cell_of(&mut e, Some(&[mesh]));
    let mesh = nav_mesh(&mut e, &vertices(0.0), &[(SMALL, 0)], true);
    let near = cell_of(&mut e, Some(&[mesh]));
    world(&mut e, 0, 2, &[far, 0, near, 0], 2);
    let p = [0.0, 0.0, 0.0];
    let (_, id) = call_on(
        &mut e,
        GET_NEAREST_NAV_MESH_TRIANGLE,
        0,
        &point_args(p, 0, None),
    );
    assert_eq!(numbers(&e, id), [1.0, 1.0, 0.0, dist(p, [1.0, 1.0, 0.0])]);
    world(&mut e, 0, 2, &[0, 0, 0, 0], 2);
    let (_, id) = call_on(
        &mut e,
        GET_NEAREST_NAV_MESH_TRIANGLE,
        0,
        &point_args(p, 0, None),
    );
    assert_eq!(numbers(&e, id), [f64::from(f32::MAX); 4]);
    let mut args = point_args(p, 0, None);
    args[3] = unreadable();
    assert_eq!(
        call_on(&mut e, GET_NEAREST_NAV_MESH_TRIANGLE, 0, &args),
        (1, 0.0)
    );
}

/// PathToRef: a reference target, the calling actor sent to it (the radius -1 when not given;
/// facing it when the third argument is not 0), the result the call's low byte. A target whose
/// `IsReference` answers false, a caller that is not an actor or a failed read: no call, the
/// result 0.
#[test]
fn path_to_ref_sets_the_goal() {
    let (mut e, _) = engine(true);
    let log = Log::default();
    stand_in(&mut e, &log, SET_GOAL_TO_REF, 1);
    stand_in(&mut e, &log, SET_GOAL_AND_ANGLE_TO_REF, 0x0100);
    let actor_class = class(&mut e, true, true);
    let actor = form(&mut e, actor_class, 0x3b, 0x0010_0001);
    let reference_class = class(&mut e, true, false);
    let target = form(&mut e, reference_class, 0x3a, 0x0010_0002);
    let not_reference = class(&mut e, false, false);
    let not_reference = form(&mut e, not_reference, 0x3a, 0x0010_0003);
    refs(&mut e, &[target, not_reference]);
    assert_eq!(call_on(&mut e, PATH_TO_REF, actor, &[r(1)]), (1, 1.0));
    let minus_one = (-1.0f32).to_bits();
    assert_eq!(
        calls(&log, SET_GOAL_TO_REF),
        [vec![actor, target, minus_one, 0]]
    );
    let (_, result) = call_on(&mut e, PATH_TO_REF, actor, &[r(1), num(64.0), int(1)]);
    assert_eq!(result, 0.0);
    assert_eq!(
        calls(&log, SET_GOAL_AND_ANGLE_TO_REF),
        [vec![actor, target, 64.0f32.to_bits(), 0]]
    );
    let (_, result) = call_on(&mut e, PATH_TO_REF, actor, &[r(1), num(8.0), int(0)]);
    assert_eq!(result, 1.0);
    assert_eq!(calls(&log, SET_GOAL_TO_REF)[1][2], 8.0f32.to_bits());
    let other = form(&mut e, reference_class, 0x3a, 0x0010_0004);
    for (this, args) in [
        (actor, vec![r(2)]),
        (other, vec![r(1)]),
        (actor, vec![unreadable()]),
    ] {
        assert_eq!(call_on(&mut e, PATH_TO_REF, this, &args), (1, 0.0));
    }
    assert_eq!(log.borrow().len(), 3);
}

/// PathToPoint: the cell `GetCellForPoint` finds (`TES` and the point by value), the calling
/// actor sent to the point by address with that cell and its worldspace (none in an interior),
/// the radius -1 when not given; with an angle other than `FLT_MAX`, facing it. The result the
/// call's low byte. No cell, a caller that is not an actor or a failed read: no goal, the
/// result 0.
#[test]
fn path_to_point_sets_the_goal() {
    let (mut e, _) = engine(true);
    let tes = world(&mut e, 0, 0, &[], 0);
    let cell = e.mem.alloc(0x100);
    let worldspace = e.mem.alloc(0x40);
    e.mem.set_u32(cell + CELL_WORLD_SPACE, worldspace);
    let log = Log::default();
    let answer = Rc::new(RefCell::new(cell));
    let found = answer.clone();
    let l = log.clone();
    e.register_double(TES_CELL_FOR_POINT, move |_, a| {
        l.borrow_mut().push((TES_CELL_FOR_POINT, a.to_vec()));
        (*found.borrow()).into_ret()
    });
    for (addr, answer) in [(SET_GOAL, 1u32), (SET_GOAL_AND_ANGLE, 0x0101)] {
        let l = log.clone();
        e.register_double(addr, move |e, a| {
            let mut words = a.to_vec();
            words[1] = e.mem.f32(a[1]).to_bits();
            words.extend([e.mem.f32(a[1] + 4), e.mem.f32(a[1] + 8)].map(f32::to_bits));
            l.borrow_mut().push((addr, words));
            answer.into_ret()
        });
    }
    let actor_class = class(&mut e, true, true);
    let actor = form(&mut e, actor_class, 0x3b, 0x0010_0001);
    let xyz = [num(1.5), num(-2.0), num(3.0)];
    let bits = |v: f32| v.to_bits();
    assert_eq!(call_on(&mut e, PATH_TO_POINT, actor, &xyz), (1, 1.0));
    assert_eq!(
        calls(&log, TES_CELL_FOR_POINT),
        [vec![tes, bits(1.5), bits(-2.0), bits(3.0)]]
    );
    let goal = |radius: f32| {
        vec![actor, bits(1.5), cell, worldspace, bits(radius), 0]
            .into_iter()
            .chain([bits(-2.0), bits(3.0)])
            .collect::<Vec<_>>()
    };
    assert_eq!(calls(&log, SET_GOAL), [goal(-1.0)]);
    let mut args = xyz.to_vec();
    args.extend([num(100.0), num(90.0)]);
    e.mem.set_u8(cell + CELL_FLAGS, CELL_INTERIOR);
    assert_eq!(call_on(&mut e, PATH_TO_POINT, actor, &args), (1, 1.0));
    let mut angled = goal(100.0);
    angled[3] = 0;
    angled.insert(5, bits(90.0));
    assert_eq!(calls(&log, SET_GOAL_AND_ANGLE), [angled]);
    *answer.borrow_mut() = 0;
    assert_eq!(call_on(&mut e, PATH_TO_POINT, actor, &xyz), (1, 0.0));
    let other_class = class(&mut e, true, false);
    let other = form(&mut e, other_class, 0x3a, 0x0010_0002);
    *answer.borrow_mut() = cell;
    assert_eq!(call_on(&mut e, PATH_TO_POINT, other, &xyz), (1, 0.0));
    let mut bad = xyz.to_vec();
    bad[1] = unreadable();
    assert_eq!(call_on(&mut e, PATH_TO_POINT, actor, &bad), (1, 0.0));
    assert_eq!(calls(&log, TES_CELL_FOR_POINT).len(), 3);
    assert_eq!(
        calls(&log, SET_GOAL).len() + calls(&log, SET_GOAL_AND_ANGLE).len(),
        2
    );
}
