use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocate_geometry_block(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![GEOMETRY_BLOCK_SIZE]).u32();
    if block != 0 {
        for array in [0, 0xc] {
            e.mem.set_u32(block + array, 0);
            e.mem.set_u32(block + array + 4, 0);
            e.mem.set_u32(block + array + 8, 0x8000_0000);
        }
    }
    block
}
const GEOMETRY_BLOCK_SIZE: u32 = 0x18;

fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00de57a0
pub fn hk_display_cone_build_geometry(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let block = allocate_geometry_block(e);
    e.mem.set_u32(me + 8, block);
    typed_call!(
        FAMILY,
        0x00de_54b0,
        crate::havok::dispatch_ops::hkdisplaycone::hk_display_cone_generate_cone_vertices(
            e,
            this,
            Ptr::new(block)
        )
    );
    let vertices = e.mem.u32(me + 8);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    if e.mem.u32(vertices + 4) == e.mem.u32(vertices + 8) & 0x3fff_ffff {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(vertices),
                0x10u32 as i32
            )
        );
    }
    let slot = e
        .mem
        .u32(vertices + 4)
        .wrapping_mul(16)
        .wrapping_add(e.mem.u32(vertices));
    copy_vec(e, me + 0x60, slot);
    let counted = e.mem.u32(vertices + 4).wrapping_add(1);
    e.mem.set_u32(vertices + 4, counted);
    let indices = e.mem.u32(me + 8).wrapping_add(0xc);
    let count = e.mem.i32(me + 0x80);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(indices + 8) & 0x3fff_ffff;
    if (capacity as i32) < count {
        let doubled = capacity.wrapping_add(capacity) as i32;
        let new_capacity = count.max(doubled) as u32;
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(indices),
                new_capacity as i32,
                0x10u32 as i32
            )
        );
    }
    e.mem.set_i32(indices + 4, count);
    let mut made = 0i32;
    if count.wrapping_sub(1) > 0 {
        let mut offset = 0u32;
        loop {
            let data = e.mem.u32(e.mem.u32(me + 8).wrapping_add(0xc));
            let record = data.wrapping_add(offset);
            e.mem.set_i32(record, e.mem.i32(me + 0x80));
            e.mem.set_i32(record + 8, made);
            e.mem.set_i32(record + 4, made.wrapping_add(1));
            e.mem.set_i32(record + 0xc, -1);
            made = made.wrapping_add(1);
            let limit = e.mem.i32(me + 0x80).wrapping_sub(1);
            offset = offset.wrapping_add(0x10);
            if made >= limit {
                break;
            }
        }
    }
    let data = e.mem.u32(e.mem.u32(me + 8).wrapping_add(0xc));
    let last = (made as u32).wrapping_mul(16).wrapping_add(data);
    e.mem.set_i32(last + 0xc, -1);
    e.mem.set_i32(last, e.mem.i32(me + 0x80));
    e.mem.set_u32(last + 4, 0);
    e.mem.set_i32(last + 8, made);
}

// Typed from 00de58c0
pub fn hk_display_cone_get_wireframe_geometry(e: &mut Engine, this: Ptr, out: Ptr, allocator: u32) {
    // The temporary array header sits 0x14 bytes into the frame, its inline storage 0x10
    // bytes after it.
    const FRAME: u32 = 0x1024;
    const HEADER: u32 = 0x14;
    const INLINE: u32 = 0x24;
    let me = this.addr();
    e.with_stack(FRAME, |e, frame| {
        let header = frame.addr() + HEADER;
        e.mem.set_u32(header, frame.addr() + INLINE);
        e.mem.set_u32(header + 4, 0);
        e.mem.set_u32(header + 8, 0x8000_0100);
        typed_call!(
            FAMILY,
            0x00de_54b0,
            crate::havok::dispatch_ops::hkdisplaycone::hk_display_cone_generate_cone_vertices(
                e,
                this,
                Ptr::new(header)
            )
        );
        let sides = e.mem.i32(me + 0x80);
        let wanted = sides
            .wrapping_add(sides)
            .wrapping_add(sides)
            .wrapping_add(sides);
        let array = out.addr();
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        if (capacity as i32) < wanted {
            let doubled = capacity.wrapping_add(capacity) as i32;
            let new_capacity = wanted.max(doubled) as u32;
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    new_capacity as i32,
                    0x10u32 as i32
                )
            );
        }
        e.mem.set_i32(array + 4, wanted);
        if e.mem.i32(me + 0x80) > 0 {
            let mut side = 0i32;
            loop {
                let slot = e
                    .mem
                    .u32(array)
                    .wrapping_add((side as u32).wrapping_mul(16 * 4));
                let temporary = e.mem.u32(header);
                let here = temporary.wrapping_add((side as u32).wrapping_mul(16));
                copy_vec(e, me + 0x60, slot);
                copy_vec(e, here, slot + 0x10);
                copy_vec(e, here, slot + 0x20);
                side = side.wrapping_add(1);
                let next = side.wrapping_rem(e.mem.i32(me + 0x80));
                let following = e
                    .mem
                    .u32(header)
                    .wrapping_add((next as u32).wrapping_mul(16));
                copy_vec(e, following, slot + 0x30);
                if side >= e.mem.i32(me + 0x80) {
                    break;
                }
            }
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let pool = e.mem.u32(router + 0x10);
        let capacity_word = e.mem.u32(header + 8);
        e.mem.set_u32(header + 4, 0);
        if capacity_word & 0x8000_0000 == 0 {
            let data = e.mem.u32(header);
            let bytes = (capacity_word & 0x3fff_ffff) << 4;
            e.vcall(pool, 0x10, &args![data, bytes]);
        }
    });
}
