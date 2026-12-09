//! The small functions the two passes call for each object, cell and water entry: the exe's getters
//! (several shared by identical code with other classes, so each reads its word whatever the class),
//! the cell's 3D child lists, the grid's cell slots and the setting's value. Each is registered at its
//! address, so every other caller in the game reaches the typed one too.

use super::FAMILY;
use crate::dispatch;
use crate::multibound::{GridCellArray, TES};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The shadow scene node table (`011f91c8`, one word per scene graph).
const SHADOW_SCENE_NODE_TABLE: u32 = 0x011f_91c8;
/// The zero word `0043d4d0` hands out for a null setting (`01202800`).
const SETTING_ZERO: u32 = 0x0120_2800;

// Typed from 006629f0
/// `thiscall(node)`: the multibound of a multibound node (the pointer at +0xac, through `00559450`).
pub fn multibound_of(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(0xac))
    )
}

// Typed from 00528820
/// `thiscall(shape)`: the multibound shape's cull result (+8) back to 0, not tested.
pub fn clear_cull_result(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(8), 0);
}

// Typed from 00545cb0
/// `TESObjectCELL::Get3D` (`thiscall(cell)`): with loaded data (+0xc4) its first word, the cell's 3D
/// root (through `00559450`); otherwise null.
pub fn cell_3d(e: &mut Engine, this: Ptr) -> u32 {
    let loaded = e.mem.u32(this.addr().wrapping_add(0xc4));
    if loaded == 0 {
        return 0;
    }
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, loaded))
}

// Typed from 00456fc0
/// `thiscall(cell, index)`: child `index` of the cell's 3D root (its object lists: 2 the land, 7 the
/// multibound nodes), or null without a 3D root.
pub fn cell_child(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let root = typed_call!(FAMILY, 0x0054_5cb0, cell_3d(e, this));
    if root == 0 {
        return 0;
    }
    typed_call!(
        dispatch::FAMILY,
        0x0043_b4a0,
        dispatch::scene::child(e, Ptr::new(root), index)
    )
    .addr()
}

// Typed from 004ba490
/// `GridCellArray::Get` (`thiscall(grid, x, y)`): the address of the cell slot at (x, y), row `x` of
/// `iDimension` slots; null when either is not below the dimension (read through `0084e3a0`, twice).
pub fn grid_cell(e: &mut Engine, this: Ptr<GridCellArray>, x: u32, y: u32) -> u32 {
    let limit = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    if x >= limit || y >= limit {
        return 0;
    }
    let row = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let index = row.wrapping_mul(x).wrapping_add(y);
    e.get(this, GridCellArray::pGridCellA)
        .wrapping_add(index.wrapping_mul(4))
}

// Typed from 0043d4d0
/// `thiscall(setting)`: the address of an integer setting's value (+4); for a null setting the zero
/// word at `01202800`, cleared first.
pub fn setting_value(e: &mut Engine, this: Ptr) -> u32 {
    if this.is_null() {
        e.set_global(SETTING_ZERO, 0u32);
        return SETTING_ZERO;
    }
    this.addr().wrapping_add(4)
}

// Typed from 00450b80
/// `cdecl(index)`: shadow scene node `index` of the table at `011f91c8`.
pub fn shadow_scene_node(e: &mut Engine, index: u32) -> u32 {
    e.global(SHADOW_SCENE_NODE_TABLE.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00454b30
/// `thiscall`: the word at +0x1e0 (a shadow scene node's portal graph, `pBSPortalGraph`).
pub fn portal_graph(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x1e0))
}

// Typed from 0045bc00
/// `thiscall(node, index)`: entry `index` of the node's child array (+0x9c), the count read through
/// `00658930`, the slot through `00877a30` and its pointer through `00559450`; null when `index` is not
/// below the count.
pub fn node_child(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let array = this.addr().wrapping_add(0x9c);
    let count = typed_call!(
        dispatch::FAMILY,
        0x0065_8930,
        dispatch::scene::array_size(e, Ptr::new(array))
    );
    if u32::from(count) <= index {
        return 0;
    }
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 004fd3e0
/// `thiscall`: the word at +0x88 (`TES::pWorldSpace`).
pub fn world_space(e: &mut Engine, this: Ptr<TES>) -> u32 {
    e.get(this, TES::pWorldSpace)
}

// Typed from 0070ec90
/// `thiscall`: the word at +0x64 (`TES::pWaterSystem`; the same code is other classes' getter).
pub fn word_at_64(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x64))
}

// Typed from 005a8080
/// `thiscall`: the address +0x3c (the water system's list of water groups).
pub fn address_3c(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(0x3c)
}

// Typed from 006733e0
/// `thiscall`: the word at +0x48 (the water system's LOD water group; the same code is other classes'
/// getter).
pub fn word_at_48(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x48))
}

// Typed from 007b52d0
/// `thiscall(list, position)`: the list position after `position` (its first word), or null for a null
/// position; the list is not read.
pub fn next_position(e: &mut Engine, _list: Ptr, position: Ptr) -> u32 {
    if position.is_null() {
        return 0;
    }
    e.mem.u32(position.addr())
}

// Typed from 006317a0
/// `thiscall(list, position)`: the address of a list position's item (+8); the list is not read.
pub fn item_address(_e: &mut Engine, _list: Ptr, position: Ptr) -> u32 {
    position.addr().wrapping_add(8)
}

// Typed from 0045bad0
/// `cdecl(rtti, object)`: false for a null object, otherwise whether its slot 8 (`GetRTTI`) answers
/// `rtti` (`0045baf0`).
pub fn is_exactly(e: &mut Engine, rtti: u32, object: Ptr) -> bool {
    if object.is_null() {
        return false;
    }
    typed_call!(FAMILY, 0x0045_baf0, rtti_is(e, object, rtti))
}

// Typed from 0045baf0
/// `thiscall(object, rtti)`: whether the object's slot 8 (`GetRTTI`) answers `rtti`.
pub fn rtti_is(e: &mut Engine, this: Ptr, rtti: u32) -> bool {
    e.vcall(this.addr(), 8, &[]).u32() == rtti
}

/// The allocator (`cdecl(size)`), a reference's angles (`00430830`), `std::abs` (`00408840`), the
/// `double` 0.01 the half extents are compared with, and the four constructors with their sizes.
const FLAT_LIMIT: u32 = 0x0101_6408;
const AABB_NEW: u32 = 0x00c3_7ec0;
const AABB_SIZE: u32 = 0x24;
const OBB_NEW: u32 = 0x00c3_6310;
const OBB_SIZE: u32 = 0x48;
const ROOM_NEW: u32 = 0x00c3_9640;
const ROOM_SIZE: u32 = 0xec;
const BOUND_NEW: u32 = 0x00c3_5e00;
const BOUND_SIZE: u32 = 0x10;
/// `TESObjectREFR::GetOrientation` (`thiscall(reference, out matrix)`) and
/// `GetMultiBoundHalfExtent`, the bound's shape setter and the room's bound setter.
const GET_ORIENTATION: u32 = 0x0056_fa00;
const GET_HALF_EXTENT: u32 = 0x0056_9880;
const SET_SHAPE: u32 = 0x004a_ddc0;
/// The reference's slot whose word the shape's slot 0xb8 is given, and a shape's centre (+0x18,
/// three floats) and axes (+0x24, a 3x3 matrix).
const SLOT_REFERENCE_WORD: u32 = 0x1f4;
const SLOT_SHAPE_SET: u32 = 0xb8;
const SHAPE_CENTER: u32 = 0x18;
const SHAPE_AXES: u32 = 0x24;
const MATRIX_SIZE: u32 = 9 * 4;

/// `count` words copied from `source` to `target`.
fn copy_words(e: &mut Engine, source: u32, target: u32, count: u32) {
    for k in 0..count {
        let word = e.mem.u32(source.wrapping_add(4 * k));
        e.mem.set_u32(target.wrapping_add(4 * k), word);
    }
}

// Typed from 00439680
/// The shape's three words at +0x18 set from `point` (`thiscall(shape, point)`).
pub fn set_center(e: &mut Engine, this: u32, point: u32) {
    copy_words(e, point, this.wrapping_add(SHAPE_CENTER), 3);
}

// Typed from 004396b0
/// The shape's nine words at +0x24 set from `matrix` (`thiscall(shape, matrix)`, `REP MOVSD`).
pub fn set_axes(e: &mut Engine, this: u32, matrix: u32) {
    copy_words(e, matrix, this.wrapping_add(SHAPE_AXES), MATRIX_SIZE / 4);
}

/// An object of `size` bytes from the allocator, built by `constructor`; null when the allocation
/// fails.
fn construct(e: &mut Engine, size: u32, constructor: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, size)
    );
    if block == 0 {
        return 0;
    }
    e.call(constructor, &args![block]).u32()
}

// Typed from 004396e0
/// A reference's multibound room (`cdecl(reference)`, null for none): an oriented box with the
/// reference's orientation when any of its three angles' absolute values is not below 0.01 (a NaN
/// too), else an axis-aligned one; either given the half extent and the reference's slot 0x1f4
/// word (its slot 0xb8), set on a new `BSMultiBound` set on a new `BSMultiBoundRoom`. Answers the
/// room.
pub fn make_room(e: &mut Engine, reference: u32) -> u32 {
    if reference == 0 {
        return 0;
    }
    let limit = e.mem.f64(FLAT_LIMIT);
    let mut oriented = false;
    for axis in 0..3u32 {
        let angles = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, reference)
        );
        let angle = x87_quiet_bits(e.mem.u32(angles.wrapping_add(4 * axis)));
        let size = f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, f32::from_bits(angle))
        ));
        // `FCOMP`, `TEST AH,5`, `JP`: taken unless the value is below.
        if !matches!(size.partial_cmp(&limit), Some(std::cmp::Ordering::Less)) {
            oriented = true;
            break;
        }
    }
    let shape = if oriented {
        let shape = construct(e, OBB_SIZE, OBB_NEW);
        e.with_stack(MATRIX_SIZE, |e, buffer| {
            let matrix = e.call(GET_ORIENTATION, &args![reference, buffer]).u32();
            typed_call!(FAMILY, 0x0043_96b0, set_axes(e, shape, matrix));
        });
        shape
    } else {
        construct(e, AABB_SIZE, AABB_NEW)
    };
    let extent = e.call(GET_HALF_EXTENT, &args![reference]).u32();
    typed_call!(FAMILY, 0x0043_9680, set_center(e, shape, extent));
    let word = e.vcall(reference, SLOT_REFERENCE_WORD, &args![]).u32();
    e.vcall(shape, SLOT_SHAPE_SET, &args![word]);
    let room = construct(e, ROOM_SIZE, ROOM_NEW);
    let bound = construct(e, BOUND_SIZE, BOUND_NEW);
    e.call(SET_SHAPE, &args![bound, shape]);
    typed_call!(
        crate::facegen::FAMILY,
        0x0043_9920,
        crate::facegen::ninode::set_animation_data(e, Ptr::new(room), bound)
    );
    room
}
