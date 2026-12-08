//! `TES`'s water height at a position and its pass over the loaded cells, a node's free, the
//! counters and setters beside them, and the `Setting` constructors of the INI and renderer setting
//! collections with the renderer collection's singleton. `Setting`: its vtable (+0), `uValue` (+4)
//! and `pKey` (+8), 0xC bytes (Xbox PDB).

use super::{frame, grid_slot, grids_to_load, FAMILY, TES_GRID, TES_INTERIOR_CELL};
use crate::dispatch::{self, layout::LightLock};
use crate::multibound::{self, TES};
use crate::{crt, draw_f};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

/// The `TES` singleton (`011dea10`).
const TES_SINGLETON: u32 = 0x011d_ea10;
/// `-FLT_MAX` (`0xff7fffff` in `.rdata`), the height when a cell's flag bit 0 is set.
const LOWEST_HEIGHT: u32 = 0x0101_5f5c;
/// `thiscall(cell, position, &height) -> bool`: writes a water height at the position on every
/// path and answers whether water covers it.
const CELL_WATER_HEIGHT_AT: u32 = 0x0054_7250;
/// `TESObjectCELL::GetWaterHeight`, a float in ST0.
const CELL_GET_WATER_HEIGHT: u32 = 0x0054_71e0;
/// `TESWorldSpace::GetCellFromWorldCoord(position)` and `GetCellFromCellCoord(x, y)`.
const WORLD_SPACE_CELL_AT_POSITION: u32 = 0x0058_7550;
const WORLD_SPACE_CELL_AT_COORDINATES: u32 = 0x0058_75a0;
/// A world space's default water height (+0x7c).
const WORLD_SPACE_WATER_HEIGHT: u32 = 0x7c;
/// The `TESObjectCELL` function `0045cda0` runs on every loaded cell.
const CELL_VISIT: u32 = 0x0055_8c90;
/// An object's held pointer (+0x28) and the word at +4 of what it holds.
const HELD: u32 = 0x28;
const HELD_WORD: u32 = 4;
/// The counter at +0xb8.
const COUNTER: u32 = 0xb8;
/// The list node pool's lock (`011c5f80`) and free list (`011c5f58`); a node's next (+0) and
/// element (+4).
const NODE_LOCK: u32 = 0x011c_5f80;
const FREE_HEAD: u32 = 0x011c_5f58;
const NODE_ELEMENT: u32 = 4;
/// `Setting`'s fields.
const SETTING_VALUE: u32 = 4;
const SETTING_KEY: u32 = 8;
/// The vtables: `Setting`, `SettingT<INISettingCollection>`, `SettingT<RendererSettingCollection>`
/// and `RendererSettingCollection` (their RTTI).
const SETTING_VTABLE: u32 = 0x0101_2120;
const INI_SETTING_VTABLE: u32 = 0x0101_7720;
const RENDERER_SETTING_VTABLE: u32 = 0x0101_84fc;
const RENDERER_COLLECTION_VTABLE: u32 = 0x0101_8508;
/// `Setting`'s constructors with a word (`00404920`) and a float (`0040e130`), and its destructor
/// body (`00404950`).
const SETTING_CONSTRUCT_WORD: u32 = 0x0040_4920;
const SETTING_CONSTRUCT_FLOAT: u32 = 0x0040_e130;
const SETTING_DESTRUCT: u32 = 0x0040_4950;
/// The INI setting collection's singleton getter and constructor.
const INI_COLLECTION_INSTANCE: u32 = 0x0044_f560;
const INI_COLLECTION_CONSTRUCT: u32 = 0x0044_f600;
/// The renderer setting collection's destructor body, singleton and size.
const COLLECTION_DESTRUCT: u32 = 0x0087_7a10;
const RENDERER_COLLECTION_INSTANCE: u32 = 0x011f_35a4;
const RENDERER_COLLECTION_SIZE: u32 = 0x114;
/// A collection's slots that add (+4) and remove (+8) a setting.
const COLLECTION_ADD_SLOT: u32 = 4;
const COLLECTION_REMOVE_SLOT: u32 = 8;

// Typed from 0045cb90
/// `thiscall`: whether the held pointer (+0x28) is set and the word at +4 of what it holds is not
/// zero (only AL is set).
pub fn held_word_set(e: &mut Engine, this: Ptr) -> bool {
    let held = e.mem.u32(this.addr().wrapping_add(HELD));
    held != 0 && e.mem.u32(held.wrapping_add(HELD_WORD)) != 0
}

fn water_height_at(e: &mut Engine, cell: u32, position: Ptr, height: u32) -> bool {
    e.call(CELL_WATER_HEIGHT_AT, &args![cell, position, height])
        .bool()
}

fn world_space(e: &mut Engine) -> u32 {
    let tes = Ptr::<TES>::new(e.mem.u32(TES_SINGLETON));
    typed_call!(
        multibound::FAMILY,
        0x004f_d3e0,
        multibound::getters::world_space(e, tes)
    )
}

// Typed from 0045cbc0
/// `thiscall(TES, position, cell)`, `ret 8`: the water height at `position`, from `cell`, the
/// interior cell (+0x34, `005f36f0` in place) or the world space's cell under the position, then
/// from the 3 x 3 block of world space cells around it. The exe's branch that takes the block's
/// centre from `TES` (`0059bb30`, `0045cd60`) runs only without a cell, which every path that
/// reaches it has, so it is left out.
pub fn water_height(e: &mut Engine, this: Ptr, position: Ptr, cell: Ptr) -> f32 {
    e.with_stack(12, |e, locals| {
        let cell_height = locals.addr();
        let interior_height = locals.addr() + 4;
        let neighbour_height = locals.addr() + 8;
        let mut cell = cell.addr();
        let fallback = if cell != 0 {
            if water_height_at(e, cell, position, cell_height) {
                return e.mem.f32(cell_height);
            }
            if typed_call!(FAMILY, 0x0042_5fd0, frame::cell_is_interior(e, cell)) {
                return e.mem.f32(LOWEST_HEIGHT);
            }
            e.call(CELL_GET_WATER_HEIGHT, &args![cell]).f32()
        } else {
            let interior = e.mem.u32(this.addr().wrapping_add(TES_INTERIOR_CELL));
            if interior != 0 {
                let interior = e.mem.u32(this.addr().wrapping_add(TES_INTERIOR_CELL));
                water_height_at(e, interior, position, interior_height);
                return e.mem.f32(interior_height);
            }
            let space = world_space(e);
            cell = e
                .call(WORLD_SPACE_CELL_AT_POSITION, &args![space, position])
                .u32();
            if cell == 0 {
                let space = world_space(e);
                return typed_call!(
                    FAMILY,
                    0x0045_cd80,
                    world_space_water_height(e, Ptr::new(space))
                );
            }
            e.call(CELL_GET_WATER_HEIGHT, &args![cell]).f32()
        };
        let centre_x = typed_call!(FAMILY, 0x0054_4c30, frame::cell_grid_x(e, cell));
        let centre_y = typed_call!(FAMILY, 0x0054_4c60, frame::cell_grid_y(e, cell));
        e.mem.set_f32(neighbour_height, 0.0);
        let mut x = centre_x.wrapping_sub(1);
        while x < centre_x.wrapping_add(2) {
            let mut y = centre_y.wrapping_sub(1);
            while y < centre_y.wrapping_add(2) {
                let space = world_space(e);
                let neighbour = e
                    .call(WORLD_SPACE_CELL_AT_COORDINATES, &args![space, x, y])
                    .u32();
                if neighbour != 0
                    && neighbour != cell
                    && water_height_at(e, neighbour, position, neighbour_height)
                {
                    return e.mem.f32(neighbour_height);
                }
                y = y.wrapping_add(1);
            }
            x = x.wrapping_add(1);
        }
        fallback
    })
}

// Typed from 0045cd80
/// `thiscall`: a world space's default water height (+0x7c).
pub fn world_space_water_height(e: &mut Engine, this: Ptr) -> f32 {
    e.mem
        .f32(this.addr().wrapping_add(WORLD_SPACE_WATER_HEIGHT))
}

// Typed from 0045cda0
/// `thiscall(TES)`: runs `00558c90` on the interior cell, or on every cell of the grid (+8) while
/// `x` and `y` are below `uGridsToLoad`, read at every test.
pub fn visit_loaded_cells(e: &mut Engine, this: Ptr) {
    let interior = e.mem.u32(this.addr().wrapping_add(TES_INTERIOR_CELL));
    if interior != 0 {
        e.call(CELL_VISIT, &args![interior]);
        return;
    }
    let mut x = 0u32;
    while x < grids_to_load(e) {
        let mut y = 0u32;
        while y < grids_to_load(e) {
            let grid = e.mem.u32(this.addr().wrapping_add(TES_GRID));
            let slot = grid_slot(e, grid, x, y);
            let cell = e.mem.u32(slot);
            if cell != 0 {
                e.call(CELL_VISIT, &args![cell]);
            }
            y = y.wrapping_add(1);
        }
        x = x.wrapping_add(1);
    }
}

// Typed from 0045ce40
/// `thiscall`: adds one to the counter at +0xb8.
pub fn counter_up(e: &mut Engine, this: Ptr) {
    let at = this.addr().wrapping_add(COUNTER);
    let count = e.mem.u32(at);
    e.mem.set_u32(at, count.wrapping_add(1));
}

// Typed from 0045ce60
/// `thiscall`: takes one from the counter at +0xb8.
pub fn counter_down(e: &mut Engine, this: Ptr) {
    let at = this.addr().wrapping_add(COUNTER);
    let count = e.mem.u32(at);
    e.mem.set_u32(at, count.wrapping_sub(1));
}

// Typed from 0045ce80
/// `thiscall(this, value)`, `ret 4`: [`set_word_4`], then `this`.
pub fn set_word_4_through(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    typed_call!(FAMILY, 0x0045_cea0, set_word_4(e, this, value));
    this
}

// Typed from 0045cea0
/// `thiscall(this, value)`, `ret 4`: the word at +4 when `this` is not null; answers `this`.
pub fn set_word_4(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    if !this.is_null() {
        e.mem.set_u32(this.addr().wrapping_add(4), value);
    }
    this
}

// Typed from 0045cee0
/// `thiscall(pool, node)`, `ret 4`: under the list node pool's lock, clears the node's element and
/// pushes the node on the pool's free list; the receiver is unread. The translation's speech
/// diagnostic (`NV_SPEECH_CHECK`, not exe behaviour) takes no notes here while the family is on.
pub fn free_node(e: &mut Engine, _this: Ptr, node: Ptr) {
    let lock = Ptr::<LightLock>::new(NODE_LOCK);
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, lock, 0u32)
    );
    e.mem.set_u32(node.addr().wrapping_add(NODE_ELEMENT), 0);
    let head = e.mem.u32(FREE_HEAD);
    e.mem.set_u32(node.addr(), head);
    e.mem.set_u32(FREE_HEAD, node.addr());
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, lock)
    );
}

/// Hands a new setting to the INI setting collection's slot +4.
fn add_to_ini_collection(e: &mut Engine, setting: Ptr) {
    let collection = e.call(INI_COLLECTION_INSTANCE, &[]).u32();
    e.vcall(collection, COLLECTION_ADD_SLOT, &args![setting]);
}

// Typed from 0045cf30
/// `SettingT<INISettingCollection>`'s constructor with a byte (`thiscall(this, name, value)`,
/// `ret 8`): answers `this`.
pub fn ini_setting_byte(e: &mut Engine, this: Ptr, name: Ptr, value: u8) -> Ptr {
    typed_call!(FAMILY, 0x0045_cfb0, setting_byte(e, this, name, value));
    e.mem.set_u32(this.addr(), INI_SETTING_VTABLE);
    add_to_ini_collection(e, this);
    this
}

// Typed from 0045cfb0
/// `Setting`'s constructor with a byte (`thiscall(this, name, value)`, `ret 8`): the low byte of
/// `uValue` only; answers `this`.
pub fn setting_byte(e: &mut Engine, this: Ptr, name: Ptr, value: u8) -> Ptr {
    e.mem.set_u32(this.addr(), SETTING_VTABLE);
    e.mem
        .set_u32(this.addr().wrapping_add(SETTING_KEY), name.addr());
    e.mem.set_u8(this.addr().wrapping_add(SETTING_VALUE), value);
    this
}

// Typed from 0045cfe0
/// `SettingT<INISettingCollection>`'s constructor with a word (`thiscall(this, name, value)`,
/// `ret 8`): answers `this`.
pub fn ini_setting_word(e: &mut Engine, this: Ptr, name: Ptr, value: u32) -> Ptr {
    e.call(SETTING_CONSTRUCT_WORD, &args![this, name, value]);
    e.mem.set_u32(this.addr(), INI_SETTING_VTABLE);
    add_to_ini_collection(e, this);
    this
}

// Typed from 0045d060
/// `SettingT<RendererSettingCollection>`'s constructor with a float (`thiscall(this, name,
/// value)`, `ret 8`): the float goes on through the x87 (`FLD`, `FSTP`); answers `this`.
pub fn renderer_setting_float(e: &mut Engine, this: Ptr, name: Ptr, value: f32) -> Ptr {
    e.call(
        SETTING_CONSTRUCT_FLOAT,
        &args![this, name, x87_quiet(value).to_bits()],
    );
    e.mem.set_u32(this.addr(), RENDERER_SETTING_VTABLE);
    let collection = typed_call!(FAMILY, 0x0045_d180, renderer_collection(e));
    e.vcall(collection.addr(), COLLECTION_ADD_SLOT, &args![this]);
    this
}

// Typed from 0045d0e0
/// `SettingT<RendererSettingCollection>`'s scalar deleting destructor (`thiscall(this, flags)`,
/// `ret 4`): the block is freed when bit 0 of `flags` is set; answers `this`.
pub fn renderer_setting_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0045_d110, renderer_setting_destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this.cast())
        );
    }
    this
}

// Typed from 0045d110
/// `SettingT<RendererSettingCollection>`'s destructor body (`thiscall`).
pub fn renderer_setting_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), RENDERER_SETTING_VTABLE);
    let collection = typed_call!(FAMILY, 0x0045_d180, renderer_collection(e));
    e.vcall(collection.addr(), COLLECTION_REMOVE_SLOT, &args![this]);
    e.call(SETTING_DESTRUCT, &args![this]);
}

// Typed from 0045d180
/// The renderer setting collection singleton (`011f35a4`), made on first use.
pub fn renderer_collection(e: &mut Engine) -> Ptr {
    typed_call!(FAMILY, 0x0045_d190, make_renderer_collection(e));
    Ptr::new(e.mem.u32(RENDERER_COLLECTION_INSTANCE))
}

// Typed from 0045d190
/// Makes the renderer setting collection singleton when there is none: 0 when the allocation
/// fails.
pub fn make_renderer_collection(e: &mut Engine) {
    if e.mem.u32(RENDERER_COLLECTION_INSTANCE) != 0 {
        return;
    }
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, RENDERER_COLLECTION_SIZE)
    );
    let instance = if block.is_null() {
        0
    } else {
        typed_call!(FAMILY, 0x0045_d220, renderer_collection_construct(e, block)).addr()
    };
    e.mem.set_u32(RENDERER_COLLECTION_INSTANCE, instance);
}

// Typed from 0045d220
/// `RendererSettingCollection`'s constructor (`thiscall`): answers `this`.
pub fn renderer_collection_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(INI_COLLECTION_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), RENDERER_COLLECTION_VTABLE);
    this
}

// Typed from 0045d240
/// `thiscall`: the renderer setting collection's destructor body `00877a10`; EAX keeps its answer.
pub fn renderer_collection_destruct(e: &mut Engine, this: Ptr) {
    e.call(COLLECTION_DESTRUCT, &args![this]);
}
