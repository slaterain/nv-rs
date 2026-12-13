use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn record_island_collidables(
    e: &mut Engine,
    this: Ptr,
    island: u32,
    record: fn(&mut Engine, Ptr, u32),
) {
    let base = this.addr();
    if e.mem.u8(base + 8) == 0 {
        return;
    }
    e.mem.set_u8(base + 0x4d, 1);
    e.mem.set_u8(base + 0x4c, 0);
    let manager = Ptr::new(base.wrapping_sub(0x1c));
    let mut index = 0i32;
    while index < e.mem.i32(island + 0x4c) {
        let list = e.mem.u32(island + 0x48);
        let collidable = e
            .mem
            .u32(list.wrapping_add(4 * index as u32))
            .wrapping_add(0x10);
        if e.mem.u8(collidable + 0x18) == 1 {
            record(e, manager, collidable);
        }
        index += 1;
    }
}
// Typed from 00d089f0
pub fn records_the_flagged_collidables_with_minus_one(e: &mut Engine, this: Ptr, island: u32) {
    record_island_collidables(e, this, island, |e, manager, key| {
        typed_call!(FAMILY,0x00d0_8980,crate::havok::callback_ops::hkpaabbtreeworldmanager::inserts_an_absent_key_with_the_value_minus_one(e, manager, key))
    });
}

// Typed from 00d08a40
pub fn records_the_flagged_collidables_with_one(e: &mut Engine, this: Ptr, island: u32) {
    record_island_collidables(e, this, island, |e, manager, key| {
        typed_call!(FAMILY,0x00d0_8940,crate::havok::callback_ops::hkpaabbtreeworldmanager::inserts_an_absent_key_with_the_value_one(e, manager, key))
    });
}
