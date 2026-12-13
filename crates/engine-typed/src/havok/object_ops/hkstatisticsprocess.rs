use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PROCESS_FACTORY_REGISTER: u32 = 0x00dd_9380;
const PROCESS_FACTORY_REGISTRY: u32 = 0x0126_9cd0;
const REGISTERED_PROCESS_TAG: u32 = 0x0126_9cd8;
const STATISTICS_NAME: u32 = 0x010d_7e18;
const STATISTICS_PROCESS_FACTORY: u32 = 0x00dd_c160;
const STEP_FRAME_SIZE: u32 = 0x6c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TLS_INDEX: u32 = 0x0126_835c;
fn copy_words(e: &mut Engine, allocator: u32, dest: u32, source: u32) {
    let flags = e.mem.u32(dest + 8);
    let capacity = (flags & 0x3fff_ffff) as i32;
    let wanted = e.mem.i32(source + 4);
    if capacity < wanted {
        if (flags as i32) >= 0 {
            let data = e.mem.u32(dest);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity as u32).wrapping_mul(4)],
            );
        }
        let cell = e.mem.alloc(4);
        e.mem.set_i32(cell, wanted.wrapping_mul(4));
        let block = e.vcall(allocator, 0xc, &args![cell]).u32();
        e.mem.set_u32(dest, block);
        let granted = e.mem.i32(cell);
        e.mem.free(cell);

        e.mem
            .set_i32(dest + 8, granted.wrapping_add((granted >> 31) & 3) >> 2);
    }
    let size = e.mem.i32(source + 4);
    let destination = e.mem.u32(dest);
    e.mem.set_i32(dest + 4, size);
    let words = e.mem.u32(source);
    if size > 0 {
        for i in 0..size as u32 {
            let word = e.mem.u32(words.wrapping_add(4 * i));
            e.mem.set_u32(destination.wrapping_add(4 * i), word);
        }
    }
}
fn init_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn push_word(e: &mut Engine, allocator: u32, array: u32, value: u32) {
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
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn step_write(e: &mut Engine, this: u32, frame: u32) {
    let a = frame + 0x1c;
    let b = frame + 0x28;
    let c = frame + 0x4c;
    let map = frame + 0x34;
    let strings = frame + 0x40;
    let layout = frame + 0x18;
    let writer = frame + 0x58;
    let out = this + 0x30;
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(out + 8) & 0x3fff_ffff;

    if (capacity as i32) < 0 {
        let doubled = capacity.wrapping_add(capacity) as i32;
        let wanted = if doubled <= 0 { 0 } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(out),
                wanted,
                1u32 as i32
            )
        );
    }
    let mut total: i32 = 0;
    e.mem.set_u32(out + 4, 0);
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let allocator = router_allocator(e);
    e.call(MAP_RESERVE, &args![map, allocator, 0u32]);
    typed_call!(
        FAMILY,
        0x00e0_f6e0,
        crate::havok::sdk::hkmonitorstreamanalyzer::the_array_constructor_makes_an_empty_array(
            e,
            Ptr::new(strings)
        )
    );
    let mut index: u32 = 0;
    if e.mem.i32(a + 4) > 0 {
        loop {
            let start = e.mem.u32(e.mem.u32(a).wrapping_add(4 * index));
            let end = e.mem.u32(e.mem.u32(b).wrapping_add(4 * index));
            typed_call!(FAMILY,0x00e0_cd20, crate::havok::object_ops::hkmonitorstreamanalyzer::the_tag_collector_inserts_each_command_word_and_the_names_inside_commands(e, start, end, map));
            let end = e.mem.u32(e.mem.u32(b).wrapping_add(4 * index));
            let start = e.mem.u32(e.mem.u32(a).wrapping_add(4 * index));
            index += 1;
            total = total.wrapping_add(end.wrapping_sub(start) as i32);
            if (index as i32) >= e.mem.i32(a + 4) {
                break;
            }
        }
    }

    let last = e.mem.i32(map + 8);
    let mut slot: i32 = 0;
    if last >= 0 {
        slot = next_occupied_slot(e, map, 0, last);
    }
    if slot <= last {
        loop {
            let allocator = router_allocator(e);
            let capacity = e.mem.u32(strings + 8) & 0x3fff_ffff;
            if e.mem.u32(strings + 4) == capacity {
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(strings),
                        0x10u32 as i32
                    )
                );
            }
            let element = e
                .mem
                .u32(strings + 4)
                .wrapping_shl(4)
                .wrapping_add(e.mem.u32(strings));
            if element != 0 {
                typed_call!(FAMILY,0x00e0_bf20, crate::havok::object_ops::hkmonitorstreamanalyzer::hk_monitor_stream_string_map_string_map(e, Ptr::new(element)));
            }
            let count = e.mem.u32(strings + 4);
            e.mem.set_u32(strings + 4, count.wrapping_add(1));
            let key = e
                .mem
                .u32(e.mem.u32(map).wrapping_add((slot as u32).wrapping_mul(8)));
            let element = count.wrapping_shl(4).wrapping_add(e.mem.u32(strings));
            e.mem.set_u32(element, key);
            e.mem.set_u32(element + 4, ((key as i32) >> 31) as u32);
            let value = e.mem.u32(
                e.mem
                    .u32(map)
                    .wrapping_add((slot as u32).wrapping_mul(8))
                    .wrapping_add(4),
            );
            e.call(STRING_PTR_ASSIGN, &args![element + 8, value]);
            let last = e.mem.i32(map + 8);
            slot = next_occupied_slot(e, map, slot + 1, last);
            if slot > last {
                break;
            }
        }
    }

    let size = e.mem.u32(out + 4);
    e.mem.set_u16(writer + 6, 1);
    e.mem.set_u32(writer, ARRAY_STREAM_WRITER_VTABLE);
    e.mem.set_u32(writer + 8, out);
    e.mem.set_u32(writer + 0xc, size);
    e.mem.set_u32(writer + 0x10, 1);
    let wanted = size.wrapping_add(1) as i32;
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(out + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let grown = if wanted >= doubled { wanted } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(out), grown, 1u32 as i32)
        );
    }
    let array_at = e.mem.u32(writer + 8);
    let end = e.mem.u32(array_at + 4);
    let data = e.mem.u32(array_at);
    e.mem.set_u8(end.wrapping_add(data), 0);
    e.call(LAYOUT_RULES_COPY, &args![layout, LAYOUT_RULES]);
    e.call(
        WRITE_OBJECT,
        &args![writer, layout, 1u32, 0u32, strings, STRING_MAP_CLASS, c],
    );
    e.mem.set_u32(writer, ARRAY_STREAM_WRITER_VTABLE);

    if e.mem.u32(writer + 0x10) == 0 && e.mem.u32(writer + 8) != 0 {
        let owned = e.mem.u32(writer + 8);
        let allocator = router_allocator(e);
        let flags = e.mem.u32(owned + 8);
        e.mem.set_u32(owned + 4, 0);
        if (flags as i32) >= 0 {
            let data = e.mem.u32(owned);
            e.vcall(allocator, 0x10, &args![data, flags & 0x3fff_ffff]);
        }
        e.mem.set_u32(owned, 0);
        e.mem.set_u32(owned + 8, 0x8000_0000);
        let allocator = router_allocator(e);
        e.vcall(allocator, 8, &args![owned, 0xcu32]);
    }
    e.mem.set_u32(writer, BASE_OBJECT_VTABLE);
    e.call(STRING_MAP_DESTRUCTOR, &args![strings]);
    let allocator = router_allocator(e);
    e.call(MAP_CLEAR_AND_DEALLOCATE, &args![map, allocator]);
    e.call(MAP_CLEANUP, &args![map]);
    if total >= 1 {
        write_ranges(e, this, a, b, total);
    }
    let allocator = drop_ranges(e, a, b);
    let flags = e.mem.u32(c + 8);
    e.mem.set_u32(c + 4, 0);
    free_if_owned(
        e,
        allocator,
        c,
        flags,
        (flags & 0x3fff_ffff).wrapping_mul(0x18),
    );
}
const ARRAY_STREAM_WRITER_VTABLE: u32 = 0x010c_9368;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const LAYOUT_RULES: u32 = 0x010d_6ae8;
const LAYOUT_RULES_COPY: u32 = 0x00dc_1680;
const MAP_CLEANUP: u32 = 0x00a2_9680;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const STRING_MAP_CLASS: u32 = 0x0126_c830;
const STRING_MAP_DESTRUCTOR: u32 = 0x00dd_c870;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
const WRITE_OBJECT: u32 = 0x00e0_bd40;
fn drop_ranges(e: &mut Engine, a: u32, b: u32) -> u32 {
    for array in [b, a] {
        let allocator = router_allocator(e);
        let flags = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        free_if_owned(
            e,
            allocator,
            array,
            flags,
            (flags & 0x3fff_ffff).wrapping_mul(4),
        );
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
    }
    router_allocator(e)
}
fn free_if_owned(e: &mut Engine, allocator: u32, array: u32, flags: u32, bytes: u32) {
    if flags & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn next_occupied_slot(e: &mut Engine, map: u32, from: i32, last: i32) -> i32 {
    let mut slot = from;
    while slot <= last {
        let data = e.mem.u32(map);
        if e.mem.u32(data.wrapping_add((slot as u32).wrapping_mul(8))) != 0xffff_ffff {
            break;
        }
        slot += 1;
    }
    slot
}
fn write_ranges(e: &mut Engine, this: u32, a: u32, b: u32, total: i32) {
    let count = e.mem.i32(a + 4);
    let strings_size = e.mem.i32(this + 0x34);
    let layout_size = e.mem.i32(this + 0x28);
    let archive = e.mem.u32(this + 0xc);
    let packet = strings_size
        .wrapping_add(count.wrapping_mul(4))
        .wrapping_add(layout_size)
        .wrapping_add(total)
        .wrapping_add(0xd);
    e.call(OARCHIVE_WRITE_32U, &args![archive, packet]);
    let archive = e.mem.u32(this + 0xc);
    e.call(OARCHIVE_WRITE_BYTE, &args![archive, 0xau32]);
    let archive = e.mem.u32(this + 0xc);
    e.call(OARCHIVE_WRITE_32, &args![archive, layout_size]);
    if layout_size > 0 {
        let data = e.mem.u32(this + 0x24);
        let archive = e.mem.u32(this + 0xc);
        e.call(OARCHIVE_WRITE_RAW, &args![archive, data, layout_size]);
    }
    let archive = e.mem.u32(this + 0xc);
    e.call(OARCHIVE_WRITE_32, &args![archive, strings_size]);
    if strings_size > 0 {
        let data = e.mem.u32(this + 0x30);
        let archive = e.mem.u32(this + 0xc);
        e.call(OARCHIVE_WRITE_RAW, &args![archive, data, strings_size]);
    }
    let archive = e.mem.u32(this + 0xc);
    e.call(OARCHIVE_WRITE_32, &args![archive, count]);
    let mut index: u32 = 0;
    if count > 0 {
        loop {
            let end = e.mem.u32(e.mem.u32(b).wrapping_add(4 * index));
            let start = e.mem.u32(e.mem.u32(a).wrapping_add(4 * index));
            let length = end.wrapping_sub(start) as i32;
            let archive = e.mem.u32(this + 0xc);
            e.call(OARCHIVE_WRITE_32, &args![archive, length]);
            if length > 0 {
                let start = e.mem.u32(e.mem.u32(a).wrapping_add(4 * index));
                let archive = e.mem.u32(this + 0xc);
                e.call(OARCHIVE_WRITE_RAW, &args![archive, start, length]);
            }
            index += 1;
            if (index as i32) >= count {
                break;
            }
        }
    }
}
const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;
const OARCHIVE_WRITE_32U: u32 = 0x00d6_0960;
const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;
const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
// Typed from 00ddc1a0
pub fn hk_statistics_process_register_process(e: &mut Engine) {
    let registry = e.mem.u32(PROCESS_FACTORY_REGISTRY);
    let tag = e
        .call(
            PROCESS_FACTORY_REGISTER,
            &args![registry, STATISTICS_NAME, STATISTICS_PROCESS_FACTORY],
        )
        .u32();
    e.mem.set_u32(REGISTERED_PROCESS_TAG, tag);
}

// Typed from 00ddc1c0
pub fn hk_statistics_process_step(e: &mut Engine, this: Ptr, _unused_1: f32) {
    let base = this.addr();
    if e.mem.u32(base + 0xc) == 0 {
        return;
    }
    e.with_stack(STEP_FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let (a, b, c) = (frame + 0x1c, frame + 0x28, frame + 0x4c);
        init_array(e, a);
        init_array(e, b);
        init_array(e, c);
        let count = e.mem.i32(base + 0x1c);
        let mut found = None;
        if count > 0 {
            let list = e.mem.u32(base + 0x18);
            let mut at = list;
            let mut index: u32 = 0;
            loop {
                let item = e.mem.u32(at);
                if e.mem.i32(item + 0xc) > 0 {
                    found = Some(index);
                    break;
                }
                index += 1;
                at = at.wrapping_add(4);
                if (index as i32) >= count {
                    break;
                }
            }
        }
        let mut skip_tls = false;
        if let Some(index) = found {
            let list = e.mem.u32(base + 0x18);
            let item = e.mem.u32(list.wrapping_add(4 * index));
            let allocator = router_allocator(e);
            copy_words(e, allocator, a, item + 8);
            let list = e.mem.u32(base + 0x18);
            let item = e.mem.u32(list.wrapping_add(4 * index));
            let allocator = router_allocator(e);
            copy_words(e, allocator, b, item + 0x2c);
            skip_tls = e.mem.u32(a + 4) != 0;
        }
        if !skip_tls {
            let slot = e.mem.u32(TLS_INDEX);
            let block = e.call(TLS_GET_VALUE, &args![slot]).u32();
            let first = e.mem.u32(block);
            let second = e.mem.u32(block + 4);
            let allocator = router_allocator(e);
            push_word(e, allocator, a, first);
            let allocator = router_allocator(e);
            push_word(e, allocator, b, second);
        }
        step_write(e, base, frame);
    });
}
