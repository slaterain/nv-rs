use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PROCESS_TAG: u32 = 0x0126_9010;
const COLOUR_AT_3C: u32 = 0x0126_9018;
const COLOUR_AT_40: u32 = 0x0126_9014;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const VTABLE_ENTITY_LISTENER: u32 = 0x010d_20ac;
const VTABLE_ENTITY_LISTENER_BASE: u32 = 0x0102_f13c;
const VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_209c;
const VTABLE_POST_SIMULATION_LISTENER_BASE: u32 = 0x010c_cf7c;
const VTABLE_SECOND_BASE: u32 = 0x010d_20d8;
const VTABLE_THIRD_BASE: u32 = 0x010d_20c8;
const VTABLE_VIEWER: u32 = 0x010d_20f8;
// Typed from 00d68a70
pub fn lookup_finds_the_entry_of_a_key(e: &mut Engine, this: Ptr, key: u32) -> i32 {
    let this = this.addr();
    let size = e.mem.i32(this + 0x34);
    let data = e.mem.u32(this + 0x30);
    for index in 0..size.max(0) {
        let entry = e.mem.u32(data + index as u32 * 4);
        if e.mem.u32(entry) == key {
            return index;
        }
    }
    -1
}

// Typed from 00d68aa0
pub fn removing_an_entity_takes_its_id_out_of_the_entry(e: &mut Engine, this: Ptr, entity: Ptr) {
    let (this, entity) = (this.addr(), entity.addr());
    if e.mem.u32(entity + 0x10) == 0 {
        return;
    }
    let key = e.mem.u32(entity + 8);
    let index = typed_call!(
        FAMILY,
        0x00d6_8a70,
        crate::havok::utility_ops::hkpconvexradiusviewer::lookup_finds_the_entry_of_a_key(
            e,
            Ptr::<()>::new(this - 0x28),
            key
        )
    );
    if index < 0 {
        return;
    }
    let entry = e.mem.u32(e.mem.u32(this + 8) + index as u32 * 4);
    let handler = e.mem.u32(this - 0x10);
    let tag: u32 = e.global(PROCESS_TAG);
    let id = entity + 0x13;
    e.vcall(handler, 0x14, &args![id, tag, 0u32]);
    let count = e.mem.i32(entry + 8);
    let data = e.mem.u32(entry + 4);
    for position in 0..count.max(0) {
        if e.mem.u32(data + position as u32 * 4) == id {
            let last = count - 1;
            e.mem.set_i32(entry + 8, last);
            if last != position {
                let moved = e.mem.u32(data + last as u32 * 4);
                e.mem.set_u32(data + position as u32 * 4, moved);
            }
            return;
        }
    }
}

// Typed from 00d68b20
pub fn clearing_an_entry_removes_all_its_geometries(e: &mut Engine, this: Ptr, index: u32) {
    let this = this.addr();
    let entry = e.mem.u32(e.mem.u32(this + 0x30) + index * 4);
    let mut position = 0;
    while position < e.mem.i32(entry + 8) {
        let handler = e.mem.u32(this + 0x18);
        let tag: u32 = e.global(PROCESS_TAG);
        let id = e.mem.u32(e.mem.u32(entry + 4) + position as u32 * 4);
        e.vcall(handler, 0x14, &args![id, tag, 0u32]);
        position += 1;
    }
    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(entry + 8, 0);
}

// Typed from 00d68b90
pub fn constructor_installs_the_vtables_and_colours(
    e: &mut Engine,
    this: Ptr,
    process_list: u32,
) -> Ptr {
    let this = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(
            e,
            Ptr::new(this),
            Ptr::new(process_list)
        )
    );
    let colour_3c: u32 = e.global(COLOUR_AT_3C);
    let colour_40: u32 = e.global(COLOUR_AT_40);
    e.mem.set_u32(this + 0x28, VTABLE_ENTITY_LISTENER_BASE);
    e.mem
        .set_u32(this + 0x2c, VTABLE_POST_SIMULATION_LISTENER_BASE);
    e.mem.set_u32(this, VTABLE_VIEWER);
    e.mem.set_u32(this + 8, VTABLE_SECOND_BASE);
    e.mem.set_u32(this + 0x20, VTABLE_THIRD_BASE);
    e.mem.set_u32(this + 0x28, VTABLE_ENTITY_LISTENER);
    e.mem.set_u32(this + 0x2c, VTABLE_POST_SIMULATION_LISTENER);
    e.mem.set_u32(this + 0x30, 0);
    e.mem.set_u32(this + 0x34, 0);
    e.mem.set_u32(this + 0x38, EMPTY_CAPACITY);
    e.mem.set_u32(this + 0x3c, colour_3c);
    e.mem.set_u32(this + 0x40, colour_40);
    Ptr::new(this)
}
