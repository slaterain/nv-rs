use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const START_TIME: u32 = 0x40;
fn quiet_f64(value: f64) -> f64 {
    let bits = value.to_bits();
    if value.is_nan() {
        f64::from_bits(bits | 1 << 51)
    } else {
        value
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const MEM_COPY: u32 = 0x00cb_1260;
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
const COUNTS: u32 = 0x20;
const NODE_KIND: u32 = 0x54;
const NODE_NAME: u32 = 0x4c;
fn allocate_node(e: &mut Engine, parent: u32, name: u32, kind: u32) -> u32 {
    let allocator = heap_allocator(e);
    let block = e.vcall(allocator, 4, &args![NODE_SIZE]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00e0_d000, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_node_constructor_clears_the_node_and_joins_its_parent(e, Ptr::new(block), Ptr::new(parent), name, kind))
        .cast::<()>()
        .addr()
}
fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let data = e.mem.u32(node + CHILDREN);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(4)))
}
fn child_count(e: &Engine, node: u32) -> i32 {
    e.mem.i32(node + CHILDREN + 4)
}
const CHILDREN: u32 = 0x30;
const NODE_SIZE: u32 = 0x58;
const PRINTF: u32 = 0x00cc_0410;
fn indent_deeper(e: &mut Engine, array: u32) {
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    e.mem.set_u8(data.wrapping_add(size).wrapping_sub(1), 0x20);
    indent_push(e, array, 0x20);
    indent_push(e, array, 0);
}
fn indent_shallower(e: &mut Engine, array: u32) {
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4).wrapping_sub(2);
    e.mem.set_u32(array + 4, size);
    e.mem.set_u8(data.wrapping_add(size).wrapping_sub(1), 0);
}
fn object_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x14)
}
fn reserve_at_least(e: &mut Engine, allocator: u32, array: u32, wanted: u32, element: u32) {
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if (capacity as i32) < wanted as i32 {
        let doubled = capacity.wrapping_add(capacity);
        let target = if (wanted as i32) < doubled as i32 {
            doubled
        } else {
            wanted
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target as i32,
                element as i32
            )
        );
    }
}
fn indent_push(e: &mut Engine, array: u32, character: u8) {
    let allocator = object_allocator(e);
    reserve_one_more(e, allocator, array, 1);
    let at = e.mem.u32(array).wrapping_add(e.mem.u32(array + 4));
    e.mem.set_u8(at, character);
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const NOT_OWNED: u32 = 0x8000_0000;
const SIZE_MAP_GET: u32 = 0x00d8_7800;
const SIZE_MAP_INSERT: u32 = 0x00d8_74d0;
fn append_named_node(e: &mut Engine, array: u32, name: u32) -> u32 {
    let allocator = object_allocator(e);
    let size = e.mem.u32(array + 4);
    reserve_at_least(e, allocator, array, size.wrapping_add(1), NODE_SIZE);
    let element = e
        .mem
        .u32(array + 4)
        .wrapping_mul(NODE_SIZE)
        .wrapping_add(e.mem.u32(array));
    if element != 0 {
        e.mem.set_u32(element + CHILDREN, 0);
        e.mem.set_u32(element + CHILDREN + 4, 0);
        e.mem.set_u32(element + CHILDREN + 8, NOT_OWNED);
    }
    let grown = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, grown.wrapping_add(1));
    let element = size.wrapping_mul(NODE_SIZE).wrapping_add(e.mem.u32(array));
    if element == 0 {
        0
    } else {
        typed_call!(FAMILY,0x00e0_d000, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_node_constructor_clears_the_node_and_joins_its_parent(e, Ptr::new(element), Ptr::new(0), name, 0))
            .cast::<()>()
            .addr()
    }
}
fn find_node_by_name(e: &mut Engine, array: u32, name: u32) -> Option<u32> {
    let mut index = e.mem.i32(array + 4).wrapping_sub(1);
    while index >= 0 {
        let element = e
            .mem
            .u32(array)
            .wrapping_add((index as u32).wrapping_mul(NODE_SIZE));
        let element_name = e.mem.u32(element + NODE_NAME);
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                e,
                Ptr::new(name),
                Ptr::new(element_name)
            )
        ) as u32
            == 0
        {
            return Some(element);
        }
        index -= 1;
    }
    None
}
fn merge_values(e: &mut Engine, dest: u32, source: u32, dest_first: bool) {
    for slot in 0..8u32 {
        let (d, s) = (e.mem.u32(dest + 4 * slot), e.mem.u32(source + 4 * slot));
        let sum = if slot == 0 && dest_first {
            rounded(x87_load32(d) + x87_m32(s))
        } else {
            rounded(x87_load32(s) + x87_m32(d))
        };
        e.mem.set_u32(dest + 4 * slot, store_float(sum));
        let count = e
            .mem
            .u16(dest + COUNTS + 2 * slot)
            .wrapping_add(e.mem.u16(source + COUNTS + 2 * slot));
        e.mem.set_u16(dest + COUNTS + 2 * slot, count);
    }
}
fn destroy_node_array(e: &mut Engine, allocator: u32, array: u32) {
    let count = e.mem.i32(array + 4);
    let mut at = e.mem.u32(array);
    for _ in 0..count.max(0) {
        typed_call!(FAMILY,0x00e0_d0a0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_node_destructor(e, Ptr::new(at)));
        at = at.wrapping_add(NODE_SIZE);
    }
    release_array(e, allocator, array, NODE_SIZE);
}
fn release_array(e: &mut Engine, allocator: u32, array: u32, element: u32) {
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & NOT_OWNED == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
// Typed from 00e0c210
pub fn draw_number(e: &mut Engine, image: u32, number: i32, width: u32) {
    let mut divisor = 1000i32;
    let mut at = image;
    loop {
        let digit = (number / divisor) % 10;
        typed_call!(FAMILY,0x00e0_c1c0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_glyph_drawer_sets_the_pixels_whose_row_word_has_a_top_nibble(e, digit as u32, width, at));
        divisor /= 10;
        at = at.wrapping_add(0x1c);
        if divisor < 1 {
            break;
        }
    }
}

// Typed from 00e0cc40
pub fn the_running_node_search_starts_at_the_candidate_and_goes_down(
    e: &mut Engine,
    fallback: u32,
    start: u32,
    time: f64,
    index: u32,
) -> u32 {
    let mut candidate = start;
    let mut keep = false;
    if start != 0 {
        let value =
            rounded(x87_load32(e.mem.u32(start + 4 * index)) + e.mem.f64(start + START_TIME));
        keep = value >= time;
    }
    if !keep {
        candidate = fallback;
    }
    while candidate != 0 {
        let deeper = typed_call!(FAMILY,0x00e1_0820, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_running_child_is_found_by_bisection_and_then_a_scan(e, candidate, quiet_f64(time), index));
        if deeper == 0 {
            break;
        }
        candidate = deeper;
    }
    candidate
}

// Typed from 00e0ce00
pub fn a_recorded_frame_is_copied_into_the_buffer_and_the_thread_array(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    begin: u32,
    end: u32,
    frame: Ptr,
) -> Ptr {
    let this = this.addr();
    let size = end.wrapping_sub(begin);
    let room = (e.mem.u32(this + 0x14) & CAPACITY_MASK).wrapping_sub(e.mem.u32(this + 0x10));
    if (room as i32) < size as i32 {
        e.mem.set_u8(out.addr(), 0);
        return out;
    }
    let allocator = heap_allocator(e);
    let frames = e
        .mem
        .u32(this)
        .wrapping_add(e.mem.u32(frame.addr() + 0x18).wrapping_mul(12));
    reserve_one_more(e, allocator, frames, 0x24);
    let slot = e
        .mem
        .u32(frames)
        .wrapping_add(e.mem.u32(frames + 4).wrapping_mul(0x24));
    if slot != 0 {
        typed_call!(FAMILY,0x00e0_c320, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_frame_info_hk_monitor_stream_frame_info(e, Ptr::new(slot))).cast::<()>();
    }
    let count = e.mem.u32(frames + 4);
    let slot = e.mem.u32(frames).wrapping_add(count.wrapping_mul(0x24));
    e.mem.set_u32(frames + 4, count.wrapping_add(1));
    for word in 0..9u32 {
        let value = e.mem.u32(frame.addr() + 4 * word);
        e.mem.set_u32(slot + 4 * word, value);
    }
    let used = e.mem.u32(this + 0x10);
    e.mem.set_u32(slot + 0x1c, used);
    e.mem.set_u32(slot + 0x20, used.wrapping_add(size));
    let used = e.mem.u32(this + 0x10);
    e.mem.set_u32(this + 0x10, used.wrapping_add(size));
    let buffer = e.mem.u32(this + 0xc);
    e.call(MEM_COPY, &args![buffer.wrapping_add(used), begin, size]);
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e0d180
pub fn merging_children_creates_the_missing_ones_and_blends_one_value(
    e: &mut Engine,
    dest: u32,
    source: u32,
    dest_index: i32,
    source_index: u32,
    scale: f32,
) {
    visit_merging_children_creates_the_missing_ones_and_blends_one_value(
        e,
        dest,
        source,
        dest_index,
        source_index,
        scale,
    )
}

fn visit_merging_children_creates_the_missing_ones_and_blends_one_value(
    e: &mut Engine,
    dest: u32,
    source: u32,
    dest_index: i32,
    source_index: u32,
    scale: f32,
) {
    let dest_index = dest_index.min(6) as u32;
    if child_count(e, source) <= 0 {
        return;
    }
    let one_minus = rounded(1.0 - x87_load32(scale.to_bits()));
    e.with_stack(4, |e, hint| {
        e.mem.set_u32(hint.addr(), 0);
        let mut at = 0u32;
        loop {
            let child = child_at(e, source, at);
            let name = e.mem.u32(child + NODE_NAME);
            let found = typed_call!(FAMILY,0x00e0_c690, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_child_search_tries_the_hint_first_and_then_every_child(e, dest, name, hint));
            let index = e.mem.u32(hint.addr());
            let target = if found {
                child_at(e, dest, index)
            } else {
                let kind = e.mem.u32(child + NODE_KIND);
                let name = e.mem.u32(child + NODE_NAME);
                allocate_node(e, dest, name, kind)
            };
            let value = rounded(x87_load32(e.mem.u32(child + 4 * source_index)) *  one_minus);
            let sum = rounded(value +  x87_m32(e.mem.u32(target + 4 * dest_index)));
            let count = e.mem.u16(child + COUNTS + 2 * source_index);
            e.mem.set_u32(target + 4 * dest_index, store_float(sum));
            e.mem.set_u16(target + COUNTS + 2 * dest_index, count);
            visit_merging_children_creates_the_missing_ones_and_blends_one_value(
                e,
                target,
                child,
                dest_index as i32,
                source_index,
                x87_quiet(scale),
            );
            let children = child_count(e, source);
            if (index as i32) < children - 1 {
                e.mem.set_u32(hint.addr(), index.wrapping_add(1));
            }
            at += 1;
            if (at as i32) >= children {
                break;
            }
        }
    });
}

// Typed from 00e0d880
pub fn adding_trees_sums_the_values_and_makes_missing_children(
    e: &mut Engine,
    dest: u32,
    source: u32,
) {
    visit_adding_trees_sums_the_values_and_makes_missing_children(e, dest, source)
}

fn visit_adding_trees_sums_the_values_and_makes_missing_children(
    e: &mut Engine,
    dest: u32,
    source: u32,
) {
    let mut at = 0u32;
    while (at as i32) < child_count(e, source) {
        let child = child_at(e, source, at);
        let name = e.mem.u32(child + NODE_NAME);
        let mut target = typed_call!(FAMILY,0x00e0_cb80, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_named_child_lookup_can_fall_back_to_the_first_child(e, dest, name, 0));
        if target == 0 {
            let kind = e.mem.u32(child + NODE_KIND);
            let name = e.mem.u32(child + NODE_NAME);
            target = allocate_node(e, dest, name, kind);
        }
        for slot in 0..8u32 {
            let mine = e.mem.u32(target + 4 * slot);
            let theirs = e.mem.u32(child + 4 * slot);
            let sum = if slot == 0 {
                rounded(x87_load32(mine) + x87_m32(theirs))
            } else {
                rounded(x87_load32(theirs) + x87_m32(mine))
            };
            e.mem.set_u32(target + 4 * slot, store_float(sum));
            let count = e.mem.u16(target + COUNTS + 2 * slot);
            let added = e.mem.u16(child + COUNTS + 2 * slot);
            e.mem
                .set_u16(target + COUNTS + 2 * slot, count.wrapping_add(added));
        }
        visit_adding_trees_sums_the_values_and_makes_missing_children(e, target, child);
        at += 1;
    }
}

// Typed from 00e0eef0
pub fn hk_monitor_stream_analyzer_write_raw_statistics(e: &mut Engine, this: Ptr, stream: u32) {
    let analyzer = this.addr();
    e.with_stack(0xc, |e, array| {
        let array = array.addr();
        typed_call!(
            FAMILY,
            0x00e1_08b0,
            crate::havok::dispatch_ops::hkmonitorstreamanalyzer::indenter_indenter(
                e,
                Ptr::new(array)
            )
        )
        .cast::<()>();
        let first = e.mem.u32(analyzer);
        let frames = e.mem.u32(first + 4);
        let (threads, spus) = (e.mem.u32(analyzer + 0x18), e.mem.u32(analyzer + 0x1c));
        e.call(
            PRINTF,
            &args![stream, 0x010e_a838u32, threads, spus, frames],
        );
        let mut thread = 0u32;
        let mut thread_offset = 0u32;
        'threads: while (thread as i32) < e.mem.i32(analyzer + 4) {
            let frames = e.mem.u32(analyzer).wrapping_add(thread_offset);
            let mut frame = 0u32;
            let mut record_offset = 0u32;
            if e.mem.i32(frames + 4) > 0 {
                loop {
                    let record = e.mem.u32(frames).wrapping_add(record_offset);
                    let (heading, thread_id, counter) = (
                        e.mem.u32(record),
                        e.mem.u32(record + 0x18),
                        e.mem.u32(record + 0xc),
                    );
                    e.call(
                        PRINTF,
                        &args![stream, 0x010e_a7f0u32, heading, frame, thread_id, counter],
                    );
                    let buffer = e.mem.u32(analyzer + 0xc);
                    let mut at = e.mem.u32(record + 0x1c).wrapping_add(buffer);
                    let end = e.mem.u32(record + 0x20).wrapping_add(buffer);
                    let allocator = object_allocator(e);
                    reserve_at_least(e, allocator, array, 1, 1);
                    e.mem.set_u32(array + 4, 1);
                    let data = e.mem.u32(array);
                    e.mem.set_u8(data, 0);
                    while at < end {
                        let name = e.mem.u32(at);
                        let tag = e.mem.u8(name) as i8 as i32;
                        match tag {
                            0x54 => {
                                let (word1, word2) = (e.mem.u32(at + 4), e.mem.u32(at + 8));
                                let indent = e.mem.u32(array);
                                e.call(
                                    PRINTF,
                                    &args![stream, 0x010e_a7d4u32, indent, name + 2, word1, word2],
                                );
                                indent_deeper(e, array);
                                at = at.wrapping_add(0xc);
                            }
                            0x45 => {
                                indent_shallower(e, array);
                                let (word1, word2) = (e.mem.u32(at + 4), e.mem.u32(at + 8));
                                let indent = e.mem.u32(array);
                                e.call(
                                    PRINTF,
                                    &args![stream, 0x010e_a7bcu32, indent, name + 2, word1, word2],
                                );
                                at = at.wrapping_add(0xc);
                            }
                            0x53 => {
                                indent_shallower(e, array);
                                let (word1, word2) = (e.mem.u32(at + 4), e.mem.u32(at + 8));
                                let indent = e.mem.u32(array);
                                e.call(
                                    PRINTF,
                                    &args![stream, 0x010e_a784u32, indent, name + 2, word1, word2],
                                );
                                indent_deeper(e, array);
                                at = at.wrapping_add(0xc);
                            }
                            0x6c => {
                                indent_shallower(e, array);
                                let (word1, word2) = (e.mem.u32(at + 4), e.mem.u32(at + 8));
                                let indent = e.mem.u32(array);
                                e.call(
                                    PRINTF,
                                    &args![stream, 0x010e_a768u32, indent, name + 2, word1, word2],
                                );
                                at = at.wrapping_add(0xc);
                            }
                            0x4c => {
                                let (word1, word2) = (e.mem.u32(at + 4), e.mem.u32(at + 8));
                                let indent = e.mem.u32(array);
                                e.call(
                                    PRINTF,
                                    &args![stream, 0x010e_a7a0u32, indent, name + 2, word1, word2],
                                );
                                let split = e.mem.u32(at + 0xc);
                                e.call(
                                    PRINTF,
                                    &args![stream, 0x010e_a784u32, indent, split + 2, word1, word2],
                                );
                                indent_deeper(e, array);
                                at = at.wrapping_add(0x10);
                            }
                            0x4d => {
                                let value = x87_load32(e.mem.u32(at + 4));
                                let indent = e.mem.u32(array);
                                e.call(
                                    PRINTF,
                                    &args![stream, 0x010e_a754u32, indent, name + 1, value],
                                );
                                at = at.wrapping_add(8);
                            }
                            0x4e => at = at.wrapping_add(4),
                            0x6d => {
                                let (word1, word2) = (e.mem.u32(at + 4), e.mem.u32(at + 8));
                                let kind = if (word2 as i32) < 0 {
                                    0x010e_a74cu32
                                } else {
                                    0x010e_a744u32
                                };
                                let indent = e.mem.u32(array);
                                e.call(
                                    PRINTF,
                                    &args![
                                        stream,
                                        0x010e_a724u32,
                                        indent,
                                        kind,
                                        name + 1,
                                        word1,
                                        word2 & 0x7fff_ffff
                                    ],
                                );
                                at = at.wrapping_add(0xc);
                            }
                            // `F`, `O`, `P` and `p`: the exe's jump goes straight back to the
                            // loop test without moving `at`.
                            0x46 | 0x4f | 0x50 | 0x70 => {}
                            _ => break 'threads,
                        }
                    }
                    record_offset = record_offset.wrapping_add(0x24);
                    frame += 1;
                    if (frame as i32) >= e.mem.i32(frames + 4) {
                        break;
                    }
                }
            }
            thread_offset = thread_offset.wrapping_add(0xc);
            thread += 1;
        }
        let allocator = object_allocator(e);
        e.mem.set_u32(array + 4, 0);
        let capacity = e.mem.u32(array + 8);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, capacity & CAPACITY_MASK]);
        }
    });
}

// Typed from 00e0f710
pub fn resizing_the_array_of_arrays_constructs_new_ones_and_frees_the_extra_ones(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    b: u32,
) {
    let array = this.addr();
    let wanted = a.wrapping_add(b);
    let allocator = heap_allocator(e);
    reserve_at_least(e, allocator, array, wanted, 12);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let excess = size.wrapping_sub(wanted) as i32;
    let mut element = data.wrapping_add(wanted.wrapping_mul(12));
    for _ in 0..excess.max(0) {
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(element + 8);
        e.mem.set_u32(element + 4, 0);
        if (capacity as i32) >= 0 {
            let inner = e.mem.u32(element);
            e.vcall(
                allocator,
                0x10,
                &args![inner, (capacity & CAPACITY_MASK).wrapping_mul(0x24)],
            );
        }
        e.mem.set_u32(element, 0);
        e.mem.set_u32(element + 8, NOT_OWNED);
        element = element.wrapping_add(12);
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let fresh = wanted.wrapping_sub(size) as i32;
    let mut element = data.wrapping_add(size.wrapping_mul(12));
    for _ in 0..fresh.max(0) {
        if element != 0 {
            e.mem.set_u32(element, 0);
            e.mem.set_u32(element + 4, 0);
            e.mem.set_u32(element + 8, NOT_OWNED);
        }
        element = element.wrapping_add(12);
    }
    e.mem.set_u32(array + 0x18, a);
    e.mem.set_u32(array + 4, wanted);
    e.mem.set_u32(array + 0x1c, b);
    typed_call!(FAMILY,0x00e0_ccf0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_hint_clearer_zeroes_one_word_of_each_element_and_the_word_at_0x10(e, this));
}

// Typed from 00e0f880
pub fn hk_build_size_per_name(e: &mut Engine, node: Ptr, map: u32) {
    visit_hk_build_size_per_name(e, node, map)
}

fn visit_hk_build_size_per_name(e: &mut Engine, node: Ptr, map: u32) {
    let node = node.addr();
    let name = e.mem.u32(node + NODE_NAME);
    let mut entry = e.call(SIZE_MAP_GET, &args![map, name, 0u32]).u32();
    if entry == 0 {
        let allocator = object_allocator(e);
        let block = e.vcall(allocator, 4, &args![0x70u32]).u32();
        entry = 0;
        if block != 0 {
            typed_call!(FAMILY,0x00e0_d000, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_node_constructor_clears_the_node_and_joins_its_parent(e, Ptr::new(block), Ptr::new(0), 0, 0)).cast::<()>();
            for (offset, value) in [
                (0x58u32, 0u32),
                (0x5c, 0),
                (0x60, NOT_OWNED),
                (0x64, 0),
                (0x68, 0),
                (0x6c, NOT_OWNED),
            ] {
                e.mem.set_u32(block + offset, value);
            }
            entry = block;
        }
        e.mem.set_u32(entry.wrapping_add(NODE_NAME), name);
        e.call(SIZE_MAP_INSERT, &args![map, name, entry]);
    }
    merge_values(e, entry, node, true);
    let mut index = 0u32;
    if child_count(e, node) > 0 {
        loop {
            let child = child_at(e, node, index);
            visit_hk_build_size_per_name(e, Ptr::new(child), map);
            let child_name = e.mem.u32(child + NODE_NAME);
            let target = match find_node_by_name(e, entry + 0x64, child_name) {
                Some(found) => found,
                None => append_named_node(e, entry + 0x64, child_name),
            };
            merge_values(e, target, child, false);
            index += 1;
            if (index as i32) >= child_count(e, node) {
                break;
            }
        }
    }
    let parent = e.mem.u32(node + 0x48);
    if parent != 0 {
        let parent_name = e.mem.u32(parent + NODE_NAME);
        let target = match find_node_by_name(e, entry + 0x58, parent_name) {
            Some(found) => found,
            None => append_named_node(e, entry + 0x58, parent_name),
        };
        merge_values(e, target, parent, true);
    }
}

// Typed from 00e10930
pub fn hk_monitor_stream_analyzer_print_by_type_info_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let allocator = object_allocator(e);
    destroy_node_array(e, allocator, base + 0x64);
    let allocator = object_allocator(e);
    destroy_node_array(e, allocator, base + 0x58);
    typed_call!(FAMILY,0x00e0_d0a0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_node_destructor(e, this));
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
