//! The navmesh deletion repair and the mesh edit/rebuild helpers of `navmesh_util`: the
//! `NavMesh::FixPortalsFromNavMeshDeletion` scan over the info map's adjacent lists (the
//! portals a deleted navmesh info leaves behind), the triangle flip that swaps vertices 0
//! and 1 with edges 0 and 1, the bounding box of the mesh's vertices read through its
//! triangles, and the search grid's rebuild over the triangles' cells (the cell rectangle,
//! vertex-in-cell, corner ray test and side-crossing tests).
//!
//! Floats: the cell index's offset `(x - min) / length` is two operations the exe keeps in
//! the x87 before one float store, so [`rebuild_grid`] runs over [`Real`] at the thread's
//! precision; the bounds' comparisons are single tests of loaded floats, plain `f32`.

use super::layout::{EdgeInfo, NavMesh, NavMeshGrid, NavMeshTriangle};
use super::{float, float_global, low_word, real};
use super::{FAMILY, FLOAT_MAX};
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::fistp_chop64;
use engine_core::{args, typed_call, Engine};

/// `NavMeshInfo::AdjacentNavMeshes` and `PreferredAdjacentNavMeshes` (`BSSimpleArray<NavMeshInfo*>`,
/// Xbox PDB) inside a `NavMeshInfo`.
const INFO_ADJACENT_NAV_MESHES: u32 = 0x24;
const INFO_PREFERRED_ADJACENT_NAV_MESHES: u32 = 0x34;
/// The `TES` instance pointer (`TES::GetNavMeshInfoMap` is called on it).
const TES_INSTANCE: u32 = 0x011d_ea10;
/// Type descriptors `__RTDynamicCast` casts between (`.?AVTESForm@@`, `.?AVNavMesh@@`).
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_NAV_MESH: u32 = 0x0118_b6b4;
/// Virtual slot of `NavMesh` (byte offset) called with `1` before the extra edge infos of a
/// loaded mesh are repaired.
const NAV_MESH_SLOT_0XC8: u32 = 0xc8;
/// The float `180.0f` (the up tolerance of the corner ray test).
const HEIGHT_UP: u32 = 0x0106_b158;

/// Callees.
/// Constructor and destructor of the `BSSimpleArray<NavMeshInfo*>` (vtable `0106b1a4`) that
/// collects the infos, and the map method that fills it.
const INFO_LIST_CONSTRUCTOR: u32 = 0x0069_aee0;
const INFO_LIST_DESTRUCTOR: u32 = 0x0069_af10;
/// `TES::GetNavMeshInfoMap`.
const GET_NAV_MESH_INFO_MAP: u32 = 0x0045_af00;
const INFO_MAP_COLLECT: u32 = 0x006b_7910;
/// `NiPointer` helpers: default constructor, constructor from a pointer (cdecl: out, pointer;
/// returns out), assignment, destructor, the held pointer (`NiPointer::operator*`).
const POINTER_CONSTRUCT: u32 = 0x0042_fb00;
const POINTER_CONSTRUCT_FROM_CDECL: u32 = 0x0046_4fc0;
const POINTER_ASSIGN: u32 = 0x0042_f4c0;
const POINTER_DESTRUCT: u32 = 0x0042_fa40;
const POINTER_DEREFERENCE: u32 = 0x0045_8b50;
/// Looks a form up by its id (cdecl) and `__RTDynamicCast` (cdecl).
const LOOKUP_FORM: u32 = 0x0048_39c0;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `BSSimpleArray::Remove(index, count)` (`this`, index, count).
const ARRAY_REMOVE: u32 = 0x006b_f8f0;
/// `BSSimpleArray` emptiness test (`iSize == 0`).
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
/// Unpacks the six edge bits the triangle flags hold for an edge (`this`, edge, out value,
/// out flag, out flag).
const UNPACK_EDGE_BITS: u32 = 0x0069_1040;
// The ray test of a point against a triangle: [`navmesh_util_query::fn_00697730`]. Appends a
// triangle to a cell's list: [`navmesh_util_grid::grid_cell_insert`]. The 2D segment-crossing test
// (cdecl, four points): [`navmesh_util_grid::segments_intersect_2d`].

/// `BSSimpleArray::iSize` (`0044ddc0`).
fn array_size<T>(e: &mut Engine, array: Ptr<T>) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// Address of corner `corner` of triangle `triangle` of the mesh.
fn corner_pointer(
    e: &mut Engine,
    mesh: Ptr<NavMesh>,
    triangle: Ptr<NavMeshTriangle>,
    corner: u32,
) -> Ptr {
    let index = typed_call!(
        FAMILY,
        0x0055_82d0,
        super::navmesh::vertex(e, triangle, corner)
    );
    typed_call!(
        FAMILY,
        0x0068_f0a0,
        super::navmesh::vertex_point(e, mesh, index)
    )
    .cast()
}

/// The three words at `address` as three `float`s.
fn read_point(e: &Engine, address: u32) -> [f32; 3] {
    [
        e.mem.f32(address),
        e.mem.f32(address + 4),
        e.mem.f32(address + 8),
    ]
}

/// Stores three `float`s at `address`.
fn write_point(e: &mut Engine, address: u32, point: [f32; 3]) {
    e.mem.set_f32(address, point[0]);
    e.mem.set_f32(address + 4, point[1]);
    e.mem.set_f32(address + 8, point[2]);
}

/// The cell index of coordinate `x`: `(x - min) / length` at the thread's precision (the exe
/// keeps the two operations in the x87 before the one float store), then `floor`
/// (`00406ce0`) and `FISTP qword` under truncation: the low word.
#[inline(always)]
fn cell_index<R: Real>(e: &mut Engine, x: f32, min: f32, length: f32) -> u32 {
    let position = float((real::<R>(x) - real::<R>(min)) / real::<R>(length));
    low_word(fistp_chop64(f64::from(typed_call!(
        crate::crt::FAMILY,
        0x0040_6ce0,
        crate::crt::game_wrappers::floor_float(e, position)
    ))))
}

// Typed from 006953b0
/// `NavMesh::FixPortalsFromNavMeshDeletion` (Xbox PDB; cdecl): the mesh info `deleted_info`
/// is going away. For every `NavMeshInfo` the info map holds, every entry of its adjacent
/// and preferred-adjacent lists that is `deleted_info` is removed, and, when that info's
/// navmesh is loaded (it is looked up by its form id when `pNavMesh` is null), the navmesh's
/// extra edge infos whose portal leads to `deleted_info` are deleted too
/// (`NavMesh::DeleteExtraEdgeInfo`, after a virtual call on the mesh with `1`).
/// Does nothing for a null `deleted_info`.
pub fn nav_mesh_fix_portals_from_nav_mesh_deletion(e: &mut Engine, deleted_info: Ptr) {
    if deleted_info.is_null() {
        return;
    }
    e.with_stack(0x10, |e, list| {
        e.call(INFO_LIST_CONSTRUCTOR, &args![list]);
        let tes: u32 = e.global(TES_INSTANCE);
        let map = e.call(GET_NAV_MESH_INFO_MAP, &args![tes]).u32();
        e.call(INFO_MAP_COLLECT, &args![map, list]);
        let mut index = 0u32;
        while index < array_size(e, list) {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, list, index)
            );
            let info = e.mem.u32(slot);
            let adjacent = Ptr::<()>::new(info + INFO_ADJACENT_NAV_MESHES);
            let preferred = Ptr::<()>::new(info + INFO_PREFERRED_ADJACENT_NAV_MESHES);
            let mut adjacent_count = array_size(e, adjacent) as i32;
            let mut preferred_count = array_size(e, preferred) as i32;
            let mut entry = 0i32;
            while entry < adjacent_count.wrapping_add(preferred_count) {
                let slot = if entry < adjacent_count {
                    typed_call!(
                        leaf::FAMILY,
                        0x0087_7a30,
                        leaf::array_element(e, adjacent, entry)
                    )
                } else {
                    typed_call!(
                        leaf::FAMILY,
                        0x0087_7a30,
                        leaf::array_element(e, preferred, entry.wrapping_sub(adjacent_count))
                    )
                };
                if e.mem.u32(slot) == deleted_info.addr() {
                    e.with_stack(4, |e, mesh_pointer| {
                        e.call(POINTER_CONSTRUCT, &args![mesh_pointer]);
                        let loaded = typed_call!(
                            FAMILY,
                            0x0069_0860,
                            super::navmesh_records::info_get_mesh(e, Ptr::new(info), mesh_pointer)
                        );
                        if !loaded {
                            let form_id = typed_call!(
                                leaf::FAMILY,
                                0x0055_9450,
                                leaf::word_at_0(e, Ptr::<()>::new(info))
                            );
                            let form = e.call(LOOKUP_FORM, &args![form_id]).u32();
                            let cast = e
                                .call(
                                    RT_DYNAMIC_CAST,
                                    &args![form, 0i32, TYPE_TES_FORM, TYPE_NAV_MESH, 0i32],
                                )
                                .u32();
                            e.with_stack(4, |e, temporary| {
                                let made = e
                                    .call(POINTER_CONSTRUCT_FROM_CDECL, &args![temporary, cast])
                                    .u32();
                                e.call(POINTER_ASSIGN, &args![mesh_pointer, made]);
                                e.call(POINTER_DESTRUCT, &args![temporary]);
                            });
                        }
                        if e.call(POINTER_DEREFERENCE, &args![mesh_pointer]).u32() != 0 {
                            let mesh = typed_call!(
                                leaf::FAMILY,
                                0x0055_9450,
                                leaf::word_at_0(e, mesh_pointer)
                            );
                            e.vcall(mesh, NAV_MESH_SLOT_0XC8, &args![1u32]);
                            let mut extra = 0u32;
                            loop {
                                let mesh = typed_call!(
                                    leaf::FAMILY,
                                    0x0055_9450,
                                    leaf::word_at_0(e, mesh_pointer)
                                );
                                let count = array_size(
                                    e,
                                    Ptr::<NavMesh>::new(mesh).at(NavMesh::edge_infos),
                                );
                                if extra >= count {
                                    break;
                                }
                                let mesh = typed_call!(
                                    leaf::FAMILY,
                                    0x0055_9450,
                                    leaf::word_at_0(e, mesh_pointer)
                                );
                                let edge_info = typed_call!(
                                    FAMILY,
                                    0x0069_3d30,
                                    super::navmesh::edge_info_at(
                                        e,
                                        Ptr::<NavMesh>::new(mesh),
                                        (extra & 0xffff) as u16
                                    )
                                );
                                if e.get(Ptr::<EdgeInfo>::new(edge_info), EdgeInfo::info)
                                    == deleted_info.addr()
                                {
                                    let mesh = typed_call!(
                                        leaf::FAMILY,
                                        0x0055_9450,
                                        leaf::word_at_0(e, mesh_pointer)
                                    );
                                    typed_call!(
                                        FAMILY,
                                        0x0069_0e90,
                                        super::navmesh_records::delete_extra_edge_info(
                                            e,
                                            Ptr::<NavMesh>::new(mesh),
                                            (extra & 0xffff) as u16
                                        )
                                    );
                                    extra = extra.wrapping_sub(1);
                                }
                                extra = extra.wrapping_add(1);
                            }
                        }
                        if entry < adjacent_count {
                            e.call(ARRAY_REMOVE, &args![adjacent, entry, 1u32]);
                            adjacent_count -= 1;
                        } else {
                            e.call(
                                ARRAY_REMOVE,
                                &args![preferred, entry.wrapping_sub(adjacent_count), 1u32],
                            );
                            preferred_count -= 1;
                        }
                        entry -= 1;
                        e.call(POINTER_DESTRUCT, &args![mesh_pointer]);
                    });
                }
                entry += 1;
            }
            index += 1;
        }
        e.call(INFO_LIST_DESTRUCTOR, &args![list]);
    });
}

// Typed from 00695660
/// Flips triangle `triangle` of the mesh (`thiscall(mesh, triangle)`): vertices 0 and 1 are
/// swapped, and so are edges 0 and 1 (the plain neighbour or extra info slot, the extra
/// info flag and, when the triangle carries edge bits (`006957d0`), the six packed edge
/// bits of each edge).
pub fn flip_triangle(e: &mut Engine, this: Ptr<NavMesh>, triangle: u16) {
    let tri = typed_call!(
        FAMILY,
        0x0055_82f0,
        super::navmesh::triangle(e, this, triangle)
    );
    let second_vertex = typed_call!(FAMILY, 0x0055_82d0, super::navmesh::vertex(e, tri, 1));
    let first_vertex = typed_call!(FAMILY, 0x0055_82d0, super::navmesh::vertex(e, tri, 0));
    typed_call!(
        FAMILY,
        0x0069_0df0,
        super::triangle::set_vertex(e, tri, 1, first_vertex)
    );
    typed_call!(
        FAMILY,
        0x0069_0df0,
        super::triangle::set_vertex(e, tri, 0, second_vertex)
    );
    let first_has_info = typed_call!(FAMILY, 0x0068_f1d0, super::navmesh::edge_flag(e, tri, 0));
    let second_has_info = typed_call!(FAMILY, 0x0068_f1d0, super::navmesh::edge_flag(e, tri, 1));
    let second_slot = typed_call!(FAMILY, 0x0068_f2c0, super::navmesh::link(e, tri, 1));
    let first_slot = typed_call!(FAMILY, 0x0068_f2c0, super::navmesh::link(e, tri, 0));
    if first_has_info {
        typed_call!(
            FAMILY,
            0x0069_0e30,
            super::triangle::set_edge_info(e, tri, 1, first_slot)
        );
    } else {
        typed_call!(
            FAMILY,
            0x0069_07d0,
            super::triangle::clear_edge_info_to(e, tri, 1, first_slot)
        );
    }
    if second_has_info {
        typed_call!(
            FAMILY,
            0x0069_0e30,
            super::triangle::set_edge_info(e, tri, 0, second_slot)
        );
    } else {
        typed_call!(
            FAMILY,
            0x0069_07d0,
            super::triangle::clear_edge_info_to(e, tri, 0, second_slot)
        );
    }
    if typed_call!(
        FAMILY,
        0x0069_57d0,
        super::mesh_util::has_packed_edge_bits(e, tri)
    ) {
        // Value word, then the two flag bytes, of edge 0 and edge 1.
        e.with_stack(16, |e, scratch| {
            let (value0, flag0_a, flag0_b) = (scratch, scratch.byte_add(4), scratch.byte_add(5));
            let (value1, flag1_a, flag1_b) = (
                scratch.byte_add(8),
                scratch.byte_add(12),
                scratch.byte_add(13),
            );
            e.call(
                UNPACK_EDGE_BITS,
                &args![tri, 0u32, value0, flag0_a, flag0_b],
            );
            e.call(
                UNPACK_EDGE_BITS,
                &args![tri, 1u32, value1, flag1_a, flag1_b],
            );
            let (v0, a0, b0) = (
                e.mem.u16(value0.addr()),
                e.mem.u8(flag0_a.addr()),
                e.mem.u8(flag0_b.addr()),
            );
            let (v1, a1, b1) = (
                e.mem.u16(value1.addr()),
                e.mem.u8(flag1_a.addr()),
                e.mem.u8(flag1_b.addr()),
            );
            typed_call!(
                FAMILY,
                0x006a_d2f0,
                super::navsearch::side_field_pack(e, tri.cast(), 0, v1, b1, a1)
            );
            typed_call!(
                FAMILY,
                0x006a_d2f0,
                super::navsearch::side_field_pack(e, tri.cast(), 1, v0, b0, a0)
            );
        });
    }
}

// Typed from 006957f0
/// Bounding box of the mesh's vertices as seen through its triangles (`thiscall(mesh, min,
/// max)`): stores the smallest x, y, z at `min` and the largest at `max` (three floats
/// each). Does nothing when the mesh has no triangles.
#[allow(clippy::cast_possible_truncation)] // the triangle index is the exe's 16-bit low word
pub fn mesh_bounds(e: &mut Engine, this: Ptr<NavMesh>, min: Ptr, max: Ptr) {
    if e.call(ARRAY_IS_EMPTY, &args![this.at(NavMesh::triangles)])
        .bool()
    {
        return;
    }
    let first = typed_call!(FAMILY, 0x0055_82f0, super::navmesh::triangle(e, this, 0));
    let start = corner_pointer(e, this, first, 0);
    let mut high = read_point(e, start.addr());
    let mut low = high;
    let mut index = 0u32;
    while index < typed_call!(FAMILY, 0x0055_8200, super::navmesh::triangle_count(e, this)) {
        let tri = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, this, index as u16)
        );
        for corner in 0..3 {
            let vertex = corner_pointer(e, this, tri, corner);
            let vertex = read_point(e, vertex.addr());
            for axis in 0..3 {
                if low[axis] > vertex[axis] {
                    low[axis] = vertex[axis];
                } else if high[axis] < vertex[axis] {
                    high[axis] = vertex[axis];
                }
            }
        }
        index += 1;
    }
    write_point(e, min.addr(), low);
    write_point(e, max.addr(), high);
}

// Typed from 006959b0
/// Rebuilds the mesh's search grid (`thiscall(mesh)`): clears it, and for a mesh with
/// triangles sizes it from the mesh bounds (`006957f0`, `0069d800`) and then lists every
/// triangle in every grid cell it touches. A triangle is listed in a cell when
/// - all its vertices fall in one cell, or
/// - the cell is within the triangle's cell rectangle and one of the vertices' cells, or
///   one vertex lies inside the cell (the second vertex is tested against
///   `Min.y <= third vertex y`, as the game does), or the ray test `00697730` hits one of
///   the cell's four corners, or one of the cell's four sides crosses one of the triangle's
///   three edges (`00696540`).
///
/// The per-triangle minimum and maximum x and y the code also computes are never used and
/// are left out; so is the "listed" flag it keeps.
pub fn rebuild_grid(e: &mut Engine, this: Ptr<NavMesh>) {
    if float_precision() {
        rebuild_grid_at::<f32>(e, this);
    } else {
        rebuild_grid_at::<f64>(e, this);
    }
}

/// [`rebuild_grid`] at the running thread's precision: the cell indexes' offsets are two
/// operations the exe keeps in the x87, so they run in `R`.
#[allow(clippy::cast_possible_truncation)] // the triangle index and corner offset are low words
fn rebuild_grid_at<R: Real>(e: &mut Engine, this: Ptr<NavMesh>) {
    let triangle_count =
        typed_call!(FAMILY, 0x0055_8200, super::navmesh::triangle_count(e, this)) as i32;
    let grid = this.at(NavMesh::grid);
    typed_call!(
        FAMILY,
        0x0069_d2d0,
        super::element_array::grid_reset(e, grid)
    );
    if triangle_count == 0 {
        return;
    }
    // 0: bounds min, 12: bounds max, 24: the four cell corners (12 bytes each), 72: a
    // corner read from the grid, 84: the height out parameter, 96: the four points of the
    // two segments (cell side, triangle edge).
    e.with_stack(144, |e, scratch| {
        let bounds_min = scratch;
        let bounds_max = scratch.byte_add(12);
        let corner_slots = [24u32, 36, 48, 60].map(|offset| scratch.byte_add(offset));
        let corner_out = scratch.byte_add(72);
        let height_out = scratch.byte_add(84);
        let segment_slots = [96u32, 108, 120, 132].map(|offset| scratch.byte_add(offset));

        typed_call!(
            FAMILY,
            0x0069_57f0,
            mesh_bounds(e, this, bounds_min, bounds_max)
        );
        typed_call!(
            FAMILY,
            0x0069_d800,
            super::element_array::grid_setup(
                e,
                grid,
                bounds_min,
                bounds_max,
                triangle_count as u32
            )
        );
        let size = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, grid));
        let column_length = e.get(grid, NavMeshGrid::cell_x);
        let row_length = e.get(grid, NavMeshGrid::cell_y);
        let min_x = e.mem.f32(bounds_min.addr());
        let min_y = e.mem.f32(bounds_min.addr() + 4);
        let ray_limit = float_global(e, FLOAT_MAX);
        let ray_height = float_global(e, HEIGHT_UP);

        for index in 0..triangle_count {
            let triangle = index as u16 as u32;
            let tri = typed_call!(
                FAMILY,
                0x0055_82f0,
                super::navmesh::triangle(e, this, index as u16)
            );
            let mut vertices = [[0f32; 3]; 3];
            let mut cells = [[0u32; 2]; 3];
            for corner in 0..3usize {
                let vertex = corner_pointer(e, this, tri, corner as u32);
                let vertex = read_point(e, vertex.addr());
                vertices[corner] = vertex;
                cells[corner][0] = cell_index::<R>(e, vertex[0], min_x, column_length);
                cells[corner][1] = cell_index::<R>(e, vertex[1], min_y, row_length);
                if cells[corner][0] >= size {
                    cells[corner][0] = size.wrapping_sub(1);
                }
                if cells[corner][1] >= size {
                    cells[corner][1] = size.wrapping_sub(1);
                }
            }
            let (mut cell_min_x, mut cell_max_x) = (cells[0][0], cells[0][0]);
            let (mut cell_min_y, mut cell_max_y) = (cells[0][1], cells[0][1]);
            for cell in &cells[1..] {
                cell_min_x = cell_min_x.min(cell[0]);
                cell_max_x = cell_max_x.max(cell[0]);
                cell_min_y = cell_min_y.min(cell[1]);
                cell_max_y = cell_max_y.max(cell[1]);
            }
            if cell_min_x == cell_max_x && cell_min_y == cell_max_y {
                typed_call!(
                    FAMILY,
                    0x0069_6500,
                    super::navmesh_util_grid::grid_cell_insert(
                        e, grid, triangle, cell_min_x, cell_min_y
                    )
                );
                continue;
            }
            let mut cell_x = cell_min_x;
            while cell_x <= cell_max_x {
                let mut cell_y = cell_min_y;
                while cell_y <= cell_max_y {
                    let vertex_cell = cells.iter().any(|c| c[0] == cell_x && c[1] == cell_y);
                    if vertex_cell {
                        typed_call!(
                            FAMILY,
                            0x0069_6500,
                            super::navmesh_util_grid::grid_cell_insert(
                                e, grid, triangle, cell_x, cell_y
                            )
                        );
                        cell_y += 1;
                        continue;
                    }
                    // The cell's corners: (x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1).
                    let mut corners = [[0f32; 3]; 4];
                    for (n, (dx, dy)) in [(0u32, 0u32), (1, 0), (0, 1), (1, 1)]
                        .into_iter()
                        .enumerate()
                    {
                        let corner = typed_call!(
                            FAMILY,
                            0x0069_d790,
                            super::element_array::grid_cell_corner(
                                e,
                                grid,
                                corner_out,
                                cell_x.wrapping_add(dx),
                                cell_y.wrapping_add(dy)
                            )
                        );
                        corners[n] = read_point(e, corner.addr());
                        write_point(e, corner_slots[n].addr(), corners[n]);
                    }
                    let (low, high) = (corners[0], corners[3]);
                    let (v0, v1, v2) = (vertices[0], vertices[1], vertices[2]);
                    let inside = |v: [f32; 3], y: f32| {
                        v[0] <= high[0] && v[1] <= high[1] && low[0] <= v[0] && low[1] <= y
                    };
                    // The second vertex is tested against its own x and y but the
                    // third vertex's y for the low side.
                    let accepted = inside(v0, v0[1]) || inside(v1, v2[1]) || inside(v2, v2[1]);
                    if accepted {
                        typed_call!(
                            FAMILY,
                            0x0069_6500,
                            super::navmesh_util_grid::grid_cell_insert(
                                e, grid, triangle, cell_x, cell_y
                            )
                        );
                        cell_y += 1;
                        continue;
                    }
                    let mut hit = false;
                    for slot in corner_slots {
                        if typed_call!(
                            FAMILY,
                            0x0069_7730,
                            super::navmesh_util_query::fn_00697730(
                                e,
                                this,
                                triangle as u16,
                                slot,
                                height_out,
                                ray_limit,
                                ray_height
                            )
                        ) {
                            hit = true;
                            break;
                        }
                    }
                    if hit {
                        typed_call!(
                            FAMILY,
                            0x0069_6500,
                            super::navmesh_util_grid::grid_cell_insert(
                                e, grid, triangle, cell_x, cell_y
                            )
                        );
                        cell_y += 1;
                        continue;
                    }
                    // Cell sides in the order bottom, right, top, left; triangle
                    // edges 0-1, 1-2, 2-0.
                    let sides = [(0usize, 1usize), (1, 3), (3, 2), (2, 0)];
                    let edges = [(0usize, 1usize), (1, 2), (2, 0)];
                    let mut crossing = false;
                    'sides: for (from, to) in sides {
                        write_point(e, segment_slots[0].addr(), corners[from]);
                        write_point(e, segment_slots[1].addr(), corners[to]);
                        for (edge_from, edge_to) in edges {
                            write_point(e, segment_slots[2].addr(), vertices[edge_from]);
                            write_point(e, segment_slots[3].addr(), vertices[edge_to]);
                            if typed_call!(
                                FAMILY,
                                0x0069_6540,
                                super::navmesh_util_grid::segments_intersect_2d(
                                    e,
                                    segment_slots[0],
                                    segment_slots[1],
                                    segment_slots[2],
                                    segment_slots[3]
                                )
                            ) {
                                crossing = true;
                                break 'sides;
                            }
                        }
                    }
                    if crossing {
                        typed_call!(
                            FAMILY,
                            0x0069_6500,
                            super::navmesh_util_grid::grid_cell_insert(
                                e, grid, triangle, cell_x, cell_y
                            )
                        );
                    }
                    cell_y += 1;
                }
                cell_x += 1;
            }
        }
    });
}
