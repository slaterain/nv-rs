use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const STRING_ALLOCATOR_SLOT: u32 = 0x0c;
// Typed from 00d61840
pub fn replaces_the_first_or_every_match(
    e: &mut Engine,
    this: Ptr,
    find: u8,
    replacement: u8,
    all: u32,
) -> bool {
    let mut replaced = false;
    if e.mem.i32(this.addr().wrapping_add(4)).wrapping_sub(1) <= 0 {
        return false;
    }
    let mut index = 0u32;
    loop {
        let at = e.mem.u32(this.addr()).wrapping_add(index);
        if e.mem.u8(at) == find {
            e.mem.set_u8(at, replacement);
            replaced = true;
            if all == 0 {
                return true;
            }
        }
        index = index.wrapping_add(1);
        let last = e.mem.i32(this.addr().wrapping_add(4)).wrapping_sub(1);
        if (index as i32) >= last {
            return replaced;
        }
    }
}

// Typed from 00d619d0
pub fn copies_into_a_buffer_that_is_large_enough(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(STRING_ALLOCATOR_SLOT));
    let capacity = e.mem.u32(this.addr().wrapping_add(8));
    let masked = capacity & CAPACITY_MASK;
    if (masked as i32) < e.mem.i32(other.addr().wrapping_add(4)) {
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(this.addr());
            e.vcall(allocator, 0x10, &args![data, masked]);
        }
        let wanted = e.mem.u32(other.addr().wrapping_add(4));
        let (data, granted) = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), wanted);
            let data = e.vcall(allocator, 0xc, &args![slot]).u32();
            (data, e.mem.u32(slot.addr()))
        });
        e.mem.set_u32(this.addr(), data);
        e.mem.set_u32(this.addr().wrapping_add(8), granted);
    }
    let count = e.mem.u32(other.addr().wrapping_add(4));
    let target = e.mem.u32(this.addr());
    e.mem.set_u32(this.addr().wrapping_add(4), count);
    let source = e.mem.u32(other.addr());
    if (count as i32) > 0 {
        for index in 0..count {
            let byte = e.mem.u8(source.wrapping_add(index));
            e.mem.set_u8(target.wrapping_add(index), byte);
        }
    }
    this
}
