//! `JG/functions/fn_region.cpp` (JohnnyGuitar NVSE 5.28), the region commands built so far: a
//! region's name on the map (`SetRegionMapName`); by topic, a region's weather data and map name
//! ([`weathers`]).

pub mod weathers;

use super::Handlers;
use crate::systems::{heap_alloc, list_add_at, string_set, LIST_END};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_REGION_MAP_NAME, set_region_map_name, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_REGION_MAP_NAME: u32 = 0x31bd;

/// `TESRegion`'s vtable (what `IS_TYPE` compares), its data list (+0x18, a `tList` of region
/// data), and `TESRegionDataMap`'s vtable, size, constructor (`004F3CA0`, `thiscall`) and name (+8,
/// a `BSStringT<char>`).
const REGION_VTABLE: u32 = 0x0102_397c;
const REGION_DATA: u32 = 0x18;
const MAP_DATA_VTABLE: u32 = 0x0102_3d28;
const MAP_DATA_SIZE: u32 = 0x10;
const MAP_DATA_CONSTRUCT: u32 = 0x004f_3ca0;
const MAP_NAME: u32 = 8;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp: GetMapData.
/// The region data list's map data, 0 for none or an empty list.
fn map_data(e: &Engine, list: u32) -> u32 {
    if e.mem.u32(list) == 0 {
        return 0;
    }
    crate::systems::list_items(e, list)
        .into_iter()
        .find(|&data| data != 0 && e.mem.u32(data) == MAP_DATA_VTABLE)
        .unwrap_or(0)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_SetRegionMapName_Execute.
/// The region's map name, in new map data for a region without one: the result 1 when set, else 0
/// (not a region, a failed read). Not saved: a script sets it again in each run of the game.
fn set_region_map_name(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let region = read.form(0);
    let name = nvse::commands::arg_in_buffer(e, &read, 1, 260, "SetRegionMapName");
    if !read.ok || region == 0 || crate::systems::vtable(e, region) != REGION_VTABLE {
        return handled(true);
    }
    // No data list: nothing (5.28 reads it unchecked).
    let list = e.mem.u32(region + REGION_DATA);
    if list == 0 {
        return handled(true);
    }
    let mut data = map_data(e, list);
    let new = data == 0;
    if new {
        data = heap_alloc(e, MAP_DATA_SIZE);
        e.call(MAP_DATA_CONSTRUCT, &args![data]);
    }
    string_set(e, data + MAP_NAME, &name);
    if new {
        list_add_at(e, list, data, LIST_END);
    }
    a.set_result(e, 1.0);
    handled(true)
}

#[cfg(test)]
#[path = "fn_region_tests.rs"]
mod tests;
