//! The search grid's cell insert and triangle-range tests, the copied-point 2D segment test, and
//! the 0x20-byte copy of the request structures: `00696500` appends a triangle to one cell's list,
//! `006965d0` and `006967f0` add and remove a range of triangles over the rectangle of cells their
//! vertices span, `00696540` tests two 2D segments through local `NiPoint2` copies, and `00696ca0`
//! copies the first 0x20 bytes of a structure.
//!
//! Floats as [`super`]'s rule: the bounds scan's and the candidate's comparisons are single tests on
//! loaded floats (plain `f32` on every thread, an unordered operand taking the branch its Rust
//! comparison takes), the point copies and the segment test go to their native callees.

use super::layout::{NavMesh, NavMeshGrid, NavMeshTriangle, SimpleArray};
use super::{float_global, FAMILY, FLOAT_MAX};
use crate::culling::layout::NiPoint3;
use crate::dispatch;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

/// Callees.
const GRID_CELL_OF_POINT: u32 = 0x0069_12a0;
const ARRAY_FIND_WORD: u32 = 0x0069_b240;
const WORD_COMPARATOR: u32 = 0x0069_b2a0;
const WORD_ARRAY_REMOVE: u32 = 0x0069_add0;
/// The float `-FLT_MAX` (`01015f5c`).
const FLOAT_LOWEST: u32 = 0x0101_5f5c;

// Typed from 00696500
/// `NavMeshGrid` method (`thiscall(grid, triangle, x, y)`): appends `triangle` (as a `u16`) to the
/// triangle list of cell `(x, y)`, cell number `y * side + x` (each cell a 0x10-byte list at
/// `cells + cell * 0x10`).
pub fn grid_cell_insert(e: &mut Engine, this: Ptr<NavMeshGrid>, triangle: u32, x: u32, y: u32) {
    let cell_number = y
        .wrapping_mul(e.get(this, NavMeshGrid::side))
        .wrapping_add(x);
    let cell = e
        .get(this, NavMeshGrid::cells)
        .wrapping_add(cell_number << 4);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), triangle);
        typed_call!(
            FAMILY,
            0x0069_1820,
            super::search::push_index(e, Ptr::<SimpleArray>::new(cell), slot)
        );
    });
}

// Typed from 00696540
/// Whether the 2D segments `a`-`b` and `c`-`d` intersect (`cdecl(a, b, c, d)`): each point (three
/// floats; only x and y are used) copied into a local `NiPoint2` (`00452dc0`, built d first, then
/// c, b and a; the frame holds a at +0, b at +8, c at +0x10 and d at +0x18), the four then to
/// `006ba010`.
pub fn segments_intersect_2d(e: &mut Engine, a: Ptr, b: Ptr, c: Ptr, d: Ptr) -> bool {
    e.with_stack(0x20, |e, base| {
        let mut copies = [0u32; 4];
        for (slot, point) in [(3u32, d), (2, c), (1, b), (0, a)] {
            // `FLD`/`FSTP float` push y, then x (a signalling NaN goes quiet).
            let y = x87_quiet(e.mem.f32(point.addr() + 4));
            let x = x87_quiet(e.mem.f32(point.addr()));
            copies[slot as usize] = typed_call!(
                dispatch::FAMILY,
                0x0045_2dc0,
                dispatch::math::point2_new(e, base.byte_add(8 * slot), x, y)
            )
            .addr();
        }
        typed_call!(
            FAMILY,
            0x006b_a010,
            super::geometry::segments_cross(
                e,
                Ptr::<NiPoint3>::new(copies[0]),
                Ptr::<NiPoint3>::new(copies[1]),
                Ptr::<NiPoint3>::new(copies[2]),
                Ptr::<NiPoint3>::new(copies[3]),
            )
        )
    })
}

// Typed from 006965d0
/// Lists triangles `first` to `last` (inclusive) in the search grid (`thiscall(mesh, first,
/// last)`): for each, the smallest and largest x and y of its vertices become grid rows and
/// columns (`006912a0` of both corner points) and the triangle is appended to every cell of that
/// rectangle. Always true.
#[allow(clippy::cast_possible_truncation)]
pub fn grid_range_insert(e: &mut Engine, this: Ptr<NavMesh>, first: u16, last: u16) -> bool {
    let grid = this.at(NavMesh::grid);
    let mut triangle = u32::from(first);
    while triangle <= u32::from(last) {
        let tri = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, this, triangle as u16)
        );
        let (low, high) = triangle_xy_bounds(e, this, tri);
        e.with_stack(0x30, |e, scratch| {
            let low_point = scratch;
            let high_point = scratch.byte_add(0xc);
            write_point(e, low_point, low);
            write_point(e, high_point, high);
            let (row_min, column_min) = (scratch.byte_add(0x18), scratch.byte_add(0x1c));
            let (row_max, column_max) = (scratch.byte_add(0x20), scratch.byte_add(0x24));
            e.call(
                GRID_CELL_OF_POINT,
                &args![grid, low_point, row_min, column_min],
            );
            e.call(
                GRID_CELL_OF_POINT,
                &args![grid, high_point, row_max, column_max],
            );
            let (row_min, column_min) = (e.mem.u32(row_min.addr()), e.mem.u32(column_min.addr()));
            let (row_max, column_max) = (e.mem.u32(row_max.addr()), e.mem.u32(column_max.addr()));
            let mut row = row_min;
            while row <= row_max {
                let mut column = column_min;
                while column <= column_max {
                    let cell = typed_call!(
                        FAMILY,
                        0x0069_67c0,
                        super::navmesh::grid_cell(e, grid, column, row)
                    );
                    if cell != 0 {
                        e.with_stack(4, |e, slot| {
                            e.mem.set_u16(slot.addr(), triangle as u16);
                            typed_call!(
                                FAMILY,
                                0x0069_1820,
                                super::search::push_index(e, Ptr::<SimpleArray>::new(cell), slot)
                            );
                        });
                    }
                    column = column.wrapping_add(1);
                }
                row = row.wrapping_add(1);
            }
        });
        triangle += 1;
    }
    true
}

// Typed from 006967f0
/// The inverse of `006965d0`: removes triangles `first` to `last` (inclusive) from every grid cell
/// of their rectangle (`thiscall(mesh, first, last)`): each triangle is looked up in the cell's
/// list (`0069b240` with the `0069b2a0` comparator) and removed (`0069add0`). Always true.
#[allow(clippy::cast_possible_truncation)]
pub fn grid_range_remove(e: &mut Engine, this: Ptr<NavMesh>, first: u16, last: u16) -> bool {
    let grid = this.at(NavMesh::grid);
    let mut triangle = u32::from(first);
    while triangle <= u32::from(last) {
        let tri = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, this, triangle as u16)
        );
        let (low, high) = triangle_xy_bounds(e, this, tri);
        e.with_stack(0x30, |e, scratch| {
            let low_point = scratch;
            let high_point = scratch.byte_add(0xc);
            write_point(e, low_point, low);
            write_point(e, high_point, high);
            let (row_min, column_min) = (scratch.byte_add(0x18), scratch.byte_add(0x1c));
            let (row_max, column_max) = (scratch.byte_add(0x20), scratch.byte_add(0x24));
            e.call(
                GRID_CELL_OF_POINT,
                &args![grid, low_point, row_min, column_min],
            );
            e.call(
                GRID_CELL_OF_POINT,
                &args![grid, high_point, row_max, column_max],
            );
            let (row_min, column_min) = (e.mem.u32(row_min.addr()), e.mem.u32(column_min.addr()));
            let (row_max, column_max) = (e.mem.u32(row_max.addr()), e.mem.u32(column_max.addr()));
            let mut row = row_min;
            while row <= row_max {
                let mut column = column_min;
                while column <= column_max {
                    let cell = Ptr::<SimpleArray>::new(typed_call!(
                        FAMILY,
                        0x0069_67c0,
                        super::navmesh::grid_cell(e, grid, column, row)
                    ));
                    e.with_stack(4, |e, key| {
                        e.mem.set_u32(key.addr(), triangle);
                        let index = e
                            .call(ARRAY_FIND_WORD, &args![cell, key, 0u32, WORD_COMPARATOR])
                            .u32();
                        e.call(WORD_ARRAY_REMOVE, &args![cell, index, 1u32]);
                    });
                    column = column.wrapping_add(1);
                }
                row = row.wrapping_add(1);
            }
        });
        triangle += 1;
    }
    true
}

// Typed from 00696ca0
/// Copy assignment of the 0x20-byte structure (`thiscall(this, other)`): the 16-byte part
/// (`004a3c90`), then the four words at +0x10 (the first copied as a `float`). Returns `this`.
pub fn copy_20(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let _: Ptr = typed_call!(
        dispatch::FAMILY,
        0x004a_3c90,
        dispatch::math::copy_16(e, this, other)
    );
    let value = e.mem.f32(other.addr() + 0x10);
    e.mem.set_f32(this.addr() + 0x10, value);
    for word in 1..4 {
        let value = e.mem.u32(other.addr() + 0x10 + 4 * word);
        e.mem.set_u32(this.addr() + 0x10 + 4 * word, value);
    }
    this
}

/// Smallest and largest x and y of a triangle's three vertices (z is 0). The minimum starts at
/// `FLT_MAX` and the maximum at `-FLT_MAX`; each vertex widens them with a strict comparison (the
/// `NiPoint3(x, y, 0)` constructor `00416870` builds both points).
fn triangle_xy_bounds(
    e: &mut Engine,
    mesh: Ptr<NavMesh>,
    tri: Ptr<NavMeshTriangle>,
) -> ([f32; 3], [f32; 3]) {
    let flt_max = float_global(e, FLOAT_MAX);
    let negative_flt_max = float_global(e, FLOAT_LOWEST);
    e.with_stack(0x18, |e, scratch| {
        let high_slot = scratch.byte_add(0xc);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, scratch, flt_max, flt_max, 0.0f32)
        );
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, high_slot, negative_flt_max, negative_flt_max, 0.0f32)
        );
        for corner in 0..3 {
            let vertex = corner_pointer(e, mesh, tri, corner);
            let vertex = read_point(e, vertex);
            let low = read_point(e, scratch);
            let high = read_point(e, high_slot);
            if low[0] > vertex[0] {
                e.mem.set_f32(scratch.addr(), vertex[0]);
            }
            if high[0] < vertex[0] {
                e.mem.set_f32(high_slot.addr(), vertex[0]);
            }
            if low[1] > vertex[1] {
                e.mem.set_f32(scratch.addr() + 4, vertex[1]);
            }
            if high[1] < vertex[1] {
                e.mem.set_f32(high_slot.addr() + 4, vertex[1]);
            }
        }
        (read_point(e, scratch), read_point(e, high_slot))
    })
}

/// Address of corner `corner` of triangle `tri`: its vertex index (`0055_82d0`), then the mesh's
/// point of that vertex (`0068_f0a0`).
fn corner_pointer(
    e: &mut Engine,
    mesh: Ptr<NavMesh>,
    tri: Ptr<NavMeshTriangle>,
    corner: u32,
) -> Ptr<NiPoint3> {
    let index = typed_call!(FAMILY, 0x0055_82d0, super::navmesh::vertex(e, tri, corner));
    typed_call!(
        FAMILY,
        0x0068_f0a0,
        super::navmesh::vertex_point(e, mesh, index)
    )
}

/// The three floats at `p` as a point.
fn read_point<T>(e: &Engine, p: Ptr<T>) -> [f32; 3] {
    [
        e.mem.f32(p.addr()),
        e.mem.f32(p.addr() + 4),
        e.mem.f32(p.addr() + 8),
    ]
}

/// Writes a point's three floats at `p`.
fn write_point<T>(e: &mut Engine, p: Ptr<T>, point: [f32; 3]) {
    e.mem.set_f32(p.addr(), point[0]);
    e.mem.set_f32(p.addr() + 4, point[1]);
    e.mem.set_f32(p.addr() + 8, point[2]);
}
