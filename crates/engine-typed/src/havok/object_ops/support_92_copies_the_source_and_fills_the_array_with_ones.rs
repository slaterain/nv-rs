use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d1fa50
pub fn copies_the_source_and_fills_the_array_with_ones(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0x010c_e1a8);
    e.mem.set_u16(base + 6, 1);
    for word in 0..3 {
        let value = e.mem.u32(source.addr() + word * 4);
        e.mem.set_u32(base + 8 + word * 4, value);
    }
    let array = base + 0x18;
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let owner = e.mem.u32(base + 8);
    let count = e.mem.i32(owner + 0x1c);
    e.mem.set_i32(base + 0x14, count);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                4u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let mut remaining = count.wrapping_sub(size as i32);
    let mut element = data.wrapping_add(size.wrapping_mul(4));
    if remaining > 0 {
        loop {
            if element != 0 {
                e.mem.set_u32(element, 1);
            }
            element = element.wrapping_add(4);
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
    e.mem.set_i32(array + 4, count);
    e.mem.set_u8(base + 0x24, 0);
    this
}
