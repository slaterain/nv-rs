use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEM_COPY: u32 = 0x00cb_1260;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const NOT_OWNED: u32 = 0x8000_0000;
fn release_block_array(e: &mut Engine, track: u32) {
    let allocator = router_allocator(e);
    let flags = e.mem.u32(track + 0x10);
    e.mem.set_u32(track + 0xc, 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(track + 8);
        e.vcall(
            allocator,
            0x10,
            &args![data, (flags & CAPACITY_MASK).wrapping_mul(4)],
        );
    }
}
// Typed from 00d46660
pub fn memory_track_read(e: &mut Engine, this: Ptr, dest: u32, size: i32, offset: i32) {
    let t = this.addr();
    let block_size = e.mem.u32(t) as i32;
    let mut block = offset / block_size;
    let mut offset = offset.wrapping_sub(block_size.wrapping_mul(block));
    let mut dest = dest;
    let mut size = size;
    if size > 0 {
        loop {
            let held = if block < (e.mem.u32(t + 0xc) as i32).wrapping_sub(1) {
                e.mem.u32(t)
            } else {
                e.mem.u32(t + 4)
            };
            let available = held.wrapping_sub(offset as u32) as i32;
            let source = e
                .mem
                .u32(
                    e.mem
                        .u32(t + 8)
                        .wrapping_add((block as u32).wrapping_mul(4)),
                )
                .wrapping_add(offset as u32);
            if size <= available {
                e.call(MEM_COPY, &args![dest, source, size as u32]);
                return;
            }
            e.call(MEM_COPY, &args![dest, source, available as u32]);
            dest = dest.wrapping_add(available as u32);
            size = size.wrapping_sub(available);
            block = block.wrapping_add(1);
            offset = 0;
            if size <= 0 {
                return;
            }
        }
    }
}

// Typed from 00d467c0
pub fn memory_track_write(e: &mut Engine, this: Ptr, source: u32, size: i32) {
    if size <= 0 {
        return;
    }
    let t = this.addr();
    let array = t + 8;
    // Byte offset of the last block's pointer in the block array.
    let mut last = e.mem.u32(t + 0xc).wrapping_sub(1).wrapping_mul(4);
    let mut source = source;
    let mut size = size;
    loop {
        let block_size = e.mem.u32(t);
        let mut space = block_size.wrapping_sub(e.mem.u32(t + 4)) as i32;
        if space == 0 {
            let allocator = router_allocator(e);
            let fresh = e.vcall(allocator, 4, &args![block_size]).u32();
            let allocator = router_allocator(e);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
            if e.mem.u32(array + 4) as i32 == capacity {
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(array),
                        4u32 as i32
                    )
                );
            }
            let count = e.mem.u32(array + 4);
            let data = e.mem.u32(array);
            e.mem
                .set_u32(data.wrapping_add(count.wrapping_mul(4)), fresh);
            e.mem.set_u32(array + 4, count.wrapping_add(1));
            last = last.wrapping_add(4);
            space = e.mem.u32(t) as i32;
            e.mem.set_u32(t + 4, 0);
        }
        let destination = e
            .mem
            .u32(e.mem.u32(array).wrapping_add(last))
            .wrapping_add(e.mem.u32(t + 4));
        if size <= space {
            e.call(MEM_COPY, &args![destination, source, size as u32]);
            e.mem
                .set_u32(t + 4, e.mem.u32(t + 4).wrapping_add(size as u32));
            return;
        }
        e.call(MEM_COPY, &args![destination, source, space as u32]);
        size = size.wrapping_sub(space);
        source = source.wrapping_add(space as u32);
        let block_size = e.mem.u32(t);
        e.mem.set_u32(t + 4, block_size);
        if size <= 0 {
            return;
        }
    }
}

// Typed from 00d469e0
pub fn memory_track_clear(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let mut index = 0u32;
    if (e.mem.u32(t + 0xc) as i32) > 0 {
        loop {
            let block_size = e.mem.u32(t);
            let block = e
                .mem
                .u32(e.mem.u32(t + 8).wrapping_add(index.wrapping_mul(4)));
            let allocator = router_allocator(e);
            e.vcall(allocator, 8, &args![block, block_size]);
            index = index.wrapping_add(1);
            if (index as i32) >= (e.mem.u32(t + 0xc) as i32) {
                break;
            }
        }
    }
    release_block_array(e, t);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t + 0x10, NOT_OWNED);
    e.mem.set_u32(t + 4, e.mem.u32(t));
}
