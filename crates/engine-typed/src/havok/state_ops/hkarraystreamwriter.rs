use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARRAY_LABEL: u32 = 0x010c_c460;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
fn reserve_at_least(e: &mut Engine, array: u32, needed: i32) {
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < needed {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if needed >= doubled { needed } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                1u32 as i32
            )
        );
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const MEM_COPY: u32 = 0x00cb_1260;
const MEM_SET: u32 = 0x00ec_61c0;
// Typed from 00d46770
pub fn array_stream_writer_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    let array = e.mem.u32(this.addr() + 8);
    if array == 0 {
        return;
    }
    let flags = e.mem.u32(array + 8);
    if (flags as i32) < 0 && e.mem.u8(collector.addr() + 0x10) == 0 {
        return;
    }
    let data = e.mem.u32(array);
    let allocated = e
        .call(GET_ALLOCATED_SIZE, &args![data, flags & CAPACITY_MASK])
        .u32();
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    e.vcall(
        collector.addr(),
        0x14,
        &args![3u32, ARRAY_LABEL, data, size, allocated],
    );
}

// Typed from 00d468c0
pub fn array_stream_writer_clear(e: &mut Engine, this: Ptr) {
    let w = this.addr();
    let array = e.mem.u32(w + 8);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(w + 0xc, 0);
    let needed = e.mem.u32(array + 4).wrapping_add(1) as i32;
    reserve_at_least(e, array, needed);
    let array = e.mem.u32(w + 8);
    let data = e.mem.u32(array);
    e.mem.set_u8(data.wrapping_add(e.mem.u32(array + 4)), 0);
}

// Typed from 00d46920
pub fn array_stream_writer_write(e: &mut Engine, this: Ptr, source: u32, count: i32) -> i32 {
    let w = this.addr();
    let array = e.mem.u32(w + 8);
    let size = e.mem.u32(array + 4);
    let remaining = size.wrapping_sub(e.mem.u32(w + 0xc)) as i32;
    if count > remaining {
        let end = size
            .wrapping_sub(remaining as u32)
            .wrapping_add(count as u32);
        reserve_at_least(e, array, end.wrapping_add(1) as i32);
        let array = e.mem.u32(w + 8);
        e.mem.set_u32(array + 4, end);
        let data = e.mem.u32(e.mem.u32(w + 8));
        e.mem.set_u8(end.wrapping_add(data), 0);
    } else {
        let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
        if capacity > size as i32 {
            let data = e.mem.u32(array);
            e.mem.set_u8(size.wrapping_add(data), 0);
        }
    }
    let destination = e.mem.u32(e.mem.u32(w + 8)).wrapping_add(e.mem.u32(w + 0xc));
    e.call(MEM_COPY, &args![destination, source, count as u32]);
    e.mem
        .set_u32(w + 0xc, e.mem.u32(w + 0xc).wrapping_add(count as u32));
    count
}

// Typed from 00d46b30
pub fn array_stream_writer_seek(e: &mut Engine, this: Ptr, offset: i32, whence: u32) -> u32 {
    let w = this.addr();
    let mut target = e.mem.u32(w + 0xc) as i32;
    match whence {
        0 => target = offset,
        1 => target = target.wrapping_add(offset),
        2 => {
            let array = e.mem.u32(w + 8);
            target = (e.mem.u32(array + 4) as i32).wrapping_sub(offset);
        }
        _ => {}
    }
    if target < 0 {
        return 1;
    }
    let array = e.mem.u32(w + 8);
    if target > e.mem.u32(array + 4) as i32 {
        let needed = target.wrapping_add(1);
        reserve_at_least(e, array, needed);
        let size = e.mem.u32(array + 4);
        let data = e.mem.u32(array);
        let extra = (needed as u32).wrapping_sub(size) as i32;
        if extra > 0 {
            e.call(MEM_SET, &args![data.wrapping_add(size), 0u32, extra as u32]);
        }
        e.mem.set_u32(array + 4, needed as u32);
        let array = e.mem.u32(w + 8);
        e.mem.set_u32(array + 4, target as u32);
    }
    e.mem.set_u32(w + 0xc, target as u32);
    0
}
