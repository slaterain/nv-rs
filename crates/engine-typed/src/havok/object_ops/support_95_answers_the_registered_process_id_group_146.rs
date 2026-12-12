use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MOUSE_PICKING_PROCESS_ID: u32 = 0x0126_8ff8;
fn push_word_with(e: &mut Engine, array: u32, value: u32, allocator_slot: u32) {
    make_room_with(e, array, 4, allocator_slot);
    let size = e.mem.u32(array.wrapping_add(4));
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
}
fn make_room_with(e: &mut Engine, array: u32, element_size: u32, allocator_slot: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array.wrapping_add(8)) & CAPACITY_MASK;
    if e.mem.u32(array.wrapping_add(4)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(allocator_slot));
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;

const ENTITY_LISTENER_BASE_VTABLE: u32 = 0x0102_f13c;
const INERTIA_VTABLE_ENTITY_LISTENER: u32 = 0x010d_1d34;
const INERTIA_VTABLE_FILTER: u32 = 0x010d_1d50;
const INERTIA_VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_1d24;
const INERTIA_VTABLE_PROCESS: u32 = 0x010d_1d60;
const INERTIA_VTABLE_VIEWER: u32 = 0x010d_1d80;
const POST_SIMULATION_LISTENER_BASE_VTABLE: u32 = 0x010c_cf7c;
// Typed from 00d66ed0
pub fn answers_the_registered_process_id(e: &mut Engine) -> u32 {
    e.global(MOUSE_PICKING_PROCESS_ID)
}

// Typed from 00d67170
pub fn swaps_the_last_entity_into_the_hole(e: &mut Engine, this: Ptr, entity: u32) {
    let at = this.addr();
    let size = e.mem.i32(at.wrapping_add(0xc));
    if size <= 0 {
        return;
    }
    let data = e.mem.u32(at.wrapping_add(8));
    let mut index = 0i32;
    loop {
        if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == entity {
            break;
        }
        index = index.wrapping_add(1);
        if index >= size {
            return;
        }
    }
    // The search cannot end on a negative index; the exe tests it all the same.
    if index < 0 {
        return;
    }
    let last = e.mem.u32(at.wrapping_add(0xc)).wrapping_sub(1);
    e.mem.set_u32(at.wrapping_add(0xc), last);
    if last as i32 != index {
        let data = e.mem.u32(at.wrapping_add(8));
        let moved = e.mem.u32(data.wrapping_add(last.wrapping_mul(4)));
        e.mem
            .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), moved);
    }
}

// Typed from 00d671b0
pub fn appends_and_grows_when_full(e: &mut Engine, this: Ptr, entity: u32) {
    push_word_with(e, this.addr().wrapping_add(8), entity, 0x10);
}

// Typed from 00d671f0
pub fn sets_up_the_inertia_viewer(e: &mut Engine, this: Ptr, contexts: Ptr) -> Ptr {
    let at = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(e, this, contexts)
    );
    e.mem
        .set_u32(at.wrapping_add(0x28), ENTITY_LISTENER_BASE_VTABLE);
    e.mem
        .set_u32(at.wrapping_add(0x2c), POST_SIMULATION_LISTENER_BASE_VTABLE);
    e.mem.set_u32(at, INERTIA_VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), INERTIA_VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), INERTIA_VTABLE_FILTER);
    e.mem
        .set_u32(at.wrapping_add(0x28), INERTIA_VTABLE_ENTITY_LISTENER);
    e.mem.set_u32(
        at.wrapping_add(0x2c),
        INERTIA_VTABLE_POST_SIMULATION_LISTENER,
    );
    e.mem.set_u32(at.wrapping_add(0x30), 0);
    e.mem.set_u32(at.wrapping_add(0x34), 0);
    e.mem.set_u32(at.wrapping_add(0x38), 0x8000_0000);
    e.mem.set_u32(at.wrapping_add(0x3c), 0);
    e.mem.set_u32(at.wrapping_add(0x40), 0);
    e.mem.set_u32(at.wrapping_add(0x44), 0x8000_0000);
    this
}
