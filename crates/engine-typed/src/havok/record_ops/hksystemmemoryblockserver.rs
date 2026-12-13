use super::layouts::HkSystemMemoryBlockServer;
use engine_core::prelude::*;

// Typed from 00d603f0
pub fn hk_system_memory_block_server_recommend_size(
    e: &mut Engine,
    this: Ptr<HkSystemMemoryBlockServer>,
    size: u32,
) -> u32 {
    let limit = e.get(this, HkSystemMemoryBlockServer::m_memoryLimit);
    if limit != 0 {
        let room = limit.wrapping_sub(e.get(this, HkSystemMemoryBlockServer::m_memoryUsed));
        if room >= size {
            return room;
        }
        return size;
    }
    let base = e.get(this, HkSystemMemoryBlockServer::m_recommendedSize);
    if size < base {
        return base;
    }
    size.wrapping_add(0x7fff) & 0xffff_8000
}

// Typed from 00d60420
pub fn hk_system_memory_block_server_allocate(
    e: &mut Engine,
    this: Ptr<HkSystemMemoryBlockServer>,
    size: u32,
    granted: Ptr,
) -> u32 {
    let limit = e.get(this, HkSystemMemoryBlockServer::m_memoryLimit);
    let used = e.get(this, HkSystemMemoryBlockServer::m_memoryUsed);
    if limit != 0 && used.wrapping_add(size) > limit {
        return 0;
    }
    e.mem.set_u32(granted.addr(), size);
    e.set(
        this,
        HkSystemMemoryBlockServer::m_memoryUsed,
        used.wrapping_add(size),
    );
    let allocator = e.get(this, HkSystemMemoryBlockServer::m_allocator);
    e.vcall(allocator, 4, &args![size]).u32()
}

// Typed from 00d60460
pub fn hk_system_memory_block_server_free(
    e: &mut Engine,
    this: Ptr<HkSystemMemoryBlockServer>,
    block: Ptr,
    size: u32,
) -> u32 {
    let used = e.get(this, HkSystemMemoryBlockServer::m_memoryUsed);
    e.set(
        this,
        HkSystemMemoryBlockServer::m_memoryUsed,
        used.wrapping_sub(size),
    );
    let allocator = e.get(this, HkSystemMemoryBlockServer::m_allocator);
    e.vcall(allocator, 8, &args![block, size]).u32()
}

// Typed from 00d60480
pub fn hk_system_memory_block_server_get_total_available_memory(
    e: &mut Engine,
    this: Ptr<HkSystemMemoryBlockServer>,
) -> i32 {
    let limit = e.get(this, HkSystemMemoryBlockServer::m_memoryLimit);
    if limit == 0 {
        return -1;
    }
    limit.wrapping_sub(e.get(this, HkSystemMemoryBlockServer::m_memoryUsed)) as i32
}

// Typed from 00d604a0
pub fn hk_system_memory_block_server_set_memory_limit(
    e: &mut Engine,
    this: Ptr<HkSystemMemoryBlockServer>,
    result: Ptr,
    limit: u32,
) -> Ptr {
    if limit == 0 {
        e.set(this, HkSystemMemoryBlockServer::m_memoryLimit, 0);
        e.mem.set_u8(result.addr(), 1);
        return result;
    }
    if e.get(this, HkSystemMemoryBlockServer::m_memoryUsed) > limit {
        e.mem.set_u8(result.addr(), 0);
        return result;
    }
    e.set(this, HkSystemMemoryBlockServer::m_memoryLimit, limit);
    e.mem.set_u8(result.addr(), 1);
    result
}

// Typed from 00d604e0
pub fn hk_system_memory_block_server_critical_alloc(
    e: &mut Engine,
    this: Ptr<HkSystemMemoryBlockServer>,
    size: u32,
) -> u32 {
    let allocator = e.get(this, HkSystemMemoryBlockServer::m_allocator);
    e.vcall(allocator, 4, &args![size]).u32()
}
