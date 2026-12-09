//! The grid and cell-buffer code of the `fallout shared/tes` unit (`004523e0` to `00457910`, the
//! batch
//! cell-024): the per-frame world update, the grid move and its cell loads, the interior and
//! exterior cell buffers, the two cell switches, the debug run over every cell, the texture-image
//! cache and the land queries.
//!
//! **Native.** Each function is the translation's order of work, with the small getters it calls
//! read in place and every call that does work kept at its address. This family runs on both
//! threads (`Threads::Both`), so a float result is rounded the way the exe's x87 store rounds it
//! (the translation's own steps are copied: `x87` helpers where it uses them, `native::to_float`
//! for a `double` stored as a `float`).
//!
//! The "cell borders in steps" row (`NV_GRID_STEPS`) keeps its pending cells here, in this
//! family's own queue: the row is off by default and the host's switch is the translation
//! crate's, so with the row on and this family on the native code brings every cell up at once,
//! as the row off does. The rest of the row's logic is ported as the translation has it.

use super::{CELL_LOAD_3D, CELL_RUN_SCRIPTS, FAMILY};
use crate::culling::layout::NiPoint3;
use crate::{dispatch, native};
use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

engine_core::layout! {
    /// `TES` (Xbox PDB), as far as these functions read it (0xc4 bytes on both builds).
    pub struct TES: 0xc4 {
        0x08 pGridCellA: Ptr,
        0x0c pObjRoot: Ptr,
        0x10 pObjLandRoot: Ptr,
        0x24 iCurrentGridX: i32,
        0x28 iCurrentGridY: i32,
        0x2c iCurrentQueuedX: i32,
        0x30 iCurrentQueuedY: i32,
        0x34 pInteriorCell: Ptr,
        0x38 pInteriorBuffer: Ptr,
        0x3c pExteriorBuffer: Ptr,
        0x48 iSaveGridX: i32,
        0x4c iSaveGridY: i32,
        0x51 bRunningCellTests: bool,
        0x54 pfnTACCallbackFunc: Ptr,
        0x58 pTACCallbackData: Ptr,
        0x5c pTACRegionFilter: Ptr,
        0x68 pSky: Ptr,
        0x7d bUpdateGridString: bool,
        0x80 fCell_delta_x: f32,
        0x84 fCell_delta_y: f32,
        0x88 pWorldSpace: Ptr,
        0xb5 bAllowUnusedPurge: u8,
    }
}

// The INI settings and their value getters.
const SETTING_VALUE_ADDRESS_INT: u32 = 0x0043_d4d0;
const SETTING_VALUE_ADDRESS_FLOAT: u32 = 0x0040_3e20;
const SETTING_VALUE_ADDRESS_BYTE: u32 = 0x0040_8d60;
const SETTING_GRIDS_TO_LOAD: u32 = 0x011c_63cc;
const SETTING_BACKGROUND_CELL_LOADS: u32 = 0x011c_9670;
const SETTING_PREEMPTIVELY_UNLOAD_CELLS: u32 = 0x011c_3d40;
const SETTING_ANIMATION_MULT: u32 = 0x011c_5724;
const SETTING_HAVOK_DEBUG: u32 = 0x0126_7b28;
const SETTING_NUM_HW_THREADS: u32 = 0x011c_3ea4;
const SETTING_EXTERIOR_CELL_BUFFER: u32 = 0x011c_3c90;
const SETTING_INTERIOR_CELL_BUFFER: u32 = 0x011c_3e38;
const SETTING_FADE_TO_BLACK_FADE_SECONDS: u32 = 0x011c_3e7c;

/// Reads an INI setting's value as an unsigned integer.
fn setting_uint(e: &mut Engine, setting: u32) -> u32 {
    let value = e.call(SETTING_VALUE_ADDRESS_INT, &args![setting]).u32();
    e.mem.u32(value)
}

/// Reads an INI setting's value as a float.
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = e.call(SETTING_VALUE_ADDRESS_FLOAT, &args![setting]).u32();
    e.mem.f32(value)
}

/// Reads an INI setting's value as a byte.
fn setting_byte(e: &mut Engine, setting: u32) -> u8 {
    let value = e.call(SETTING_VALUE_ADDRESS_BYTE, &args![setting]).u32();
    e.mem.u8(value)
}

/// `uGridsToLoad`, one call per use as the code reads it.
fn grids_to_load(e: &mut Engine) -> u32 {
    setting_uint(e, SETTING_GRIDS_TO_LOAD)
}

/// The `ExteriorCellLoader` singleton.
fn exterior_cell_loader(e: &mut Engine) -> u32 {
    e.global(EXTERIOR_CELL_LOADER)
}

/// The `TESDataHandler` singleton.
fn data_handler(e: &mut Engine) -> u32 {
    e.global(DATA_HANDLER)
}

/// The `TES` singleton.
fn tes_singleton(e: &mut Engine) -> u32 {
    e.global(TES_SINGLETON)
}

// The globals and singletons these functions read.
const EXTERIOR_CELL_LOADER: u32 = 0x011c_9618;
const MAIN_OBJECT: u32 = 0x011d_ea0c;
const MOVIE_PLAYER: u32 = 0x0126_fac4;
const COLLISION_LISTENER: u32 = 0x011c_c224;
const FRAME_TIME_OBJECT: u32 = 0x011f_6394;
const CLEANUP_LOCK: u32 = 0x011f_4480;
const PURGE_ALLOWED: u32 = 0x011c_70e9;
const LARGE_CELL_STEP_FLAG: u32 = 0x0119_b8c8;
const GRID_BUSY_FLAG: u32 = 0x011a_f70c;
const CELL_SWITCH_FLAG: u32 = 0x011f_9427;
const GRID_REBUILT_FLAG: u32 = 0x0118_9625;
const GRID_FLAG_MOVED: u32 = 0x011c_3c0c;
const GRID_FLAG_MOVED_COPY: u32 = 0x011f_94aa;
const GRID_FLAG_TERRAIN: u32 = 0x011f_94ab;
const GRID_WIND_VALUE: u32 = 0x011f_94ac;
const GRID_WIND_PAIR: u32 = 0x011f_940c;
const GRID_CENTRE: u32 = 0x011f_962c;
const GRID_PREVIOUS_CENTRE: u32 = 0x011f_9634;
const GRID_CENTRE_REFERENCE: u32 = 0x011f_4980;
const TIME_ACCUMULATOR: u32 = 0x011c_3c08;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_CELL_SIZE: u32 = 0x0101_7a10;
const FLOAT_CELL_EXTENT: u32 = 0x0101_7a3c;
const FLOAT_CELL_EXTENT_SMALL_GRID: u32 = 0x0101_7a38;
const JIP_SMALL_GRID_TEST: u32 = 0x0045_2737;
const LOADING_AREA_QUEUED_CELLS: u32 = 0x0101_7a18;
const LOADING_AREA_UNLOADED_CELLS: u32 = 0x0101_79e8;
const SCRIPT_CONTEXT: u32 = 0x011d_df38;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const TES_SINGLETON: u32 = 0x011d_ea10;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const FADER_MANAGER: u32 = 0x011d_8804;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const IO_MANAGER: u32 = 0x0120_2d98;
const CALENDAR: u32 = 0x011d_e7b8;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const GET_TERRAIN_MANAGER: u32 = 0x0058_6170;
const GET_INTERIOR_CELL: u32 = 0x005f_36f0;
const GET_WORLD_SPACE: u32 = 0x004f_d3e0;
const GRID_CELL_ARRAY_GET: u32 = 0x004b_a490;
const FTOL: u32 = 0x00ec_62c0;
const FLOAT_TO_INT_ROUNDED: u32 = 0x0040_6d90;
const UPDATE_OBJECT_CTOR: u32 = 0x0043_d410;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const OPERATOR_NEW: u32 = 0x0040_1000;
const SCOPE_GUARD_CTOR: u32 = 0x0040_4eb0;
const SCOPE_GUARD_DTOR: u32 = 0x0040_4ee0;
const SCOPE_GUARD_SIZE: u32 = 4;
const TES_CPP_PATH: u32 = 0x0101_7874;
const SCENE_POINT: u32 = 0x011a_9478;

// Callees of the grid code, by address.
const ABS: u32 = 0x00ec_7d40;
const WORLD_SPACE_GET_CELL_FROM_CELL_COORD: u32 = 0x0058_75a0;
const DATA_HANDLER_GET_CELL: u32 = 0x0046_1c20;
const DATA_HANDLER_UNLOAD_CELL: u32 = 0x0046_2290;
const EXTERIOR_CELL_LOADER_QUEUE_CELL_LOAD: u32 = 0x0052_83c0;
const GET_LAST_LOADED_EXTERIORS: u32 = 0x0045_bb80;
const SET_WORLD_SPACE: u32 = 0x0045_8200;
const SET_LOADING_AREA_TEXT: u32 = 0x0045_81e0;
const NODE_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const CELL_ATTACH_LIGHTS: u32 = 0x0054_ba80;
const CELL_DETACH: u32 = 0x0055_2bd0;
const TERRAIN_MANAGER_UPDATE: u32 = 0x006f_ca90;
const LIST_ADD_HEAD: u32 = 0x005a_e3d0;
const NI_POINTER_CTOR: u32 = 0x0063_3c90;
const NI_POINTER_DTOR: u32 = 0x0045_cec0;
const TES_CREATE_TEXTURE_IMAGE: u32 = 0x0045_68c0;
const TES_WATER_SYSTEM_GETTER: u32 = 0x0070_ec90;
const WATER_SYSTEM_SET_TEXTURE: u32 = 0x0052_d3b0;
const CELL_LOAD_ALL_TEMP_DATA: u32 = 0x0055_0340;
const MODEL_LOADER_CELL_NEEDS_MODELS: u32 = 0x0044_7950;
const CELL_ATTACH_TO_WORLD: u32 = 0x0055_2970;
const HAVOK_WORLD_ADD_COUNT_18: u32 = 0x00c6_6300;
const HAVOK_WORLD_ADD_COUNT_1C: u32 = 0x00c6_6310;
const HAVOK_WORLD_DROP_COUNT_18: u32 = 0x00c6_b540;
const HAVOK_WORLD_DROP_COUNT_1C: u32 = 0x00c6_8f00;
const HAVOK_WORLD_SET_VISUAL_DEBUGGER: u32 = 0x00c6_a640;
const HAVOK_WORLD_GET_0X50: u32 = 0x0068_a830;
const FADER_CREATE_FADER: u32 = 0x0070_0960;
const PLAYER_SLOT_POSITION: u32 = 0x1f4;
const PLAYER_SLOT_FADE_OBJECT: u32 = 0x1d0;

/// The exterior Havok world (`00451010`): the first word of the `NiPointer<bhkWorldM>` at
/// [`EXTERIOR_WORLD`].
fn havok_world(e: &mut Engine) -> u32 {
    e.call(0x0045_1010, &args![]).u32()
}

/// `abs` (the CRT's), as `00452580` and `00454450` ask it.
fn grid_moved_far(e: &mut Engine, delta_x: i32, delta_y: i32) -> bool {
    e.call(ABS, &args![delta_x]).i32() > 1 || e.call(ABS, &args![delta_y]).i32() > 1
}

/// `(grid + 0.5) * 4096.0` rounded to a `float`: the world coordinate of the centre of grid column
/// or row `grid`.
fn grid_cell_centre(e: &mut Engine, grid: i32) -> f32 {
    let half: f64 = e.global(DOUBLE_HALF);
    let size: f64 = e.global(DOUBLE_CELL_SIZE);
    native::to_float((grid as f64 + half) * size)
}

/// Stores the world position of the centre of the current grid cell in [`GRID_CENTRE`] (what
/// `00452dc0` does, its two quiet stores).
fn store_grid_centre(e: &mut Engine, this: Ptr<TES>) {
    let grid_y = e.get(this, TES::iCurrentGridY);
    let centre_y = grid_cell_centre(e, grid_y);
    let grid_x = e.get(this, TES::iCurrentGridX);
    let centre_x = grid_cell_centre(e, grid_x);
    let words = e.with_stack(8, |e, out| {
        e.mem.set_f32(out.addr(), x87_quiet(centre_x));
        e.mem.set_f32(out.addr() + 4, x87_quiet(centre_y));
        [e.mem.u32(out.addr()), e.mem.u32(out.addr() + 4)]
    });
    e.set_global(GRID_CENTRE, words[0]);
    e.set_global(GRID_CENTRE + 4, words[1]);
}

/// `previous centre = centre` (two words).
fn copy_grid_centre_to_previous(e: &mut Engine) {
    let first: u32 = e.global(GRID_CENTRE);
    e.set_global(GRID_PREVIOUS_CENTRE, first);
    let second: u32 = e.global(GRID_CENTRE + 4);
    e.set_global(GRID_PREVIOUS_CENTRE + 4, second);
}

// Typed from 004523e0
/// For a `TESObjectREFR`: false without loaded data (`pLoadedData`, +0x64), else whether the loaded
/// data has any of the bits `mask`.
pub fn fn_004523e0(e: &mut Engine, refr: Ptr, mask: u32) -> bool {
    let loaded_data = e.mem.u32(refr.addr() + 0x64);
    if loaded_data == 0 {
        false
    } else {
        typed_call!(
            FAMILY,
            0x0045_2420,
            fn_00452420(e, Ptr::new(loaded_data), mask)
        )
    }
}

// Typed from 00452420
/// Whether the `LOADED_REF_DATA` flags word (+0x10) has any of the bits `mask`.
pub fn fn_00452420(e: &mut Engine, loaded_data: Ptr, mask: u32) -> bool {
    e.mem.u32(loaded_data.addr() + 0x10) & mask != 0
}

// Typed from 00452440
/// Whether bit `0x40000000` of the flags word of `form` is set (`00452460` with that mask).
pub fn fn_00452440(e: &mut Engine, form: Ptr) -> bool {
    typed_call!(FAMILY, 0x0045_2460, fn_00452460(e, form, 0x4000_0000))
}

// Typed from 00452460
/// Whether any bit of `mask` is set in the flags word `00624700` finds in `form`.
pub fn fn_00452460(e: &mut Engine, form: Ptr, mask: u32) -> bool {
    let flags = e.call(0x0062_4700, &args![form]).u32();
    e.mem.u32(flags) & mask != 0
}

// Typed from 00452480
/// Returns the byte at `0119b8c8`.
pub fn fn_00452480(e: &mut Engine) -> u8 {
    e.global(LARGE_CELL_STEP_FLAG)
}

// Typed from 00452490
/// `TES::CleanUpUnusedTextures` (Xbox PDB): when purging is allowed, takes the counted lock,
/// flushes, purges the unused textures when `bAllowUnusedPurge` or `force` is set, flushes again
/// and releases the lock.
pub fn tes_clean_up_unused_textures(e: &mut Engine, this: Ptr<TES>, force: u8) {
    if typed_call!(FAMILY, 0x0045_2540, fn_00452540(e, this)) == 0 {
        return;
    }
    typed_call!(FAMILY, 0x0045_2510, fn_00452510(e));
    e.call(0x0066_4cd0, &args![1u32]);
    if typed_call!(FAMILY, 0x0045_24f0, fn_004524f0(e, this)) != 0 || force != 0 {
        e.call(0x00a6_1cd0, &args![]);
    }
    e.call(0x0066_4cd0, &args![1u32]);
    typed_call!(FAMILY, 0x0045_2530, fn_00452530(e));
}

// Typed from 004524f0
/// `TES::bAllowUnusedPurge` (Xbox PDB `+0xB5`): the byte as stored, not normalised to 0/1.
pub fn fn_004524f0(e: &mut Engine, this: Ptr<TES>) -> u8 {
    e.get(this, TES::bAllowUnusedPurge)
}

// Typed from 00452510
/// Calls `0040fbf0(0)` on the object at `011f4480` (takes the counted lock).
pub fn fn_00452510(e: &mut Engine) {
    e.call(0x0040_fbf0, &args![CLEANUP_LOCK, 0u32]);
}

// Typed from 00452530
/// Calls `0040fba0` on the object at `011f4480` (releases the counted lock).
pub fn fn_00452530(e: &mut Engine) {
    e.call(0x0040_fba0, &args![CLEANUP_LOCK]);
}

// Typed from 00452540
/// Whether textures may be purged: true unless the byte at `011c70e9` is set and `005d4a40` says
/// no.
pub fn fn_00452540(e: &mut Engine, _this: Ptr<TES>) -> u8 {
    if e.global::<u8>(PURGE_ALLOWED) != 0 && !e.call(0x005d_4a40, &args![]).bool() {
        return 0;
    }
    1
}

/// How many pending cells the "cell borders in steps" row brings up per grid update.
const GRID_STEPS_PER_FRAME: usize = 2;

/// One pending cell, by the place the loop found it, never by its pointer.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GridStepsCell {
    tes: u32,
    world_space: u32,
    x: i32,
    y: i32,
    /// The `0054bcf0` flag the loop would pass (1: the loading menu is not up).
    flag: u8,
}

struct GridStepsRun {
    id: usize,
    pending: std::collections::VecDeque<GridStepsCell>,
}

static GRID_STEPS_RUNS: std::sync::Mutex<Vec<GridStepsRun>> = std::sync::Mutex::new(Vec::new());
static GRID_STEPS_ON: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn with_grid_steps<R>(e: &Engine, f: impl FnOnce(&mut GridStepsRun) -> R) -> Option<R> {
    if GRID_STEPS_ON.load(std::sync::atomic::Ordering::Relaxed) == 0 {
        return None;
    }
    let id = e.kernel.id();
    let mut runs = GRID_STEPS_RUNS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    runs.iter_mut().find(|r| r.id == id).map(f)
}

/// Whether the row is on for `e`'s run.
fn grid_steps_on(e: &Engine) -> bool {
    with_grid_steps(e, |_| ()).is_some()
}

/// How many cells `e`'s run has pending.
fn grid_steps_pending(e: &Engine) -> usize {
    with_grid_steps(e, |r| r.pending.len()).unwrap_or(0)
}

/// Brings up every pending cell now.
pub(crate) fn grid_steps_finish(e: &mut Engine) {
    grid_steps_bring_up(e, usize::MAX);
}

/// Brings up at most `limit` pending cells, oldest first, with the Havok world's `+0x18` count
/// raised around them and dropped with flag 1.
fn grid_steps_bring_up(e: &mut Engine, limit: usize) {
    if grid_steps_pending(e) == 0 {
        return;
    }
    let world = havok_world(e);
    if world != 0 {
        e.call(HAVOK_WORLD_ADD_COUNT_18, &args![world]);
    }
    let mut done = 0;
    while done < limit {
        let Some(pending) = with_grid_steps(e, |r| r.pending.pop_front()).flatten() else {
            break;
        };
        if let Some(cell) = grid_steps_cell(e, pending) {
            grid_bring_up_cell(e, Ptr::new(pending.tes), cell, pending.flag);
        }
        done += 1;
    }
    let world = havok_world(e);
    if world != 0 {
        e.call(HAVOK_WORLD_DROP_COUNT_18, &args![world, 1u32]);
    }
}

/// The cell a pending entry names when the loop would still bring it up now.
fn grid_steps_cell(e: &mut Engine, pending: GridStepsCell) -> Option<u32> {
    let this = Ptr::<TES>::new(pending.tes);
    if e.call(GET_INTERIOR_CELL, &args![this]).u32() != 0 {
        return None;
    }
    if e.call(GET_WORLD_SPACE, &args![this]).u32() != pending.world_space {
        return None;
    }
    let size = grids_to_load(e) as i32;
    let half = (grids_to_load(e) >> 1) as i32;
    let origin_x = e.get(this, TES::iCurrentGridX).wrapping_sub(half);
    let origin_y = e.get(this, TES::iCurrentGridY).wrapping_sub(half);
    let inside = |at: i32, origin: i32| (0..size).contains(&at.wrapping_sub(origin));
    if !inside(pending.x, origin_x) || !inside(pending.y, origin_y) {
        return None;
    }
    let data_handler = data_handler(e);
    if data_handler == 0 {
        return None;
    }
    let cell = e
        .call(
            DATA_HANDLER_GET_CELL,
            &args![
                data_handler,
                pending.x,
                pending.y,
                pending.world_space,
                0u32
            ],
        )
        .u32();
    (cell != 0 && e.call(0x0045_0fd0, &args![cell]).u8() == 5).then_some(cell)
}

/// `TES::GridArrayLoad`'s second loop for one cell in load state 5.
fn grid_bring_up_cell(e: &mut Engine, this: Ptr<TES>, cell: u32, flag: u8) {
    typed_call!(
        FAMILY,
        0x0054_bcf0,
        super::references_after_load(e, cell, flag)
    );
    typed_call!(
        FAMILY,
        0x0045_4b90,
        tes_add_to_buffer(e, this, Ptr::new(cell))
    );
    let node = e.call(CELL_LOAD_3D, &args![cell]).u32();
    e.call(NODE_UPDATE_PROPERTIES, &args![node]);
    if typed_call!(
        dispatch::FAMILY,
        0x0045_3470,
        dispatch::scene::esize_of_children(e, Ptr::new(node))
    ) == 0
    {
        e.with_stack(12, |e, update| {
            e.call(UPDATE_OBJECT_CTOR, &args![update, 0.0f32, 0u8, 0u8]);
            e.call(NODE_UPDATE, &args![node, update]);
        });
    }
}

// Typed from 00452580
/// `TES::UpdateCurrentGridCell` (Xbox PDB): follows the player (or camera) position `pos` (two
/// floats) across the exterior grid.
pub fn tes_update_current_grid_cell(e: &mut Engine, this: Ptr<TES>, pos: Ptr, flag: u8) -> bool {
    grid_steps_bring_up(e, GRID_STEPS_PER_FRAME);
    let base = this.addr();
    let list = e.call(GET_LAST_LOADED_EXTERIORS, &args![this]).u32();
    e.call(0x0047_0470, &args![list]);
    e.call(0x0045_c840, &args![this]);
    if e.global::<u8>(GRID_FLAG_MOVED) != 0
        && e.global::<u8>(GRID_FLAG_MOVED_COPY) == 0
        && e.call(GET_INTERIOR_CELL, &args![this]).u32() == 0
    {
        e.set_global(GRID_FLAG_MOVED, 0u8);
        e.call(0x0045_c780, &args![this]);
    }
    let script_context: u32 = e.global(SCRIPT_CONTEXT);
    if e.call(0x0042_ce10, &args![script_context]).bool() {
        let bound = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0xc0));
        e.call(0x0062_8da0, &args![bound]);
    }
    let grid_cells = e.get(this, TES::pGridCellA);
    let cell = e.call(0x0045_7070, &args![this]).u32();
    let bound = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0xc0));
    e.call(0x0062_71b0, &args![bound, cell, grid_cells]);
    if e.global::<u32>(DATA_HANDLER) == 0 {
        return false;
    }
    if e.get(this, TES::iCurrentGridX) == 0x7fff_ffff
        || e.get(this, TES::iCurrentGridY) == 0x7fff_ffff
    {
        if !pos.is_null() {
            let x_value = e.mem.f32(pos.addr());
            let cell_x = e.call(FLOAT_TO_INT_ROUNDED, &args![x_value]).i32() >> 12;
            e.set(this, TES::iCurrentGridX, cell_x);
            let y_value = e.mem.f32(pos.addr() + 4);
            let cell_y = e.call(FLOAT_TO_INT_ROUNDED, &args![y_value]).i32() >> 12;
            e.set(this, TES::iCurrentGridY, cell_y);
            let grid_x = e.get(this, TES::iCurrentGridX);
            e.set(this, TES::iCurrentQueuedX, grid_x);
            let grid_y = e.get(this, TES::iCurrentGridY);
            e.set(this, TES::iCurrentQueuedY, grid_y);
        }
        let world_space = e.get(this, TES::pWorldSpace);
        e.call(0x0045_7d70, &args![this, 1u32, world_space, 0u32]);
        e.call(0x0045_15a0, &args![this, pos, 0u32]);
        return true;
    }
    let x_value = e.mem.f32(pos.addr());
    let position_x = e.call(FLOAT_TO_INT_ROUNDED, &args![x_value]).i32();
    let y_value = e.mem.f32(pos.addr() + 4);
    let position_y = e.call(FLOAT_TO_INT_ROUNDED, &args![y_value]).i32();
    let grid_x = e.get(this, TES::iCurrentGridX);
    let offset_x = position_x.wrapping_sub(grid_x.wrapping_shl(12).wrapping_add(0x800));
    let grid_y = e.get(this, TES::iCurrentGridY);
    let offset_y = position_y.wrapping_sub(grid_y.wrapping_shl(12).wrapping_add(0x800));
    let mut extent: f32 = e.global(FLOAT_CELL_EXTENT);
    let grids = setting_uint(e, SETTING_GRIDS_TO_LOAD);
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(JIP_SMALL_GRID_TEST, &[grids])
    } else {
        None
    };
    if jip.map_or(grids == 3, |small| small != 0) {
        extent = e.global(FLOAT_CELL_EXTENT_SMALL_GRID);
    }
    let distance_x = e.call(ABS, &args![offset_x]).i32();
    e.set(
        this,
        TES::fCell_delta_x,
        native::to_float(extent as f64 - distance_x as f64),
    );
    let distance_y = e.call(ABS, &args![offset_y]).i32();
    e.set(
        this,
        TES::fCell_delta_y,
        native::to_float(extent as f64 - distance_y as f64),
    );
    let script_running = e.call(0x0042_ce10, &args![script_context]).bool();
    let zero: f64 = e.global(DOUBLE_ZERO);
    if e.get(this, TES::fCell_delta_x) as f64 > zero
        && e.get(this, TES::fCell_delta_y) as f64 > zero
        && !script_running
    {
        if setting_byte(e, SETTING_BACKGROUND_CELL_LOADS) != 0
            && e.call(GET_INTERIOR_CELL, &args![this]).u32() == 0
        {
            let queued_x = position_x >> 12;
            let queued_y = position_y >> 12;
            if e.get(this, TES::iCurrentQueuedX) != queued_x
                || e.get(this, TES::iCurrentQueuedY) != queued_y
            {
                if setting_byte(e, SETTING_PREEMPTIVELY_UNLOAD_CELLS) != 0
                    && e.call(0x0045_4d50, &args![this, 1u32]).u32() != 0
                {
                    typed_call!(
                        FAMILY,
                        0x0045_2490,
                        tes_clean_up_unused_textures(e, this, 0)
                    );
                }
                let half = setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1;
                let reach = half as i32;
                let mut column = e.get(this, TES::iCurrentQueuedX);
                let moved_x = queued_x.wrapping_sub(e.get(this, TES::iCurrentQueuedX));
                if moved_x != 0 {
                    column = ((half.wrapping_add(1)) as i32)
                        .wrapping_mul(moved_x)
                        .wrapping_add(column);
                    let mut offset = reach.wrapping_neg();
                    while offset <= reach {
                        let row = offset.wrapping_add(e.get(this, TES::iCurrentQueuedY));
                        let world_space = e.call(GET_WORLD_SPACE, &args![this]).u32();
                        let loader = exterior_cell_loader(e);
                        e.call(
                            EXTERIOR_CELL_LOADER_QUEUE_CELL_LOAD,
                            &args![loader, world_space, column, row],
                        );
                        offset += 1;
                    }
                }
                let mut row = e.get(this, TES::iCurrentQueuedY);
                let moved_y = queued_y.wrapping_sub(e.get(this, TES::iCurrentQueuedY));
                if moved_y != 0 {
                    row = ((half.wrapping_add(1)) as i32)
                        .wrapping_mul(moved_y)
                        .wrapping_add(row);
                    let mut offset = reach.wrapping_neg();
                    while offset <= reach {
                        let column_here = offset.wrapping_add(e.get(this, TES::iCurrentQueuedX));
                        let world_space = e.call(GET_WORLD_SPACE, &args![this]).u32();
                        let loader = exterior_cell_loader(e);
                        e.call(
                            EXTERIOR_CELL_LOADER_QUEUE_CELL_LOAD,
                            &args![loader, world_space, column_here, row],
                        );
                        offset += 1;
                    }
                }
                if moved_x != 0 && moved_y != 0 {
                    let world_space = e.call(GET_WORLD_SPACE, &args![this]).u32();
                    let loader = exterior_cell_loader(e);
                    e.call(
                        EXTERIOR_CELL_LOADER_QUEUE_CELL_LOAD,
                        &args![loader, world_space, column, row],
                    );
                }
            }
            e.set(this, TES::iCurrentQueuedX, queued_x);
            e.set(this, TES::iCurrentQueuedY, queued_y);
        }
        return false;
    }

    // The position left the cell: move the grid.
    grid_steps_finish(e);
    typed_call!(FAMILY, 0x0045_2e40, fn_00452e40(e, 0));
    let mut loading_menu = e.call(0x0070_5e80, &args![]).u8();
    let loader = exterior_cell_loader(e);
    if loading_menu == 0
        && e.call(0x0052_85a0, &args![loader]).u32() != 0
        && !e.call(0x0042_ce10, &args![script_context]).bool()
    {
        e.call(
            SET_LOADING_AREA_TEXT,
            &args![this, LOADING_AREA_QUEUED_CELLS],
        );
        loading_menu = 1;
    }
    let mut new_x = position_x >> 12;
    let mut new_y = position_y >> 12;
    if e.call(0x0042_ce10, &args![script_context]).bool()
        && typed_call!(
            FAMILY,
            0x0045_2e90,
            fn_00452e90(e, Ptr::new(script_context))
        )
    {
        new_x = e.get(this, TES::iCurrentGridX);
        new_y = e.get(this, TES::iCurrentGridY);
    }
    let moved_x = new_x.wrapping_sub(e.get(this, TES::iCurrentGridX));
    let moved_y = new_y.wrapping_sub(e.get(this, TES::iCurrentGridY));
    e.set(this, TES::iCurrentGridX, new_x);
    e.set(this, TES::iCurrentGridY, new_y);
    let grid_x = e.get(this, TES::iCurrentGridX);
    e.set(this, TES::iCurrentQueuedX, grid_x);
    let grid_y = e.get(this, TES::iCurrentGridY);
    e.set(this, TES::iCurrentQueuedY, grid_y);
    copy_grid_centre_to_previous(e);
    store_grid_centre(e, this);
    if typed_call!(
        FAMILY,
        0x0045_2df0,
        fn_00452df0(
            e,
            Ptr::new(GRID_PREVIOUS_CENTRE),
            Ptr::new(GRID_CENTRE_REFERENCE)
        )
    ) || grid_moved_far(e, moved_x, moved_y)
    {
        copy_grid_centre_to_previous(e);
    }
    let wind = typed_call!(FAMILY, 0x0045_2e70, fn_00452e70(e, 0));
    e.set_global(GRID_WIND_VALUE, wind);
    e.set_global(GRID_FLAG_MOVED, 1u8);
    let moved: u8 = e.global(GRID_FLAG_MOVED);
    e.set_global(GRID_FLAG_MOVED_COPY, moved);
    e.call(0x0045_c840, &args![this]);
    e.call(0x0045_c780, &args![this]);
    use engine_core::hitch::{Count as Hitch, Timed};
    {
        let _timed = Timed::main(Hitch::GridCancelNs);
        let loader = exterior_cell_loader(e);
        e.call(0x0052_8110, &args![loader]);
        let loader = exterior_cell_loader(e);
        if e.call(0x0052_81f0, &args![loader]).u32() != 0 {
            let loader = exterior_cell_loader(e);
            e.call(0x0052_82d0, &args![loader]);
        }
    }
    if e.call(GET_INTERIOR_CELL, &args![this]).u32() == 0 || script_running {
        if setting_byte(e, SETTING_PREEMPTIVELY_UNLOAD_CELLS) != 0
            && e.call(0x0045_4d50, &args![this, 1u32]).u32() != 0
        {
            let _timed = Timed::main(Hitch::GridTexturesNs);
            typed_call!(
                FAMILY,
                0x0045_2490,
                tes_clean_up_unused_textures(e, this, 0)
            );
        }
        if e.call(GET_WORLD_SPACE, &args![this]).u32() == 0 {
            let data_handler: u32 = e.global(DATA_HANDLER);
            let holder = e.call(0x0046_0140, &args![data_handler]).u32();
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, holder));
            let world_space = e.mem.u32(slot);
            e.call(SET_WORLD_SPACE, &args![this, world_space]);
        }
        let far = grid_moved_far(e, moved_x, moved_y);
        let world = havok_world(e);
        if world != 0 {
            if far || flag == 0 {
                let world = havok_world(e);
                e.call(HAVOK_WORLD_DROP_COUNT_18, &args![world, 0u32]);
                let world = havok_world(e);
                e.call(HAVOK_WORLD_DROP_COUNT_1C, &args![world, 0u32]);
            }
            let world = havok_world(e);
            e.call(HAVOK_WORLD_ADD_COUNT_1C, &args![world]);
        }
        let grid_cells = e.get(this, TES::pGridCellA);
        {
            let _timed = Timed::main(Hitch::GridShiftNs);
            e.vcall(grid_cells.addr(), 0x10, &args![new_x, new_y]);
        }
        let havok = Timed::main(Hitch::GridHavokNs);
        let world = havok_world(e);
        if world != 0 {
            let loader = exterior_cell_loader(e);
            if loading_menu == 0 && (!far || e.call(0x0052_85a0, &args![loader]).u32() == 0) {
                let world = havok_world(e);
                e.call(HAVOK_WORLD_GET_0X50, &args![world]);
            }
            if far {
                let world = havok_world(e);
                e.call(HAVOK_WORLD_DROP_COUNT_1C, &args![world, 0u32]);
            } else {
                let world = havok_world(e);
                e.call(HAVOK_WORLD_DROP_COUNT_1C, &args![world, flag]);
            }
        }
        drop(havok);
        if loading_menu == 0
            && !typed_call!(FAMILY, 0x0045_2ed0, tes_all_cells_in_grid_loaded(e, this))
            && !e.call(0x0042_ce10, &args![script_context]).bool()
        {
            e.call(
                SET_LOADING_AREA_TEXT,
                &args![this, LOADING_AREA_UNLOADED_CELLS],
            );
        }
        if grid_moved_far(e, moved_x, moved_y) {
            e.call(0x0045_7be0, &args![this, 0u32]);
        }
        let world = havok_world(e);
        if world != 0 {
            let world = havok_world(e);
            e.call(HAVOK_WORLD_ADD_COUNT_18, &args![world]);
        }
        {
            let _timed = Timed::main(Hitch::GridLoadNs);
            typed_call!(FAMILY, 0x0045_2ff0, tes_grid_array_load(e, this));
        }
        typed_call!(FAMILY, 0x0045_2e50, fn_00452e50(e, this));
        let _havok = Timed::main(Hitch::GridHavokNs);
        let world = havok_world(e);
        if world != 0 {
            if far {
                let world = havok_world(e);
                e.call(HAVOK_WORLD_DROP_COUNT_18, &args![world, 0u32]);
            } else {
                let world = havok_world(e);
                e.call(HAVOK_WORLD_DROP_COUNT_18, &args![world, flag]);
            }
        }
    }
    {
        let _timed = Timed::main(Hitch::GridTexturesNs);
        typed_call!(
            FAMILY,
            0x0045_2490,
            tes_clean_up_unused_textures(e, this, 0)
        );
    }
    e.call(0x0062_f460, &args![]);
    let terrain_timed = Timed::main(Hitch::GridTerrainNs);
    if e.call(GET_INTERIOR_CELL, &args![this]).u32() == 0 {
        let player: u32 = e.global(PLAYER_CHARACTER);
        let player_position = e.vcall(player, PLAYER_SLOT_POSITION, &args![]).u32();
        let world_space = e.get(this, TES::pWorldSpace);
        let terrain = e.call(GET_TERRAIN_MANAGER, &args![world_space]).u32();
        e.call(
            TERRAIN_MANAGER_UPDATE,
            &args![terrain, player_position, 0xfu32],
        );
    }
    drop(terrain_timed);
    typed_call!(FAMILY, 0x0045_2e40, fn_00452e40(e, 1));
    true
}

// Typed from 00452df0
/// Whether the two floats at `this` equal those at `other` (a NaN never equals).
pub fn fn_00452df0(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.mem.f32(this.addr()) == e.mem.f32(other.addr())
        && e.mem.f32(this.addr() + 4) == e.mem.f32(other.addr() + 4)
}

// Typed from 00452e40
/// Stores a byte in `011af70c`.
pub fn fn_00452e40(e: &mut Engine, value: u8) {
    e.set_global(GRID_BUSY_FLAG, value);
}

// Typed from 00452e50
/// Sets `TES::bUpdateGridString` (Xbox PDB `+0x7D`).
pub fn fn_00452e50(e: &mut Engine, this: Ptr<TES>) {
    e.set(this, TES::bUpdateGridString, true);
}

// Typed from 00452e70
/// The float at `011f940c + 4 * (selector != 0)`, returned in `ST0`.
pub fn fn_00452e70(e: &mut Engine, selector: u8) -> f32 {
    let index = (selector != 0) as u32;
    e.global(GRID_WIND_PAIR + 4 * index)
}

// Typed from 00452e90
/// Bit `0x20` of the flags word at `+0x244` of `this`.
pub fn fn_00452e90(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 0x244) & 0x20 != 0
}

// Typed from 00452eb0
/// `TES::CancelExteriorCellLoads` (Xbox PDB): `ExteriorCellLoader::CancelAllCellLoads`
/// (`00528540`) on the loader.
pub fn tes_cancel_exterior_cell_loads(e: &mut Engine, _this: Ptr<TES>) {
    let loader = exterior_cell_loader(e);
    e.call(0x0052_8540, &args![loader]);
}

// Typed from 00452ed0
/// `TES::AllCellsInGridLoaded` (Xbox PDB): false without a world space; otherwise whether every
/// non-empty slot of the `uGridsToLoad` square holds a loaded cell.
pub fn tes_all_cells_in_grid_loaded(e: &mut Engine, this: Ptr<TES>) -> bool {
    let tes = tes_singleton(e);
    if e.call(GET_WORLD_SPACE, &args![tes]).u32() == 0 {
        return false;
    }
    let half = setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1;
    let origin_x = e.get(this, TES::iCurrentGridX).wrapping_sub(half as i32);
    let half = setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1;
    let origin_y = e.get(this, TES::iCurrentGridY).wrapping_sub(half as i32);
    let mut x = 0u32;
    while x < grids_to_load(e) {
        let mut y = 0u32;
        while y < grids_to_load(e) {
            let grid_cells = e.get(this, TES::pGridCellA);
            let slot = e.call(GRID_CELL_ARRAY_GET, &args![grid_cells, x, y]).u32();
            if slot != 0 {
                let mut cell = e.mem.u32(slot);
                if cell == 0 {
                    let tes = tes_singleton(e);
                    let world_space = e.call(GET_WORLD_SPACE, &args![tes]).u32();
                    cell = e
                        .call(
                            WORLD_SPACE_GET_CELL_FROM_CELL_COORD,
                            &args![
                                world_space,
                                origin_x.wrapping_add(x as i32),
                                origin_y.wrapping_add(y as i32)
                            ],
                        )
                        .u32();
                }
                if cell == 0
                    || !typed_call!(FAMILY, 0x0045_4e20, fn_00454e20(e, this, Ptr::new(cell)))
                {
                    return false;
                }
            }
            y += 1;
        }
        x += 1;
    }
    true
}

// Typed from 00452ff0
/// `TES::GridArrayLoad` (Xbox PDB): loads every cell of the `uGridsToLoad` square around the
/// current grid cell, then attaches them.
pub fn tes_grid_array_load(e: &mut Engine, this: Ptr<TES>) {
    grid_steps_finish(e);
    e.with_stack(SCOPE_GUARD_SIZE, |e, guard| {
        e.call(
            SCOPE_GUARD_CTOR,
            &args![guard, 0x1au32, 1u32, TES_CPP_PATH, 0x8d6u32],
        );
        let half = setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1;
        let origin_x = e.get(this, TES::iCurrentGridX).wrapping_sub(half as i32);
        let half = setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1;
        let origin_y = e.get(this, TES::iCurrentGridY).wrapping_sub(half as i32);
        let mut loading_menu_visible = 0u8;
        if e.call(0x0070_5e80, &args![]).bool() {
            loading_menu_visible = 1;
        }
        let loading_menu_raw = e.call(0x0070_5e80, &args![]).u8();
        let save_load: u32 = e.global(SAVE_LOAD_GAME);
        let script_context: u32 = e.global(SCRIPT_CONTEXT);
        e.call(0x0045_34f0, &args![save_load, 1u32]);
        typed_call!(
            FAMILY,
            0x0045_3500,
            fn_00453500(e, Ptr::new(script_context), 1)
        );
        let world = havok_world(e);
        if world != 0 {
            let world = havok_world(e);
            e.call(HAVOK_WORLD_ADD_COUNT_18, &args![world]);
        }
        use engine_core::hitch::{Count as Hitch, Timed};
        let cells_timed = Timed::main(Hitch::GridLoadCellsNs);
        let mut x = 0u32;
        while x < grids_to_load(e) {
            let mut y = 0u32;
            while y < grids_to_load(e) {
                e.call(
                    0x0045_1a50,
                    &args![
                        this,
                        x,
                        y,
                        origin_x.wrapping_add(x as i32),
                        origin_y.wrapping_add(y as i32)
                    ],
                );
                let world_space = e.call(GET_WORLD_SPACE, &args![this]).u32();
                let handler: u32 = e.global(DATA_HANDLER);
                let cell = e
                    .call(
                        DATA_HANDLER_GET_CELL,
                        &args![
                            handler,
                            origin_x.wrapping_add(x as i32),
                            origin_y.wrapping_add(y as i32),
                            world_space,
                            0u32
                        ],
                    )
                    .u32();
                let tes = tes_singleton(e);
                if typed_call!(
                    FAMILY,
                    0x0045_3490,
                    fn_00453490(e, Ptr::new(tes), Ptr::new(cell))
                ) != 0
                {
                    typed_call!(
                        FAMILY,
                        0x0045_4b90,
                        tes_add_to_buffer(e, this, Ptr::new(cell))
                    );
                }
                let save_load: u32 = e.global(SAVE_LOAD_GAME);
                let counts = loading_menu_raw != 0
                    || (e.call(0x0047_c850, &args![save_load]).bool()
                        && e.call(0x0047_c850, &args![save_load]).bool());
                if counts {
                    let first = e
                        .call(SETTING_VALUE_ADDRESS_INT, &args![SETTING_GRIDS_TO_LOAD])
                        .u32();
                    let second = e
                        .call(SETTING_VALUE_ADDRESS_INT, &args![SETTING_GRIDS_TO_LOAD])
                        .u32();
                    let _cells = e.mem.u32(first).wrapping_mul(e.mem.u32(second));
                    let save_load: u32 = e.global(SAVE_LOAD_GAME);
                    if e.call(0x0047_c850, &args![save_load]).bool()
                        && e.call(0x0047_c850, &args![save_load]).bool()
                    {
                        e.call(0x0086_1ea0, &args![save_load]);
                    }
                }
                y += 1;
            }
            x += 1;
        }
        drop(cells_timed);
        let havok_timed = Timed::main(Hitch::GridLoadHavokNs);
        let world = havok_world(e);
        if world != 0 {
            let world = havok_world(e);
            e.call(HAVOK_WORLD_DROP_COUNT_18, &args![world, 0u32]);
        }
        drop(havok_timed);
        let pass_timed = Timed::main(Hitch::GridLoadPassNs);
        let save_load: u32 = e.global(SAVE_LOAD_GAME);
        e.call(0x0045_34f0, &args![save_load, 0u32]);
        if e.call(0x0087_27b0, &args![save_load]).bool() {
            let first = e.call(0x0047_c850, &args![save_load]).u8();
            let second = e.call(0x0047_c850, &args![save_load]).u8();
            e.call(0x0045_34f0, &args![save_load, 1u32]);
            e.call(0x0045_34f0, &args![save_load, 1u32]);
            e.call(0x0085_8af0, &args![save_load, 0u32, 0u32, 0u32]);
            e.call(0x0085_f850, &args![save_load, 0u32]);
            e.call(0x0045_34f0, &args![save_load, second as u32]);
            e.call(0x0045_34f0, &args![save_load, first as u32]);
        }
        typed_call!(
            FAMILY,
            0x0045_3500,
            fn_00453500(e, Ptr::new(script_context), 0)
        );
        if !e.call(0x0042_ce10, &args![script_context]).bool() {
            e.call(0x0084_92b0, &args![script_context, 0u32]);
        }
        drop(pass_timed);
        let world = havok_world(e);
        if world != 0 {
            let world = havok_world(e);
            e.call(HAVOK_WORLD_ADD_COUNT_18, &args![world]);
        }
        let in_steps = loading_menu_visible == 0 && grid_steps_on(e);
        let steps_size = if in_steps { grids_to_load(e) } else { 0 };
        let mut x = 0u32;
        while x < grids_to_load(e) {
            let mut y = 0u32;
            while y < grids_to_load(e) {
                if e.call(GET_WORLD_SPACE, &args![this]).u32() != 0 {
                    let world_space = e.call(GET_WORLD_SPACE, &args![this]).u32();
                    let handler: u32 = e.global(DATA_HANDLER);
                    let cell = e
                        .call(
                            DATA_HANDLER_GET_CELL,
                            &args![
                                handler,
                                origin_x.wrapping_add(x as i32),
                                origin_y.wrapping_add(y as i32),
                                world_space,
                                0u32
                            ],
                        )
                        .u32();
                    if cell != 0 {
                        if e.call(0x0045_0fd0, &args![cell]).u8() == 5 {
                            let flag = (loading_menu_visible == 0) as u8;
                            let outer = steps_size >= 5
                                && (x == 0 || y == 0 || x + 1 == steps_size || y + 1 == steps_size);
                            if outer {
                                let pending = GridStepsCell {
                                    tes: this.addr(),
                                    world_space,
                                    x: origin_x.wrapping_add(x as i32),
                                    y: origin_y.wrapping_add(y as i32),
                                    flag,
                                };
                                with_grid_steps(e, |r| r.pending.push_back(pending));
                            } else {
                                grid_bring_up_cell(e, this, cell, flag);
                            }
                        }
                        e.with_stack(4, |e, slot| {
                            e.mem.set_u32(slot.addr(), cell);
                            let list = e.call(GET_LAST_LOADED_EXTERIORS, &args![this]).u32();
                            e.call(LIST_ADD_HEAD, &args![list, slot]);
                        });
                    }
                }
                y += 1;
            }
            x += 1;
        }
        let havok_timed = Timed::main(Hitch::GridLoadHavokNs);
        let world = havok_world(e);
        if world != 0 {
            let world = havok_world(e);
            e.call(HAVOK_WORLD_DROP_COUNT_18, &args![world, 0u32]);
        }
        drop(havok_timed);
        e.call(0x0045_1570, &args![0u32]);
        e.call(0x0045_1520, &args![1u32]);
        e.call(SCOPE_GUARD_DTOR, &args![guard]);
    });
}

// Typed from 00453490
/// Whether `cell` (null: false) is in the buffer: `00454bd0` for an interior, `00454e20`
/// otherwise.
pub fn fn_00453490(e: &mut Engine, this: Ptr<TES>, cell: Ptr) -> u8 {
    if cell.is_null() {
        return 0;
    }
    if e.call(0x0042_5fd0, &args![cell]).bool() {
        e.call(0x0045_4bd0, &args![this, cell]).u8()
    } else {
        e.call(0x0045_4e20, &args![this, cell]).u8()
    }
}

// Typed from 00453500
/// Sets (`value` != 0) or clears bit `0x10` of the flags word at `+0x244` of `this` (the script
/// context object at `011ddf38`).
pub fn fn_00453500(e: &mut Engine, this: Ptr, value: u8) {
    let address = this.addr() + 0x244;
    let flags = e.mem.u32(address);
    if value != 0 {
        e.mem.set_u32(address, flags | 0x10);
    } else {
        e.mem.set_u32(address, flags & !0x10);
    }
}

// Typed from 00453550
/// Per-frame update of the world manager (`delta` seconds): the sky's wind to the weather
/// objects, the time accumulator, the cell steps, the task queue and collision listener, the sky
/// update and the main-thread cell update.
pub fn fn_00453550(e: &mut Engine, this: Ptr<TES>, delta: f32) {
    let interior = e.call(GET_INTERIOR_CELL, &args![this]).u32();
    if interior == 0 {
        let sky = e.get(this, TES::pSky);
        let wind_speed = typed_call!(FAMILY, 0x0045_36e0, fn_004536e0(e, sky));
        let sky = e.get(this, TES::pSky);
        let wind_angle = typed_call!(FAMILY, 0x0045_3700, fn_00453700(e, sky));
        e.call(0x00c4_68c0, &args![wind_speed, wind_angle]);
        e.call(0x00c7_4550, &args![wind_speed, wind_angle]);
    } else {
        e.call(0x00c4_68c0, &args![0.0f32, 0.0f32]);
        e.call(0x00c7_4550, &args![0.0f32, 0.0f32]);
    }
    let time = native::to_float(e.global::<f32>(TIME_ACCUMULATOR) as f64 + delta as f64);
    e.set_global(TIME_ACCUMULATOR, time);
    e.call(0x0045_3860, &args![this, 1u32]);
    if interior != 0 {
        let time: f32 = e.global(TIME_ACCUMULATOR);
        e.call(0x0055_1890, &args![interior, time, 0u32]);
    } else {
        let grid_cells = e.get(this, TES::pGridCellA);
        let time: f32 = e.global(TIME_ACCUMULATOR);
        e.call(0x004b_a9a0, &args![grid_cells, time]);
    }
    e.call(0x0045_3860, &args![this, 0u32]);
    if setting_uint(e, SETTING_NUM_HW_THREADS) as i32 > 1 {
        let object = e.call(0x0045_37b0, &[]).u32();
        e.call(0x0087_aa90, &args![object]);
    }
    let listener = typed_call!(FAMILY, 0x0045_3720, fn_00453720(e));
    e.call(0x0062_3640, &args![listener]);
    if setting_uint(e, SETTING_NUM_HW_THREADS) as i32 == 1 {
        let mut seconds = delta as f64;
        if e.call(0x0070_50d0, &args![]).bool() {
            let frame_time = e.call(0x0084_d030, &args![FRAME_TIME_OBJECT]).f64();
            seconds = setting_float(e, SETTING_ANIMATION_MULT) as f64 * frame_time;
        }
        let sky = e.get(this, TES::pSky);
        e.call(0x0063_ac70, &args![sky, native::to_float(seconds)]);
    }
    if setting_uint(e, SETTING_NUM_HW_THREADS) as i32 == 1 {
        typed_call!(FAMILY, 0x0045_37c0, tes_update_cell_main_thread(e, this));
    }
    e.call(0x0097_5080, &args![PROCESS_LISTS]);
}

// Typed from 004536e0
/// `Sky::fWindSpeed` (Xbox PDB `+0xCC`), returned in `ST0`.
pub fn fn_004536e0(e: &mut Engine, sky: Ptr) -> f32 {
    e.mem.f32(sky.addr() + 0xcc)
}

// Typed from 00453700
/// `Sky::fWindAngle` (Xbox PDB `+0xD0`), returned in `ST0`.
pub fn fn_00453700(e: &mut Engine, sky: Ptr) -> f32 {
    e.mem.f32(sky.addr() + 0xd0)
}

// Typed from 00453720
/// The collision listener singleton (`011cc224`): the existing one, or a new 0xC byte object
/// built by `00623430` (null when the allocation fails).
pub fn fn_00453720(e: &mut Engine) -> u32 {
    let existing: u32 = e.global(COLLISION_LISTENER);
    if existing != 0 {
        return existing;
    }
    let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
    if block == 0 {
        0
    } else {
        e.call(0x0062_3430, &args![block]).u32()
    }
}

// Typed from 004537c0
/// `TES::UpdateCellMainThread` (Xbox PDB): updates the sky with the frame time and runs the
// update of the temp node manager with an update object holding the time accumulator.
pub fn tes_update_cell_main_thread(e: &mut Engine, this: Ptr<TES>) {
    let seconds = if e.call(0x0070_50d0, &args![]).bool() {
        let frame_time = e.call(0x0084_d030, &args![FRAME_TIME_OBJECT]).f64();
        setting_float(e, SETTING_ANIMATION_MULT) as f64 * frame_time
    } else {
        e.call(0x0045_3850, &args![]).f64()
    };
    let sky = e.get(this, TES::pSky);
    e.call(0x0063_ac70, &args![sky, native::to_float(seconds)]);
    e.with_stack(12, |e, update| {
        let time: f32 = e.global(TIME_ACCUMULATOR);
        e.call(UPDATE_OBJECT_CTOR, &args![update, time, 0u8, 0u8]);
        let temp_node_manager = e.call(0x0096_11e0, &args![this]).u32();
        e.call(NODE_UPDATE, &args![temp_node_manager, update]);
    });
}

/// `GridCellArray`'s two `0084e3a0` counts multiplied: the number of slots of the loaded square at
/// the front of the exterior buffer.
fn loaded_square_cells(e: &mut Engine, this: Ptr<TES>) -> u32 {
    let grid_cells = e.get(this, TES::pGridCellA);
    let first = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, grid_cells))
        .into_ret()
        .i32();
    let grid_cells = e.get(this, TES::pGridCellA);
    let second = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, grid_cells))
        .into_ret()
        .i32();
    first.wrapping_mul(second) as u32
}

// Typed from 00453a80
/// Takes one cell out of the cell buffers to unload and unloads it; true when there was one.
pub fn fn_00453a80(e: &mut Engine, this: Ptr<TES>) -> bool {
    let mut taken = 0u32;
    if e.call(GET_INTERIOR_CELL, &args![this]).u32() == 0 {
        let mut index = setting_uint(e, SETTING_INTERIOR_CELL_BUFFER).wrapping_sub(1) as i32;
        while index >= 0 {
            let buffer = e.get(this, TES::pInteriorBuffer).addr();
            let slot = buffer.wrapping_add((index as u32).wrapping_mul(4));
            if e.mem.u32(slot) != 0 {
                taken = e.mem.u32(slot);
                e.mem.set_u32(slot, 0);
                break;
            }
            index = index.wrapping_sub(1);
        }
        if taken == 0 {
            e.call(0x0045_4fc0, &args![this]);
            let lower = loaded_square_cells(e, this);
            let mut index = setting_uint(e, SETTING_EXTERIOR_CELL_BUFFER).wrapping_sub(1);
            while index >= lower {
                let buffer = e.get(this, TES::pExteriorBuffer).addr();
                let slot = buffer.wrapping_add(index.wrapping_mul(4));
                let cell = e.mem.u32(slot);
                if cell != 0 {
                    if !typed_call!(
                        FAMILY,
                        0x0045_11e0,
                        super::attach::is_cell_loaded(e, this.addr(), cell, 1)
                    ) && !e.call(0x0055_7090, &args![cell]).bool()
                    {
                        taken = cell;
                        let buffer = e.get(this, TES::pExteriorBuffer).addr();
                        e.mem.set_u32(buffer.wrapping_add(index.wrapping_mul(4)), 0);
                    }
                    break;
                }
                index = index.wrapping_sub(1);
            }
        }
    } else {
        let lower = loaded_square_cells(e, this);
        let mut index = setting_uint(e, SETTING_EXTERIOR_CELL_BUFFER).wrapping_sub(1);
        while index >= lower {
            let buffer = e.get(this, TES::pExteriorBuffer).addr();
            let slot = buffer.wrapping_add(index.wrapping_mul(4));
            let cell = e.mem.u32(slot);
            if cell != 0
                && !typed_call!(
                    FAMILY,
                    0x0045_11e0,
                    super::attach::is_cell_loaded(e, this.addr(), cell, 1)
                )
                && !e.call(0x0055_7090, &args![cell]).bool()
            {
                taken = cell;
                let buffer = e.get(this, TES::pExteriorBuffer).addr();
                e.mem.set_u32(buffer.wrapping_add(index.wrapping_mul(4)), 0);
                break;
            }
            index = index.wrapping_sub(1);
        }
        if taken == 0 {
            let mut index = setting_uint(e, SETTING_INTERIOR_CELL_BUFFER).wrapping_sub(1) as i32;
            while index >= 0 {
                let buffer = e.get(this, TES::pInteriorBuffer).addr();
                let slot = buffer.wrapping_add((index as u32).wrapping_mul(4));
                let cell = e.mem.u32(slot);
                if cell != 0 {
                    let interior = e.call(GET_INTERIOR_CELL, &args![this]).u32();
                    if cell != interior {
                        taken = cell;
                        let buffer = e.get(this, TES::pInteriorBuffer).addr();
                        e.mem
                            .set_u32(buffer.wrapping_add((index as u32).wrapping_mul(4)), 0);
                        break;
                    }
                }
                index = index.wrapping_sub(1);
            }
        }
        if taken == 0 {
            let mut index = 0u32;
            while index < lower {
                let buffer = e.get(this, TES::pExteriorBuffer).addr();
                let slot = buffer.wrapping_add(index.wrapping_mul(4));
                let cell = e.mem.u32(slot);
                if cell != 0
                    && !typed_call!(
                        FAMILY,
                        0x0045_11e0,
                        super::attach::is_cell_loaded(e, this.addr(), cell, 1)
                    )
                    && !e.call(0x0055_7090, &args![cell]).bool()
                {
                    taken = cell;
                    let buffer = e.get(this, TES::pExteriorBuffer).addr();
                    e.mem.set_u32(buffer.wrapping_add(index.wrapping_mul(4)), 0);
                    e.call(0x0045_3940, &args![this]);
                    break;
                }
                index += 1;
            }
        }
    }
    if taken == 0 {
        return false;
    }
    let handler: u32 = e.global(DATA_HANDLER);
    e.call(DATA_HANDLER_UNLOAD_CELL, &args![handler, taken]);
    let buffer = e.get(this, TES::pExteriorBuffer).addr();
    if e.mem.u32(buffer) == 0 && e.call(GET_WORLD_SPACE, &args![this]).u32() != 0 {
        let world_space = e.call(GET_WORLD_SPACE, &args![this]).u32();
        let terrain = e.call(GET_TERRAIN_MANAGER, &args![world_space]).u32();
        e.call(0x006f_ce00, &args![terrain]);
    }
    true
}

// Typed from 00453dc0
/// Switches the loaded area to `cell` (null: back to the exterior at `pos`, two floats).
pub fn fn_00453dc0(e: &mut Engine, this: Ptr<TES>, cell: Ptr, pos: Ptr) {
    engine_core::draw_thread::finish_at(e, 0x0045_3dc0);
    grid_steps_finish(e);
    let script_context: u32 = e.global(SCRIPT_CONTEXT);
    if !e.call(0x0045_1530, &args![this]).bool() {
        let main: u32 = e.global(MAIN_OBJECT);
        e.call(0x0087_1dc0, &args![main]);
    }
    let world = havok_world(e);
    typed_call!(FAMILY, 0x0045_4380, fn_00454380(e, Ptr::new(world), 0));
    let world = havok_world(e);
    e.call(HAVOK_WORLD_SET_VISUAL_DEBUGGER, &args![world, 0u32]);
    let mut current = e.call(GET_INTERIOR_CELL, &args![this]).u32();
    if current == cell.addr() {
        typed_call!(
            FAMILY,
            0x0045_2580,
            tes_update_current_grid_cell(e, this, pos, 0)
        );
        return;
    }
    let accumulator = e.call(0x00b4_f5c0, &args![]).u32();
    if accumulator != 0 {
        let accumulator = e.call(0x00b4_f5c0, &args![]).u32();
        e.call(0x00b6_5570, &args![accumulator]);
    }
    if setting_byte(e, SETTING_PREEMPTIVELY_UNLOAD_CELLS) != 0 {
        if current == 0 {
            if e.call(0x0045_5200, &args![this, 1u32, 0u32]).u32() != 0 {
                typed_call!(
                    FAMILY,
                    0x0045_2490,
                    tes_clean_up_unused_textures(e, this, 0)
                );
            }
        } else {
            e.call(0x0045_3940, &args![this]);
            if e.call(0x0045_5200, &args![this, 1u32, 0u32]).u32() != 0 {
                typed_call!(
                    FAMILY,
                    0x0045_2490,
                    tes_clean_up_unused_textures(e, this, 0)
                );
            }
        }
    }
    if !e.call(0x0042_ce10, &args![script_context]).bool()
        && !e.call(0x0070_2680, &args![0x3efu32, 0u32]).bool()
    {
        let movie_player: u32 = e.global(MOVIE_PLAYER);
        if !e.call(0x00ec_17c0, &args![movie_player]).bool() {
            let main: u32 = e.global(MAIN_OBJECT);
            e.call(0x0086_ff70, &args![main]);
        }
    }
    let list = e.call(0x0054_6c20, &args![cell]).u32();
    if list != 0 {
        e.call(0x0052_6270, &args![list]);
    }
    let value = e.call(0x0054_7610, &args![cell]).u32();
    e.call(0x0058_eeb0, &args![value]);
    let shadow_scene_node = e.call(0x0045_0b80, &args![0u32]).u32();
    e.call(0x00b5_ddf0, &args![shadow_scene_node, 0u32]);
    let shadow_scene_node = e.call(0x0045_0b80, &args![0u32]).u32();
    e.call(0x00b5_fd60, &args![shadow_scene_node]);
    let shadow_scene_node = e.call(0x0045_0b80, &args![0u32]).u32();
    e.call(0x00b5_d180, &args![shadow_scene_node]);
    let mut left_interior = false;
    if current != 0 {
        left_interior = true;
        e.call(CELL_DETACH, &args![current, 1u32]);
        e.call(0x00b4_f9a0, &args![]);
        let player: u32 = e.global(PLAYER_CHARACTER);
        let value = e.call(0x0095_0bb0, &args![player, 0u32]).u32();
        let shadow_scene_node = e.call(0x0045_0b80, &args![0u32]).u32();
        e.call(0x00b5_cbd0, &args![shadow_scene_node, value]);
    }
    if !e.call(0x0045_4bd0, &args![this, cell]).bool() {
        let last = setting_uint(e, SETTING_INTERIOR_CELL_BUFFER).wrapping_sub(1);
        let buffered = typed_call!(FAMILY, 0x0045_4420, fn_00454420(e, this, last as i32));
        if buffered != 0 {
            e.call(0x0045_5330, &args![this, buffered]);
        }
    }
    current = cell.addr();
    e.call(0x008d_7dc0, &args![this, cell]);
    typed_call!(FAMILY, 0x0045_4440, fn_00454440(e, 1));
    if current != 0 {
        if e.get(this, TES::iSaveGridX) == 0x7fff_ffff && !left_interior {
            let grid_x = e.get(this, TES::iCurrentGridX);
            e.set(this, TES::iSaveGridX, grid_x);
            let grid_y = e.get(this, TES::iCurrentGridY);
            e.set(this, TES::iSaveGridY, grid_y);
            e.call(0x0045_0dd0, &args![this, 1u32, 0u32]);
        }
        let x_value = e.mem.f32(pos.addr());
        let cell_x = e.call(FLOAT_TO_INT_ROUNDED, &args![x_value]).i32() >> 12;
        e.set(this, TES::iCurrentGridX, cell_x);
        let y_value = e.mem.f32(pos.addr() + 4);
        let cell_y = e.call(FLOAT_TO_INT_ROUNDED, &args![y_value]).i32() >> 12;
        e.set(this, TES::iCurrentGridY, cell_y);
        e.call(CELL_LOAD_ALL_TEMP_DATA, &args![current]);
        let script_running = e.call(0x0042_ce10, &args![script_context]).bool();
        let save_load: u32 = e.global(SAVE_LOAD_GAME);
        e.call(0x0047_c850, &args![save_load]);
        if typed_call!(FAMILY, 0x0045_4400, fn_00454400(e, Ptr::new(current))) != 0
            && !e.call(0x0045_0fb0, &args![current]).bool()
        {
            e.call(0x0045_7d70, &args![this, 1u32, current, 0u32]);
        }
        let object_root = e.get(this, TES::pObjRoot);
        e.call(CELL_ATTACH_TO_WORLD, &args![current, object_root]);
        let havok_world = e.call(0x0045_43c0, &args![current]).u32();
        let base = this.addr();
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0xc0)) != 0 {
            let bound = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0xc0));
            e.call(0x0062_8da0, &args![bound]);
        }
        if havok_world != 0 {
            e.call(HAVOK_WORLD_ADD_COUNT_18, &args![havok_world]);
        }
        typed_call!(
            FAMILY,
            0x0054_bcf0,
            super::references_after_load(e, current, 1)
        );
        let model_loader: u32 = e.global(MODEL_LOADER);
        if e.call(
            MODEL_LOADER_CELL_NEEDS_MODELS,
            &args![model_loader, current],
        )
        .bool()
        {
            e.call(0x0045_7d70, &args![this, 1u32, current, 0u32]);
        }
        e.call(0x0045_5400, &args![this, current]);
        if !script_running {
            let io_manager: u32 = e.global(IO_MANAGER);
            e.call(0x00c3_dfa0, &args![io_manager, 1u32]);
        }
        if havok_world != 0 {
            e.call(HAVOK_WORLD_DROP_COUNT_18, &args![havok_world, 0u32]);
        }
        let tes = tes_singleton(e);
        e.call(0x0045_cda0, &args![tes]);
        if !e.call(0x0045_1530, &args![this]).bool() && !script_running {
            let player: u32 = e.global(PLAYER_CHARACTER);
            if e.vcall(player, PLAYER_SLOT_FADE_OBJECT, &args![]).u32() != 0 {
                let fader_manager: u32 = e.global(FADER_MANAGER);
                e.call(
                    FADER_CREATE_FADER,
                    &args![fader_manager, 1u32, 0.0f32, 0u32],
                );
            }
        }
        if !script_running {
            e.call(0x0097_5f90, &args![PROCESS_LISTS]);
            e.call(0x0045_9870, &args![this]);
            e.call(0x0097_2d30, &args![PROCESS_LISTS]);
            e.call(0x0097_2bb0, &args![PROCESS_LISTS]);
        }
        typed_call!(
            FAMILY,
            0x0045_2490,
            tes_clean_up_unused_textures(e, this, 0)
        );
        let handler: u32 = e.global(DATA_HANDLER);
        e.call(0x0046_0360, &args![handler]);
        let node = e.call(CELL_LOAD_3D, &args![current]).u32();
        e.call(NODE_UPDATE_PROPERTIES, &args![node]);
        if e.call(0x0045_3470, &args![Ptr::<()>::new(node)]).u32() == 0 {
            e.with_stack(12, |e, update| {
                e.call(UPDATE_OBJECT_CTOR, &args![update, 0.0f32, 0u8, 0u8]);
                e.call(NODE_UPDATE, &args![node, update]);
            });
        }
        e.call(CELL_ATTACH_LIGHTS, &args![current, 1u32]);
        e.call(0x0045_4c20, &args![this, cell]);
    }
    if !left_interior {
        let accumulator = e.call(0x00b4_f5c0, &args![]).u32();
        if accumulator != 0 {
            e.call(0x00b6_31d0, &args![accumulator]);
        }
        e.call(0x00b6_2a20, &args![]);
        let grid_cells = e.get(this, TES::pGridCellA);
        e.call(0x004b_aec0, &args![grid_cells]);
    }
    if e.call(0x0045_1530, &args![this]).bool() {
        e.call(0x0045_7d70, &args![this, 0u32, 0u32, 0u32]);
    }
    typed_call!(
        FAMILY,
        0x0045_2490,
        tes_clean_up_unused_textures(e, this, 0)
    );
    e.call(0x0070_38b0, &args![0u32]);
    let name = typed_call!(FAMILY, 0x0045_43a0, fn_004543a0(e, Ptr::new(current)));
    let named = e.mem.u8(name) as i8 != 0;
    apply_location_image(e, 0xc74, named, |e| {
        typed_call!(FAMILY, 0x0045_43a0, fn_004543a0(e, Ptr::new(current)))
    });
    if !e.call(0x0042_ce10, &args![script_context]).bool() {
        let first = e.call(0x006c_0720, &args![]).u32();
        e.call(0x006c_39c0, &args![first]);
    }
}

// Typed from 00454380
/// Stores a byte at `+0x15` of `this` (the havok world).
pub fn fn_00454380(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x15, value);
}

// Typed from 004543a0
/// Calls `MapMarkerData::GetLocationName` (`00408da0`) on `this + 0x58` and returns its result.
pub fn fn_004543a0(e: &mut Engine, this: Ptr) -> u32 {
    e.call(0x0040_8da0, &args![this.addr() + 0x58]).u32()
}

// Typed from 00454400
/// The number of non-null entries of the list at `this + 0xac` (`005ae380`).
pub fn fn_00454400(e: &mut Engine, this: Ptr) -> u32 {
    e.call(0x005a_e380, &args![this.addr() + 0xac]).u32()
}

// Typed from 00454420
/// Slot `index` of the interior cell buffer (`pInteriorBuffer`, +0x38).
pub fn fn_00454420(e: &mut Engine, this: Ptr<TES>, index: i32) -> u32 {
    let buffer = e.get(this, TES::pInteriorBuffer).addr();
    e.mem
        .u32(buffer.wrapping_add((index as u32).wrapping_mul(4)))
}

// Typed from 00454440
/// Stores a byte in `011f9427`.
pub fn fn_00454440(e: &mut Engine, value: u8) {
    e.set_global(CELL_SWITCH_FLAG, value);
}

/// The tail both `00453dc0` and `00454450` end with: the water system is given the image of the
/// location name.
fn apply_location_image(
    e: &mut Engine,
    line: u32,
    named: bool,
    name_of_texture: impl Fn(&mut Engine) -> u32,
) {
    let tes_singleton: u32 = e.global(TES_SINGLETON);
    if !named {
        let water_system = e.call(TES_WATER_SYSTEM_GETTER, &args![tes_singleton]).u32();
        e.call(WATER_SYSTEM_SET_TEXTURE, &args![water_system, 0u32]);
        return;
    }
    e.with_stack(SCOPE_GUARD_SIZE, |e, guard| {
        e.call(
            SCOPE_GUARD_CTOR,
            &args![guard, 0x1du32, 1u32, TES_CPP_PATH, line],
        );
        e.with_stack(4, |e, texture| {
            e.call(NI_POINTER_CTOR, &args![texture, 0u32]);
            let name = name_of_texture(e);
            e.call(
                TES_CREATE_TEXTURE_IMAGE,
                &args![tes_singleton, name, texture, 1u32, 0u32],
            );
            let image = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
            let water_system = e.call(TES_WATER_SYSTEM_GETTER, &args![tes_singleton]).u32();
            e.call(WATER_SYSTEM_SET_TEXTURE, &args![water_system, image]);
            e.call(NI_POINTER_DTOR, &args![texture]);
        });
        e.call(SCOPE_GUARD_DTOR, &args![guard]);
    });
}

// Typed from 00454450
/// Leaves the interior cell and returns to the exterior around `pos` (two floats).
pub fn fn_00454450(e: &mut Engine, this: Ptr<TES>, pos: Ptr) {
    let script_context: u32 = e.global(SCRIPT_CONTEXT);
    let world_space = e.call(GET_WORLD_SPACE, &args![this]).u32();
    if world_space != 0 {
        let terrain = e.call(GET_TERRAIN_MANAGER, &args![world_space]).u32();
        e.call(TERRAIN_MANAGER_UPDATE, &args![terrain, pos, 0xfu32]);
        let terrain = e.call(GET_TERRAIN_MANAGER, &args![world_space]).u32();
        e.call(0x006f_cdb0, &args![terrain, pos]);
    }
    typed_call!(FAMILY, 0x0045_4440, fn_00454440(e, 0));
    let world_space = e.get(this, TES::pWorldSpace);
    if !world_space.is_null() {
        let value = e.call(0x0067_33e0, &args![world_space]).u32();
        e.call(0x0058_eeb0, &args![value]);
    }
    e.call(0x00b5_8070, &args![0u32]);
    let world = havok_world(e);
    typed_call!(FAMILY, 0x0045_4380, fn_00454380(e, Ptr::new(world), 1));
    let interior = e.call(GET_INTERIOR_CELL, &args![this]).u32();
    if interior != 0 {
        let shadow_scene_node = e.call(0x0045_0b80, &args![0u32]).u32();
        let node_cell = e.call(0x0045_4b30, &args![shadow_scene_node]).u32();
        let interior_cell = e.call(0x009d_9f20, &args![interior]).u32();
        if node_cell == interior_cell {
            let shadow_scene_node = e.call(0x0045_0b80, &args![0u32]).u32();
            e.call(0x00b5_ddf0, &args![shadow_scene_node, 0u32]);
        }
        e.call(CELL_DETACH, &args![interior, 1u32]);
        if !e.call(0x0045_4bd0, &args![this, interior]).bool() {
            let handler: u32 = e.global(DATA_HANDLER);
            e.call(DATA_HANDLER_UNLOAD_CELL, &args![handler, interior]);
        } else {
            e.call(0x0054_af40, &args![interior, 1u32]);
        }
        if e.jip_patches() & engine_core::extend::jip_patches::FIXES == 0
            || e.site(0x0045_4576, &[this.addr()]).is_none()
        {
            e.call(0x008d_7dc0, &args![this, 0u32]);
        }
        if !e.call(0x0042_ce10, &args![script_context]).bool() {
            if e.get(this, TES::iSaveGridX) == 0x7fff_ffff {
                if e.call(0x0045_7620, &args![this, pos]).u32() == 0 {
                    e.set(this, TES::iCurrentGridX, 0x7fff_ffff);
                    e.set(this, TES::iCurrentGridY, 0x7fff_ffff);
                    let grid_x = e.get(this, TES::iCurrentGridX);
                    e.set(this, TES::iCurrentQueuedX, grid_x);
                    let grid_y = e.get(this, TES::iCurrentGridY);
                    e.set(this, TES::iCurrentQueuedY, grid_y);
                }
            } else {
                let exterior_buffer = e.get(this, TES::pExteriorBuffer).addr();
                if e.mem.u32(exterior_buffer) != 0 {
                    let save_x = e.get(this, TES::iSaveGridX);
                    e.set(this, TES::iCurrentGridX, save_x);
                    let save_y = e.get(this, TES::iSaveGridY);
                    e.set(this, TES::iCurrentGridY, save_y);
                    e.call(0x0045_0dd0, &args![this, 0u32, pos.addr()]);
                } else {
                    e.set(this, TES::iCurrentGridX, 0x7fff_ffff);
                    e.set(this, TES::iCurrentGridY, 0x7fff_ffff);
                    let grid_x = e.get(this, TES::iCurrentGridX);
                    e.set(this, TES::iCurrentQueuedX, grid_x);
                    let grid_y = e.get(this, TES::iCurrentGridY);
                    e.set(this, TES::iCurrentQueuedY, grid_y);
                }
                e.set(this, TES::iSaveGridX, 0x7fff_ffff);
                e.set(this, TES::iSaveGridY, 0x7fff_ffff);
            }
        }
        let shadow_scene_node = e.call(0x0045_0b80, &args![0u32]).u32();
        e.call(0x00b5_d180, &args![shadow_scene_node]);
        let player: u32 = e.global(PLAYER_CHARACTER);
        let value = e.call(0x0095_0bb0, &args![player, 0u32]).u32();
        let shadow_scene_node = e.call(0x0045_0b80, &args![0u32]).u32();
        e.call(0x00b5_cbd0, &args![shadow_scene_node, value]);
    }
    let land_root = e.get(this, TES::pObjLandRoot);
    if !land_root.is_null() {
        let node = e.call(0x0096_11e0, &args![land_root]).u32();
        if node != 0 {
            e.call(0x0045_0f90, &args![node, 0u32]);
        }
        e.call(0x006f_d1f0, &args![1u32]);
    }
    havok_world(e);
    let debugger = typed_call!(FAMILY, 0x0045_4ae0, fn_00454ae0(e));
    let world = havok_world(e);
    e.call(
        HAVOK_WORLD_SET_VISUAL_DEBUGGER,
        &args![world, debugger as u32],
    );
    let script_running = e.call(0x0042_ce10, &args![script_context]).bool();
    let save_load: u32 = e.global(SAVE_LOAD_GAME);
    let save_load_answer = e.call(0x0047_c850, &args![save_load]).u8();
    typed_call!(
        FAMILY,
        0x0045_2580,
        tes_update_current_grid_cell(e, this, pos, (save_load_answer == 0) as u8)
    );
    let grid_x = e.get(this, TES::iCurrentGridX);
    let grid_y = e.get(this, TES::iCurrentGridY);
    let centre_cell = e.call(0x0045_1900, &args![this, grid_x, grid_y]).u32();
    let model_loader: u32 = e.global(MODEL_LOADER);
    if e.call(
        MODEL_LOADER_CELL_NEEDS_MODELS,
        &args![model_loader, centre_cell],
    )
    .bool()
    {
        e.call(0x0045_7d70, &args![this, 1u32, centre_cell, 0u32]);
    }
    let world = havok_world(e);
    if world != 0 {
        let world = havok_world(e);
        e.call(HAVOK_WORLD_ADD_COUNT_18, &args![world]);
    }
    if !script_running {
        let io_manager: u32 = e.global(IO_MANAGER);
        e.call(0x00c3_dfa0, &args![io_manager, 4u32]);
    }
    let value = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    e.call(0x004b_a7d0, &args![value]);
    e.call(0x0045_c840, &args![this]);
    e.call(0x0045_c780, &args![this]);
    let world = havok_world(e);
    if world != 0 {
        let world = havok_world(e);
        e.call(HAVOK_WORLD_DROP_COUNT_18, &args![world, 0u32]);
    }
    e.call(0x0045_cda0, &args![this]);
    e.with_stack(12, |e, point| {
        let x = e.mem.f32(pos.addr());
        let y = e.mem.f32(pos.addr() + 4);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point, x, y, 0.0f32)
        );
        e.call(0x0045_72e0, &args![this, pos, point.addr() + 8]);
        e.call(0x0045_1590, &args![0u32]);
        let point_words = [
            e.mem.u32(point.addr()),
            e.mem.u32(point.addr() + 4),
            e.mem.u32(point.addr() + 8),
        ];
        let global_words = [
            e.global::<u32>(SCENE_POINT),
            e.global::<u32>(SCENE_POINT + 4),
            e.global::<u32>(SCENE_POINT + 8),
        ];
        e.call(
            0x0057_d0a0,
            &args![
                point_words[0],
                point_words[1],
                point_words[2],
                global_words[0],
                global_words[1],
                global_words[2],
                1.0f32
            ],
        );
    });
    e.call(0x0045_1590, &args![1u32]);
    if !e.call(0x0045_1530, &args![this]).bool() && !script_running {
        let seconds = setting_float(e, SETTING_FADE_TO_BLACK_FADE_SECONDS);
        let fader_manager: u32 = e.global(FADER_MANAGER);
        e.call(
            FADER_CREATE_FADER,
            &args![fader_manager, 1u32, seconds, 1u32],
        );
    }
    if !script_running {
        e.call(0x0097_5f90, &args![PROCESS_LISTS]);
        e.call(0x0045_9870, &args![this]);
        e.call(0x0097_2d30, &args![PROCESS_LISTS]);
        e.call(0x0097_2bb0, &args![PROCESS_LISTS]);
    }
    if interior != 0 && !e.call(0x0045_4b10, &args![interior]).bool() {
        let sky = e.get(this, TES::pSky).addr();
        let first = e.call(0x0044_edb0, &args![sky]).u32();
        e.call(0x0063_ddb0, &args![sky, first]);
        let sky = e.get(this, TES::pSky).addr();
        let second = e.call(0x0082_5c00, &args![sky]).u32();
        let sky = e.get(this, TES::pSky).addr();
        e.call(0x0063_ddb0, &args![sky, second]);
    }
    e.call(0x0045_1cf0, &args![this]);
    e.call(0x0045_5400, &args![this, 0u32]);
    let object_root = e.get(this, TES::pObjRoot);
    e.call(NODE_UPDATE_PROPERTIES, &args![object_root]);
    e.call(0x0070_38b0, &args![0u32]);
    if e.call(0x0045_1530, &args![this]).bool() {
        e.call(0x0045_7d70, &args![this, 0u32, 0u32, 0u32]);
    }
    typed_call!(
        FAMILY,
        0x0045_2490,
        tes_clean_up_unused_textures(e, this, 0)
    );
    let mut named = false;
    let world_space = e.get(this, TES::pWorldSpace);
    if !world_space.is_null() {
        let text = e.call(0x0045_4b50, &args![world_space]).u32();
        named = e.mem.u8(text) as i8 != 0;
    }
    apply_location_image(e, 0xd6a, named, |e| {
        let world_space = e.get(this, TES::pWorldSpace);
        e.call(0x0045_4b50, &args![world_space]).u32()
    });
    e.set_global(GRID_REBUILT_FLAG, 1u8);
    store_grid_centre(e, this);
    copy_grid_centre_to_previous(e);
    let wind = typed_call!(FAMILY, 0x0045_2e70, fn_00452e70(e, 0));
    e.set_global(GRID_WIND_VALUE, wind);
    e.set_global(GRID_FLAG_MOVED, 0u8);
    let moved: u8 = e.global(GRID_FLAG_MOVED);
    e.set_global(GRID_FLAG_MOVED_COPY, moved);
    let world_space = e.call(GET_WORLD_SPACE, &args![this]).u32();
    let terrain = e.call(GET_TERRAIN_MANAGER, &args![world_space]).u32();
    let terrain_flag = e.call(0x0045_4b70, &args![terrain]).bool();
    e.set_global(GRID_FLAG_TERRAIN, terrain_flag as u8);
    if !e.call(0x0042_ce10, &args![script_context]).bool() {
        let first = e.call(0x006c_0720, &args![]).u32();
        e.call(0x006c_39c0, &args![first]);
    }
}

// Typed from 00454ae0
/// `bHavokDebug:HAVOK`'s value.
pub fn fn_00454ae0(e: &mut Engine) -> u8 {
    typed_call!(FAMILY, 0x0045_4af0, fn_00454af0(e, SETTING_HAVOK_DEBUG))
}

// Typed from 00454af0
/// A `bool` setting's value: the byte `00408d60` finds in the setting `this`.
pub fn fn_00454af0(e: &mut Engine, this: u32) -> u8 {
    setting_byte(e, this)
}

// Typed from 00454b10
/// Bit 0x80 of the byte at `this + 0x24` of a `TESObjectCELL`.
pub fn fn_00454b10(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + 0x24) & 0x80 != 0
}

// Typed from 00454b48
/// A single `INT3` byte, the alignment padding after `00454b30`.
pub fn fn_00454b48(_e: &mut Engine) {
    panic!("INT3 at 00454b48: breakpoint exception (alignment padding, never called)");
}

// Typed from 00454b50
/// `MapMarkerData::GetLocationName` (`00408da0`) on `this + 0xe0`.
pub fn fn_00454b50(e: &mut Engine, this: Ptr) -> u32 {
    e.call(0x0040_8da0, &args![this.addr() + 0xe0]).u32()
}

// Typed from 00454b70
/// Whether the word at `this + 4` is non-null.
pub fn fn_00454b70(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 4) != 0
}

// Typed from 00454b90
/// `TES::AddToBuffer` (Xbox PDB): puts a non-null `cell` into the interior cell buffer when it is
/// an interior cell, else into the exterior buffer.
pub fn tes_add_to_buffer(e: &mut Engine, this: Ptr<TES>, cell: Ptr) {
    if cell.is_null() {
        return;
    }
    if e.call(0x0042_5fd0, &args![cell]).bool() {
        typed_call!(FAMILY, 0x0045_4c20, fn_00454c20(e, this, cell));
    } else {
        typed_call!(FAMILY, 0x0045_4e70, fn_00454e70(e, this, cell));
    }
}

// Typed from 00454bd0
/// Whether `cell` is one of the `uInterior Cell Buffer` slots of the interior cell buffer.
pub fn fn_00454bd0(e: &mut Engine, this: Ptr<TES>, cell: Ptr) -> bool {
    let mut index = 0u32;
    while index < setting_uint(e, SETTING_INTERIOR_CELL_BUFFER) {
        let slot = interior_slot(e, this, index);
        if e.mem.u32(slot) == cell.addr() {
            return true;
        }
        index += 1;
    }
    false
}

/// The address of slot `index` of the interior cell buffer.
fn interior_slot(e: &Engine, this: Ptr<TES>, index: u32) -> u32 {
    e.get(this, TES::pInteriorBuffer)
        .addr()
        .wrapping_add(index.wrapping_mul(4))
}

/// The address of slot `index` of the exterior cell buffer.
fn exterior_slot(e: &Engine, this: Ptr<TES>, index: u32) -> u32 {
    e.get(this, TES::pExteriorBuffer)
        .addr()
        .wrapping_add(index.wrapping_mul(4))
}

// Typed from 00454c20
/// Puts `cell` at the front of the interior cell buffer, moving or evicting as the exe does.
pub fn fn_00454c20(e: &mut Engine, this: Ptr<TES>, cell: Ptr) {
    if typed_call!(FAMILY, 0x0045_4bd0, fn_00454bd0(e, this, cell)) {
        let mut index = 0u32;
        while index < setting_uint(e, SETTING_INTERIOR_CELL_BUFFER) {
            let slot = interior_slot(e, this, index);
            if e.mem.u32(slot) == cell.addr() {
                while index != 0 {
                    let from = interior_slot(e, this, index - 1);
                    let value = e.mem.u32(from);
                    let to = interior_slot(e, this, index);
                    e.mem.set_u32(to, value);
                    index -= 1;
                }
                let first = interior_slot(e, this, 0);
                e.mem.set_u32(first, cell.addr());
                return;
            }
            index += 1;
        }
    } else {
        let last = setting_uint(e, SETTING_INTERIOR_CELL_BUFFER).wrapping_sub(1) as i32;
        let mut index = last;
        while index >= 0 {
            if index == last {
                let slot = interior_slot(e, this, index as u32);
                let old = e.mem.u32(slot);
                if old != 0 {
                    let handler: u32 = e.global(DATA_HANDLER);
                    e.call(DATA_HANDLER_UNLOAD_CELL, &args![handler, old]);
                }
            }
            if index == 0 {
                let first = interior_slot(e, this, 0);
                e.mem.set_u32(first, 0);
            } else {
                let from = interior_slot(e, this, index as u32 - 1);
                let value = e.mem.u32(from);
                let to = interior_slot(e, this, index as u32);
                e.mem.set_u32(to, value);
            }
            index -= 1;
        }
        let first = interior_slot(e, this, 0);
        e.mem.set_u32(first, cell.addr());
    }
}

// Typed from 00454d50
/// Unloads and empties every non-empty interior-buffer slot whose cell is not pinned; returns how
/// many it unloaded.
pub fn fn_00454d50(e: &mut Engine, this: Ptr<TES>, keep_current: u8) -> i32 {
    let mut unloaded = 0i32;
    let mut index = 0u32;
    while index < setting_uint(e, SETTING_INTERIOR_CELL_BUFFER) {
        let slot = interior_slot(e, this, index);
        let cell = e.mem.u32(slot);
        if cell != 0 {
            let mut keep = false;
            if keep_current != 0 && e.call(GET_INTERIOR_CELL, &args![this]).u32() != 0 {
                let buffer = e.get(this, TES::pInteriorBuffer).addr();
                let interior = e.call(GET_INTERIOR_CELL, &args![this]).u32();
                keep = e.mem.u32(buffer.wrapping_add(index.wrapping_mul(4))) == interior;
            }
            if !keep {
                let slot = interior_slot(e, this, index);
                let cell = e.mem.u32(slot);
                if !e.call(0x0055_7090, &args![cell]).bool() {
                    let slot = interior_slot(e, this, index);
                    let cell = e.mem.u32(slot);
                    let handler: u32 = e.global(DATA_HANDLER);
                    e.call(DATA_HANDLER_UNLOAD_CELL, &args![handler, cell]);
                    let slot = interior_slot(e, this, index);
                    e.mem.set_u32(slot, 0);
                    unloaded += 1;
                }
            }
        }
        index += 1;
    }
    unloaded
}

// Typed from 00454e20
/// Whether `cell` is one of the `uExterior Cell Buffer` slots of the exterior cell buffer.
pub fn fn_00454e20(e: &mut Engine, this: Ptr<TES>, cell: Ptr) -> bool {
    let mut index = 0u32;
    while index < setting_uint(e, SETTING_EXTERIOR_CELL_BUFFER) {
        let slot = exterior_slot(e, this, index);
        if e.mem.u32(slot) == cell.addr() {
            return true;
        }
        index += 1;
    }
    false
}

// Typed from 00454e70
/// Puts `cell` into the exterior cell buffer, sorted first, as the exe does.
pub fn fn_00454e70(e: &mut Engine, this: Ptr<TES>, cell: Ptr) {
    typed_call!(FAMILY, 0x0045_4fc0, tes_sort_exterior_buffer(e, this));
    let mut pinned =
        e.call(0x0045_0ff0, &args![cell]).bool() || e.call(0x0045_23c0, &args![cell]).bool();
    let squared = grids_squared(e);
    let before_end = exterior_slot(e, this, squared.wrapping_sub(1));
    if e.mem.u32(before_end) == 0 {
        pinned = true;
    }
    let mut carry = cell.addr();
    let mut start = 0u32;
    if !pinned {
        let count = setting_uint(e, SETTING_EXTERIOR_CELL_BUFFER);
        let squared = grids_squared(e);
        if count > squared {
            start = grids_squared(e);
        }
    }
    let mut index = start;
    while index < setting_uint(e, SETTING_EXTERIOR_CELL_BUFFER) {
        let slot = exterior_slot(e, this, index);
        let old = e.mem.u32(slot);
        let slot = exterior_slot(e, this, index);
        e.mem.set_u32(slot, carry);
        if old == cell.addr() {
            return;
        }
        carry = old;
        index += 1;
    }
    if carry != 0 {
        let handler: u32 = e.global(DATA_HANDLER);
        e.call(DATA_HANDLER_UNLOAD_CELL, &args![handler, carry]);
        typed_call!(FAMILY, 0x0045_2e50, fn_00452e50(e, this));
    }
}

/// `uGridsToLoad * uGridsToLoad`, reading the setting twice as the code does.
fn grids_squared(e: &mut Engine) -> u32 {
    let first = e
        .call(SETTING_VALUE_ADDRESS_INT, &args![SETTING_GRIDS_TO_LOAD])
        .u32();
    let second = e
        .call(SETTING_VALUE_ADDRESS_INT, &args![SETTING_GRIDS_TO_LOAD])
        .u32();
    e.mem.u32(first).wrapping_mul(e.mem.u32(second))
}

// Typed from 00454fc0
/// `TES::SortExteriorBuffer` (Xbox PDB): moves the near cells of the queued cell before the far
/// ones, keeping their order.
pub fn tes_sort_exterior_buffer(e: &mut Engine, this: Ptr<TES>) {
    let current_x = e.get(this, TES::iCurrentGridX);
    let queued_x = e.get(this, TES::iCurrentQueuedX);
    let queued_y_a = e.get(this, TES::iCurrentQueuedY);
    let queued_y_b = e.get(this, TES::iCurrentQueuedY);
    if current_x == queued_x && queued_y_a == queued_y_b {
        return;
    }
    let squared = grids_squared(e);
    let half = (setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1) as i32;
    let mut start = 0u32;
    let mut index = squared;
    while index < setting_uint(e, SETTING_EXTERIOR_CELL_BUFFER).wrapping_sub(1) {
        let slot = exterior_slot(e, this, index);
        let cell = e.mem.u32(slot);
        if cell == 0 {
            break;
        }
        let cell_x = e.call(0x0054_4c30, &args![cell]).i32();
        let cell_y = e.call(0x0054_4c60, &args![cell]).i32();
        let delta_x = e.get(this, TES::iCurrentQueuedX).wrapping_sub(cell_x);
        let delta_y = e.get(this, TES::iCurrentQueuedY).wrapping_sub(cell_y);
        let near = delta_x >= half.wrapping_neg()
            && delta_x <= half
            && delta_y >= half.wrapping_neg()
            && delta_y <= half;
        if near && start != 0 {
            let destination = exterior_slot(e, this, start + 1);
            let source = exterior_slot(e, this, start);
            e.call(
                0x00ec_7230,
                &args![destination, source, (index - start).wrapping_mul(4)],
            );
            let slot = exterior_slot(e, this, start);
            e.mem.set_u32(slot, cell);
            index = start + 1;
            start = 0;
        } else {
            start = index;
        }
        index += 1;
    }
}

// Typed from 00455130
/// Moves `cell` towards the end of its run in the exterior buffer.
pub fn fn_00455130(e: &mut Engine, this: Ptr<TES>, cell: Ptr) {
    if cell.is_null() {
        return;
    }
    let mut index = 0i32;
    let last = setting_uint(e, SETTING_EXTERIOR_CELL_BUFFER) as i32 - 1;
    while index < last {
        let slot = exterior_slot(e, this, index as u32);
        if cell.addr() == e.mem.u32(slot) {
            while index < last {
                let next_slot = exterior_slot(e, this, index as u32 + 1);
                let next = e.mem.u32(next_slot);
                if next == 0 || !e.call(0x0045_0ff0, &args![next]).bool() {
                    break;
                }
                let slot = exterior_slot(e, this, index as u32);
                e.mem.set_u32(slot, next);
                index += 1;
            }
            let slot = exterior_slot(e, this, index as u32);
            e.mem.set_u32(slot, cell.addr());
            return;
        }
        let slot = exterior_slot(e, this, index as u32);
        if e.mem.u32(slot) == 0 {
            return;
        }
        index += 1;
    }
}

// Typed from 00455200
/// Unloads and empties every exterior-buffer slot except pinned, loaded or other-world-space
/// cells. Returns how many it unloaded.
pub fn fn_00455200(e: &mut Engine, this: Ptr<TES>, loaded_only: u8, world_space: Ptr) -> i32 {
    let mut unloaded = 0i32;
    let mut index = 0u32;
    while index < setting_uint(e, SETTING_EXTERIOR_CELL_BUFFER) {
        let slot = exterior_slot(e, this, index);
        let cell = e.mem.u32(slot);
        if cell != 0 {
            let skip = (loaded_only != 0
                && typed_call!(
                    FAMILY,
                    0x0045_11e0,
                    super::attach::is_cell_loaded(e, this.addr(), cell, 1)
                ))
                || e.call(0x0055_7090, &args![cell]).bool()
                || (!world_space.is_null()
                    && e.call(0x0054_ddd0, &args![cell]).u32() != world_space.addr());
            if !skip {
                let handler: u32 = e.global(DATA_HANDLER);
                e.call(DATA_HANDLER_UNLOAD_CELL, &args![handler, cell]);
                let slot = exterior_slot(e, this, index);
                e.mem.set_u32(slot, 0);
                unloaded += 1;
            }
        }
        index += 1;
    }
    let first = exterior_slot(e, this, 0);
    if e.mem.u32(first) == 0 && e.call(GET_WORLD_SPACE, &args![this]).u32() != 0 {
        let world_space = e.call(GET_WORLD_SPACE, &args![this]).u32();
        if e.call(GET_TERRAIN_MANAGER, &args![world_space]).u32() != 0 {
            let world_space = e.call(GET_WORLD_SPACE, &args![this]).u32();
            let terrain = e.call(GET_TERRAIN_MANAGER, &args![world_space]).u32();
            e.call(0x006f_ce00, &args![terrain]);
        }
    }
    unloaded
}

// Typed from 00455330
/// Takes `cell` out of the interior cell buffer, shifting the slots down and setting the grid
/// string flag.
pub fn fn_00455330(e: &mut Engine, this: Ptr<TES>, cell: Ptr) {
    let mut index = 0u32;
    while index < setting_uint(e, SETTING_INTERIOR_CELL_BUFFER) {
        let slot = interior_slot(e, this, index);
        if cell.addr() == e.mem.u32(slot) {
            let handler: u32 = e.global(DATA_HANDLER);
            e.call(DATA_HANDLER_UNLOAD_CELL, &args![handler, cell.addr()]);
            let slot = interior_slot(e, this, index);
            e.mem.set_u32(slot, 0);
            break;
        }
        index += 1;
    }
    while index < setting_uint(e, SETTING_INTERIOR_CELL_BUFFER).wrapping_sub(1) {
        let from = interior_slot(e, this, index + 1);
        let value = e.mem.u32(from);
        let to = interior_slot(e, this, index);
        e.mem.set_u32(to, value);
        index += 1;
    }
    let count = setting_uint(e, SETTING_INTERIOR_CELL_BUFFER);
    let last = interior_slot(e, this, count.wrapping_sub(1));
    e.mem.set_u32(last, 0);
    typed_call!(FAMILY, 0x0045_2e50, fn_00452e50(e, this));
}

// Typed from 00455400
/// Chooses the sky's mode for `cell`: 3 for no cell or an exterior, else 2 or 1 by its flags.
pub fn fn_00455400(e: &mut Engine, this: Ptr<TES>, cell: Ptr) {
    let sky = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    if e.call(0x0047_6c90, &args![sky]).u32() == 0 {
        return;
    }
    let mode = if cell.is_null() || !e.call(0x0042_5fd0, &args![cell]).bool() {
        3u32
    } else if typed_call!(FAMILY, 0x0045_4b10, fn_00454b10(e, cell)) {
        2
    } else {
        1
    };
    let sky = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    e.call(0x0063_a3f0, &args![sky, mode]);
}

// Typed from 00455490
/// Runs the scripts once (a re-entry guard; nothing while scripts are off): the accepted quests,
/// then the loaded interior's scripts or the grid's first accepted cell, and the player's script.
pub fn fn_00455490(e: &mut Engine, this: Ptr<TES>) {
    if e.global::<u8>(SCRIPT_PASS_RUNNING) != 0 {
        return;
    }
    if !e.call(0x005a_c740, &args![]).bool() {
        return;
    }
    e.set_global(SCRIPT_PASS_RUNNING, 1u8);
    e.call(0x0040_fbf0, &args![SCRIPT_PASS_OBJECT, 0u32]);
    let handler: u32 = e.global(DATA_HANDLER);
    let mut node = typed_call!(FAMILY, 0x0045_5600, fn_00455600(e, Ptr::new(handler)));
    while node != 0 {
        let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let quest = e.mem.u32(item_slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if quest != 0 && typed_call!(FAMILY, 0x0045_5620, fn_00455620(e, Ptr::new(quest))) {
            e.call(0x0060_d4d0, &args![quest]);
        }
    }
    if e.call(GET_INTERIOR_CELL, &args![this]).u32() != 0 {
        let interior = e.call(GET_INTERIOR_CELL, &args![this]).u32();
        e.call(CELL_RUN_SCRIPTS, &args![interior, 0u32, 0u32]);
    } else {
        let mut found = false;
        let mut x = 0u32;
        while x < setting_uint(e, SETTING_GRIDS_TO_LOAD) {
            let mut y = 0u32;
            while y < setting_uint(e, SETTING_GRIDS_TO_LOAD) {
                let grid_cells = e.get(this, TES::pGridCellA);
                let slot = e.call(GRID_CELL_ARRAY_GET, &args![grid_cells, x, y]).u32();
                let cell = e.mem.u32(slot);
                if cell != 0
                    && e.call(0x0045_0ff0, &args![cell]).bool()
                    && e.call(CELL_RUN_SCRIPTS, &args![cell, 0u32, 0u32]).bool()
                {
                    found = true;
                    break;
                }
                y += 1;
            }
            if found {
                break;
            }
            x += 1;
        }
    }
    let player: u32 = e.global(PLAYER_CHARACTER);
    e.call(0x0056_5870, &args![player]);
    e.call(0x0040_fba0, &args![SCRIPT_PASS_OBJECT]);
    e.set_global(SCRIPT_PASS_RUNNING, 0u8);
}

const SCRIPT_PASS_OBJECT: u32 = 0x011f_11a0;
const SCRIPT_PASS_RUNNING: u32 = 0x011c_3ed1;

// Typed from 00455600
/// The address `this + 0x118` (the head of a list its callers walk).
pub fn fn_00455600(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(0x118)
}

// Typed from 00455620
/// Bit 0 of the byte `005a8080(this)` (`this + 0x3c`) points at.
pub fn fn_00455620(e: &mut Engine, this: Ptr) -> bool {
    let flags = e.call(0x005a_8080, &args![this]).u32();
    e.mem.u8(flags) & 1 != 0
}

// Globals of `TES::TestAllCells`.
const TEST_BASE_OBJECTS_CHECKED: u32 = 0x011c_3ef4;
const TEST_MODE: u32 = 0x011c_3ef0;
const TEST_WORLD_SPACE_NODE: u32 = 0x011c_3eec;
const TEST_INTERIOR_COUNT: u32 = 0x011c_3ee8;
const TEST_ENTER_WORLD_SPACE: u32 = 0x011c_3ee4;
const TEST_INTERIOR_INDEX: u32 = 0x011c_3ee0;
const TEST_CELL_X: u32 = 0x011c_3edc;
const TEST_CELL_Y: u32 = 0x011c_3ed8;
const TEST_EXTERIOR_COUNT: u32 = 0x011c_3ed4;
const TEST_INPUT_SIGN: u32 = 0x0118_6080;
const TEST_LOGGING: u32 = 0x0118_607c;
const TEST_OUTPUT_FILE: u32 = 0x0118_6084;
const TEST_TEXT_BASE_OBJECT_MODELS: u32 = 0x0101_7c50;
const TEST_TEXT_BASE_OBJECT_ICONS: u32 = 0x0101_7c08;
const TEST_TEXT_WORLD_SPACE: u32 = 0x0101_7bb8;
const TEST_TEXT_INTERIORS: u32 = 0x0101_7b7c;
const TEST_TEXT_EXTERIOR_LINE: u32 = 0x0101_7a70;
const TEST_TEXT_EXTERIOR_ROW: u32 = 0x0101_7a48;
const TEST_TEXT_INTERIOR_LINE: u32 = 0x0101_7af8;
const TEST_TEXT_INTERIOR_ROW: u32 = 0x0101_7acc;
const TEST_PREFIX: u32 = 0x0101_7bfc;
const TEST_TEXT_YES: u32 = 0x0101_7b68;
const TEST_TEXT_NO: u32 = 0x0101_7b64;
const TEST_FLOAT_TEN: u32 = 0x0101_7b78;
const TEST_DOUBLE_THOUSAND: u32 = 0x0101_7b70;
const TEST_DOUBLE_HALF_CELL: u32 = 0x0101_6968;
const TEST_DOUBLE_ZERO: u32 = 0x0101_2060;
const NI_POINT3_ZERO: u32 = 0x011f_426c;
const CACHED_LAND_COLUMN_X: u32 = 0x0118_608c;
const CACHED_LAND_COLUMN_Y: u32 = 0x0118_6088;
const CACHED_LAND_ANSWER: u32 = 0x011c_3ef8;
const TEST_CALLBACK: u32 = 0x0055_7dd0;
const CRT_CLOCK: u32 = 0x00ec_7d50;
const IMPORT_SEND_INPUT: u32 = 0x00fd_f2d4;
const MESSAGE_HANDLER_INC_DISABLE_WARNING_COUNT: u32 = 0x0043_b2b0;
const DELETE_FILE: u32 = 0x00af_f0b0;
const DEBUG_PRINT: u32 = 0x005b_5e40;
const MESSAGE_HANDLER_OUTPUT: u32 = 0x00c3_c220;
const DATA_HANDLER_CHECK_MODELS: u32 = 0x0046_ddb0;
const DATA_HANDLER_CHECK_ICONS: u32 = 0x0046_ec10;
const DATA_HANDLER_PREPARE_INTERIORS: u32 = 0x0046_19b0;
const DATA_HANDLER_INTERIOR_COUNT: u32 = 0x0046_1960;
const DATA_HANDLER_GET_INTERIOR: u32 = 0x0046_1980;
const WORLD_SPACE_LOAD_CELL: u32 = 0x0058_5b30;
const FORM_SLOT_NAME: u32 = 0x130;
const STRNICMP: u32 = 0x0045_64f0;
const WORLD_SPACE_MIN_X: u32 = 0x0045_65f0;
const WORLD_SPACE_MIN_Y: u32 = 0x0081_2870;
const WORLD_SPACE_MAX_X: u32 = 0x009b_88a0;
const WORLD_SPACE_MAX_Y: u32 = 0x009b_88c0;
const CELL_GET_FIRST_REFR: u32 = 0x0054_cee0;
const CELL_GET_REGION_LIST: u32 = 0x0054_7110;
const REGION_LIST_CONTAINS: u32 = 0x005f_65d0;
const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
const TIME_OBJECT_ADVANCE: u32 = 0x0086_7a40;
const CELL_GET_COC_PLACEMENT_INFO: u32 = 0x0054_cfd0;
const POSITION_REQUEST_CONSTRUCT: u32 = 0x0045_6540;
const PLAYER_ROTATION_GETTER: u32 = 0x0043_0830;
const PLAYER_REQUEST_POSITION: u32 = 0x0093_be30;
const PLAYER_HANDLE_POSITION_REQUEST: u32 = 0x0093_bea0;
const IO_MANAGER_LOAD_QUEUED_PRIORITY: u32 = 0x0045_6520;
const FRAME_SCOPE_BEGIN: u32 = 0x0087_8160;
const FRAME_SCOPE_RELEASE: u32 = 0x0087_8250;
const FRAME_SCOPE_END: u32 = 0x0087_8200;
const TES_PURGE_UNUSED: u32 = 0x0045_39a0;
const STRING_ARRAY_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_ARRAY_DESTRUCT: u32 = 0x0040_37d0;
const SCENE_INFO_TOTALS: u32 = 0x004a_8bb0;
const SCENE_INFO_BUILD_M_NUMBER: u32 = 0x004a_9120;
const CELL_GET_ACTOR_HOLDER: u32 = 0x009d_9f20;
const ACTOR_HOLDER_GET_FIELD_20: u32 = 0x0089_1170;
const FIELD_IS_EMPTY: u32 = 0x0076_b610;
const TEXTURE_LIST_HEAD: u32 = 0x0045_6510;
const TEXTURE_IS_LOADED: u32 = 0x0059_bb30;
const TEXTURE_LIST_NEXT: u32 = 0x0055_b980;
const ACTOR_COUNT: u32 = 0x0096_bc50;
const CELL_GET_LIGHT_COUNT: u32 = 0x0054_bb90;
const SAVE_LOAD_GAME_TEST_ALL_CELLS: u32 = 0x0086_1f20;
const CELL_GET_DATA_X: u32 = 0x0054_4c30;
const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
const CELL_GET_LAND: u32 = 0x0054_6fb0;
const LAND_GET_LAND_HEIGHT: u32 = 0x0053_f180;

/// `_ftol2` of a world-space bound shifted down to cell units.
fn world_space_bound_in_cells(e: &mut Engine, getter: u32, world_space: u32) -> i32 {
    let value = e.call(getter, &args![world_space]).f64();
    e.call(FTOL, &args![value]).i32() >> 12
}

/// The name text of a form (`vtable + 0x130`) compared with `"test"` on four characters.
fn test_name_differs(e: &mut Engine, form: u32) -> bool {
    let name = e.vcall(form, FORM_SLOT_NAME, &args![]).u32();
    e.call(STRNICMP, &args![name, TEST_PREFIX, 4u32]).i32() != 0
}

/// The item of a list node (`006815c0` returns the node's address; the item is its first word).
fn list_node_item(e: &mut Engine, node: u32) -> u32 {
    let address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(address)
}

/// The pointer to `"Y"` or `"N"` the test prints for the portals column.
fn portals_text(portals: bool) -> u32 {
    if portals {
        TEST_TEXT_YES
    } else {
        TEST_TEXT_NO
    }
}

// Typed from 004556d0
/// `TES::TestAllCells` (Xbox PDB): the debug run that loads every cell in turn and prints a line
/// per cell.
pub fn tes_test_all_cells(e: &mut Engine, this: Ptr<TES>, mode: i32) {
    let mut mode = mode;
    if mode == 4 || mode == 5 || mode == 9 {
        e.set_global(TEST_BASE_OBJECTS_CHECKED, 1u8);
    }
    if (6..=7).contains(&mode) {
        mode -= 5;
        e.set_global(TEST_BASE_OBJECTS_CHECKED, 1u8);
        e.call(0x005a_8040, &args![this, TEST_CALLBACK]);
    }
    let handler: u32 = e.global(DATA_HANDLER);
    if mode == -1 {
        e.set(this, TES::bRunningCellTests, false);
        e.call(MESSAGE_HANDLER_INC_DISABLE_WARNING_COUNT, &args![0u32]);
        e.set(this, TES::pTACRegionFilter, Ptr::new(0));
    } else if mode != 0 {
        e.set_global(TEST_MODE, mode as u32);
        e.set(this, TES::bRunningCellTests, true);
        e.call(MESSAGE_HANDLER_INC_DISABLE_WARNING_COUNT, &args![1u32]);
        let output_file: u32 = e.global(TEST_OUTPUT_FILE);
        e.call(DELETE_FILE, &args![output_file]);
        if e.global::<u8>(TEST_BASE_OBJECTS_CHECKED) == 0 {
            e.call(DEBUG_PRINT, &args![TEST_TEXT_BASE_OBJECT_MODELS]);
            e.call(DATA_HANDLER_CHECK_MODELS, &args![handler, 0u32]);
            e.call(DEBUG_PRINT, &args![TEST_TEXT_BASE_OBJECT_ICONS]);
            e.call(DATA_HANDLER_CHECK_ICONS, &args![handler]);
            e.set_global(TEST_BASE_OBJECTS_CHECKED, 1u8);
        }
        if matches!(mode, 1 | 4 | 5 | 9)
            && e.global::<u32>(TEST_WORLD_SPACE_NODE) == 0
            && e.global::<u32>(TEST_INTERIOR_COUNT) == 0
        {
            let first = e.call(0x0046_0140, &args![handler]).u32();
            e.set_global(TEST_WORLD_SPACE_NODE, first);
            e.set_global(TEST_ENTER_WORLD_SPACE, 1u8);
            start_interior_walk(e, handler);
        } else if mode == 3 {
            let node: u32 = e.global(TEST_WORLD_SPACE_NODE);
            let current = e.get(this, TES::pWorldSpace).addr();
            if node == 0 || list_node_item(e, node) != current {
                let first = e.call(0x0046_0140, &args![handler]).u32();
                e.set_global(TEST_WORLD_SPACE_NODE, first);
                while e.global::<u32>(TEST_WORLD_SPACE_NODE) != 0 {
                    let node: u32 = e.global(TEST_WORLD_SPACE_NODE);
                    let world_space = list_node_item(e, node);
                    if world_space != 0 && world_space == e.get(this, TES::pWorldSpace).addr() {
                        break;
                    }
                    let node: u32 = e.global(TEST_WORLD_SPACE_NODE);
                    let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                    e.set_global(TEST_WORLD_SPACE_NODE, next);
                }
            }
            if e.global::<u32>(TEST_WORLD_SPACE_NODE) != 0 {
                e.set_global(TEST_ENTER_WORLD_SPACE, 1u8);
                start_interior_walk(e, handler);
            }
        } else if mode == 2 {
            if e.global::<u32>(TEST_WORLD_SPACE_NODE) != 0 {
                e.set_global(TEST_WORLD_SPACE_NODE, 0u32);
                e.set_global(TEST_ENTER_WORLD_SPACE, 0u8);
            }
            if e.global::<u32>(TEST_INTERIOR_COUNT) == 0 {
                start_interior_walk(e, handler);
            }
        }
    }
    let mut again = true;
    while again {
        again = false;
        if !e.get(this, TES::bRunningCellTests) {
            continue;
        }
        if mode == 9 {
            again = true;
        }
        let mut cell = 0u32;
        let started = e.call(CRT_CLOCK, &args![]).u32();
        let sign: i32 = e.global(TEST_INPUT_SIGN);
        e.with_stack(0x1c, |e, input| {
            let delta_x: i32 = if sign > 0 { 2 } else { -1 };
            e.mem.set_i32(input.addr() + 4, delta_x);
            e.mem.set_u32(input.addr() + 0x10, 1);
            e.call(IMPORT_SEND_INPUT, &args![1u32, input.addr(), 0x1cu32]);
        });
        let sign: i32 = e.global(TEST_INPUT_SIGN);
        e.set_global(TEST_INPUT_SIGN, sign.wrapping_neg());
        if e.global::<u8>(TEST_ENTER_WORLD_SPACE) != 0 {
            if e.global::<u32>(TEST_WORLD_SPACE_NODE) != 0 {
                let node: u32 = e.global(TEST_WORLD_SPACE_NODE);
                let mut world_space = list_node_item(e, node);
                while world_space != 0 {
                    if !test_name_differs(e, world_space) {
                        let node: u32 = e.global(TEST_WORLD_SPACE_NODE);
                        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                        e.set_global(TEST_WORLD_SPACE_NODE, next);
                        world_space = if next != 0 {
                            list_node_item(e, next)
                        } else {
                            0
                        };
                    } else {
                        break;
                    }
                }
                if world_space != 0 {
                    e.call(SET_WORLD_SPACE, &args![this, world_space]);
                    let current = e.get(this, TES::pWorldSpace).addr();
                    let low_x = world_space_bound_in_cells(e, WORLD_SPACE_MIN_X, current);
                    e.set_global(TEST_CELL_X, low_x);
                    let current = e.get(this, TES::pWorldSpace).addr();
                    let low_y = world_space_bound_in_cells(e, WORLD_SPACE_MIN_Y, current);
                    e.set_global(TEST_CELL_Y, low_y);
                    let current = e.get(this, TES::pWorldSpace).addr();
                    let high_x = world_space_bound_in_cells(e, WORLD_SPACE_MAX_X, current);
                    let current = e.get(this, TES::pWorldSpace).addr();
                    let high_y = world_space_bound_in_cells(e, WORLD_SPACE_MAX_Y, current);
                    let current = e.get(this, TES::pWorldSpace).addr();
                    let name = e.vcall(current, FORM_SLOT_NAME, &args![]).u32();
                    e.call(
                        DEBUG_PRINT,
                        &args![TEST_TEXT_WORLD_SPACE, name, low_x, low_y, high_x, high_y],
                    );
                }
            }
            e.set_global(TEST_ENTER_WORLD_SPACE, 0u8);
        }
        let mut found = false;
        let mut finished = false;
        while !found && e.global::<u8>(TEST_ENTER_WORLD_SPACE) == 0 && !finished {
            if e.global::<u32>(TEST_WORLD_SPACE_NODE) != 0 {
                let world_space = e.get(this, TES::pWorldSpace).addr();
                let (x, y): (i32, i32) = (e.global(TEST_CELL_X), e.global(TEST_CELL_Y));
                cell = e
                    .call(WORLD_SPACE_LOAD_CELL, &args![world_space, x, y])
                    .u32();
                if cell != 0 {
                    typed_call!(FAMILY, 0x0045_4e70, fn_00454e70(e, this, Ptr::new(cell)));
                }
                let next_y = e.global::<i32>(TEST_CELL_Y).wrapping_add(1);
                e.set_global(TEST_CELL_Y, next_y);
                let current = e.get(this, TES::pWorldSpace).addr();
                if next_y > world_space_bound_in_cells(e, WORLD_SPACE_MAX_Y, current) {
                    let current = e.get(this, TES::pWorldSpace).addr();
                    let low_y = world_space_bound_in_cells(e, WORLD_SPACE_MIN_Y, current);
                    e.set_global(TEST_CELL_Y, low_y);
                    let next_x = e.global::<i32>(TEST_CELL_X).wrapping_add(1);
                    e.set_global(TEST_CELL_X, next_x);
                    let current = e.get(this, TES::pWorldSpace).addr();
                    if next_x > world_space_bound_in_cells(e, WORLD_SPACE_MAX_X, current) {
                        let node: u32 = e.global(TEST_WORLD_SPACE_NODE);
                        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                        e.set_global(TEST_WORLD_SPACE_NODE, next);
                        if next != 0 {
                            e.set_global(TEST_ENTER_WORLD_SPACE, 1u8);
                        }
                    }
                }
            } else {
                if e.global::<u32>(TEST_INTERIOR_INDEX) == 0 {
                    e.call(DEBUG_PRINT, &args![TEST_TEXT_INTERIORS]);
                }
                let index: u32 = e.global(TEST_INTERIOR_INDEX);
                cell = e
                    .call(DATA_HANDLER_GET_INTERIOR, &args![handler, index])
                    .u32();
                e.set_global(TEST_INTERIOR_INDEX, index.wrapping_add(1));
                while cell != 0 {
                    if test_name_differs(e, cell) {
                        break;
                    }
                    let index: u32 = e.global(TEST_INTERIOR_INDEX);
                    cell = e
                        .call(DATA_HANDLER_GET_INTERIOR, &args![handler, index])
                        .u32();
                    e.set_global(TEST_INTERIOR_INDEX, index.wrapping_add(1));
                }
                if cell == 0 {
                    finished = true;
                }
            }
            if cell != 0
                && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, cell))
                && e.call(CELL_GET_FIRST_REFR, &args![cell]).u32() != 0
            {
                found = true;
            }
        }
        if cell != 0 && found {
            let regions = e.call(CELL_GET_REGION_LIST, &args![cell, 1u32]).u32();
            if !e.get(this, TES::pTACRegionFilter).is_null()
                && (regions == 0
                    || !e
                        .call(
                            REGION_LIST_CONTAINS,
                            &args![regions + 4, this.addr() + TES::pTACRegionFilter.off],
                        )
                        .bool())
            {
                found = false;
            }
        } else if e.global::<u8>(TEST_ENTER_WORLD_SPACE) != 0 {
            let player: u32 = e.global(PLAYER_CHARACTER);
            let player_world_space = e.call(REFERENCE_GET_WORLD_SPACE, &args![player]).u32();
            if player_world_space != e.get(this, TES::pWorldSpace).addr() {
                again = true;
            }
        }
        if found {
            test_visit_cell(e, this, cell, started);
        }
        if e.global::<u32>(TEST_INTERIOR_INDEX) >= e.global::<u32>(TEST_INTERIOR_COUNT) {
            e.set_global(TEST_INTERIOR_COUNT, 0u32);
            e.set(this, TES::bRunningCellTests, false);
            e.call(MESSAGE_HANDLER_INC_DISABLE_WARNING_COUNT, &args![0u32]);
            e.set(this, TES::pTACRegionFilter, Ptr::new(0));
        }
    }
}

/// What `TestAllCells` does to begin walking the interior cells.
fn start_interior_walk(e: &mut Engine, handler: u32) {
    e.call(DATA_HANDLER_PREPARE_INTERIORS, &args![handler]);
    let count = e.call(DATA_HANDLER_INTERIOR_COUNT, &args![handler]).u32();
    e.set_global(TEST_INTERIOR_COUNT, count);
    e.set_global(TEST_INTERIOR_INDEX, 0u32);
}

/// The part of `TestAllCells` that runs for one chosen `cell`.
fn test_visit_cell(e: &mut Engine, this: Ptr<TES>, cell: u32, started: u32) {
    let ten: f32 = e.global(TEST_FLOAT_TEN);
    e.call(TIME_OBJECT_ADVANCE, &args![CALENDAR, ten]);
    let position = e.mem.alloc(12);
    for word in 0..3u32 {
        let value: u32 = e.global(NI_POINT3_ZERO + 4 * word);
        e.mem.set_u32(position + 4 * word, value);
    }
    let interior = e.call(0x0042_5fd0, &args![cell]).bool();
    if !interior {
        let half_cell: f64 = e.global(TEST_DOUBLE_HALF_CELL);
        let y_corner = e.call(CELL_GET_DATA_Y, &args![cell]).i32().wrapping_shl(12);
        let y = native::to_float(y_corner as f64 + half_cell);
        let x_corner = e.call(CELL_GET_DATA_X, &args![cell]).i32().wrapping_shl(12);
        let x = native::to_float(x_corner as f64 + half_cell);
        let scratch = e.mem.alloc(12);
        let made = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, scratch, x, y, 0.0f32)
        );
        for word in 0..3u32 {
            let value = e.mem.u32(made + 4 * word);
            e.mem.set_u32(position + 4 * word, value);
        }
        e.mem.free(scratch);
    }
    if interior {
        e.call(CELL_LOAD_ALL_TEMP_DATA, &args![cell]);
        let rotation = e.mem.alloc(12);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        e.call(
            CELL_GET_COC_PLACEMENT_INFO,
            &args![cell, position, rotation],
        );
        typed_call!(
            FAMILY,
            0x0045_3dc0,
            fn_00453dc0(e, this, Ptr::new(cell), Ptr::new(position))
        );
        e.mem.free(rotation);
    } else {
        let height = e.mem.alloc(4);
        if e.call(GET_INTERIOR_CELL, &args![this]).u32() != 0 {
            typed_call!(
                FAMILY,
                0x0045_4450,
                fn_00454450(e, this, Ptr::new(position))
            );
        } else {
            typed_call!(
                FAMILY,
                0x0045_2580,
                tes_update_current_grid_cell(e, this, Ptr::new(position), 0)
            );
        }
        let land = e.call(CELL_GET_LAND, &args![cell]).u32();
        e.call(LAND_GET_LAND_HEIGHT, &args![land, position, height]);
        let value = e.mem.f32(height);
        let zero: f64 = e.global(TEST_DOUBLE_ZERO);
        if value as f64 >= zero {
            e.mem.set_f32(position + 8, value);
        }
        e.mem.free(height);
    }
    let size = 0x34u32;
    let block = e.call(OPERATOR_NEW, &args![size]).u32();
    let request = if block != 0 {
        e.call(POSITION_REQUEST_CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    for word in 0..3u32 {
        let value = e.mem.u32(position + 4 * word);
        e.mem.set_u32(request + 8 + 4 * word, value);
    }
    let player: u32 = e.global(PLAYER_CHARACTER);
    let rotation = e.call(PLAYER_ROTATION_GETTER, &args![player]).u32();
    for word in 0..3u32 {
        let value = e.mem.u32(rotation + 4 * word);
        e.mem.set_u32(request + 0x14 + 4 * word, value);
    }
    e.mem.set_u8(request + 0x20, 1);
    if e.call(0x0042_5fd0, &args![cell]).bool() {
        e.mem.set_u32(request + 4, cell);
    } else {
        let world_space = e.call(0x0054_ddd0, &args![cell]).u32();
        e.mem.set_u32(request, world_space);
    }
    let player: u32 = e.global(PLAYER_CHARACTER);
    e.call(PLAYER_REQUEST_POSITION, &args![player, request]);
    let player: u32 = e.global(PLAYER_CHARACTER);
    e.call(PLAYER_HANDLE_POSITION_REQUEST, &args![player]);
    let io_manager: u32 = e.global(IO_MANAGER);
    e.call(IO_MANAGER_LOAD_QUEUED_PRIORITY, &args![io_manager]);
    let finished = e.call(CRT_CLOCK, &args![]).u32();
    let thousand: f64 = e.global(TEST_DOUBLE_THOUSAND);
    let elapsed = native::to_float(finished.wrapping_sub(started) as i32 as f64 / thousand);
    let scope = e.mem.alloc(12);
    e.call(FRAME_SCOPE_BEGIN, &args![scope, 1u32, 1u32, 1u32]);
    let tes = tes_singleton(e);
    e.call(TES_PURGE_UNUSED, &args![tes, 1u32, 0u32]);
    let released = e.mem.u8(scope + 5);
    e.call(FRAME_SCOPE_RELEASE, &args![released]);
    e.call(FRAME_SCOPE_END, &args![scope]);
    e.mem.free(scope);
    if e.global::<u8>(TEST_LOGGING) != 0 {
        test_print_cell(e, cell, elapsed);
    }
    let callback = e.get(this, TES::pfnTACCallbackFunc).addr();
    if callback != 0 {
        let data = e.get(this, TES::pTACCallbackData).addr();
        e.call(callback, &args![cell, data]);
    }
    let mode: u32 = e.global(TEST_MODE);
    if mode == 4 || mode == 5 {
        let save_load: u32 = e.global(SAVE_LOAD_GAME);
        let mode: u32 = e.global(TEST_MODE);
        e.call(SAVE_LOAD_GAME_TEST_ALL_CELLS, &args![save_load, mode]);
    }
    e.mem.free(position);
}

/// The logging block of `TestAllCells`.
fn test_print_cell(e: &mut Engine, cell: u32, elapsed: f32) {
    let total_time = e.mem.alloc(4);
    let second_value = e.mem.alloc(4);
    let m_number = e.mem.alloc(12);
    e.mem.set_f32(total_time, 0.0);
    e.mem.set_u32(second_value, 0);
    e.call(STRING_ARRAY_CONSTRUCT, &args![m_number]);
    e.call(
        SCENE_INFO_TOTALS,
        &args![total_time, second_value, 1u32, 1u32],
    );
    let second_word = e.mem.u32(second_value);
    e.call(
        SCENE_INFO_BUILD_M_NUMBER,
        &args![second_word, m_number, 0u32],
    );
    let mut portals = false;
    let holder = e.call(CELL_GET_ACTOR_HOLDER, &args![cell]).u32();
    if holder != 0 {
        let field = e.call(ACTOR_HOLDER_GET_FIELD_20, &args![holder]).u32();
        if !e.call(FIELD_IS_EMPTY, &args![field]).bool() {
            portals = true;
        }
    }
    let mut texture_total = 0u32;
    let mut texture = e.call(TEXTURE_LIST_HEAD, &args![]).u32();
    while texture != 0 {
        if e.call(TEXTURE_IS_LOADED, &args![texture]).u32() != 0 {
            let size = e.call(DEBUG_PRINT, &args![texture]).u32();
            texture_total = texture_total.wrapping_add(size);
        }
        texture = e.call(TEXTURE_LIST_NEXT, &args![texture]).u32();
    }
    let texture_megabytes = texture_total >> 20;
    let actors = e.call(ACTOR_COUNT, &args![PROCESS_LISTS]).u32();
    let total_time_value = e.mem.f32(total_time) as f64;
    let elapsed = elapsed as f64;
    if e.call(0x0042_5fd0, &args![cell]).bool() {
        let lights = e.call(CELL_GET_LIGHT_COUNT, &args![cell]).u32();
        let m_number_text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, m_number));
        let name = e.vcall(cell, FORM_SLOT_NAME, &args![]).u32();
        e.call(
            DEBUG_PRINT,
            &args![
                TEST_TEXT_INTERIOR_LINE,
                name,
                m_number_text,
                total_time_value,
                elapsed,
                lights,
                portals_text(portals),
                texture_megabytes,
                actors
            ],
        );
        let lights = e.call(CELL_GET_LIGHT_COUNT, &args![cell]).u32();
        let m_number_text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, m_number));
        let name = e.vcall(cell, FORM_SLOT_NAME, &args![]).u32();
        let output_file: u32 = e.global(TEST_OUTPUT_FILE);
        e.call(
            MESSAGE_HANDLER_OUTPUT,
            &args![
                output_file,
                TEST_TEXT_INTERIOR_ROW,
                name,
                m_number_text,
                total_time_value,
                elapsed,
                lights,
                portals_text(portals),
                texture_megabytes,
                actors
            ],
        );
    } else {
        let count = e.global::<u32>(TEST_EXTERIOR_COUNT).wrapping_add(1);
        e.set_global(TEST_EXTERIOR_COUNT, count);
        for to_file in [false, true] {
            let m_number_text =
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, m_number));
            let y = e.call(CELL_GET_DATA_Y, &args![cell]).u32();
            let x = e.call(CELL_GET_DATA_X, &args![cell]).u32();
            let name = e.vcall(cell, FORM_SLOT_NAME, &args![]).u32();
            if !to_file {
                e.call(
                    DEBUG_PRINT,
                    &args![
                        TEST_TEXT_EXTERIOR_LINE,
                        name,
                        x,
                        y,
                        m_number_text,
                        total_time_value,
                        elapsed,
                        portals_text(portals),
                        texture_megabytes,
                        actors
                    ],
                );
            } else {
                let output_file: u32 = e.global(TEST_OUTPUT_FILE);
                e.call(
                    MESSAGE_HANDLER_OUTPUT,
                    &args![
                        output_file,
                        TEST_TEXT_EXTERIOR_ROW,
                        name,
                        x,
                        y,
                        m_number_text,
                        total_time_value,
                        elapsed,
                        portals_text(portals),
                        texture_megabytes,
                        actors
                    ],
                );
            }
        }
    }
    e.call(STRING_ARRAY_DESTRUCT, &args![m_number]);
    e.mem.free(m_number);
    e.mem.free(second_value);
    e.mem.free(total_time);
}

// Typed from 00456670
/// `TES::GetFaceCount` (Xbox PDB): the number of faces under `node`.
pub fn tes_get_face_count(e: &mut Engine, _this: Ptr<TES>, node: Ptr, all: u8) -> i32 {
    if node.is_null() {
        return 0;
    }
    let mut total = 0i32;
    let mut index = 0u32;
    while index < e.call(0x0043_b480, &args![node]).u32() {
        let child = e.call(0x0043_b4a0, &args![node, index]).u32();
        e.with_stack(4, |e, holder| {
            e.call(NI_POINTER_CTOR, &args![holder, child]);
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
                let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                if e.vcall(object, 0xc, &args![]).u32() != 0 {
                    let inner = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder))
                        .into_ret();
                    let faces = typed_call!(
                        FAMILY,
                        0x0045_6670,
                        tes_get_face_count(e, _this, Ptr::new(inner.u32()), all)
                    );
                    total = total.wrapping_add(faces);
                } else {
                    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    if e.vcall(object, 0x1c, &args![]).u32() != 0 {
                        let geometry =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                        if all != 0 || !e.call(0x0045_6610, &args![geometry]).bool() {
                            let faces = typed_call!(
                                FAMILY,
                                0x0045_67b0,
                                fn_004567b0(e, Ptr::new(geometry))
                            );
                            total = total.wrapping_add(faces as i32);
                        }
                    }
                }
            }
            e.call(NI_POINTER_DTOR, &args![holder]);
        });
        index += 1;
    }
    total
}

// Typed from 004567b0
/// The 16-bit count at `+0x40` of the object the `NiPointer` at `this + 0xb8` holds.
pub fn fn_004567b0(e: &mut Engine, this: Ptr) -> u16 {
    let data = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0xb8)
    );
    typed_call!(FAMILY, 0x0045_67e0, fn_004567e0(e, Ptr::new(data)))
}

// Typed from 004567e0
/// The 16-bit word at `this + 0x40`.
pub fn fn_004567e0(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr() + 0x40)
}

// Typed from 00456800
/// `TES::RemoveTextureImage` (Xbox PDB): looks the texture `name` up in the palette and removes
/// it when only the palette and at most `extra_references` other holders keep it.
pub fn tes_remove_texture_image(
    e: &mut Engine,
    _this: Ptr<TES>,
    name: Ptr,
    extra_references: u32,
) -> bool {
    e.with_stack(4, |e, holder| {
        e.call(NI_POINTER_CTOR, &args![holder, 0u32]);
        e.call(0x00a6_1b90, &args![name, holder]);
        let mut removed = false;
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
            let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, texture));
            if count <= extra_references.wrapping_add(2) {
                let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                e.call(0x00a6_1f30, &args![texture]);
                removed = true;
            }
        }
        e.call(NI_POINTER_DTOR, &args![holder]);
        removed
    })
}

// Typed from 004568c0
/// `TES::CreateTextureImage` (Xbox PDB): makes the `NiPointer` at `out` hold the texture file
/// `name`, from the palette or a new source texture.
pub fn tes_create_texture_image(
    e: &mut Engine,
    _this: Ptr<TES>,
    name: Ptr,
    out: Ptr,
    quiet: u8,
    alternate: u8,
) {
    let mut mode = 0u32;
    let mut flags = 0xffffu32;
    e.call(0x0066_b0d0, &args![out, 0u32]);
    e.call(0x00a6_1b90, &args![name, out]);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, out)) != 0 {
        return;
    }
    e.with_stack(4, |e, holder| {
        e.call(NI_POINTER_CTOR, &args![holder, 0u32]);
        if alternate != 0 {
            mode = 6;
            flags = 2;
        }
        let found = e.call(0x0045_6a20, &args![name, 0u32, mode, flags]).u32();
        if found == 0 && quiet != 0 {
            e.call(NI_POINTER_DTOR, &args![holder]);
            return;
        }
        e.with_stack(4, |e, fixed_string| {
            let string = e.call(0x0043_8170, &args![fixed_string, name]).u32();
            let texture = e
                .call(0x00a5_fd70, &args![string, 0x011a_9598u32, 1u32, 0u32])
                .u32();
            e.call(0x0066_b0d0, &args![out, texture]);
            e.call(0x0043_81b0, &args![fixed_string]);
        });
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, out)) != 0 {
            let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, out));
            e.call(0x00a6_1c50, &args![texture, 0u32]);
        } else if quiet == 0 {
            e.call(DEBUG_PRINT, &args![0x0101_7ca8u32, name]);
        }
        e.call(NI_POINTER_DTOR, &args![holder]);
    });
}

// Typed from 00457070
/// `TES::GetCurrentCell` (Xbox PDB): the loaded interior cell; without one, the centre cell of
/// the grid, or null while either grid coordinate is `0x7fffffff`.
pub fn tes_get_current_cell(e: &mut Engine, this: Ptr<TES>) -> u32 {
    if e.call(GET_INTERIOR_CELL, &args![this]).u32() != 0 {
        return e.call(GET_INTERIOR_CELL, &args![this]).u32();
    }
    if e.get(this, TES::iCurrentGridX) == 0x7fff_ffff
        || e.get(this, TES::iCurrentGridY) == 0x7fff_ffff
    {
        return 0;
    }
    let x = e.get(this, TES::iCurrentGridX);
    let y = e.get(this, TES::iCurrentGridY);
    e.call(0x0045_1900, &args![this, x, y]).u32()
}

// Typed from 004570d0
/// Asks the cells of the loaded area (`00553bf0(cell, a, b, c, d)`): the interior cell alone, or
/// every non-empty cell of the grid. True when any answered true.
pub fn fn_004570d0(
    e: &mut Engine,
    this: Ptr<TES>,
    target: Ptr,
    second: u32,
    third: u32,
    fourth: f32,
) -> u8 {
    let mut result = 0;
    if target.is_null() {
        return 0;
    }
    let tes = tes_singleton(e);
    if e.call(GET_INTERIOR_CELL, &args![tes]).u32() != 0 {
        let interior = e.call(GET_INTERIOR_CELL, &args![tes]).u32();
        return e
            .call(0x0055_3bf0, &args![interior, target, second, third, fourth])
            .u8();
    }
    let mut x = 0u32;
    while x < setting_uint(e, SETTING_GRIDS_TO_LOAD) {
        let mut y = 0u32;
        while y < setting_uint(e, SETTING_GRIDS_TO_LOAD) {
            let grid_cells = e.get(this, TES::pGridCellA);
            let slot = e.call(GRID_CELL_ARRAY_GET, &args![grid_cells, x, y]).u32();
            let cell = e.mem.u32(slot);
            if cell != 0
                && e.call(0x0055_3bf0, &args![cell, target, second, third, fourth])
                    .bool()
            {
                result = 1;
            }
            y += 1;
        }
        x += 1;
    }
    result
}

// Typed from 004571c0
/// Like `004570d0` with one more byte argument and `00553d00` on the cells, after a preparation
/// of `target`.
pub fn fn_004571c0(
    e: &mut Engine,
    this: Ptr<TES>,
    target: Ptr,
    second: u32,
    third: u32,
    fourth: f32,
    flag: u8,
) -> bool {
    let mut result = false;
    if target.is_null() || flag == 0 {
        return false;
    }
    e.call(0x0070_5fc0, &args![target, 0u32]);
    e.call(
        0x00e9_8e20,
        &args![target, NI_POINT3_ZERO, NI_POINT3_ZERO, 0u32],
    );
    let tes = tes_singleton(e);
    if e.call(GET_INTERIOR_CELL, &args![tes]).u32() != 0 {
        let interior = e.call(GET_INTERIOR_CELL, &args![tes]).u32();
        return e
            .call(
                0x0055_3d00,
                &args![interior, target, second, third, fourth, flag],
            )
            .bool();
    }
    let mut x = 0u32;
    while x < setting_uint(e, SETTING_GRIDS_TO_LOAD) {
        let mut y = 0u32;
        while y < setting_uint(e, SETTING_GRIDS_TO_LOAD) {
            let grid_cells = e.get(this, TES::pGridCellA);
            let slot = e.call(GRID_CELL_ARRAY_GET, &args![grid_cells, x, y]).u32();
            let cell = e.mem.u32(slot);
            if cell != 0
                && e.call(
                    0x0055_3d00,
                    &args![cell, target, second, third, fourth, flag],
                )
                .bool()
            {
                result = true;
            }
            y += 1;
        }
        x += 1;
    }
    result
}

/// The rounding fix of the position code: `rounded` (from `00406d90`) is moved one down when it
/// is a multiple of 4096 and the exact `value` is below it.
fn adjust_rounded_position(rounded: i32, value: f32) -> i32 {
    let mut remainder = (rounded as u32) & 0x8000_0fff;
    if (remainder as i32) < 0 {
        remainder = (remainder.wrapping_sub(1) | 0xffff_f000).wrapping_add(1);
    }
    if remainder == 0 && (value as f64) < rounded as f64 {
        rounded.wrapping_sub(1)
    } else {
        rounded
    }
}

/// The adjusted x and y of the position `pos` (two floats), both rounded before either is
/// adjusted.
fn rounded_position(e: &mut Engine, pos: Ptr) -> (i32, i32) {
    let x_value = e.mem.f32(pos.addr());
    let rounded_x = e.call(FLOAT_TO_INT_ROUNDED, &args![x_value]).i32();
    let y_value = e.mem.f32(pos.addr() + 4);
    let rounded_y = e.call(FLOAT_TO_INT_ROUNDED, &args![y_value]).i32();
    let x_value = e.mem.f32(pos.addr());
    let y_value = e.mem.f32(pos.addr() + 4);
    (
        adjust_rounded_position(rounded_x, x_value),
        adjust_rounded_position(rounded_y, y_value),
    )
}

/// The loaded cell under the position `pos` (two floats), or 0.
fn loaded_cell_at(e: &mut Engine, this: Ptr<TES>, pos: Ptr) -> u32 {
    let (x, y) = rounded_position(e, pos);
    let cell = e.call(0x0045_1900, &args![this, x >> 12, y >> 12]).u32();
    let tes = tes_singleton(e);
    if cell != 0
        && typed_call!(
            FAMILY,
            0x0045_11e0,
            super::attach::is_cell_loaded(e, tes, cell, 0)
        )
    {
        cell
    } else {
        0
    }
}

// Typed from 004572e0
/// The land height at `pos` (two floats): `*out` is the "no height" float, and a loaded cell's
/// land answers the height.
pub fn fn_004572e0(e: &mut Engine, this: Ptr<TES>, pos: Ptr, out: Ptr) -> bool {
    let (x, y) = rounded_position(e, pos);
    let no_height: f32 = e.global(0x0101_7824);
    e.mem.set_f32(out.addr(), no_height);
    let cell = e.call(0x0045_1900, &args![this, x >> 12, y >> 12]).u32();
    let tes = tes_singleton(e);
    if cell != 0
        && typed_call!(
            FAMILY,
            0x0045_11e0,
            super::attach::is_cell_loaded(e, tes, cell, 0)
        )
    {
        let land = e.call(CELL_GET_LAND, &args![cell]).u32();
        e.call(LAND_GET_LAND_HEIGHT, &args![land, pos, out]).bool()
    } else {
        false
    }
}

// Typed from 004573f0
/// Like `004572e0` for another `TESObjectLAND` query (`0053d2e0(land, pos, out, third)`).
pub fn fn_004573f0(e: &mut Engine, this: Ptr<TES>, pos: Ptr, out: Ptr, third: u32) -> bool {
    let (x, y) = rounded_position(e, pos);
    for word in 0..3u32 {
        let value: u32 = e.global(NI_POINT3_ZERO + 4 * word);
        e.mem.set_u32(out.addr() + 4 * word, value);
    }
    e.mem.set_f32(out.addr() + 8, 1.0);
    let cell = e.call(0x0045_1900, &args![this, x >> 12, y >> 12]).u32();
    let tes = tes_singleton(e);
    if cell != 0
        && typed_call!(
            FAMILY,
            0x0045_11e0,
            super::attach::is_cell_loaded(e, tes, cell, 0)
        )
    {
        let land = e.call(CELL_GET_LAND, &args![cell]).u32();
        e.call(0x0053_d2e0, &args![land, pos, out, third]).bool()
    } else {
        false
    }
}

// Typed from 00457520
/// Like `004572e0` for a `TESObjectLAND` query with one output (`0053f570(land, pos, out)`).
pub fn fn_00457520(e: &mut Engine, this: Ptr<TES>, pos: Ptr, third: u32) -> u8 {
    let cell = loaded_cell_at(e, this, pos);
    if cell != 0 {
        let land = e.call(CELL_GET_LAND, &args![cell]).u32();
        e.call(0x0053_f570, &args![land, pos, third]).u8()
    } else {
        0
    }
}

// Typed from 00457620
/// Like `004572e0` for a `TESObjectLAND` query (`0053f0e0(land, pos)`) whose whole `eax` answer
/// is returned; 0 when the cell under `pos` is not loaded.
pub fn fn_00457620(e: &mut Engine, this: Ptr<TES>, pos: Ptr) -> u32 {
    let cell = loaded_cell_at(e, this, pos);
    if cell != 0 {
        let land = e.call(CELL_GET_LAND, &args![cell]).u32();
        e.call(0x0053_f0e0, &args![land, pos]).u32()
    } else {
        0
    }
}

// Typed from 00457720
/// The land query `0053a5e0` at `pos` (two floats), cached by the x of its 128-unit column.
pub fn fn_00457720(e: &mut Engine, this: Ptr<TES>, pos: Ptr) -> u32 {
    let mut result = 0u32;
    let (x, y) = rounded_position(e, pos);
    let column_x = rounded_down_to_128(x);
    let column_y = rounded_down_to_128(y);
    if column_x == e.global::<i32>(CACHED_LAND_COLUMN_X) {
        result = e.global(CACHED_LAND_ANSWER);
    } else {
        let cell = e.call(0x0045_1900, &args![this, x >> 12, y >> 12]).u32();
        if cell != 0 {
            let land = e.call(CELL_GET_LAND, &args![cell]).u32();
            result = e.call(0x0053_a5e0, &args![land, pos]).u32();
            if result != 0 {
                e.set_global(CACHED_LAND_ANSWER, result);
                e.set_global(CACHED_LAND_COLUMN_X, column_x);
                e.set_global(CACHED_LAND_COLUMN_Y, column_y);
            }
        }
    }
    result
}

/// `value` minus its remainder by 128 (the remainder has the sign of the value).
fn rounded_down_to_128(value: i32) -> i32 {
    let mut remainder = (value as u32) & 0x8000_007f;
    if (remainder as i32) < 0 {
        remainder = (remainder.wrapping_sub(1) | 0xffff_ff80).wrapping_add(1);
    }
    value.wrapping_sub(remainder as i32)
}

// Typed from 00457880
/// The byte at `+0x1c` of what `00457720` finds at `pos` (`00541570`); 2 when it finds nothing.
pub fn fn_00457880(e: &mut Engine, this: Ptr<TES>, pos: Ptr) -> u32 {
    let mut result = 2u32;
    let found = typed_call!(FAMILY, 0x0045_7720, fn_00457720(e, this, pos));
    if found != 0 {
        result = e.call(0x0054_1570, &args![found]).u32();
    }
    result
}

// Typed from 004578c0
/// `this -= other` on three floats (a `NiPoint3`); returns `this`.
pub fn fn_004578c0(e: &mut Engine, this: Ptr<NiPoint3>, other: Ptr<NiPoint3>) -> Ptr<NiPoint3> {
    let x = e.get(this, NiPoint3::x) as f64 - e.get(other, NiPoint3::x) as f64;
    e.set(this, NiPoint3::x, native::to_float(x));
    let y = e.get(this, NiPoint3::y) as f64 - e.get(other, NiPoint3::y) as f64;
    e.set(this, NiPoint3::y, native::to_float(y));
    let z = e.get(this, NiPoint3::z) as f64 - e.get(other, NiPoint3::z) as f64;
    e.set(this, NiPoint3::z, native::to_float(z));
    this
}

// Typed from 00457910
/// `NiPoint3::UnitizeGetLength` (Xbox PDB): scales `this` to length 1 and returns its old length.
pub fn ni_point3_unitize_get_length(e: &mut Engine, this: Ptr<NiPoint3>) -> f32 {
    let length = native::to_float(e.call(0x0045_7990, &args![this]).f64());
    let threshold: f64 = e.global(0x0101_7cf8);
    if length as f64 > threshold {
        let inverse = native::to_float(1.0 / length as f64);
        let x = e.get(this, NiPoint3::x) as f64 * inverse as f64;
        e.set(this, NiPoint3::x, native::to_float(x));
        let y = e.get(this, NiPoint3::y) as f64 * inverse as f64;
        e.set(this, NiPoint3::y, native::to_float(y));
        let z = e.get(this, NiPoint3::z) as f64 * inverse as f64;
        e.set(this, NiPoint3::z, native::to_float(z));
        length
    } else {
        e.set(this, NiPoint3::x, 0.0);
        e.set(this, NiPoint3::y, 0.0);
        e.set(this, NiPoint3::z, 0.0);
        0.0
    }
}
