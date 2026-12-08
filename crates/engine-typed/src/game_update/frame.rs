//! `Main::OnIdle`'s steps of the game update on main: the player's update (`0086f940`), the current
//! grid cell's follow (`0086fbe0`), the process lists' and current cell's frame step (`0086fc60`),
//! the menus' three updates (`0086fd70`) and their small setters; the cell readers the player's
//! update asks every frame (whether a cell is interior, its exterior data and grid coordinates,
//! whether a point lies in it, `TES`'s cell tests); the update record (`NiUpdateData`'s
//! constructor) and the scene graph's parallel node update task (`0087cf50`). See the family's
//! documentation ([`super`]) for the rules.

use super::{FAMILY, TES_INTERIOR_CELL};
use crate::{interface, pathing, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{fistp, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// The player (`011dea3c`), `TES` (`011dea10`) and the data handler (`011c3f2c`).
const PLAYER: u32 = 0x011d_ea3c;
const TES_OBJECT: u32 = 0x011d_ea10;
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The interface flags `Main::OnIdle` refreshes: a menu is up, a dialogue, the fader's first state.
const IN_MENU: u32 = 0x011d_ea2b;
const IN_DIALOGUE: u32 = 0x011d_ea2c;
const FADER_ONE: u32 = 0x011d_ea2d;
/// The byte that holds the grid where it is (`0086fbe0` leaves it alone while set).
const GRID_HELD: u32 = 0x011d_8907;
/// `Main`'s fly camera (+6) and time frozen (+7) bytes.
const MAIN_FLY_CAMERA: u32 = 6;
const MAIN_FREEZE_TIME: u32 = 7;
/// The frame timer (`011f6394`; its seconds at +0xc, `0084d030`) and the scaled seconds
/// (`011dea30`).
const FRAME_TIMER: u32 = 0x011f_6394;
const SCALED_SECONDS: u32 = 0x011d_ea30;
/// The VATS mode object (`011f2250`) whose time multiplier (`009c8cc0`) scales the player's step,
/// and the player's update depth byte (`011e07a8`).
const VATS_MODE: u32 = 0x011f_2250;
const PLAYER_UPDATE_DEPTH: u32 = 0x011e_07a8;
/// The process lists (`011e0e80`) and the processor count setting (`011c3ea4`, its value the word
/// at +4: `0043d4d0`).
const PROCESS_LISTS: u32 = 0x011e_0e80;
const PROCESSORS: u32 = 0x011c_3ea4;
/// The player's slots: its 3D (0x1d0) and its update (0x2f8, `PlayerCharacter::Update`, this
/// family's [`super::player::update`] when the slot holds it).
const SLOT_3D: u32 = 0x1d0;
const SLOT_PLAYER_UPDATE: u32 = 0x2f8;
const PLAYER_UPDATE_BODY: u32 = 0x0093_e860;
/// A reference's parent cell (+0x40, `008d6f30`) and position (+0x30, `00436aa0`).
const REFERENCE_CELL: u32 = 0x40;
const REFERENCE_POSITION: u32 = 0x30;
/// A cell's flags byte (+0x24, bit 0 interior) and its data (+0x48: the exterior data's grid x and
/// y at +0 and +4).
const CELL_FLAGS: u32 = 0x24;
const CELL_DATA: u32 = 0x48;
/// `TES`'s cell test bytes (+0x51, +0x52).
const TES_CELL_TESTS: u32 = 0x51;
const TES_CELL_TESTS_2: u32 = 0x52;

/// The callees by address: the player's position request (`0093bea0`), its menu update
/// (`009481d0`), its fly camera update (`009466d0`), the VATS multiplier (`009c8cc0`) (the AI
/// family's area); `TES::UpdateCurrentGridCell` (`00452580`, JIP's mini map seam inside), the
/// cell's world space (`0054ddd0`), the data handler's cell at a point (`00461bc0`), the cell's
/// state tests (`00450fb0`), the area load (`00457d70`), the player's attach (`00548230`), the
/// cell's acoustic space (`00547590`), the shader accumulator's refresh (`00b655b0`), the player's
/// world space refresh (`00575d70`); the process lists' updates (`009746c0`, `00974420`), the
/// current cell's steps (`00453550`, `004537c0`) and the particle systems' update (`0045a190`,
/// `00c50610`).
const PLAYER_POSITION_REQUEST: u32 = 0x0093_bea0;
const PLAYER_MENU_UPDATE: u32 = 0x0094_81d0;
const PLAYER_FLY_CAMERA: u32 = 0x0094_66d0;
const VATS_TIME_MULTIPLIER: u32 = 0x009c_8cc0;
const TES_UPDATE_CURRENT_GRID_CELL: u32 = 0x0045_2580;
const DATA_HANDLER_CELL_AT: u32 = 0x0046_1bc0;
const CELL_IS_STATE_3: u32 = 0x0045_0fb0;
const TES_LOAD_AREA: u32 = 0x0045_7d70;
const CELL_ATTACH: u32 = 0x0054_8230;
const CELL_ACOUSTIC_SPACE: u32 = 0x0054_7590;
const ACCUMULATOR_REFRESH: u32 = 0x00b6_55b0;
const PLAYER_WORLD_SPACE_REFRESH: u32 = 0x0057_5d70;
const PROCESS_LISTS_UPDATE_THREADED: u32 = 0x0097_46c0;
const PROCESS_LISTS_UPDATE: u32 = 0x0097_4420;
const TES_STEP: u32 = 0x0045_3550;
const TES_STEP_PAUSED: u32 = 0x0045_37c0;
const PARTICLES_HOLDER: u32 = 0x0045_a190;
const PARTICLES_UPDATE: u32 = 0x00c5_0610;
/// The node update task's slot on the node (0xc0, `UpdateTransformAndBounds`).
const NODE_UPDATE_DATA_SIZE: u32 = 12;

/// The frame timer's seconds as the exe pushes them (`0084d030`'s `FLD dword`, then `FSTP`).
#[inline]
fn timer_seconds(e: &Engine) -> u32 {
    x87_quiet_bits(e.mem.u32(FRAME_TIMER.wrapping_add(0xc)))
}

/// The processor count setting's value, read in place each time the exe asks.
#[inline]
fn processors(e: &Engine) -> i32 {
    e.mem.u32(PROCESSORS.wrapping_add(4)) as i32
}

/// A byte flag.
#[inline]
fn flag(e: &Engine, at: u32) -> bool {
    e.mem.u8(at) != 0
}

// Typed from 0086f940
/// `Main::OnIdle_UpdatePlayer` (Xbox PDB; `thiscall(main)`): unless the player's position request
/// (`0093bea0`) took the frame: in a menu that is not the Pipboy opening, the player's menu update
/// (`009481d0`); with the fly camera, its update (`009466d0` with the seconds and the freeze byte)
/// when the player has a 3D; else, with a 3D, the player's step (slot 0x2f8 with the seconds times
/// the VATS multiplier, the depth byte `011e07a8` raised around it). Then, when the player's cell
/// is exterior and the position left it ([`cell_holds_point`]), the cell at the position
/// (`00461bc0`) gets the player: the current grid cell follows (`00452580`, the area loaded while
/// `TES` runs its cell tests) when that cell is neither in state 3 nor loaded, and the player is
/// attached there (`00548230`) between the attach flags, its acoustic space kept; the shader
/// accumulator is refreshed.
pub fn update_player(e: &mut Engine, this: u32) {
    let player = e.mem.u32(PLAYER);
    if e.call(PLAYER_POSITION_REQUEST, &args![player]).u8() != 0 {
        return;
    }
    if flag(e, IN_MENU)
        && !typed_call!(
            interface::FAMILY,
            0x0070_9bc0,
            interface::interface_cpp_p3::interface_is_pipboy_opening(e)
        )
    {
        let player = e.mem.u32(PLAYER);
        e.call(PLAYER_MENU_UPDATE, &args![player]);
        return;
    }
    if flag(e, this.wrapping_add(MAIN_FLY_CAMERA)) {
        let player = e.mem.u32(PLAYER);
        if e.vcall(player, SLOT_3D, &args![]).u32() != 0 {
            let freeze = u32::from(e.mem.u8(this.wrapping_add(MAIN_FREEZE_TIME)));
            let seconds = timer_seconds(e);
            let player = e.mem.u32(PLAYER);
            e.call(PLAYER_FLY_CAMERA, &args![player, seconds, freeze]);
        }
        return;
    }
    let player = e.mem.u32(PLAYER);
    if e.vcall(player, SLOT_3D, &args![]).u32() != 0 {
        let depth = e.mem.u8(PLAYER_UPDATE_DEPTH).wrapping_add(1);
        e.mem.set_u8(PLAYER_UPDATE_DEPTH, depth);
        let seconds = f32::from_bits(timer_seconds(e));
        // The multiplier is a float the callee loads last (`FLD dword`): its product with the
        // seconds, stored as a float, is the float product at either precision.
        let multiplier = e.call(VATS_TIME_MULTIPLIER, &args![VATS_MODE]).f32();
        let step = multiplier * seconds;
        let player = e.mem.u32(PLAYER);
        if crate::slot_target(e, player, SLOT_PLAYER_UPDATE) == PLAYER_UPDATE_BODY {
            typed_call!(FAMILY, 0x0093_e860, super::player::update(e, player, step));
        } else {
            e.vcall(player, SLOT_PLAYER_UPDATE, &args![step]);
        }
        let depth = e.mem.u8(PLAYER_UPDATE_DEPTH).wrapping_sub(1);
        e.mem.set_u8(PLAYER_UPDATE_DEPTH, depth);
    }
    let player = e.mem.u32(PLAYER);
    let cell = e.mem.u32(player.wrapping_add(REFERENCE_CELL));
    let position = player.wrapping_add(REFERENCE_POSITION);
    let x = e.mem.u32(position);
    let y = e.mem.u32(position.wrapping_add(4));
    let z = e.mem.u32(position.wrapping_add(8));
    if cell == 0 || typed_call!(FAMILY, 0x0042_5fd0, cell_is_interior(e, cell)) {
        return;
    }
    if holds(e, cell, x, y) {
        return;
    }
    e.with_stack(12, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, x);
        e.mem.set_u32(local.wrapping_add(4), y);
        e.mem.set_u32(local.wrapping_add(8), z);
        let world_space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, cell)
        );
        let handler = e.mem.u32(DATA_HANDLER);
        let grid_cell = e
            .call(
                DATA_HANDLER_CELL_AT,
                &args![
                    handler,
                    x87_quiet_bits(x),
                    x87_quiet_bits(y),
                    world_space,
                    1u32
                ],
            )
            .u32();
        if grid_cell == 0 {
            return;
        }
        if e.call(CELL_IS_STATE_3, &args![grid_cell]).u8() == 0
            && !typed_call!(
                FAMILY,
                0x0045_0ff0,
                super::cells::cell_is_loaded(e, grid_cell)
            )
        {
            let tes = e.mem.u32(TES_OBJECT);
            e.call(TES_UPDATE_CURRENT_GRID_CELL, &args![tes, local, 1u32]);
            let tes = e.mem.u32(TES_OBJECT);
            if typed_call!(FAMILY, 0x0045_1530, tes_running_cell_tests(e, tes)) {
                let tes = e.mem.u32(TES_OBJECT);
                e.call(TES_LOAD_AREA, &args![tes, 0u32, 0u32, 0u32]);
            }
        }
        typed_call!(FAMILY, 0x0086_fba0, set_attaching(e, 1));
        let player = e.mem.u32(PLAYER);
        typed_call!(FAMILY, 0x0086_fbc0, set_player_attaching(e, player, 1));
        let player = e.mem.u32(PLAYER);
        e.call(CELL_ATTACH, &args![grid_cell, player, 0u32]);
        let acoustic = e.call(CELL_ACOUSTIC_SPACE, &args![grid_cell]).u32();
        typed_call!(FAMILY, 0x0086_fbb0, set_acoustic_space(e, acoustic));
        let player = e.mem.u32(PLAYER);
        typed_call!(FAMILY, 0x0086_fbc0, set_player_attaching(e, player, 0));
        typed_call!(FAMILY, 0x0086_fba0, set_attaching(e, 0));
        let accumulator = typed_call!(
            crate::render::FAMILY,
            0x00b4_f5c0,
            crate::render::passes::shader_accumulator(e)
        );
        if accumulator != 0 {
            e.call(ACCUMULATOR_REFRESH, &args![accumulator]);
        }
    });
}

// Typed from 0086fba0
/// `cdecl(value)`: the byte at `011dcfa6` (set while the player is attached to a new cell).
pub fn set_attaching(e: &mut Engine, value: u8) {
    e.mem.set_u8(0x011d_cfa6, value);
}

// Typed from 0086fbb0
/// `cdecl(value)`: the word at `011dcfb8` (the acoustic space of the cell the player was attached
/// to).
pub fn set_acoustic_space(e: &mut Engine, value: u32) {
    e.mem.set_u32(0x011d_cfb8, value);
}

// Typed from 0086fbc0
/// `thiscall(player, value)`: the player's byte +0x5f9.
pub fn set_player_attaching(e: &mut Engine, this: u32, value: u8) {
    e.mem.set_u8(this.wrapping_add(0x5f9), value);
}

// Typed from 0086fbe0
/// The current grid cell's follow (`thiscall(main)`): unless a menu is up, the grid is held
/// (`011d8907`) or time is frozen, `TES::UpdateCurrentGridCell` (`00452580`) with the player's
/// position and 1; then, while `TES` runs its cell tests ([`tes_running_cell_tests`]) and has no
/// interior cell, the player's world space is refreshed (`00575d70`) (the exe then asks `TES`'s
/// world space and drops the answer).
pub fn update_current_grid_cell(e: &mut Engine, this: u32) {
    // The hitch log's timer (main only; no effect on the game).
    let _timed = engine_core::hitch::Timed::main(engine_core::hitch::Count::GridUpdateNs);
    if flag(e, IN_MENU) || flag(e, GRID_HELD) || flag(e, this.wrapping_add(MAIN_FREEZE_TIME)) {
        return;
    }
    let position = e.mem.u32(PLAYER).wrapping_add(REFERENCE_POSITION);
    let tes = e.mem.u32(TES_OBJECT);
    e.call(TES_UPDATE_CURRENT_GRID_CELL, &args![tes, position, 1u32]);
    let tes = e.mem.u32(TES_OBJECT);
    if !typed_call!(FAMILY, 0x0045_1530, tes_running_cell_tests(e, tes)) {
        return;
    }
    let tes = e.mem.u32(TES_OBJECT);
    if e.mem.u32(tes.wrapping_add(TES_INTERIOR_CELL)) != 0 {
        return;
    }
    let player = e.mem.u32(PLAYER);
    e.call(PLAYER_WORLD_SPACE_REFRESH, &args![player]);
}

// Typed from 0086fc60
/// The process lists' and the current cell's frame step (`thiscall(main)`): when time runs and no
/// menu is up (or a dialogue or the fader's first state is), the process lists update with the
/// frame's seconds (`009746c0` with several processors, `00974420` with one); `TES` steps with the
/// scaled seconds (`00453550`, one processor and no menu) or paused (`004537c0`); the particle
/// systems update (`00c50610` on `0045a190`'s holder) with an update record of the scaled seconds
/// ([`update_data_new`] with 1, 0).
pub fn update_process_lists(e: &mut Engine, this: u32) {
    if flag(e, IN_MENU) && !flag(e, IN_DIALOGUE) && !flag(e, FADER_ONE) {
        return;
    }
    if flag(e, this.wrapping_add(MAIN_FREEZE_TIME)) {
        return;
    }
    let seconds = timer_seconds(e);
    let update = if processors(e) > 1 {
        PROCESS_LISTS_UPDATE_THREADED
    } else {
        PROCESS_LISTS_UPDATE
    };
    e.call(update, &args![PROCESS_LISTS, seconds]);
    if processors(e) == 1 && !flag(e, IN_MENU) {
        let scaled = x87_quiet_bits(e.mem.u32(SCALED_SECONDS));
        let tes = e.mem.u32(TES_OBJECT);
        e.call(TES_STEP, &args![tes, scaled]);
    } else {
        let tes = e.mem.u32(TES_OBJECT);
        e.call(TES_STEP_PAUSED, &args![tes]);
    }
    let scaled = f32::from_bits(x87_quiet_bits(e.mem.u32(SCALED_SECONDS)));
    e.with_stack(NODE_UPDATE_DATA_SIZE, |e, data| {
        typed_call!(
            FAMILY,
            0x0043_d410,
            update_data_new(e, data.addr(), scaled, 1, 0)
        );
        // `0045a190` reads no word; the record's address is `00c50610`'s.
        let holder = e.call(PARTICLES_HOLDER, &args![]).u32();
        e.call(PARTICLES_UPDATE, &args![holder, data]);
    });
}

// Typed from 0086fd70
/// The menus' three per-frame updates (`thiscall(main)`, the interface family's).
pub fn menu_updates(e: &mut Engine, _this: u32) {
    typed_call!(
        interface::FAMILY,
        0x0070_27e0,
        interface::interface_cpp::fn_007027e0(e)
    );
    typed_call!(
        interface::FAMILY,
        0x0070_2810,
        interface::interface_cpp::fn_00702810(e)
    );
    typed_call!(
        interface::FAMILY,
        0x0070_2840,
        interface::interface_cpp::fn_00702840(e)
    );
}

// Typed from 0087cf50
/// The scene graph's parallel node update task (`cdecl(array, index)`): the node the array's entry
/// holds, when there is one, updates its transform and bounds (slot 0xc0) with an update record of
/// time 0.0 and no flags.
pub fn node_update_task(e: &mut Engine, array: u32, index: u32) {
    let entry = typed_call!(
        pathing::FAMILY,
        0x006a_7ad0,
        pathing::search::element(e, Ptr::new(array), index)
    );
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
    if node == 0 {
        return;
    }
    e.with_stack(NODE_UPDATE_DATA_SIZE, |e, data| {
        typed_call!(
            FAMILY,
            0x0043_d410,
            update_data_new(e, data.addr(), 0.0, 0, 0)
        );
        scene::walk::transform_and_bounds(e, node, data.addr());
    });
}

// Typed from 0043d410
/// `NiUpdateData::NiUpdateData(time, controllers, parallel)` (`thiscall`, `ret 0xc`): the time
/// (copied through the x87), the two flags and three clear bytes. Answers the record.
pub fn update_data_new(e: &mut Engine, this: u32, time: f32, controllers: u8, parallel: u8) -> u32 {
    e.mem.set_u32(this, x87_quiet_bits(time.to_bits()));
    e.mem.set_u8(this.wrapping_add(4), controllers);
    e.mem.set_u8(this.wrapping_add(5), parallel);
    e.mem.set_u8(this.wrapping_add(6), 0);
    e.mem.set_u8(this.wrapping_add(7), 0);
    e.mem.set_u8(this.wrapping_add(8), 0);
    this
}

// Typed from 00425fd0
/// Whether a cell is interior: bit 0 of its flags (+0x24).
pub fn cell_is_interior(e: &mut Engine, this: u32) -> bool {
    e.mem.u8(this.wrapping_add(CELL_FLAGS)) & 1 != 0
}

/// The exterior data of a cell, or 0 for an interior one.
#[inline]
fn exterior_data(e: &Engine, cell: u32) -> u32 {
    if e.mem.u8(cell.wrapping_add(CELL_FLAGS)) & 1 != 0 {
        0
    } else {
        e.mem.u32(cell.wrapping_add(CELL_DATA))
    }
}

// Typed from 005445d0
/// A cell's exterior data (+0x48), null for an interior cell.
pub fn cell_exterior_data(e: &mut Engine, this: u32) -> u32 {
    exterior_data(e, this)
}

// Typed from 00544c30
/// `TESObjectCELL::GetDataX` (Xbox PDB): the exterior data's grid x (+0), 0 without it.
pub fn cell_grid_x(e: &mut Engine, this: u32) -> i32 {
    match exterior_data(e, this) {
        0 => 0,
        data => e.mem.u32(data) as i32,
    }
}

// Typed from 00544c60
/// `TESObjectCELL::GetDataY` (Xbox PDB): the exterior data's grid y (+4), 0 without it.
pub fn cell_grid_y(e: &mut Engine, this: u32) -> i32 {
    match exterior_data(e, this) {
        0 => 0,
        data => e.mem.u32(data.wrapping_add(4)) as i32,
    }
}

/// Whether the point (x, y as float bits) lies in the exterior cell: each rounded to an integer
/// (`00406d90`, `FISTP` to nearest) and shifted down 12 bits is the cell's grid coordinate.
fn holds(e: &Engine, cell: u32, x: u32, y: u32) -> bool {
    if e.mem.u8(cell.wrapping_add(CELL_FLAGS)) & 1 != 0 {
        return false;
    }
    let cell_x = fistp(f64::from(f32::from_bits(x))) >> 12;
    let cell_y = fistp(f64::from(f32::from_bits(y))) >> 12;
    let data = exterior_data(e, cell);
    let grid = |at: u32| if data == 0 { 0 } else { e.mem.u32(at) as i32 };
    cell_x == grid(data) && cell_y == grid(data.wrapping_add(4))
}

// Typed from 00550200
/// `thiscall(cell, &point)`, `ret 4`: whether the point's x and y lie in this exterior cell (false
/// for an interior one).
pub fn cell_holds_point(e: &mut Engine, this: u32, point: u32) -> bool {
    let x = e.mem.u32(point);
    let y = e.mem.u32(point.wrapping_add(4));
    holds(e, this, x, y)
}

// Typed from 00451530
/// Whether `TES` runs its cell tests (either of its bytes +0x51, +0x52).
pub fn tes_running_cell_tests(e: &mut Engine, this: u32) -> bool {
    e.mem.u8(this.wrapping_add(TES_CELL_TESTS)) != 0
        || e.mem.u8(this.wrapping_add(TES_CELL_TESTS_2)) != 0
}
