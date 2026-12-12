use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = heap_allocator(e);
    let flags = e.mem.u32(array.wrapping_add(8));
    e.mem.set_u32(array.wrapping_add(4), 0);
    if flags & NOT_OWNED == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (flags & 0x3fff_ffff).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(8), NOT_OWNED);
}
const NOT_OWNED: u32 = 0x8000_0000;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}
// Typed from 00e50ca0
pub fn arrays_are_emptied_and_only_owned_blocks_are_freed(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    release_array(e, this.wrapping_add(0x3c), 1);
    for offset in [0x30u32, 0x24, 0x18, 0xc] {
        release_array(e, this.wrapping_add(offset), 4);
    }
}

// Typed from 00e51070
pub fn interleave_takes_the_halves_alternately_and_puts_the_router_back(
    e: &mut Engine,
    source: u32,
    target: u32,
    count: i32,
) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let block = e.mem.u32(router);
    let rounded = ((count as u32).wrapping_mul(4).wrapping_add(0x7f)) & 0xffff_ff80;
    e.mem.set_u32(router, rounded.wrapping_add(block));
    if count > 0 {
        for word in 0..count as u32 {
            let value = e.mem.u32(source.wrapping_add(4 * word));
            e.mem.set_u32(block.wrapping_add(4 * word), value);
        }
    }
    let half = count >> 1;
    for i in 0..half.max(0) as u32 {
        let low = e.mem.u32(block.wrapping_add(4 * i));
        e.mem
            .set_u32(target.wrapping_add(8 * i), x87_quiet_bits(low));
        let high = e.mem.u32(block.wrapping_add(4 * (half as u32 + i)));
        e.mem
            .set_u32(target.wrapping_add(8 * i + 4), x87_quiet_bits(high));
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, block);
}
