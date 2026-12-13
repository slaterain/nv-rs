//! Tests of `fn_region::weathers`' commands, called through their records, on regions built in the
//! test's memory (`TESRegion`'s data list pointer at +0x18; a data's vtable, override and priority
//! at +4 and +6, its weather list or map name at +8).

use super::*;
use crate::test_support::*;
use nvse::vars::{self, Data, Key};
use std::cell::RefCell;
use std::rc::Rc;

const TYPE_WEATHER: u8 = 0x35;
const TYPE_GLOBAL: u8 = 0x06;
const EDITOR_ID_FN: u32 = 0x0fff_0040;

/// A form of the vtable, type byte and id, script reference `index` set to it.
fn new_ref(e: &mut Engine, index: u16, vtable: u32, kind: u8, id: u32) -> u32 {
    let f = e.mem.alloc(0x40);
    e.mem.set_u32(f, vtable);
    e.mem.set_u8(f + 4, kind);
    e.mem.set_u32(f + 0xc, id);
    script_ref(e, index, f);
    f
}

/// A `tList` of the items, its head node first.
fn list(e: &mut Engine, items: &[u32]) -> u32 {
    let head = e.mem.alloc(8);
    fill(e, head, items);
    head
}

/// The items into the list headed at `head`.
fn fill(e: &mut Engine, head: u32, items: &[u32]) {
    let mut node = head;
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(node, item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

fn items(e: &Engine, head: u32) -> Vec<u32> {
    let mut found = Vec::new();
    let mut node = head;
    while node != 0 {
        found.push(e.mem.u32(node));
        node = e.mem.u32(node + 4);
    }
    found
}

fn entry(e: &mut Engine, weather: u32, chance: u32, global: u32) -> u32 {
    let at = e.mem.alloc(0xc);
    e.mem.set_u32(at, weather);
    e.mem.set_u32(at + 4, chance);
    e.mem.set_u32(at + 8, global);
    at
}

/// A region (script reference `index`) holding a map data and a weather data of the entries; the
/// two datas.
fn region(e: &mut Engine, index: u16, entries: &[u32]) -> (u32, u32) {
    let region = new_ref(e, index, VTBL_REGION, 0x4c, 0x700);
    let map = e.mem.alloc(0x10);
    e.mem.set_u32(map, VTBL_REGION_DATA_MAP);
    let data = e.mem.alloc(0x10);
    e.mem.set_u32(data, VTBL_REGION_DATA_WEATHER);
    fill(e, data + 8, entries);
    let datas = list(e, &[map, data]);
    e.mem.set_u32(region + 0x18, datas);
    (map, data)
}

/// Stand-ins for the game heap's allocator and free, the freed blocks in the answer.
fn heap(e: &mut Engine) -> Rc<RefCell<Vec<u32>>> {
    e.register_double(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
    let freed = Rc::new(RefCell::new(Vec::new()));
    let f = freed.clone();
    e.register_double(0x00aa_4060, move |_, a| {
        f.borrow_mut().push(a[1]);
        Ret::default()
    });
    freed
}

/// A stand-in console that records each print's format.
fn capture_console(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u8>>>> {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        p.borrow_mut().push(e.mem.cstr(a[1]));
        Ret::default()
    });
    printed
}

fn forms_of(e: &mut Engine, array: f64) -> Vec<u32> {
    let id = array as u32;
    let len = vars::array(e, id).expect("an array").len();
    (0..len)
        .map(|i| {
            match vars::get_element(e, id, &Key::Number(i as f64))
                .unwrap()
                .data
            {
                Data::Form(f) => f,
                other => panic!("not a form: {other:?}"),
            }
        })
        .collect()
}

/// Each opcode is its `fn_region` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_REGION_WEATHER_OVERRIDE, "GetRegionWeatherOverride"),
        (SET_REGION_WEATHER_OVERRIDE, "SetRegionWeatherOverride"),
        (GET_REGION_WEATHER_PRIORITY, "GetRegionWeatherPriority"),
        (SET_REGION_WEATHER_PRIORITY, "SetRegionWeatherPriority"),
        (IS_WEATHER_IN_REGION, "IsWeatherInRegion"),
        (REMOVE_REGION_WEATHER, "RemoveRegionWeather"),
        (ADD_REGION_WEATHER, "AddRegionWeather"),
        (GET_REGION_WEATHERS, "GetRegionWeathers"),
        (CLEAR_REGION_WEATHERS, "ClearRegionWeathers"),
        (GET_REGION_MAP_NAME, "GetRegionMapName"),
        (GET_NTH_REGION_WEATHER_TYPE, "GetNthRegionWeatherType"),
        (GET_NTH_REGION_WEATHER_CHANCE, "GetNthRegionWeatherChance"),
        (GET_NTH_REGION_WEATHER_GLOBAL, "GetNthRegionWeatherGlobal"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_region"));
    }
}

/// The override flag and priority: set, read back and echoed; the priority only from 0 to 100; a
/// form that is not a region or a region without weather data answers 0 and is left alone.
#[test]
fn override_and_priority_are_set_and_read() {
    let mut e = engine(true);
    let printed = capture_console(&mut e);
    let (_, data) = region(&mut e, 1, &[]);
    new_ref(&mut e, 2, VTBL_WEATHER, TYPE_WEATHER, 1);
    let bare = new_ref(&mut e, 3, VTBL_REGION, 0x4c, 2);
    let empty = e.mem.alloc(8);
    e.mem.set_u32(bare + 0x18, empty);

    let set = |e: &mut Engine, opcode, index, v| call(e, opcode, &[form_arg(index), int(v)]).1;
    assert_eq!(set(&mut e, SET_REGION_WEATHER_OVERRIDE, 1, 5), 1.0);
    assert_eq!(e.mem.u8(data + 4), 1);
    assert_eq!(
        call(&mut e, GET_REGION_WEATHER_OVERRIDE, &[form_arg(1)]).1,
        1.0
    );
    assert_eq!(set(&mut e, SET_REGION_WEATHER_OVERRIDE, 1, 0), 1.0);
    assert_eq!(e.mem.u8(data + 4), 0);

    assert_eq!(set(&mut e, SET_REGION_WEATHER_PRIORITY, 1, 100), 1.0);
    assert_eq!(set(&mut e, SET_REGION_WEATHER_PRIORITY, 1, 101), 0.0);
    assert_eq!(set(&mut e, SET_REGION_WEATHER_PRIORITY, 1, -1), 0.0);
    assert_eq!(
        call(&mut e, GET_REGION_WEATHER_PRIORITY, &[form_arg(1)]).1,
        100.0
    );
    assert_eq!(
        *printed.borrow(),
        vec![
            b"GetRegionWeatherOverride >> %.f".to_vec(),
            b"GetRegionWeatherPriority >> %.f".to_vec()
        ]
    );

    for index in [2, 3] {
        assert_eq!(set(&mut e, SET_REGION_WEATHER_OVERRIDE, index, 1), 0.0);
        assert_eq!(set(&mut e, SET_REGION_WEATHER_PRIORITY, index, 1), 0.0);
        let args = [form_arg(index)];
        assert_eq!(call(&mut e, GET_REGION_WEATHER_OVERRIDE, &args).1, 0.0);
        assert_eq!(call(&mut e, GET_REGION_WEATHER_PRIORITY, &args).1, 0.0);
    }
    assert_eq!(printed.borrow().len(), 2);
}

/// AddRegionWeather puts a new entry at the front, once per weather; IsWeatherInRegion and
/// RemoveRegionWeather find it, with their console lines; GetRegionWeathers lists the weathers
/// and prints their editor ids.
#[test]
fn weathers_are_added_found_listed_and_removed() {
    let mut e = engine(true);
    let printed = capture_console(&mut e);
    let freed = heap(&mut e);
    if !e.mem.is_mapped(VTBL_WEATHER) {
        e.map(VTBL_WEATHER & !0xfff, 0x2000);
    }
    e.mem.set_u32(VTBL_WEATHER + 0x130, EDITOR_ID_FN);
    let name = e.mem.alloc(8);
    e.mem.write(name, b"Sunny\0");
    e.register_double(EDITOR_ID_FN, move |_, _| name.into_ret());

    let (_, data) = region(&mut e, 1, &[]);
    let first = new_ref(&mut e, 2, VTBL_WEATHER, TYPE_WEATHER, 0xa1);
    let second = new_ref(&mut e, 3, VTBL_WEATHER, TYPE_WEATHER, 0xa2);
    let global = new_ref(&mut e, 4, 0, TYPE_GLOBAL, 0xb1);

    let add = [form_arg(1), form_arg(2), int(30)];
    assert_eq!(call(&mut e, ADD_REGION_WEATHER, &add).1, 1.0);
    assert_eq!(call(&mut e, ADD_REGION_WEATHER, &add).1, 0.0);
    let add = [form_arg(1), form_arg(3), int(70), form_arg(4)];
    assert_eq!(call(&mut e, ADD_REGION_WEATHER, &add).1, 1.0);
    let entries = items(&e, data + 8);
    assert_eq!(entries.len(), 2);
    let fields = |e: &Engine, at: u32| (e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8));
    assert_eq!(fields(&e, entries[0]), (second, 70, global));
    assert_eq!(fields(&e, entries[1]), (first, 30, 0));

    let (_, array) = call(&mut e, GET_REGION_WEATHERS, &[form_arg(1)]);
    assert_eq!(forms_of(&mut e, array), vec![0xa2, 0xa1]);
    assert_eq!(*printed.borrow(), vec![b"Sunny".to_vec(); 2]);
    printed.borrow_mut().clear();

    let pair = [form_arg(1), form_arg(2)];
    assert_eq!(call(&mut e, IS_WEATHER_IN_REGION, &pair).1, 1.0);
    assert_eq!(call(&mut e, REMOVE_REGION_WEATHER, &pair).1, 1.0);
    assert_eq!(items(&e, data + 8), vec![entries[0], 0]);
    assert!(
        freed.borrow().is_empty(),
        "the last node and the entry stay"
    );
    assert_eq!(call(&mut e, IS_WEATHER_IN_REGION, &pair).1, 0.0);
    assert_eq!(call(&mut e, REMOVE_REGION_WEATHER, &pair).1, 0.0);
    assert_eq!(
        *printed.borrow(),
        vec![
            b"The weather is found in Region Data".to_vec(),
            b"The weather is removed from Region Data".to_vec(),
            b"The weather is NOT found in Region Data".to_vec(),
            b"The weather is NOT found in Region Data".to_vec()
        ]
    );

    let next = e.mem.u32(data + 12);
    assert_eq!(
        call(&mut e, REMOVE_REGION_WEATHER, &[form_arg(1), form_arg(3)]).1,
        1.0
    );
    assert_eq!(items(&e, data + 8), vec![0]);
    assert_eq!(*freed.borrow(), vec![next]);

    for args in [[form_arg(1), form_arg(4)], [form_arg(2), form_arg(2)]] {
        assert_eq!(call(&mut e, REMOVE_REGION_WEATHER, &args).1, 0.0);
        assert_eq!(call(&mut e, IS_WEATHER_IN_REGION, &args).1, 0.0);
        let add = [args[0].clone(), args[1].clone(), int(1)];
        assert_eq!(call(&mut e, ADD_REGION_WEATHER, &add).1, 0.0);
    }
    let (_, array) = call(&mut e, GET_REGION_WEATHERS, &[form_arg(2)]);
    assert_eq!(forms_of(&mut e, array), Vec::<u32>::new());
}

/// ClearRegionWeathers empties a list of one, and of a longer list keeps the first entry, freeing
/// the others and their nodes.
#[test]
fn clearing_a_longer_list_keeps_its_first_entry() {
    let mut e = engine(true);
    let freed = heap(&mut e);
    let entries: Vec<u32> = (0..3).map(|i| entry(&mut e, 0x100 + i, 1, 0)).collect();
    let (_, data) = region(&mut e, 1, &entries);
    let second = e.mem.u32(data + 12);
    let third = e.mem.u32(second + 4);
    assert_eq!(call(&mut e, CLEAR_REGION_WEATHERS, &[form_arg(1)]).1, 1.0);
    assert_eq!(items(&e, data + 8), vec![entries[0]]);
    assert_eq!(*freed.borrow(), vec![entries[1], third, entries[2], second]);

    freed.borrow_mut().clear();
    assert_eq!(call(&mut e, CLEAR_REGION_WEATHERS, &[form_arg(1)]).1, 1.0);
    assert_eq!(items(&e, data + 8), vec![0]);
    assert_eq!(*freed.borrow(), vec![entries[0]]);

    new_ref(&mut e, 2, VTBL_WEATHER, TYPE_WEATHER, 1);
    assert_eq!(call(&mut e, CLEAR_REGION_WEATHERS, &[form_arg(2)]).1, 0.0);
}

/// The nth getters read entries from index 1 on, never the first; the chance and global need a
/// chance other than 0.
#[test]
fn nth_weather_getters_start_at_the_second_entry() {
    let mut e = engine(true);
    let weather = new_ref(&mut e, 2, VTBL_WEATHER, TYPE_WEATHER, 0xa1);
    let global = new_ref(&mut e, 3, 0, TYPE_GLOBAL, 0xb1);
    let entries = [
        entry(&mut e, weather, 10, global),
        entry(&mut e, weather, 40, global),
        entry(&mut e, weather, 0, global),
        entry(&mut e, weather, 5, 0),
    ];
    region(&mut e, 1, &entries);
    let mut read = |opcode, index| {
        e.mem.set_f64(RESULT, 0.0);
        call(&mut e, opcode, &[form_arg(1), int(index)]);
        e.mem.f64(RESULT)
    };
    for index in [-1, 0, 4] {
        assert_eq!(read(GET_NTH_REGION_WEATHER_TYPE, index), 0.0);
        assert_eq!(read(GET_NTH_REGION_WEATHER_CHANCE, index), 0.0);
        assert_eq!(read(GET_NTH_REGION_WEATHER_GLOBAL, index), 0.0);
    }
    let id = |v: f64| v.to_bits() as u32;
    assert_eq!(id(read(GET_NTH_REGION_WEATHER_TYPE, 1)), 0xa1);
    assert_eq!(read(GET_NTH_REGION_WEATHER_CHANCE, 1), 40.0);
    assert_eq!(id(read(GET_NTH_REGION_WEATHER_GLOBAL, 1)), 0xb1);
    assert_eq!(id(read(GET_NTH_REGION_WEATHER_TYPE, 2)), 0xa1);
    assert_eq!(read(GET_NTH_REGION_WEATHER_CHANCE, 2), 0.0);
    assert_eq!(read(GET_NTH_REGION_WEATHER_GLOBAL, 2), 0.0);
    assert_eq!(read(GET_NTH_REGION_WEATHER_GLOBAL, 3), 0.0);
}

/// GetRegionMapName assigns the map data's name, "" for a name of length 0.
#[test]
fn map_name_is_the_map_datas() {
    let mut e = engine(true);
    let (map, _) = region(&mut e, 1, &[]);
    let text = e.mem.alloc(8);
    e.mem.write(text, b"Primm\0");
    e.mem.set_u32(map + 8, text);
    e.mem.set_u16(map + 12, 5);
    let (_, id) = call(&mut e, GET_REGION_MAP_NAME, &[form_arg(1)]);
    assert_eq!(vars::string(&e, id as u32).unwrap(), b"Primm");
    e.mem.set_u16(map + 12, 0);
    let (_, id) = call(&mut e, GET_REGION_MAP_NAME, &[form_arg(1)]);
    assert_eq!(vars::string(&e, id as u32).unwrap(), b"");
    new_ref(&mut e, 2, VTBL_WEATHER, TYPE_WEATHER, 1);
    assert_eq!(call(&mut e, GET_REGION_MAP_NAME, &[form_arg(2)]).1, 0.0);
}
