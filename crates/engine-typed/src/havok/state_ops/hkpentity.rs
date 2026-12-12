use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_EXTENDED_LISTENERS: u32 = 0x214;
fn small_array_remove(e: &mut Engine, array: u32, listener: u32) {
    let count = u32::from(e.mem.u16(array + 4));
    let data = e.mem.u32(array);
    if count != 0 {
        for index in 0..count {
            if e.mem.u32(data + index * 4) == listener {
                e.mem.set_u32(data + index * 4, 0);
                return;
            }
        }
    }
    e.mem.set_u32(data.wrapping_sub(4), 0);
}
fn extended_listeners(e: &mut Engine, entity: u32) -> u32 {
    if e.mem.u32(entity + ENTITY_EXTENDED_LISTENERS) == 0 {
        let allocator = router_allocator(e);
        let block = e.vcall(allocator, 4, &args![0x10u32]).u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
            e.mem.set_u16(block + 4, 0);
            e.mem.set_u16(block + 6, 0x8000);
            e.mem.set_u32(block + 8, 0);
            e.mem.set_u16(block + 0xc, 0);
            e.mem.set_u16(block + 0xe, 0x8000);
        }
        e.mem.set_u32(entity + ENTITY_EXTENDED_LISTENERS, block);
    }
    e.mem.u32(entity + ENTITY_EXTENDED_LISTENERS)
}
fn small_array_add(e: &mut Engine, array: u32, value: u32) {
    let size = u32::from(e.mem.u16(array + 4));
    if size != 0 {
        let data = e.mem.u32(array);
        for index in 0..size {
            if e.mem.u32(data + index * 4) == 0 {
                e.mem.set_u32(data + index * 4, value);
                return;
            }
        }
    }
    if e.mem.u16(array + 4) == e.mem.u16(array + 6) & 0x3fff {
        e.call(SMALL_ARRAY_GROW, &args![array, 4u32]);
    }
    let size = u32::from(e.mem.u16(array + 4));
    let data = e.mem.u32(array);
    e.mem.set_u32(data + size * 4, value);
    let size = e.mem.u16(array + 4);
    e.mem.set_u16(array + 4, size.wrapping_add(1));
}
const SMALL_ARRAY_GROW: u32 = 0x00d0_6cb0;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00c9c0f0
pub fn listener_removal_nulls_the_first_match_or_the_element_before_the_data(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    let block = e.mem.u32(this.addr() + ENTITY_EXTENDED_LISTENERS);
    small_array_remove(e, block, listener);
}

// Typed from 00c9c700
pub fn listener_arrays_reuse_null_entries_and_grow_when_full(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    let block = extended_listeners(e, this.addr());
    small_array_add(e, block, listener);
}
