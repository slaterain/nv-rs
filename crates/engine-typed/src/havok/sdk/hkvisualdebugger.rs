use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn push_word(e: &mut Engine, array: u32, value: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
// Typed from 00cd10a0
pub fn the_key_removal_calls_the_listeners_only_when_it_found_the_key(
    e: &mut Engine,
    this: Ptr,
    key: u32,
) {
    let base = this.addr();
    let count = e.mem.i32(base + 0x2c);
    let mut index = 0i32;
    let mut entry = e.mem.u32(base + 0x28);
    if count <= 0 {
        return;
    }
    while e.mem.u32(entry) != key {
        index += 1;
        entry = entry.wrapping_add(12);
        if index >= count {
            return;
        }
    }
    let size = e.mem.u32(base + 0x2c).wrapping_sub(1);
    e.mem.set_u32(base + 0x2c, size);
    if size as i32 != index {
        let data = e.mem.u32(base + 0x28);
        let target = data.wrapping_add((index as u32).wrapping_mul(12));
        let last = data.wrapping_add(size.wrapping_mul(12));
        for word in 0..3 {
            let moved = e.mem.u32(last + 4 * word);
            e.mem.set_u32(target + 4 * word, moved);
        }
    }
    let mut listener = 0u32;
    while (listener as i32) < e.mem.i32(base + 0x38) {
        let offset = listener.wrapping_mul(4);
        let user = e.mem.u32(e.mem.u32(base + 0x40).wrapping_add(offset));
        let function = e.mem.u32(e.mem.u32(base + 0x34).wrapping_add(offset));
        e.call(
            function,
            &args![key, 0u32, offset & 0xffff_ff00, 0u32, user],
        );
        listener += 1;
    }
}

// Typed from 00cd1140
pub fn the_listener_removal_takes_the_function_and_its_user_word(
    e: &mut Engine,
    this: Ptr,
    value: u32,
) {
    let base = this.addr();
    let count = e.mem.i32(base + 0x38);
    if count <= 0 {
        return;
    }
    let mut index = 0i32;
    let mut entry = e.mem.u32(base + 0x34);
    while e.mem.u32(entry) != value {
        index += 1;
        entry = entry.wrapping_add(4);
        if index >= count {
            return;
        }
    }
    let size = e.mem.u32(base + 0x38).wrapping_sub(1);
    e.mem.set_u32(base + 0x38, size);
    if size as i32 != index {
        let data = e.mem.u32(base + 0x34);
        let moved = e.mem.u32(data.wrapping_add(size.wrapping_mul(4)));
        e.mem
            .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), moved);
    }
    let size = e.mem.u32(base + 0x44).wrapping_sub(1);
    e.mem.set_u32(base + 0x44, size);
    if size as i32 != index {
        let data = e.mem.u32(base + 0x40);
        let moved = e.mem.u32(data.wrapping_add(size.wrapping_mul(4)));
        e.mem
            .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), moved);
    }
}

// Typed from 00cd1330
pub fn a_registration_is_stored_and_announced_to_the_listeners(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    _unused_3: u32,
    fourth: u32,
) {
    let base = this.addr();
    let array = base + 0x28;
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                12u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let entry = e.mem.u32(array).wrapping_add(size.wrapping_mul(12));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem.set_u32(entry, first);
    e.mem.set_u32(entry + 4, second);
    e.mem.set_u32(entry + 8, fourth);
    let mut listener = 0u32;
    while (listener as i32) < e.mem.i32(base + 0x38) {
        let offset = listener.wrapping_mul(4);
        let user = e.mem.u32(e.mem.u32(base + 0x40).wrapping_add(offset));
        let function = e.mem.u32(e.mem.u32(base + 0x34).wrapping_add(offset));
        e.call(
            function,
            &args![first, second, (offset & 0xffff_ff00) | 1, fourth, user],
        );
        listener += 1;
    }
}

// Typed from 00cd13c0
pub fn a_listener_is_added_with_its_user_word(e: &mut Engine, this: Ptr, function: u32, user: u32) {
    push_word(e, this.addr() + 0x34, function);
    push_word(e, this.addr() + 0x40, user);
}
