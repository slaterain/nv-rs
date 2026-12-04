//! The `navmesh_util` edge and segment helpers: `NavMesh::FindInterectingEdge2` (`00698160`), the
//! intersection-result and two-point-segment constructors (`00698300`, `00698580`), the two-element
//! array constructor (`006985c0`), the navmesh-info ensure (`006986d0`), the obstacle add
//! (`00698f40`), and the obstacle-footprint triangle scan (`006987d0`).
//!
//! Floats as [`super`]'s rule: every float step here is one operation on two floats, stored (the
//! corner sums and differences of `006987d0` included), so plain `f32` on every thread; the
//! 2D segment tests go to their native callees ([`pov::intersection`], and `00696540` by address).

use super::layout::{NavMesh, NavMeshInfo, NavMeshTriangle, SimpleArray};
use super::{copy_point, double_global, float_global, FAMILY, FLOAT_MAX};
use crate::culling::layout::NiPoint3;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// Callees.
/// `NiPoint3::operator==` (`this`, `other`).
const POINT3_EQUALS: u32 = 0x0043_90c0;
/// The `_vector_constructor_iterator_` (cdecl: array, element size, count, constructor).
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
/// Constructor of the 16-byte element of the two-element array `006985c0` builds.
const ELEMENT_16_CONSTRUCTOR: u32 = 0x006d_5320;
/// The `TES` instance pointer (`TES::GetNavMeshInfoMap` is called on it).
const TES_INSTANCE: u32 = 0x011d_ea10;
/// `TES::GetNavMeshInfoMap`.
const GET_NAV_MESH_INFO_MAP: u32 = 0x0045_af00;
/// The heap.
const HEAP_ALLOCATE: u32 = 0x0040_1000;
/// The navmesh map's pause (`006986d0` calls it with the info and the mesh).
const MAP_PAUSE: u32 = 0x006b_5560;
/// The info's destructor-ish teardown and the cell registration, and the map insert (`006986d0`).
const INFO_TEARDOWN: u32 = 0x006d_3100;
const CELL_REGISTER: u32 = 0x005a_8040;
const MAP_INSERT: u32 = 0x006b_6940;
/// The grid cell of a point (`this`, point, out row, out column).
const GRID_CELL_OF_POINT: u32 = 0x0069_12a0;
/// Index of the first element equal to the key (`this`, key pointer, start, comparator).
const ARRAY_FIND_WORD: u32 = 0x0069_b240;
/// `0069b1b0(a, b)`: whether the 16-bit words at `a` and `b` are equal.
const WORD_EQUALS_COMPARATOR: u32 = 0x0069_b1b0;
/// The lesser and greater of two floats (cdecl), the triangle bounds scan's min and max.
const FLOAT_LESSER: u32 = 0x0040_ebd0;
const FLOAT_GREATER: u32 = 0x0040_4010;
/// Box overlap test of the transformed origin/center against the triangle bounds.
const BOUNDS_OVERLAP: u32 = 0x006d_93d0;
/// Whether a point is inside the reference (`006987d0`'s center test).
const POINT_INSIDE: u32 = 0x006c_3570;
/// Point transformed by a rotation matrix (cdecl: out, point, matrix).
const TRANSFORM_POINT: u32 = 0x004b_3ae0;
/// The float `-FLT_MAX` (`01015f5c`).
const NEGATIVE_FLOAT_MAX: u32 = 0x0101_5f5c;
/// The double added to a triangle bound's z in `006987d0` (`0102e430`).
const Z_PAD: u32 = 0x0102_e430;

/// Corner `corner` of triangle `triangle` of `mesh`, as a pointer to its point
/// (`NavMeshTriangle::GetVertex` `0055_82d0`, then the vertex's point `0068_f0a0`).
#[inline(always)]
fn corner_point(
    e: &mut Engine,
    mesh: Ptr<NavMesh>,
    triangle: Ptr<NavMeshTriangle>,
    corner: u32,
) -> Ptr<NiPoint3> {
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
}

/// The object a counted-pointer reference holds: the word at `reference` (`0055_9450`).
#[inline(always)]
fn ref_object(e: &mut Engine, reference: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, reference)
    ))
}

/// Writes the three floats of `value` at `at` (x, y, z).
#[inline(always)]
#[allow(clippy::cast_possible_truncation)] // the word offset is a small byte count
fn write_point(e: &mut Engine, at: Ptr, value: [f32; 3]) {
    for (i, v) in value.into_iter().enumerate() {
        e.mem.set_f32(at.addr() + 4 * i as u32, v);
    }
}

// Typed from 00698160
/// `NavMesh::FindInterectingEdge2` (Xbox PDB; the typo is the game's; `thiscall(mesh, result,
/// triangle, skip, first, point)`): the first edge of triangle `triangle`, other than `skip` and
/// other than a degenerate (zero length) one, that the 2D segment test `006ba240` (`first`,
/// `point`) crosses. Writes the 20-byte result at `result`: `{3, edge, x, y, z}` with the
/// intersection point, or `{0, -1, ..}` without a crossing (the three floats are not written then:
/// the game leaves uninitialized stack there). Returns `result`.
pub fn nav_mesh_find_interecting_edge2(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    result: Ptr,
    triangle: u16,
    skip: i32,
    first: u32,
    point: Ptr,
) -> Ptr {
    e.with_stack(48, |e, scratch| {
        let points = scratch.cast::<NiPoint3>();
        let intersection = scratch.byte_add(36);
        for corner in 0..3u32 {
            let tri = typed_call!(
                FAMILY,
                0x0055_82f0,
                super::navmesh::triangle(e, this, triangle)
            );
            let vertex = corner_point(e, this, tri, corner);
            copy_point(e, vertex, points.index(corner, 12));
        }
        for edge in 0..3i32 {
            if edge == skip {
                continue;
            }
            let next = if edge + 1 == 3 { 0 } else { edge + 1 };
            let from = points.index(edge as u32, 12);
            let to = points.index(next as u32, 12);
            if e.call(POINT3_EQUALS, &args![from, to]).bool() {
                continue;
            }
            let hit = typed_call!(
                FAMILY,
                0x006b_a240,
                super::pov::intersection(
                    e,
                    from,
                    to,
                    Ptr::<NiPoint3>::new(first),
                    point.cast(),
                    intersection.cast()
                )
            );
            if hit {
                e.mem.set_u32(result.addr(), 3);
                e.mem.set_i32(result.addr() + 4, edge);
                for word in 0..3 {
                    let value = e.mem.u32(intersection.addr() + 4 * word);
                    e.mem.set_u32(result.addr() + 8 + 4 * word, value);
                }
                return;
            }
        }
        e.mem.set_u32(result.addr(), 0);
        e.mem.set_i32(result.addr() + 4, -1);
    });
    result
}

// Typed from 00698300
/// Constructor of the 20-byte intersection result (`thiscall(this)`): default-constructs the
/// `NiPoint3` at +8 (`006815c0`). Returns `this`.
pub fn fn_00698300(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(8))
    );
    this
}

// Typed from 00698580
/// Constructor of a two-point segment (`thiscall(this, first, second)`): copies the three floats at
/// `first` to `this + 0` and those at `second` to `this + 0xC`. Returns `this`.
pub fn fn_00698580(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) -> Ptr {
    for word in 0..3 {
        let value = e.mem.u32(first.addr() + 4 * word);
        e.mem.set_u32(this.addr() + 4 * word, value);
    }
    for word in 0..3 {
        let value = e.mem.u32(second.addr() + 4 * word);
        e.mem.set_u32(this.addr() + 12 + 4 * word, value);
    }
    this
}

// Typed from 006985c0
/// Constructor of the object holding two 16-byte elements at +4 (`thiscall(this)`): runs
/// `_vector_constructor_iterator_` (`00401050`) over them with the element constructor `006d5320`.
/// Returns `this`.
pub fn fn_006985c0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![this.byte_add(4), 0x10u32, 2u32, ELEMENT_16_CONSTRUCTOR],
    );
    this
}

// Typed from 006986d0
/// Ensures a navmesh info entry exists for `this` (`thiscall(mesh)`): the mesh's allocator state
/// (the form id at +0xC) is looked up in the navmesh info map (`0045af00` on the `TES` instance,
/// then `00693d70`); when the mesh has no info yet (`0068efb0`), one is allocated (0x5C bytes from
/// the heap, `0040_1000`), constructed (`006b_46a0`) and registered (`006b_5560`, `006d_3100`,
/// `005a_8040`, `006b_6940`), and true is returned; else the map's info is paused with the mesh
/// and false. Returns whether an info was created.
pub fn fn_006986d0(e: &mut Engine, this: Ptr) -> bool {
    let allocator_state = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let tes = e.global::<Ptr>(TES_INSTANCE);
    let map: Ptr = e.call(GET_NAV_MESH_INFO_MAP, &args![tes]).ptr();
    let info: Ptr = Ptr::new(typed_call!(
        FAMILY,
        0x0069_3d70,
        super::navmesh::reference_by_id(e, map, allocator_state)
    ));
    // 0068efb0 answers a pointer, tested whole (00698719).
    if typed_call!(FAMILY, 0x0068_efb0, super::navmesh::info(e, this.cast())) == 0 {
        let allocation = e.call(HEAP_ALLOCATE, &args![0x5cu32]).u32();
        let created: Ptr = if allocation == 0 {
            Ptr::NULL
        } else {
            typed_call!(
                FAMILY,
                0x006b_46a0,
                super::navmesh::info_new(e, Ptr::<NavMeshInfo>::new(allocation))
            )
            .cast()
        };
        e.call(MAP_PAUSE, &args![created, this]);
        e.call(INFO_TEARDOWN, &args![this, created]);
        e.call(CELL_REGISTER, &args![created, this]);
        let tes = e.global::<Ptr>(TES_INSTANCE);
        let map: Ptr = e.call(GET_NAV_MESH_INFO_MAP, &args![tes]).ptr();
        e.call(MAP_INSERT, &args![map, created]);
        true
    } else {
        e.call(MAP_PAUSE, &args![info, this]);
        false
    }
}

// Typed from 00698f40
/// `NavMesh::AddObstacle` (`thiscall(mesh, obstacle, data)`): runs the obstacle cutter
/// (`006b_bd30`, constructed by `006b_bb80` and destroyed by `006b_bc50`) on a 0x4C-byte stack
/// object for this mesh, and answers its result.
pub fn nav_mesh_add_obstacle(e: &mut Engine, this: Ptr<NavMesh>, obstacle: Ptr, data: Ptr) -> bool {
    e.with_stack(0x4c, |e, cutter| {
        e.call(0x006b_bb80, &args![cutter]);
        let result = e
            .call(0x006b_bd30, &args![cutter, this, obstacle, data])
            .bool();
        e.call(0x006b_bc50, &args![cutter]);
        result
    })
}

// Typed from 006987d0
/// The obstacle-footprint triangle scan (`thiscall(mesh, reference, adjustment, triangles)`): adds
/// triangle indices from the cells covered by the transformed obstacle footprint when the triangle
/// is not disabled (flag 0x20), its bounds (the vertices' min/max, z padded by the double
/// `0102e430`) overlap the footprint's transformed box, and its center (`0055_8220`), vertical
/// ray (`0069_7730`), or one of its edges (each vertex pair transformed into the reference's local
/// frame by `0043_9ef0` and `004b_3ae0`, tested against the footprint's four corners by `00696540`)
/// intersects the footprint. The reference is a counted pointer to the obstacle object; the
/// adjustment a point. C++ exception unwinding is omitted.
#[allow(clippy::cast_possible_truncation)] // the corner index is a byte offset's low word
pub fn fn_006987d0(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    reference: Ptr,
    adjustment: Ptr,
    triangles: Ptr,
) {
    e.with_stack(0x150, |e, scratch| {
        let grid = this.at(NavMesh::grid);
        let min_row = scratch.byte_add(0x00);
        let min_column = scratch.byte_add(0x04);
        let max_row = scratch.byte_add(0x08);
        let max_column = scratch.byte_add(0x0c);
        let reference_object = ref_object(e, reference);
        e.call(
            GRID_CELL_OF_POINT,
            &args![grid, reference_object.byte_add(0x58), min_row, min_column],
        );
        let reference_object = ref_object(e, reference);
        e.call(
            GRID_CELL_OF_POINT,
            &args![grid, reference_object.byte_add(0x64), max_row, max_column],
        );

        let corners = scratch.byte_add(0x10);
        for (index, (x_offset, y_offset, y_sign, x_sign)) in [
            (0x40, 0x44, -1.0f32, -1.0f32),
            (0x40, 0x50, 1.0, -1.0),
            (0x4c, 0x50, 1.0, 1.0),
            (0x4c, 0x44, -1.0, 1.0),
        ]
        .into_iter()
        .enumerate()
        {
            let object = ref_object(e, reference);
            let z = e.mem.f32(object.addr() + 0x48);
            let object = ref_object(e, reference);
            let y = e.mem.f32(object.addr() + y_offset) + e.mem.f32(adjustment.addr() + 4) * y_sign;
            let object = ref_object(e, reference);
            let x = e.mem.f32(object.addr() + x_offset) + e.mem.f32(adjustment.addr()) * x_sign;
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, corners.byte_add(index as u32 * 12), x, y, z)
            );
        }
        let first = ref_object(e, reference);
        let second = ref_object(e, reference);
        let height_delta = e.mem.f32(first.addr() + 0x6c) - e.mem.f32(second.addr() + 0x60);

        let mut row = e.mem.u32(min_row.addr());
        let last_row = e.mem.u32(max_row.addr());
        while row <= last_row {
            let mut column = e.mem.u32(min_column.addr());
            let last_column = e.mem.u32(max_column.addr());
            while column <= last_column {
                let cell_triangles = typed_call!(
                    FAMILY,
                    0x0069_67c0,
                    super::navmesh::grid_cell(e, grid, column, row)
                );
                if cell_triangles != 0 {
                    let cell_triangles = Ptr::new(cell_triangles);
                    let mut item_index = 0;
                    while item_index
                        < typed_call!(
                            leaf::FAMILY,
                            0x0044_ddc0,
                            leaf::word_at_8(e, cell_triangles)
                        )
                    {
                        let item = Ptr::new(typed_call!(
                            FAMILY,
                            0x0069_dec0,
                            super::search::list_element(e, cell_triangles, item_index)
                        ));
                        if e.call(
                            ARRAY_FIND_WORD,
                            &args![triangles, item, 0u32, WORD_EQUALS_COMPARATOR],
                        )
                        .i32()
                            == -1
                        {
                            let triangle_index = e.mem.u16(item.addr());
                            let triangle = typed_call!(
                                FAMILY,
                                0x0055_82f0,
                                super::navmesh::triangle(e, this, triangle_index)
                            );
                            if !typed_call!(
                                FAMILY,
                                0x0069_1140,
                                super::navmesh::has_flags(e, triangle, 0x20)
                            ) {
                                let low = scratch.byte_add(0x70);
                                let high = scratch.byte_add(0x7c);
                                let float_max = float_global(e, FLOAT_MAX);
                                let neg_float_max = float_global(e, NEGATIVE_FLOAT_MAX);
                                write_point(e, low, [float_max; 3]);
                                write_point(e, high, [neg_float_max; 3]);
                                for vertex_index in 0..3u32 {
                                    let vertex = corner_point(e, this, triangle, vertex_index);
                                    for axis in 0..3u32 {
                                        let component = e.mem.f32(vertex.addr() + axis * 4);
                                        let previous_low = e.mem.f32(low.addr() + axis * 4);
                                        let previous_high = e.mem.f32(high.addr() + axis * 4);
                                        let low_value = e
                                            .call(FLOAT_LESSER, &args![previous_low, component])
                                            .f32();
                                        let high_value = e
                                            .call(FLOAT_GREATER, &args![previous_high, component])
                                            .f32();
                                        e.mem.set_f32(low.addr() + axis * 4, low_value);
                                        e.mem.set_f32(high.addr() + axis * 4, high_value);
                                    }
                                }
                                // One operation on the float and the double, stored: the sum as a
                                // double rounded once is the exe's float on every thread.
                                let max_z = to_float(
                                    f64::from(e.mem.f32(high.addr() + 8)) + double_global(e, Z_PAD),
                                );
                                e.mem.set_f32(high.addr() + 8, max_z);
                                let object = ref_object(e, reference);
                                let transformed_center = scratch.byte_add(0x88);
                                typed_call!(
                                    FAMILY,
                                    0x0043_9e90,
                                    super::point::add(
                                        e,
                                        object.byte_add(0x64).cast(),
                                        transformed_center.cast(),
                                        adjustment.cast()
                                    )
                                );
                                let object = ref_object(e, reference);
                                let transformed_origin = scratch.byte_add(0x94);
                                typed_call!(
                                    FAMILY,
                                    0x0043_9ef0,
                                    super::point::subtract(
                                        e,
                                        object.byte_add(0x58).cast(),
                                        transformed_origin.cast(),
                                        adjustment.cast()
                                    )
                                );
                                let bounds_overlap = e
                                    .call(
                                        BOUNDS_OVERLAP,
                                        &args![transformed_origin, transformed_center, low, high],
                                    )
                                    .bool();
                                if bounds_overlap {
                                    // 00698cb7..00698cc5: the triangle is pushed first, then the
                                    // out point (EBP-0x114): GetCenter(out, triangle).
                                    let center = typed_call!(
                                        FAMILY,
                                        0x0055_8220,
                                        super::navmesh::center(
                                            e,
                                            this,
                                            scratch.byte_add(0xac).cast(),
                                            triangle_index
                                        )
                                    );
                                    let center_inside = e
                                        .call(
                                            POINT_INSIDE,
                                            &args![center, reference, height_delta, 128.0f32],
                                        )
                                        .bool();
                                    let mut intersects = center_inside;
                                    if !intersects {
                                        let object = ref_object(e, reference);
                                        let probe_point = object.byte_add(0x10);
                                        let height_out = scratch.byte_add(0x64);
                                        intersects = typed_call!(
                                            FAMILY,
                                            0x0069_7730,
                                            super::navmesh_util_query::fn_00697730(
                                                e,
                                                this,
                                                triangle_index,
                                                probe_point,
                                                height_out,
                                                height_delta,
                                                128.0f32
                                            )
                                        );
                                    }
                                    if !intersects {
                                        for edge in 0..3u32 {
                                            let next = if edge == 2 { 0 } else { edge + 1 };
                                            let first_diff = scratch.byte_add(0xb8);
                                            let first_local = scratch.byte_add(0xd0);
                                            let matrix_object = ref_object(e, reference);
                                            // 00698d81: ADD EAX,0x1c; the rotation matrix
                                            // 004b3ae0 reads is the object's +0x1c.
                                            let transform = matrix_object.byte_add(0x1c);
                                            let translation_object = ref_object(e, reference);
                                            let translation = translation_object.byte_add(0x10);
                                            let first_vertex =
                                                corner_point(e, this, triangle, edge);
                                            typed_call!(
                                                FAMILY,
                                                0x0043_9ef0,
                                                super::point::subtract(
                                                    e,
                                                    first_vertex,
                                                    first_diff.cast(),
                                                    translation.cast()
                                                )
                                            );
                                            let first_local: Ptr = e
                                                .call(
                                                    TRANSFORM_POINT,
                                                    &args![first_local, first_diff, transform],
                                                )
                                                .ptr();
                                            let second_diff = scratch.byte_add(0xc4);
                                            let second_local = scratch.byte_add(0xdc);
                                            let matrix_object = ref_object(e, reference);
                                            // 00698dd5: ADD EAX,0x1c, as for the first vertex.
                                            let transform = matrix_object.byte_add(0x1c);
                                            let translation_object = ref_object(e, reference);
                                            let translation = translation_object.byte_add(0x10);
                                            let second_vertex =
                                                corner_point(e, this, triangle, next);
                                            typed_call!(
                                                FAMILY,
                                                0x0043_9ef0,
                                                super::point::subtract(
                                                    e,
                                                    second_vertex,
                                                    second_diff.cast(),
                                                    translation.cast()
                                                )
                                            );
                                            let second_local: Ptr = e
                                                .call(
                                                    TRANSFORM_POINT,
                                                    &args![second_local, second_diff, transform],
                                                )
                                                .ptr();
                                            for obstacle_edge in 0..4u32 {
                                                let obstacle_next = (obstacle_edge + 1) % 4;
                                                if typed_call!(
                                                    FAMILY,
                                                    0x0069_6540,
                                                    super::navmesh_util_grid::segments_intersect_2d(
                                                        e,
                                                        first_local,
                                                        second_local,
                                                        corners.byte_add(obstacle_edge * 12),
                                                        corners.byte_add(obstacle_next * 12),
                                                    )
                                                ) {
                                                    intersects = true;
                                                    break;
                                                }
                                            }
                                            if intersects {
                                                break;
                                            }
                                        }
                                    }
                                    if intersects {
                                        typed_call!(
                                            FAMILY,
                                            0x0069_1820,
                                            super::search::push_index(
                                                e,
                                                triangles.cast::<SimpleArray>(),
                                                item
                                            )
                                        );
                                    }
                                }
                            }
                        }
                        item_index += 1;
                    }
                }
                column = column.wrapping_add(1);
            }
            row = row.wrapping_add(1);
        }
    });
}
