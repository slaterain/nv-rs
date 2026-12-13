use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e063e0
pub fn hkp_constraint_chain_instance_action_entity_removed_callback(
    e: &mut Engine,
    this: Ptr,
    entity: Ptr,
) {
    let instance = e.mem.u32(this.addr() + 0x18);
    e.vcall(instance, 0x10, &args![entity]);
}

// Typed from 00e063f0
pub fn hkp_constraint_chain_instance_action_get_entities(e: &mut Engine, this: Ptr, out: Ptr) {
    let chain = e.mem.u32(this.addr() + 0x18);
    let source = chain + 0x38;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let out = out.addr();
    let flags = e.mem.u32(out + 8);
    let capacity = flags & 0x3fff_ffff;
    if (capacity as i32) < e.mem.i32(source + 4) {
        if (flags as i32) >= 0 {
            let data = e.mem.u32(out);
            e.vcall(allocator, 0x10, &args![data, capacity.wrapping_mul(4)]);
        }
        let wanted = e.mem.u32(source + 4).wrapping_mul(4);
        let (block, bytes) = e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), wanted);
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            (block, e.mem.i32(size.addr()))
        });
        e.mem.set_u32(out, block);
        // CDQ / AND 3 / ADD / SAR 2: signed division by 4.
        e.mem
            .set_i32(out + 8, bytes.wrapping_add((bytes >> 31) & 3) >> 2);
    }
    let count = e.mem.i32(source + 4);
    let data = e.mem.u32(out);
    e.mem.set_i32(out + 4, count);
    let from = e.mem.u32(source);
    for index in 0..count.max(0) as u32 {
        let value = e.mem.u32(from + 4 * index);
        e.mem.set_u32(data + 4 * index, value);
    }
}
