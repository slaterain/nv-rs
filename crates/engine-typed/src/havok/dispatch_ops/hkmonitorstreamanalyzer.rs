use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COUNTS: u32 = 0x20;
const HUNDRED: u32 = 0x0101_7a40;
const NODE_NAME: u32 = 0x4c;
const PRINTF: u32 = 0x00cc_0410;
const SNPRINTF: u32 = 0x00cb_0f60;
const MEM_SET: u32 = 0x00cb_1280;
const GLYPH_TABLE: u32 = 0x011b_dea0;
const START_TIME: u32 = 0x40;
const TWO_POW_32_DOUBLE: u32 = 0x0101_a6b8;
fn fild_unsigned(e: &Engine, value: u32) -> f64 {
    let loaded = f64::from(value as i32);
    if (value as i32) < 0 {
        rounded(loaded + x87_m32(e.mem.u32(TWO_POW_32)))
    } else {
        loaded
    }
}
const TWO_POW_32: u32 = 0x0109_9378;
const CHILDREN: u32 = 0x30;
fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let data = e.mem.u32(node + CHILDREN);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(4)))
}
fn child_count(e: &Engine, node: u32) -> i32 {
    e.mem.i32(node + CHILDREN + 4)
}
const NODE_FLAGS: u32 = 0x50;
fn count_summary(e: &Engine, node: u32) -> (u32, u32) {
    let (mut largest, mut used) = (0u32, 0u32);
    for slot in 0..8 {
        let value = u32::from(e.mem.u16(node + COUNTS + 2 * slot));
        if value != 0 {
            used += 1;
            if value > largest {
                largest = value;
            }
        }
    }
    (largest, used)
}
const NODE_KIND: u32 = 0x54;
const NOT_OWNED: u32 = 0x8000_0000;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn push_word(e: &mut Engine, allocator: u32, array: u32, value: u32) {
    reserve_one_more(e, allocator, array, 4);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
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
const STREAM_PUT_STRING: u32 = 0x00cc_01c0;
fn close_text(e: &mut Engine, stream: u32, array: u32) {
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(stream)
        )
    );
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, capacity & CAPACITY_MASK]);
    }
}
fn column_gap(e: &mut Engine, stream: u32, array: u32, config: u32, column: i32) {
    if e.mem.u8(config + 0x1a) != 0 {
        put_char(e, stream, 9);
    } else {
        let gap = column
            .wrapping_sub(e.mem.i32(array + 4))
            .wrapping_add(e.mem.i32(config));
        put_spaces(e, stream, gap);
    }
}
fn open_text(e: &mut Engine, stream: u32, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
    e.call(TEXT_STREAM_NEW, &args![stream, array]);
}
fn put_char(e: &mut Engine, stream: u32, character: u32) {
    typed_call!(
        FAMILY,
        0x00cc_01a0,
        crate::havok::dispatch_ops::hkostream::hk_ostream_shl_ov2(
            e,
            Ptr::new(stream),
            character.to_le_bytes()[0]
        )
    );
}
fn put_spaces(e: &mut Engine, stream: u32, count: i32) {
    for _ in 0..count.max(0) {
        put_char(e, stream, 0x20);
    }
}
const TEXT_STREAM_NEW: u32 = 0x00cc_0630;
fn quiet_f64(value: f64) -> f64 {
    let bits = value.to_bits();
    if value.is_nan() {
        f64::from_bits(bits | 1 << 51)
    } else {
        value
    }
}
fn object_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x14)
}
// Typed from 00e0bfe0
pub fn print_single_node_values(e: &mut Engine, stream: u32, total: f32, node: Ptr) {
    let node = node.addr();
    let mut count = 0u32;
    for slot in 0..8 {
        let value = u32::from(e.mem.u16(node + COUNTS + 2 * slot));
        if value > count {
            count = value;
        }
    }
    let name = e.mem.u32(node + NODE_NAME);
    e.with_stack(0x134, |e, buffer| {
        let buffer = buffer.addr();
        if x87_load32(total.to_bits()) > 0.0 {
            let percent = rounded(
                rounded(x87_load32(e.mem.u32(node + 4)) * e.mem.f64(HUNDRED))
                    / x87_load32(total.to_bits()),
            );
            e.call(
                SNPRINTF,
                &args![buffer, 0xc8u32, 0x010e_a680u32, name, count, percent],
            );
        } else {
            e.call(
                SNPRINTF,
                &args![buffer, 0xc8u32, 0x010e_a678u32, name, count],
            );
        }
        e.call(
            PRINTF,
            &args![stream, 0x010e_a66cu32, buffer, 0x010e_a674u32],
        );
        for slot in 0..8u32 {
            if e.mem.u16(node + COUNTS + 2 * slot) != 0 {
                let value = x87_load32(e.mem.u32(node + 4 * slot));
                e.call(PRINTF, &args![stream, 0x010e_a660u32, value]);
            }
        }
        e.call(PRINTF, &args![stream, 0x0101_2648u32]);
    });
}

// Typed from 00e0c150
pub fn save_to_tga(e: &mut Engine, image: u32, stream: u32, width: u32, height: u32) -> bool {
    e.with_stack(0x14, |e, header| {
        let header = header.addr();
        e.call(MEM_SET, &args![header, 0u32, 0x12u32]);
        e.mem.set_u8(header + 2, 2);
        e.mem.set_u16(
            header + 0xe,
            u16::from_le_bytes([height.to_le_bytes()[0], height.to_le_bytes()[1]]),
        );
        e.mem.set_u16(
            header + 0xc,
            u16::from_le_bytes([width.to_le_bytes()[0], width.to_le_bytes()[1]]),
        );
        e.mem.set_u8(header + 0x10, 0x20);
        typed_call!(
            FAMILY,
            0x00cc_0470,
            crate::havok::object_ops::hkostream::forwards_to_the_writer(
                e,
                Ptr::new(stream),
                Ptr::new(header),
                0x12u32
            )
        );
        let bytes = width.wrapping_mul(height).wrapping_mul(4);
        typed_call!(
            FAMILY,
            0x00cc_0470,
            crate::havok::object_ops::hkostream::forwards_to_the_writer(
                e,
                Ptr::new(stream),
                Ptr::new(image),
                bytes
            )
        );
        true
    })
}

// Typed from 00e0c1c0
pub fn the_glyph_drawer_sets_the_pixels_whose_row_word_has_a_top_nibble(
    e: &mut Engine,
    glyph: u32,
    width: u32,
    image: u32,
) {
    let rows = e.mem.u32(GLYPH_TABLE.wrapping_add(glyph.wrapping_mul(4)));
    let base = rows.wrapping_add(0x18);
    let stride = width.wrapping_mul(4);
    for shift in (0..0x20u32).step_by(4) {
        let mut pixel = image.wrapping_add(shift);
        let mut row = base;
        for _ in 0..7 {
            let word = e.mem.u32(row) << shift;
            if word & 0xf000_0000 != 0 {
                e.mem.set_u32(pixel, 0xff00_0000);
            }
            row = row.wrapping_sub(4);
            pixel = pixel.wrapping_add(stride);
        }
    }
}

// Typed from 00e0c320
pub fn hk_monitor_stream_frame_info_hk_monitor_stream_frame_info(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0x010e_a690);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 8, 1);
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x10, 1.0f32.to_bits());
    e.mem.set_u32(base + 0x14, 1.0f32.to_bits());
    e.mem.set_u32(base + 0x18, 0);
    e.mem.set_u32(base + 0x1c, 0);
    e.mem.set_u32(base + 0x20, 0);
    this
}

// Typed from 00e0c5e0
pub fn hk_monitor_stream_analyzer_node_set_timers(
    e: &mut Engine,
    this: Ptr,
    command: Ptr,
    begin: Ptr,
    end: Ptr,
) {
    let (node, command, begin, end) = (this.addr(), command.addr(), begin.addr(), end.addr());
    for (word, rate) in [(4u32, 0x10u32), (8, 0x14)] {
        let index = e.mem.u32(command + word);
        if index <= 7 {
            let difference = e.mem.u32(end + word).wrapping_sub(e.mem.u32(begin + word));
            let elapsed = fild_unsigned(e, difference);
            let scaled = rounded(elapsed * x87_m32(e.mem.u32(command + rate)));
            let total = rounded(scaled + x87_m32(e.mem.u32(node + 4 * index)));
            e.mem.set_u32(node + 4 * index, store_float(total));
            let count = e.mem.u16(node + COUNTS + 2 * index);
            e.mem
                .set_u16(node + COUNTS + 2 * index, count.wrapping_add(1));
        }
    }
    let (source, rate) = match e.mem.u32(command + 0xc) {
        0 => (begin + 4, 0x10),
        1 => (begin + 8, 0x14),
        _ => return,
    };
    let word = e.mem.u32(source);
    let mut value = f64::from(word as i32);
    if (word as i32) < 0 {
        value = rounded(value + e.mem.f64(TWO_POW_32_DOUBLE));
    }
    let product = rounded(x87_load32(e.mem.u32(command + rate)) * value);
    e.mem.set_f64(node + START_TIME, product);
}

// Typed from 00e0c690
pub fn the_child_search_tries_the_hint_first_and_then_every_child(
    e: &mut Engine,
    node: u32,
    name: u32,
    index: Ptr,
) -> bool {
    let hint = e.mem.i32(index.addr());
    if e.mem.i32(node + CHILDREN + 4) > hint {
        let data = e.mem.u32(node + CHILDREN);
        let child = e.mem.u32(data.wrapping_add((hint as u32).wrapping_mul(4)));
        let child_name = e.mem.u32(child + NODE_NAME);
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                e,
                Ptr::new(child_name),
                Ptr::new(name)
            )
        ) as u32
            == 0
        {
            return true;
        }
    }
    let mut at = 0u32;
    while (at as i32) < child_count(e, node) {
        let child = child_at(e, node, at);
        let child_name = e.mem.u32(child + NODE_NAME);
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                e,
                Ptr::new(child_name),
                Ptr::new(name)
            )
        ) as u32
            == 0
        {
            e.mem.set_u32(index.addr(), at);
            return true;
        }
        at += 1;
    }
    false
}

// Typed from 00e0c700
pub fn the_scaler_multiplies_one_value_of_every_node_and_clears_its_count(
    e: &mut Engine,
    node: Ptr,
    index: u32,
    scale: f32,
) {
    visit_the_scaler_multiplies_one_value_of_every_node_and_clears_its_count(e, node, index, scale)
}

fn visit_the_scaler_multiplies_one_value_of_every_node_and_clears_its_count(
    e: &mut Engine,
    node: Ptr,
    index: u32,
    scale: f32,
) {
    let node = node.addr();
    let product = rounded(x87_load32(e.mem.u32(node + 4 * index)) * x87_m32(scale.to_bits()));
    e.mem.set_u32(node + 4 * index, store_float(product));
    e.mem.set_u16(node + COUNTS + 2 * index, 0);
    let mut at = 0u32;
    while (at as i32) < child_count(e, node) {
        let child = child_at(e, node, at);
        visit_the_scaler_multiplies_one_value_of_every_node_and_clears_its_count(
            e,
            Ptr::new(child),
            index,
            x87_quiet(scale),
        );
        at += 1;
    }
}

// Typed from 00e0c860
pub fn hk_monitor_stream_analyzer_find_max_timer_name_indent(
    e: &mut Engine,
    node: Ptr,
    depth: u32,
    width: u32,
    only_open: u8,
) -> i32 {
    visit_hk_monitor_stream_analyzer_find_max_timer_name_indent(e, node, depth, width, only_open)
}

fn visit_hk_monitor_stream_analyzer_find_max_timer_name_indent(
    e: &mut Engine,
    node: Ptr,
    depth: u32,
    width: u32,
    only_open: u8,
) -> i32 {
    let node = node.addr();
    let name = e.mem.u32(node + NODE_NAME);
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(name))
    ) as u32;
    let mut best = length
        .wrapping_add(depth.wrapping_mul(width))
        .wrapping_add(8) as i32;
    if only_open != 0 && e.mem.u32(node + NODE_FLAGS) & 1 == 0 {
        return best;
    }
    let mut at = 0u32;
    while (at as i32) < child_count(e, node) {
        let child = child_at(e, node, at);
        let answer = visit_hk_monitor_stream_analyzer_find_max_timer_name_indent(
            e,
            Ptr::new(child),
            depth.wrapping_add(1),
            width,
            only_open,
        );
        if answer > best {
            best = answer;
        }
        at += 1;
    }
    best
}

// Typed from 00e0c8e0
pub fn hk_write_rec(e: &mut Engine, stream: u32, node: Ptr, depth: u32, scale: f32) {
    visit_hk_write_rec(e, stream, node, depth, scale)
}

fn visit_hk_write_rec(e: &mut Engine, stream: u32, node: Ptr, depth: u32, scale: f32) {
    let node = node.addr();
    if depth != 0 {
        if (depth as i32) > 1 {
            for _ in 0..depth - 1 {
                e.call(PRINTF, &args![stream, 0x0109_e324u32]);
            }
        }
        let (count, used) = count_summary(e, node);
        let name = e.mem.u32(node + NODE_NAME);
        e.with_stack(0x134, |e, buffer| {
            let buffer = buffer.addr();
            e.call(
                SNPRINTF,
                &args![buffer, 0xc8u32, 0x0108_03c0u32, name, count],
            );
            if (count as i32) <= 1 {
                e.call(SNPRINTF, &args![buffer, 0xc8u32, 0x0101_9f08u32, name]);
            } else if x87_load32(scale.to_bits()) == 1.0 {
                e.call(
                    SNPRINTF,
                    &args![buffer, 0xc8u32, 0x010e_a678u32, name, count],
                );
            } else {
                let shown = rounded(x87_load32(scale.to_bits()) * f64::from(count as i32));
                e.call(
                    SNPRINTF,
                    &args![buffer, 0xc8u32, 0x010e_a6b4u32, name, shown],
                );
            }
            e.call(PRINTF, &args![stream, 0x010e_a6acu32, buffer]);
            for _ in 0..3 {
                e.call(PRINTF, &args![stream, 0x0109_e324u32]);
            }
            if (used as i32) <= 0 {
                e.call(PRINTF, &args![stream, 0x010e_a6a0u32, 0.0f64]);
            } else {
                let mut remaining = used as i32;
                for slot in 0..8u32 {
                    let slot_count = u32::from(e.mem.u16(node + COUNTS + 2 * slot));
                    if slot_count == 0 {
                        continue;
                    }
                    let mut value = store_float(rounded(
                        x87_load32(e.mem.u32(node + 4 * slot)) * x87_m32(scale.to_bits()),
                    ));
                    if (slot_count as i32) < (count as i32) {
                        let ratio = rounded(f64::from(count as i32) / f64::from(slot_count as i32));
                        value = store_float(rounded(ratio * x87_m32(value)));
                    }
                    remaining -= 1;
                    let format = if remaining == 0 {
                        0x010e_a6a0u32
                    } else {
                        0x010e_a660u32
                    };
                    e.call(PRINTF, &args![stream, format, x87_load32(value)]);
                }
            }
        });
    }
    let mut at = 0u32;
    while (at as i32) < child_count(e, node) {
        let child = child_at(e, node, at);
        visit_hk_write_rec(
            e,
            stream,
            Ptr::new(child),
            depth.wrapping_add(1),
            x87_quiet(scale),
        );
        at += 1;
    }
}

// Typed from 00e0cb80
pub fn the_named_child_lookup_can_fall_back_to_the_first_child(
    e: &mut Engine,
    node: u32,
    name: u32,
    first_if_none: u8,
) -> u32 {
    let mut at = 0u32;
    while (at as i32) < child_count(e, node) {
        let child = child_at(e, node, at);
        let child_name = e.mem.u32(child + NODE_NAME);
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                e,
                Ptr::new(name),
                Ptr::new(child_name)
            )
        ) as u32
            == 0
        {
            return child;
        }
        at += 1;
    }
    if first_if_none != 0 && child_count(e, node) > 0 {
        return child_at(e, node, 0);
    }
    0
}

// Typed from 00e0cbe0
pub fn the_next_named_child_lookup_starts_after_the_given_child(
    e: &mut Engine,
    node: u32,
    after: u32,
    name: u32,
) -> u32 {
    let count = e.mem.i32(node + CHILDREN + 4);
    let mut index = 0i32;
    if count > 0 {
        let data = e.mem.u32(node + CHILDREN);
        while e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) != after {
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    index += 1;
    while index < count {
        let child = child_at(e, node, index as u32);
        let child_name = e.mem.u32(child + NODE_NAME);
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                e,
                Ptr::new(name),
                Ptr::new(child_name)
            )
        ) as u32
            == 0
        {
            return child;
        }
        index += 1;
        if index >= e.mem.i32(node + CHILDREN + 4) {
            break;
        }
    }
    0
}

// Typed from 00e0ccf0
pub fn the_hint_clearer_zeroes_one_word_of_each_element_and_the_word_at_0x10(
    e: &mut Engine,
    this: Ptr,
) {
    let this = this.addr();
    e.mem.set_u32(this + 0x10, 0);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this + 4) {
        let data = e.mem.u32(this);
        e.mem
            .set_u32(data.wrapping_add(index.wrapping_mul(12)) + 4, 0);
        index += 1;
    }
}

// Typed from 00e0d000
pub fn the_node_constructor_clears_the_node_and_joins_its_parent(
    e: &mut Engine,
    this: Ptr,
    parent: Ptr,
    name: u32,
    kind: u32,
) -> Ptr {
    let node = this.addr();
    e.mem.set_u32(node + CHILDREN, 0);
    e.mem.set_u32(node + CHILDREN + 4, 0);
    e.mem.set_u32(node + CHILDREN + 8, NOT_OWNED);
    e.mem.set_u32(node + 0x48, parent.addr());
    e.mem.set_u32(node + NODE_NAME, name);
    e.mem.set_u32(node + NODE_FLAGS, 0);
    e.mem.set_u32(node + NODE_KIND, kind);
    if parent.addr() != 0 {
        let allocator = heap_allocator(e);
        push_word(e, allocator, parent.addr() + CHILDREN, node);
    }
    for slot in 0..8u32 {
        e.mem.set_u32(node + 4 * slot, 0);
        e.mem.set_u16(node + COUNTS + 2 * slot, 0);
    }
    e.mem.set_f64(node + START_TIME, 0.0);
    this
}

// Typed from 00e0d0a0
pub fn hk_monitor_stream_analyzer_node_destructor(e: &mut Engine, this: Ptr) {
    let node = this.addr();
    let mut at = 0u32;
    while (at as i32) < child_count(e, node) {
        let child = child_at(e, node, at);
        if child != 0 {
            e.call(0x00dd_eff0, &args![child, 1u32]);
        }
        at += 1;
    }
    e.mem.set_u32(node + CHILDREN + 4, 0);
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(node + CHILDREN + 8);
    e.mem.set_u32(node + CHILDREN + 4, 0);
    if capacity & NOT_OWNED == 0 {
        let data = e.mem.u32(node + CHILDREN);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(node + CHILDREN + 8, NOT_OWNED);
    e.mem.set_u32(node + CHILDREN, 0);
}

// Typed from 00e0d2c0
pub fn hk_monitor_stream_analyzer_show_combined_thread_summary_rec(
    e: &mut Engine,
    stream: u32,
    node: u32,
    depth: i32,
    threads: i32,
    spus: i32,
    config: u32,
) {
    visit_hk_monitor_stream_analyzer_show_combined_thread_summary_rec(
        e, stream, node, depth, threads, spus, config,
    )
}

fn visit_hk_monitor_stream_analyzer_show_combined_thread_summary_rec(
    e: &mut Engine,
    stream: u32,
    node: u32,
    depth: i32,
    threads: i32,
    spus: i32,
    config: u32,
) {
    e.with_stack(0x2c, |e, block| {
        let block = block.addr();
        let (text, array) = (block + 0x14, block + 0x20);
        open_text(e, text, array);
        let columns = threads.wrapping_add(spus);
        let marks = e.mem.u8(config + 0x10) != 0;
        if depth != 0 {
            if marks {
                let mark = if e.mem.u32(config + 0x14) == node {
                    u32::from(e.mem.u8(config + 0x18))
                } else {
                    0x20
                };
                put_char(e, text, mark);
            }
            let indent = e.mem.i32(config + 8).wrapping_mul(depth.wrapping_sub(1));
            put_spaces(e, text, indent);
            if marks {
                let mark = if e.mem.i32(node + CHILDREN + 4) < 1 {
                    0x20
                } else if e.mem.u8(node + NODE_FLAGS) & 1 == 0 {
                    u32::from(e.mem.u8(config + 0x18))
                } else {
                    u32::from(e.mem.u8(config + 0x19))
                };
                put_char(e, text, mark);
            }
            let mut total = 0u32;
            for slot in 0..columns.max(0) as u32 {
                total = total.wrapping_add(u32::from(e.mem.u16(node + COUNTS + 2 * slot)));
            }
            let name = e.mem.u32(node + NODE_NAME);
            e.call(PRINTF, &args![text, 0x010e_a6ccu32, name, total]);
            let (mut sum_threads, mut sum_spus) = (0u32, 0u32);
            let (mut count_threads, mut count_spus) = (0u32, 0u32);
            let base_column = e.mem.i32(config + 0xc).wrapping_mul(depth.wrapping_sub(1));
            let mut index = 0i32;
            while index < columns {
                let column = base_column.wrapping_add(e.mem.i32(config + 4).wrapping_mul(index));
                column_gap(e, text, array, config, column);
                let slot = index as u32;
                let count = u32::from(e.mem.u16(node + COUNTS + 2 * slot));
                let shown = x87_load32(e.mem.u32(node + 4 * slot));
                e.call(PRINTF, &args![text, 0x010e_a6c0u32, shown, count]);
                let value = x87_load32(e.mem.u32(node + 4 * slot));
                if index < threads {
                    sum_threads = store_float(rounded(value + x87_m32(sum_threads)));
                    count_threads = count_threads.wrapping_add(count);
                } else {
                    sum_spus = store_float(rounded(value + x87_m32(sum_spus)));
                    count_spus = count_spus.wrapping_add(count);
                }
                index += 1;
            }
            let mut next = columns;
            if threads > 1 {
                let column = base_column.wrapping_add(e.mem.i32(config + 4).wrapping_mul(next));
                column_gap(e, text, array, config, column);
                next = next.wrapping_add(1);
                let average = rounded(x87_load32(sum_threads) / f64::from(threads));
                e.call(PRINTF, &args![text, 0x010e_a6c0u32, average, count_threads]);
            }
            if spus > 1 {
                let column = base_column.wrapping_add(e.mem.i32(config + 4).wrapping_mul(next));
                column_gap(e, text, array, config, column);
                let average = rounded(x87_load32(sum_spus) / f64::from(spus));
                e.call(PRINTF, &args![text, 0x010e_a6c0u32, average, count_spus]);
            }
            let data = e.mem.u32(array);
            e.call(STREAM_PUT_STRING, &args![stream, data]);
            put_char(e, stream, 0xa);
        }
        if !marks || e.mem.u8(node + NODE_FLAGS) & 1 != 0 {
            let mut index = 0u32;
            while (index as i32) < child_count(e, node) {
                let child = child_at(e, node, index);
                visit_hk_monitor_stream_analyzer_show_combined_thread_summary_rec(
                    e,
                    stream,
                    child,
                    depth.wrapping_add(1),
                    threads,
                    spus,
                    config,
                );
                index += 1;
            }
        }
        close_text(e, text, array);
    });
}

// Typed from 00e0f700
pub fn answers_this(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00e10820
pub fn the_running_child_is_found_by_bisection_and_then_a_scan(
    e: &mut Engine,
    node: u32,
    time: f64,
    index: u32,
) -> u32 {
    let time = quiet_f64(time);
    let mut high = e.mem.i32(node + CHILDREN + 4);
    let mut low = 0i32;
    if high > 2 {
        loop {
            let data = e.mem.u32(node + CHILDREN);
            let middle = high.wrapping_add(low) >> 1;
            let child = e
                .mem
                .u32(data.wrapping_add((middle as u32).wrapping_mul(4)));
            if e.mem.u32(child + NODE_KIND) == 2 {
                break;
            }
            if time < e.mem.f64(child + START_TIME) {
                high = middle;
            } else {
                low = middle;
            }
            if high.wrapping_sub(low) <= 2 {
                break;
            }
        }
    }
    if low >= high {
        return 0;
    }
    let data = e.mem.u32(node + CHILDREN);
    let mut at = low;
    loop {
        let child = e.mem.u32(data.wrapping_add((at as u32).wrapping_mul(4)));
        if e.mem.u32(child + NODE_KIND) != 2 {
            let end =
                rounded(x87_load32(e.mem.u32(child + 4 * index)) + e.mem.f64(child + START_TIME));
            if end >= time {
                if time >= e.mem.f64(child + START_TIME) {
                    return child;
                }
                return 0;
            }
        }
        at += 1;
        if at >= high {
            break;
        }
    }
    0
}

// Typed from 00e108b0
pub fn indenter_indenter(e: &mut Engine, this: Ptr) -> Ptr {
    let array = this.addr();
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
    let allocator = object_allocator(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if (capacity as i32) < 0x40 {
        let doubled = capacity.wrapping_add(capacity);
        let target = if (doubled as i32) > 0x40 {
            doubled
        } else {
            0x40
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target as i32,
                1u32 as i32
            )
        );
    }
    let allocator = object_allocator(e);
    reserve_one_more(e, allocator, array, 1);
    let at = e.mem.u32(array + 4).wrapping_add(e.mem.u32(array));
    e.mem.set_u8(at, 0);
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    this
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
