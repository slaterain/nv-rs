//! The second part of the `fallout shared/tes` unit (`tes_p2.rs`), the batch cell-025
//! (`00457a00` to `00459100`): the geometry-copy helpers and `TES::InitModelsToLoad`, the
//! loading-menu glue, `TES::SetWorldSpace`, the pick code (`TES::Pick`, `Pick_ov2`, `PickNI` and
//! its SSE vector helpers), the `TES::DeadCount` list with its save size, the debug temp node and
//! the small accessors around them.
//!
//! **Native.** Each function is the translation's order of work, with the small getters it calls
//! read in place and every call that does work kept at its address. This family runs on both
//! threads (`Threads::Both`): the SSE vector helpers stay `f32` (what those instructions compute),
//! and the one x87 product is rounded as the translation rounds it (a `double` product stored as a
//! `float`).

use super::tes::TES;
use super::FAMILY;
use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

// The globals, settings and singletons these functions read.
const LOADING_MENU: u32 = 0x011d_a0c0;
const HUD_MAIN_MENU: u32 = 0x011d_96c0;
const LOADING_MENU_DEADLINE: u32 = 0x011c_3efc;
const SETTING_SHOW_LOADING_AREA_MESSAGE: u32 = 0x011c_3dbc;
const SETTING_PREEMPTIVELY_UNLOAD_CELLS: u32 = 0x011c_3d40;
const SETTING_GRIDS_TO_LOAD: u32 = 0x011c_63cc;
const SETTING_VALUE_ADDRESS_INT: u32 = 0x0043_d4d0;
const SETTING_VALUE_ADDRESS_BYTE: u32 = 0x0040_8d60;
const HAVOK_SCALE: u32 = 0x011c_3d18;
const PICK_EPSILON: u32 = 0x0101_7d00;
const ABS_MASK: u32 = 0x0101_7d10;
const WORLD_SPACE_FLAG: u32 = 0x011a_d80c;
const TES_OBJECT: u32 = 0x011d_ea10;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const TES_CPP_PATH: u32 = 0x0101_7874;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const CELL_PRIORITY_LAST_CELL: u32 = 0x011c_3f04;
const CELL_PRIORITY_VALUE: u32 = 0x011c_3f00;
const SETTING_SAVE_SIZE_LOG: u32 = 0x011d_e4e8;

// Callees, by address.
const NI_POINTER_CTOR: u32 = 0x0063_3c90;
const NI_POINTER_DTOR: u32 = 0x0045_cec0;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const VECTOR_COPY: u32 = 0x004a_3c90;
const FORM_GET_TYPE: u32 = 0x0040_1170;
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
const GET_INTERIOR_CELL: u32 = 0x005f_36f0;
const GET_WORLD_SPACE: u32 = 0x004f_d3e0;
const GRID_CELL_ARRAY_GET: u32 = 0x004b_a490;
const GRID_CELL_ARRAY_GET_ATTACHED: u32 = 0x004b_a5a0;
const WORLD_SPACE_LOAD_CELL: u32 = 0x0058_5b30;
const DATA_HANDLER_CREATE_CELL: u32 = 0x0046_1c20;
const CELL_PICK: u32 = 0x0055_3ee0;
const TICK_COUNT: u32 = 0x0045_7fe0;
const LOADING_MENU_VISIBLE: u32 = 0x0070_5e80;
const LOADING_MENU_CREATE: u32 = 0x0070_5e00;
const LOADING_MENU_CLOSE: u32 = 0x0070_5e30;
const HUD_MODE_SET: u32 = 0x0077_1700;
const SKY_SET: u32 = 0x0063_e010;
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const END_SOUNDS_OF_TYPE: u32 = 0x00ad_8780;
const GET_CELL_OF_FORM: u32 = 0x008d_6f30;
const MENU_STATE_OBJECT: u32 = 0x00af_f100;
const FORM_SLOT_NAME: u32 = 0x130;
const SHAPE_DATA: u32 = 0x0054_95f0;
const CREATE_DEEP_COPY: u32 = 0x00a5_d510;
const NI_OBJECT_CLONE: u32 = 0x00a5_d2c0;
const CHILD_COUNT: u32 = 0x0043_b480;
const CHILD_AT: u32 = 0x0043_b4a0;
const ZERO_VECTOR: u32 = 0x0045_8b20;
const NI_PICK_CTOR: u32 = 0x00e9_8f20;
const NI_PICK_DTOR: u32 = 0x00e9_8fa0;
const NI_PICK_TARGET: u32 = 0x0070_5fc0;
const NI_PICK_PICK: u32 = 0x00e9_8e20;
const NI_PICK_RESULTS: u32 = 0x0050_0940;
const NI_PICK_RESULT_AT: u32 = 0x0096_8670;
const VECTOR_SUBTRACT: u32 = 0x0043_9ef0;
const NI_NODE_CTOR: u32 = 0x00a5_ecb0;
const NI_NODE_DTOR: u32 = 0x00a5_e930;
const NI_AV_OBJECT_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const TES_DEBUG_PARENT: u32 = 0x0096_11e0;
const NI_OPERATOR_NEW: u32 = 0x00aa_13e0;
const NI_OPERATOR_DELETE: u32 = 0x00aa_1460;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const LIST_ADD_HEAD: u32 = 0x005a_e3d0;
const BS_TEMP_NODE_VTABLE: u32 = 0x0101_7d24;
const BS_TEMP_NODE_RTTI: u32 = 0x0120_2e00;
const SAVE_LIST_HEAD: u32 = 0x0050_d100;
const LIST_COUNT: u32 = 0x005a_e380;
const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
const SAVE_VERSION: u32 = 0x008d_f040;
const FORM_LOOKUP: u32 = 0x0048_39c0;
const CELL_GET_DATA_X: u32 = 0x0054_4c30;
const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
const FLOAT_TO_INT_ROUNDED: u32 = 0x0040_6d90;
const ABSOLUTE_VALUE: u32 = 0x00ec_7d40;
const SCOPE_GUARD_CTOR: u32 = 0x0040_4eb0;
const SCOPE_GUARD_DTOR: u32 = 0x0040_4ee0;
const CREATE_TEXTURE_IMAGE: u32 = 0x0045_68c0;
const WATER_SYSTEM_GETTER: u32 = 0x0070_ec90;
const WATER_SYSTEM_SET_TEXTURE: u32 = 0x0052_d3b0;

/// Reads `uGridsToLoad`, one call per use as the code does.
fn grids_to_load(e: &mut Engine) -> u32 {
    let value = e
        .call(SETTING_VALUE_ADDRESS_INT, &args![SETTING_GRIDS_TO_LOAD])
        .u32();
    e.mem.u32(value)
}

/// Reads an INI setting's value as a byte.
fn setting_byte(e: &mut Engine, setting: u32) -> u8 {
    let value = e.call(SETTING_VALUE_ADDRESS_BYTE, &args![setting]).u32();
    e.mem.u8(value)
}

/// The stored pointer of a `NiPointer` (`00559450`).
fn ni_pointer_get(e: &mut Engine, cell: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cell))
}

/// The first word of a list node (`006815c0` answers the node).
fn list_node_item(e: &mut Engine, node: u32) -> u32 {
    let address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(address)
}

// Typed from 00457a00
/// `MakeNewGeomData` (Xbox PDB): gives a scene-graph node its own copy of its geometry data. For a
/// node whose slot `0x18` returns a geometry, the `NiPointer` at its `+0xB8` is read; when the
/// pointed-to object's word at `+0xE` has none of the bits `0x7000` and its word at `+0x20` says
/// it has a form, the object is deep-copied and the copy installed through the geometry's slot
/// `0xE4`; otherwise the original is installed. For any other node, every child of its slot `0xC`
/// is processed the same way, last to first.
pub fn make_new_geom_data(e: &mut Engine, node: Ptr) {
    e.with_stack(4, |e, copy| {
        e.call(NI_POINTER_CTOR, &args![copy, 0u32]);
        if !node.is_null() {
            let geometry = e.vcall(node.addr(), 0x18, &[]).u32();
            if geometry != 0 {
                let shape = e.call(SHAPE_DATA, &args![geometry]).u32();
                e.with_stack(4, |e, held| {
                    e.call(NI_POINTER_CTOR, &args![held, shape]);
                    if ni_pointer_get(e, held) != 0 {
                        let object = ni_pointer_get(e, held);
                        let mut copied = false;
                        if typed_call!(FAMILY, 0x0045_7b80, fn_00457b80(e, Ptr::new(object))) == 0 {
                            let object = ni_pointer_get(e, held);
                            if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, object))
                                != 0
                            {
                                let object = ni_pointer_get(e, held);
                                e.call(CREATE_DEEP_COPY, &args![object, copy]);
                                let new_object = ni_pointer_get(e, copy);
                                e.call(NI_POINTER_ASSIGN, &args![held, new_object]);
                                let installed = ni_pointer_get(e, held);
                                e.vcall(geometry, 0xe4, &args![installed]);
                                copied = true;
                            }
                        }
                        if !copied {
                            let installed = ni_pointer_get(e, held);
                            e.vcall(geometry, 0xe4, &args![installed]);
                        }
                    }
                    e.call(NI_POINTER_DTOR, &args![held]);
                });
            } else {
                let children = e.vcall(node.addr(), 0xc, &[]).u32();
                if children != 0 {
                    let mut count = e.call(CHILD_COUNT, &args![children]).u32();
                    while count != 0 {
                        count -= 1;
                        let child = e.call(CHILD_AT, &args![children, count]).u32();
                        typed_call!(FAMILY, 0x0045_7a00, make_new_geom_data(e, Ptr::new(child)));
                    }
                }
            }
        }
        e.call(NI_POINTER_DTOR, &args![copy]);
    });
}

// Typed from 00457b80
/// The word at `+0xE` of the object, masked with `0x7000`.
pub fn fn_00457b80(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr() + 0xe) & 0x7000
}

// Typed from 00457ba0
/// `TES::CreateDeepCopySameTextures` (Xbox PDB): for a non-null `node`, clones it (`00a5d2c0`)
/// and runs [`make_new_geom_data`] on the clone; returns the clone (null for a null node).
pub fn tes_create_deep_copy_same_textures(
    e: &mut Engine,
    _this: Ptr<TES>,
    node: Ptr,
    clone_argument: u32,
) -> Ptr {
    let mut copy = Ptr::NULL;
    if !node.is_null() {
        copy = e.call(NI_OBJECT_CLONE, &args![node, clone_argument]).ptr();
        typed_call!(FAMILY, 0x0045_7a00, make_new_geom_data(e, copy));
    }
    copy
}

// Typed from 00457be0
/// `TES::InitModelsToLoad` (Xbox PDB): walks the `uGridsToLoad` x `uGridsToLoad` square of cells
/// around the current grid position. A cell is visited when `mode` is 0 and the grid array has no
/// attached cell there, when `mode` is 1 and the grid array has no cell there, or for any other
/// `mode`. For each visited cell, with a world space present, the world space's `LoadCell` (or,
/// when it gives none, the data handler's cell creation) gives a cell; if `00450fb0` is false for
/// it, `00454400` is run and its result counted. When anything was counted, [`fn_00457d70`] runs
/// with (show, world space, 0).
pub fn tes_init_models_to_load(e: &mut Engine, this: Ptr<TES>, mode: u32) {
    let mut counted = 0u32;
    let half = grids_to_load(e) >> 1;
    let first_x = e.get(this, TES::iCurrentGridX).wrapping_sub(half as i32);
    let half = grids_to_load(e) >> 1;
    let first_y = e.get(this, TES::iCurrentGridY).wrapping_sub(half as i32);
    let grid_array = e.get(this, TES::pGridCellA);

    let mut x = 0u32;
    while x < grids_to_load(e) {
        let mut y = 0u32;
        while y < grids_to_load(e) {
            let skip = match mode {
                0 => e
                    .call(GRID_CELL_ARRAY_GET_ATTACHED, &args![grid_array, x, y])
                    .bool(),
                1 => e.call(GRID_CELL_ARRAY_GET, &args![grid_array, x, y]).u32() != 0,
                _ => false,
            };
            if !skip && e.call(GET_WORLD_SPACE, &args![this]).u32() != 0 {
                let cell_x = first_x.wrapping_add(x as i32);
                let cell_y = first_y.wrapping_add(y as i32);
                let world_space = e.get(this, TES::pWorldSpace);
                let mut cell = e
                    .call(WORLD_SPACE_LOAD_CELL, &args![world_space, cell_x, cell_y])
                    .u32();
                if cell == 0 {
                    let world_space = e.call(GET_WORLD_SPACE, &args![this]).u32();
                    let data_handler: u32 = e.global(DATA_HANDLER);
                    cell = e
                        .call(
                            DATA_HANDLER_CREATE_CELL,
                            &args![data_handler, cell_x, cell_y, world_space, 1u32],
                        )
                        .u32();
                }
                if cell != 0 && !e.call(0x0045_0fb0, &args![cell]).bool() {
                    counted = counted.wrapping_add(e.call(0x0045_4400, &args![cell]).u32());
                }
            }
            y += 1;
        }
        x += 1;
    }
    if counted != 0 {
        let world_space = e.get(this, TES::pWorldSpace);
        typed_call!(FAMILY, 0x0045_7d70, fn_00457d70(e, this, 1, world_space, 0));
    }
}

// Typed from 00457d70
/// Shows (`show` != 0) or hides the loading menu. Returns true only when it started showing it.
///
/// Hiding: the menu is closed (deadline cleared, menu bit 10 cleared, `Interface::CloseLoadingMenu`,
/// and the HUD main menu mode set to 2 unless it is already `0x18`) when bit 10 is clear, or when it
/// is set and `force_close` is; otherwise a deadline five seconds from now is set the first time,
/// and the menu is closed once the tick count passes it.
///
/// Showing: if the loading menu is visible and bit 3 is clear, only [`fn_00458180`] runs (with
/// `form`). Otherwise, unless `00451530` says no, the sky is told, all sounds of type `0x14` end,
/// and for a `form` the game looks up a world space through its type (`0x39`: a cell, replaced by
/// its world space unless it is an interior; `0x3a` to `0x40` and `0x69`: a reference, whose cell's
/// or own world space is looked up), `Interface::CreateLoadingMenu(form, force_close)` runs, and
/// the state words of the `00aff100` object are switched ([`fn_00458010`], its slot `0x30`,
/// [`fn_00457ff0`]).
pub fn fn_00457d70(e: &mut Engine, this: Ptr<TES>, show: u8, form: Ptr, force_close: u8) -> bool {
    if show == 0 {
        if !typed_call!(FAMILY, 0x0045_80e0, fn_004580e0(e))
            || (typed_call!(FAMILY, 0x0045_80e0, fn_004580e0(e)) && force_close != 0)
        {
            close_loading_menu(e);
        } else {
            if e.global::<u32>(LOADING_MENU_DEADLINE) == 0 {
                let now = e.call(TICK_COUNT, &args![]).u32();
                e.set_global(LOADING_MENU_DEADLINE, now.wrapping_add(5000));
            }
            let now = e.call(TICK_COUNT, &args![]).u32();
            if now > e.global::<u32>(LOADING_MENU_DEADLINE) {
                close_loading_menu(e);
            }
        }
        return false;
    }

    if e.call(LOADING_MENU_VISIBLE, &[]).bool() && !typed_call!(FAMILY, 0x0045_8140, fn_00458140(e))
    {
        typed_call!(FAMILY, 0x0045_8180, fn_00458180(e, form));
        return false;
    }
    if e.call(0x0045_1530, &args![this]).bool() {
        return false;
    }
    let sky = e.get(this, TES::pSky);
    e.call(SKY_SET, &args![sky]);
    // `BSAudio::QInstance` takes no argument; the 0x14 is the sound type that
    // `BSAudio::EndAllSoundsOfType` (`00ad8780`) takes.
    let audio = e.call(AUDIO_INSTANCE, &[]).u32();
    e.call(END_SOUNDS_OF_TYPE, &args![audio, 0x14u32]);

    let mut form = form;
    if !form.is_null() {
        let form_type = e.call(FORM_GET_TYPE, &args![form]).u32();
        match form_type.wrapping_sub(0x39) {
            0 => {
                if !e.call(CELL_IS_INTERIOR, &args![form]).bool() {
                    form = e.call(CELL_GET_WORLD_SPACE, &args![form]).ptr();
                }
            }
            1..=7 | 0x30 => {
                let cell = e.call(GET_CELL_OF_FORM, &args![form]).u32();
                if cell != 0 {
                    if !e.call(CELL_IS_INTERIOR, &args![cell]).bool() {
                        e.call(CELL_GET_WORLD_SPACE, &args![cell]);
                    }
                } else {
                    e.call(REFERENCE_GET_WORLD_SPACE, &args![form]);
                }
            }
            _ => {}
        }
    }
    e.call(LOADING_MENU_CREATE, &args![form, force_close as u32]);
    let menu_state = e.call(MENU_STATE_OBJECT, &[]).ptr();
    typed_call!(FAMILY, 0x0045_8010, fn_00458010(e, menu_state));
    let object = e.call(MENU_STATE_OBJECT, &[]).u32();
    e.vcall(object, 0x30, &[]);
    let menu_state = e.call(MENU_STATE_OBJECT, &[]).ptr();
    typed_call!(FAMILY, 0x0045_7ff0, fn_00457ff0(e, menu_state));
    true
}

/// The closing sequence of the loading menu, shared by both hide paths of [`fn_00457d70`].
fn close_loading_menu(e: &mut Engine) {
    e.set_global(LOADING_MENU_DEADLINE, 0u32);
    typed_call!(FAMILY, 0x0045_8060, fn_00458060(e, 0));
    e.call(LOADING_MENU_CLOSE, &args![]);
    if typed_call!(FAMILY, 0x0045_8030, fn_00458030(e)) != 0x18 {
        e.call(HUD_MODE_SET, &args![2u32]);
    }
}

// Typed from 00457ff0
/// Changes the state word at `+0x5C` from 1 to 2 (any other value stays).
pub fn fn_00457ff0(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr() + 0x5c) == 1 {
        e.mem.set_u32(this.addr() + 0x5c, 2);
    }
}

// Typed from 00458010
/// Changes the state word at `+0x5C` from 2 to 1 (any other value stays).
pub fn fn_00458010(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr() + 0x5c) == 2 {
        e.mem.set_u32(this.addr() + 0x5c, 1);
    }
}

// Typed from 00458030
/// The HUD main menu's mode (`+0x1C4`), 0 when there is no HUD main menu.
pub fn fn_00458030(e: &mut Engine) -> u32 {
    let menu: u32 = e.global(HUD_MAIN_MENU);
    if menu == 0 {
        0
    } else {
        e.mem.u32(menu + 0x1c4)
    }
}

// Typed from 00458060
/// Sets or clears bit 10 of the loading menu's state word (if there is a loading menu).
pub fn fn_00458060(e: &mut Engine, set: u8) {
    let menu: u32 = e.global(LOADING_MENU);
    if menu != 0 {
        typed_call!(FAMILY, 0x0045_8080, fn_00458080(e, Ptr::new(menu), 10, set));
    }
}

// Typed from 00458080
/// Sets (`set` != 0) or clears bit `bit` (mod 32, as the shift does) of the 16-bit state word at
/// `+0x222` of the loading menu.
#[allow(clippy::cast_possible_truncation)]
pub fn fn_00458080(e: &mut Engine, this: Ptr, bit: u32, set: u8) {
    let mask = 1u32 << (bit & 0x1f);
    let state = u32::from(e.mem.u16(this.addr() + 0x222));
    let state = if set != 0 {
        state | mask
    } else {
        state & !mask
    };
    e.mem.set_u16(this.addr() + 0x222, state as u16);
}

// Typed from 004580e0
/// Bit 10 of the loading menu's state word; false without a loading menu.
pub fn fn_004580e0(e: &mut Engine) -> bool {
    let menu: u32 = e.global(LOADING_MENU);
    menu != 0 && typed_call!(FAMILY, 0x0045_8110, fn_00458110(e, Ptr::new(menu), 10))
}

// Typed from 00458110
/// Whether bit `bit` (mod 32) of the 16-bit state word at `+0x222` is set.
pub fn fn_00458110(e: &mut Engine, this: Ptr, bit: u32) -> bool {
    let state = u32::from(e.mem.u16(this.addr() + 0x222));
    state & (1u32 << (bit & 0x1f)) != 0
}

// Typed from 00458140
/// Bit 3 of the loading menu's state word; false without a loading menu.
pub fn fn_00458140(e: &mut Engine) -> bool {
    let menu: u32 = e.global(LOADING_MENU);
    menu != 0 && typed_call!(FAMILY, 0x0045_8110, fn_00458110(e, Ptr::new(menu), 3))
}

// Typed from 00458180
/// With a loading menu whose word at `+0x1E8` is 0 and a non-null `form`: sets bit 3 of the state
/// word and calls `00788ab0` on the menu with `form`.
pub fn fn_00458180(e: &mut Engine, form: Ptr) {
    let menu: u32 = e.global(LOADING_MENU);
    if menu != 0 && !form.is_null() && e.mem.u32(menu + 0x1e8) == 0 {
        typed_call!(FAMILY, 0x0045_81c0, fn_004581c0(e, 1));
        e.call(0x0078_8ab0, &args![menu, form]);
    }
}

// Typed from 004581c0
/// Sets or clears bit 3 of the loading menu's state word (if there is a loading menu).
pub fn fn_004581c0(e: &mut Engine, set: u8) {
    let menu: u32 = e.global(LOADING_MENU);
    if menu != 0 {
        typed_call!(FAMILY, 0x0045_8080, fn_00458080(e, Ptr::new(menu), 3, set));
    }
}

// Typed from 004581e0
/// The address of the value of the INI setting `bShowLoadingAreaMessage:General`. `this` and the
/// one stack word are not used.
pub fn fn_004581e0(e: &mut Engine, _this: u32, _unused_1: u32) -> u32 {
    e.call(
        SETTING_VALUE_ADDRESS_BYTE,
        &args![SETTING_SHOW_LOADING_AREA_MESSAGE],
    )
    .u32()
}

// Typed from 00458200
/// `TES::SetWorldSpace` (Xbox PDB): switches the world space (nothing for a null one or the
/// current one).
///
/// With `bPreemptivelyUnloadCells` set: if an interior cell is loaded `00453940` runs first, the
/// cells of the old world space are unloaded (`00455200` with (1, old world space), plus
/// `00454d50(1)` unless an interior cell is loaded) and, if that unloaded anything, the unused
/// textures are cleaned up (`00452490(0)`). Then `pWorldSpace` is stored; the word at `+0xD0` of
/// the new world space is run through `00526270` when set; `00453940`, `00450d80`, `007043c0`
/// and `00709d20` run; and the water system's `0052d3b0` is called with the new world space's
/// texture (loaded through a `NiPointer` and `004568c0` when the byte `00454b50` points at is set,
/// else with 0). The last step stores `005862e0(new) == 0`.
pub fn tes_set_world_space(e: &mut Engine, this: Ptr<TES>, world_space: Ptr) {
    if world_space.is_null() || e.get(this, TES::pWorldSpace) == world_space {
        return;
    }
    super::tes::grid_steps_finish(e);
    let setting = e
        .call(
            SETTING_VALUE_ADDRESS_BYTE,
            &args![SETTING_PREEMPTIVELY_UNLOAD_CELLS],
        )
        .u32();
    if e.mem.u8(setting) != 0 {
        if e.call(GET_INTERIOR_CELL, &args![this]).u32() != 0 {
            e.call(0x0045_3940, &args![this]);
        }
        let old = e.get(this, TES::pWorldSpace);
        let mut unloaded = e.call(0x0045_5200, &args![this, 1u32, old]).u32();
        if e.call(GET_INTERIOR_CELL, &args![this]).u32() == 0 {
            unloaded = unloaded.wrapping_add(e.call(0x0045_4d50, &args![this, 1u32]).u32());
        }
        if unloaded != 0 {
            e.call(0x0045_2490, &args![this, 0u32]);
        }
    }
    e.set(this, TES::pWorldSpace, world_space);
    let extra = typed_call!(FAMILY, 0x0045_8400, fn_00458400(e, world_space));
    if extra != 0 {
        e.call(0x0052_6270, &args![extra]);
    }
    let unknown = e.call(0x0067_33e0, &args![world_space]).u32();
    e.call(0x0058_eeb0, &args![unknown]);
    e.call(0x0045_3940, &args![this]);
    e.call(0x0045_0d80, &args![this]);
    e.call(0x0070_43c0, &[]);
    e.call(0x0070_9d20, &args![world_space]);

    let flag = e.call(0x0045_4b50, &args![world_space]).u32();
    let tes_object: u32 = e.global(TES_OBJECT);
    if e.mem.i8(flag) != 0 {
        e.with_stack(4, |e, guard| {
            e.call(
                SCOPE_GUARD_CTOR,
                &args![guard, 0x1du32, 1u32, TES_CPP_PATH, 0x1751u32],
            );
            e.with_stack(4, |e, texture| {
                e.call(NI_POINTER_CTOR, &args![texture, 0u32]);
                let name = e.call(0x0045_4b50, &args![world_space]).u32();
                e.call(
                    CREATE_TEXTURE_IMAGE,
                    &args![tes_object, name, texture, 1u32, 1u32],
                );
                let loaded = ni_pointer_get(e, texture);
                let water = e.call(WATER_SYSTEM_GETTER, &args![tes_object]).u32();
                e.call(WATER_SYSTEM_SET_TEXTURE, &args![water, loaded]);
                e.call(NI_POINTER_DTOR, &args![texture]);
            });
            e.call(SCOPE_GUARD_DTOR, &args![guard]);
        });
    } else {
        let water = e.call(WATER_SYSTEM_GETTER, &args![tes_object]).u32();
        e.call(WATER_SYSTEM_SET_TEXTURE, &args![water, 0u32]);
    }
    let known = e.call(0x0058_62e0, &args![world_space]).bool();
    typed_call!(FAMILY, 0x0045_83f0, fn_004583f0(e, u8::from(!known)));
}

// Typed from 004583f0
/// Stores a byte in the global `011ad80c`.
pub fn fn_004583f0(e: &mut Engine, value: u8) {
    e.set_global(WORLD_SPACE_FLAG, value);
}

// Typed from 00458400
/// The word at `+0xD0` of a `TESWorldSpace`.
pub fn fn_00458400(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0xd0)
}

// Typed from 00458420
/// `TES::Pick` (Xbox PDB): [`tes_pick_ov2`] with the cell-based pick enabled.
pub fn tes_pick(e: &mut Engine, this: Ptr<TES>, pick: Ptr) -> u32 {
    typed_call!(FAMILY, 0x0045_8440, tes_pick_ov2(e, this, pick, 1))
}

// Typed from 00458440
/// `TES::Pick_ov2` (Xbox PDB). With `by_cell` == 0: [`tes_pick_ni`]. Otherwise the pick runs on
/// the interior cell or, without one, on the centre cell of the grid (`uGridsToLoad / 2` in x and
/// y, read from the grid array), through `TESObjectCELL::Pick` (`00553ee0`); 0 without a cell.
pub fn tes_pick_ov2(e: &mut Engine, this: Ptr<TES>, pick: Ptr, by_cell: u8) -> u32 {
    if by_cell == 0 {
        return typed_call!(FAMILY, 0x0045_84d0, tes_pick_ni(e, this, pick));
    }
    let mut cell = e.call(GET_INTERIOR_CELL, &args![this]).u32();
    if cell == 0 {
        let first = grids_to_load(e) >> 1;
        let second = grids_to_load(e) >> 1;
        let grid_array = e.get(this, TES::pGridCellA);
        let slot = e
            .call(GRID_CELL_ARRAY_GET, &args![grid_array, second, first])
            .u32();
        cell = e.mem.u32(slot);
    }
    if cell == 0 {
        0
    } else {
        e.call(CELL_PICK, &args![cell, pick]).u32()
    }
}

// Typed from 004584d0
/// `TES::PickNI` (Xbox PDB): the Havok ray described by a `bhkPickData` (`pick`) run as a
/// `NiPick` over the scene-graph root. The ray starts at the pick data's `m_from` and ends at its
/// `m_to` (`CalcTo` first completes it), both scaled by the `float` at `011c3d18` into game units;
/// the direction is end minus start (`00439ef0`). A `NiPick` (0x34 bytes, constructor `00e98f20`
/// with (0, 8)) targets the root (`0084e3a0`), gets its flag byte at `+0x11` set ([`fn_00458b30`]),
/// and picks. Returns the first result's object (through the `NiPointer` getter
/// [`fn_00458b50`]), or 0 when nothing was hit.
pub fn tes_pick_ni(e: &mut Engine, this: Ptr<TES>, pick: Ptr) -> u32 {
    // Locals: origin, direction, end and difference (12 bytes each), the NiPick.
    e.with_stack(0x70, |e, block| {
        let origin = block;
        let direction = block.byte_add(12);
        let end = block.byte_add(24);
        let difference = block.byte_add(36);
        let ni_pick = block.byte_add(48);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end));
        typed_call!(FAMILY, 0x0045_85f0, fn_004585f0(e, pick, origin));
        typed_call!(FAMILY, 0x0045_87f0, fn_004587f0(e, pick, end));
        let delta = e
            .call(VECTOR_SUBTRACT, &args![end, difference, origin])
            .u32();
        for word in 0..3 {
            let value = e.mem.u32(delta + 4 * word);
            e.mem.set_u32(direction.addr() + 4 * word, value);
        }
        e.call(NI_PICK_CTOR, &args![ni_pick, 0u32, 8u32]);
        let root = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        e.call(NI_PICK_TARGET, &args![ni_pick, root]);
        typed_call!(FAMILY, 0x0045_8b30, fn_00458b30(e, ni_pick, 1));
        let mut result = 0;
        if e.call(NI_PICK_PICK, &args![ni_pick, origin, direction, 0u32])
            .bool()
        {
            let results = e.call(NI_PICK_RESULTS, &args![ni_pick]).u32();
            let first = e.call(NI_PICK_RESULT_AT, &args![results, 0u32]).u32();
            result = typed_call!(FAMILY, 0x0045_8b50, fn_00458b50(e, Ptr::new(first)));
        }
        e.call(NI_PICK_DTOR, &args![ni_pick]);
        result
    })
}

// Typed from 004585f0
/// Writes the first three lanes of the vector at `this` (`m_from` of a `bhkPickData`), scaled
/// ([`fn_00458620`]), to the three floats at `out`. Returns `out`.
pub fn fn_004585f0(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let vector = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this))
        .into_ret()
        .ptr();
    typed_call!(FAMILY, 0x0045_8620, fn_00458620(e, out, vector))
}

// Typed from 00458620
/// Writes lanes 0 to 2 of the vector at `vector`, each multiplied by the `float` at `011c3d18`
/// ([`fn_004587d0`]), to the three floats at `out`. Returns `out`.
pub fn fn_00458620(e: &mut Engine, out: Ptr, vector: Ptr) -> Ptr {
    e.with_stack(0x30, |e, temporaries| {
        for lane in 0..3u32 {
            let lane_copy = temporaries.byte_add(16 * lane);
            let broadcast = typed_call!(
                FAMILY,
                0x0045_8700,
                fn_00458700(e, vector, lane_copy, lane as i32)
            );
            let value = typed_call!(FAMILY, 0x0045_86d0, fn_004586d0(e, broadcast));
            // The preceding float return goes through ST0, quieting a signalling NaN.
            let value = engine_core::x87::x87_quiet(value);
            let scaled = typed_call!(FAMILY, 0x0045_87d0, fn_004587d0(e, value));
            e.mem.set_f32(out.addr() + 4 * lane, scaled);
        }
    });
    out
}

// Typed from 004586d0
/// Lane 0 of the vector at `this`, as a `float`.
pub fn fn_004586d0(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr())
}

// Typed from 00458700
/// Stores into the 16-byte vector at `out` (through the vector copy `004a3c90`) lane `index` of the
/// vector at `this` repeated in all four lanes; for `index` 0 the vector at `this` is copied as it
/// is. Any other `index` (negative ones included) gives lane 3. Returns `out`.
pub fn fn_00458700(e: &mut Engine, this: Ptr, out: Ptr, index: i32) -> Ptr {
    if index == 0 {
        e.call(VECTOR_COPY, &args![out, this]);
    } else {
        // Only exact 1 and 2 are tested; everything else takes lane 3.
        let lane: u32 = match index {
            1 => 1,
            2 => 2,
            _ => 3,
        };
        let value = e.mem.u32(this.addr() + 4 * lane);
        e.with_stack(16, |e, shuffled| {
            for word in 0..4 {
                e.mem.set_u32(shuffled.addr() + 4 * word, value);
            }
            e.call(VECTOR_COPY, &args![out, shuffled]);
        });
    }
    out
}

// Typed from 004587d0
/// `value` times the `float` at `011c3d18` (Havok to game scale), as a `float`.
pub fn fn_004587d0(e: &mut Engine, value: f32) -> f32 {
    let scale: f32 = e.global(HAVOK_SCALE);
    crate::native::to_float(f64::from(scale) * f64::from(value))
}

// Typed from 004587f0
/// Like [`fn_004585f0`] for `m_to` (`this + 0x10`, after [`fn_00458820`] has completed it from the
/// length). Returns `out`.
pub fn fn_004587f0(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let to = typed_call!(FAMILY, 0x0045_8820, fn_00458820(e, this));
    typed_call!(FAMILY, 0x0045_8620, fn_00458620(e, out, to))
}

// Typed from 00458820
/// Runs `bhkPickData::CalcTo` on the pick data and returns the address of its `m_to` vector
/// (`+0x10`).
pub fn fn_00458820(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0045_8840, bhk_pick_data_calc_to(e, this));
    this.byte_add(0x10)
}

// Typed from 00458840
/// `bhkPickData::CalcTo` (Xbox PDB): when the length vector `hkLength` (`+0x90`) is not (nearly)
/// zero ([`fn_004588d0`]), sets `m_to` (`+0x10`) to `m_from` (`+0x00`) plus `hkLength`.
pub fn bhk_pick_data_calc_to(e: &mut Engine, this: Ptr) {
    if typed_call!(FAMILY, 0x0045_88d0, fn_004588d0(e, this)) {
        typed_call!(
            FAMILY,
            0x0045_8880,
            fn_00458880(e, this.byte_add(0x10), this, this.byte_add(0x90))
        );
    }
}

// Typed from 00458880
/// `this = a + b`, lane by lane (`ADDPS`, `float`) on 16-byte vectors.
pub fn fn_00458880(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    let lanes: Vec<f32> = (0..4)
        .map(|lane| e.mem.f32(a.addr() + 4 * lane) + e.mem.f32(b.addr() + 4 * lane))
        .collect();
    for (lane, value) in (0..4u32).zip(lanes) {
        e.mem.set_f32(this.addr() + 4 * lane, value);
    }
}

// Typed from 004588d0
/// True when the vector at `this + 0x90` (`hkLength`) is NOT within the `float` at `01017d00`
/// (0.001) of the zero vector that `00458b20` returns, in lanes x, y and z ([`fn_00458900`]).
pub fn fn_004588d0(e: &mut Engine, this: Ptr) -> bool {
    let epsilon: f32 = e.global(PICK_EPSILON);
    let zero = e.call(ZERO_VECTOR, &args![]).ptr();
    !typed_call!(
        FAMILY,
        0x0045_8900,
        fn_00458900(e, this.byte_add(0x90), zero, epsilon)
    )
}

// Typed from 00458900
/// Whether `|this - other| <= tolerance` in lanes x, y and z (lane w is not tested): the
/// difference ([`fn_00458a10`]), its absolute value ([`fn_00458ad0`]), the tolerance repeated in
/// four lanes ([`fn_004589c0`]), the lane compare ([`fn_00458a60`]) and the sign-bit test with mask
/// 7 ([`fn_00458990`]).
pub fn fn_00458900(e: &mut Engine, this: Ptr, other: Ptr, tolerance: f32) -> bool {
    e.with_stack(0x30, |e, block| {
        let difference = block;
        let limit = block.byte_add(16);
        let flags = block.byte_add(32);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, difference));
        typed_call!(FAMILY, 0x0045_8a10, fn_00458a10(e, difference, this, other));
        typed_call!(FAMILY, 0x0045_8ad0, fn_00458ad0(e, difference, difference));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, limit));
        typed_call!(FAMILY, 0x0045_89c0, fn_004589c0(e, limit, tolerance));
        let flags = typed_call!(
            FAMILY,
            0x0045_8a60,
            fn_00458a60(e, difference, flags, limit)
        );
        typed_call!(FAMILY, 0x0045_8990, fn_00458990(e, flags, 7))
    })
}

// Typed from 00458990
/// `MOVMSKPS`: collects the sign bits of the four lanes (lane 0 is bit 0); true when all bits of
/// `mask` are set.
pub fn fn_00458990(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    let mut signs = 0u32;
    for lane in 0..4 {
        signs |= (e.mem.u32(this.addr() + 4 * lane) >> 31) << lane;
    }
    signs & mask == mask
}

// Typed from 004589c0
/// Stores `value` in all four lanes of the vector at `this`.
pub fn fn_004589c0(e: &mut Engine, this: Ptr, value: f32) {
    for lane in 0..4 {
        e.mem.set_u32(this.addr() + 4 * lane, value.to_bits());
    }
}

// Typed from 00458a10
/// `this = a - b`, lane by lane (`SUBPS`, `float`).
pub fn fn_00458a10(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    let lanes: Vec<f32> = (0..4)
        .map(|lane| e.mem.f32(a.addr() + 4 * lane) - e.mem.f32(b.addr() + 4 * lane))
        .collect();
    for (lane, value) in (0..4u32).zip(lanes) {
        e.mem.set_f32(this.addr() + 4 * lane, value);
    }
}

// Typed from 00458a60
/// `CMPLEPS`: for each lane, `out` gets all ones where `this <= b` (false for NaN) and zero
/// elsewhere. Returns `out`.
pub fn fn_00458a60(e: &mut Engine, this: Ptr, out: Ptr, b: Ptr) -> Ptr {
    let lanes: Vec<u32> = (0..4)
        .map(|lane| {
            if e.mem.f32(this.addr() + 4 * lane) <= e.mem.f32(b.addr() + 4 * lane) {
                u32::MAX
            } else {
                0
            }
        })
        .collect();
    for (lane, value) in (0..4u32).zip(lanes) {
        e.mem.set_u32(out.addr() + 4 * lane, value);
    }
    out
}

// Typed from 00458ad0
/// `this = source & mask` for the four words, with the mask (all `0x7fffffff`) read from
/// `01017d10`: the absolute value of each lane.
pub fn fn_00458ad0(e: &mut Engine, this: Ptr, source: Ptr) {
    let words: Vec<u32> = (0..4)
        .map(|word| e.mem.u32(source.addr() + 4 * word) & e.mem.u32(ABS_MASK + 4 * word))
        .collect();
    for (word, value) in (0..4u32).zip(words) {
        e.mem.set_u32(this.addr() + 4 * word, value);
    }
}

// Typed from 00458b30
/// Stores a byte at `this + 0x11`.
pub fn fn_00458b30(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x11, value);
}

// Typed from 00458b50
/// The stored pointer of the `NiPointer` at `this` (`00559450`).
pub fn fn_00458b50(e: &mut Engine, this: Ptr) -> u32 {
    ni_pointer_get(e, this)
}

// Typed from 00458b70
/// `TES::GetMapNameForLocation` (Xbox PDB): asks a world space (the one passed, or the current
/// one from `004fd3e0`) for the map name of a location, through its slot `0x138`. Returns 0
/// without a world space. The four words after `this` are passed on as they are.
pub fn tes_get_map_name_for_location(
    e: &mut Engine,
    this: Ptr<TES>,
    first: u32,
    structure_0: u32,
    structure_1: u32,
    structure_2: u32,
    world_space: Ptr,
) -> u32 {
    let world_space = if world_space.is_null() {
        e.call(GET_WORLD_SPACE, &args![this]).ptr::<()>()
    } else {
        world_space
    };
    if world_space.is_null() {
        return 0;
    }
    e.vcall(
        world_space.addr(),
        0x138,
        &args![first, structure_0, structure_1, structure_2],
    )
    .u32()
}

// Typed from 00458be0
/// `TES::GetCellPriority` (Xbox PDB): 1 for a cell near the centre of the loaded grid, 3 for one
/// farther out, cached for the last cell asked about.
///
/// The distance is how far the cell is, in cells, from `position` (the position's `x` and `y`
/// shifted down to cell units; the current grid centre when null; the middle of the grid for an
/// interior cell), less half of `uGridsToLoad`, in the larger of the two axes. The class is
/// `10 + 10 * distance` as a byte, above 20 giving 3.
#[allow(clippy::cast_possible_truncation)]
pub fn tes_get_cell_priority(e: &mut Engine, this: Ptr<TES>, cell: Ptr, position: Ptr) -> u32 {
    if e.global::<u32>(CELL_PRIORITY_LAST_CELL) == cell.addr() {
        return e.global(CELL_PRIORITY_VALUE);
    }
    let offset_x: i32;
    let offset_y: i32;
    if e.call(CELL_IS_INTERIOR, &args![cell]).bool() {
        offset_x = (grids_to_load(e) >> 1) as i32;
        offset_y = (grids_to_load(e) >> 1) as i32;
    } else if !position.is_null() {
        let data_x = e.call(CELL_GET_DATA_X, &args![cell]).i32();
        let x = e.mem.f32(position.addr());
        let position_x = e.call(FLOAT_TO_INT_ROUNDED, &args![x]).i32() >> 12;
        let half = (grids_to_load(e) >> 1) as i32;
        offset_x = data_x.wrapping_sub(position_x.wrapping_sub(half));
        let data_y = e.call(CELL_GET_DATA_Y, &args![cell]).i32();
        let y = e.mem.f32(position.addr() + 4);
        let position_y = e.call(FLOAT_TO_INT_ROUNDED, &args![y]).i32() >> 12;
        let half = (grids_to_load(e) >> 1) as i32;
        offset_y = data_y.wrapping_sub(position_y.wrapping_sub(half));
    } else {
        let data_x = e.call(CELL_GET_DATA_X, &args![cell]).i32();
        let half = (grids_to_load(e) >> 1) as i32;
        let grid_x = e.get(this, TES::iCurrentGridX);
        offset_x = data_x.wrapping_sub(grid_x.wrapping_sub(half));
        let data_y = e.call(CELL_GET_DATA_Y, &args![cell]).i32();
        let half = (grids_to_load(e) >> 1) as i32;
        let grid_y = e.get(this, TES::iCurrentGridY);
        offset_y = data_y.wrapping_sub(grid_y.wrapping_sub(half));
    }
    let half = (grids_to_load(e) >> 1) as i32;
    let across = offset_x.wrapping_sub(half);
    let half = (grids_to_load(e) >> 1) as i32;
    let down = offset_y.wrapping_sub(half);
    let farther = if across > down { across } else { down };
    let distance = e.call(ABSOLUTE_VALUE, &args![farther]).i32();
    let scaled = distance.wrapping_mul(10).wrapping_add(10) as u8;
    let class = if scaled > 0x14 { 0x28u8 } else { 0x14 };
    match class {
        0x14 => e.set_global(CELL_PRIORITY_VALUE, 1u32),
        _ => e.set_global(CELL_PRIORITY_VALUE, 3u32),
    }
    e.set_global(CELL_PRIORITY_LAST_CELL, cell.addr());
    e.global(CELL_PRIORITY_VALUE)
}

// Typed from 00458e20
/// `TES::AddTempDebugObject` (Xbox PDB): for a non-null `node`, builds a `BSTempNode` (0xB0
/// bytes, [`fn_00458ef0`]) carrying `value` at `+0xAC`, attaches `node` to it (slot `0xDC`,
/// second argument 1), attaches the temp node to the node `009611e0` gives for `this`, and
/// updates the temp node's properties.
pub fn tes_add_temp_debug_object(e: &mut Engine, this: Ptr<TES>, node: Ptr, value: f32) {
    if node.is_null() {
        return;
    }
    let memory = e.call(NI_OPERATOR_NEW, &args![0xb0u32]).u32();
    let temp_node = if memory == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x0045_8ef0, fn_00458ef0(e, Ptr::new(memory), value)).addr()
    };
    e.vcall(temp_node, 0xdc, &args![node, 1u32]);
    let parent = e.call(TES_DEBUG_PARENT, &args![this]).u32();
    e.vcall(parent, 0xdc, &args![temp_node, 1u32]);
    e.call(NI_AV_OBJECT_UPDATE_PROPERTIES, &args![temp_node]);
}

// Typed from 00458ef0
/// The `BSTempNode` constructor (vtable `01017d24`): `NiNode::NiNode(0)`, then the vtable and
/// the float at `+0xAC`. Returns `this`.
pub fn fn_00458ef0(e: &mut Engine, this: Ptr, value: f32) -> Ptr {
    e.call(NI_NODE_CTOR, &args![this, 0u32]);
    e.mem.set_u32(this.addr(), BS_TEMP_NODE_VTABLE);
    e.mem.set_f32(this.addr() + 0xac, value);
    this
}

// Typed from 00458f20
/// `BSTempNode::GetRTTI` (Xbox PDB): the class's `NiRTTI`.
pub fn bs_temp_node_get_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(BS_TEMP_NODE_RTTI)
}

// Typed from 00458f30
/// `BSTempNode::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor and, when bit 0 of
/// `flags` is set, frees the 0xB0-byte object. Returns `this`.
pub fn bs_temp_node_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0045_8f70, fn_00458f70(e, this));
    if flags & 1 != 0 {
        e.call(NI_OPERATOR_DELETE, &args![this, 0xb0u32]);
    }
    this
}

// Typed from 00458f70
/// The `BSTempNode` destructor: restores the vtable and runs the `NiNode` destructor
/// (`00a5e930`).
pub fn fn_00458f70(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), BS_TEMP_NODE_VTABLE);
    e.call(NI_NODE_DTOR, &args![this]);
}

// Typed from 00458f90
/// Frees the 8-byte entries (form pointer, count) of the list at `this + 0x9C`
/// (`TES::DeadCount`) and then empties the list (`00470470`). The walk stops at the first node
/// whose item word is null.
pub fn fn_00458f90(e: &mut Engine, this: Ptr<TES>) {
    let list = this.addr() + 0x9c;
    let mut node = list;
    while node != 0 {
        if list_node_item(e, node) == 0 {
            break;
        }
        let entry = list_node_item(e, node);
        e.call(OPERATOR_DELETE, &args![entry]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    e.call(0x0047_0470, &args![list]);
}

// Typed from 00459000
/// The count kept for `form` in the list at `this + 0x9C` (`TES::DeadCount`), or 0 when it has no
/// entry. Each entry is 8 bytes: the form pointer, then a 16-bit count.
pub fn fn_00459000(e: &mut Engine, this: Ptr<TES>, form: u32) -> u16 {
    let mut node = this.addr() + 0x9c;
    while node != 0 {
        if list_node_item(e, node) == 0 {
            break;
        }
        let entry = list_node_item(e, node);
        if e.mem.u32(entry) == form {
            return e.mem.u16(entry + 4);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    0
}

// Typed from 00459060
/// Adds `delta` to the count kept for `form` in the list at `this + 0x9C` (`TES::DeadCount`), or
/// puts a new 8-byte entry (form, `delta`) at the head of the list when it has none.
#[allow(clippy::cast_possible_truncation)]
pub fn fn_00459060(e: &mut Engine, this: Ptr<TES>, form: u32, delta: i16) {
    let list = this.addr() + 0x9c;
    let mut node = list;
    while node != 0 {
        if list_node_item(e, node) == 0 {
            break;
        }
        let entry = list_node_item(e, node);
        if e.mem.u32(entry) == form {
            let count = e.mem.i16(entry + 4) as i32 + delta as i32;
            e.mem.set_u16(entry + 4, count as u16);
            return;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let entry = e.call(OPERATOR_NEW, &args![8u32]).u32();
    e.mem.set_u32(entry, form);
    e.mem.set_u16(entry + 4, delta as u16);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), entry);
        e.call(LIST_ADD_HEAD, &args![list, slot]);
    });
}

/// Logs the byte count of a save step the way [`fn_00459100`] and the save code do when the log
/// byte is set: with the current world space's form id, name and flags when there is one (`TES::
/// GetWorldSpace` is called with the save object as `this`, as the game does), else a shorter
/// line.
fn log_save_bytes(
    e: &mut Engine,
    save_load: u32,
    bytes: u32,
    line: u32,
    format_plain: u32,
    format_with_form: u32,
) {
    let world_space = e.call(GET_WORLD_SPACE, &args![save_load]).u32();
    if world_space == 0 {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words format_plain, bytes, line, TES_CPP_PATH);
    } else {
        let form_id = e.mem.u32(world_space);
        let form = e.call(FORM_LOOKUP, &args![form_id]).u32();
        let flags = e.mem.u32(world_space + 5);
        let name = e.vcall(form, FORM_SLOT_NAME, &args![]).u32();
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words format_with_form, bytes, form_id, name, flags, line, TES_CPP_PATH);
    }
}

// Typed from 00459100
/// The size, in bytes, the save of this class will take (its own error message calls it
/// `GetSaveSize()`): 6 when the save uses blocks, 4 for the list count, 6 for each entry of the
/// list `0050d100` gives (`this + 0x9C`), 4 more when the save version (`008df040`) is at least
/// 0x32. When the log byte setting is set, the size is logged (see [`log_save_bytes`]).
#[allow(clippy::cast_possible_truncation)]
pub fn fn_00459100(e: &mut Engine, this: Ptr<TES>) -> u16 {
    let save_load: u32 = e.global(SAVE_LOAD_GAME);
    let mut size: u16 = 0;
    let start = size;
    if e.call(USE_SAVE_GAME_BLOCKS, &args![save_load]).bool() {
        size = size.wrapping_add(4);
        size = size.wrapping_add(2);
    }
    let list = e.call(SAVE_LIST_HEAD, &args![this]).u32();
    size = size.wrapping_add(4);
    let count = e.call(LIST_COUNT, &args![list]).u32();
    size = (u32::from(size).wrapping_add(count.wrapping_mul(6))) as u16;
    if e.call(SAVE_VERSION, &args![save_load]).u8() >= 0x32 {
        size = size.wrapping_add(4);
    }
    if setting_byte(e, SETTING_SAVE_SIZE_LOG) != 0 {
        let bytes = u32::from(size).wrapping_sub(u32::from(start));
        log_save_bytes(e, save_load, bytes, 0x1882, 0x0101_2c78, 0x0101_2cb0);
    }
    size
}

// ----- cell-026: `00459230` to `0045cac0` -----
//
// The save and load of this class's part of a save, the cell-test run, the preloading of add-on
// nodes, forms, default models, the blood decal and the water textures, the temporary particle
// cache, the `NavMeshInfoMap` accessors, a set of small accessors of classes the compiler folded
// into this unit, the two passes over the 5x5 grid of cells and `TES::InitDistantTextureBlending`.

// The save buffer's writers and readers, the form-id helpers and the globals these functions use.
const SAVE_BUFFER_POSITION: u32 = 0x0082_5c00;
const SAVE_BUFFER_WRITE: u32 = 0x0085_79b0;
const SAVE_NUMERIC_ID: u32 = 0x0085_7a10;
const SAVE_EXTRA_WORD: u32 = 0x011c_3c08;
const DEBUG_PRINT: u32 = 0x005b_5e40;
const SAVE_BUFFER_START_VARIABLE: u32 = 0x0086_5f20;
const SAVE_BUFFER_SAVE_FORM_ID_POINTER: u32 = 0x0086_5df0;
const SAVE_BUFFER_WRITE_BYTES: u32 = 0x0086_5e50;
const SAVE_BUFFER_END_VARIABLE: u32 = 0x0086_5ff0;
const SAVE_BUFFER_SAVE_FORM_ID: u32 = 0x0086_5db0;
const LOAD_BUFFER_VARIABLE_SIZE: u32 = 0x0086_4a60;
const LOAD_BUFFER_FORM_ID: u32 = 0x0086_48a0;
const LOAD_BUFFER_FORM_ID_OUT: u32 = 0x0086_48e0;
const LOAD_BUFFER_READ_BYTES: u32 = 0x0086_4980;
const SAVE_LOAD_CLEAR_FORM_ID: u32 = 0x0084_a9c0;
const CELL_SLOT_LOAD: u32 = 0x128;
const DATA_HANDLER_HAS_FORM: u32 = 0x0046_9860;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const RTTI_LOAD_SOURCE: u32 = 0x0118_3028;
const RTTI_LOAD_TARGET: u32 = 0x0118_46e8;
const SCRIPT_CONTEXT: u32 = 0x011d_df38;
const SETTING_INTERIOR_CELL_BUFFER: u32 = 0x011c_3e38;
const SETTING_EXTERIOR_CELL_BUFFER: u32 = 0x011c_3c90;
const TES_IS_CELL_LOADED: u32 = 0x0045_11e0;
const CELL_FINISH: u32 = 0x0054_ba00;
const CELL_ADD_FURNITURE_TO_LIST: u32 = 0x0054_ca00;
const CELL_QUEUE_REFERENCES: u32 = 0x0055_71a0;
const CELL_QUEUE_B: u32 = 0x0055_73e0;
const CELL_STATE_TEST: u32 = 0x0045_0ff0;
const WORLD_SPACE_GET_CELL: u32 = 0x0058_75a0;
const DATA_HANDLER_PREPARE_INTERIORS: u32 = 0x0046_19b0;
const DATA_HANDLER_INTERIOR_COUNT: u32 = 0x0046_1960;
const DATA_HANDLER_INTERIOR_AT: u32 = 0x0046_1980;
const DATA_HANDLER_FIRST_WORLD_SPACE: u32 = 0x0046_0140;
const STRING_OBJECT_TEXT: u32 = 0x0040_8da0;
const STRING_LENGTH: u32 = 0x0044_a670;
const FTOL: u32 = 0x00ec_62c0;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const IO_MANAGER: u32 = 0x0120_2d98;
const CALENDAR_OBJECT: u32 = 0x011d_e7b8;
const PROCESS_LISTS_OBJECT: u32 = 0x011e_0e80;
const SET_WORLD_SPACE: u32 = 0x0045_8200;
const GOD_MODE: u32 = 0x0095_26a0;
const CLOSE_MENUS: u32 = 0x0070_37e0;
const CENTER_ON_CELL: u32 = 0x0093_db60;
const IO_LOAD_QUEUED_PRIORITY: u32 = 0x0045_6520;
const LOADING_TEXT_0: u32 = 0x0101_7e5c;
const LOADING_TEXT_1: u32 = 0x0101_7e24;
const LOADING_TEXT_2: u32 = 0x0101_7f54;
const LOADING_TEXT_3: u32 = 0x0101_7f2c;
const LOADING_TEXT_4: u32 = 0x0101_7ed8;
const LOADING_TEXT_5: u32 = 0x0101_7e78;
const MILLISECONDS_PER_SECOND: u32 = 0x0101_7b70;
const CELL_TEST_DELAY: u32 = 0x0101_7e70;
const ADDON_NODE_COUNT: u32 = 0x0065_8930;
const DATA_HANDLER_GET_ADDON_NODE: u32 = 0x0046_17e0;
const ADDON_NODE_LOADS_NOW: u32 = 0x0044_8bf0;
const MODEL_LOADER_LOAD_FILE: u32 = 0x0044_7080;
const MODEL_LOADER_RELEASE_MODEL: u32 = 0x0044_5300;
const MODEL_LOADER_QUEUE_FILE: u32 = 0x0044_3d30;
const MODEL_LOADER_QUEUE_MODEL: u32 = 0x0044_4040;
const ADDON_PARENT_CELL: u32 = 0x011d_ed58;
const QUEUED_FILE_CTOR: u32 = 0x00c3_c590;
const QUEUED_FILE_POINTER_ASSIGN: u32 = 0x006f_74f0;
const MODEL_LOADER: u32 = 0x011c_3b3c;

/// The `_ftol2` of a world-space bound (a `float` getter's `ST0` result) shifted down to cell
/// units.
fn bound_in_cells(e: &mut Engine, getter: u32, world_space: u32) -> i32 {
    let value = e.call(getter, &args![world_space]).f64();
    e.call(FTOL, &args![value]).i32() >> 12
}

/// A `TESDataHandler` list walk: `action` runs on the interior cell (when there is one and
/// `00450ff0` accepts it) and on every non-null grid cell `00450ff0` accepts. Nothing runs
/// without a data handler.
fn for_each_ready_cell(e: &mut Engine, this: Ptr<TES>, visit: fn(&mut Engine, u32)) {
    let handler: u32 = e.global(DATA_HANDLER);
    if handler == 0 {
        return;
    }
    if e.call(GET_INTERIOR_CELL, &args![this]).u32() != 0 {
        let interior = e.call(GET_INTERIOR_CELL, &args![this]).u32();
        if e.call(CELL_STATE_TEST, &args![interior]).bool() {
            let interior = e.call(GET_INTERIOR_CELL, &args![this]).u32();
            visit(e, interior);
        }
    }
    let mut x = 0u32;
    while x < grids_to_load(e) {
        let mut y = 0u32;
        while y < grids_to_load(e) {
            let grid_cells = e.get(this, TES::pGridCellA);
            let slot = e.call(GRID_CELL_ARRAY_GET, &args![grid_cells, x, y]).u32();
            let cell = e.mem.u32(slot);
            if cell != 0 && e.call(CELL_STATE_TEST, &args![cell]).bool() {
                visit(e, cell);
            }
            y += 1;
        }
        x += 1;
    }
}

/// Allocates a `QueuedFile` of priority 5 (`operator new` 0x28 bytes and `QueuedFile::QueuedFile`,
/// or null when the allocation fails) and stores it in the `NiPointer` at `slot`.
fn store_new_queued_file(e: &mut Engine, slot: u32) {
    let memory = e.call(OPERATOR_NEW, &args![0x28u32]).u32();
    let queued = if memory == 0 {
        0
    } else {
        e.call(QUEUED_FILE_CTOR, &args![memory, 5u32]).u32()
    };
    e.call(QUEUED_FILE_POINTER_ASSIGN, &args![slot, queued]);
}

// Typed from 00459230
/// `TES::SaveGame` (Xbox PDB): writes this class's part of the save: when the save uses blocks,
/// the tag `BLOK` and a 16-bit size placeholder; the length of the list `0050d100` gives
/// (`this + 0x9C`) and, per entry, the numeric form id and the 16-bit count; the word at
/// `011c3c08` when the save version is at least 0x32; and, at the end, the size of the block,
/// patched into the placeholder (a message is printed when it exceeds 16 bits). When the log
/// byte setting is set the number of bytes written is logged.
#[allow(clippy::cast_possible_truncation)]
pub fn tes_save_game(e: &mut Engine, this: Ptr<TES>) {
    let save_load: u32 = e.global(SAVE_LOAD_GAME);
    e.with_stack(16, |e, scratch| {
        let tag = scratch.addr();
        let placeholder = scratch.addr() + 4;
        let count_cell = scratch.addr() + 8;
        let id_cell = scratch.addr() + 12;
        e.mem.set_u16(placeholder, 0);
        let mut block = 0u32;
        let mut start = e.call(SAVE_BUFFER_POSITION, &args![save_load]).u32();
        if setting_byte(e, SETTING_SAVE_SIZE_LOG) != 0 {
            start = e.call(SAVE_BUFFER_POSITION, &args![save_load]).u32();
        }
        if e.call(USE_SAVE_GAME_BLOCKS, &args![save_load]).bool() {
            e.mem.set_u32(tag, 0x424c_4f4b);
            e.call(SAVE_BUFFER_WRITE, &args![save_load, tag, 4u32]);
            block = e.call(SAVE_BUFFER_POSITION, &args![save_load]).u32();
            e.call(SAVE_BUFFER_WRITE, &args![save_load, placeholder, 2u32]);
        }
        let mut node = e.call(SAVE_LIST_HEAD, &args![this]).u32();
        let count = e.call(LIST_COUNT, &args![node]).u32();
        e.mem.set_u32(count_cell, count);
        e.call(SAVE_BUFFER_WRITE, &args![save_load, count_cell, 4u32]);
        while node != 0 {
            let entry = list_node_item(e, node);
            if entry != 0 {
                e.mem.set_u32(id_cell, 0);
                let form = e.mem.u32(entry);
                if form != 0 {
                    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                    e.mem.set_u32(id_cell, id);
                }
                e.call(SAVE_NUMERIC_ID, &args![save_load, id_cell, 4u32]);
                e.call(SAVE_BUFFER_WRITE, &args![save_load, entry + 4, 2u32]);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        if e.call(SAVE_VERSION, &args![save_load]).u8() >= 0x32 {
            e.call(SAVE_BUFFER_WRITE, &args![save_load, SAVE_EXTRA_WORD, 4u32]);
        }
        if setting_byte(e, SETTING_SAVE_SIZE_LOG) != 0 {
            let end = e.call(SAVE_BUFFER_POSITION, &args![save_load]).u32();
            log_save_bytes(
                e,
                save_load,
                end.wrapping_sub(start),
                0x18e1,
                0x0101_536c,
                0x0101_53a0,
            );
        }
        if e.call(USE_SAVE_GAME_BLOCKS, &args![save_load]).bool() {
            let end = e.call(SAVE_BUFFER_POSITION, &args![save_load]).u32();
            if end > block.wrapping_add(0xffff) {
                e.call(DEBUG_PRINT, &args![0x0101_5318u32, TES_CPP_PATH, 0x18e1u32]);
            }
            e.mem.set_u16(block, end.wrapping_sub(block) as u16);
        }
    });
}

// Typed from 00459470
/// The `index`th slot of `pExteriorBuffer` (`TES + 0x3C`).
pub fn fn_00459470(e: &mut Engine, this: Ptr<TES>, index: u32) -> u32 {
    let buffer = e.get(this, TES::pExteriorBuffer);
    e.mem.u32(buffer.addr().wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00459490
/// `TES::SaveGame_ov2` (Xbox PDB): the save of this class into a `BGSSaveGameBuffer`: a
/// variable-sized block with the entries of the list at `this + 0x9C` (form id and 16-bit count
/// each), `uGridsToLoad`, and then one form id per cell of the grid (0 for an empty slot or a
/// cell the data handler does not know).
pub fn tes_save_game_ov2(e: &mut Engine, this: Ptr<TES>, buffer: Ptr) {
    let mut entries = 0u32;
    let start = e.call(SAVE_BUFFER_START_VARIABLE, &args![buffer]).u32();
    let mut node = this.addr() + 0x9c;
    while node != 0 {
        let entry = list_node_item(e, node);
        if entry != 0 {
            let form = e.mem.u32(entry);
            e.call(SAVE_BUFFER_SAVE_FORM_ID_POINTER, &args![buffer, form, 0u32]);
            e.call(
                SAVE_BUFFER_WRITE_BYTES,
                &args![buffer, entry + 4, 2u32, 0u32],
            );
            entries += 1;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    e.call(SAVE_BUFFER_END_VARIABLE, &args![buffer, entries, start]);
    let grids = grids_to_load(e);
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), grids);
        e.call(SAVE_BUFFER_WRITE_BYTES, &args![buffer, cell, 4u32, 0u32]);
    });
    let mut x = 0u32;
    while x < grids {
        let mut y = 0u32;
        while y < grids {
            let grid_cells = e.get(this, TES::pGridCellA);
            let slot = e.call(GRID_CELL_ARRAY_GET, &args![grid_cells, x, y]).u32();
            let cell = e.mem.u32(slot);
            let mut id = 0u32;
            if cell != 0 {
                let cell_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
                let handler: u32 = e.global(DATA_HANDLER);
                if e.call(DATA_HANDLER_HAS_FORM, &args![handler, cell_id])
                    .bool()
                {
                    id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
                }
            }
            e.call(SAVE_BUFFER_SAVE_FORM_ID, &args![buffer, id, 0u32]);
            y += 1;
        }
        x += 1;
    }
}

// Typed from 004595e0
/// `TES::LoadGame` (Xbox PDB): reads back what [`tes_save_game_ov2`] wrote: the list of
/// (form, count) entries (each form looked up by its loaded id and dynamic-cast,
/// `__RTDynamicCast`), then `uGridsToLoad` and one form id per grid cell; a non-empty id for a
/// cell the data handler knows is cleared (`BGSSaveLoadGame::ClearFormID`) and handed to the
/// cell's slot `0x128` with 1.
pub fn tes_load_game(e: &mut Engine, this: Ptr<TES>, buffer: Ptr) {
    let count = e.call(LOAD_BUFFER_VARIABLE_SIZE, &args![buffer]).u32();
    let mut index = 0u32;
    while index < count {
        let entry = e.call(OPERATOR_NEW, &args![8u32]).u32();
        let id = e.call(LOAD_BUFFER_FORM_ID, &args![buffer]).u32();
        let form = e.call(FORM_LOOKUP, &args![id]).u32();
        let cast = e
            .call(
                RT_DYNAMIC_CAST,
                &args![form, 0u32, RTTI_LOAD_SOURCE, RTTI_LOAD_TARGET, 0u32],
            )
            .u32();
        e.mem.set_u32(entry, cast);
        e.call(LOAD_BUFFER_READ_BYTES, &args![buffer, entry + 4, 2u32]);
        let list = this.addr() + 0x9c;
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), entry);
            e.call(LIST_ADD_HEAD, &args![list, slot]);
        });
        index += 1;
    }
    let grids = e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), 0);
        e.call(LOAD_BUFFER_READ_BYTES, &args![buffer, cell, 4u32]);
        e.mem.u32(cell.addr())
    });
    let mut x = 0u32;
    while x < grids {
        let mut y = 0u32;
        while y < grids {
            let grid_cells = e.get(this, TES::pGridCellA);
            let slot = e.call(GRID_CELL_ARRAY_GET, &args![grid_cells, x, y]).u32();
            let cell = e.mem.u32(slot);
            let id = e.with_stack(4, |e, id_cell| {
                e.mem.set_u32(id_cell.addr(), 0);
                e.call(LOAD_BUFFER_FORM_ID_OUT, &args![buffer, id_cell]);
                e.mem.u32(id_cell.addr())
            });
            if cell != 0 && id != 0 {
                let cell_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
                let handler: u32 = e.global(DATA_HANDLER);
                if e.call(DATA_HANDLER_HAS_FORM, &args![handler, cell_id])
                    .bool()
                {
                    let script_context: u32 = e.global(SCRIPT_CONTEXT);
                    e.call(SAVE_LOAD_CLEAR_FORM_ID, &args![script_context, id]);
                    e.vcall(cell, CELL_SLOT_LOAD, &args![id, 1u32]);
                }
            }
            y += 1;
        }
        x += 1;
    }
}

// Typed from 00459750
/// Finishes the cells held in `pInteriorBuffer` and `pExteriorBuffer` (`TES + 0x38` and `+0x3C`,
/// as many slots as `uInterior Cell Buffer` and `uExterior Cell Buffer` say): for each non-null
/// slot whose cell `TES::IsCellLoaded` (`004511e0`, second argument 1) says is loaded,
/// `0054ba00` runs on it. Then the `NiPointer` at `+0xC0` (`spLoadedAreaBound`) is read and
/// handed to `00628da0`.
pub fn fn_00459750(e: &mut Engine, this: Ptr<TES>) {
    for (buffer_field, setting) in [
        (TES::pInteriorBuffer, SETTING_INTERIOR_CELL_BUFFER),
        (TES::pExteriorBuffer, SETTING_EXTERIOR_CELL_BUFFER),
    ] {
        let mut index = 0i32;
        loop {
            let slots = e.call(SETTING_VALUE_ADDRESS_INT, &args![setting]).u32();
            if index >= e.mem.i32(slots) {
                break;
            }
            let buffer = e.get(this, buffer_field);
            let at = buffer.addr().wrapping_add((index as u32).wrapping_mul(4));
            let cell = e.mem.u32(at);
            if cell != 0 {
                let tes: u32 = e.global(TES_OBJECT);
                if e.call(TES_IS_CELL_LOADED, &args![tes, cell, 1u32]).bool() {
                    let buffer = e.get(this, buffer_field);
                    let at = buffer.addr().wrapping_add((index as u32).wrapping_mul(4));
                    let cell = e.mem.u32(at);
                    e.call(CELL_FINISH, &args![cell]);
                }
            }
            index += 1;
        }
    }
    let bound = ni_pointer_get(e, Ptr::new(this.addr() + 0xc0));
    e.call(0x0062_8da0, &args![bound]);
}

// Typed from 00459840
/// Empties the `TES::DeadCount` list ([`fn_00458f90`]) and sets `iSaveGridX` and `iSaveGridY`
/// (`+0x48`, `+0x4C`) to `0x7fffffff`.
pub fn fn_00459840(e: &mut Engine, this: Ptr<TES>) {
    typed_call!(FAMILY, 0x0045_8f90, fn_00458f90(e, this));
    e.set(this, TES::iSaveGridX, 0x7fff_ffff);
    e.set(this, TES::iSaveGridY, 0x7fff_ffff);
}

// Typed from 00459870
/// `TES::CreateFurnitureList` (Xbox PDB): fills the list at `this + 0x94`
/// (`ListofBedsAndChairs`) with the furniture of the interior cell
/// (`TESObjectCELL::AddFurnitureToList`), or of every slot of the grid when there is none. The
/// grid slots are not checked for null.
pub fn tes_create_furniture_list(e: &mut Engine, this: Ptr<TES>) {
    let list = this.addr() + 0x94;
    let interior = e.get(this, TES::pInteriorCell);
    if !interior.is_null() {
        e.call(CELL_ADD_FURNITURE_TO_LIST, &args![interior, list]);
        return;
    }
    let mut x = 0u32;
    while x < grids_to_load(e) {
        let mut y = 0u32;
        while y < grids_to_load(e) {
            let grid_cells = e.get(this, TES::pGridCellA);
            let slot = e.call(GRID_CELL_ARRAY_GET, &args![grid_cells, x, y]).u32();
            let cell = e.mem.u32(slot);
            e.call(CELL_ADD_FURNITURE_TO_LIST, &args![cell, list]);
            y += 1;
        }
        x += 1;
    }
}

// Typed from 00459920
/// Queues the references (`TESObjectCELL::QueueReferences`, second argument 0) of the interior
/// cell and of every grid cell whose state test (`fn_00450ff0`) passes. Does nothing without a
/// `TESDataHandler`.
pub fn fn_00459920(e: &mut Engine, this: Ptr<TES>) {
    for_each_ready_cell(e, this, |e, cell| {
        e.call(CELL_QUEUE_REFERENCES, &args![cell, 0u32]);
    });
}

// Typed from 00459a00
/// Same walk as [`fn_00459920`], calling `005573e0` on each cell.
pub fn fn_00459a00(e: &mut Engine, this: Ptr<TES>) {
    for_each_ready_cell(e, this, |e, cell| {
        e.call(CELL_QUEUE_B, &args![cell]);
    });
}

// Typed from 00459ae0
/// `TES::RunCellTest` (Xbox PDB): the cell test run: sets `bRunningCellTests` (`+0x51`), turns
/// on the player's god mode, logs "Running Cell Test", closes the menus, and then takes every
/// world space of the data handler in turn (stopping when the list node is empty, `008256d0`):
/// enters it (`TES::SetWorldSpace`), logs its form id, name and cell bounds, walks the bounds in
/// steps of `uGridsToLoad` cells (loading cells that are not there) and tests each cell
/// (`TES::TestCell`, [`tes_test_cell`]). Then the interior cells of the data handler are tested
/// the same way. `bRunningCellTests2` (`+0x52`) is cleared at the end.
pub fn tes_run_cell_test(e: &mut Engine, this: Ptr<TES>, mode: u32) {
    e.set(this, TES::bRunningCellTests, true);
    e.call(GOD_MODE, &args![1u32]);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words LOADING_TEXT_0);
    e.call(CLOSE_MENUS, &args![]);
    let start = e.call(TICK_COUNT, &args![]).u32();
    let handler: u32 = e.global(DATA_HANDLER);
    let mut node = e
        .call(DATA_HANDLER_FIRST_WORLD_SPACE, &args![handler])
        .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let world_space = list_node_item(e, node);
        if world_space != 0 {
            e.call(SET_WORLD_SPACE, &args![this, world_space]);
            let left = bound_in_cells(e, 0x0045_65f0, world_space);
            let bottom = bound_in_cells(e, 0x0081_2870, world_space);
            let right = bound_in_cells(e, 0x009b_88a0, world_space);
            let top = bound_in_cells(e, 0x009b_88c0, world_space);
            let mut name = e.call(STRING_OBJECT_TEXT, &args![world_space + 0x18]).u32();
            if name == 0 || e.call(STRING_LENGTH, &args![name]).u32() == 0 {
                name = e.vcall(world_space, FORM_SLOT_NAME, &args![]).u32();
            }
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world_space));
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words LOADING_TEXT_1, form_id, name, left, bottom, right, top);
            let mut x = left;
            while x < right {
                let mut y = bottom;
                while y < top {
                    let mut cell = e
                        .call(WORLD_SPACE_GET_CELL, &args![world_space, x, y])
                        .u32();
                    if cell == 0 {
                        cell = e
                            .call(WORLD_SPACE_LOAD_CELL, &args![world_space, x, y])
                            .u32();
                    }
                    if cell != 0 {
                        typed_call!(
                            FAMILY,
                            0x0045_9d20,
                            tes_test_cell(e, this, Ptr::new(cell), mode, start)
                        );
                    }
                    y = y.wrapping_add(grids_to_load(e) as i32);
                }
                x = x.wrapping_add(grids_to_load(e) as i32);
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let handler: u32 = e.global(DATA_HANDLER);
    e.call(DATA_HANDLER_PREPARE_INTERIORS, &args![handler]);
    let handler: u32 = e.global(DATA_HANDLER);
    let count = e.call(DATA_HANDLER_INTERIOR_COUNT, &args![handler]).u32();
    let mut index = 0u32;
    while index < count {
        let handler: u32 = e.global(DATA_HANDLER);
        let cell = e
            .call(DATA_HANDLER_INTERIOR_AT, &args![handler, index])
            .u32();
        typed_call!(
            FAMILY,
            0x0045_9d20,
            tes_test_cell(e, this, Ptr::new(cell), mode, start)
        );
        index += 1;
    }
    e.mem.set_u8(this.addr() + 0x52, 0);
}

// Typed from 00459d20
/// `TES::TestCell` (Xbox PDB): for a non-null cell, logs "Moving to interior/exterior cell ...",
/// centres the player on it (`PlayerCharacter::CenterOnCell`), loads the queued files
/// (`IOManager::LoadQueuedPriority`), logs how long the load took and the total test time since
/// `start_time` (`hh:mm:ss`), updates the process lists (`ProcessLists::ChangeProcessLevelTempList`,
/// `UpdateProcessLists`, `ChangeProcessLevelTempList`), and for modes 4 and 5 runs
/// `TESSaveLoadGame::TestAllCells(mode)`. (`this` is not used.)
pub fn tes_test_cell(e: &mut Engine, _this: Ptr<TES>, cell: Ptr, mode: u32, start_time: u32) {
    if cell.is_null() {
        return;
    }
    if e.call(CELL_IS_INTERIOR, &args![cell]).bool() {
        let name = e.call(STRING_OBJECT_TEXT, &args![cell.addr() + 0x18]).u32();
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words LOADING_TEXT_2, form_id, name);
    } else {
        let name = e.call(STRING_OBJECT_TEXT, &args![cell.addr() + 0x18]).u32();
        let data_y = e.call(CELL_GET_DATA_Y, &args![cell]).u32();
        let data_x = e.call(CELL_GET_DATA_X, &args![cell]).u32();
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words LOADING_TEXT_3, form_id, data_x, data_y, name);
    }
    let before = e.call(TICK_COUNT, &args![]).u32();
    let player: u32 = e.global(PLAYER_CHARACTER);
    e.call(CENTER_ON_CELL, &args![player, 0u32, cell]);
    let io_manager: u32 = e.global(IO_MANAGER);
    e.call(IO_LOAD_QUEUED_PRIORITY, &args![io_manager]);
    let after = e.call(TICK_COUNT, &args![]).u32();
    let total = e.call(TICK_COUNT, &args![]).u32().wrapping_sub(start_time);
    let hours = total / 3_600_000;
    let rest = total - hours * 3_600_000;
    let minutes = rest / 60_000;
    let rest = rest - minutes * 60_000;
    let seconds = rest / 1000;
    let loading = after.wrapping_sub(before) as f64 / e.mem.f64(MILLISECONDS_PER_SECOND);
    if e.call(CELL_IS_INTERIOR, &args![cell]).bool() {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words LOADING_TEXT_4, loading, hours, minutes, seconds);
    } else {
        let data_y = e.call(CELL_GET_DATA_Y, &args![cell]).u32();
        let data_x = e.call(CELL_GET_DATA_X, &args![cell]).u32();
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words LOADING_TEXT_5, data_x, data_y, loading, hours, minutes, seconds);
    }
    let delay = e.mem.f32(CELL_TEST_DELAY);
    e.call(0x0086_7a40, &args![CALENDAR_OBJECT, delay]);
    e.call(0x0096_eb40, &args![PROCESS_LISTS_OBJECT]);
    e.call(0x0096_d810, &args![PROCESS_LISTS_OBJECT]);
    e.call(0x0096_eb40, &args![PROCESS_LISTS_OBJECT]);
    if (4..=5).contains(&mode) {
        let save_load: u32 = e.global(SAVE_LOAD_GAME);
        e.call(0x0086_1f20, &args![save_load, mode]);
    }
}

// Typed from 00459f10
/// `TES::PreloadAddonNodes` (Xbox PDB): unless `spPreloadedAddonNodes` (`+0xA4`) is already set,
/// makes a `QueuedFile` (priority 5) for it and goes through the data handler's add-on nodes
/// (`fn_0045a120` many). For a node `00448bf0` accepts, the model named by slot `0x14` of the
/// node's sub-object (`node + 0x30`) is loaded (`ModelLoader::LoadFile`) and, when it loads,
/// given the node's data (`0068a830`, `0059e300`, the word at `node + 0x58`) and attached to the
/// scene root `fn_0045a190` returns; the model is then released (`ModelLoader::ReleaseModel`).
/// For any other node the model is queued on the `QueuedFile`.
pub fn tes_preload_addon_nodes(e: &mut Engine, this: Ptr<TES>) {
    let slot = this.addr() + 0xa4;
    if ni_pointer_get(e, Ptr::new(slot)) != 0 {
        return;
    }
    e.with_stack(4, |e, guard| {
        e.call(
            SCOPE_GUARD_CTOR,
            &args![guard, 7u32, 1u32, TES_CPP_PATH, 0x1b8eu32],
        );
        store_new_queued_file(e, slot);
        let handler: u32 = e.global(DATA_HANDLER);
        let count = typed_call!(FAMILY, 0x0045_a120, fn_0045a120(e, Ptr::new(handler)));
        let mut index = 0u32;
        while index < count {
            let handler: u32 = e.global(DATA_HANDLER);
            let node = e
                .call(DATA_HANDLER_GET_ADDON_NODE, &args![handler, index])
                .u32();
            if node != 0 {
                if e.call(ADDON_NODE_LOADS_NOW, &args![node]).bool() {
                    let name = e.vcall(node + 0x30, 0x14, &args![]).u32();
                    let model_loader: u32 = e.global(MODEL_LOADER);
                    let model = e
                        .call(
                            MODEL_LOADER_LOAD_FILE,
                            &args![model_loader, name, 0u32, 1u32, 0u32, 0u32, 0u32],
                        )
                        .u32();
                    if model != 0 {
                        let first = e.call(0x0068_a830, &args![node]).u32();
                        e.call(0x0040_30d0, &args![model, first]);
                        let second = e.call(0x0059_e300, &args![node]).u32();
                        e.call(0x0070_5b10, &args![model, second]);
                        let word = typed_call!(FAMILY, 0x0045_a1a0, fn_0045a1a0(e, Ptr::new(node)));
                        typed_call!(FAMILY, 0x0045_a140, fn_0045a140(e, Ptr::new(model), word));
                        let root = typed_call!(FAMILY, 0x0045_a190, fn_0045a190(e));
                        typed_call!(
                            FAMILY,
                            0x0045_a160,
                            fn_0045a160(e, Ptr::new(root), Ptr::new(model))
                        );
                    }
                    let name = e.vcall(node + 0x30, 0x14, &args![]).u32();
                    let model_loader: u32 = e.global(MODEL_LOADER);
                    e.call(
                        MODEL_LOADER_RELEASE_MODEL,
                        &args![model_loader, name, 1u32, 1u32],
                    );
                } else {
                    let queued = ni_pointer_get(e, Ptr::new(slot));
                    let model_loader: u32 = e.global(MODEL_LOADER);
                    e.call(
                        MODEL_LOADER_QUEUE_FILE,
                        &args![
                            model_loader,
                            node + 0x30,
                            5u32,
                            queued,
                            0u32,
                            1u32,
                            0u32,
                            0u32
                        ],
                    );
                }
            }
            index += 1;
        }
        e.call(SCOPE_GUARD_DTOR, &args![guard]);
    });
}

// Typed from 0045a120
/// Hands `this + 0x1EC` (the data handler's add-on node list) to `00658930` and returns its
/// result (the number of add-on nodes).
pub fn fn_0045a120(e: &mut Engine, this: Ptr) -> u32 {
    e.call(ADDON_NODE_COUNT, &args![this.addr() + 0x1ec]).u32()
}

// Typed from 0045a140
/// Stores a 16-bit value at `this + 0xBC`.
pub fn fn_0045a140(e: &mut Engine, this: Ptr, value: u16) {
    e.mem.set_u16(this.addr() + 0xbc, value);
}

// Typed from 0045a160
/// Calls slot `0xDC` of `this` with `(child, 1)`.
pub fn fn_0045a160(e: &mut Engine, this: Ptr, child: Ptr) {
    e.vcall(this.addr(), 0xdc, &args![child, 1u32]);
}

// Typed from 0045a190
/// The stored pointer of the `NiPointer` at `011ded58`.
pub fn fn_0045a190(e: &mut Engine) -> u32 {
    ni_pointer_get(e, Ptr::new(ADDON_PARENT_CELL))
}

// Typed from 0045a1a0
/// The 16-bit word at `this + 0x58`.
pub fn fn_0045a1a0(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr() + 0x58)
}

// Typed from 0045a1c0
/// Clears `spPreloadedAddonNodes` (`+0xA4`).
pub fn fn_0045a1c0(e: &mut Engine, this: Ptr<TES>) {
    e.call(QUEUED_FILE_POINTER_ASSIGN, &args![this.addr() + 0xa4, 0u32]);
}

// The default-model and water settings, the string getter and the model loader calls they use.
const SETTING_RAGDOLL_DATA_DEFAULT: u32 = 0x011d_14c4;
const SETTING_BLOOD_PARTICLE_DEFAULT: u32 = 0x011c_ebb0;
const SETTING_SPLASH_PARTICLES: u32 = 0x011d_12c0;
const SETTING_EXPLOSION_SPLASH_PARTICLES: u32 = 0x011d_0ce4;
const SETTING_BLOOD_TEXTURE_DEFAULT: u32 = 0x011c_fd40;
const SETTING_PER_WORLD_SPACE_WATER_NOISE: u32 = 0x011c_7b98;
const SETTING_VALUE_ADDRESS_STRING: u32 = 0x0040_3df0;
const WEAPON_QUEUE_OBJECT: u32 = 0x011c_a278;
const FORMAT_STRING: u32 = 0x0040_6d00;
const PRELOAD_MODEL_SETTINGS: [u32; 4] = [
    SETTING_RAGDOLL_DATA_DEFAULT,
    SETTING_BLOOD_PARTICLE_DEFAULT,
    SETTING_SPLASH_PARTICLES,
    SETTING_EXPLOSION_SPLASH_PARTICLES,
];

/// The text of a string setting (`00403df0`).
fn setting_text(e: &mut Engine, setting: u32) -> u32 {
    e.call(SETTING_VALUE_ADDRESS_STRING, &args![setting]).u32()
}

// Typed from 0045a1e0
/// `TES::PreloadForms` (Xbox PDB): unless `spPreloadedForms` (`+0xAC`) is already set, makes a
/// `QueuedFile` (priority 5) for it, asks every entry of the data handler's list at `+0x180`
/// (until a node reports empty, `008256d0`) to queue its files (slot `0x10` of the sub-object at
/// `entry + 0x30`, with `(5, queuedFile)`), and, when the weapon object at `011ca278` exists,
/// `TESObjectWEAP::QueueFiles(5, queuedFile, 0)`.
pub fn tes_preload_forms(e: &mut Engine, this: Ptr<TES>) {
    let slot = this.addr() + 0xac;
    if ni_pointer_get(e, Ptr::new(slot)) != 0 {
        return;
    }
    e.with_stack(4, |e, guard| {
        e.call(
            SCOPE_GUARD_CTOR,
            &args![guard, 7u32, 1u32, TES_CPP_PATH, 0x1bd0u32],
        );
        store_new_queued_file(e, slot);
        let handler: u32 = e.global(DATA_HANDLER);
        let mut node = typed_call!(FAMILY, 0x0045_a330, fn_0045a330(e, Ptr::new(handler)));
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let entry = list_node_item(e, node);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            if entry != 0 {
                let queued = ni_pointer_get(e, Ptr::new(slot));
                e.vcall(entry + 0x30, 0x10, &args![5u32, queued]);
            }
        }
        let weapons: u32 = e.global(WEAPON_QUEUE_OBJECT);
        if weapons != 0 {
            let queued = ni_pointer_get(e, Ptr::new(slot));
            e.call(0x0052_5510, &args![weapons, 5u32, queued, 0u32]);
        }
        e.call(SCOPE_GUARD_DTOR, &args![guard]);
    });
}

// Typed from 0045a330
/// `this + 0x180` (the data handler's list head at that offset).
pub fn fn_0045a330(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(0x180)
}

// Typed from 0045a350
/// Clears `spPreloadedForms` (`+0xAC`).
pub fn fn_0045a350(e: &mut Engine, this: Ptr<TES>) {
    e.call(QUEUED_FILE_POINTER_ASSIGN, &args![this.addr() + 0xac, 0u32]);
}

// Typed from 0045a370
/// Queues the models named by `sRagdollDataDefault`, `sBloodParticleDefault`, `sSplashParticles`
/// and `sExplosionSplashParticles` (each when its text is not empty;
/// `ModelLoader::QueueModel(name, 5, 0, 0, 1, 1, 0)`) and loads the blood texture named by
/// `sBloodTextureDefault` into `BloodDecalPreload1` (`+0xA8`, `TES::CreateTextureImage`).
pub fn fn_0045a370(e: &mut Engine, this: Ptr<TES>) {
    e.with_stack(4, |e, guard| {
        e.call(
            SCOPE_GUARD_CTOR,
            &args![guard, 7u32, 1u32, TES_CPP_PATH, 0x1bf0u32],
        );
        for setting in PRELOAD_MODEL_SETTINGS {
            let text = setting_text(e, setting);
            if e.mem.i8(text) != 0 {
                let name = setting_text(e, setting);
                let model_loader: u32 = e.global(MODEL_LOADER);
                e.call(
                    MODEL_LOADER_QUEUE_MODEL,
                    &args![model_loader, name, 5u32, 0u32, 0u32, 1u32, 1u32, 0u32],
                );
            }
        }
        let text = setting_text(e, SETTING_BLOOD_TEXTURE_DEFAULT);
        if e.mem.i8(text) != 0 {
            let name = setting_text(e, SETTING_BLOOD_TEXTURE_DEFAULT);
            e.with_stack(0x104, |e, buffer| {
                e.call(
                    FORMAT_STRING,
                    &args![
                        buffer,
                        0x104u32,
                        0x0101_7f74u32,
                        0x0101_7f80u32,
                        0x0101_7f88u32,
                        name
                    ],
                );
                e.call(
                    CREATE_TEXTURE_IMAGE,
                    &args![this, buffer, this.addr() + 0xa8, 0u32, 0u32],
                );
            });
        }
        e.call(SCOPE_GUARD_DTOR, &args![guard]);
    });
}

// Typed from 0045a520
/// Releases the four models [`fn_0045a370`] queued ([`fn_0045a5e0`], each when its setting text
/// is not empty) and clears `BloodDecalPreload1` (`+0xA8`).
pub fn fn_0045a520(e: &mut Engine, this: Ptr<TES>) {
    for setting in PRELOAD_MODEL_SETTINGS {
        let text = setting_text(e, setting);
        if e.mem.i8(text) != 0 {
            let name = setting_text(e, setting);
            let model_loader: u32 = e.global(MODEL_LOADER);
            typed_call!(
                FAMILY,
                0x0045_a5e0,
                fn_0045a5e0(e, Ptr::new(model_loader), name)
            );
        }
    }
    e.call(NI_POINTER_ASSIGN, &args![this.addr() + 0xa8, 0u32]);
}

// Typed from 0045a5e0
/// `ModelLoader::ReleaseModel(name, 1, 1)` on the model loader `this`.
pub fn fn_0045a5e0(e: &mut Engine, this: Ptr, name: u32) {
    e.call(MODEL_LOADER_RELEASE_MODEL, &args![this, name, 1u32, 1u32]);
}

// Typed from 0045a600
/// Preloads the water textures: after `0070ec90` (the water system getter) and unless
/// `bUsePerWorldSpaceWaterNoise` is set, goes through the data handler's list at `+0x130` (until
/// a node reports empty); for each entry that `00580080` accepts, `TES::CreateTextureImage(name,
/// &texture, 1, 0)` loads the texture `005800a0` names into a local `NiPointer`, which `005800c0`
/// then receives; the pointer is released.
pub fn fn_0045a600(e: &mut Engine, this: Ptr<TES>) {
    e.with_stack(4, |e, guard| {
        e.call(
            SCOPE_GUARD_CTOR,
            &args![guard, 0x1du32, 1u32, TES_CPP_PATH, 0x1c27u32],
        );
        e.call(WATER_SYSTEM_GETTER, &args![this]);
        if setting_byte(e, SETTING_PER_WORLD_SPACE_WATER_NOISE) != 0 {
            e.call(SCOPE_GUARD_DTOR, &args![guard]);
            return;
        }
        let handler: u32 = e.global(DATA_HANDLER);
        let mut node = typed_call!(FAMILY, 0x0045_a730, fn_0045a730(e, Ptr::new(handler)));
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let entry = list_node_item(e, node);
            if e.call(0x0058_0080, &args![entry]).u32() != 0 {
                e.with_stack(4, |e, texture| {
                    e.call(NI_POINTER_CTOR, &args![texture, 0u32]);
                    let name = e.call(0x0058_00a0, &args![entry]).u32();
                    let tes: u32 = e.global(TES_OBJECT);
                    e.call(CREATE_TEXTURE_IMAGE, &args![tes, name, texture, 1u32, 0u32]);
                    let loaded = ni_pointer_get(e, texture);
                    e.call(0x0058_00c0, &args![entry, loaded]);
                    e.call(NI_POINTER_DTOR, &args![texture]);
                });
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        e.call(SCOPE_GUARD_DTOR, &args![guard]);
    });
}

// Typed from 0045a730
/// `this + 0x130` (the data handler's list head at that offset).
pub fn fn_0045a730(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(0x130)
}

// The particle cache: its settings and release order, its ready byte and the calls it makes.
const SETTING_DISMEMBER_PARTICLE_DEFAULT: u32 = 0x011c_e0c0;
const SETTING_DISMEMBER_ROBOT_PARTICLE_DEFAULT: u32 = 0x011c_fa28;
const SETTING_BLOOD_PARTICLE_MELEE_DEFAULT: u32 = 0x011c_e1a0;
const SETTING_IMPACT_PARTICLE_WOOD_DEFAULT: u32 = 0x011c_fa64;
const SETTING_IMPACT_PARTICLE_METAL_DEFAULT: u32 = 0x011c_f3a4;
const SETTING_IMPACT_PARTICLE_CONCRETE_DEFAULT: u32 = 0x011c_f54c;
const PARTICLE_CACHE_SETTINGS: [u32; 8] = [
    SETTING_DISMEMBER_PARTICLE_DEFAULT,
    SETTING_DISMEMBER_ROBOT_PARTICLE_DEFAULT,
    SETTING_SPLASH_PARTICLES,
    SETTING_BLOOD_PARTICLE_MELEE_DEFAULT,
    SETTING_IMPACT_PARTICLE_WOOD_DEFAULT,
    SETTING_IMPACT_PARTICLE_METAL_DEFAULT,
    SETTING_IMPACT_PARTICLE_CONCRETE_DEFAULT,
    SETTING_BLOOD_PARTICLE_DEFAULT,
];
const PARTICLE_CACHE_RELEASE_ORDER: [u32; 8] = [
    SETTING_BLOOD_PARTICLE_DEFAULT,
    SETTING_SPLASH_PARTICLES,
    SETTING_BLOOD_PARTICLE_MELEE_DEFAULT,
    SETTING_IMPACT_PARTICLE_METAL_DEFAULT,
    SETTING_IMPACT_PARTICLE_CONCRETE_DEFAULT,
    SETTING_IMPACT_PARTICLE_WOOD_DEFAULT,
    SETTING_DISMEMBER_PARTICLE_DEFAULT,
    SETTING_DISMEMBER_ROBOT_PARTICLE_DEFAULT,
];
const PARTICLE_CACHE_READY: u32 = 0x011c_3f08;
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const NI_POINTER_DEFAULT_CONSTRUCT: u32 = 0x0066_94e0;
const NI_POINTER_ARRAY_DELETING_DESTRUCTOR: u32 = 0x0066_7120;
const CACHE_ENTRY_HOLDS_OBJECT: u32 = 0x0082_2510;
const LINK_SET_NEXT: u32 = 0x0040_3550;
const PARTICLE_OBJECT_CLONE: u32 = 0x00a5_d680;
const NI_POINTER_COPY_ASSIGN: u32 = 0x006e_5cc0;
const NODE_PARENT: u32 = 0x0096_11e0;
const NAV_MESH_INFO_MAP_CONSTRUCT: u32 = 0x006b_5c30;
const LOG_WARNING: u32 = 0x005b_5e40;
const MESSAGE_MULTIPLE_NAV_MESH_INFO_MAPS: u32 = 0x0101_7f94;
const DATA_HANDLER_BLOCKS_NAV_MESH_INFO_MAP: u32 = 0x0045_16b0;
const STATIC_SETUP_CALLS: [u32; 6] = [
    0x0064_9e40,
    0x0065_c570,
    0x0066_2760,
    0x004f_92e0,
    0x004e_0050,
    0x004d_e580,
];
const STATIC_TEARDOWN_CALLS: [u32; 5] = [
    0x0064_9ec0,
    0x0065_c5f0,
    0x0066_27e0,
    0x004f_9360,
    0x004e_00d0,
];

// Typed from 0045a750
/// `TES::SetupTemporaryParticleCache` (Xbox PDB): once (the byte at `011c3f08` marks the cache
/// as filled), loads the eight default particle models named by the settings in
/// `PARTICLE_CACHE_SETTINGS` (`ModelLoader::LoadFile(name, 0, 1, 0, 0, 0)`, for each whose text
/// is not empty) and adds each to the particle cache ([`tes_add_temporary_particle_object_to_cache`]).
pub fn tes_setup_temporary_particle_cache(e: &mut Engine, this: Ptr<TES>) {
    if e.mem.u8(PARTICLE_CACHE_READY) != 0 {
        return;
    }
    e.with_stack(4, |e, guard| {
        e.call(
            SCOPE_GUARD_CTOR,
            &args![guard, 0x32u32, 1u32, TES_CPP_PATH, 0x1c66u32],
        );
        e.mem.set_u8(PARTICLE_CACHE_READY, 1);
        for setting in PARTICLE_CACHE_SETTINGS {
            let text = setting_text(e, setting);
            if e.mem.i8(text) != 0 {
                let name = setting_text(e, setting);
                let model_loader: u32 = e.global(MODEL_LOADER);
                let model = e
                    .call(
                        MODEL_LOADER_LOAD_FILE,
                        &args![model_loader, name, 0u32, 1u32, 0u32, 0u32, 0u32],
                    )
                    .u32();
                typed_call!(
                    FAMILY,
                    0x0045_a9a0,
                    tes_add_temporary_particle_object_to_cache(e, this, model)
                );
            }
        }
        e.call(SCOPE_GUARD_DTOR, &args![guard]);
    });
}

// Typed from 0045a9a0
/// `TES::AddTemporaryParticleObjectToCache` (Xbox PDB): unless `object` is null or already
/// held by an entry of the list at `TES::pParticleCacheHead` (`+0xB0`), makes a new 12-byte
/// entry ([`fn_0045ab30`]) holding it, puts it at the head of the list, and gives it an array of
/// three `NiPointer`s: the first holds `object`, the other two hold clones of it.
pub fn tes_add_temporary_particle_object_to_cache(e: &mut Engine, this: Ptr<TES>, object: u32) {
    if object == 0 {
        return;
    }
    let mut node = e.mem.u32(this.addr() + 0xb0);
    while node != 0 {
        if e.call(CACHE_ENTRY_HOLDS_OBJECT, &args![node, object])
            .bool()
        {
            return;
        }
        node = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node));
    }
    let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
    let entry = if block != 0 {
        typed_call!(FAMILY, 0x0045_ab30, fn_0045ab30(e, Ptr::new(block))).addr()
    } else {
        0
    };
    e.call(NI_POINTER_ASSIGN, &args![entry, object]);
    let old_head = e.mem.u32(this.addr() + 0xb0);
    e.call(LINK_SET_NEXT, &args![entry, old_head]);
    e.mem.set_u32(this.addr() + 0xb0, entry);
    let raw = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    let cells = if raw != 0 {
        e.mem.set_u32(raw, 3);
        e.call(
            VECTOR_CONSTRUCT,
            &args![
                raw + 4,
                4u32,
                3u32,
                NI_POINTER_DEFAULT_CONSTRUCT,
                NI_POINTER_DTOR
            ],
        );
        raw + 4
    } else {
        0
    };
    e.mem.set_u32(entry + 4, cells);
    e.call(NI_POINTER_ASSIGN, &args![cells, object]);
    for index in 1..3u32 {
        let clone = e.call(PARTICLE_OBJECT_CLONE, &args![object]).u32();
        e.call(NI_POINTER_ASSIGN, &args![cells + 4 * index, clone]);
    }
}

// Typed from 0045ab30
/// Constructor of a particle cache entry: a null `NiPointer` at `+0`, the array of cached
/// objects at `+4` and the next link at `+8`, both null. Returns `this`.
pub fn fn_0045ab30(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(NI_POINTER_CTOR, &args![this, 0u32]);
    e.call(NI_POINTER_ASSIGN, &args![this, 0u32]);
    e.mem.set_u32(this.addr() + 4, 0);
    e.mem.set_u32(this.addr() + 8, 0);
    this
}

// Typed from 0045aba0
/// `TES::GetUnusedCachedParticleObject` (Xbox PDB): clears the `NiPointer` cell `out`, then
/// looks for the cache entry holding `key`. Returns 0 when there is none, 1 when there is one
/// but none of its three cached objects is both present and without a parent, and 2 when `out`
/// has been set to the first such object.
pub fn tes_get_unused_cached_particle_object(
    e: &mut Engine,
    this: Ptr<TES>,
    key: u32,
    out: u32,
) -> u32 {
    e.call(NI_POINTER_ASSIGN, &args![out, 0u32]);
    let mut result = 0;
    let mut node = e.mem.u32(this.addr() + 0xb0);
    while node != 0 {
        if e.call(CACHE_ENTRY_HOLDS_OBJECT, &args![node, key]).bool() {
            result = 1;
            break;
        }
        node = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node));
    }
    if node != 0 {
        let cells = e.mem.u32(node + 4);
        if cells != 0 {
            for index in 0..3u32 {
                let slot = cells + 4 * index;
                if ni_pointer_get(e, Ptr::new(slot)) != 0 {
                    let object = ni_pointer_get(e, Ptr::new(slot));
                    if e.call(NODE_PARENT, &args![object]).u32() == 0 {
                        e.call(NI_POINTER_COPY_ASSIGN, &args![out, slot]);
                        return 2;
                    }
                }
            }
        }
    }
    result
}

// Typed from 0045ac80
/// Empties the particle cache: destroys every entry of the list at `+0xB0` ([`fn_0045ae20`]
/// with flag 1), clears the head, and releases the models of the eight settings
/// ([`fn_0045a5e0`], each whose text is not empty) in the order of `PARTICLE_CACHE_RELEASE_ORDER`.
pub fn fn_0045ac80(e: &mut Engine, this: Ptr<TES>) {
    let mut node = e.mem.u32(this.addr() + 0xb0);
    while node != 0 {
        let next = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node));
        if node != 0 {
            typed_call!(FAMILY, 0x0045_ae20, fn_0045ae20(e, Ptr::new(node), 1));
        }
        node = next;
    }
    e.mem.set_u32(this.addr() + 0xb0, 0);
    for setting in PARTICLE_CACHE_RELEASE_ORDER {
        let text = setting_text(e, setting);
        if e.mem.i8(text) != 0 {
            let name = setting_text(e, setting);
            let model_loader: u32 = e.global(MODEL_LOADER);
            typed_call!(
                FAMILY,
                0x0045_a5e0,
                fn_0045a5e0(e, Ptr::new(model_loader), name)
            );
        }
    }
}

// Typed from 0045ae20
/// Scalar deleting destructor of a particle cache entry: destroys it ([`fn_0045ae50`]) and,
/// when bit 0 of `flags` is set, frees it. Returns `this`.
pub fn fn_0045ae20(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0045_ae50, fn_0045ae50(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0045ae50
/// Destructor of a particle cache entry: clears the `NiPointer` at `+0`, destroys the array of
/// three cached objects at `+4` (when there is one) and releases the entry's own pointer.
pub fn fn_0045ae50(e: &mut Engine, this: Ptr) {
    e.call(NI_POINTER_ASSIGN, &args![this, 0u32]);
    let cells = e.mem.u32(this.addr() + 4);
    if cells != 0 {
        e.call(NI_POINTER_ARRAY_DELETING_DESTRUCTOR, &args![cells, 3u32]);
    }
    e.call(NI_POINTER_DTOR, &args![this]);
}

// Typed from 0045aee0
/// Stores `value` as `TES::bAllowUnusedPurge` (`+0xB5`).
pub fn fn_0045aee0(e: &mut Engine, this: Ptr<TES>, value: u8) {
    e.mem
        .set_u8(this.addr() + TES::bAllowUnusedPurge.off, value);
}

// Typed from 0045af00
/// `TES::GetNavMeshInfoMap` (Xbox PDB): returns `pNavMeshInfoMap` (`+0xBC`), first creating it
/// (a 0x40-byte `NavMeshInfoMap`) when there is none, the data handler exists and `004516b0`
/// says it may be created.
pub fn tes_get_nav_mesh_info_map(e: &mut Engine, this: Ptr<TES>) -> Ptr {
    if e.mem.u32(this.addr() + 0xbc) == 0 {
        let handler: u32 = e.global(DATA_HANDLER);
        if handler != 0
            && !e
                .call(DATA_HANDLER_BLOCKS_NAV_MESH_INFO_MAP, &args![handler])
                .bool()
        {
            let block = e.call(OPERATOR_NEW, &args![0x40u32]).u32();
            let map = if block != 0 {
                e.call(NAV_MESH_INFO_MAP_CONSTRUCT, &args![block]).u32()
            } else {
                0
            };
            e.mem.set_u32(this.addr() + 0xbc, map);
        }
    }
    Ptr::new(e.mem.u32(this.addr() + 0xbc))
}

// Typed from 0045afb0
/// `TES::SetNavMeshInfoMap` (Xbox PDB): when a map is already set, logs "AI: Multiple
/// NavMeshInfoMaps loaded" if `map` is not null, and deletes the old one (its slot `0x10` with
/// argument 1); then stores `map`.
pub fn tes_set_nav_mesh_info_map(e: &mut Engine, this: Ptr<TES>, map: Ptr) {
    let old = e.mem.u32(this.addr() + 0xbc);
    if old != 0 {
        if !map.is_null() {
            e.call(LOG_WARNING, &args![MESSAGE_MULTIPLE_NAV_MESH_INFO_MAPS]);
        }
        e.vcall(old, 0x10, &args![1u32]);
    }
    e.mem.set_u32(this.addr() + 0xbc, map.addr());
}

// Typed from 0045b020
/// Calls six set-up routines in turn (`00649e40`, `0065c570`, `00662760`, `004f92e0`,
/// `004e0050`, `004de580`).
pub fn fn_0045b020(e: &mut Engine) {
    for function in STATIC_SETUP_CALLS {
        e.call(function, &[]);
    }
}

// Typed from 0045b050
/// Calls five tear-down routines in turn (`00649ec0`, `0065c5f0`, `006627e0`, `004f9360`,
/// `004e00d0`).
pub fn fn_0045b050(e: &mut Engine) {
    for function in STATIC_TEARDOWN_CALLS {
        e.call(function, &[]);
    }
}

// The accessors and the two grid passes at the end of the batch.
const LIST_CLEAR: u32 = 0x004a_4650;
const OBJECT_DESTRUCT: u32 = 0x00c4_7770;
const OBJECT_FIRST_LINK: u32 = 0x0066_29f0;
const OBJECT_SECOND_LINK: u32 = 0x0043_b230;
const LIST_ITERATE: u32 = 0x0057_cbe0;
const ARRAY_CONSTRUCT: u32 = 0x0040_1050;
const FRUSTUM_PLANE_CONSTRUCT: u32 = 0x00a6_9940;
const RANGED_NODE_SHOWN: u32 = 0x0057_8060;
const RANGED_NODE_HIDDEN: u32 = 0x0057_8170;
const CELL_SCENE_OBJECT: u32 = 0x0054_6fb0;
const SCENE_OBJECT_NEEDS_REFRESH: u32 = 0x0045_cb90;
const SCENE_OBJECT_REFRESH: u32 = 0x0054_00e0;

// Typed from 0045bc40
/// `NiPointer` assignment to the cell at `this + 0x2C`.
pub fn fn_0045bc40(e: &mut Engine, this: Ptr, value: u32) {
    e.call(
        NI_POINTER_ASSIGN,
        &args![this.addr().wrapping_add(0x2c), value],
    );
}

// Typed from 0045bc60
/// Empties the list at `this + 0x30` (`004a4650`).
pub fn fn_0045bc60(e: &mut Engine, this: Ptr) {
    e.call(LIST_CLEAR, &args![this.addr().wrapping_add(0x30)]);
}

// Typed from 0045c4a0
/// Clears the word at `this + 0x40`.
pub fn fn_0045c4a0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(0x40), 0);
}

// Typed from 0045c4c0
/// The pointer stored in the `NiPointer` cell at `this + 0x104`.
pub fn fn_0045c4c0(e: &mut Engine, this: Ptr) -> u32 {
    ni_pointer_get(e, Ptr::new(this.addr().wrapping_add(0x104)))
}

// Typed from 0045c4e0
/// Replaces the object at `this + 0xCC` by `value`: when there is one that differs from
/// `value`, it is destroyed first ([`fn_0045c520`]).
pub fn fn_0045c4e0(e: &mut Engine, this: Ptr, value: u32) {
    let current = e.mem.u32(this.addr().wrapping_add(0xcc));
    if current != 0 && current != value {
        typed_call!(FAMILY, 0x0045_c520, fn_0045c520(e, this));
    }
    e.mem.set_u32(this.addr().wrapping_add(0xcc), value);
}

// Typed from 0045c520
/// Destroys and frees the object at `this + 0xCC` ([`fn_0045c5f0`], flag 1) and clears the
/// field.
pub fn fn_0045c520(e: &mut Engine, this: Ptr) {
    let object = e.mem.u32(this.addr().wrapping_add(0xcc));
    if object != 0 {
        typed_call!(FAMILY, 0x0045_c5f0, fn_0045c5f0(e, Ptr::new(object), 1));
    }
    e.mem.set_u32(this.addr().wrapping_add(0xcc), 0);
}

// Typed from 0045c570
/// Stores `value` in the word at `+8` of the node `[[this + 0xAC] + 0xC]` (`00403550`, with
/// `value` left on the stack by the two link steps), then in the same word of the node
/// `[item + 0xC]` of every item of the list at `this + 0xD0`.
pub fn fn_0045c570(e: &mut Engine, this: Ptr, value: u32) {
    let first = e.call(OBJECT_FIRST_LINK, &args![this]).u32();
    let node = e.call(OBJECT_SECOND_LINK, &args![first]).u32();
    e.call(LINK_SET_NEXT, &args![node, value]);
    let list = this.addr().wrapping_add(0xd0);
    e.with_stack(4, |e, position| {
        let head = ni_pointer_get(e, Ptr::new(list));
        e.mem.set_u32(position.addr(), head);
        while e.mem.u32(position.addr()) != 0 {
            let item_address = e.call(LIST_ITERATE, &args![list, position]).u32();
            let item = ni_pointer_get(e, Ptr::new(item_address));
            if item != 0 {
                let node = e.call(OBJECT_SECOND_LINK, &args![item]).u32();
                e.call(LINK_SET_NEXT, &args![node, value]);
            }
        }
    });
}

// Typed from 0045c5f0
/// Scalar deleting destructor: runs the destructor `00c47770` and, when bit 0 of `flags` is
/// set, frees the object. Returns `this`.
pub fn fn_0045c5f0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(OBJECT_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0045c620
/// `NiFrustumPlanes::NiFrustumPlanes` (Xbox PDB): constructs the six planes of 0x10 bytes
/// (`00a69940` each) and sets the active planes word at `+0x60` to `0x3F`. Returns `this`.
pub fn ni_frustum_planes_ni_frustum_planes(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(
        ARRAY_CONSTRUCT,
        &args![this, 0x10u32, 6u32, FRUSTUM_PLANE_CONSTRUCT],
    );
    e.mem.set_u32(this.addr().wrapping_add(0x60), 0x3f);
    this
}

// Typed from 0045c650
/// `this + 0xD0`.
pub fn fn_0045c650(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0xd0))
}

// Typed from 0045c680
/// `TES::RangedNodeVisibilityChangedCB` (Xbox PDB): calls `00578060` with `node` when
/// `visible` is not 0, else `00578170`.
pub fn tes_ranged_node_visibility_changed_cb(e: &mut Engine, node: u32, visible: u8) {
    if visible != 0 {
        e.call(RANGED_NODE_SHOWN, &args![node]);
    } else {
        e.call(RANGED_NODE_HIDDEN, &args![node]);
    }
}

// Typed from 0045c6b0
/// The map names this `TES::GetLODMult`; the body takes a form and returns a class from its
/// form type (`TESForm::GetFormType`, minus `0x18`): 3 for types `0x2A` and `0x2B`; 2 for types
/// `0x18`, `0x19`, `0x1A`, `0x1D`, `0x1F`, `0x28`, `0x29`, `0x2E`, `0x2F`, `0x32`, `0x67`, `0x6C`,
/// `0x73` and `0x74`; 1 for every other type.
pub fn fn_0045c6b0(e: &mut Engine, form: Ptr) -> u32 {
    let form_type = e.call(FORM_GET_TYPE, &args![form]).u32();
    if form_type.wrapping_sub(0x18) > 0x5c {
        return 1;
    }
    match form_type {
        0x2a | 0x2b => 3,
        0x18 | 0x19 | 0x1a | 0x1d | 0x1f | 0x28 | 0x29 | 0x2e | 0x2f | 0x32 | 0x67 | 0x6c
        | 0x73 | 0x74 => 2,
        _ => 1,
    }
}

/// The cell pointer in slot (x, y) of the grid array.
fn grid_cell_at(e: &mut Engine, this: Ptr<TES>, x: u32, y: u32) -> u32 {
    let grid = e.get(this, TES::pGridCellA);
    let slot = e.call(GRID_CELL_ARRAY_GET, &args![grid, x, y]).u32();
    e.mem.u32(slot)
}

// Typed from 0045cac0
/// `TES::InitDistantTextureBlending` (Xbox PDB): for every cell (x, y) of the `uGridsToLoad`
/// square whose slot is loaded and which has a scene object (`00546fb0`) that `0045cb90`
/// accepts, calls `005400e0` on the cell's scene object.
pub fn tes_init_distant_texture_blending(e: &mut Engine, this: Ptr<TES>) {
    let mut x = 0;
    while x < grids_to_load(e) {
        let mut y = 0;
        while y < grids_to_load(e) {
            let cell = grid_cell_at(e, this, x, y);
            let object = if cell != 0 {
                e.call(CELL_SCENE_OBJECT, &args![cell]).u32()
            } else {
                0
            };
            if cell != 0 && object != 0 && e.call(SCENE_OBJECT_NEEDS_REFRESH, &args![object]).bool()
            {
                let object = e.call(CELL_SCENE_OBJECT, &args![cell]).u32();
                e.call(SCENE_OBJECT_REFRESH, &args![object]);
            }
            y += 1;
        }
        x += 1;
    }
}
