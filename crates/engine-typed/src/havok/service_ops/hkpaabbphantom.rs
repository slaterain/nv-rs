use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COPY_PROPERTIES: u32 = 0x00ca_92a0;
fn clone_word_array(e: &mut Engine, allocator: u32, target: u32, source: u32) {
    let capacity_word = e.mem.u32(target + 8);
    let capacity = (capacity_word & 0x3fff_ffff) as i32;
    let source_size = e.mem.i32(source + 4);
    if capacity < source_size {
        if (capacity_word as i32) >= 0 {
            let data = e.mem.u32(target);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity as u32).wrapping_mul(4)],
            );
        }
        let wanted = (source_size as u32).wrapping_mul(4);
        let (block, granted) = e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), wanted);
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            (block, e.mem.i32(size.addr()))
        });
        e.mem.set_u32(target, block);
        e.mem.set_i32(target + 8, granted / 4);
    }
    let source_size = e.mem.i32(source + 4);
    let data = e.mem.u32(target);
    e.mem.set_i32(target + 4, source_size);
    let from = e.mem.u32(source);
    let mut remaining = source_size;
    let mut cursor = data;
    if remaining > 0 {
        loop {
            let word = e.mem.u32(cursor.wrapping_add(from.wrapping_sub(data)));
            e.mem.set_u32(cursor, word);
            cursor = cursor.wrapping_add(4);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}
// Typed from 00cf2d50
pub fn hkp_aabb_phantom_clone(e: &mut Engine, this: Ptr) -> Ptr {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0xe0u32]).u32();
    e.mem.set_u16(block + 4, 0xe0);
    let user_data = e.mem.u32(this.addr() + 0x2c);
    let copy = typed_call!(
        FAMILY,
        0x00cf_2cb0,
        crate::havok::dispatch_ops::hkpaabbphantom::hkp_aabb_phantom_construct(
            e,
            Ptr::new(block),
            Ptr::<()>::new(this.addr() + 0xb0),
            user_data
        )
    )
    .cast::<()>();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    clone_word_array(e, allocator, copy.addr() + 0x8c, this.addr() + 0x8c);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    clone_word_array(e, allocator, copy.addr() + 0x98, this.addr() + 0x98);
    e.call(COPY_PROPERTIES, &args![copy, this]);
    copy
}
