use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d5e6e0
pub fn copies_the_pointers_and_adds_a_reference_to_each(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    count: i32,
) {
    let me = this.addr();
    let array = me + 0x44;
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
    e.mem.set_i32(array + 4, count);
    let first = e.mem.u32(source);
    let radius = x87_quiet_bits(e.mem.u32(first + 0x10));
    e.mem.set_u32(me + 0x10, radius);
    if count > 0 {
        for index in 0..count as u32 {
            let data = e.mem.u32(array);
            let pointer = e.mem.u32(source.wrapping_add(index * 4));
            e.mem.set_u32(data.wrapping_add(index * 4), pointer);
            let pointer = e.mem.u32(source.wrapping_add(index * 4));
            e.call(0x00c9_0510, &args![pointer]);
        }
    }
}

// Typed from 00d5e7c0
pub fn releases_the_pointers_and_frees_the_array(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let initial = e.mem.i32(me + 0x48);
    e.mem.set_u32(me, 0x010d_10c4);
    e.mem.set_u32(me + 0x14, 0x010d_10a4);
    if initial > 0 {
        let mut index = 0i32;
        loop {
            let data = e.mem.u32(me + 0x44);
            let item = e.mem.u32(data.wrapping_add(index as u32 * 4));
            e.call(0x00c9_05b0, &args![item]);
            index += 1;
            if index >= e.mem.i32(me + 0x48) {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x4c);
    e.mem.set_u32(me + 0x48, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0x44);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me + 0x44, 0);
    e.mem.set_u32(me + 0x4c, 0x8000_0000);
    e.mem.set_u32(me + 0x14, 0x010c_6fb0);
    e.mem.set_u32(me, 0x0102_e388);
}
