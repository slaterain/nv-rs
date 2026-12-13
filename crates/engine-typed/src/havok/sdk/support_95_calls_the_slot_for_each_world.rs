use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00d634e0
pub fn calls_the_slot_for_each_world(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let mut container = e.mem.u32(at.wrapping_add(0x1c));
    if container == 0 || e.mem.i32(container.wrapping_add(0x70)) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let worlds = e.mem.u32(container.wrapping_add(0x6c));
        let world = e.mem.u32(worlds.wrapping_add(index.wrapping_mul(4)));
        e.vcall(at.wrapping_add(0x18), 4, &args![world]);
        container = e.mem.u32(at.wrapping_add(0x1c));
        index = index.wrapping_add(1);
        if (index as i32) >= e.mem.i32(container.wrapping_add(0x70)) {
            break;
        }
    }
}

// Typed from 00d63520
pub fn registers_the_listeners_and_replays_the_entities(e: &mut Engine, this: Ptr, world: Ptr) {
    let at = this.addr();
    let whole = at.wrapping_sub(0x20);
    let first = if whole != 0 { at.wrapping_add(8) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_37a0,
        crate::havok::hkpworld_b::push_action_listener(e, world, first)
    );
    let second = if whole != 0 { at.wrapping_add(0xc) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(e, world, second)
    );
    let list = typed_call!(
        FAMILY,
        0x00c9_29e0,
        crate::havok::hkpworld_e::create_physics_system(e, world)
    )
    .addr();
    let mut index = 0u32;
    if e.mem.i32(list.wrapping_add(0x24)) > 0 {
        loop {
            let data = e.mem.u32(list.wrapping_add(0x20));
            let entity = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
            e.vcall(at.wrapping_add(8), 4, &args![entity]);
            index = index.wrapping_add(1);
            if (index as i32) >= e.mem.i32(list.wrapping_add(0x24)) {
                break;
            }
        }
    }
    e.call(REMOVE_REFERENCE, &args![list]);
}

// Typed from 00d63590
pub fn swaps_the_last_element_into_the_hole(e: &mut Engine, this: Ptr, object: u32) {
    let at = this.addr();
    let size = e.mem.i32(at.wrapping_add(0xc));
    if size <= 0 {
        return;
    }
    let data = e.mem.u32(at.wrapping_add(8));
    let mut index = 0i32;
    loop {
        if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == object {
            break;
        }
        index = index.wrapping_add(1);
        if index >= size {
            return;
        }
    }
    // The search cannot end on -1; the exe tests it all the same.
    if index == -1 {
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
    e.call(REMOVE_REFERENCE, &args![object]);
}
