use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const MAP_REMOVE: u32 = 0x00cb_1fb0;
fn skip_empty_slots(e: &Engine, mut index: i32, mut slot: u32, hash_mod: i32) -> i32 {
    loop {
        if e.mem.u32(slot) != EMPTY_KEY {
            return index;
        }
        index = index.wrapping_add(1);
        slot = slot.wrapping_add(8);
        if index > hash_mod {
            return index;
        }
    }
}
const EMPTY_KEY: u32 = 0xffff_ffff;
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
// Typed from 00d67e30
pub fn removes_the_entities_of_the_world_from_the_map(e: &mut Engine, this: Ptr, world: Ptr) {
    let at = this.addr();
    let world = world.addr();
    let map = at.wrapping_add(0x14);
    e.with_stack(0x10, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
        let hash_mod = e.mem.i32(at.wrapping_add(0x1c));
        let mut index = 0i32;
        if hash_mod >= 0 {
            let data = e.mem.u32(map);
            index = skip_empty_slots(e, index, data, hash_mod);
        }
        let mut count = 0u32;
        if index <= e.mem.i32(at.wrapping_add(0x1c)) {
            loop {
                let data = e.mem.u32(map);
                let key = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(8)));
                if e.mem.u32(key.wrapping_add(8)) == world {
                    push_word_with(e, array, key, 0x10);
                    count = e.mem.u32(array.wrapping_add(4));
                }
                let hash_mod = e.mem.i32(map.wrapping_add(8));
                let mut next = index.wrapping_add(1);
                if next <= hash_mod {
                    let slot = e.mem.u32(map).wrapping_add((next as u32).wrapping_mul(8));
                    next = skip_empty_slots(e, next, slot, hash_mod);
                }
                index = next;
                if index > e.mem.i32(at.wrapping_add(0x1c)) {
                    break;
                }
            }
        }
        let mut position = 0u32;
        if (count as i32) > 0 {
            loop {
                let data = e.mem.u32(array);
                let element = data.wrapping_add(position.wrapping_mul(4));
                let listener = if at.wrapping_sub(0x20) != 0 {
                    at.wrapping_add(0x10)
                } else {
                    0
                };
                let key = e.mem.u32(element);
                typed_call!(FAMILY,0x00c9_c670, crate::havok::sdk::hkpentity::listener_remove_writes_before_the_data_when_absent(e, Ptr::new(key), listener));
                let key = e.mem.u32(element);
                e.call(MAP_REMOVE, &args![map, key]);
                position = position.wrapping_add(1);
                if (position as i32) >= (count as i32) {
                    break;
                }
            }
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        let capacity = e.mem.u32(array.wrapping_add(8));
        e.mem.set_u32(array.wrapping_add(4), 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
    let whole = at.wrapping_sub(0x20);
    let first = if whole != 0 { at.wrapping_add(8) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_1a20,
        crate::havok::hkpworld_b::remove_contact_listener(e, Ptr::new(world), first)
    );
    let second = if whole != 0 { at.wrapping_add(0xc) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(e, Ptr::new(world), second)
    );
}
