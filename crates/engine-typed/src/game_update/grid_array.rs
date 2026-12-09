//! `GridArray` (`004b9e20` to `004b9f70`): the base of the game's grid of exterior cells, a
//! square of `iDimension` by `iDimension` slots around a centre, with the virtual operations its
//! classes answer (detach all, shift, detach, clear and move one slot) and the scalar deleting
//! destructor of each. `GridCellArray` is [`super::cells`]'s and the multibound family's.
//!
//! The fields are read in place: the centre (+4, +8) and the side (+0xc). Every virtual call goes
//! through the object's vtable, as the exe makes it.

use super::FAMILY;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `GridArray`'s fields (Xbox PDB): after the vtable, `iCenterX`, `iCenterY`, `iDimension`.
const CENTER_X: u32 = 0x4;
const CENTER_Y: u32 = 0x8;
const DIMENSION: u32 = 0xc;
/// Its virtual slots (Xbox PDB vtable: `DetachAll` +0x08, `Shift` +0x14, `Detach` +0x18,
/// `ClearItem` +0x1c, `MoveItem` +0x20).
const SLOT_DETACH_ALL: u32 = 0x08;
const SLOT_SHIFT: u32 = 0x14;
const SLOT_DETACH: u32 = 0x18;
const SLOT_CLEAR_ITEM: u32 = 0x1c;
const SLOT_MOVE_ITEM: u32 = 0x20;
/// The `GridArray` vtable (`01020634`, RTTI `.?AVGridArray@@`).
const GRID_ARRAY_VTABLE: u32 = 0x0102_0634;
/// `abs`, the CRT's (one word).
const ABS: u32 = 0x00ec_7d40;

// Typed from 004b9e20
/// The scalar deleting destructor: the destructor body, then the object freed (`00401030`) when
/// bit 0 of `flags` is set. Returns `this`.
pub fn grid_array_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x004b_9e50,
        grid_array_destructor_body(e, this)
    );
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 004b9e50
/// The destructor body: stores the `GridArray` vtable.
pub fn grid_array_destructor_body(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, GRID_ARRAY_VTABLE);
}

// Typed from 004b9e70
/// `GridArray::Init`: sets `iCenterY` and then `iCenterX` to -10000.
pub fn grid_array_init(e: &mut Engine, this: u32) {
    e.mem.set_i32(this.wrapping_add(CENTER_Y), -10000);
    e.mem.set_i32(this.wrapping_add(CENTER_X), -10000);
}

// Typed from 004b9e90
/// Calls the object's virtual `DetachAll` (slot +0x8).
pub fn grid_array_detach_all_call(e: &mut Engine, this: u32) {
    e.vcall(this, SLOT_DETACH_ALL, &[]);
}

// Typed from 004b9eb0
/// `GridArray::DetachAll`: the virtual `Detach` (slot +0x18) on every cell `(x, y)`, `x` outer,
/// both below `iDimension` (read again at each step).
pub fn grid_array_detach_all(e: &mut Engine, this: u32) {
    let mut x = 0u32;
    while x < e.mem.u32(this.wrapping_add(DIMENSION)) {
        let mut y = 0u32;
        while y < e.mem.u32(this.wrapping_add(DIMENSION)) {
            e.vcall(this, SLOT_DETACH, &args![x, y]);
            y = y.wrapping_add(1);
        }
        x = x.wrapping_add(1);
    }
}

// Typed from 004b9f10
/// `GridArray::SetCenter`: shifts the grid (virtual `Shift`, slot +0x14) by the difference between
/// `(x, y)` and the current centre (read through the two word getters `00726070` and `0044ddc0`);
/// true when either difference is non-zero.
pub fn grid_array_set_center(e: &mut Engine, this: u32, x: i32, y: i32) -> bool {
    let dx = x.wrapping_sub(typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, this)
    ) as i32);
    let dy = y.wrapping_sub(typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, this)
    ) as i32);
    e.vcall(this, SLOT_SHIFT, &args![dx, dy]);
    dx != 0 || dy != 0
}

// Typed from 004b9f70
/// `GridArray::Shift`: moves the centre by `(dx, dy)`. When `abs(dx)` or `abs(dy)` (`00ec7d40`) is
/// not below `iDimension`, everything is detached (virtual slot +0x8). Otherwise the cells move one
/// step at a time, first along x until `dx` is used up, then along y: a negative step detaches the
/// last cell of each row (or column), moves every cell one place up from the end and clears the
/// first; a positive one detaches the first, moves one place down and clears the last.
pub fn grid_array_shift(e: &mut Engine, this: u32, dx: i32, dy: i32) {
    let mut dx = dx;
    let mut dy = dy;
    let center_x = e.mem.i32(this.wrapping_add(CENTER_X));
    e.mem
        .set_i32(this.wrapping_add(CENTER_X), center_x.wrapping_add(dx));
    let center_y = e.mem.i32(this.wrapping_add(CENTER_Y));
    e.mem
        .set_i32(this.wrapping_add(CENTER_Y), center_y.wrapping_add(dy));
    let dimension = |e: &Engine| e.mem.u32(this.wrapping_add(DIMENSION));
    if e.call(ABS, &args![dx]).u32() >= dimension(e) || e.call(ABS, &args![dy]).u32() >= dimension(e)
    {
        e.vcall(this, SLOT_DETACH_ALL, &[]);
        return;
    }
    while dx != 0 {
        if dx < 0 {
            let mut row = 0u32;
            while row < dimension(e) {
                let mut x = dimension(e).wrapping_sub(1);
                e.vcall(this, SLOT_DETACH, &args![x, row]);
                while x > 0 {
                    e.vcall(this, SLOT_MOVE_ITEM, &args![x.wrapping_sub(1), row, x, row]);
                    x = x.wrapping_sub(1);
                }
                e.vcall(this, SLOT_CLEAR_ITEM, &args![x, row]);
                row = row.wrapping_add(1);
            }
            dx = dx.wrapping_add(1);
        } else {
            let mut row = 0u32;
            while row < dimension(e) {
                let mut x = 0u32;
                e.vcall(this, SLOT_DETACH, &args![x, row]);
                while x < dimension(e).wrapping_sub(1) {
                    e.vcall(this, SLOT_MOVE_ITEM, &args![x.wrapping_add(1), row, x, row]);
                    x = x.wrapping_add(1);
                }
                e.vcall(this, SLOT_CLEAR_ITEM, &args![x, row]);
                row = row.wrapping_add(1);
            }
            dx = dx.wrapping_sub(1);
        }
    }
    while dy != 0 {
        if dy < 0 {
            let mut column = 0u32;
            while column < dimension(e) {
                let mut y = dimension(e).wrapping_sub(1);
                e.vcall(this, SLOT_DETACH, &args![column, y]);
                while y > 0 {
                    e.vcall(
                        this,
                        SLOT_MOVE_ITEM,
                        &args![column, y.wrapping_sub(1), column, y],
                    );
                    y = y.wrapping_sub(1);
                }
                e.vcall(this, SLOT_CLEAR_ITEM, &args![column, y]);
                column = column.wrapping_add(1);
            }
            dy = dy.wrapping_add(1);
        } else {
            let mut column = 0u32;
            while column < dimension(e) {
                let mut y = 0u32;
                e.vcall(this, SLOT_DETACH, &args![column, y]);
                while y < dimension(e).wrapping_sub(1) {
                    e.vcall(
                        this,
                        SLOT_MOVE_ITEM,
                        &args![column, y.wrapping_add(1), column, y],
                    );
                    y = y.wrapping_add(1);
                }
                e.vcall(this, SLOT_CLEAR_ITEM, &args![column, y]);
                column = column.wrapping_add(1);
            }
            dy = dy.wrapping_sub(1);
        }
    }
}
