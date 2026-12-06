//! The geometry of an obstacle cutter's vertices and edges: the free-slot test of an edge record, the
//! three-index setter, the range handed to the navmesh, and the tests of a triangle, an edge and a
//! vertex record against the cutter's vertices, edges and the navmesh's triangles.
//!
//! A vertex record starts with its navmesh vertex index (`u16`). The cutter holds the navmesh (`+0`),
//! a record whose array at `+0x20` lists triangles (`+8`), the vertex records (`+0x1c`) and the edges
//! (`+0x30`, two record pointers each). Floats are only moved here: the sums and scales are the
//! point helpers', the tests the callees'.
//!
//! The obstacle's spatial side: the cells it may touch (`006c1ea0`), the navmeshes it overlaps
//! (`006c2050`), the point-in-box test (`006c3570`), the box and bounds computation from the rigid
//! body (`006c2650`) and the active-flag decision (`006c3440`).

use super::layout::NavMesh;
use super::{navmesh, point, pov, FAMILY};
use crate::culling::layout::NiPoint3;
use crate::dispatch;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// One third (`0106c2dc`, and the rounded-up `0106c2e0`), one half, 128 and 180.
const ONE_THIRD_LOW: u32 = 0x0106_c2dc;
const ONE_THIRD: u32 = 0x0106_c2e0;
const ONE_HALF: u32 = 0x0101_6248;
const FLOAT_128: u32 = 0x0101_e704;
const FLOAT_180: u32 = 0x0106_b158;

/// Callees.
const RANGE_CALL: u32 = 0x0069_67f0;
const LIST_ELEMENT: u32 = 0x005e_eda0;
const POINT_TEST: u32 = 0x006c_3570;
const SEGMENTS_CROSS: u32 = 0x006b_a010;
const TRIANGLE_TEST: u32 = 0x0069_7730;

/// A float constant as the exe pushes it (`FLD`, `FSTP`).
fn constant(e: &Engine, address: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.global::<u32>(address)))
}

/// The navmesh point of the vertex record at `record`.
fn vertex_point(e: &mut Engine, this: Ptr, record: u32) -> Ptr<NiPoint3> {
    let mesh = Ptr::<NavMesh>::new(e.mem.u32(this.addr()));
    let index = e.mem.u16(record);
    typed_call!(FAMILY, 0x0068_f0a0, navmesh::vertex_point(e, mesh, index))
}

/// The vertex record's point copied to `to`.
fn copy_vertex_point(e: &mut Engine, this: Ptr, record: u32, to: u32) {
    let from = vertex_point(e, this, record);
    super::copy_point(e, from, Ptr::new(to));
}

/// The count of the array at `this + offset`.
fn count(e: &mut Engine, this: Ptr, offset: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, this.addr().wrapping_add(offset))
    )
}

/// The word of element `index` of the array at `this + offset`.
fn element(e: &mut Engine, this: Ptr, offset: u32, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, this.addr().wrapping_add(offset), index)
    );
    e.mem.u32(slot)
}

/// `(a + b + c) * factor` into `result` through two temporaries (`00439e90` twice, `0045bb20`).
fn centroid(e: &mut Engine, points: [u32; 3], temporaries: [u32; 2], result: u32, factor: f32) {
    let [a, b, c] = points.map(Ptr::<NiPoint3>::new);
    let [first, second] = temporaries.map(Ptr::<NiPoint3>::new);
    let sum = typed_call!(FAMILY, 0x0043_9e90, point::add(e, a, first, b));
    let sum = typed_call!(FAMILY, 0x0043_9e90, point::add(e, sum, second, c));
    typed_call!(
        dispatch::FAMILY,
        0x0045_bb20,
        dispatch::math::times(e, sum, Ptr::new(result), factor)
    );
}

/// A 2-D point (`00452dc0`) at `to` from the x and y of `from`, each pushed through `FLD`/`FSTP`
/// (a signalling NaN quieted).
fn point2(e: &mut Engine, to: u32, from: Ptr<NiPoint3>) {
    let [y, x] = [NiPoint3::y, NiPoint3::x].map(|axis| x87_quiet(e.get(from, axis)));
    typed_call!(
        dispatch::FAMILY,
        0x0045_2dc0,
        dispatch::math::point2_new(e, Ptr::new(to), x, y)
    );
}

// Typed from 006be0c0
/// Whether an edge record has room (`thiscall(record)`): its first slot (`+8`) free (`0xffff`); with
/// it taken and the second (`+0xa`) free, unless the kind at `+0x10` is 1, 3 or 4.
pub fn edge_has_room(e: &mut Engine, this: Ptr) -> bool {
    let at = this.addr();
    if e.mem.u16(at.wrapping_add(8)) == 0xffff {
        return true;
    }
    if e.mem.u16(at.wrapping_add(0xa)) != 0xffff {
        return false;
    }
    !matches!(e.mem.u32(at.wrapping_add(0x10)), 1 | 3 | 4)
}

// Typed from 006be630
/// Sets three 16-bit values at `+0`, `+2` and `+4` (`thiscall(this, first, second, third)`).
pub fn set_three(e: &mut Engine, this: Ptr, first: u16, second: u16, third: u16) {
    let at = this.addr();
    e.mem.set_u16(at, first);
    e.mem.set_u16(at.wrapping_add(2), second);
    e.mem.set_u16(at.wrapping_add(4), third);
}

// Typed from 006bebd0
/// Hands the record's range to the object at `+0` (`thiscall(this)`): when the record at `+8` has a
/// count (`+0x1c`), `006967f0` with the low half of its start (`+0x18`) and `start + count - 1`.
pub fn hand_range(e: &mut Engine, this: Ptr) {
    let record = e.mem.u32(this.addr().wrapping_add(8));
    let n = e.mem.u32(record.wrapping_add(0x1c));
    if n != 0 {
        let start = e.mem.u32(record.wrapping_add(0x18));
        let last = start.wrapping_add(n).wrapping_sub(1);
        let first = u32::from(e.mem.u16(record.wrapping_add(0x18)));
        let target = e.mem.u32(this.addr());
        e.call(RANGE_CALL, &args![target, first, last]);
    }
}

// Typed from 006bec40
/// Whether the triangle of three vertex records is empty (`thiscall(this, a, b, c)`): false when the
/// triangle test `006b9cf0` (128, 180) passes for any other vertex record's point; else whether
/// `006c3570` fails for the centroid (one third `0106c2dc`) against `this + 4` (128, 180).
pub fn triangle_is_clear(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr, c: Ptr) -> bool {
    e.with_stack(0x64, |e, frame| {
        let frame = frame.addr();
        let (first, second, third) = (frame + 0x4c, frame + 0x30, frame + 0x40);
        copy_vertex_point(e, this, a.addr(), first);
        copy_vertex_point(e, this, b.addr(), second);
        copy_vertex_point(e, this, c.addr(), third);
        let factor = constant(e, ONE_THIRD_LOW);
        centroid(
            e,
            [first, second, third],
            [frame + 0x10, frame + 0x04],
            frame + 0x58,
            factor,
        );
        let mut index = 0u32;
        while index < count(e, this, 0x1c) {
            let record = element(e, this, 0x1c, index);
            copy_vertex_point(e, this, record, frame + 0x20);
            if record != a.addr() && record != b.addr() && record != c.addr() {
                let (above, below) = (constant(e, FLOAT_128), constant(e, FLOAT_180));
                let hit = typed_call!(
                    FAMILY,
                    0x006b_9cf0,
                    pov::height_in(
                        e,
                        Ptr::new(first),
                        Ptr::new(second),
                        Ptr::new(third),
                        Ptr::new(frame + 0x20),
                        Ptr::new(frame + 0x3c),
                        above,
                        below
                    )
                );
                if hit {
                    return false;
                }
            }
            index = index.wrapping_add(1);
        }
        let (above, below) = (constant(e, FLOAT_128), constant(e, FLOAT_180));
        !e.call(
            POINT_TEST,
            &args![frame + 0x58, this.addr().wrapping_add(4), above, below],
        )
        .bool()
    })
}

// Typed from 006bede0
/// Whether the centroid of three vertex records' points (one third `0106c2e0`) lies on a listed
/// triangle (`thiscall(this, a, b, c)`, [`on_listed_triangle`]).
pub fn centroid_on_mesh(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr, c: Ptr) -> bool {
    e.with_stack(0x4c, |e, frame| {
        let frame = frame.addr();
        let (first, second, third) = (frame + 0x40, frame + 0x28, frame + 0x34);
        copy_vertex_point(e, this, a.addr(), first);
        copy_vertex_point(e, this, b.addr(), second);
        copy_vertex_point(e, this, c.addr(), third);
        let factor = constant(e, ONE_THIRD);
        centroid(
            e,
            [first, second, third],
            [frame + 0x10, frame + 0x04],
            frame + 0x1c,
            factor,
        );
        typed_call!(
            FAMILY,
            0x006b_f220,
            on_listed_triangle(e, this, Ptr::new(frame + 0x1c))
        )
    })
}

// Typed from 006beea0
/// Whether an edge may join two vertex records (`thiscall(this, a, b)`): false when both have the
/// byte at `+2` set, or either has it clear and `+6` set; when their `+2` bytes differ, the midpoint
/// (one half, `01016248`) must lie on a listed triangle ([`on_listed_triangle`]). Then from the
/// last edge down: one joining the two either way gives false, one touching either is skipped, and
/// any other whose 2-D segment crosses theirs (`006ba010`) gives false.
pub fn edge_is_clear(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) -> bool {
    let (a, b) = (a.addr(), b.addr());
    if e.mem.u8(a + 2) != 0 && e.mem.u8(b + 2) != 0 {
        return false;
    }
    if e.mem.u8(a + 2) == 0 && e.mem.u8(a + 6) != 0 {
        return false;
    }
    if e.mem.u8(b + 2) == 0 && e.mem.u8(b + 6) != 0 {
        return false;
    }
    e.with_stack(0x50, |e, frame| {
        let frame = frame.addr();
        let point_a = vertex_point(e, this, a);
        let point_b = vertex_point(e, this, b);
        point2(e, frame + 0x48, point_a);
        point2(e, frame + 0x3c, point_b);
        if e.mem.u8(a + 2) != e.mem.u8(b + 2) {
            let sum = typed_call!(
                FAMILY,
                0x0043_9e90,
                point::add(e, point_a, Ptr::new(frame + 0x04), point_b)
            );
            let half = constant(e, ONE_HALF);
            let midpoint = Ptr::new(frame + 0x2c);
            typed_call!(
                dispatch::FAMILY,
                0x0045_bb20,
                dispatch::math::times(e, sum, midpoint, half)
            );
            if !typed_call!(
                FAMILY,
                0x006b_f220,
                on_listed_triangle(e, this, midpoint.cast())
            ) {
                return false;
            }
        }
        let mut index = count(e, this, 0x30).wrapping_sub(1);
        while index != u32::MAX {
            let start = |e: &mut Engine| {
                let edge = element(e, this, 0x30, index);
                e.mem.u32(edge)
            };
            let end = |e: &mut Engine| {
                let edge = element(e, this, 0x30, index);
                e.mem.u32(edge.wrapping_add(4))
            };
            if start(e) == a && end(e) == b {
                return false;
            }
            if start(e) == b && end(e) == a {
                return false;
            }
            let touches = start(e) == a || end(e) == a || start(e) == b || end(e) == b;
            if !touches {
                let from = start(e);
                let from = vertex_point(e, this, from);
                let to = end(e);
                let to = vertex_point(e, this, to);
                point2(e, frame + 0x14, from);
                point2(e, frame + 0x1c, to);
                let crossed = e
                    .call(
                        SEGMENTS_CROSS,
                        &args![frame + 0x48, frame + 0x3c, frame + 0x14, frame + 0x1c],
                    )
                    .bool();
                if crossed {
                    return false;
                }
            }
            index = index.wrapping_sub(1);
        }
        true
    })
}

// Typed from 006bf170
/// The position of the first vertex record whose index is `vertex` (`thiscall(this, vertex)`), or
/// `0xffffffff`.
pub fn record_index(e: &mut Engine, this: Ptr, vertex: u16) -> u32 {
    let mut index = 0u32;
    while index < count(e, this, 0x1c) {
        let record = element(e, this, 0x1c, index);
        if e.mem.u16(record) == vertex {
            return index;
        }
        index = index.wrapping_add(1);
    }
    u32::MAX
}

// Typed from 006bf1d0
/// Whether a vertex record is settled (`thiscall(this, record)`): its byte at `+3` or `+4` set, else
/// whether its point lies on a listed triangle ([`on_listed_triangle`]).
pub fn record_is_settled(e: &mut Engine, this: Ptr, record: Ptr) -> bool {
    let record = record.addr();
    if e.mem.u8(record + 3) != 0 || e.mem.u8(record + 4) != 0 {
        return true;
    }
    let at = vertex_point(e, this, record);
    typed_call!(FAMILY, 0x006b_f220, on_listed_triangle(e, this, at.cast()))
}

// Typed from 006bf220
/// Whether `point` lies on one of the triangles listed at `[this + 8] + 0x20` (`thiscall(this,
/// point)`): the navmesh's test `00697730` (a local, 180, 180) on each until one passes.
pub fn on_listed_triangle(e: &mut Engine, this: Ptr, point: Ptr) -> bool {
    e.with_stack(4, |e, local| {
        let mut index = 0u32;
        loop {
            let list = e.mem.u32(this.addr().wrapping_add(8)).wrapping_add(0x20);
            if index >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) {
                return false;
            }
            let limit = constant(e, FLOAT_180);
            let list = e.mem.u32(this.addr().wrapping_add(8)).wrapping_add(0x20);
            let slot = e.call(LIST_ELEMENT, &args![list, index]).u32();
            let triangle = u32::from(e.mem.u16(slot));
            let mesh = e.mem.u32(this.addr());
            let hit = e
                .call(
                    TRIANGLE_TEST,
                    &args![mesh, triangle, point, local, limit, limit],
                )
                .bool();
            if hit {
                return true;
            }
            index = index.wrapping_add(1);
        }
    })
}

const ARRAY_ADD: u32 = 0x007c_b2e0;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const CELL_ARRAY_CTOR: u32 = 0x006c_6d40;
const CELL_ARRAY_DTOR: u32 = 0x006c_6e00;
const CELL_NAVMESHES: u32 = 0x0070_ec90;
const NAVMESH_ARRAY_GET_BY_INDEX: u32 = 0x0046_4f60;
const NAVMESH_BOUNDS: u32 = 0x0069_69e0;
const NAVMESH_HOLDER_ARRAY_ADD: u32 = 0x0042_f850;
const NAVMESH_HOLDER_DTOR: u32 = 0x0042_fa40;
const GET_WORD_AT_8: u32 = 0x0062_0b80;
const BOX_OVERLAP: u32 = 0x006d_93d0;
const TES_GET_CURRENT_CELL: u32 = 0x0045_7070;
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
const WORLD_SPACE_GET_CELL_FROM_CELL_COORD: u32 = 0x0058_75a0;
const CELL_IS_IN_STATE_SIX: u32 = 0x0045_0ff0;
const FLOAT_TO_INT: u32 = 0x00ec_62c0;
const HAVOK_TRANSFORM_SOURCE: u32 = 0x004b_4f00;
const HAVOK_TRANSFORM_BUILD: u32 = 0x0063_2b40;
const TRANSFORM_DEFAULT: u32 = 0x0047_6a80;
const TRANSFORM_FROM_HAVOK: u32 = 0x0062_4ad0;
const RIGID_BODY_GET_AABB_LOCAL: u32 = 0x00c8_d390;
const MATRIX_TO_EULER_ANGLES: u32 = 0x00a5_92c0;
const AABB_DEFAULT: u32 = 0x0043_7c10;
const HK_VECTOR_TO_POINT3: u32 = 0x0045_8620;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
const POINT3_UNIT_CROSS: u32 = 0x0053_d1a0;
const POINT3_CROSS: u32 = 0x004b_3800;
const MATRIX_TIMES_POINT: u32 = 0x004b_4500;
const MATRIX_TIMES_MATRIX: u32 = 0x0043_f8d0;
const MATRIX_TRANSPOSE: u32 = 0x0047_68c0;
const MATRIX_SET_COLUMN: u32 = 0x0047_69c0;
const MATRIX_GET_COLUMN: u32 = 0x0043_9f50;
const POINT_TIMES_MATRIX: u32 = 0x004b_3ae0;
const FLOAT_REMAINDER: u32 = 0x004b_1500;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const FLOAT_MAX: u32 = 0x0040_4010;
const CLOCK_OBJECT: u32 = 0x011f_6394;
const CLOCK_MILLISECONDS: u32 = 0x0082_5c00;

/// The `ObstacleData` field offsets.
const P_RIGID_BODY: u32 = 0x0c;
const CENTER: u32 = 0x10;
const ORIENTATION: u32 = 0x1c;
const BOX_MIN: u32 = 0x40;
const BOX_MAX: u32 = 0x4c;
const AABB_MIN: u32 = 0x58;
const AABB_MAX: u32 = 0x64;
const I_LAST_UPDATE_TIME: u32 = 0x70;
const B_ACTIVE: u32 = 0x74;

/// Data.
const TES_POINTER: u32 = 0x011d_ea10;
const NEGATIVE_FLOAT_MAX: u32 = 0x0101_5f5c;
const POSITIVE_FLOAT_MAX: u32 = 0x0101_6970;
const CELL_SIZE_FLOAT: u32 = 0x0101_7a3c;
const CELL_SIZE_DOUBLE: u32 = 0x0101_7a10;
const NAVMESH_TOP_MARGIN_DOUBLE: u32 = 0x0102_e430;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const OBSTACLE_MIN_HEIGHT: u32 = 0x0106_c3a4;
const OBSTACLE_MIN_WIDTH: u32 = 0x0106_c3a8;
const BOX_EDGE_MARGIN: u32 = 0x0106_c3ac;
const UP_VECTOR: u32 = 0x011a_9484;

/// `NiPointer::operator->`: the pointer held in the slot.
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// `BSSimpleArray::GetSize`.
fn array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// `BSSimpleArray::operator[]`: the address of element `index`.
fn array_at(e: &mut Engine, array: u32, index: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    )
}

/// A list or queue operation that takes the address of a word value.
fn list_operation(e: &mut Engine, operation: u32, list: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        e.call(operation, &args![list, slot]);
    })
}

/// `a < b` as the x87 compare says it: false when either is not a number.
fn is_less(a: f32, b: f32) -> bool {
    a.partial_cmp(&b) == Some(std::cmp::Ordering::Less)
}

/// `_ftol2_sse` on a `float` the game holds in `ST0`: the integer part.
fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    e.call(FLOAT_TO_INT, &args![f64::from(value)]).i32()
}

/// `fabs` (`00408840`) of a `float`.
fn float_abs(e: &mut Engine, value: f32) -> f32 {
    typed_call!(FAMILY, 0x0040_8840, super::point::abs(e, value))
}

/// Copies the three words of a point (`NiPoint3`) from `from` to `to`.
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for index in 0..3 {
        let value = e.mem.u32(from + 4 * index);
        e.mem.set_u32(to + 4 * index, value);
    }
}

/// The eight corners at `corners` (12 bytes each) folded into the bounds `minimum` / `maximum`
/// (three floats each): the `min` helper (`0040ebd0`) on the three coordinates of every corner,
/// then the `max` helper (`00404010`).
fn grow_bounds(e: &mut Engine, minimum: u32, maximum: u32, corners: u32) {
    for index in 0..8u32 {
        let corner = corners + 12 * index;
        for axis in 0..3u32 {
            let current = e.mem.f32(minimum + 4 * axis);
            let value = e.mem.f32(corner + 4 * axis);
            let result = e.call(FLOAT_MIN, &args![current, value]).f32();
            e.mem.set_f32(minimum + 4 * axis, result);
        }
        for axis in 0..3u32 {
            let current = e.mem.f32(maximum + 4 * axis);
            let value = e.mem.f32(corner + 4 * axis);
            let result = e.call(FLOAT_MAX, &args![current, value]).f32();
            e.mem.set_f32(maximum + 4 * axis, result);
        }
    }
}

// Typed from 006c1ea0
/// `NavMeshObstacleManager::GetCellListForObstacle` (Xbox PDB; `cdecl`, a plain function): empties
/// `cells`, then adds to it the cells the obstacle (`obstacle` is the address of its
/// `NiPointer<ObstacleData>`) may touch. Returns false when there is no current cell. In an
/// interior only the current cell is added. Outside, the cell coordinates of the obstacle's
/// `Center` give a 3 by 3 block of cells around it: a cell of the current world space that is in
/// state six (`00450ff0`) is added when the box of its square (`4096` units a side, the full
/// height range) overlaps the obstacle's world bounds (`006d93d0`). The stack argument order is
/// `(obstacle, cells)`.
#[allow(clippy::cast_possible_truncation)] // The exe's cell coordinates are floats kept as words.
pub fn get_cell_list_for_obstacle(e: &mut Engine, obstacle: u32, cells: u32) -> bool {
    e.call(ARRAY_CLEAR, &args![cells, 0u32]);
    let tes = e.global::<u32>(TES_POINTER);
    let current = e.call(TES_GET_CURRENT_CELL, &args![tes]).u32();
    if current == 0 {
        return false;
    }
    if e.call(CELL_IS_INTERIOR, &args![current]).bool() {
        list_operation(e, ARRAY_ADD, cells, current);
        return true;
    }
    let data = pointer_get(e, obstacle);
    let center_x = e.mem.f32(data + CENTER);
    let around_x = float_to_int(e, center_x) >> 12;
    let data = pointer_get(e, obstacle);
    let center_y = e.mem.f32(data + CENTER + 4);
    let around_y = float_to_int(e, center_y) >> 12;
    let mut cell_x = around_x - 1;
    while cell_x <= around_x + 1 {
        let mut cell_y = around_y - 1;
        while cell_y <= around_y + 1 {
            let world_space = e.call(CELL_GET_WORLD_SPACE, &args![current]).u32();
            let cell = e
                .call(
                    WORLD_SPACE_GET_CELL_FROM_CELL_COORD,
                    &args![world_space, cell_x, cell_y],
                )
                .u32();
            if cell != 0 && e.call(CELL_IS_IN_STATE_SIX, &args![cell]).bool() {
                e.with_stack(0x18, |e, frame| {
                    let low = frame.addr();
                    let high = low + 12;
                    let lowest = e.global::<f32>(NEGATIVE_FLOAT_MAX);
                    typed_call!(
                        leaf::FAMILY,
                        0x0041_6870,
                        leaf::point3_new(
                            e,
                            low,
                            cell_x.wrapping_shl(12) as f32,
                            cell_y.wrapping_shl(12) as f32,
                            lowest
                        )
                    );
                    let highest = e.global::<f32>(POSITIVE_FLOAT_MAX);
                    let cell_size = e.global::<f64>(CELL_SIZE_DOUBLE);
                    let high_y = (e.mem.f32(low + 4) as f64 + cell_size) as f32;
                    let high_x = (e.mem.f32(low) as f64 + cell_size) as f32;
                    typed_call!(
                        leaf::FAMILY,
                        0x0041_6870,
                        leaf::point3_new(e, high, high_x, high_y, highest)
                    );
                    let data = pointer_get(e, obstacle);
                    let bounds_max = data + AABB_MAX;
                    let data = pointer_get(e, obstacle);
                    let bounds_min = data + AABB_MIN;
                    if e.call(BOX_OVERLAP, &args![low, high, bounds_min, bounds_max])
                        .bool()
                    {
                        list_operation(e, ARRAY_ADD, cells, cell);
                    }
                });
            }
            cell_y += 1;
        }
        cell_x += 1;
    }
    true
}

// Typed from 006c2050
/// The navmeshes an obstacle overlaps (`cdecl`): `obstacle` is the address of its
/// `NiPointer<ObstacleData>`, `found` an array of navmesh holders that this adds to. For every cell
/// of [`get_cell_list_for_obstacle`] and every navmesh of the cell (`0070ec90` is its navmesh
/// array, `00464f60` the element in a holder): `006969e0` fills the navmesh's bounds; with the top
/// raised by `128.0` the bounds are tested against the obstacle's world bounds (`006d93d0`) and an
/// overlapping navmesh is added to `found` (`0042f850`). Always returns true.
#[allow(clippy::cast_possible_truncation)] // The exe raises the navmesh's top through a double.
pub fn overlapping_navmeshes(e: &mut Engine, obstacle: u32, found: u32) -> bool {
    e.with_stack(0x60, |e, frame| {
        let frame = frame.addr() + 0x60;
        let low = frame - 0x18;
        let high = frame - 0x24;
        let cells = frame - 0x38;
        let first_holder = frame - 0x4c;
        let second_holder = frame - 0x50;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, low));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, high));
        e.call(CELL_ARRAY_CTOR, &args![cells, 0x20u32, 0u32, 0u32]);
        if typed_call!(
            FAMILY,
            0x006c_1ea0,
            get_cell_list_for_obstacle(e, obstacle, cells)
        ) {
            let mut cell_index = 0;
            while cell_index < array_size(e, cells) {
                let element = array_at(e, cells, cell_index);
                let cell = e.mem.u32(element);
                let navmeshes = e.call(CELL_NAVMESHES, &args![cell]).u32();
                if navmeshes != 0 {
                    let mut navmesh_index = 0;
                    while navmesh_index < e.call(GET_WORD_AT_8, &args![navmeshes]).u32() {
                        let holder = e
                            .call(
                                NAVMESH_ARRAY_GET_BY_INDEX,
                                &args![navmeshes, first_holder, navmesh_index],
                            )
                            .u32();
                        let navmesh = pointer_get(e, holder);
                        let bounds_known =
                            e.call(NAVMESH_BOUNDS, &args![navmesh, low, high]).bool();
                        e.call(NAVMESH_HOLDER_DTOR, &args![first_holder]);
                        if bounds_known {
                            let top = e.mem.f32(high + 8);
                            let margin = e.global::<f64>(NAVMESH_TOP_MARGIN_DOUBLE);
                            e.mem.set_f32(high + 8, (f64::from(top) + margin) as f32);
                            let data = pointer_get(e, obstacle);
                            let bounds_max = data + AABB_MAX;
                            let data = pointer_get(e, obstacle);
                            let bounds_min = data + AABB_MIN;
                            if e.call(BOX_OVERLAP, &args![low, high, bounds_min, bounds_max])
                                .bool()
                            {
                                let holder = e
                                    .call(
                                        NAVMESH_ARRAY_GET_BY_INDEX,
                                        &args![navmeshes, second_holder, navmesh_index],
                                    )
                                    .u32();
                                e.call(NAVMESH_HOLDER_ARRAY_ADD, &args![found, holder]);
                                e.call(NAVMESH_HOLDER_DTOR, &args![second_holder]);
                            }
                        }
                        navmesh_index += 1;
                    }
                }
                cell_index += 1;
            }
        }
        e.call(CELL_ARRAY_DTOR, &args![cells]);
        true
    })
}

// Typed from 006c3570
/// Whether a point lies inside an obstacle's box, with a vertical range (`cdecl`): `point` is the
/// address of a `NiPoint3`, `slot` the address of the obstacle's `NiPointer<ObstacleData>`. The
/// point relative to `Center`, turned into the obstacle's frame with `Orientation` (`004b3ae0`,
/// vector times matrix), must have its z not below `-below`, not above `above`, and its x and y
/// inside `BoxMin` and `BoxMax`. An unordered comparison does not reject the point.
pub fn point_in_obstacle_box(
    e: &mut Engine,
    point_arg: u32,
    slot: u32,
    below: f32,
    above: f32,
) -> bool {
    e.with_stack(0x20, |e, frame| {
        let relative = frame.addr();
        let local = frame.addr() + 0x0c;
        let data = pointer_get(e, slot);
        let orientation = data + ORIENTATION;
        let data = pointer_get(e, slot);
        let center = data + CENTER;
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, Ptr::new(point_arg), Ptr::new(relative), Ptr::new(center))
        );
        e.call(POINT_TIMES_MATRIX, &args![local, relative, orientation]);
        let (x, y, z) = (e.mem.f32(local), e.mem.f32(local + 4), e.mem.f32(local + 8));
        if z < -below {
            return false;
        }
        if above < z {
            return false;
        }
        let data = pointer_get(e, slot);
        if x < e.mem.f32(data + BOX_MIN) {
            return false;
        }
        let data = pointer_get(e, slot);
        if e.mem.f32(data + BOX_MAX) < x {
            return false;
        }
        let data = pointer_get(e, slot);
        if y < e.mem.f32(data + BOX_MIN + 4) {
            return false;
        }
        let data = pointer_get(e, slot);
        if e.mem.f32(data + BOX_MAX + 4) < y {
            return false;
        }
        true
    })
}

// Typed from 006c2650
/// Computes the box and the bounds of an `ObstacleData` from its rigid body (`cdecl`, `data` the
/// `ObstacleData`). False, with nothing changed, when `pRigidBody` is null or its Havok object
/// (`00620b80`) is. Otherwise: the rigid body's transform is read into a local `NiTransform`, its
/// local aabb (`GetAabbLocal`) turned into the points `lower` and `upper`, and `Center` set to the
/// transform's translation. The three columns of the transform's rotation become `u` (the column
/// with the largest `|z|`), `v` (the next column, cyclically) and `w` (the other one); `u` and `v`
/// are negated when `u.z` is negative, `u` is then replaced by `(0, 0, 1)` (`011a9484`), `w = unit
/// cross(u, v)` and `v = -(w x u)`; `v`, `w`, `u` become the columns `0`, `1`, `2` of `Orientation`.
/// The eight corners of the aabb are mapped by `transpose(Orientation) * rotation` into the
/// obstacle's frame, then to world space (`Orientation * corner + Center`); a world corner whose x
/// or y is within `15.0` of a multiple of `4096.0` (a cell border) is moved by `30.0` and its local
/// counterpart recomputed. `BoxMin` and `BoxMax` are the bounds of the local corners, `aabbMin` and
/// `aabbMax` those of the world corners, and `iLastUpdateTime` is set from the clock (`00825c00` on
/// `011f6394`). Returns true.
#[allow(clippy::cast_possible_truncation)] // The exe pushes the cell-border coordinate via a double.
pub fn prepare_obstacle(e: &mut Engine, data: u32) -> bool {
    let rigid_body = pointer_get(e, data + P_RIGID_BODY);
    if rigid_body == 0 {
        return false;
    }
    let havok_object = e.call(GET_WORD_AT_8, &args![rigid_body]).u32();
    if havok_object == 0 {
        return false;
    }
    e.with_stack(0x400, |e, frame| {
        // `at(n)` is the address of the local the game keeps `n` bytes below its frame pointer.
        let top = frame.addr() + 0x400;
        let at = |below: u32| top - below;
        let orientation = data + ORIENTATION;
        let center = data + CENTER;
        let transform = at(0x84);
        let transform_translation = at(0x60);
        let transform_scale = at(0x54);
        let transform_source = at(0x50);
        let aabb = at(0xb0);
        let lower = at(0xc8);
        let upper = at(0xd4);
        let columns = at(0xf8);
        let (u, w, v) = (at(0x108), at(0x114), at(0x120));
        let corners_local = at(0x220);
        let corners_world = at(0x340);

        let source = e.call(HAVOK_TRANSFORM_SOURCE, &args![havok_object]).u32();
        e.call(HAVOK_TRANSFORM_BUILD, &args![transform_source, source]);
        e.call(TRANSFORM_DEFAULT, &args![transform]);
        e.mem.set_f32(transform_scale, 1.0);
        e.call(TRANSFORM_FROM_HAVOK, &args![transform, transform_source]);
        e.call(AABB_DEFAULT, &args![aabb]);
        e.call(RIGID_BODY_GET_AABB_LOCAL, &args![rigid_body, aabb]);
        e.call(
            MATRIX_TO_EULER_ANGLES,
            &args![transform, at(0xbc), at(0xb8), at(0xb4)],
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, lower));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, upper));
        e.call(HK_VECTOR_TO_POINT3, &args![lower, aabb]);
        e.call(HK_VECTOR_TO_POINT3, &args![upper, aabb + 0x10]);
        copy_point(e, center, transform_translation);

        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![columns, 12u32, 3u32, POINT3_DEFAULT_ADDR],
        );
        for index in 0..3 {
            e.call(
                MATRIX_GET_COLUMN,
                &args![transform, index, columns + 12 * index],
            );
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, u));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, w));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, v));

        // Which columns become `u`, `v` and `w`, by the size of their z.
        let first_z = e.mem.f32(columns + 8);
        let second_z = e.mem.f32(columns + 20);
        let third_z = e.mem.f32(columns + 32);
        let first_abs = float_abs(e, first_z);
        let second_abs = float_abs(e, second_z);
        let (u_column, v_column, w_column) = if second_abs < first_abs {
            let first_abs = float_abs(e, first_z);
            let third_abs = float_abs(e, third_z);
            if third_abs < first_abs {
                (0, 1, 2)
            } else {
                (2, 0, 1)
            }
        } else {
            let second_abs = float_abs(e, second_z);
            let third_abs = float_abs(e, third_z);
            if third_abs < second_abs {
                (1, 2, 0)
            } else {
                (2, 0, 1)
            }
        };
        copy_point(e, u, columns + 12 * u_column);
        copy_point(e, v, columns + 12 * v_column);
        copy_point(e, w, columns + 12 * w_column);

        let zero = e.global::<f64>(ZERO_DOUBLE);
        if f64::from(e.mem.f32(u + 8)) < zero {
            let negated = typed_call!(
                FAMILY,
                0x004a_0bd0,
                super::point::negated(e, Ptr::new(u), Ptr::new(at(0x144)))
            )
            .addr();
            copy_point(e, u, negated);
            let negated = typed_call!(
                FAMILY,
                0x004a_0bd0,
                super::point::negated(e, Ptr::new(v), Ptr::new(at(0x150)))
            )
            .addr();
            copy_point(e, v, negated);
        }
        copy_point(e, u, UP_VECTOR);
        let cross = e.call(POINT3_UNIT_CROSS, &args![u, at(0x15c), v]).u32();
        copy_point(e, w, cross);
        let cross = e.call(POINT3_CROSS, &args![w, at(0x174), u]).u32();
        let negated = typed_call!(
            FAMILY,
            0x004a_0bd0,
            super::point::negated(e, Ptr::new(cross), Ptr::new(at(0x168)))
        )
        .addr();
        copy_point(e, v, negated);
        e.call(MATRIX_SET_COLUMN, &args![orientation, 0u32, v]);
        e.call(MATRIX_SET_COLUMN, &args![orientation, 1u32, w]);
        e.call(MATRIX_SET_COLUMN, &args![orientation, 2u32, u]);

        // The aabb's eight corners in the obstacle's frame.
        let transposed = e
            .call(MATRIX_TRANSPOSE, &args![orientation, at(0x1bc)])
            .u32();
        let local_rotation = at(0x198);
        e.call(
            MATRIX_TIMES_MATRIX,
            &args![transposed, local_rotation, transform],
        );
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![corners_local, 12u32, 8u32, POINT3_DEFAULT_ADDR],
        );
        // (x from upper, y from upper, z from upper, the corner's temporary point, its temporary
        // result), the corners in the order of the game.
        let corners: [(bool, bool, bool, u32, u32); 8] = [
            (false, false, false, 0x22c, 0x238),
            (true, false, false, 0x244, 0x250),
            (false, true, false, 0x25c, 0x268),
            (true, true, false, 0x274, 0x280),
            (false, false, true, 0x28c, 0x298),
            (true, false, true, 0x2a4, 0x2b0),
            (false, true, true, 0x2bc, 0x2c8),
            (true, true, true, 0x2d4, 0x2e0),
        ];
        for index in 0..8u32 {
            let (x_upper, y_upper, z_upper, corner_point, result) = corners[index as usize];
            let pick =
                |upper_side: bool, axis: u32| (if upper_side { upper } else { lower }) + 4 * axis;
            let z = e.mem.f32(pick(z_upper, 2));
            let y = e.mem.f32(pick(y_upper, 1));
            let x = e.mem.f32(pick(x_upper, 0));
            let corner = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, at(corner_point), x, y, z)
            );
            let mapped = e
                .call(
                    MATRIX_TIMES_POINT,
                    &args![local_rotation, at(result), corner],
                )
                .u32();
            copy_point(e, corners_local + 12 * index, mapped);
        }

        // ... and in world space.
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![corners_world, 12u32, 8u32, POINT3_DEFAULT_ADDR],
        );
        for index in 0..8u32 {
            let rotated = e
                .call(
                    MATRIX_TIMES_POINT,
                    &args![orientation, at(0x35c), corners_local + 12 * index],
                )
                .u32();
            let moved = typed_call!(
                FAMILY,
                0x0043_9e90,
                super::point::add(e, Ptr::new(rotated), Ptr::new(at(0x350)), Ptr::new(center))
            )
            .addr();
            copy_point(e, corners_world + 12 * index, moved);
        }
        let to_local = at(0x380);
        e.call(MATRIX_TRANSPOSE, &args![orientation, to_local]);
        let cell_size = e.global::<f32>(CELL_SIZE_FLOAT);
        let edge = e.global::<f32>(BOX_EDGE_MARGIN);
        for index in 0..8u32 {
            let world = corners_world + 12 * index;
            // x, then y: a coordinate near a cell border is pushed past it.
            for (axis, difference, result) in [(0u32, 0x390u32, 0x39cu32), (1, 0x3a8, 0x3b4)] {
                let coordinate = e.mem.f32(world + 4 * axis);
                let remainder = e.call(FLOAT_REMAINDER, &args![coordinate, cell_size]).f32();
                if float_abs(e, remainder) < edge {
                    let pushed = (f64::from(edge) + f64::from(edge) + f64::from(coordinate)) as f32;
                    e.mem.set_f32(world + 4 * axis, pushed);
                    let offset = typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(
                            e,
                            Ptr::new(world),
                            Ptr::new(at(difference)),
                            Ptr::new(center)
                        )
                    )
                    .addr();
                    let mapped = e
                        .call(MATRIX_TIMES_POINT, &args![to_local, at(result), offset])
                        .u32();
                    copy_point(e, corners_local + 12 * index, mapped);
                }
            }
        }

        // The bounds of the local corners (`BoxMin`, `BoxMax`) ...
        let highest = e.global::<f32>(POSITIVE_FLOAT_MAX);
        let lowest = e.global::<f32>(NEGATIVE_FLOAT_MAX);
        let box_min = data + BOX_MIN;
        let box_max = data + BOX_MAX;
        let start = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0x3c0), highest, highest, highest)
        );
        copy_point(e, box_min, start);
        let start = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0x3cc), lowest, lowest, lowest)
        );
        copy_point(e, box_max, start);
        grow_bounds(e, box_min, box_max, corners_local);

        // ... and of the world corners (`aabbMin`, `aabbMax`).
        let aabb_min = data + AABB_MIN;
        let aabb_max = data + AABB_MAX;
        let start = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0x3dc), highest, highest, highest)
        );
        copy_point(e, aabb_min, start);
        let start = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0x3e8), lowest, lowest, lowest)
        );
        copy_point(e, aabb_max, start);
        grow_bounds(e, aabb_min, aabb_max, corners_world);

        let now = e.call(CLOCK_MILLISECONDS, &args![CLOCK_OBJECT]).u32();
        e.mem.set_u32(data + I_LAST_UPDATE_TIME, now);
        true
    })
}

/// The default point constructor passed to `_vector_constructor_iterator_` (`00401050`).
const POINT3_DEFAULT_ADDR: u32 = 0x0068_15c0;

// Typed from 006c3440
/// Decides whether an obstacle counts (`cdecl`, `slot` is the address of its
/// `NiPointer<ObstacleData>`): with the size `aabbMax - aabbMin` of its world bounds, `bActive` is
/// cleared when the height is under `48.0`, set when it is `96.0` or more, and otherwise set when
/// the width or the depth is `16.0` or more (cleared for a bound that is both low and thin).
pub fn refresh_obstacle(e: &mut Engine, slot: u32) {
    e.with_stack(0x10, |e, size| {
        let size = size.addr();
        let data = pointer_get(e, slot);
        let minimum = data + AABB_MIN;
        let data = pointer_get(e, slot);
        let maximum = data + AABB_MAX;
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, Ptr::new(maximum), Ptr::new(size), Ptr::new(minimum))
        );
        let (x, y, z) = (e.mem.f32(size), e.mem.f32(size + 4), e.mem.f32(size + 8));
        let minimum_height = e.global::<f32>(OBSTACLE_MIN_HEIGHT);
        let minimum_width = e.global::<f32>(OBSTACLE_MIN_WIDTH);
        let active = if z < minimum_height {
            false
        } else {
            // The comparisons are unordered-true (`FCOMPP` then `JNZ` / `JP`).
            let double_height = minimum_height + minimum_height;
            !is_less(z, double_height) || !is_less(x, minimum_width) || !is_less(y, minimum_width)
        };
        let data = pointer_get(e, slot);
        e.mem.set_u8(data + B_ACTIVE, u8::from(active));
    });
}
