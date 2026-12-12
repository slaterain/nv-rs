use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const POSITION: u32 = 0x0c;
const SIZE: u32 = 0x10;
fn stream_is_ok(e: &mut Engine, this: Ptr) -> bool {
    e.with_stack(4, |e, local| {
        let answer = e.vcall(this.addr(), 0xc, &args![local.addr() + 3]).u32();
        e.mem.u8(answer) != 0
    })
}
const BUFFER: u32 = 0x08;
const MARK: u32 = 0x14;
const MEMORY_TYPE: u32 = 0x18;
const MEM_COPY: u32 = 0x00cb_1260;
const READER_VTABLE: u32 = 0x010e_a540;
// Typed from 00e05af0
pub fn hk_memory_stream_reader_skip(e: &mut Engine, this: Ptr, count: i32) -> i32 {
    if !stream_is_ok(e, this) {
        return 0;
    }
    let size = e.mem.u32(this.addr() + SIZE);
    let position = e.mem.u32(this.addr() + POSITION);
    let left = size.wrapping_sub(position) as i32;
    let amount = count.min(left);
    e.mem
        .set_u32(this.addr() + POSITION, position.wrapping_add(amount as u32));
    if amount == 0 && count != 0 {
        e.mem.set_u32(this.addr() + POSITION, size.wrapping_add(1));
    }
    amount
}

// Typed from 00e05b40
pub fn hk_memory_stream_reader_hk_memory_stream_reader(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    memory_type: u32,
) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), READER_VTABLE);
    e.mem.set_u32(this.addr() + POSITION, 0);
    e.mem.set_u32(this.addr() + SIZE, size);
    e.mem.set_u32(this.addr() + MARK, 0xffff_ffff);
    e.mem.set_u32(this.addr() + MEMORY_TYPE, memory_type);
    if memory_type == 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let block = typed_call!(
            FAMILY,
            0x00c8_5690,
            crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(
                e, allocator, size
            )
        );
        e.mem.set_u32(this.addr() + BUFFER, block);
        e.call(MEM_COPY, &args![block, buffer, size]);
    } else {
        e.mem.set_u32(this.addr() + BUFFER, buffer);
    }
    this
}
