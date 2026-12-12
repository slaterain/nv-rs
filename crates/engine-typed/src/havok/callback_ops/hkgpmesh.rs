use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn pool_release_blocks(e: &mut Engine, pool: u32, block_size: u32) {
    let mut index = 0;
    while index < e.mem.i32(pool + 4) {
        let data = e.mem.u32(pool);
        let block = e.mem.u32(data + 4 * index as u32);
        let allocator = memory_allocator(e);
        e.vcall(allocator, 8, &args![block, block_size]);
        index += 1;
    }
    e.mem.set_u32(pool + 4, 0);
    e.mem.set_u32(pool + POOL_HEAD, 0);
    e.mem.set_u32(pool + POOL_COUNT, 0);
}
const POOL_COUNT: u32 = 0x10;
const POOL_HEAD: u32 = 0x0c;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn pool_new_block(e: &mut Engine, pool: u32, block_size: u32, stride: u32) -> u32 {
    let allocator = memory_allocator(e);
    let block = e.vcall(allocator, 4, &args![block_size]).u32();
    let mut previous = 0u32;
    let mut element = block + block_size - 8 - stride;
    let mut head = 0u32;
    for _ in 0..32 {
        e.mem.set_u32(element, previous);
        head = element;
        previous = element;
        element = element.wrapping_sub(stride);
    }
    e.mem.set_u32(block + block_size - 4, 0);
    e.mem.set_u32(block + block_size - 8, head);
    array_push_word(e, pool, block);
    let size = e.mem.i32(pool + 4);
    if size > 1 {
        let data = e.mem.u32(pool);
        let last_slot = data + (size as u32) * 4 - 4;
        let last = e.mem.u32(last_slot);
        let first = e.mem.u32(data);
        e.mem.set_u32(data, last);
        e.mem.set_u32(last_slot, first);
    }
    block
}
fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data + size * 4, value);
    e.mem.set_u32(array + 4, size + 1);
}
fn pool_destroy(e: &mut Engine, pool: u32, block_size: u32) {
    let mut index = 0;
    while index < e.mem.i32(pool + 4) {
        let data = e.mem.u32(pool);
        let block = e.mem.u32(data + 4 * index as u32);
        let allocator = memory_allocator(e);
        e.vcall(allocator, 8, &args![block, block_size]);
        index += 1;
    }
    e.mem.set_u32(pool + 4, 0);
    let allocator = memory_allocator(e);
    e.mem.set_u32(pool + 4, 0);
    array_free_storage(e, allocator, pool, 4);
    e.mem.set_u32(pool + 8, 0x8000_0000);
    e.mem.set_u32(pool, 0);
}
fn array_free_storage(e: &mut Engine, allocator: u32, array: u32, element_bytes: u32) {
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_bytes);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
// Typed from 00e234e0
pub fn releases_the_blocks_of_a_0xa08_pool(e: &mut Engine, this: Ptr) {
    pool_release_blocks(e, this.addr(), 0xa08);
}

// Typed from 00e23530
pub fn makes_a_block_of_0x50_byte_elements(e: &mut Engine, this: Ptr) -> u32 {
    pool_new_block(e, this.addr(), 0xa08, 0x50)
}

// Typed from 00e23670
pub fn makes_a_block_of_0x14_byte_elements(e: &mut Engine, this: Ptr) -> u32 {
    pool_new_block(e, this.addr(), 0x288, 0x14)
}

// Typed from 00e23710
pub fn makes_a_block_of_0x24_byte_elements(e: &mut Engine, this: Ptr) -> u32 {
    pool_new_block(e, this.addr(), 0x488, 0x24)
}

// Typed from 00e23860
pub fn destroys_a_0xa08_pool(e: &mut Engine, this: Ptr) {
    pool_destroy(e, this.addr(), 0xa08);
}

// Typed from 00e239c0
pub fn releases_the_blocks_of_a_0x288_pool(e: &mut Engine, this: Ptr) {
    pool_release_blocks(e, this.addr(), 0x288);
}

// Typed from 00e23a10
pub fn releases_the_blocks_of_a_0x488_pool(e: &mut Engine, this: Ptr) {
    pool_release_blocks(e, this.addr(), 0x488);
}

// Typed from 00e23c70
pub fn destroys_a_0x388_pool(e: &mut Engine, this: Ptr) {
    pool_destroy(e, this.addr(), 0x388);
}

// Typed from 00e23cf0
pub fn destroys_a_0x288_pool(e: &mut Engine, this: Ptr) {
    pool_destroy(e, this.addr(), 0x288);
}

// Typed from 00e23d70
pub fn destroys_a_0x488_pool(e: &mut Engine, this: Ptr) {
    pool_destroy(e, this.addr(), 0x488);
}
