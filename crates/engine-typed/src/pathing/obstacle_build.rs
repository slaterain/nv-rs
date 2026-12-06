//! An obstacle's build and geometry: the cells it may touch (`006c1ea0`), the navmeshes it overlaps
//! (`006c2050`), its box and bounds from its rigid body (`006c2650`), whether it counts
//! (`006c3440`), the refill of a reference's obstacle array (`006c34f0`, `006c3520`) and the test of
//! a point against its box (`006c3570`).
//!
//! An obstacle is passed as the address of its `NiPointer<ObstacleData>` (`slot`), except to
//! `006c2650`, which takes the `ObstacleData` itself. The locals the exe passes by address live in a
//! stack frame laid out as the translation's.
//!
//! Floats: every comparison is of stored floats, written as the branch the exe's `FCOM` and flag
//! test take (a NaN goes the exe's way). The sums are each one addition of two float values (a
//! coordinate and the exe's double `128.0` or `4096.0`, or a coordinate and `15 + 15`), done in
//! `f64` and stored to a float: two floats' sum rounded to 53 bits and then to 24 rounds as when
//! rounded once to 24, so this is the exe's float on either thread. The matrix and point maths are
//! the callees'.

use super::obstacle_data::{
    AABB_MAX, AABB_MIN, BOX_MAX, BOX_MIN, B_ACTIVE, CENTER, ORIENTATION, P_RIGID_BODY,
};
use super::{
    copy_point, double_global, float_global, navmesh, obstacle_ops, point, FAMILY, FLOAT_MAX,
};
use crate::culling::layout::{NiMatrix3, NiPoint3};
use crate::native::to_float;
use crate::{crt, dispatch, draw_f, extra_data, game_update, multibound, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The `TES` singleton's pointer, `-FLT_MAX`, the cell's side as a float and as a double, the
/// double `128.0` the navmesh's top is raised by, the double `0.0`, the obstacle's thresholds `48.0`
/// (height), `16.0` (width) and `15.0` (the margin to a cell border), the up vector `(0, 0, 1)` and
/// the clock.
const TES_POINTER: u32 = 0x011d_ea10;
const FLOAT_LOWEST: u32 = 0x0101_5f5c;
const CELL_SIZE_FLOAT: u32 = 0x0101_7a3c;
const CELL_SIZE_DOUBLE: u32 = 0x0101_7a10;
const NAVMESH_TOP_MARGIN: u32 = 0x0102_e430;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const MIN_HEIGHT: u32 = 0x0106_c3a4;
const MIN_WIDTH: u32 = 0x0106_c3a8;
const BORDER_MARGIN: u32 = 0x0106_c3ac;
const UP_VECTOR: u32 = 0x011a_9484;
const CLOCK: u32 = 0x011f_6394;

/// `ObstacleData::iLastUpdateTime`, and the `ReferenceObstacleArray`'s `iFormID` and `Obstacles`.
const LAST_UPDATE_TIME: u32 = 0x70;
const FORM_ID: u32 = 0x08;
const OBSTACLES: u32 = 0x0c;

/// The reference's 3D node (virtual slot `0x1d0`).
const REFERENCE_NODE_SLOT: u32 = 0x1d0;

/// Callees outside the native families.
const TES_CURRENT_CELL: u32 = 0x0045_7070;
const CELL_WORLD_SPACE: u32 = 0x0054_ddd0;
const WORLD_SPACE_CELL_AT: u32 = 0x0058_75a0;
const ARRAY_ADD: u32 = 0x007c_b2e0;
const BOX_OVERLAP: u32 = 0x006d_93d0;
const CELL_ARRAY_CTOR: u32 = 0x006c_6d40;
const CELL_ARRAY_DTOR: u32 = 0x006c_6e00;
const NAVMESH_HOLDER_AT: u32 = 0x0046_4f60;
const OBSTACLE_ARRAY_EMPTY: u32 = 0x006c_6200;
const HAVOK_TRANSFORM_SOURCE: u32 = 0x004b_4f00;
const HAVOK_TRANSFORM_BUILD: u32 = 0x0063_2b40;
const TRANSFORM_FROM_HAVOK: u32 = 0x0062_4ad0;
const AABB_NEW: u32 = 0x0043_7c10;
const RIGID_BODY_AABB_LOCAL: u32 = 0x00c8_d390;
const MATRIX_TO_EULER_ANGLES: u32 = 0x00a5_92c0;
const HK_VECTOR_TO_POINT: u32 = 0x0045_8620;
const MATRIX_GET_COLUMN: u32 = 0x0043_9f50;
const POINT_UNIT_CROSS: u32 = 0x0053_d1a0;
const POINT_CROSS: u32 = 0x004b_3800;
const FLOAT_REMAINDER: u32 = 0x004b_1500;
/// `NiPoint3::NiPoint3` (`006815c0`), the constructor the vector constructor runs on each element.
const POINT_NEW: u32 = 0x0068_15c0;

/// `NiPointer::operator->`: the pointer held in the slot.
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// `BSSimpleArray::Add` of a local holding `value` (`007cb2e0`, `thiscall(array, &value)`).
fn add_word(e: &mut Engine, array: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        e.call(ARRAY_ADD, &args![array, slot]);
    });
}

/// The cell coordinate of an obstacle's centre on one axis (`axis` the offset of `Center`'s x or
/// y): the float truncated (`_ftol2_sse`), then shifted right by 12 (a cell is 4096 units).
fn cell_coordinate(e: &mut Engine, slot: u32, axis: u32) -> i32 {
    let data = pointer_get(e, slot);
    let value = f64::from(e.mem.f32(data + axis));
    let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value));
    i32::from_ne_bytes(crt::low_word(whole).to_ne_bytes()) >> 12
}

/// `fabs` of a float (`00408840`).
fn abs(e: &mut Engine, value: f32) -> f32 {
    typed_call!(FAMILY, 0x0040_8840, point::abs(e, value))
}

/// `NiPoint3(x, y, z)` at `at` (`00416870`); returns `at`.
fn new_point(e: &mut Engine, at: u32, x: f32, y: f32, z: f32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0041_6870, leaf::point3_new(e, at, x, y, z))
}

/// `NiPoint3::NiPoint3()` (`006815c0`), which stores nothing.
fn default_point(e: &mut Engine, at: u32) {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at));
}

/// The three words of the point at `from` copied to `to`.
fn copy(e: &mut Engine, to: u32, from: u32) {
    copy_point(e, Ptr::new(from), Ptr::new(to));
}

/// The vector constructor (`00401050`) of `count` points at `at`.
fn construct_points(e: &mut Engine, at: u32, count: i32) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_1050,
        dispatch::math::construct_array(e, at, 12u32, count, POINT_NEW)
    );
}

/// `matrix * point` (`004b4500`, `thiscall(matrix, out, point)`); returns `out`.
fn rotate(e: &mut Engine, matrix: u32, out: u32, point: u32) -> u32 {
    let rotated: Ptr<NiPoint3> = typed_call!(
        dispatch::FAMILY,
        0x004b_4500,
        dispatch::math::rotate(e, Ptr::new(matrix), Ptr::new(out), Ptr::new(point))
    );
    rotated.addr()
}

/// `NiMatrix3::Transpose` (`004768c0`) of `matrix` into `out`; returns `out`.
fn transpose(e: &mut Engine, matrix: u32, out: u32) -> u32 {
    let transposed: Ptr<NiMatrix3> = typed_call!(
        dispatch::FAMILY,
        0x0047_68c0,
        dispatch::math::transpose(e, Ptr::new(matrix), Ptr::new(out))
    );
    transposed.addr()
}

/// The two boxes overlap (`006d93d0`, `cdecl(low, high, min, max)`): the box `low`..`high` against
/// the obstacle's world bounds (`aabbMax` read first, then `aabbMin`).
fn overlaps_obstacle(e: &mut Engine, slot: u32, low: u32, high: u32) -> bool {
    let maximum = pointer_get(e, slot) + AABB_MAX;
    let minimum = pointer_get(e, slot) + AABB_MIN;
    e.call(BOX_OVERLAP, &args![low, high, minimum, maximum])
        .bool()
}

// Typed from 006c1ea0
/// `NavMeshObstacleManager::GetCellListForObstacle` (Xbox PDB; `cdecl(slot, cells)`): empties
/// `cells` (`008454f0`) and adds to it the cells the obstacle may touch. False when there is no
/// current cell (`00457070`). In an interior only the current cell is added. Outside, the obstacle's
/// `Center` truncated (`_ftol2_sse`) and shifted right by 12 is a cell; of the 3 by 3 cells around
/// it, one of the current world space (`0054ddd0`, `005875a0`) that is loaded (`00450ff0`) is added
/// when the box of its square, `4096` a side from `(x << 12, y << 12)` and `-FLT_MAX` to `FLT_MAX`
/// in height, overlaps the obstacle's world bounds (`006d93d0`).
pub fn cell_list_for_obstacle(e: &mut Engine, slot: u32, cells: u32) -> bool {
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, Ptr::new(cells), 0)
    );
    let tes = e.global::<u32>(TES_POINTER);
    let current = e.call(TES_CURRENT_CELL, &args![tes]).u32();
    if current == 0 {
        return false;
    }
    if typed_call!(
        game_update::FAMILY,
        0x0042_5fd0,
        game_update::frame::cell_is_interior(e, current)
    ) {
        add_word(e, cells, current);
        return true;
    }
    let around_x = cell_coordinate(e, slot, CENTER);
    let around_y = cell_coordinate(e, slot, CENTER + 4);
    for cell_x in around_x - 1..=around_x + 1 {
        for cell_y in around_y - 1..=around_y + 1 {
            let world_space = e.call(CELL_WORLD_SPACE, &args![current]).u32();
            let cell = e
                .call(WORLD_SPACE_CELL_AT, &args![world_space, cell_x, cell_y])
                .u32();
            if cell == 0
                || !typed_call!(
                    game_update::FAMILY,
                    0x0045_0ff0,
                    game_update::cells::cell_is_loaded(e, cell)
                )
            {
                continue;
            }
            e.with_stack(0x18, |e, frame| {
                let low = frame.addr();
                let high = low + 12;
                let x = to_float(f64::from(cell_x.wrapping_shl(12)));
                let y = to_float(f64::from(cell_y.wrapping_shl(12)));
                let lowest = float_global(e, FLOAT_LOWEST);
                new_point(e, low, x, y, lowest);
                let highest = float_global(e, FLOAT_MAX);
                let side = double_global(e, CELL_SIZE_DOUBLE);
                let high_y = to_float(f64::from(y) + side);
                let high_x = to_float(f64::from(x) + side);
                new_point(e, high, high_x, high_y, highest);
                if overlaps_obstacle(e, slot, low, high) {
                    add_word(e, cells, cell);
                }
            });
        }
    }
    true
}

// Typed from 006c2050
/// The navmeshes an obstacle overlaps (`cdecl(slot, found)`, `found` an array of navmesh holders this
/// adds to): for every cell of [`cell_list_for_obstacle`] (a local array, `006c6d40` and `006c6e00`)
/// and every navmesh of the cell (`0070ec90`, a holder of each from `00464f60`), the navmesh's grid
/// bounds (`006969e0`) with the top raised by `128.0` are tested against the obstacle's world bounds
/// (`006d93d0`); an overlapping navmesh is added to `found` (`0042f850`). Each holder is dropped
/// (`0042fa40`). Always true.
pub fn overlapping_navmeshes(e: &mut Engine, slot: u32, found: u32) -> bool {
    e.with_stack(0x60, |e, frame| {
        let frame = frame.addr() + 0x60;
        let low = frame - 0x18;
        let high = frame - 0x24;
        let cells = frame - 0x38;
        let first_holder = frame - 0x4c;
        let second_holder = frame - 0x50;
        default_point(e, low);
        default_point(e, high);
        e.call(CELL_ARRAY_CTOR, &args![cells, 0x20u32, 0u32, 0u32]);
        if typed_call!(FAMILY, 0x006c_1ea0, cell_list_for_obstacle(e, slot, cells)) {
            let mut cell_index = 0;
            while cell_index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, cells)) {
                let element = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, cells, cell_index)
                );
                let cell = e.mem.u32(element);
                let navmeshes = typed_call!(
                    multibound::FAMILY,
                    0x0070_ec90,
                    multibound::getters::word_at_64(e, Ptr::new(cell))
                );
                if navmeshes != 0 {
                    let mut index = 0;
                    while index
                        < typed_call!(
                            dispatch::FAMILY,
                            0x0062_0b80,
                            dispatch::scene::word_8(e, navmeshes)
                        )
                    {
                        let holder = e
                            .call(NAVMESH_HOLDER_AT, &args![navmeshes, first_holder, index])
                            .u32();
                        let navmesh = pointer_get(e, holder);
                        let bounded: bool = typed_call!(
                            FAMILY,
                            0x0069_69e0,
                            navmesh::grid_range(
                                e,
                                Ptr::new(navmesh),
                                Ptr::new(low),
                                Ptr::new(high)
                            )
                        );
                        typed_call!(
                            extra_data::FAMILY,
                            0x0042_fa40,
                            extra_data::arrays::navmesh_ptr_drop(e, first_holder)
                        );
                        if bounded {
                            let top = e.mem.f32(high + 8);
                            let margin = double_global(e, NAVMESH_TOP_MARGIN);
                            e.mem.set_f32(high + 8, to_float(f64::from(top) + margin));
                            if overlaps_obstacle(e, slot, low, high) {
                                let holder = e
                                    .call(
                                        NAVMESH_HOLDER_AT,
                                        &args![navmeshes, second_holder, index],
                                    )
                                    .u32();
                                typed_call!(
                                    extra_data::FAMILY,
                                    0x0042_f850,
                                    extra_data::arrays::navmesh_array_add(e, found, holder)
                                );
                                typed_call!(
                                    extra_data::FAMILY,
                                    0x0042_fa40,
                                    extra_data::arrays::navmesh_ptr_drop(e, second_holder)
                                );
                            }
                        }
                        index += 1;
                    }
                }
                cell_index += 1;
            }
        }
        e.call(CELL_ARRAY_DTOR, &args![cells]);
        true
    })
}

// Typed from 006c3440
/// Whether an obstacle counts (`cdecl(slot)`): with the size `aabbMax - aabbMin` of its world bounds
/// (`00439ef0`), `bActive` is cleared when the height is under `48.0`, set when it is `96.0` (`48.0`
/// doubled, stored) or more, and otherwise set when the width or the depth is `16.0` or more. A NaN
/// size sets it.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe: an unordered comparison takes its branch.
pub fn update_active(e: &mut Engine, slot: u32) {
    e.with_stack(0x10, |e, size| {
        let minimum = pointer_get(e, slot) + AABB_MIN;
        let maximum = pointer_get(e, slot) + AABB_MAX;
        let _: Ptr<NiPoint3> = typed_call!(
            FAMILY,
            0x0043_9ef0,
            point::subtract(e, Ptr::new(maximum), size.cast(), Ptr::new(minimum))
        );
        let size = size.addr();
        let (x, y, z) = (e.mem.f32(size), e.mem.f32(size + 4), e.mem.f32(size + 8));
        let height = float_global(e, MIN_HEIGHT);
        let width = float_global(e, MIN_WIDTH);
        // FCOMPP, TEST AH,0x41, JNZ: cleared only when the height threshold is above `z`.
        let active = if height > z {
            false
        } else {
            let double = height + height;
            // TEST AH,0x5, JP: set when `z` is not below; TEST AH,0x41, JNZ: when the width
            // threshold is not above `x` (or `y`).
            !(z < double) || !(width > x) || !(width > y)
        };
        let data = pointer_get(e, slot);
        e.mem.set_u8(data + B_ACTIVE, u8::from(active));
    });
}

// Typed from 006c34f0
/// Fills a reference's obstacle array (`cdecl(reference, array)`, `array` the address of the
/// `NiPointer<ReferenceObstacleArray>`): the reference's form id (`0084e3a0`) into the array's
/// `iFormID`, then [`refill_reference_obstacles`]'s answer.
pub fn fill_reference_obstacles(e: &mut Engine, reference: u32, array: u32) -> bool {
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    let data = pointer_get(e, array);
    e.mem.set_u32(data + FORM_ID, form_id);
    typed_call!(
        FAMILY,
        0x006c_3520,
        refill_reference_obstacles(e, reference, array)
    )
}

// Typed from 006c3520
/// Rebuilds a reference's obstacles (`cdecl(reference, array)`): empties the array's `Obstacles`
/// (`006c6200`) and, when the reference has a 3D node (virtual slot `0x1d0`, asked twice), builds
/// them from that node's tree (`006c2210`) and answers its result; false when it has none.
pub fn refill_reference_obstacles(e: &mut Engine, reference: u32, array: u32) -> bool {
    let obstacles = pointer_get(e, array) + OBSTACLES;
    e.call(OBSTACLE_ARRAY_EMPTY, &args![obstacles, 1u32]);
    if e.vcall(reference, REFERENCE_NODE_SLOT, &args![]).u32() == 0 {
        return false;
    }
    let node = e.vcall(reference, REFERENCE_NODE_SLOT, &args![]).u32();
    typed_call!(
        FAMILY,
        0x006c_2210,
        obstacle_ops::collect_node_obstacles(e, node, array)
    )
}

// Typed from 006c3570
/// Whether a point lies in an obstacle's box (`cdecl(point, slot, below, above)`): the point less
/// `Center` (`00439ef0`) times `Orientation` as a row vector (`004b3ae0`) must have its z not under
/// `-below` nor over `above`, and its x and y within `BoxMin` and `BoxMax`. A comparison with a NaN
/// does not reject the point.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe: an unordered comparison takes its branch.
pub fn contains_point(e: &mut Engine, point: u32, slot: u32, below: f32, above: f32) -> bool {
    e.with_stack(0x20, |e, frame| {
        let relative = frame.addr();
        let local = frame.addr() + 0x0c;
        let orientation = pointer_get(e, slot) + ORIENTATION;
        let center = pointer_get(e, slot) + CENTER;
        let difference: Ptr<NiPoint3> = typed_call!(
            FAMILY,
            0x0043_9ef0,
            point::subtract(e, Ptr::new(point), Ptr::new(relative), Ptr::new(center))
        );
        let _: Ptr = typed_call!(
            scene::FAMILY,
            0x004b_3ae0,
            scene::maths::row_times(e, Ptr::new(local), difference.cast(), Ptr::new(orientation))
        );
        let (x, y, z) = (e.mem.f32(local), e.mem.f32(local + 4), e.mem.f32(local + 8));
        // TEST AH,0x5 then JNP or JP: rejected only by an ordered "below" or "above".
        if z < -below || above < z {
            return false;
        }
        // TEST AH,0x41, JE (the bound above `x`), then TEST AH,0x5, JP (the bound below it).
        let data = pointer_get(e, slot);
        if e.mem.f32(data + BOX_MIN) > x {
            return false;
        }
        let data = pointer_get(e, slot);
        if e.mem.f32(data + BOX_MAX) < x {
            return false;
        }
        let data = pointer_get(e, slot);
        if e.mem.f32(data + BOX_MIN + 4) > y {
            return false;
        }
        let data = pointer_get(e, slot);
        !(e.mem.f32(data + BOX_MAX + 4) < y)
    })
}

/// The eight corners at `corners` (12 bytes each) folded into the bounds `minimum` and `maximum`:
/// for each corner the float `min` (`0040ebd0`) on its x, y and z, then the `max` (`00404010`).
fn grow_bounds(e: &mut Engine, minimum: u32, maximum: u32, corners: u32) {
    for index in 0..8u32 {
        let corner = corners + 12 * index;
        for axis in 0..3u32 {
            let current = e.mem.f32(minimum + 4 * axis);
            let value = e.mem.f32(corner + 4 * axis);
            let least = typed_call!(
                draw_f::FAMILY,
                0x0040_ebd0,
                draw_f::helpers::float_min(e, current, value)
            );
            e.mem.set_f32(minimum + 4 * axis, least);
        }
        for axis in 0..3u32 {
            let current = e.mem.f32(maximum + 4 * axis);
            let value = e.mem.f32(corner + 4 * axis);
            let most = typed_call!(
                draw_f::FAMILY,
                0x0040_4010,
                draw_f::helpers::float_max(e, current, value)
            );
            e.mem.set_f32(maximum + 4 * axis, most);
        }
    }
}

/// `start` at `at` (`00416870`, all three axes) copied to the bounds point `to`.
fn start_bound(e: &mut Engine, at: u32, to: u32, start: f32) {
    let point = new_point(e, at, start, start, start);
    copy(e, to, point);
}

// Typed from 006c2650
/// Computes an `ObstacleData`'s box and bounds from its rigid body (`cdecl(data)`). False, with
/// nothing changed, when `pRigidBody` or its Havok object (`00620b80`) is null. Otherwise the rigid
/// body's transform (`004b4f00`, `00632b40`, `00476a80`, scale `1.0`, `00624ad0`) and local aabb
/// (`00437c10`, `00c8d390`, its corners `lower` and `upper` through `00458620`) are read, and the
/// transform's Euler angles taken (`00a592c0`, unread). `Center` is the transform's translation. Of
/// the rotation's three columns (`00439f50`), `u` is the one with the largest `|z|` (`00408840`;
/// ties and NaNs go to the later column), `v` the next one round and `w` the other; `u` and `v` are
/// negated (`004a0bd0`) when `u.z` is below `0.0`. Then `u` becomes `(0, 0, 1)`, `w` the unit cross
/// `u x v` (`0053d1a0`) and `v` `-(w x u)` (`004b3800`); `v`, `w` and `u` are `Orientation`'s
/// columns (`004769c0`). The aabb's eight corners are taken into the obstacle's frame by
/// `transpose(Orientation) * rotation` (`004768c0`, `0043f8d0`, `004b4500`), and to the world by
/// `Orientation` and `Center` (`00439e90`). A world corner whose x, then y, is within `15.0` of a
/// cell border (`004b1500` by `4096.0`, `fabs`) is moved by `15 + 15` and its frame corner made
/// again from it (`00439ef0`, the transpose of `Orientation`). `BoxMin` and `BoxMax` are the frame
/// corners' bounds and `aabbMin` and `aabbMax` the world corners', each from `FLT_MAX` and
/// `-FLT_MAX` (`0040ebd0`, `00404010`); `iLastUpdateTime` is the clock's (`00825c00` of
/// `011f6394`). True. The stack protector and the 16-byte frame alignment are left out.
pub fn build_from_rigid_body(e: &mut Engine, data: u32) -> bool {
    let rigid_body = pointer_get(e, data + P_RIGID_BODY);
    if rigid_body == 0 {
        return false;
    }
    let havok_object = typed_call!(
        dispatch::FAMILY,
        0x0062_0b80,
        dispatch::scene::word_8(e, rigid_body)
    );
    if havok_object == 0 {
        return false;
    }
    e.with_stack(0x400, |e, frame| {
        let top = frame.addr() + 0x400;
        let at = |below: u32| top - below;
        let orientation = data + ORIENTATION;
        let center = data + CENTER;
        let transform = at(0x84);
        let translation = at(0x60);
        let scale = at(0x54);
        let source = at(0x50);
        let aabb = at(0xb0);
        let lower = at(0xc8);
        let upper = at(0xd4);
        let columns = at(0xf8);
        let (u, w, v) = (at(0x108), at(0x114), at(0x120));
        let corners_local = at(0x220);
        let corners_world = at(0x340);

        let havok_source = e.call(HAVOK_TRANSFORM_SOURCE, &args![havok_object]).u32();
        e.call(HAVOK_TRANSFORM_BUILD, &args![source, havok_source]);
        typed_call!(
            dispatch::FAMILY,
            0x0047_6a80,
            dispatch::math::transform_new(e, Ptr::new(transform))
        );
        e.mem.set_f32(scale, 1.0);
        e.call(TRANSFORM_FROM_HAVOK, &args![transform, source]);
        e.call(AABB_NEW, &args![aabb]);
        e.call(RIGID_BODY_AABB_LOCAL, &args![rigid_body, aabb]);
        e.call(
            MATRIX_TO_EULER_ANGLES,
            &args![transform, at(0xbc), at(0xb8), at(0xb4)],
        );
        default_point(e, lower);
        default_point(e, upper);
        e.call(HK_VECTOR_TO_POINT, &args![lower, aabb]);
        e.call(HK_VECTOR_TO_POINT, &args![upper, aabb + 0x10]);
        copy(e, center, translation);

        construct_points(e, columns, 3);
        for index in 0..3 {
            e.call(
                MATRIX_GET_COLUMN,
                &args![transform, index, columns + 12 * index],
            );
        }
        default_point(e, u);
        default_point(e, w);
        default_point(e, v);

        // FCOMP of the later column's |z| with the earlier one's, TEST AH,0x5, JP: the earlier
        // column wins only when its |z| is strictly larger.
        let z = |e: &Engine, column: u32| e.mem.f32(columns + 12 * column + 8);
        let (first, second, third) = (z(e, 0), z(e, 1), z(e, 2));
        let first_abs = abs(e, first);
        let second_abs = abs(e, second);
        let (u_column, v_column, w_column) = if second_abs < first_abs {
            let first_abs = abs(e, first);
            let third_abs = abs(e, third);
            if third_abs < first_abs {
                (0, 1, 2)
            } else {
                (2, 0, 1)
            }
        } else {
            let second_abs = abs(e, second);
            let third_abs = abs(e, third);
            if third_abs < second_abs {
                (1, 2, 0)
            } else {
                (2, 0, 1)
            }
        };
        copy(e, u, columns + 12 * u_column);
        copy(e, v, columns + 12 * v_column);
        copy(e, w, columns + 12 * w_column);

        // FCOMP with the double 0.0, TEST AH,0x5, JP: negated only when `u.z` is below.
        if f64::from(e.mem.f32(u + 8)) < double_global(e, ZERO_DOUBLE) {
            for (axis, out) in [(u, at(0x144)), (v, at(0x150))] {
                let negated = typed_call!(
                    FAMILY,
                    0x004a_0bd0,
                    point::negated(e, Ptr::new(axis), Ptr::new(out))
                );
                copy(e, axis, negated.addr());
            }
        }
        copy(e, u, UP_VECTOR);
        let cross = e.call(POINT_UNIT_CROSS, &args![u, at(0x15c), v]).u32();
        copy(e, w, cross);
        let cross = e.call(POINT_CROSS, &args![w, at(0x174), u]).u32();
        let negated = typed_call!(
            FAMILY,
            0x004a_0bd0,
            point::negated(e, Ptr::new(cross), Ptr::new(at(0x168)))
        );
        copy(e, v, negated.addr());
        for (column, axis) in [(0u32, v), (1, w), (2, u)] {
            typed_call!(
                dispatch::FAMILY,
                0x0047_69c0,
                dispatch::math::set_column(e, Ptr::new(orientation), column, Ptr::new(axis))
            );
        }

        // The aabb's corners in the obstacle's frame.
        let transposed = transpose(e, orientation, at(0x1bc));
        let local_rotation = at(0x198);
        let _: Ptr<NiMatrix3> = typed_call!(
            dispatch::FAMILY,
            0x0043_f8d0,
            dispatch::math::multiply(
                e,
                Ptr::new(transposed),
                Ptr::new(local_rotation),
                Ptr::new(transform)
            )
        );
        construct_points(e, corners_local, 8);
        // (x from upper, y from upper, z from upper, the corner's temporary point, its result), in
        // the exe's order.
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
        for (index, (x_upper, y_upper, z_upper, temporary, result)) in (0u32..).zip(corners) {
            let pick =
                |upper_side: bool, axis: u32| (if upper_side { upper } else { lower }) + 4 * axis;
            let z = e.mem.f32(pick(z_upper, 2));
            let y = e.mem.f32(pick(y_upper, 1));
            let x = e.mem.f32(pick(x_upper, 0));
            let corner = new_point(e, at(temporary), x, y, z);
            let mapped = rotate(e, local_rotation, at(result), corner);
            copy(e, corners_local + 12 * index, mapped);
        }

        // ... and in the world.
        construct_points(e, corners_world, 8);
        for index in 0..8u32 {
            let rotated = rotate(e, orientation, at(0x35c), corners_local + 12 * index);
            let moved: Ptr<NiPoint3> = typed_call!(
                FAMILY,
                0x0043_9e90,
                point::add(e, Ptr::new(rotated), Ptr::new(at(0x350)), Ptr::new(center))
            );
            copy(e, corners_world + 12 * index, moved.addr());
        }
        let to_local = transpose(e, orientation, at(0x380));
        let cell_size = float_global(e, CELL_SIZE_FLOAT);
        let margin = float_global(e, BORDER_MARGIN);
        for index in 0..8u32 {
            let world = corners_world + 12 * index;
            for (axis, difference, result) in [(0u32, 0x390u32, 0x39cu32), (1, 0x3a8, 0x3b4)] {
                let coordinate = e.mem.f32(world + 4 * axis);
                let remainder = e.call(FLOAT_REMAINDER, &args![coordinate, cell_size]).f32();
                let distance = abs(e, remainder);
                // FLD margin, FCOMPP, TEST AH,0x41, JNZ: moved only when the margin is above.
                if margin > distance {
                    let doubled = f64::from(margin) + f64::from(margin);
                    let moved = to_float(doubled + f64::from(coordinate));
                    e.mem.set_f32(world + 4 * axis, moved);
                    let offset: Ptr<NiPoint3> = typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        point::subtract(
                            e,
                            Ptr::new(world),
                            Ptr::new(at(difference)),
                            Ptr::new(center)
                        )
                    );
                    let mapped = rotate(e, to_local, at(result), offset.addr());
                    copy(e, corners_local + 12 * index, mapped);
                }
            }
        }

        let highest = float_global(e, FLOAT_MAX);
        let lowest = float_global(e, FLOAT_LOWEST);
        start_bound(e, at(0x3c0), data + BOX_MIN, highest);
        start_bound(e, at(0x3cc), data + BOX_MAX, lowest);
        grow_bounds(e, data + BOX_MIN, data + BOX_MAX, corners_local);
        start_bound(e, at(0x3dc), data + AABB_MIN, highest);
        start_bound(e, at(0x3e8), data + AABB_MAX, lowest);
        grow_bounds(e, data + AABB_MIN, data + AABB_MAX, corners_world);

        let now = typed_call!(
            scene::FAMILY,
            0x0082_5c00,
            scene::frame::word_at_14(e, Ptr::new(CLOCK))
        );
        e.mem.set_u32(data + LAST_UPDATE_TIME, now);
        true
    })
}
