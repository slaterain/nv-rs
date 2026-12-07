//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the navmesh and pathing commands: a
//! reference made a navmesh obstacle and no longer one (`AddNavmeshObstacle`,
//! `RemoveNavmeshObstacle`), the land texture under a reference (`GetLandTextureUnderFeet`), the
//! loaded navmesh triangle a point lies in and the one nearest to it (`GetPointInNavMesh`,
//! `GetNearestNavMeshTriangle`), and an actor sent walking to a reference or a point
//! (`PathToRef`, `PathToPoint`).

use crate::commands::{
    append_element, assign_array_result, console_echo, create_array, Element, Handlers,
};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (ADD_NAVMESH_OBSTACLE, add_navmesh_obstacle, None),
    (REMOVE_NAVMESH_OBSTACLE, remove_navmesh_obstacle, None),
    (GET_LAND_TEXTURE_UNDER_FEET, get_land_texture_under_feet, None),
    (GET_POINT_IN_NAV_MESH, get_point_in_nav_mesh, None),
    (GET_NEAREST_NAV_MESH_TRIANGLE, get_nearest_nav_mesh_triangle, None),
    (PATH_TO_REF, path_to_ref, None),
    (PATH_TO_POINT, path_to_point, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const ADD_NAVMESH_OBSTACLE: u32 = 0x31dd;
pub(crate) const REMOVE_NAVMESH_OBSTACLE: u32 = 0x31de;
pub(crate) const GET_LAND_TEXTURE_UNDER_FEET: u32 = 0x31e2;
pub(crate) const GET_POINT_IN_NAV_MESH: u32 = 0x3207;
pub(crate) const GET_NEAREST_NAV_MESH_TRIANGLE: u32 = 0x3208;
pub(crate) const PATH_TO_REF: u32 = 0x323e;
pub(crate) const PATH_TO_POINT: u32 = 0x325d;

/// `NavMeshObstacleManager::GetSingleton` (`006C0720`, thiscall with a null `this`: no words),
/// `AddObstacleForReference` and `RemoveObstacleForReference` (`006C0C30`, `006C0C80`: the
/// manager and the reference).
const OBSTACLE_MANAGER: u32 = 0x006c_0720;
const ADD_OBSTACLE: u32 = 0x006c_0c30;
const REMOVE_OBSTACLE: u32 = 0x006c_0c80;

/// `TESForm::IsReference` and `IsActor`, the virtual slots at `+0xF0` and `+0x100`;
/// `TESObjectREFR::GetPos`, the virtual slot at `+0x1F4` (the position's address).
const IS_REFERENCE: u32 = 0xf0;
const IS_ACTOR: u32 = 0x100;
const GET_POS: u32 = 0x1f4;
/// `TESObjectREFR::parentCell` (+0x40) and `extraDataList` (+0x44);
/// `BaseExtraList::GetByType` (`00410220`: the list and the type), `ExtraPersistentCell`'s type
/// (0x0C) and its `persistentCell` (+0xC).
const REFR_PARENT_CELL: u32 = 0x40;
const REFR_EXTRA_LIST: u32 = 0x44;
const EXTRA_GET_BY_TYPE: u32 = 0x0041_0220;
const EXTRA_PERSISTENT_CELL: u32 = 0x0c;
const PERSISTENT_CELL: u32 = 0x0c;
/// `TESObjectCELL::cellFlags` (+0x24, bit 0 `INTERIOR`), `pNavMeshes` (+0x64, a
/// `BSSimpleArray<NiPointer<NavMesh>>*`) and `worldSpace` (+0xC0).
const CELL_FLAGS: u32 = 0x24;
const CELL_INTERIOR: u8 = 1;
const CELL_NAV_MESHES: u32 = 0x64;
const CELL_WORLD_SPACE: u32 = 0xc0;
/// `TESObjectCELL::GetLand` (`00546FB0`, the cell), `TESObjectLAND::GetCoordData` (`0053B550`:
/// the land, the `COORD_DATA` out, the position's address, `abForceToVertex`) and
/// `TESObjectLAND::GetMainTexture` (`0053A630`: the land, the block, the vertex).
const CELL_GET_LAND: u32 = 0x0054_6fb0;
const LAND_GET_COORD_DATA: u32 = 0x0053_b550;
const LAND_MAIN_TEXTURE: u32 = 0x0053_a630;
/// `COORD_DATA` (0x50 bytes): `iBlock` (+0x18) and `iVertIdx` (+0x3C).
const COORD_DATA_SIZE: u32 = 0x50;
const COORD_BLOCK: u32 = 0x18;
const COORD_VERTEX: u32 = 0x3c;

/// The pointer to `TES` (`TES::GetSingleton`), its `gridCellArray` (+0x08) and
/// `currentInterior` (+0x34); `GridCellArray::iDimension` (+0x0C) and `pGridCells` (+0x10, a
/// cell pointer each); `TES::GetCellForPoint` (`004519D0`: `TES`, then the `NiPoint3` by value).
const TES: u32 = 0x011d_ea10;
const TES_GRID: u32 = 0x08;
const TES_CURRENT_INTERIOR: u32 = 0x34;
const GRID_DIMENSION: u32 = 0x0c;
const GRID_CELLS: u32 = 0x10;
const TES_CELL_FOR_POINT: u32 = 0x0045_19d0;
/// The `uGridsToLoad:General` setting (`INISettingCollection::General::uGridsToLoad`) and its
/// value (`Setting::uValue`, +4).
const GRIDS_TO_LOAD: u32 = 0x011c_63cc;
const SETTING_VALUE: u32 = 4;

/// `BSSimpleArray`: `pBuffer` (+4) and `uiSize` (+8).
const ARRAY_BUFFER: u32 = 4;
const ARRAY_SIZE: u32 = 8;
/// `NavMesh`: `kVertices` (+0x28, `NiPoint3`s of 12 bytes), `kTriangles` (+0x38,
/// `NavMeshTriangle`s of 0x10 bytes) and `pNavMeshInfo` (+0x104).
const NAV_MESH_VERTICES: u32 = 0x28;
const NAV_MESH_TRIANGLES: u32 = 0x38;
const NAV_MESH_INFO: u32 = 0x104;
const VERTEX_SIZE: u32 = 12;
const TRIANGLE_SIZE: u32 = 0x10;
/// `NavMeshTriangle`: `sVertices` (+0, three `int16_t`), `uiFlags` (+0xC) and its `DISABLED`
/// bit (0x20).
const TRIANGLE_FLAGS: u32 = 0x0c;
const TRIANGLE_DISABLED: u32 = 0x20;

/// `Actor::SetPathfindingGoal` (`008B36F0`: the actor, the reference, the radius, no avoid
/// nodes) and `SetPathfindingGoalAndAngle` (`008B37C0`, the same words) to a reference; to a
/// point (`008B3690`: the actor, the point's address, the cell, the worldspace, the radius, no
/// avoid nodes; `008B3750`: the same with the angle before the avoid nodes).
const SET_GOAL_TO_REF: u32 = 0x008b_36f0;
const SET_GOAL_AND_ANGLE_TO_REF: u32 = 0x008b_37c0;
const SET_GOAL: u32 = 0x008b_3690;
const SET_GOAL_AND_ANGLE: u32 = 0x008b_3750;

/// An `NiPoint3`.
type Point = [f32; 3];

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_AddNavmeshObstacle_Execute.
/// The calling reference made an obstacle by the navmesh obstacle manager
/// (`AddObstacleForReference`); the result 1.
fn add_navmesh_obstacle(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let manager = e.call(OBSTACLE_MANAGER, &args![]).u32();
    e.call(ADD_OBSTACLE, &args![manager, a.this_obj]);
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_RemoveNavmeshObstacle_Execute.
/// The calling reference's obstacle removed by the navmesh obstacle manager
/// (`RemoveObstacleForReference`); the result 1.
fn remove_navmesh_obstacle(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let manager = e.call(OBSTACLE_MANAGER, &args![]).u32();
    e.call(REMOVE_OBSTACLE, &args![manager, a.this_obj]);
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.cpp:
// TESObjectREFR::GetParentCell.
/// The reference's cell, or else its `ExtraPersistentCell`'s; 0 for neither.
fn parent_cell(e: &mut Engine, reference: u32) -> u32 {
    let cell = e.mem.u32(reference + REFR_PARENT_CELL);
    if cell != 0 {
        return cell;
    }
    let list = reference + REFR_EXTRA_LIST;
    let extra = e
        .call(EXTRA_GET_BY_TYPE, &args![list, EXTRA_PERSISTENT_CELL])
        .u32();
    if extra == 0 {
        return 0;
    }
    e.mem.u32(extra + PERSISTENT_CELL)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetLandTextureUnderFeet_Execute.
/// The land texture under the calling reference: in an exterior cell with land, the land's
/// coordinates of the reference's position (`GetCoordData`, forced to a vertex; its answer not
/// looked at) and the main texture of that block and vertex, whose form id is written over the
/// result's low word only (the high word stays the 0 written first). The result 0 for no cell, an
/// interior, no land or no texture.
fn get_land_texture_under_feet(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let cell = parent_cell(e, a.this_obj);
    if cell == 0 || e.mem.u8(cell + CELL_FLAGS) & CELL_INTERIOR != 0 {
        return handled(true);
    }
    let position = e.vcall(a.this_obj, GET_POS, &args![]).u32();
    let land = e.call(CELL_GET_LAND, &args![cell]).u32();
    if land == 0 {
        return handled(true);
    }
    let texture = e.with_stack(COORD_DATA_SIZE, |e, coord| {
        let coord = coord.addr();
        e.call(LAND_GET_COORD_DATA, &args![land, coord, position, 1u32]);
        let block = e.mem.u32(coord + COORD_BLOCK);
        let vertex = e.mem.u32(coord + COORD_VERTEX);
        e.call(LAND_MAIN_TEXTURE, &args![land, block, vertex]).u32()
    });
    if texture != 0 {
        let id = crate::systems::form_id(e, texture);
        e.mem.set_u32(a.result, id);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp: Sign.
/// Which side of the line `p2`-`p3` the point `p1` is on, in x and y (float maths).
fn sign(p1: Point, p2: Point, p3: Point) -> f32 {
    (p1[0] - p3[0]) * (p2[1] - p3[1]) - (p2[0] - p3[0]) * (p1[1] - p3[1])
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// PointInTriangle.
/// Whether `pt` lies in the triangle in x and y: the three signs all below 0, or none.
fn point_in_triangle(pt: Point, v1: Point, v2: Point, v3: Point) -> bool {
    let b1 = sign(pt, v1, v2) < 0.0;
    let b2 = sign(pt, v2, v3) < 0.0;
    let b3 = sign(pt, v3, v1) < 0.0;
    b1 == b2 && b2 == b3
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// GetTriangleCenter.
/// The triangle's centre: each coordinate's sum over 3 (float maths).
fn triangle_center(v1: Point, v2: Point, v3: Point) -> Point {
    [
        (v1[0] + v2[0] + v3[0]) / 3.0,
        (v1[1] + v2[1] + v3[1]) / 3.0,
        (v1[2] + v2[2] + v3[2]) / 3.0,
    ]
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiPoint3.inl:
// NiPoint3::Distance.
/// The distance between two points (float maths, `std::sqrt` of a float).
fn distance(a: Point, b: Point) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// What the two searches do with a triangle: go on, or stop.
enum Visit {
    Next,
    Stop,
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp: the walk
// GetClosestNavMeshTriangle and GetPointNavMesh share, with JG/internal/decoding.h:
// NavMeshArray::GetAt, NavMesh::GetTriangleCount, GetTriangle and GetVertex.
/// Hands `visit` the vertices of each triangle of the cell's navmeshes, in order, until it
/// stops. No navmesh array visits nothing; a null navmesh, or one without
/// `pNavMeshInfo`, is passed over; with `check_disabled`, so is a `DISABLED` triangle.
/// `GetTriangle` and `GetVertex` take their index as a `uint16_t` (the loop's index and the
/// `int16_t` vertex indexes so cut) and answer the element's address in the array's buffer.
/// That address is 0 only for a null buffer and index 0: a null triangle is passed over (5.28's
/// `GetClosestNavMeshTriangle` reads it unchecked), and a null vertex is left as it was, which
/// 5.28 leaves uninitialised (an `NiPoint3` without a constructor) and here is (0, 0, 0). 5.28
/// holds each navmesh in an `NiPointer` while it looks (its reference count up and down again,
/// nothing left changed); here it is read without.
fn visit_triangles(
    e: &Engine,
    cell: u32,
    check_disabled: bool,
    mut visit: impl FnMut([Point; 3]) -> Visit,
) {
    let meshes = e.mem.u32(cell + CELL_NAV_MESHES);
    if meshes == 0 {
        return;
    }
    for i in 0..e.mem.u32(meshes + ARRAY_SIZE) {
        let mesh = e.mem.u32(e.mem.u32(meshes + ARRAY_BUFFER) + 4 * i);
        if mesh == 0 || e.mem.u32(mesh + NAV_MESH_INFO) == 0 {
            continue;
        }
        let triangles = e.mem.u32(mesh + NAV_MESH_TRIANGLES + ARRAY_BUFFER);
        let vertices = e.mem.u32(mesh + NAV_MESH_VERTICES + ARRAY_BUFFER);
        for j in 0..e.mem.u32(mesh + NAV_MESH_TRIANGLES + ARRAY_SIZE) {
            let triangle = triangles.wrapping_add(u32::from(j as u16) * TRIANGLE_SIZE);
            if triangle == 0 {
                continue;
            }
            if check_disabled && e.mem.u32(triangle + TRIANGLE_FLAGS) & TRIANGLE_DISABLED != 0 {
                continue;
            }
            let mut verts = [[0.0f32; 3]; 3];
            for (k, vert) in (0u32..).zip(verts.iter_mut()) {
                let index = u32::from(e.mem.u16(triangle + 2 * k));
                let at = vertices.wrapping_add(index * VERTEX_SIZE);
                if at != 0 {
                    *vert = [e.mem.f32(at), e.mem.f32(at + 4), e.mem.f32(at + 8)];
                }
            }
            if let Visit::Stop = visit(verts) {
                return;
            }
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// GetClosestNavMeshTriangle.
/// The centre of the cell's navmesh triangle nearest to `point` (and its distance, `w`) into
/// `out` when nearer than the distance already there: a triangle whose centre is more than
/// `z_limit` above or below the point is passed over when `z_limit` is above 0.
fn closest_triangle(
    e: &Engine,
    cell: u32,
    point: Point,
    check_disabled: bool,
    z_limit: f32,
    out: &mut [f32; 4],
) {
    visit_triangles(e, cell, check_disabled, |[v1, v2, v3]| {
        let center = triangle_center(v1, v2, v3);
        if z_limit > 0.0 && (center[2] - point[2]).abs() > z_limit {
            return Visit::Next;
        }
        let dist = distance(point, center);
        if dist < out[3] {
            *out = [center[0], center[1], center[2], dist];
        }
        Visit::Next
    });
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// GetPointNavMesh.
/// The first of the cell's navmesh triangles `point` lies in (in x and y) whose centre is within
/// `z_limit` of it in z (any, for a `z_limit` not above 0): its centre and the distance to it.
/// A triangle the point lies in but whose centre is too far in z is passed over.
fn point_in_nav_mesh(
    e: &Engine,
    cell: u32,
    point: Point,
    check_disabled: bool,
    z_limit: f32,
) -> Option<[f32; 4]> {
    let mut found = None;
    visit_triangles(e, cell, check_disabled, |[v1, v2, v3]| {
        if !point_in_triangle(point, v1, v2, v3) {
            return Visit::Next;
        }
        let center = triangle_center(v1, v2, v3);
        if z_limit > 0.0 && (center[2] - point[2]).abs() > z_limit {
            return Visit::Next;
        }
        found = Some([center[0], center[1], center[2], distance(point, center)]);
        Visit::Stop
    });
    found
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp: the grid
// loops of Cmd_GetNearestNavMeshTriangle_Execute and Cmd_GetPointInNavMesh_Execute, with
// JG/internal/decoding.h: GridCellArray::GetCell.
/// The loaded exterior cells, `uGridsToLoad` by `uGridsToLoad` slots of the grid with y the inner
/// loop, empty slots left out. `GetCell` answers null for a slot past the grid's `iDimension`
/// (signed compares), which 5.28 reads unchecked: such a slot is left out too.
fn loaded_cells(e: &Engine, tes: u32) -> Vec<u32> {
    let size = e.mem.u32(GRIDS_TO_LOAD + SETTING_VALUE);
    let grid = e.mem.u32(tes + TES_GRID);
    let dimension = e.mem.u32(grid + GRID_DIMENSION);
    let slots = e.mem.u32(grid + GRID_CELLS);
    let mut cells = Vec::new();
    for x in 0..size {
        for y in 0..size {
            if (x as i32) >= dimension as i32 || (y as i32) >= dimension as i32 {
                continue;
            }
            let slot = x.wrapping_add(y.wrapping_mul(dimension));
            let cell = e.mem.u32(slots.wrapping_add(4 * slot));
            if cell != 0 {
                cells.push(cell);
            }
        }
    }
    cells
}

/// The navmesh commands' arguments: the point (three floats), `checkDisabled` (an integer, any
/// but 0 skipping disabled triangles) and `zLimit` (an optional float, 0 when not given).
fn nav_mesh_args(read: &Read) -> (Point, bool, f32) {
    let point = [read.float(0, 0.0), read.float(1, 0.0), read.float(2, 0.0)];
    (point, read.int(3, 0) != 0, read.float(4, 0.0))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetPointInNavMesh_Execute.
/// The navmesh triangle the point lies in, looked for in the current interior or else in each
/// loaded exterior cell until found: an array (made before the arguments are read) of its
/// centre's x, y and z and the point's distance to it, echoed `GetPointInNavMesh >> Point found
/// at (%f, %f, %f) with distance %f` in console mode; when none, the array empty, echoed
/// `GetPointInNavMesh >> Point not found.`. The result the array and the command's answer
/// whether found; a failed read leaves the result 0 (the array made and not handed out) and
/// answers true.
fn get_point_in_nav_mesh(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let tes = e.mem.u32(TES);
    let interior = e.mem.u32(tes + TES_CURRENT_INTERIOR);
    let array = create_array(e, a.script);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let (point, check_disabled, z_limit) = nav_mesh_args(&read);
    let found = if interior != 0 {
        point_in_nav_mesh(e, interior, point, check_disabled, z_limit)
    } else {
        loaded_cells(e, tes)
            .into_iter()
            .find_map(|cell| point_in_nav_mesh(e, cell, point, check_disabled, z_limit))
    };
    if let Some(found) = found {
        for value in found {
            append_element(e, array, Element::Number(f64::from(value)));
        }
        let [x, y, z, dist] = found.map(f64::from);
        console_echo(
            e,
            "GetPointInNavMesh >> Point found at (%f, %f, %f) with distance %f",
            &args![x, y, z, dist],
        );
    } else {
        console_echo(e, "GetPointInNavMesh >> Point not found.", &[]);
    }
    assign_array_result(e, &a, array);
    handled(found.is_some())
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetNearestNavMeshTriangle_Execute.
/// The navmesh triangle whose centre is nearest the point, in the current interior or else
/// across the loaded exterior cells: an array (made before the arguments are read) of its
/// centre's x, y and z and the point's distance to it, all four `FLT_MAX` when there is none;
/// echoed `GetClosestNavMeshTriangle >> Point found at (%f, %f, %f) with distance %f` in console
/// mode. The result the array; a failed read leaves it 0 (the array made and not handed out).
fn get_nearest_nav_mesh_triangle(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let array = create_array(e, a.script);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let (point, check_disabled, z_limit) = nav_mesh_args(&read);
    let mut out = [f32::MAX; 4];
    let tes = e.mem.u32(TES);
    let interior = e.mem.u32(tes + TES_CURRENT_INTERIOR);
    if interior != 0 {
        closest_triangle(e, interior, point, check_disabled, z_limit, &mut out);
    } else {
        for cell in loaded_cells(e, tes) {
            closest_triangle(e, cell, point, check_disabled, z_limit, &mut out);
        }
    }
    for value in out {
        append_element(e, array, Element::Number(f64::from(value)));
    }
    let [x, y, z, dist] = out.map(f64::from);
    console_echo(
        e,
        "GetClosestNavMeshTriangle >> Point found at (%f, %f, %f) with distance %f",
        &args![x, y, z, dist],
    );
    assign_array_result(e, &a, array);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_PathToRef_Execute.
/// The calling actor sent walking to a reference (the target radius -1 when not given): facing
/// it at the end (`SetPathfindingGoalAndAngle`) when the third argument is given and not 0,
/// else not (`SetPathfindingGoal`); the result what that answers (its low byte, 0 or 1). No
/// target, a target that is not a reference, a caller that is not an actor or a failed read
/// leave the result 0. 5.28's `StopMoving` branch, taken without a target, is never reached: the
/// condition before it has already asked for one.
fn path_to_ref(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let target = read.form(0);
    let radius = read.float(1, -1.0);
    let face_target = read.int(2, 0);
    if read.ok
        && target != 0
        && e.vcall(target, IS_REFERENCE, &args![]).bool()
        && e.vcall(a.this_obj, IS_ACTOR, &args![]).bool()
    {
        let actor = a.this_obj;
        let set = if face_target != 0 {
            e.call(
                SET_GOAL_AND_ANGLE_TO_REF,
                &args![actor, target, radius, 0u32],
            )
        } else {
            e.call(SET_GOAL_TO_REF, &args![actor, target, radius, 0u32])
        };
        a.set_result(e, f64::from(u8::from(set.bool())));
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_PathToPoint_Execute.
/// The calling actor sent walking to a point (x, y, z; the target radius -1 when not given) in
/// the cell `TES::GetCellForPoint` finds for it, with that cell's worldspace (none for an
/// interior): facing the given angle at the end (`SetPathfindingGoalAndAngle`) when one other
/// than `FLT_MAX` is given, else not (`SetPathfindingGoal`), the point handed over by address;
/// the result what that answers (its low byte, 0 or 1). No cell, a caller that is not an actor
/// or a failed read leave the result 0.
fn path_to_point(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (x, y, z) = (read.float(0, 0.0), read.float(1, 0.0), read.float(2, 0.0));
    let radius = read.float(3, -1.0);
    let face_angle = read.float(4, f32::MAX);
    if !read.ok || !e.vcall(a.this_obj, IS_ACTOR, &args![]).bool() {
        return handled(true);
    }
    let actor = a.this_obj;
    let tes = e.mem.u32(TES);
    let cell = e.call(TES_CELL_FOR_POINT, &args![tes, x, y, z]).u32();
    if cell == 0 {
        return handled(true);
    }
    let world = if e.mem.u8(cell + CELL_FLAGS) & CELL_INTERIOR != 0 {
        0
    } else {
        e.mem.u32(cell + CELL_WORLD_SPACE)
    };
    let set = e.with_stack(12, |e, goal| {
        let goal = goal.addr();
        e.mem.set_f32(goal, x);
        e.mem.set_f32(goal + 4, y);
        e.mem.set_f32(goal + 8, z);
        if face_angle != f32::MAX {
            e.call(
                SET_GOAL_AND_ANGLE,
                &args![actor, goal, cell, world, radius, face_angle, 0u32],
            )
        } else {
            e.call(SET_GOAL, &args![actor, goal, cell, world, radius, 0u32])
        }
        .bool()
    });
    a.set_result(e, f64::from(u8::from(set)));
    handled(true)
}

#[cfg(test)]
#[path = "navmesh_tests.rs"]
mod tests;
