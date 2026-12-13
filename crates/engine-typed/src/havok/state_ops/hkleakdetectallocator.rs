use engine_core::prelude::*;

// Typed from 00d5ee70
pub fn hk_leak_detect_allocator_get_allocated_size(
    e: &mut Engine,
    this: Ptr,
    block: u32,
    bytes: u32,
) -> u32 {
    let child = e.mem.u32(this.addr() + 0x30);
    e.vcall(child, 0x2c, &args![block, bytes]).u32()
}
