use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn pool_release(
    e: &mut Engine,
    pool: u32,
    item: u32,
    span: u32,
    count_offset: u32,
    block_size: u32,
    break_address: u32,
) {
    if item == 0 {
        return;
    }
    let mut index = 0;
    while index < e.mem.i32(pool + 4) {
        let blocks = e.mem.u32(pool);
        let block = e.mem.u32(blocks.wrapping_add(4 * index as u32));
        if item >= block && item <= block.wrapping_add(span) {
            let remaining = e.mem.i32(block + count_offset).wrapping_sub(1);
            e.mem.set_i32(block + count_offset, remaining);
            if remaining != 0 {
                return;
            }
            let blocks = e.mem.u32(pool);
            let block = e.mem.u32(blocks.wrapping_add(4 * index as u32));
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.vcall(allocator, 8, &args![block, block_size]);
            let count = e.mem.i32(pool + 4).wrapping_sub(1);
            e.mem.set_i32(pool + 4, count);
            if count != index {
                let blocks = e.mem.u32(pool);
                let last = e.mem.u32(blocks.wrapping_add(4 * count as u32));
                e.mem.set_u32(blocks.wrapping_add(4 * index as u32), last);
            }
            return;
        }
        index += 1;
    }
    report_text(
        e,
        MESSAGE_POOL_ITEM,
        3,
        0x9035_5365,
        POOL_REPORT_FILE,
        0xaf,
        Some(break_address),
    );
}
const MESSAGE_POOL_ITEM: u32 = 0x010d_365c;
const POOL_REPORT_FILE: u32 = 0x010d_35f0;
fn report_text(
    e: &mut Engine,
    message: u32,
    severity: u32,
    id: u32,
    file: u32,
    line: u32,
    break_address: Option<u32>,
) {
    e.with_stack(0x20, |e, builder| {
        e.with_stack(0x200, |e, buffer| {
            let (builder, buffer) = (builder.addr(), buffer.addr());
            typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(builder), buffer, 0x200u32));
            typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(builder), Ptr::new(message)));
            let sink = e.global::<u32>(REPORT_SINK);
            let answer = e
                .vcall(sink, 0xc, &args![severity, id, buffer, file, line])
                .u32();
            if let Some(address) = break_address {
                if answer != 0 {
                    panic!("INT3 at {address:08x} (assertion break)");
                }
            }
            typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(builder)));
        });
    });
}
const REPORT_SINK: u32 = 0x0126_8360;
fn pool_free_blocks(e: &mut Engine, pool: u32, block_size: u32) {
    let mut index = 0;
    while index < e.mem.i32(pool + 4) {
        let blocks = e.mem.u32(pool);
        let block = e.mem.u32(blocks.wrapping_add(4 * index as u32));
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![block, block_size]);
        index += 1;
    }
}
fn pool_release_blocks_array(e: &mut Engine, pool: u32) {
    e.mem.set_u32(pool + 4, 0);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(pool + 8);
    e.mem.set_u32(pool + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(pool);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(pool + 8, 0x8000_0000);
    e.mem.set_u32(pool, 0);
}
// Typed from 00d7adb0
pub fn hk_geometry_processing_pool_allocator_vertex_release(e: &mut Engine, this: Ptr, item: u32) {
    pool_release(e, this.addr(), item, 0x7c0, 0x804, 0x808, 0x00d7_ae32);
}

// Typed from 00d7aea0
pub fn pool_release_counts_down_and_frees_an_empty_block_3(e: &mut Engine, this: Ptr, item: u32) {
    pool_release(e, this.addr(), item, 0x8b8, 0x904, 0x908, 0x00d7_af22);
}

// Typed from 00d7c200
pub fn pool_clearing_frees_the_blocks_and_forgets_the_items_1(e: &mut Engine, this: Ptr) {
    pool_free_blocks(e, this.addr(), 0x808);
    e.mem.set_u32(this.addr() + 4, 0);
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
}

// Typed from 00d7c250
pub fn pool_clearing_frees_the_blocks_and_forgets_the_items_2(e: &mut Engine, this: Ptr) {
    pool_free_blocks(e, this.addr(), 0x908);
    e.mem.set_u32(this.addr() + 4, 0);
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
}

// Typed from 00d7c850
pub fn pool_destruction_also_frees_the_block_list_1(e: &mut Engine, this: Ptr) {
    pool_free_blocks(e, this.addr(), 0x808);
    pool_release_blocks_array(e, this.addr());
}

// Typed from 00d7c8d0
pub fn pool_destruction_also_frees_the_block_list_2(e: &mut Engine, this: Ptr) {
    pool_free_blocks(e, this.addr(), 0x908);
    pool_release_blocks_array(e, this.addr());
}
