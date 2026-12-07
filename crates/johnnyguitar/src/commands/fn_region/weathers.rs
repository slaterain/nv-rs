//! `JG/functions/fn_region.cpp` (JohnnyGuitar NVSE 5.28): a region's weather data, its override
//! flag and priority (`GetRegionWeatherOverride`, `SetRegionWeatherOverride`,
//! `GetRegionWeatherPriority`, `SetRegionWeatherPriority`) and its weather list
//! (`IsWeatherInRegion`, `AddRegionWeather`, `RemoveRegionWeather`, `ClearRegionWeathers`,
//! `GetRegionWeathers`, `GetNthRegionWeatherType`, `GetNthRegionWeatherChance`,
//! `GetNthRegionWeatherGlobal`), and the name of its map data (`GetRegionMapName`).
//!
//! Where JohnnyGuitar reads through a null (a region without a data list, a data or weather node
//! without an item, a missing global or weather), these read nothing there instead.

use crate::commands::{
    append_element, assign_array_result, console_echo, create_array, Element, Handlers,
    CONSOLE_OUTPUT,
};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_REGION_WEATHER_OVERRIDE, get_region_weather_override, None),
    (SET_REGION_WEATHER_OVERRIDE, set_region_weather_override, None),
    (GET_REGION_WEATHER_PRIORITY, get_region_weather_priority, None),
    (SET_REGION_WEATHER_PRIORITY, set_region_weather_priority, None),
    (IS_WEATHER_IN_REGION, is_weather_in_region, None),
    (REMOVE_REGION_WEATHER, remove_region_weather, None),
    (ADD_REGION_WEATHER, add_region_weather, None),
    (GET_REGION_WEATHERS, get_region_weathers, None),
    (CLEAR_REGION_WEATHERS, clear_region_weathers, None),
    (GET_REGION_MAP_NAME, get_region_map_name, None),
    (GET_NTH_REGION_WEATHER_TYPE, get_nth_region_weather_type, None),
    (GET_NTH_REGION_WEATHER_CHANCE, get_nth_region_weather_chance, None),
    (GET_NTH_REGION_WEATHER_GLOBAL, get_nth_region_weather_global, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_REGION_WEATHER_OVERRIDE: u32 = 0x3129;
pub(crate) const SET_REGION_WEATHER_OVERRIDE: u32 = 0x312a;
pub(crate) const GET_REGION_WEATHER_PRIORITY: u32 = 0x312b;
pub(crate) const SET_REGION_WEATHER_PRIORITY: u32 = 0x312c;
pub(crate) const IS_WEATHER_IN_REGION: u32 = 0x312d;
pub(crate) const REMOVE_REGION_WEATHER: u32 = 0x312e;
pub(crate) const ADD_REGION_WEATHER: u32 = 0x312f;
pub(crate) const GET_REGION_WEATHERS: u32 = 0x3130;
pub(crate) const CLEAR_REGION_WEATHERS: u32 = 0x3131;
pub(crate) const GET_REGION_MAP_NAME: u32 = 0x31bc;
pub(crate) const GET_NTH_REGION_WEATHER_TYPE: u32 = 0x31d1;
pub(crate) const GET_NTH_REGION_WEATHER_CHANCE: u32 = 0x31d2;
pub(crate) const GET_NTH_REGION_WEATHER_GLOBAL: u32 = 0x31d3;

/// The classes' vtables (`kVtbl_TESRegion`, `kVtbl_TESWeather`, and the two region data classes
/// JohnnyGuitar compares with; each named so by its RTTI in the exe).
pub(crate) const VTBL_REGION: u32 = 0x0102_397c;
pub(crate) const VTBL_WEATHER: u32 = 0x0103_168c;
pub(crate) const VTBL_REGION_DATA_WEATHER: u32 = 0x0102_3e18;
pub(crate) const VTBL_REGION_DATA_MAP: u32 = 0x0102_3d28;

/// `TESRegion::dataEntries` (+0x18, a pointer to a `tList<TESRegionData>`: its head node in place,
/// each node the item, then the next node).
const REGION_DATA_ENTRIES: u32 = 0x18;
/// `TESRegionData::bOverride` (+4) and `cPriority` (+6); the weather data's `weatherTypes` (+8, a
/// `tList<WeatherEntry>`) and the map data's `mapName` (+8, a `BSString`: the text, its length at
/// +4).
const DATA_OVERRIDE: u32 = 4;
const DATA_PRIORITY: u32 = 6;
const DATA_WEATHERS: u32 = 8;
const DATA_MAP_NAME: u32 = 8;
const STRING_LENGTH: u32 = 4;
/// `WeatherEntry` (0xC bytes): the weather, the chance, the global.
const ENTRY_WEATHER: u32 = 0;
const ENTRY_CHANCE: u32 = 4;
const ENTRY_GLOBAL: u32 = 8;
const ENTRY_SIZE: u32 = 0xc;

/// `TESForm::iFormID` (+0xC) and `GetEditorID` (vtable +0x130).
const FORM_ID: u32 = 0xc;
const GET_EDITOR_ID: u32 = 0x130;

/// `MemoryManager::Allocate` and `Deallocate` (`00AA3E40`, `00AA4060`, `thiscall` on the manager),
/// `BSMemory::malloc` and `free`, and a `ListNode`'s size.
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const NODE_SIZE: u32 = 8;

fn allocate(e: &mut Engine, size: u32) -> u32 {
    let manager = engine_core::units::platform::MEMORY_MANAGER;
    e.call(ALLOCATE, &args![manager, size]).u32()
}

fn free(e: &mut Engine, block: u32) {
    let manager = engine_core::units::platform::MEMORY_MANAGER;
    e.call(DEALLOCATE, &args![manager, block]);
}

fn is_type(e: &Engine, form: u32, vtable: u32) -> bool {
    form != 0 && e.mem.u32(form) == vtable
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp: GetWeatherData and
// GetMapData.
/// The region's first data entry of the class; none when the list's head holds no entry.
fn region_data(e: &Engine, region: u32, vtable: u32) -> Option<u32> {
    let list = e.mem.u32(region + REGION_DATA_ENTRIES);
    if list == 0 || e.mem.u32(list) == 0 {
        return None;
    }
    let mut node = list;
    while node != 0 {
        let data = e.mem.u32(node);
        if data != 0 && e.mem.u32(data) == vtable {
            return Some(data);
        }
        node = e.mem.u32(node + 4);
    }
    None
}

/// The data of the class of the region the first argument names, when that is a region.
fn read_data(e: &Engine, read: &Read, vtable: u32) -> Option<u32> {
    let region = read.form(0);
    if !(read.ok && is_type(e, region, VTBL_REGION)) {
        return None;
    }
    region_data(e, region, vtable)
}

/// The weather data of the region and the weather the first two arguments name.
fn read_data_and_weather(e: &Engine, read: &Read) -> Option<(u32, u32)> {
    let weather = read.form(1);
    let data = read_data(e, read, VTBL_REGION_DATA_WEATHER)?;
    is_type(e, weather, VTBL_WEATHER).then_some((data, weather))
}

/// The first node of the weather list whose entry names the weather.
fn find_weather(e: &Engine, data: u32, weather: u32) -> Option<u32> {
    let mut node = data + DATA_WEATHERS;
    while node != 0 {
        let entry = e.mem.u32(node);
        if entry != 0 && e.mem.u32(entry + ENTRY_WEATHER) == weather {
            return Some(node);
        }
        node = e.mem.u32(node + 4);
    }
    None
}

/// The entry the `GetNthRegionWeather…` commands read: an index of 1 or more (the first entry,
/// index 0, is never read) into a list whose head holds an entry.
fn nth_entry(e: &Engine, read: &Read) -> Option<u32> {
    let index = read.int(1, u32::MAX) as i32;
    let data = read_data(e, read, VTBL_REGION_DATA_WEATHER)?;
    let mut node = data + DATA_WEATHERS;
    if index <= 0 || e.mem.u32(node) == 0 {
        return None;
    }
    for _ in 0..index {
        node = e.mem.u32(node + 4);
        if node == 0 {
            return None;
        }
    }
    Some(e.mem.u32(node)).filter(|&entry| entry != 0)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_GetRegionWeatherOverride_Execute.
/// The weather data's override flag as the result, echoed `GetRegionWeatherOverride >> %.f` in
/// console mode. Not a region or no weather data: nothing written.
fn get_region_weather_override(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if let Some(data) = read_data(e, &read, VTBL_REGION_DATA_WEATHER) {
        let flag = f64::from(e.mem.u8(data + DATA_OVERRIDE));
        a.set_result(e, flag);
        console_echo(e, "GetRegionWeatherOverride >> %.f", &args![flag]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_SetRegionWeatherOverride_Execute.
/// The weather data's override flag set (any number but 0 sets it); the result 1. Not a region or
/// no weather data: the result 0.
fn set_region_weather_override(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let flag = read.int(1, u32::MAX);
    if let Some(data) = read_data(e, &read, VTBL_REGION_DATA_WEATHER) {
        e.mem.set_u8(data + DATA_OVERRIDE, u8::from(flag != 0));
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_GetRegionWeatherPriority_Execute.
/// The weather data's priority as the result, echoed `GetRegionWeatherPriority >> %.f` in console
/// mode. Not a region or no weather data: nothing written.
fn get_region_weather_priority(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if let Some(data) = read_data(e, &read, VTBL_REGION_DATA_WEATHER) {
        let priority = f64::from(e.mem.u8(data + DATA_PRIORITY));
        a.set_result(e, priority);
        console_echo(e, "GetRegionWeatherPriority >> %.f", &args![priority]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_SetRegionWeatherPriority_Execute.
/// The weather data's priority set (0 to 100); the result 1. Out of range, not a region or no
/// weather data: the result 0.
fn set_region_weather_priority(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let priority = read.int(1, u32::MAX) as i32;
    if let Some(data) = read_data(e, &read, VTBL_REGION_DATA_WEATHER) {
        if (0..=100).contains(&priority) {
            e.mem.set_u8(data + DATA_PRIORITY, priority as u8);
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_IsWeatherInRegion_Execute.
/// 1 when the region's weather list names the weather, else 0, each with its console line. Not a
/// region, not a weather or no weather data: nothing written.
fn is_weather_in_region(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if let Some((data, weather)) = read_data_and_weather(e, &read) {
        let found = find_weather(e, data, weather).is_some();
        a.set_result(e, f64::from(u8::from(found)));
        let line = if found {
            "The weather is found in Region Data"
        } else {
            "The weather is NOT found in Region Data"
        };
        console_echo(e, line, &[]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_RemoveRegionWeather_Execute.
/// The first entry naming the weather taken out of the list (`ListNode::RemoveMe`: the node takes
/// its next one's entry and that node is freed; the last node just loses its entry and stays; the
/// entry itself stays allocated, as JohnnyGuitar leaves it); the result 1. Not found: the result
/// 0. Each with its console line.
fn remove_region_weather(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if let Some((data, weather)) = read_data_and_weather(e, &read) {
        let Some(node) = find_weather(e, data, weather) else {
            console_echo(e, "The weather is NOT found in Region Data", &[]);
            return handled(true);
        };
        let next = e.mem.u32(node + 4);
        if next != 0 {
            e.mem.set_u32(node, e.mem.u32(next));
            e.mem.set_u32(node + 4, e.mem.u32(next + 4));
            free(e, next);
        } else {
            e.mem.set_u32(node, 0);
        }
        a.set_result(e, 1.0);
        console_echo(e, "The weather is removed from Region Data", &[]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_AddRegionWeather_Execute.
/// A new entry (the weather, the chance, the global or none) put at the front of the weather list
/// (`tList::Insert`); the result 1. The weather already listed, not a region, not a weather or no
/// weather data: the result 0.
fn add_region_weather(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (chance, global) = (read.int(2, 0), read.form(3));
    let Some((data, weather)) = read_data_and_weather(e, &read) else {
        return handled(true);
    };
    if find_weather(e, data, weather).is_some() {
        return handled(true);
    }
    let entry = allocate(e, ENTRY_SIZE);
    e.mem.set_u32(entry + ENTRY_WEATHER, weather);
    e.mem.set_u32(entry + ENTRY_CHANCE, chance);
    e.mem.set_u32(entry + ENTRY_GLOBAL, global);
    let head = data + DATA_WEATHERS;
    if e.mem.u32(head) != 0 {
        let node = allocate(e, NODE_SIZE);
        e.mem.set_u32(node, e.mem.u32(head));
        e.mem.set_u32(node + 4, e.mem.u32(head + 4));
        e.mem.set_u32(head + 4, node);
    }
    e.mem.set_u32(head, entry);
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_GetRegionWeathers_Execute.
/// An array of the weather list's weathers, in list order, each one's editor id printed in console
/// mode (as the format itself, as JohnnyGuitar prints it). The array is made, and is the result,
/// even when there is nothing to list.
fn get_region_weathers(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let array = create_array(e, a.script);
    assign_array_result(e, &a, array);
    let read = Read::of(e, &a);
    let Some(data) = read_data(e, &read, VTBL_REGION_DATA_WEATHER) else {
        return handled(true);
    };
    let mut node = data + DATA_WEATHERS;
    while node != 0 {
        let entry = e.mem.u32(node);
        if entry != 0 {
            let weather = e.mem.u32(entry + ENTRY_WEATHER);
            append_element(e, array, Element::Form(weather));
            if weather != 0 && e.call(CONSOLE_OUTPUT, &args![]).u32() & 0xff != 0 {
                let at = e.vcall(weather, GET_EDITOR_ID, &args![]).u32();
                let name = e.mem.cstr(at);
                nvse::commands::console_print(e, &String::from_utf8_lossy(&name), &[]);
            }
        }
        node = e.mem.u32(node + 4);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_ClearRegionWeathers_Execute.
/// The weather list's entries and nodes after the head freed; a list of one entry has that entry
/// freed and is left empty, but a longer list keeps its first entry, as JohnnyGuitar leaves it.
/// The result 1. Not a region or no weather data: the result 0.
fn clear_region_weathers(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let Some(data) = read_data(e, &read, VTBL_REGION_DATA_WEATHER) else {
        return handled(true);
    };
    let head = data + DATA_WEATHERS;
    let second = e.mem.u32(head + 4);
    if second == 0 {
        let entry = e.mem.u32(head);
        free(e, entry);
        e.mem.set_u32(head, 0);
    } else {
        loop {
            let entry = e.mem.u32(second);
            free(e, entry);
            let next = e.mem.u32(second + 4);
            if next == 0 {
                break;
            }
            e.mem.set_u32(second, e.mem.u32(next));
            e.mem.set_u32(second + 4, e.mem.u32(next + 4));
            free(e, next);
        }
        free(e, second);
        e.mem.set_u32(head + 4, 0);
    }
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_GetRegionMapName_Execute.
/// The map data's name as the string result ("" when it has none). Not a region or no map data:
/// nothing assigned.
fn get_region_map_name(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if let Some(data) = read_data(e, &read, VTBL_REGION_DATA_MAP) {
        let at = e.mem.u32(data + DATA_MAP_NAME);
        let length = e.mem.u16(data + DATA_MAP_NAME + STRING_LENGTH);
        let name = if at == 0 || length == 0 {
            Vec::new()
        } else {
            e.mem.cstr(at)
        };
        nvse::commands::string::assign_to_string_var(e, &a, &name);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_GetNthRegionWeatherType_Execute.
/// The form id of the nth entry's weather as the form result; nothing written without one.
fn get_nth_region_weather_type(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if let Some(entry) = nth_entry(e, &read) {
        let weather = e.mem.u32(entry + ENTRY_WEATHER);
        if weather != 0 {
            let id = e.mem.u32(weather + FORM_ID);
            a.set_form_result(e, id);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_GetNthRegionWeatherChance_Execute.
/// The nth entry's chance as the result; nothing written without an entry or for a chance of 0.
fn get_nth_region_weather_chance(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if let Some(entry) = nth_entry(e, &read) {
        let chance = e.mem.u32(entry + ENTRY_CHANCE);
        if chance != 0 {
            a.set_result(e, f64::from(chance));
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_region.cpp:
// Cmd_GetNthRegionWeatherGlobal_Execute.
/// The form id of the nth entry's global as the form result; nothing written without an entry,
/// without a global or for a chance of 0 (JohnnyGuitar tests the chance, not the global).
fn get_nth_region_weather_global(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if let Some(entry) = nth_entry(e, &read) {
        let global = e.mem.u32(entry + ENTRY_GLOBAL);
        if e.mem.u32(entry + ENTRY_CHANCE) != 0 && global != 0 {
            let id = e.mem.u32(global + FORM_ID);
            a.set_form_result(e, id);
        }
    }
    handled(true)
}

#[cfg(test)]
#[path = "weathers_tests.rs"]
mod tests;
