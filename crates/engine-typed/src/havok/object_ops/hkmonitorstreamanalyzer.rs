use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP_INSERT: u32 = 0x00cb_1870;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn reserve_one_more(e: &mut Engine, allocator: u32, array: u32, element: u32) {
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element as i32
            )
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00e0bf20
pub fn hk_monitor_stream_string_map_string_map(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x00cb_0a60, &args![this.addr() + 8]);
    this
}

// Typed from 00e0cd20
pub fn the_tag_collector_inserts_each_command_word_and_the_names_inside_commands(
    e: &mut Engine,
    begin: u32,
    end: u32,
    map: u32,
) {
    let mut at = begin;
    while at < end {
        let word = e.mem.u32(at);
        if word < 10 {
            at = at.wrapping_add(4);
            continue;
        }
        let allocator = heap_allocator(e);
        e.call(MAP_INSERT, &args![map, allocator, word, word]);
        let tag = e.mem.u8(e.mem.u32(at)) as i8 as i32;
        if (tag.wrapping_sub(0x45) as u32) > 0x2b {
            return;
        }
        match tag.to_le_bytes()[0] {
            b'E' | b'S' | b'T' | b'l' => at = at.wrapping_add(0xc),
            b'L' | b'O' => {
                let key = e.mem.u32(at + 0xc);
                let allocator = heap_allocator(e);
                e.call(MAP_INSERT, &args![map, allocator, key, key]);
                at = at.wrapping_add(0x10);
            }
            b'M' => at = at.wrapping_add(8),
            b'N' | b'P' | b'p' => at = at.wrapping_add(4),
            _ => return,
        }
    }
}

// Typed from 00e0d980
pub fn hk_monitor_stream_color_table_add_color(e: &mut Engine, this: Ptr, name: u32, color: u32) {
    e.with_stack(8, |e, locals| {
        let string = locals.addr();
        e.call(0x00cb_0b80, &args![string, name]);
        e.mem.set_u32(string + 4, color);
        let array = this.addr() + 8;
        let allocator = heap_allocator(e);
        reserve_one_more(e, allocator, array, 8);
        let size = e.mem.u32(array + 4);
        let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
        if slot != 0 {
            e.call(0x00cb_0bd0, &args![slot, string]);
            let color = e.mem.u32(string + 4);
            e.mem.set_u32(slot + 4, color);
        }
        e.mem.set_u32(array + 4, size.wrapping_add(1));
        e.call(0x00cb_0c00, &args![string]);
    });
}
