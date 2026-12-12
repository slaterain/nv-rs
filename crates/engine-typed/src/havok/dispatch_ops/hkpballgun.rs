use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BALL_GUN_VTABLE: u32 = 0x010e_c174;
const BASE_CONSTRUCT_FLAGGED: u32 = 0x00e4_66a0;
const MAX_BULLETS: u32 = 0x30;
const QUEUE: u32 = 0x50;
const QUEUE_CONSTRUCT: u32 = 0x00e4_6e80;
const QUEUE_SET_CAPACITY: u32 = 0x00e4_5460;
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn deallocate(e: &mut Engine, block: u32, size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 8, &args![block, size]);
}
// Typed from 00e46f20
pub fn flagged_constructor_makes_the_queue_only_when_the_flag_is_set(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let gun = this.addr();
    e.call(BASE_CONSTRUCT_FLAGGED, &args![this, flag]);
    e.mem.set_u32(gun, BALL_GUN_VTABLE);
    if flag != 0 {
        e.mem.set_u8(gun + 8, 1);
        let block = allocate(e, 0x14);
        let queue = if block != 0 {
            e.call(QUEUE_CONSTRUCT, &args![block]).u32()
        } else {
            0
        };
        e.mem.set_u32(gun + QUEUE, queue);
        let capacity = e.mem.u32(gun + MAX_BULLETS);
        e.call(QUEUE_SET_CAPACITY, &args![queue, capacity]);
    }
    this
}

// Typed from 00e47390
pub fn queue_release_storage(e: &mut Engine, this: Ptr) {
    let queue = this.addr();
    let capacity = e.mem.u32(queue + 4);
    if capacity != 0 {
        let data = e.mem.u32(queue);
        deallocate(e, data, capacity.wrapping_mul(4));
    }
}
