//! The `run_0069d0f0` unit of `fallout shared/pathfinding`: the element construction and
//! initialization of an array of 6-byte elements (`BSSimpleArray<EdgeExtraInfo>`), the two
//! `EdgeExtraInfo` loaders the navmesh loader runs on the elements of `NavMesh::ExtraEdgeInfo`
//! (`+0x48`), and the search grid's (`NavMeshGrid`) constructor, reset, cell collection, cell
//! corner and set-up.
//!
//! Floats: the grid's cell offsets are each one operation on two floats, stored, so they are
//! plain `f32`; the cell corner's `index * length + min` is a sum of products stored once, so it
//! runs over [`Real`] at the thread's precision.

use super::layout::{NavMeshGrid, SimpleArray};
use super::{float, float_global, navmesh, point, real, search, simple_arrays, FAMILY, FLOAT_MAX};
use crate::culling::layout::NiPoint3;
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

/// `006e6da0(size, element)` (cdecl): the placement `operator new` run on each 6-byte element.
const PLACEMENT_NEW: u32 = 0x006e_6da0;
/// `00401680(file)`: whether the file being read has the other byte order.
const FILE_SWAPS: u32 = 0x0040_1680;
/// `00401080(address, word)` (cdecl): reverses the bytes of the 32-bit value at `address`.
const SWAP_32: u32 = 0x0040_1080;
/// The `TES` singleton pointer.
const TES_SINGLETON: u32 = 0x011d_ea10;
/// `TES::GetNavMeshInfoMap` (`0045af00`, thiscall on the `TES`, no stack arguments).
const TES_GET_NAV_MESH_INFO_MAP: u32 = 0x0045_af00;
/// `NavMeshTriangleEdgePortal::Load` (`0069dfd0`, thiscall `(portal, info map, file, data)`).
const EDGE_PORTAL_LOAD: u32 = 0x0069_dfd0;
/// `operator delete(block)` (`00401030`, cdecl).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `operator new(size)` (`00401000`, cdecl).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `00406ce0(value)` (cdecl, `float` argument): `floor`, result in ST0.
const FLOOR: u32 = 0x0040_6ce0;
/// `00647ba0(&value, minimum, maximum)` (cdecl): clamps an `int` in place.
const CLAMP_INT: u32 = 0x0064_7ba0;
/// `00647bd0(&value, minimum, maximum)` (cdecl): clamps an unsigned word in place.
const CLAMP_UINT: u32 = 0x0064_7bd0;
/// `0076b610(array)`: whether the array's count at `+8` is 0.
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
/// The compare function the sort (`0069aeb0`) takes.
const COMPARE_TRIANGLES: u32 = 0x0069_ae60;
/// `00438660(array)` / `00438690(array)`: constructor and destructor of a
/// `BSSimpleArray<unsigned int>` (the local list of duplicate indexes).
const INDEX_ARRAY_CONSTRUCTOR: u32 = 0x0043_8660;
const INDEX_ARRAY_DESTRUCTOR: u32 = 0x0043_8690;
/// `007cb2e0(array, &value)`: appends a word.
const INDEX_ARRAY_ADD: u32 = 0x007c_b2e0;
/// `004941c0(point, divisor)`: divides the point by a `float` in place.
const VECTOR_DIVIDE: u32 = 0x0049_41c0;
/// `00ec782f(array, element size, count, constructor, destructor)`: the compiler's vector
/// constructor iterator.
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
/// `006917d0` / `00691800`: constructor and destructor of a grid cell.
const CELL_CONSTRUCT: u32 = 0x0069_17d0;
const CELL_DESTRUCT: u32 = 0x0069_1800;
/// Bytes of one grid cell.
const CELL_SIZE: u32 = 0x10;

// Typed from 0069d0f0
/// The placement `operator new` (`006e6da0(6, element)`) on each of the `count` 6-byte elements
/// starting at `data` (`this` is not read).
pub fn construct_elements(e: &mut Engine, _this: Ptr, data: u32, count: u32) {
    let mut index = 0u32;
    while index < count {
        e.call(
            PLACEMENT_NEW,
            &args![6u32, index.wrapping_mul(6).wrapping_add(data)],
        );
        index += 1;
    }
}

// Typed from 0069d140
/// Initializes a `BSSimpleArray` of 6-byte elements: clears buffer, size and capacity; reserves
/// `max(reserve, size)` elements through the array's virtual allocator (vtable `+4`) when that is
/// not 0, setting the capacity; and constructs `size` elements (`0069d0f0`) when `size` is not 0,
/// setting the size.
pub fn init_element_array(e: &mut Engine, this: Ptr<SimpleArray>, reserve: u32, size: u32) {
    e.set(this, SimpleArray::data, 0);
    e.set(this, SimpleArray::size, 0);
    e.set(this, SimpleArray::capacity, 0);
    let capacity = if size > reserve { size } else { reserve };
    if capacity != 0 {
        let buffer = e.vcall(this.addr(), 4, &args![capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    }
    if size != 0 {
        let buffer = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x0069_d0f0,
            construct_elements(e, this.cast(), buffer, size)
        );
        e.set(this, SimpleArray::size, size);
    }
}

/// The common tail of the two loaders: `NavMeshTriangleEdgePortal::Load` on the portal at `+4`
/// with the `TES` singleton's navmesh info map.
fn load_portal(e: &mut Engine, this: u32, file: Ptr, data: u32) {
    let tes = e.global::<u32>(TES_SINGLETON);
    let info_map = e.call(TES_GET_NAV_MESH_INFO_MAP, &args![tes]).u32();
    e.call(
        EDGE_PORTAL_LOAD,
        &args![this.wrapping_add(4), info_map, file, data],
    );
}

// Typed from 0069d1d0
/// Loads an `EdgeExtraInfo` from the chunk at `data`: the first word is `eType` (byte-reversed in
/// place, `00401080`, when `file` has the other byte order, `00401680`), then the portal is loaded
/// from the following bytes by `NavMeshTriangleEdgePortal::Load` with the `TES` singleton's
/// navmesh info map.
pub fn edge_extra_info_load(e: &mut Engine, this: Ptr, file: Ptr, data: u32) {
    let kind = e.mem.u32(data);
    e.mem.set_u32(this.addr(), kind);
    if e.call(FILE_SWAPS, &args![file]).bool() {
        e.call(SWAP_32, &args![this.addr(), 0u32]);
    }
    load_portal(e, this.addr(), file, data.wrapping_add(4));
}

// Typed from 0069d240
/// The other `EdgeExtraInfo` loader: sets `eType` to 0 and loads the portal from `data` itself
/// (see [`edge_extra_info_load`]).
pub fn edge_extra_info_load_old(e: &mut Engine, this: Ptr, file: Ptr, data: u32) {
    e.mem.set_u32(this.addr(), 0);
    load_portal(e, this.addr(), file, data);
}

// Typed from 0069d280
/// The `NavMeshGrid` constructor: `side` 0, the point constructor (`006815c0`) on both bounds,
/// the cells null and the minimum x bound the `float` `FLT_MAX` (`01016970`, copied through the
/// x87 stack). Returns `this`.
pub fn grid_new(e: &mut Engine, this: Ptr<NavMeshGrid>) -> Ptr<NavMeshGrid> {
    e.set(this, NavMeshGrid::side, 0);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.addr().wrapping_add(0xc))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.addr().wrapping_add(0x18))
    );
    e.set(this, NavMeshGrid::cells, 0);
    e.set(
        this,
        NavMeshGrid::min_x,
        x87_quiet(float_global(e, FLOAT_MAX)),
    );
    this
}

// Typed from 0069d2d0
/// Resets the grid: when the cells are set, they are deleted (with no cell count in the word
/// before them, `operator delete` on that word's address; otherwise the cells' vector deleting
/// destructor, vtable slot 0 of the first cell, with flags 3) and cleared; then `side` is 0 and
/// the minimum x bound `FLT_MAX`.
pub fn grid_reset(e: &mut Engine, this: Ptr<NavMeshGrid>) {
    let cells = e.get(this, NavMeshGrid::cells);
    if cells != 0 {
        if e.mem.u32(cells.wrapping_sub(4)) == 0 {
            e.call(OPERATOR_DELETE, &args![cells.wrapping_sub(4)]);
        } else {
            e.vcall(cells, 0, &args![3u32]);
        }
        e.set(this, NavMeshGrid::cells, 0);
    }
    e.set(this, NavMeshGrid::side, 0);
    e.set(
        this,
        NavMeshGrid::min_x,
        x87_quiet(float_global(e, FLOAT_MAX)),
    );
}

/// The column and row offsets of the point at `point` in cell units: `(x - min.x) / cell_x` and
/// `(y - min.y) / cell_y`, each step one operation on two floats, stored as a `float`.
fn cell_offsets(e: &Engine, this: Ptr<NavMeshGrid>, point: u32) -> (f32, f32) {
    let x = e.mem.f32(point);
    let y = e.mem.f32(point.wrapping_add(4));
    let column = (x - e.get(this, NavMeshGrid::min_x)) / e.get(this, NavMeshGrid::cell_x);
    let row = (y - e.get(this, NavMeshGrid::min_y)) / e.get(this, NavMeshGrid::cell_y);
    (column, row)
}

/// `floor` of a `float` (the call's ST0 result).
fn floor(e: &mut Engine, value: f32) -> f64 {
    e.call(FLOOR, &args![value]).f64()
}

/// `_ftol2` of the floor of a cell offset, its low word as a signed integer.
fn floor_to_int(e: &mut Engine, value: f32) -> i32 {
    let whole = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, floor(e, value))
    );
    crate::crt::low_word(whole) as i32
}

// Typed from 0069d4b0
/// Appends to `list` (`00691820`) the triangles of every grid cell in the rectangle of cells
/// between two corners. The code computes both corners from `point` (the second argument is never
/// read), so the rectangle is the one cell of `point`; each index is the `_ftol2` of the floor of
/// its offset in cell units, clamped to `0..side - 1` (`00647ba0`, signed loops). Unless the list
/// is then empty (`0076b610`), it is sorted (`0069aeb0` with `0069ae60`) and every element equal to
/// the one before it is removed: their indexes are gathered in a local `BSSimpleArray<unsigned
/// int>` (`00438660`, `007cb2e0`) and removed from the last to the first (`0069add0(list, index,
/// 1)`), then the local array is destroyed (`00438690`).
pub fn grid_collect_triangles(
    e: &mut Engine,
    this: Ptr<NavMeshGrid>,
    point: Ptr,
    _unused_2: u32,
    list: Ptr,
) {
    // The stack locals: the duplicate index array (0x10 bytes), the word passed to its append,
    // and the four clamped indexes.
    e.with_stack(0x28, |e, stack| {
        let s = stack.addr();
        let duplicates = s;
        let appended = s + 0x10;
        let low_column = s + 0x14;
        let low_row = s + 0x18;
        let high_column = s + 0x1c;
        let high_row = s + 0x20;
        let size = e.get(this, NavMeshGrid::side);
        let last = size.wrapping_sub(1);

        let (column_offset, row_offset) = cell_offsets(e, this, point.addr());
        let column = floor_to_int(e, column_offset);
        e.mem.set_u32(low_column, column as u32);
        let row = floor_to_int(e, row_offset);
        e.mem.set_u32(low_row, row as u32);
        e.call(CLAMP_INT, &args![low_row, 0u32, last]);
        e.call(CLAMP_INT, &args![low_column, 0u32, last]);

        let (column_offset, row_offset) = cell_offsets(e, this, point.addr());
        let column = floor_to_int(e, column_offset);
        e.mem.set_u32(high_column, column as u32);
        let row = floor_to_int(e, row_offset);
        e.mem.set_u32(high_row, row as u32);
        e.call(CLAMP_INT, &args![high_row, 0u32, last]);
        e.call(CLAMP_INT, &args![high_column, 0u32, last]);

        let mut row = e.mem.u32(low_row) as i32;
        while row <= e.mem.u32(high_row) as i32 {
            let mut column = e.mem.u32(low_column) as i32;
            while column <= e.mem.u32(high_column) as i32 {
                let cell = typed_call!(
                    FAMILY,
                    0x0069_67c0,
                    navmesh::grid_cell(e, this, column as u32, row as u32)
                );
                let mut index = 0u32;
                while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, cell)) {
                    let triangle = typed_call!(
                        FAMILY,
                        0x0069_dec0,
                        search::list_element(e, Ptr::new(cell), index)
                    );
                    typed_call!(
                        FAMILY,
                        0x0069_1820,
                        search::push_index(e, list.cast(), Ptr::new(triangle))
                    );
                    index += 1;
                }
                column += 1;
            }
            row += 1;
        }

        if e.call(ARRAY_IS_EMPTY, &args![list]).bool() {
            return;
        }
        typed_call!(
            FAMILY,
            0x0069_aeb0,
            simple_arrays::sort_words(e, list, Ptr::new(COMPARE_TRIANGLES))
        );
        e.call(INDEX_ARRAY_CONSTRUCTOR, &args![duplicates]);
        let mut index = 0u32;
        while index
            < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)).wrapping_sub(1)
        {
            let next_slot = typed_call!(
                FAMILY,
                0x0069_dec0,
                search::list_element(e, list, index + 1)
            );
            let next = e.mem.u16(next_slot);
            let current = typed_call!(FAMILY, 0x0069_dec0, search::list_element(e, list, index));
            if next == e.mem.u16(current) {
                e.mem.set_u32(appended, index + 1);
                e.call(INDEX_ARRAY_ADD, &args![duplicates, appended]);
            }
            index += 1;
        }
        if !e.call(ARRAY_IS_EMPTY, &args![duplicates]).bool() {
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, duplicates));
            let mut position = count.wrapping_sub(1) as i32;
            while position >= 0 {
                let slot = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, duplicates, position as u32)
                );
                let removed = e.mem.u32(slot);
                typed_call!(
                    FAMILY,
                    0x0069_add0,
                    simple_arrays::remove_words(e, list, removed, 1)
                );
                position -= 1;
            }
        }
        e.call(INDEX_ARRAY_DESTRUCTOR, &args![duplicates]);
    });
}

/// `index * length + min` in `R` (the `FILD` of the index, `FMUL`, `FADD`, stored once as a
/// `float`).
#[inline(always)]
fn corner_axis<R: Real>(index: u32, length: f32, min: f32) -> f32 {
    float(R::narrow(f64::from(index)) * real::<R>(length) + real::<R>(min))
}

// Typed from 0069d790
/// Writes to `out` (`00416870`) the corner of cell (`column`, `row`): `column * cell_x + min.x`,
/// `row * cell_y + min.y` (indexes unsigned, each stored as a `float`) and the minimum z bound.
/// Returns `out`.
pub fn grid_cell_corner(
    e: &mut Engine,
    this: Ptr<NavMeshGrid>,
    out: Ptr,
    column: u32,
    row: u32,
) -> Ptr {
    let z = x87_quiet(e.get(this, NavMeshGrid::min_z));
    let (x, y) = if float_precision() {
        (
            corner_axis::<f32>(
                column,
                e.get(this, NavMeshGrid::cell_x),
                e.get(this, NavMeshGrid::min_x),
            ),
            corner_axis::<f32>(
                row,
                e.get(this, NavMeshGrid::cell_y),
                e.get(this, NavMeshGrid::min_y),
            ),
        )
    } else {
        (
            corner_axis::<f64>(
                column,
                e.get(this, NavMeshGrid::cell_x),
                e.get(this, NavMeshGrid::min_x),
            ),
            corner_axis::<f64>(
                row,
                e.get(this, NavMeshGrid::cell_y),
                e.get(this, NavMeshGrid::min_y),
            ),
        )
    };
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, out, x87_quiet(x), x87_quiet(y), z)
    );
    out
}

/// Bytes `operator new` is asked for: the count word and `cells` 16-byte cells, `0xFFFFFFFF` when
/// either step overflows.
fn allocation_bytes(cells: u32) -> u32 {
    cells
        .checked_mul(CELL_SIZE)
        .and_then(|bytes| bytes.checked_add(4))
        .unwrap_or(u32::MAX)
}

// Typed from 0069d800
/// Sets the grid up over the box `min`..`max` for a mesh of `triangle_count` triangles: copies
/// both bounds, sizes the grid (1 for up to 16 triangles, else `triangle_count / 50 + 2` clamped
/// to 2..12 by `00647bd0`), divides the box's size (`max - min`, `00439ef0`) by the grid size
/// (`004941c0`, the size as a `float`) and stores the absolute x and y (`00408840`) as the cell
/// lengths. Then it allocates `side * side` cells behind a count word (`operator new`,
/// `0xFFFFFFFF` bytes when the size overflows) and builds them with the vector constructor
/// iterator (`00ec782f`, cell constructor `006917d0`, destructor `00691800`); the cells word is
/// the first cell, or null when the allocation fails.
pub fn grid_setup(e: &mut Engine, this: Ptr<NavMeshGrid>, min: Ptr, max: Ptr, triangle_count: u32) {
    let t = this.addr();
    for word in 0..3 {
        let value = e.mem.u32(min.addr().wrapping_add(4 * word));
        e.mem.set_u32(t.wrapping_add(0xc + 4 * word), value);
    }
    for word in 0..3 {
        let value = e.mem.u32(max.addr().wrapping_add(4 * word));
        e.mem.set_u32(t.wrapping_add(0x18 + 4 * word), value);
    }
    e.with_stack(0xc, |e, extent| {
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            point::subtract(
                e,
                Ptr::<NiPoint3>::new(t.wrapping_add(0x18)),
                extent.cast(),
                Ptr::<NiPoint3>::new(t.wrapping_add(0xc))
            )
        );
        if triangle_count <= 0x10 {
            e.set(this, NavMeshGrid::side, 1);
        } else {
            e.set(this, NavMeshGrid::side, triangle_count / 0x32 + 2);
            e.call(CLAMP_UINT, &args![t, 2u32, 0xcu32]);
        }
        let size = e.get(this, NavMeshGrid::side);
        e.call(
            VECTOR_DIVIDE,
            &args![extent.addr(), to_float(f64::from(size))],
        );
        let extent_x = x87_quiet(e.mem.f32(extent.addr()));
        let column_length = typed_call!(FAMILY, 0x0040_8840, point::abs(e, extent_x));
        e.set(this, NavMeshGrid::cell_x, column_length);
        let extent_y = x87_quiet(e.mem.f32(extent.addr() + 4));
        let row_length = typed_call!(FAMILY, 0x0040_8840, point::abs(e, extent_y));
        e.set(this, NavMeshGrid::cell_y, row_length);
    });
    let size = e.get(this, NavMeshGrid::side);
    let cells = size.wrapping_mul(size);
    let block = e.call(OPERATOR_NEW, &args![allocation_bytes(cells)]).u32();
    let grid = if block == 0 {
        0
    } else {
        e.mem.set_u32(block, cells);
        e.call(
            VECTOR_CONSTRUCT,
            &args![block + 4, CELL_SIZE, cells, CELL_CONSTRUCT, CELL_DESTRUCT],
        );
        block + 4
    };
    e.set(this, NavMeshGrid::cells, grid);
}

/// `0069aeb0(list, compare)`: sorts the list with the compare function.
const LIST_SORT: u32 = 0x0069_aeb0;

/// `0069add0(list, index, keep_order)`: removes element `index`.
const LIST_REMOVE_AT: u32 = 0x0069_add0;
