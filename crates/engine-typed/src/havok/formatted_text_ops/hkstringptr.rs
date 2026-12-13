use crate::havok::{agents, dispatch_ops::hkstring, link_ops::hkstringptr, world, FAMILY};
use engine_core::prelude::*;
use engine_core::typed_call;

const MASK: u32 = 0x3fff_ffff;

fn allocator(e: &mut Engine) -> Ptr {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    Ptr::new(e.mem.u32(router + 16))
}

// Typed from 00cb0c70
/// The receiver and format occupy the first two words. The remaining words
/// form the argument list read by the formatter, including any padding.
pub fn format_string(e: &mut Engine, words: &[u32]) -> Ret {
    let [receiver, format, tail @ ..] = words else {
        panic!("hkStringPtr::printf needs a receiver and format")
    };
    let bytes = u32::try_from(tail.len().max(1))
        .expect("argument count")
        .wrapping_mul(4);
    let args = e.mem.alloc(bytes);
    for (offset, word) in (0u32..).zip(tail) {
        e.mem.set_u32(args + offset * 4, *word);
    }
    e.with_stack(0x10c, |e, array| {
        let base = array.addr();
        e.mem.set_u32(base, base + 12);
        e.mem.set_u32(base + 4, 0);
        e.mem.set_u32(base + 8, 0x8000_00ff);
        loop {
            let capacity = e.mem.u32(base + 8) & MASK;
            let buffer = Ptr::new(e.mem.u32(base));
            let length = typed_call!(
                FAMILY,
                0x00cb_0f50,
                hkstring::hk_string_vsnprintf(e, buffer, capacity, Ptr::new(*format), args)
            );
            if length >= 0 && length < capacity as i32 {
                break;
            }
            let requested = if length < 0 {
                ((e.mem.u32(base + 8) & MASK) as i32).wrapping_mul(2)
            } else {
                length
            };
            let heap = allocator(e);
            let current = (e.mem.u32(base + 8) & MASK) as i32;
            if current < requested {
                let count = requested.max(current.wrapping_mul(2));
                typed_call!(
                    FAMILY,
                    0x00c9_08c0,
                    world::reserve(e, heap, array, count, 1i32)
                );
            }
        }
        // Both assignments are observable. The first can change the source pointer.
        for _ in 0..2 {
            let source = Ptr::new(e.mem.u32(base));
            typed_call!(
                FAMILY,
                0x00cb_0c10,
                hkstringptr::hk_string_ptr_operator_assign(e, Ptr::new(*receiver), source)
            );
        }
        let heap = allocator(e);
        let flags = e.mem.u32(base + 8);
        e.mem.set_u32(base + 4, 0);
        if flags as i32 >= 0 {
            let data = e.mem.u32(base);
            e.vcall(heap.addr(), 16, &args![data, flags & MASK]);
        }
    });
    e.mem.free(args);
    Ret::default()
}
