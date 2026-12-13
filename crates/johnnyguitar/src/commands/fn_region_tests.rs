//! Tests of `fn_region`'s commands, called through their records.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{call, s};

/// The opcode is its slot's command.
#[test]
fn the_opcode_is_its_slot() {
    let slot = crate::table::slot(SET_REGION_MAP_NAME).unwrap();
    assert_eq!(slot.name, "SetRegionMapName");
}

/// SetRegionMapName, as TweaksTTW calls it: a region without map data gets it, after its other
/// data, and the next call renames the same data; another form answers 0.
#[test]
fn a_region_takes_its_map_name() {
    let (mut e, _) = engine(true);
    e.register_double(MAP_DATA_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], MAP_DATA_VTABLE);
        a[0].into_ret()
    });
    e.register_double(0x0040_37f0, |e, a| {
        let text = e.mem.cstr(a[1]);
        let copy = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(copy, &text);
        e.mem.set_u32(a[0], copy);
        1u32.into_ret()
    });
    let region = form(&mut e, REGION_VTABLE, 0x3e, 0x0010_0030);
    let other = class(&mut e, false, false);
    let cell = form(&mut e, other, 0x39, 0x0010_0031);
    let weather = e.mem.alloc(0x10);
    e.mem.set_u32(weather, 0x0102_3e18);
    let data = list(&mut e, &[weather]);
    e.mem.set_u32(region + REGION_DATA, data);
    refs(&mut e, &[region, cell]);
    let op = SET_REGION_MAP_NAME;
    let (_, result) = call(&mut e, op, &[r(1), s(b"The Democracy of Rosie")]);
    assert_eq!(result, 1.0);
    let items = crate::systems::list_items(&e, data);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0], weather);
    let name = |e: &Engine| text(e, e.mem.u32(items[1] + MAP_NAME));
    assert_eq!(name(&e), b"The Democracy of Rosie");
    let (_, result) = call(&mut e, op, &[r(1), s(b"The Kingdom of Bob")]);
    assert_eq!(result, 1.0);
    assert_eq!(crate::systems::list_items(&e, data), items);
    assert_eq!(name(&e), b"The Kingdom of Bob");
    let (_, result) = call(&mut e, op, &[r(2), s(b"x")]);
    assert_eq!(result, 0.0);
}
