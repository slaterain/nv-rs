//! `GridCellArray`'s members of this family (`004ba3d0` to `004baec0`): the grid of exterior
//! cells' destructor chain and slot stores, its walks over every filled slot (the land-attached
//! pass, the distant texture blending, the border-pattern passes, the reference sounds) and the
//! canopy shadow mask texture's release. [`GridCellArray::Get`](crate::multibound::getters::grid_cell)
//! (`004ba490`) is the multibound family's; the `GridArray` base is [`super::grid_array`]'s.
//!
//! The side (+0xc) is read through its getter (`0084e3a0`) where the exe calls it, and each slot is
//! found by the registered getter, so the typed code reaches the typed one. The cells stay in guest
//! memory; a virtual call (the grid's `ClearItem`) goes through the object's vtable as the exe
//! makes it.

use super::{grid_array, FAMILY};
use crate::multibound;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `GridCellArray`'s words (Xbox PDB): the `GridArray` base is the first 0x10 bytes; then the cell
/// slots, the world centre, the land-attached flag and the rendered texture pointer.
const SLOTS: u32 = 0x10;
const WORLD_CENTER: u32 = 0x14;
const LAND_ATTACHED: u32 = 0x20;
const RENDERED_TEXTURE: u32 = 0x24;
/// The `GridCellArray` vtable (`01020698`, RTTI `.?AVGridCellArray@@`).
const GRID_CELL_ARRAY_VTABLE: u32 = 0x0102_0698;
/// Its `ClearItem` slot.
const SLOT_CLEAR_ITEM: u32 = 0x1c;
/// The border toggle bytes of the two border-pattern passes and the static flag
/// `bRecreateCanopyShadowMaskTexture`.
const RECREATE_CANOPY_SHADOW_MASK_TEXTURE: u32 = 0x0118_9184;
/// What the passes hand on: the shadow mask source file name string, the cell statics, the
/// singleton at `011ca0d8` and its setter, the texture manager and its returned texture, the
/// exterior world's move, a cell's detach and attach, the land and cell functions of the walks.
const GRID_CELL_SOURCE_FILE_NAME: u32 = 0x0102_06c0;
const CELL_INIT_STATICS: u32 = 0x0054_1b80;
const CELL_STATICS_TEARDOWN: u32 = 0x0054_1c00;
const READ_FLAG_61D: u32 = 0x0042_26e0;
const KILL_ALL_FLAG_OWNER: u32 = 0x011c_3f2c;
const SINGLETON_GET: u32 = 0x0045_1010;
const SINGLETON_SET: u32 = 0x0045_1570;
const TEXTURE_MANAGER_GET: u32 = 0x004a_0ea0;
const RETURN_RENDERED_TEXTURE: u32 = 0x00b6_da10;
const CELL_MOVE_EXTERIOR_WORLD: u32 = 0x0055_46a0;
const CELL_ATTACH_TO_WORLD: u32 = 0x0055_2970;
const CELL_GET_LAND: u32 = 0x0054_6fb0;
const LAND_FUNCTION_5374F0: u32 = 0x0053_74f0;
const CELL_FUNCTION_5535F0: u32 = 0x0055_35f0;
const LAND_INIT_DISTANT_TEXTURE_BLENDING: u32 = 0x0054_00e0;
const LAND_FUNCTION_53FA40: u32 = 0x0053_fa40;
const CELL_FUNCTION_554960: u32 = 0x0055_4960;
const CELL_FUNCTION_5549D0: u32 = 0x0055_49d0;
/// The scope timer's constructor and destructor.
const SCOPE_TIMER_CONSTRUCT: u32 = 0x0040_4eb0;
const SCOPE_TIMER_DESTROY: u32 = 0x0040_4ee0;
/// Smart pointer assignment and release.
const SMART_POINTER_SET: u32 = 0x0066_b0d0;
const SMART_POINTER_DESTRUCT: u32 = 0x0045_cec0;

/// The grid's side, through its getter as the exe reads it.
#[inline]
fn dimension(e: &mut Engine, this: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this))
}

/// The address of the slot at (x, y), through the multibound family's getter.
#[inline]
fn grid_slot(e: &mut Engine, this: u32, x: u32, y: u32) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x004b_a490,
        multibound::getters::grid_cell(e, Ptr::new(this), x, y)
    )
}

/// The cell pointer held in `slot`.
#[inline]
fn cell_in(e: &Engine, slot: u32) -> u32 {
    e.mem.u32(slot)
}

// Typed from 004ba3d0
/// The scalar deleting destructor: the destructor body, then the object freed (`00401030`) when
/// bit 0 of `flags` is set. Returns `this`.
pub fn grid_cell_array_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x004b_a400,
        grid_cell_array_destructor_body(e, this)
    );
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 004ba400
/// The destructor body: stores the vtable, kills every cell, clears the canopy shadow mask
/// texture, frees the slot array, releases the rendered texture pointer and runs the `GridArray`
/// destructor body.
pub fn grid_cell_array_destructor_body(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, GRID_CELL_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x004b_a600, grid_cell_array_kill_all(e, this));
    typed_call!(
        FAMILY,
        0x004b_aec0,
        grid_cell_array_clear_canopy_shadow_mask_texture(e, this)
    );
    let slots = e.mem.u32(this.wrapping_add(SLOTS));
    e.call(0x0040_1030, &args![slots]);
    e.call(
        SMART_POINTER_DESTRUCT,
        &args![this.wrapping_add(RENDERED_TEXTURE)],
    );
    typed_call!(
        FAMILY,
        0x004b_9e50,
        grid_array::grid_array_destructor_body(e, this)
    );
}

// Typed from 004ba4e0
/// Stores the cell pointer that `value` points to into slot `(x, y)` (nothing outside the grid); a
/// null `value` calls the virtual `ClearItem` (slot +0x1c) instead.
pub fn fn_004ba4e0(e: &mut Engine, this: u32, x: u32, y: u32, value: u32) {
    let limit = dimension(e, this);
    if x >= limit || y >= limit {
        return;
    }
    if value == 0 {
        e.vcall(this, SLOT_CLEAR_ITEM, &args![x, y]);
        return;
    }
    let row_length = dimension(e, this);
    let index = row_length.wrapping_mul(x).wrapping_add(y);
    let slots = e.mem.u32(this.wrapping_add(SLOTS));
    let cell = e.mem.u32(value);
    e.mem
        .set_u32(slots.wrapping_add(index.wrapping_mul(4)), cell);
}

// Typed from 004ba550
/// `GridCellArray::Set`: stores `cell` in slot `(x, y)` (found with `Get`); a null `cell` calls the
/// virtual `ClearItem` (slot +0x1c).
pub fn grid_cell_array_set(e: &mut Engine, this: u32, x: u32, y: u32, cell: u32) {
    if cell == 0 {
        e.vcall(this, SLOT_CLEAR_ITEM, &args![x, y]);
        return;
    }
    let slot = grid_slot(e, this, x, y);
    e.mem.set_u32(slot, cell);
}

// Typed from 004ba5a0
/// `GridCellArray::GetAttached`: false for an empty slot, otherwise the cell test `00450ff0`.
pub fn grid_cell_array_get_attached(e: &mut Engine, this: u32, x: u32, y: u32) -> bool {
    let slot = grid_slot(e, this, x, y);
    let cell = cell_in(e, slot);
    if cell == 0 {
        return false;
    }
    typed_call!(FAMILY, 0x0045_0ff0, super::cells::cell_is_loaded(e, cell))
}

// Typed from 004ba5e0
/// `GridCellArray::Init`: `GridArray::Init`, then `TESObjectCELL::InitStatics`.
pub fn grid_cell_array_init(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x004b_9e70, grid_array::grid_array_init(e, this));
    e.call(CELL_INIT_STATICS, &args![]);
}

// Typed from 004ba600
/// `GridCellArray::KillAll`: detaches every cell (the virtual `DetachAll`), then tears down the
/// cell statics when the flag at +0x61d of the object in `011c3f2c` is set.
pub fn grid_cell_array_kill_all(e: &mut Engine, this: u32) {
    typed_call!(
        FAMILY,
        0x004b_9e90,
        grid_array::grid_array_detach_all_call(e, this)
    );
    let owner: u32 = e.global(KILL_ALL_FLAG_OWNER);
    if e.call(READ_FLAG_61D, &args![owner]).u8() != 0 {
        e.call(CELL_STATICS_TEARDOWN, &args![]);
    }
}

// Typed from 004ba630
/// `GridCellArray::SetCenter`: when `GridArray::SetCenter` moves the grid, stores the world centre
/// `(x << 12, y << 12, 0)`, hands it to `TESObjectCELL::MoveExteriorWorld` and clears
/// `bLandAttached`. Returns whether the grid moved.
pub fn grid_cell_array_set_center(e: &mut Engine, this: u32, x: i32, y: i32) -> bool {
    let moved = typed_call!(
        FAMILY,
        0x004b_9f10,
        grid_array::grid_array_set_center(e, this, x, y)
    );
    if moved {
        e.mem
            .set_f32(this.wrapping_add(WORLD_CENTER), x.wrapping_shl(12) as f32);
        e.mem.set_f32(
            this.wrapping_add(WORLD_CENTER + 4),
            y.wrapping_shl(12) as f32,
        );
        e.mem.set_f32(this.wrapping_add(WORLD_CENTER + 8), 0.0);
        e.call(
            CELL_MOVE_EXTERIOR_WORLD,
            &args![this.wrapping_add(WORLD_CENTER)],
        );
        e.mem.set_u8(this.wrapping_add(LAND_ATTACHED), 0);
    }
    moved
}

// Typed from 004ba700
/// `GridCellArray::ClearItem`: empties slot `(x, y)` and clears `bLandAttached`.
pub fn grid_cell_array_clear_item(e: &mut Engine, this: u32, x: u32, y: u32) {
    let slot = grid_slot(e, this, x, y);
    e.mem.set_u32(slot, 0);
    e.mem.set_u8(this.wrapping_add(LAND_ATTACHED), 0);
}

// Typed from 004ba740
/// `GridCellArray::MoveItem`: stores the cell of slot `(from_x, from_y)` into slot `(to_x, to_y)`.
/// A source outside the grid has no slot, so the destination is cleared through the virtual
/// `ClearItem`.
pub fn grid_cell_array_move_item(
    e: &mut Engine,
    this: u32,
    from_x: u32,
    from_y: u32,
    to_x: u32,
    to_y: u32,
) {
    let source = grid_slot(e, this, from_x, from_y);
    typed_call!(
        FAMILY,
        0x004b_a4e0,
        fn_004ba4e0(e, this, to_x, to_y, source)
    );
}

// Typed from 004ba770
/// `GridCellArray::SwapItem`: exchanges the cells of slots `(x1, y1)` and `(x2, y2)`.
pub fn grid_cell_array_swap_item(e: &mut Engine, this: u32, x1: u32, y1: u32, x2: u32, y2: u32) {
    let first = grid_slot(e, this, x1, y1);
    let saved = e.mem.u32(first);
    let second = grid_slot(e, this, x2, y2);
    typed_call!(FAMILY, 0x004b_a4e0, fn_004ba4e0(e, this, x1, y1, second));
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), saved);
        typed_call!(
            FAMILY,
            0x004b_a4e0,
            fn_004ba4e0(e, this, x2, y2, local.addr())
        );
    });
}

// Typed from 004ba7d0
/// Skipped while `bLandAttached` is set. Otherwise, under a scope timer (the grid cell unit's
/// source, line 0x10d), runs the land function `005374f0` on the land of every filled slot's cell and then
/// the cell function `005535f0` on the cell, and sets `bLandAttached`.
pub fn fn_004ba7d0(e: &mut Engine, this: u32) {
    if e.mem.u8(this.wrapping_add(LAND_ATTACHED)) != 0 {
        return;
    }
    let timer = e.mem.alloc(8);
    e.call(
        SCOPE_TIMER_CONSTRUCT,
        &args![timer, 0x1bu32, 1u32, GRID_CELL_SOURCE_FILE_NAME, 0x10du32],
    );
    let limit = dimension(e, this);
    for x in 0..limit {
        for y in 0..limit {
            let slot = grid_slot(e, this, x, y);
            if slot != 0 {
                let cell = cell_in(e, slot);
                if cell != 0 {
                    let land = e.call(CELL_GET_LAND, &args![cell]).u32();
                    e.call(LAND_FUNCTION_5374F0, &args![land]);
                    e.call(CELL_FUNCTION_5535F0, &args![cell]);
                }
            }
        }
    }
    e.mem.set_u8(this.wrapping_add(LAND_ATTACHED), 1);
    e.call(SCOPE_TIMER_DESTROY, &args![timer]);
    e.mem.free(timer);
}

// Typed from 004ba8d0
/// Runs `TESObjectLAND::InitDistantTextureBlending` on the land of every filled slot's cell.
pub fn fn_004ba8d0(e: &mut Engine, this: u32) {
    let limit = dimension(e, this);
    for x in 0..limit {
        for y in 0..limit {
            let slot = grid_slot(e, this, x, y);
            if slot != 0 {
                let cell = cell_in(e, slot);
                if cell != 0 {
                    let land = e.call(CELL_GET_LAND, &args![cell]).u32();
                    e.call(LAND_INIT_DISTANT_TEXTURE_BLENDING, &args![land]);
                }
            }
        }
    }
}

// Typed from 004ba960
/// `GridCellArray::AttachToWorld`: attaches the cell of slot `(x, y)`, if any, to `root`.
pub fn grid_cell_array_attach_to_world(e: &mut Engine, this: u32, root: u32, x: u32, y: u32) {
    let slot = grid_slot(e, this, x, y);
    let cell = cell_in(e, slot);
    if cell != 0 {
        e.call(CELL_ATTACH_TO_WORLD, &args![cell, root]);
    }
}

// Typed from 004baca0
/// For every filled slot whose cell passes the test `00450ff0` and has a land, runs the land
/// function `0053fa40(flag)` on the land.
pub fn fn_004baca0(e: &mut Engine, this: u32, flag: u8) {
    let mut x = 0;
    while x < dimension(e, this) {
        let mut y = 0;
        while y < dimension(e, this) {
            let slot = grid_slot(e, this, x, y);
            let cell = cell_in(e, slot);
            if cell != 0 && typed_call!(FAMILY, 0x0045_0ff0, super::cells::cell_is_loaded(e, cell))
            {
                let land = e.call(CELL_GET_LAND, &args![cell]).u32();
                if land != 0 {
                    e.call(LAND_FUNCTION_53FA40, &args![land, u32::from(flag)]);
                }
            }
            y += 1;
        }
        x += 1;
    }
}

// Typed from 004bad40
/// When the object `00451010` returns is not null: runs the cell function `00554960(!flag)` on
/// every filled slot's cell that passes `00450ff0`, where `flag` is the byte [`fn_004bae00`] reads
/// from that object.
pub fn fn_004bad40(e: &mut Engine, this: u32) {
    let object = e.call(SINGLETON_GET, &args![]).u32();
    if object == 0 {
        return;
    }
    let flag = typed_call!(FAMILY, 0x004b_ae00, fn_004bae00(e, object));
    let argument = u32::from(flag == 0);
    let mut x = 0;
    while x < dimension(e, this) {
        let mut y = 0;
        while y < dimension(e, this) {
            let slot = grid_slot(e, this, x, y);
            let cell = cell_in(e, slot);
            if cell != 0 && typed_call!(FAMILY, 0x0045_0ff0, super::cells::cell_is_loaded(e, cell))
            {
                e.call(CELL_FUNCTION_554960, &args![cell, argument]);
            }
            y += 1;
        }
        x += 1;
    }
}

// Typed from 004bae00
/// The byte at +0x16 of `this` (the object `00451010` returns).
pub fn fn_004bae00(e: &mut Engine, this: u32) -> u8 {
    e.mem.u8(this.wrapping_add(0x16))
}

// Typed from 004bae20
/// When the object `00451010` returns is not null: runs the cell function `005549d0(flag)` on
/// every filled slot's cell that passes `00450ff0`.
pub fn fn_004bae20(e: &mut Engine, this: u32, flag: u8) {
    if e.call(SINGLETON_GET, &args![]).u32() == 0 {
        return;
    }
    let mut x = 0;
    while x < dimension(e, this) {
        let mut y = 0;
        while y < dimension(e, this) {
            let slot = grid_slot(e, this, x, y);
            let cell = cell_in(e, slot);
            if cell != 0 && typed_call!(FAMILY, 0x0045_0ff0, super::cells::cell_is_loaded(e, cell))
            {
                e.call(CELL_FUNCTION_5549D0, &args![cell, u32::from(flag)]);
            }
            y += 1;
        }
        x += 1;
    }
}

// Typed from 004baec0
/// `GridCellArray::ClearCanopyShadowMaskTexture`: when the rendered texture is set, clears the
/// pointer at `011f95e8`, returns the texture to the texture manager (`ReturnRenderedTexture`),
/// empties the pointer and sets `bRecreateCanopyShadowMaskTexture`.
pub fn grid_cell_array_clear_canopy_shadow_mask_texture(e: &mut Engine, this: u32) {
    let slot = this.wrapping_add(RENDERED_TEXTURE);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
        e.call(SINGLETON_SET, &args![0u32]);
        let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        let manager = e.call(TEXTURE_MANAGER_GET, &args![]).u32();
        e.call(RETURN_RENDERED_TEXTURE, &args![manager, texture]);
        e.call(SMART_POINTER_SET, &args![slot, 0u32]);
        e.set_global(RECREATE_CANOPY_SHADOW_MASK_TEXTURE, 1u8);
    }
}
