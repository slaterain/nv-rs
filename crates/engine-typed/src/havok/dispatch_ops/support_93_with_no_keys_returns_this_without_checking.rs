use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d440f0
pub fn with_no_keys_returns_this_without_checking(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 8, fourth);
    e.mem.set_u32(me, 0x010c_f318);
    let array = me + 0xc;
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(array, array + 0xc);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0004);
    e.with_stack(0x240, |e, frame| {
        let t = frame.addr();
        let first_word = e.mem.u32(first + 8);
        e.mem.set_u32(t + 0x28, first_word);
        let holder = e.mem.u32(first);
        e.mem.set_u32(t + 0x2c, first);
        e.mem.set_u32(t + 0x18, me);
        let container = e.vcall(holder, 0x10, &args![]).u32();
        e.mem.set_u32(t + 0xc, container);
        let count = e.vcall(container, 4, &args![]).i32();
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
                    8u32 as i32
                )
            );
        }
        let container = e.mem.u32(t + 0xc);
        let mut key = e.vcall(container, 8, &args![]).u32();
        if key == 0xffff_ffff {
            return;
        }
        loop {
            let container = e.mem.u32(t + 0xc);
            let child = e.vcall(container, 0x14, &args![key, t + 0x30]).u32();
            let container = e.mem.u32(t + 0xc);
            e.mem.set_u32(t + 0x20, child);
            let owner = e.mem.u32(third + 0xc);
            e.mem.set_u32(t + 0x24, key);
            let embedded = owner + 0xc;
            let vtable = e.mem.u32(embedded);
            let function = e.mem.u32(vtable + 4);
            let answer = e
                .call(
                    function,
                    &args![embedded, t + 0x13, third, second, first, container, key],
                )
                .u32();
            if e.mem.u8(answer) != 0 {
                let size = e.mem.u32(array + 4);
                let data = e.mem.u32(array);
                let element = data.wrapping_add(size.wrapping_mul(8));
                let shape = e.mem.u32(t + 0x20);
                e.mem.set_u32(array + 4, size.wrapping_add(1));
                let selector = e.mem.u32(third + 0x14);
                let rules = e.mem.u32(third);
                e.mem.set_u32(t + 0x14, element);
                let shape_word = e.mem.u32(shape + 0xc);
                let table_row = e.mem.u32(e.mem.u32(second) + 0xc);
                e.mem.set_u32(t + 0x1c, table_row);
                let base = if selector != 0 {
                    rules.wrapping_add(0x5a0)
                } else {
                    rules.wrapping_add(0x1a0)
                };
                let row = (shape_word << 5).wrapping_add(base);
                let index = u32::from(e.mem.u8(row.wrapping_add(table_row)));
                let function = e.mem.u32(rules.wrapping_add(index * 20 + 0x9a0));
                let result = e
                    .call(function, &args![t + 0x20, second, third, fourth])
                    .u32();
                e.mem.set_u32(element + 4, result);
                e.mem.set_u32(element, key);
            }
            let container = e.mem.u32(t + 0xc);
            key = e.vcall(container, 0xc, &args![key]).u32();
            if key == 0xffff_ffff {
                break;
            }
        }
    });
    this
}
