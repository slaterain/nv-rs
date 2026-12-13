use engine_core::prelude::*;

// Typed from 00d5ee60
pub fn hk_leak_detect_allocator_get_memory_statistics(
    e: &mut Engine,
    this: Ptr,
    stats: u32,
) -> u32 {
    let child = e.mem.u32(this.addr() + 0x30);
    e.vcall(child, 0x28, &args![stats]).u32()
}
