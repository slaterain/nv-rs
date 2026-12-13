use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d282c0
pub fn hk_union_find_reindex(e: &mut Engine, this: Ptr, map: Ptr, count: u32, output: Ptr) {
    let this = this.addr();
    let map_data = |e: &Engine| e.mem.u32(map.addr());
    let mut i = 0u32;
    while (i as i32) < e.mem.u32(this + 4) as i32 {
        let data = e.mem.u32(e.mem.u32(this));
        let value = e.mem.u32(data + i * 4);
        let mapped = e.mem.u32(map_data(e) + value.wrapping_mul(4));
        e.mem.set_u32(data + i * 4, mapped);
        i += 1;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let chunk_allocator = e.mem.u32(router + 0xc);
    let (scratch, words) = if count != 0 {
        e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), count.wrapping_mul(4));
            let block = e.vcall(chunk_allocator, 0xc, &args![size]).u32();
            let bytes = e.mem.u32(size.addr()) as i32;
            let words = (bytes + (((bytes >> 31) as u32 & 3) as i32)) >> 2;
            (
                block,
                if words == 0 {
                    0x8000_0000
                } else {
                    words as u32
                },
            )
        })
    } else {
        (0, 0x8000_0000)
    };
    if (count as i32) > 0 {
        for k in 0..count {
            e.mem.set_u32(scratch + k * 4, 0);
        }
    }
    let output_count = e.mem.u32(output.addr() + 4) as i32;
    let mut i = 0u32;
    if output_count > 0 {
        loop {
            let slot = e.mem.u32(map_data(e) + i * 4);
            let add_lanes = e.mem.u32(e.mem.u32(output.addr()) + i * 4);
            let at = scratch.wrapping_add(slot.wrapping_mul(4));
            let sum = e.mem.u32(at).wrapping_add(add_lanes);
            e.mem.set_u32(at, sum);
            i += 1;
            if i as i32 >= e.mem.u32(output.addr() + 4) as i32 {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let heap = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(output.addr() + 8) & 0x3fff_ffff) as i32;
    if capacity < count as i32 {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if (count as i32) < doubled {
            doubled
        } else {
            count as i32
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(heap), output, wanted, 4u32 as i32)
        );
    }
    e.mem.set_u32(output.addr() + 4, count);
    let mut i = 0u32;
    while (i as i32) < (count as i32) {
        let value = e.mem.u32(scratch + i * 4);
        let data = e.mem.u32(output.addr());
        e.mem.set_u32(data + i * 4, value);
        i += 1;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let chunk_allocator = e.mem.u32(router + 0xc);
    if (words as i32) >= 0 {
        let bytes = (words & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(chunk_allocator, 0x10, &args![scratch, bytes]);
    }
}
