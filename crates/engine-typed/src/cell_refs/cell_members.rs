//! The cell's small members (`TESObjectCELL`, `0054ddd0` to `00552380`): its world space and the
//! two words an interior cell keeps in their place (+0xc0, and +0x28 of its interior data), the
//! distance from a point to an exterior cell's square, the scale its regions give at a point
//! (`GetScaleBasedOnLocation`), the has-temp-data and persistent flags, the extra data entry that
//! keeps the cell's actors at the middle low process (`SetLowestProcessToMiddleLow`), its editor id,
//! the detailed string the console prints for it, the unit's two statics and the thread's byte at
//! +0x25d of its TLS block.
//!
//! **Native.** The exe's order of reads, stores and calls stays. Called with `typed_call!`: the
//! cell's interior flag, grid, reference lock and the setting's text (the game update family's),
//! the list leaves and the form flags and ids, the square root and the area list's word at +0x1c
//! (the pathing family's), the float max and min (the draw family's), the region's data list, the
//! actor's process type and the process lists' temp change list (the AI family's), the region
//! data's flag byte and the extra data lookup (the dispatch family's), `operator new` (the C
//! runtime family's), the extra data list's add and remove (this family's), the editor id's extra
//! data (the extra data family's), the text length (the forms family's) and the module's own
//! functions where one calls another. Called by address: every callee with no native body yet, and
//! every virtual call.
//!
//! **Which thread.** Main and the loaders' threads, whoever asks about a cell. **Floats.** The
//! distance's differences, squares and sum are each an x87 step at the running thread's precision
//! stored to a float (`x87_sub`, `x87_mul_store32`, `x87_add`): a square below a float's normal
//! range is rounded twice under the main thread's 24 bits. The square's corners are integers loaded
//! with `FILD` and stored to floats, the far corner a sum at the thread's precision. The scale by
//! location only loads, stores and compares floats.

use super::{extra_list, node_item, node_next, FAMILY};
use crate::native::to_float;
use crate::{ai, crt, dispatch, draw_f, extra_data, forms, game_update, pathing};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul_store32, x87_quiet, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0054_ddd0, world_space(u32) -> u32),
        entry!(0x0054_de10, set_world_space(u32, u32)),
        entry!(0x0054_de40, interior_word_c0(u32) -> u32),
        entry!(0x0054_de80, set_interior_word_c0(u32, u32)),
        entry!(0x0054_deb0, interior_data_word_28(u32) -> u32),
        entry!(0x0054_def0, set_interior_data_word_28(u32, u32)),
        entry!(0x0054_fb20, distance_2d(f32, f32, f32, f32) -> f32),
        entry!(0x0054_fb70, distance_to_square(u32, u32) -> f32),
        entry!(0x0054_fd70, scale_based_on_location(u32, u32, u32, u32) -> f32),
        entry!(0x0055_10f0, tracked_cell() -> u32),
        entry!(0x0055_1100, set_tracked_cell(u32)),
        entry!(0x0055_1420, has_temp_data(u32) -> bool),
        entry!(0x0055_1440, set_has_temp_data(u32, u8)),
        entry!(0x0055_1480, set_lowest_process_to_middle_low(u32, u8)),
        entry!(0x0055_1620, lowest_process_middle_low(u32) -> bool),
        entry!(0x0055_1650, set_editor_id(u32, u32) -> bool),
        entry!(0x0055_1680, thread_byte_25d() -> u8),
        entry!(0x0055_16a0, set_thread_byte_25d(u8)),
        entry!(0x0055_16c0, is_persistent(u32) -> bool),
        entry!(0x0055_16f0, set_persistent_cell(u32, u8)),
        entry!(0x0055_1740, editor_id(u32) -> u32),
        entry!(0x0055_1790, form_detailed_string(u32, u32)),
        entry!(0x0055_2380, unit_word() -> u32),
    ]
}

/// The cell's flags byte (`cCellFlags`, +0x24) and its has-temp-data bit.
const CELL_FLAGS: u32 = 0x24;
const HAS_TEMP_DATA: u8 = 0x10;
/// The cell's `ExtraDataList` (+0x28).
const CELL_EXTRA_LIST: u32 = 0x28;
/// `pWorldSpace` (+0xc0): an exterior cell's world space, an interior cell's own word.
const CELL_WORLD_SPACE: u32 = 0xc0;
/// The interior cell's data (`thiscall(cell)`) and its word at +0x28.
const CELL_INTERIOR_DATA: u32 = 0x0054_4600;
const INTERIOR_DATA_WORD: u32 = 0x28;
/// A form's persistent flag (`iFormFlags`, +8).
const FORM_PERSISTENT: u32 = 0x400;
/// The cell's virtual slot that answers its name.
const SLOT_NAME: u32 = 0x130;

/// A cell's width in world units as a shift of its grid (4096).
const CELL_SHIFT: u32 = 12;
/// The cell's width in world units (`01017a10`, the double 4096.0).
const CELL_WIDTH: u32 = 0x0101_7a10;

/// `TESObjectCELL::GetRegionList` (`thiscall(cell, create)`), whose list starts at +4.
const CELL_GET_REGION_LIST: u32 = 0x0054_7110;
const REGION_LIST_HEAD: u32 = 4;
/// `TESRegionDataList::Find` (`thiscall(list, type)`), and the region data's priority byte (+6,
/// `thiscall(data)`).
const REGION_DATA_LIST_FIND: u32 = 0x004f_35b0;
const REGION_DATA_PRIORITY: u32 = 0x005b_b4d0;
/// The region data's virtual slots: its type (0x10) and whether it is enabled (0x20).
const SLOT_DATA_TYPE: u32 = 0x10;
const SLOT_DATA_ENABLED: u32 = 0x20;
/// The scale one area of a region gives at the target (`thiscall(area, target, float)`).
const REGION_AREA_SCALE: u32 = 0x004f_8560;
/// The largest float (`01016970`), and the doubles 0.0 (`01012060`) and 1.0 (`01012070`).
const FLOAT_MAX: u32 = 0x0101_6970;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_ONE: u32 = 0x0101_2070;
/// The region data types tested against the query, and the query's slot answers they need: the
/// query's slots 0 (its kind), 4 (its main form) and 0xc (a linked form).
const DATA_TYPE_QUERY_KIND_0: u32 = 2;
const DATA_TYPE_QUERY_KIND_1: u32 = 6;
const SLOT_QUERY_KIND: u32 = 0;
const SLOT_QUERY_MAIN: u32 = 4;
const SLOT_QUERY_LINKED: u32 = 0xc;
/// The data handler (a global), its object at +0x624 (`thiscall(handler)`), that object's slots 8
/// and 0x18 (`(data)`), and the slots 0x2c and 0x28 of what they answer.
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const DATA_HANDLER_GROUPS: u32 = 0x0074_0940;
const SLOT_GROUP_KIND_0: u32 = 8;
const SLOT_GROUP_KIND_1: u32 = 0x18;
const SLOT_TESTED_KIND_0: u32 = 0x2c;
const SLOT_TESTED_KIND_1: u32 = 0x28;
/// The two tests: `(tested, query, 1, 0)` and `(tested, main id, linked id)`, the linked id -1
/// without a linked form.
const TEST_QUERY: u32 = 0x004f_6e60;
const TEST_IDS: u32 = 0x004f_5f80;
const NO_LINKED_ID: u32 = u32::MAX;

/// The static the unit keeps a cell in (`011c7a60`), and its word at `011d5c44`.
const TRACKED_CELL: u32 = 0x011c_7a60;
const UNIT_WORD: u32 = 0x011d_5c44;
/// The thread's byte at +0x25d of its TLS block.
const TLS_BYTE: u32 = 0x25d;

/// The type of the extra data entry that counts the requests to keep the cell's actors at the
/// middle low process, and its count (+0xc).
const EXTRA_MIDDLE_LOW: u8 = 9;
const MIDDLE_LOW_COUNT: u32 = 0xc;
/// The entry's size and constructor (`thiscall(block)`).
const MIDDLE_LOW_SIZE: u32 = 0x10;
const MIDDLE_LOW_NEW: u32 = 0x0040_f410;
/// The cell's list of references (`thiscall(cell)`).
const CELL_REFERENCES: u32 = 0x0096_04f0;
/// `__RTDynamicCast(object, 0, TESObjectREFR, Actor, 0)`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const RTTI_ACTOR: u32 = 0x0118_4920;
/// The process level whose actors are moved, and the process lists (a global's address).
const PROCESS_MIDDLE_LOW: i32 = 3;
const PROCESS_LISTS: u32 = 0x011e_0e80;

/// The object whose text (+4) names an exterior cell without an editor id, and the interior cell's
/// name (`thiscall(cell)`).
const EXTERIOR_NAME_SETTING: u32 = 0x011c_a130;
const INTERIOR_NAME: u32 = 0x0045_1cb0;
/// `sprintf` into a string object (`cdecl(string, format, ...)`), and its three formats: "'%s'
/// (%08X)", "'%s' (%08X) (%i, %i) in WorldSpace '%s' (%08X)" and "'%s' (%08X) Invalid WorldSpace".
const FORMAT_TEXT: u32 = 0x0040_6f60;
const FORMAT_INTERIOR: u32 = 0x0102_f0d8;
const FORMAT_EXTERIOR: u32 = 0x0102_f0a8;
const FORMAT_NO_WORLD: u32 = 0x0102_f088;

/// Whether the cell is interior (`00425fd0`).
#[inline]
fn is_interior(e: &mut Engine, cell: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0042_5fd0,
        game_update::frame::cell_is_interior(e, cell)
    )
}

/// A form's id (`0084e3a0`).
#[inline]
fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// A form's flags (`0044ddc0`).
#[inline]
fn form_flags(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, form))
}

/// The cell's grid x and y (`00544c30`, `00544c60`).
#[inline]
fn grid_x(e: &mut Engine, cell: u32) -> i32 {
    typed_call!(
        game_update::FAMILY,
        0x0054_4c30,
        game_update::frame::cell_grid_x(e, cell)
    )
}

#[inline]
fn grid_y(e: &mut Engine, cell: u32) -> i32 {
    typed_call!(
        game_update::FAMILY,
        0x0054_4c60,
        game_update::frame::cell_grid_y(e, cell)
    )
}

// Typed from 0054ddd0
/// `TESObjectCELL::GetWorldSpace` (Xbox PDB, `thiscall(cell)`): `pWorldSpace` (+0xc0) of an exterior
/// cell, 0 for an interior one.
pub fn world_space(e: &mut Engine, this: u32) -> u32 {
    if is_interior(e, this) {
        0
    } else {
        e.mem.u32(this.wrapping_add(CELL_WORLD_SPACE))
    }
}

// Typed from 0054de10
/// `TESObjectCELL::SetWorldSpace` (Xbox PDB, `thiscall(cell, world)`, `ret 4`): `pWorldSpace`
/// (+0xc0) of an exterior cell; nothing for an interior one.
pub fn set_world_space(e: &mut Engine, this: u32, world: u32) {
    if !is_interior(e, this) {
        e.mem.set_u32(this.wrapping_add(CELL_WORLD_SPACE), world);
    }
}

// Typed from 0054de40
/// The word an interior cell keeps at +0xc0 (`thiscall(cell)`), 0 for an exterior cell.
pub fn interior_word_c0(e: &mut Engine, this: u32) -> u32 {
    if is_interior(e, this) {
        e.mem.u32(this.wrapping_add(CELL_WORLD_SPACE))
    } else {
        0
    }
}

// Typed from 0054de80
/// The word at +0xc0 of an interior cell set (`thiscall(cell, value)`, `ret 4`); nothing for an
/// exterior cell.
pub fn set_interior_word_c0(e: &mut Engine, this: u32, value: u32) {
    if is_interior(e, this) {
        e.mem.set_u32(this.wrapping_add(CELL_WORLD_SPACE), value);
    }
}

// Typed from 0054deb0
/// The word at +0x28 of an interior cell's data (`00544600`, `thiscall(cell)`); 0 for an exterior
/// cell or a cell without the data.
pub fn interior_data_word_28(e: &mut Engine, this: u32) -> u32 {
    if is_interior(e, this) {
        let data = e.call(CELL_INTERIOR_DATA, &args![this]).u32();
        if data != 0 {
            return e.mem.u32(data.wrapping_add(INTERIOR_DATA_WORD));
        }
    }
    0
}

// Typed from 0054def0
/// The word at +0x28 of an interior cell's data set (`thiscall(cell, value)`, `ret 4`), when it has
/// the data.
pub fn set_interior_data_word_28(e: &mut Engine, this: u32, value: u32) {
    if is_interior(e, this) {
        let data = e.call(CELL_INTERIOR_DATA, &args![this]).u32();
        if data != 0 {
            e.mem.set_u32(data.wrapping_add(INTERIOR_DATA_WORD), value);
        }
    }
}

// Typed from 0054fb20
/// The distance between two points of the plane (`cdecl(x1, y1, x2, y2)`): the square root
/// (`004019b0`) of the sum of the squared differences, each step stored to a float.
pub fn distance_2d(e: &mut Engine, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let dx = x87_store32(x87_sub(x87_load32(x1.to_bits()), x87_m32(x2.to_bits())));
    let dy = x87_store32(x87_sub(x87_load32(y1.to_bits()), x87_m32(y2.to_bits())));
    let dx = x87_mul_store32(dx, dx);
    let dy = x87_mul_store32(dy, dy);
    let sum = x87_store32(x87_add(x87_load32(dx), x87_m32(dy)));
    typed_call!(
        pathing::FAMILY,
        0x0040_19b0,
        pathing::point::root(e, f32::from_bits(sum))
    )
}

// Typed from 0054fb70
/// The distance from the point `(position[0], position[1])` to the exterior cell's square
/// (`thiscall(cell, position)`, `ret 4`), the grid times 4096 and 4096 wide: to the nearest corner
/// when the point is diagonal to the square, across the edge when it is above or below it, 0 inside.
///
/// A point level with the square on either side, the right side too, gives its left edge less `x`
/// (negative on the right).
pub fn distance_to_square(e: &mut Engine, this: u32, position: u32) -> f32 {
    let cell_x = grid_x(e, this);
    let cell_y = grid_y(e, this);
    let width = e.global::<f64>(CELL_WIDTH);
    let left = to_float(f64::from(cell_x.wrapping_shl(CELL_SHIFT)));
    let right = f32::from_bits(x87_store32(x87_add(f64::from(left), width)));
    let bottom = to_float(f64::from(cell_y.wrapping_shl(CELL_SHIFT)));
    let top = f32::from_bits(x87_store32(x87_add(f64::from(bottom), width)));
    let x_bits = e.mem.u32(position);
    let y_bits = e.mem.u32(position.wrapping_add(4));
    let x = x87_quiet(f32::from_bits(x_bits));
    let y = x87_quiet(f32::from_bits(y_bits));
    // Each `FSUB dword` stored to a float and loaded back.
    let less =
        |a: f32, bits: u32| f32::from_bits(x87_store32(x87_sub(f64::from(a), x87_m32(bits))));
    let corner = |e: &mut Engine, cx: f32, cy: f32| {
        typed_call!(FAMILY, 0x0054_fb20, distance_2d(e, x, y, cx, cy))
    };
    if left > x {
        if top < y {
            corner(e, left, top)
        } else if bottom > y {
            corner(e, left, bottom)
        } else {
            less(left, x_bits)
        }
    } else if right < x {
        if top < y {
            corner(e, right, top)
        } else if bottom > y {
            corner(e, right, bottom)
        } else {
            less(left, x_bits)
        }
    } else if top < y {
        f32::from_bits(x87_store32(x87_sub(x87_load32(y_bits), f64::from(top))))
    } else if bottom > y {
        less(bottom, y_bits)
    } else {
        0.0
    }
}

/// One area of a region folded into the running largest scale: its scale at the target (`004f8560`
/// with the area's word at +0x20 as a float), at most 1, and the larger of the two (`00404010`).
fn fold_area_scale(e: &mut Engine, area_node: u32, target: u32, accumulated: f32) -> f32 {
    let area = node_item(e, area_node);
    let id = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, area));
    let id = to_float(f64::from(id));
    let area = node_item(e, area_node);
    let scale = e.call(REGION_AREA_SCALE, &args![area, target, id]).f64();
    let mut scale = f32::from_bits(x87_store32(scale));
    if f64::from(scale) > e.global::<f64>(DOUBLE_ONE) {
        scale = 1.0;
    }
    typed_call!(
        draw_f::FAMILY,
        0x0040_4010,
        draw_f::helpers::float_max(e, accumulated, scale)
    )
}

/// Whether the region data passes its test against the query: for type 2 a query of kind 0 tested
/// with `004f6e60`, for type 6 a query of kind 1 tested by the ids of its forms with `004f5f80`; any
/// other data passes.
fn data_passes_query(e: &mut Engine, data: u32, query: u32) -> bool {
    if e.vcall(data, SLOT_DATA_TYPE, &args![]).u32() == DATA_TYPE_QUERY_KIND_0
        && query != 0
        && e.vcall(query, SLOT_QUERY_MAIN, &args![]).u32() != 0
        && e.vcall(query, SLOT_QUERY_KIND, &args![]).u32() == 0
    {
        let handler = e.global::<u32>(DATA_HANDLER_POINTER);
        let groups = e.call(DATA_HANDLER_GROUPS, &args![handler]).u32();
        let group = e.vcall(groups, SLOT_GROUP_KIND_0, &args![data]).u32();
        let tested = e.vcall(group, SLOT_TESTED_KIND_0, &args![]).u32();
        return e.call(TEST_QUERY, &args![tested, query, 1u32, 0u32]).bool();
    }
    if e.vcall(data, SLOT_DATA_TYPE, &args![]).u32() == DATA_TYPE_QUERY_KIND_1
        && query != 0
        && e.vcall(query, SLOT_QUERY_MAIN, &args![]).u32() != 0
        && e.vcall(query, SLOT_QUERY_KIND, &args![]).u32() == 1
    {
        let handler = e.global::<u32>(DATA_HANDLER_POINTER);
        let groups = e.call(DATA_HANDLER_GROUPS, &args![handler]).u32();
        let group = e.vcall(groups, SLOT_GROUP_KIND_1, &args![data]).u32();
        let linked_id = if e.vcall(query, SLOT_QUERY_LINKED, &args![]).u32() != 0 {
            let linked = e.vcall(query, SLOT_QUERY_LINKED, &args![]).u32();
            form_id(e, linked)
        } else {
            NO_LINKED_ID
        };
        let main = e.vcall(query, SLOT_QUERY_MAIN, &args![]).u32();
        let main_id = form_id(e, main);
        let tested = e.vcall(group, SLOT_TESTED_KIND_1, &args![]).u32();
        return e.call(TEST_IDS, &args![tested, main_id, linked_id]).u32() != 0;
    }
    true
}

// Typed from 0054fd70
/// `TESObjectCELL::GetScaleBasedOnLocation` (Xbox PDB, `thiscall(cell, target, data type, query)`,
/// `ret 0xc`): the scale the exterior cell's regions give at `target`, between 0 and 1. Over the
/// cell's regions (`GetRegionList(cell, 1)`) but those with form flag 0x20, each one's enabled data
/// of `data type` counts when its priority (+6, for a data whose byte at +4 is set) is above the best
/// so far, or, without that byte, while no priority was chosen. The largest scale of the region's
/// areas (each at most 1) is taken until it is above 0; a region that gives none is passed over. A
/// data with the byte sets the best priority and starts the smallest scale again. Data of type 2 or
/// 6 must pass its query's test, and then the rest of the areas join the largest. The result is the
/// smallest of those, 0 outside 0..=1; 0 for an interior cell or one without regions.
pub fn scale_based_on_location(
    e: &mut Engine,
    this: u32,
    target: u32,
    data_type: u32,
    query: u32,
) -> f32 {
    let regions = e.call(CELL_GET_REGION_LIST, &args![this, 1u32]).u32();
    let mut node = if regions != 0 {
        regions.wrapping_add(REGION_LIST_HEAD)
    } else {
        0
    };
    if is_interior(e, this) || node == 0 {
        return 0.0;
    }
    let mut best_priority: i32 = -1;
    let mut best = x87_quiet(e.global::<f32>(FLOAT_MAX));
    while node != 0 && node_item(e, node) != 0 {
        let region = node_item(e, node);
        if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, region)) {
            node = node_next(e, node);
            continue;
        }
        let mut accumulated = 0.0f32;
        let region = node_item(e, node);
        let data_list = typed_call!(
            ai::FAMILY,
            0x0096_11e0,
            ai::actor_frame::word_at_18(e, Ptr::new(region))
        );
        let data = e
            .call(REGION_DATA_LIST_FIND, &args![data_list, data_type])
            .u32();
        if data == 0 || !e.vcall(data, SLOT_DATA_ENABLED, &args![]).bool() {
            node = node_next(e, node);
            continue;
        }
        if has_priority(e, data) {
            let priority = i32::from(e.call(REGION_DATA_PRIORITY, &args![data]).u8());
            if priority <= best_priority {
                node = node_next(e, node);
                continue;
            }
        } else if best_priority >= 0 {
            node = node_next(e, node);
            continue;
        }
        let region = node_item(e, node);
        let mut area_node = typed_call!(
            pathing::FAMILY,
            0x0044_1110,
            pathing::location::world_space(e, Ptr::new(region))
        );
        let zero = e.global::<f64>(DOUBLE_ZERO);
        while area_node != 0
            && node_item(e, area_node) != 0
            && f64::from(accumulated).partial_cmp(&zero) != Some(std::cmp::Ordering::Greater)
        {
            accumulated = fold_area_scale(e, area_node, target, accumulated);
            area_node = node_next(e, area_node);
        }
        // `JP` past the skip: above zero, or unordered.
        let zero = e.global::<f64>(DOUBLE_ZERO);
        if matches!(
            f64::from(accumulated).partial_cmp(&zero),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        ) {
            node = node_next(e, node);
            continue;
        }
        if has_priority(e, data) {
            best = x87_quiet(e.global::<f32>(FLOAT_MAX));
            best_priority = i32::from(e.call(REGION_DATA_PRIORITY, &args![data]).u8());
        }
        if !data_passes_query(e, data, query) {
            node = node_next(e, node);
            continue;
        }
        while area_node != 0 && node_item(e, area_node) != 0 {
            accumulated = fold_area_scale(e, area_node, target, accumulated);
            area_node = node_next(e, area_node);
        }
        best = typed_call!(
            draw_f::FAMILY,
            0x0040_ebd0,
            draw_f::helpers::float_min(e, best, accumulated)
        );
        node = node_next(e, node);
    }
    if f64::from(best) < e.global::<f64>(DOUBLE_ZERO) {
        best = 0.0;
    }
    if f64::from(best) > e.global::<f64>(DOUBLE_ONE) {
        best = 0.0;
    }
    best
}

/// Whether the region data has a priority: its byte at +4 (`004f1540`).
#[inline]
fn has_priority(e: &mut Engine, data: u32) -> bool {
    typed_call!(
        dispatch::FAMILY,
        0x004f_1540,
        dispatch::refs::extra_kind(e, Ptr::new(data))
    ) != 0
}

// Typed from 005510f0
/// The cell the unit's static at `011c7a60` holds (`cdecl()`).
pub fn tracked_cell(e: &mut Engine) -> u32 {
    e.global(TRACKED_CELL)
}

// Typed from 00551100
/// The unit's static at `011c7a60` set (`cdecl(cell)`).
pub fn set_tracked_cell(e: &mut Engine, cell: u32) {
    e.set_global(TRACKED_CELL, cell);
}

// Typed from 00551420
/// Whether the cell has its temp data (`thiscall(cell)`): bit 0x10 of `cCellFlags` (+0x24).
pub fn has_temp_data(e: &mut Engine, this: u32) -> bool {
    e.mem.u8(this.wrapping_add(CELL_FLAGS)) & HAS_TEMP_DATA != 0
}

// Typed from 00551440
/// `TESObjectCELL::SetHasTempData` (Xbox PDB, `thiscall(cell, flag)`, `ret 4`): bit 0x10 of
/// `cCellFlags` (+0x24) set or cleared.
pub fn set_has_temp_data(e: &mut Engine, this: u32, flag: u8) {
    let at = this.wrapping_add(CELL_FLAGS);
    let flags = e.mem.u8(at);
    let flags = if flag != 0 {
        flags | HAS_TEMP_DATA
    } else {
        flags & !HAS_TEMP_DATA
    };
    e.mem.set_u8(at, flags);
}

// Typed from 00551480
/// `TESObjectCELL::SetLowestProcessToMiddleLow` (Xbox PDB, `thiscall(cell, flag)`, `ret 4`): a count
/// of requests in the cell's extra data entry of type 9 (+0xc). The first request makes the entry
/// (0x10 bytes, `0040f410`), adds it, and under the cell's lock puts each actor of the cell's
/// references (the cast to `Actor`) that is not flagged 0x800, has a process (+0x68) and is at the
/// process level 3 on the process lists' temp change list. The count goes up with `flag` and down
/// without it; at 0 the entry is removed.
pub fn set_lowest_process_to_middle_low(e: &mut Engine, this: u32, flag: u8) {
    let list = this.wrapping_add(CELL_EXTRA_LIST);
    let mut entry = middle_low_entry(e, list);
    if entry == 0 && flag != 0 {
        let raw = typed_call!(
            crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, MIDDLE_LOW_SIZE)
        )
        .addr();
        entry = if raw != 0 {
            e.call(MIDDLE_LOW_NEW, &args![raw]).u32()
        } else {
            0
        };
        typed_call!(FAMILY, 0x0040_ff60, extra_list::add_extra(e, list, entry));
        typed_call!(
            game_update::FAMILY,
            0x0054_1ac0,
            game_update::cells::cell_lock_enter(e, this)
        );
        let mut node = e.call(CELL_REFERENCES, &args![this]).u32();
        while node != 0 && node_item(e, node) != 0 {
            let item = node_item(e, node);
            let actor = e
                .call(
                    RT_DYNAMIC_CAST,
                    &args![item, 0u32, RTTI_TES_OBJECT_REFR, RTTI_ACTOR, 0u32],
                )
                .u32();
            node = node_next(e, node);
            if actor != 0
                && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
                && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
                && typed_call!(
                    ai::FAMILY,
                    0x0093_1850,
                    ai::mobile_object::current_process_type(e, Ptr::new(actor))
                ) == PROCESS_MIDDLE_LOW
            {
                typed_call!(
                    ai::FAMILY,
                    0x0096_e870,
                    ai::process_lists::add_to_temp_change_list(e, Ptr::new(PROCESS_LISTS), actor)
                );
            }
        }
        typed_call!(
            game_update::FAMILY,
            0x0054_1ae0,
            game_update::cells::cell_lock_leave(e, this)
        );
    }
    if entry != 0 {
        let at = entry.wrapping_add(MIDDLE_LOW_COUNT);
        let count = e.mem.u32(at);
        let count = if flag != 0 {
            count.wrapping_add(1)
        } else {
            count.wrapping_sub(1)
        };
        e.mem.set_u32(at, count);
        if e.mem.u32(at) == 0 {
            typed_call!(
                FAMILY,
                0x0041_0020,
                extra_list::remove_extra(e, list, entry, true)
            );
        }
    }
}

// Typed from 00551620
/// `TESObjectCELL::GetLowestProcessMiddleLow` (Xbox PDB, `thiscall(cell)`): whether the cell's extra
/// data has an entry of type 9.
pub fn lowest_process_middle_low(e: &mut Engine, this: u32) -> bool {
    let list = this.wrapping_add(CELL_EXTRA_LIST);
    middle_low_entry(e, list) != 0
}

/// The cell's extra data entry of type 9 (`BaseExtraList::GetExtraData`, `00410220`), or 0.
#[inline]
fn middle_low_entry(e: &mut Engine, list: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0041_0220,
        dispatch::extra::get_extra_data(e, Ptr::new(list), EXTRA_MIDDLE_LOW)
    )
    .addr()
}

// Typed from 00551650
/// The cell's editor id set from `text` (`thiscall(cell, text)`, `ret 4`) when the text is not
/// empty, into its extra data (`0041c6f0`). Answers true.
pub fn set_editor_id(e: &mut Engine, this: u32, text: u32) -> bool {
    if typed_call!(
        forms::FAMILY,
        0x0044_a670,
        forms::debug_string::text_length(e, text)
    ) != 0
    {
        let list = this.wrapping_add(CELL_EXTRA_LIST);
        typed_call!(
            extra_data::FAMILY,
            0x0041_c6f0,
            extra_data::cell_data::set_editor_id(e, list, text)
        );
    }
    true
}

// Typed from 00551680
/// The thread's byte at +0x25d of its TLS block (`cdecl()`).
pub fn thread_byte_25d(e: &mut Engine) -> u8 {
    let block = e.tls();
    e.mem.u8(block.wrapping_add(TLS_BYTE))
}

// Typed from 005516a0
/// The thread's byte at +0x25d of its TLS block set (`cdecl(value)`).
pub fn set_thread_byte_25d(e: &mut Engine, value: u8) {
    let block = e.tls();
    e.mem.set_u8(block.wrapping_add(TLS_BYTE), value);
}

// Typed from 005516c0
/// Whether the cell is persistent (`thiscall(cell)`): form flag 0x400 (`0044ddc0`).
pub fn is_persistent(e: &mut Engine, this: u32) -> bool {
    form_flags(e, this) & FORM_PERSISTENT != 0
}

// Typed from 005516f0
/// `TESObjectCELL::SetPersistentCell` (Xbox PDB, `thiscall(cell, flag)`, `ret 4`): form flag 0x400
/// set or cleared, the flags written back with `00403550`.
pub fn set_persistent_cell(e: &mut Engine, this: u32, flag: u8) {
    let flags = form_flags(e, this);
    let flags = if flag != 0 {
        flags | FORM_PERSISTENT
    } else {
        flags & !FORM_PERSISTENT
    };
    typed_call!(FAMILY, 0x0040_3550, extra_list::set_next(e, this, flags));
}

// Typed from 00551740
/// The cell's editor id (`thiscall(cell)`): the text of its extra data (`0041c7c0`, asked twice as
/// the exe asks) when it has one, else for an exterior cell the text of the object at `011ca130`
/// (`00403df0`), for an interior one `00451cb0`'s answer.
pub fn editor_id(e: &mut Engine, this: u32) -> u32 {
    let list = this.wrapping_add(CELL_EXTRA_LIST);
    let text = |e: &mut Engine| {
        typed_call!(
            extra_data::FAMILY,
            0x0041_c7c0,
            extra_data::cell_data::editor_id_text(e, list)
        )
    };
    if text(e) != 0 {
        return text(e);
    }
    if is_interior(e, this) {
        e.call(INTERIOR_NAME, &args![this]).u32()
    } else {
        typed_call!(
            game_update::FAMILY,
            0x0040_3df0,
            game_update::readers::setting_string(e, EXTERIOR_NAME_SETTING)
        )
    }
}

// Typed from 00551790
/// `TESObjectCELL::GetFormDetailedString` (Xbox PDB, `thiscall(cell, string)`, `ret 4`): the cell
/// written into the string object `string` with `00406f60`: an interior cell as its name (slot 0x130) and form id; an
/// exterior cell also with its grid and, when it has a world space, the world space's name and form
/// id.
pub fn form_detailed_string(e: &mut Engine, this: u32, string: u32) {
    if is_interior(e, this) {
        let id = form_id(e, this);
        let name = e.vcall(this, SLOT_NAME, &args![]).u32();
        e.call(FORMAT_TEXT, &args![string, FORMAT_INTERIOR, name, id]);
        return;
    }
    let world = typed_call!(FAMILY, 0x0054_ddd0, world_space(e, this));
    if world != 0 {
        let world_id = form_id(e, world);
        let world_name = e.vcall(world, SLOT_NAME, &args![]).u32();
        let y = grid_y(e, this);
        let x = grid_x(e, this);
        let id = form_id(e, this);
        let name = e.vcall(this, SLOT_NAME, &args![]).u32();
        e.call(
            FORMAT_TEXT,
            &args![
                string,
                FORMAT_EXTERIOR,
                name,
                id,
                x,
                y,
                world_name,
                world_id
            ],
        );
    } else {
        let y = grid_y(e, this);
        let x = grid_x(e, this);
        let id = form_id(e, this);
        let name = e.vcall(this, SLOT_NAME, &args![]).u32();
        e.call(FORMAT_TEXT, &args![string, FORMAT_NO_WORLD, name, id, x, y]);
    }
}

// Typed from 00552380
/// The unit's word at `011d5c44` (`cdecl()`).
pub fn unit_word(e: &mut Engine) -> u32 {
    e.global(UNIT_WORD)
}
