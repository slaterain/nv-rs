use engine_core::prelude::*;
const PROFILE_TLS_INDEX: u32 = 0x0126_8108;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
// Typed from 00c85690
pub fn hk_memory_router_easy_alloc(e: &mut Engine, router: u32, size: u32) -> u32 {
    let block = e.vcall(router, 4, &args![size.wrapping_add(0x10)]).u32();
    e.mem.set_u32(block.wrapping_add(4), size);
    e.mem.set_u32(block, router);
    block.wrapping_add(0x10)
}

// Typed from 00c856c0
pub fn hk_memory_router_easy_free(e: &mut Engine, router: u32, block: u32) {
    if block == 0 {
        return;
    }
    let start = block.wrapping_sub(0x10);
    let size = e.mem.u32(start + 4).wrapping_add(0x10);
    e.mem.set_u32(start, 0);
    e.vcall(router, 8, &args![start, size]);
}

// Typed from 00c856f0
pub fn calls_slot_0x30_of_five_objects_in_order(e: &mut Engine, this: Ptr) -> u32 {
    let mut answer = 0;
    for offset in [0x14, 0x1c, 0x10, 0x18, 0xc] {
        let object = e.mem.u32(this.addr() + offset);
        answer = e.vcall(object, 0x30, &args![]).u32();
    }
    answer
}

// Typed from 00c85730
pub fn hk_memory_router_replace_instance(e: &mut Engine, router: u32) -> u32 {
    let index = e.global::<u32>(PROFILE_TLS_INDEX);
    e.call(TLS_SET_VALUE, &args![index, router]).u32()
}
