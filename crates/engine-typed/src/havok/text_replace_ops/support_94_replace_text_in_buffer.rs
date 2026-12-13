use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d62190
pub fn replace_text_in_buffer(e: &mut Engine, this: u32, from: u32, to: u32, all: u32) -> u32 {
    let from_length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(from))
    );
    let to_length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(to))
    );
    if to_length > from_length {
        return e.with_stack(0x8c, |e, temp| {
            let temp = temp.addr();
            e.call(0x00d6_1b80, &args![temp, this]);
            typed_call!(FAMILY,0x00d6_1cc0, crate::havok::object_ops::hkstringbuf::reserves_one_byte_only_for_a_zero_capacity(e, Ptr::new(this)));
            let mut found = 0u32;
            let mut start = 0i32;
            let mut index = typed_call!(FAMILY,0x00d6_1480, crate::havok::sdk::support_94_answers_minus_one_when_the_search_finds_nothing::answers_minus_one_when_the_search_finds_nothing(e, Ptr::new(temp), from, start as u32, 0x7fff_ffffu32));
            if index >= 0 {
                loop {
                    found = 1;
                    let data = e.mem.u32(temp);
                    typed_call!(FAMILY,0x00d6_2080, crate::havok::dispatch_ops::support_94_reserves_twice_the_capacity_or_the_new_size::reserves_twice_the_capacity_or_the_new_size(e, this, data.wrapping_add(start as u32), index.wrapping_sub(start)));
                    typed_call!(FAMILY,0x00d6_2080, crate::havok::dispatch_ops::support_94_reserves_twice_the_capacity_or_the_new_size::reserves_twice_the_capacity_or_the_new_size(e, this, to, to_length));
                    start = index.wrapping_add(from_length);
                    if all == 0 {
                        break;
                    }
                    index = typed_call!(FAMILY,0x00d6_1480, crate::havok::sdk::support_94_answers_minus_one_when_the_search_finds_nothing::answers_minus_one_when_the_search_finds_nothing(e, Ptr::new(temp), from, start as u32, 0x7fff_ffffu32));
                    if index < 0 {
                        break;
                    }
                }
            }
            let size = e.mem.i32(temp + 4);
            let data = e.mem.u32(temp);
            let rest = size.wrapping_sub(start).wrapping_sub(1);
            typed_call!(FAMILY,0x00d6_2080, crate::havok::dispatch_ops::support_94_reserves_twice_the_capacity_or_the_new_size::reserves_twice_the_capacity_or_the_new_size(e, this, data.wrapping_add(start as u32), rest));
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0xc);
            let capacity = e.mem.u32(temp + 8);
            e.mem.set_u32(temp + 4, 0);
            if (capacity as i32) >= 0 {
                let storage = e.mem.u32(temp);
                e.vcall(allocator, 0x10, &args![storage, capacity & 0x3fff_ffff]);
            }
            found
        });
    }
    // In place: `data` is read once, before the first search.
    let data = e.mem.u32(this);
    let mut read = 0i32;
    let mut write = 0i32;
    let mut index = typed_call!(FAMILY,0x00d6_1480, crate::havok::sdk::support_94_answers_minus_one_when_the_search_finds_nothing::answers_minus_one_when_the_search_finds_nothing(e, Ptr::new(this), from, 0u32, 0x7fff_ffffu32));
    if index != -1 {
        loop {
            while read < index {
                let byte = e.mem.u8(data.wrapping_add(read as u32));
                e.mem.set_u8(data.wrapping_add(write as u32), byte);
                read += 1;
                write += 1;
            }
            if to_length > 0 {
                let mut n = 0i32;
                loop {
                    let byte = e.mem.u8(to.wrapping_add(n as u32));
                    e.mem.set_u8(data.wrapping_add(write as u32), byte);
                    n += 1;
                    write += 1;
                    if n >= to_length {
                        break;
                    }
                }
            }
            read = read.wrapping_add(from_length);
            if all == 0 {
                break;
            }
            let start = index.wrapping_add(from_length);
            index = typed_call!(FAMILY,0x00d6_1480, crate::havok::sdk::support_94_answers_minus_one_when_the_search_finds_nothing::answers_minus_one_when_the_search_finds_nothing(e, Ptr::new(this), from, start as u32, 0x7fff_ffffu32));
            if index == -1 {
                break;
            }
        }
    }
    if read < e.mem.i32(this + 4).wrapping_sub(1) {
        loop {
            let byte = e.mem.u8(data.wrapping_add(read as u32));
            e.mem.set_u8(data.wrapping_add(write as u32), byte);
            read += 1;
            write += 1;
            if read >= e.mem.i32(this + 4).wrapping_sub(1) {
                break;
            }
        }
    }
    e.mem.set_u8(data.wrapping_add(write as u32), 0);
    let new_size = write.wrapping_add(1);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    let capacity = (e.mem.u32(this + 8) & 0x3fff_ffff) as i32;
    if capacity < new_size {
        let mut wanted = capacity.wrapping_add(capacity);
        if new_size >= wanted {
            wanted = new_size;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(this),
                wanted,
                1u32 as i32
            )
        );
    }
    let data = e.mem.u32(this);
    e.mem.set_u32(this + 4, new_size as u32);
    e.mem.set_u8(data.wrapping_add(write as u32), 0);
    0
}
