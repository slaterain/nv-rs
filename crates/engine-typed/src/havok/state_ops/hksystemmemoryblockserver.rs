use super::layouts::HkSystemMemoryBlockServer;
use engine_core::prelude::*;

// Typed from 00d60490
pub fn hk_system_memory_block_server_get_memory_limit(
    e: &mut Engine,
    this: Ptr<HkSystemMemoryBlockServer>,
) -> u32 {
    e.get(this, HkSystemMemoryBlockServer::m_memoryLimit)
}

// Typed from 00d604f0
pub fn hk_system_memory_block_server_critical_free(
    e: &mut Engine,
    this: Ptr<HkSystemMemoryBlockServer>,
    block: Ptr,
    size: u32,
) -> u32 {
    let allocator = e.get(this, HkSystemMemoryBlockServer::m_allocator);
    e.vcall(allocator, 8, &args![block, size]).u32()
}
