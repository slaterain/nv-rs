use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CHILDREN: u32 = 0x30;
const ONE_DOUBLE: u32 = 0x0101_2070;
const START_TIME: u32 = 0x40;
fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let data = e.mem.u32(node + CHILDREN);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(4)))
}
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
const PRINTF: u32 = 0x00cc_0410;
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
    typed_call!(
        FAMILY,
        0x00cc_0630,
        crate::havok::service_ops::hkostream::hk_ostream_constructor_ov2(
            e,
            Ptr::new(stream),
            Ptr::new(array)
        )
    );
}
const NOT_OWNED: u32 = 0x8000_0000;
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
const COLOR_MAP_CLEAR: u32 = 0x00cb_1a90;
const COLOR_MAP_DELETE: u32 = 0x00a2_9680;
const COLOR_MAP_RESERVE: u32 = 0x00cb_1fe0;
const MAP_GET: u32 = 0x00cb_1980;
const MAP_INSERT: u32 = 0x00cb_1870;
const NODE_NAME: u32 = 0x4c;
const LIMIT_UNSET: u32 = 0x0101_2054;
const MEM_SET: u32 = 0x00cb_1280;
const THOUSANDTH: u32 = 0x0101_6978;
const TICK_THRESHOLD: u32 = 0x0101_712c;
fn ftol(e: &mut Engine, value: f64) -> i32 {
    e.call(FTOL, &args![value]).i32()
}
const FTOL: u32 = 0x00ec_62c0;
const COUNTS: u32 = 0x20;
const NODE_SIZE: u32 = 0x58;
fn pop_timer(e: &mut Engine, stack_a: u32, stack_b: u32) {
    let wanted = e.mem.i32(stack_a + 4).wrapping_sub(1) as u32;
    let size = e.mem.u32(stack_b + 4);
    e.mem.set_u32(stack_b + 4, size.wrapping_sub(1));
    let allocator = heap_allocator(e);
    reserve_at_least(e, allocator, stack_a, wanted, 12);
    e.mem.set_u32(stack_a + 4, wanted);
}
fn push_copy(e: &mut Engine, array: u32, source: u32) {
    let allocator = heap_allocator(e);
    reserve_one_more(e, allocator, array, 12);
    let element = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(12));
    if element != 0 {
        for slot in 0..3u32 {
            let word = e.mem.u32(source + 4 * slot);
            e.mem.set_u32(element + 4 * slot, word);
        }
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn push_words(e: &mut Engine, array: u32, words: [u32; 3]) {
    let allocator = heap_allocator(e);
    reserve_one_more(e, allocator, array, 12);
    let element = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(12));
    if element != 0 {
        for (slot, word) in words.into_iter().enumerate() {
            e.mem.set_u32(
                element + 4 * u32::try_from(slot).expect("index fits in a game word"),
                word,
            );
        }
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn top_record(e: &Engine, array: u32) -> u32 {
    e.mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(12))
        .wrapping_sub(12)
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
const QUICK_SORT: u32 = 0x00e1_0760;
const SIZE_MAP_NEW: u32 = 0x00d8_7790;
const SORT_COMPARE: u32 = 0x00e1_0740;
fn object_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x14)
}
// Typed from 00e0cec0
pub fn output_stats_for_frame(
    e: &mut Engine,
    count: u32,
    root: u32,
    array: u32,
    time: f32,
    step: f32,
    index: u32,
) {
    let first = child_at(e, root, 0);
    let last_at = (e.mem.i32(root + CHILDREN + 4).wrapping_sub(1)) as u32;
    let last = child_at(e, root, last_at);
    let time_loaded = x87_load32(time.to_bits());
    let limit = rounded(e.mem.f64(first + START_TIME) - time_loaded);
    let mut count = count as i32;
    let mut cursor = 0.0f64;
    if count != 0 {
        while cursor < limit {
            cursor = rounded(cursor + x87_m32(step.to_bits()));
            let allocator = heap_allocator(e);
            push_word(e, allocator, array, 0);
            count -= 1;
            if count == 0 {
                break;
            }
        }
    }
    let end = rounded(x87_load32(e.mem.u32(last + 4 * index)) + e.mem.f64(last + START_TIME));
    let time_loaded = x87_load32(time.to_bits());
    let limit_end = rounded(end - time_loaded);
    let first_start = e.mem.f64(first + START_TIME);
    e.mem.set_f64(root + START_TIME, first_start);
    let shifted = rounded(rounded(time_loaded + limit_end) - first_start);
    let stored = store_float(rounded(shifted + e.mem.f64(ONE_DOUBLE)));
    e.mem.set_u32(root + 4 * index, stored);
    if count == 0 {
        return;
    }
    let mut previous = 0u32;
    while limit_end > cursor {
        let query = rounded(cursor + x87_m32(time.to_bits()));
        let node = typed_call!(FAMILY,0x00e0_cc40, crate::havok::service_ops::hkmonitorstreamanalyzer::the_running_node_search_starts_at_the_candidate_and_goes_down(e, root, previous, query, index));
        previous = node;
        if node != 0 {
            let allocator = heap_allocator(e);
            push_word(e, allocator, array, node);
        }
        count -= 1;
        cursor = rounded(x87_load32(step.to_bits()) + cursor);
        if count == 0 {
            break;
        }
    }
}

// Typed from 00e0d280
pub fn the_scaled_merge_scales_the_destination_first(
    e: &mut Engine,
    a: Ptr,
    b: u32,
    dest_index: i32,
    source_index: u32,
    scale: f32,
) {
    typed_call!(FAMILY,0x00e0_c700, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_scaler_multiplies_one_value_of_every_node_and_clears_its_count(e, a, dest_index as u32, x87_quiet(scale)));
    typed_call!(FAMILY,0x00e0_d180, crate::havok::service_ops::hkmonitorstreamanalyzer::merging_children_creates_the_missing_ones_and_blends_one_value(e, a.addr(), b, dest_index, source_index, x87_quiet(scale)));
}

// Typed from 00e0d640
pub fn hk_monitor_stream_analyzer_show_combined_thread_summary_for_single_frame(
    e: &mut Engine,
    node: u32,
    threads: i32,
    spus: i32,
    stream: u32,
    config: u32,
) {
    let width = e.mem.u32(config + 8);
    let only_open = e.mem.u8(config + 0x10);
    let indent = typed_call!(FAMILY,0x00e0_c860, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_find_max_timer_name_indent(e, Ptr::new(node), 0, width, only_open));
    e.mem.set_u32(config, indent as u32);
    e.with_stack(0x18, |e, block| {
        let block = block.addr();
        let (text, array) = (block, block + 0xc);
        open_text(e, text, array);
        e.call(PRINTF, &args![text, 0x010e_a704u32]);
        if threads > 1 || spus > 0 {
            let width = |e: &Engine| e.mem.i32(config + 4);
            let mut index = 0i32;
            while index < threads {
                let column = width(e).wrapping_mul(index);
                column_gap(e, text, array, config, column);
                e.call(PRINTF, &args![text, 0x010e_a6f8u32, index as u32]);
                index += 1;
            }
            let mut index = 0i32;
            while index < spus {
                let column = index.wrapping_add(threads).wrapping_mul(width(e));
                column_gap(e, text, array, config, column);
                e.call(PRINTF, &args![text, 0x010e_a6f0u32, index as u32]);
                index += 1;
            }
            let mut next = threads.wrapping_add(spus);
            if threads > 1 {
                let column = width(e).wrapping_mul(next);
                column_gap(e, text, array, config, column);
                next = next.wrapping_add(1);
                e.call(PRINTF, &args![text, 0x010e_a6e4u32]);
            }
            if spus > 1 {
                let column = width(e).wrapping_mul(next);
                column_gap(e, text, array, config, column);
                e.call(PRINTF, &args![text, 0x010e_a6d8u32]);
            }
        }
        let data = e.mem.u32(array);
        typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(stream), Ptr::new(data)));
        e.call(PRINTF, &args![stream, 0x0109_5188u32]);
        typed_call!(FAMILY,0x00e0_d2c0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_show_combined_thread_summary_rec(e, stream, node, 0i32, threads, spus, config));
        close_text(e, text, array);
    });
}

// Typed from 00e0da00
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn get_node_sampled_at_tick(
    e: &mut Engine,
    selector: u32,
    frame: u32,
    sample: u32,
    frames: Ptr,
    count: u32,
    total: f32,
    start: f32,
) -> u32 {
    let step = store_float(rounded(
        x87_load32(total.to_bits()) / f64::from(count as i32),
    ));
    e.with_stack(0xc, |e, array| {
        let local = array.addr();
        e.mem.set_u32(local, 0);
        e.mem.set_u32(local + 4, 0);
        e.mem.set_u32(local + 8, NOT_OWNED);
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(local + 8) & CAPACITY_MASK;
        if (capacity as i32) < count as i32 {
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(local),
                    count as i32,
                    4u32 as i32
                )
            );
        }
        let roots = e.mem.u32(frames.addr());
        let root = e.mem.u32(roots.wrapping_add(frame.wrapping_mul(4)));
        let mut answer = 0u32;
        if e.mem.i32(root + CHILDREN + 4) > 0 {
            e.mem.set_u32(local + 4, 0);
            let index = if e.mem.u32(selector + 0xc) == 0 {
                e.mem.u32(selector + 4)
            } else {
                e.mem.u32(selector + 8)
            };
            typed_call!(
                FAMILY,
                0x00e0_cec0,
                crate::havok::link_ops::hkmonitorstreamanalyzer::output_stats_for_frame(
                    e,
                    count,
                    root,
                    local,
                    x87_quiet(start),
                    x87_quiet(f32::from_bits(step)),
                    index
                )
            );
            if (sample as i32) < e.mem.i32(local + 4) {
                let data = e.mem.u32(local);
                answer = e.mem.u32(data.wrapping_add(sample.wrapping_mul(4)));
            }
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(local + 8);
        e.mem.set_u32(local + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(local);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
        answer
    })
}

// Typed from 00e0daf0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn draw_statistics(
    e: &mut Engine,
    selector: u32,
    frame: u32,
    frames: u32,
    out: u32,
    rows: i32,
    names: u32,
    stride: u32,
    width: i32,
    total: f32,
    start: f32,
    colors: u32,
) {
    e.with_stack(0x20, |e, block| {
        let block = block.addr();
        let (map, array, found_in_map, found_in_colors) =
            (block, block + 0xc, block + 0x18, block + 0x1c);
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let allocator = heap_allocator(e);
        e.call(COLOR_MAP_RESERVE, &args![map, allocator, 0u32]);
        let step = store_float(rounded(x87_load32(total.to_bits()) / f64::from(width)));
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
        if (capacity as i32) < width {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    width,
                    4u32 as i32
                )
            );
        }
        let roots = e.mem.u32(frames);
        let tree = e.mem.u32(roots.wrapping_add(frame.wrapping_mul(4)));
        if e.mem.i32(tree + CHILDREN + 4) > 0 {
            e.mem.set_u32(array + 4, 0);
            let index = if e.mem.u32(selector + 0xc) == 0 {
                e.mem.u32(selector + 4)
            } else {
                e.mem.u32(selector + 8)
            };
            typed_call!(
                FAMILY,
                0x00e0_cec0,
                crate::havok::link_ops::hkmonitorstreamanalyzer::output_stats_for_frame(
                    e,
                    width as u32,
                    tree,
                    array,
                    x87_quiet(start),
                    x87_quiet(f32::from_bits(step)),
                    index
                )
            );
            let sampled = e.mem.i32(array + 4);
            let mut column = 0i32;
            while column < sampled && column < width {
                let entry = e.mem.u32(
                    e.mem
                        .u32(array)
                        .wrapping_add((column as u32).wrapping_mul(4)),
                );
                let mut color = 0xffff_ffffu32;
                let mut node = entry;
                while node != 0 {
                    let name = e.mem.u32(node + NODE_NAME);
                    if e.call(MAP_GET, &args![map, name, found_in_map]).u32() == 0 {
                        color = e.mem.u32(found_in_map);
                        break;
                    }
                    if e.call(MAP_GET, &args![colors, name, found_in_colors]).u32() == 0 {
                        color = e.mem.u32(found_in_colors);
                    } else {
                        let mut pair = 0u32;
                        let mut matched = false;
                        while (pair as i32) < e.mem.i32(names + 0xc) {
                            let table = e.mem.u32(names + 8);
                            let candidate =
                                e.mem.u32(table.wrapping_add(pair.wrapping_mul(8))) & 0xffff_fffe;
                            if typed_call!(
                                FAMILY,
                                0x00cb_0fe0,
                                crate::havok::sdk::hkstring::hk_string_str_casecmp(
                                    e, candidate, name
                                )
                            ) as u32
                                == 0
                            {
                                color = e.mem.u32(table.wrapping_add(pair.wrapping_mul(8)) + 4);
                                matched = true;
                                break;
                            }
                            pair += 1;
                        }
                        let allocator = heap_allocator(e);
                        if matched {
                            e.call(MAP_INSERT, &args![map, allocator, name, color]);
                            break;
                        }
                        e.call(MAP_INSERT, &args![colors, allocator, name, color]);
                    }
                    node = e.mem.u32(node + 0x48);
                }
                if rows > 0 {
                    let mut at = out.wrapping_add((column as u32).wrapping_mul(4));
                    for _ in 0..rows {
                        e.mem.set_u32(at, color);
                        at = at.wrapping_add(stride.wrapping_mul(4));
                    }
                }
                column += 1;
            }
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
        let allocator = heap_allocator(e);
        e.call(COLOR_MAP_CLEAR, &args![map, allocator]);
        e.call(COLOR_MAP_DELETE, &args![map]);
    });
}

// Typed from 00e0e0c0
pub fn hk_monitor_stream_analyzer_write_statistics_details_to_texture(
    e: &mut Engine,
    trees: Ptr,
    layout: u32,
    analyzer: Ptr,
    image_out: u32,
    height_out: u32,
    limit_out: u32,
) {
    let (trees, analyzer) = (trees.addr(), analyzer.addr());
    let threads = e.mem.i32(trees + 4);
    if threads < 1 {
        return;
    }
    e.with_stack(0x1c, |e, block| {
        let block = block.addr();
        let (limit, starts, map) = (block, block + 4, block + 0x10);
        e.mem
            .set_u32(limit, store_float(x87_load32(e.mem.u32(LIMIT_UNSET))));
        e.mem.set_u32(starts, 0);
        e.mem.set_u32(starts + 4, 0);
        e.mem.set_u32(starts + 8, NOT_OWNED);
        e.call(0x00e0_dd30, &args![trees, layout, analyzer, limit, starts]);
        let available = e
            .mem
            .i32(e.mem.u32(analyzer) + 4)
            .wrapping_sub(e.mem.i32(layout));
        let wanted = e.mem.i32(layout + 4);
        let count = if wanted <= available {
            wanted
        } else {
            available
        };
        let strip = e.mem.i32(layout + 0xc).wrapping_add(e.mem.i32(layout + 8));
        let end = e.mem.i32(layout).wrapping_add(count);
        let height = strip
            .wrapping_mul(threads)
            .wrapping_add(e.mem.i32(layout + 0x10))
            .wrapping_mul(count);
        let width = e.mem.i32(layout + 0x14);
        let margin = if count <= 1 { 0 } else { 0x20 };
        let inner = width.wrapping_sub(margin);
        let bytes = width.wrapping_add(1).wrapping_mul(height).wrapping_mul(4) as u32;
        let allocator = heap_allocator(e);
        let image = typed_call!(
            FAMILY,
            0x00c8_5690,
            crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(
                e, allocator, bytes
            )
        );
        e.mem.set_u32(image_out, image);
        e.mem.set_u32(height_out, height as u32);
        let image = e.mem.u32(image_out);
        e.call(MEM_SET, &args![image, 0u32, bytes]);
        if limit_out != 0 {
            e.mem
                .set_u32(limit_out, store_float(x87_load32(e.mem.u32(limit))));
        }
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let allocator = heap_allocator(e);
        e.call(COLOR_MAP_RESERVE, &args![map, allocator, 0u32]);
        let mut frame = e.mem.i32(layout);
        let mut row = height;
        if frame < end {
            loop {
                row = row.wrapping_sub(e.mem.i32(layout + 0x10));
                if count > 1 {
                    let width = e.mem.i32(layout + 0x14);
                    let image = e.mem.u32(image_out);
                    let at = image.wrapping_add(
                        (row.wrapping_sub(strip).wrapping_mul(width) as u32).wrapping_mul(4),
                    );
                    typed_call!(
                        FAMILY,
                        0x00e0_c210,
                        crate::havok::service_ops::hkmonitorstreamanalyzer::draw_number(
                            e,
                            at,
                            frame,
                            width as u32
                        )
                    );
                }
                let mut thread = 0i32;
                let mut offset = 0u32;
                while thread < threads {
                    let slot = frame.wrapping_sub(e.mem.i32(layout)) as u32;
                    let width = e.mem.i32(layout + 0x14);
                    row = row.wrapping_sub(strip);
                    let start = store_float(x87_load32(
                        e.mem
                            .u32(e.mem.u32(starts).wrapping_add(slot.wrapping_mul(4))),
                    ));
                    let names = e.mem.u32(layout + 0x24);
                    let rows = e.mem.i32(layout + 8);
                    let image = e.mem.u32(image_out);
                    let out = image.wrapping_add(
                        (width.wrapping_mul(row).wrapping_add(margin) as u32).wrapping_mul(4),
                    );
                    let total = store_float(x87_load32(e.mem.u32(limit)));
                    let tree = e.mem.u32(
                        e.mem
                            .u32(trees)
                            .wrapping_add((thread as u32).wrapping_mul(4)),
                    );
                    let records = e.mem.u32(e.mem.u32(analyzer).wrapping_add(offset));
                    typed_call!(
                        FAMILY,
                        0x00e0_daf0,
                        crate::havok::link_ops::hkmonitorstreamanalyzer::draw_statistics(
                            e,
                            records,
                            frame as u32,
                            tree + CHILDREN,
                            out,
                            rows,
                            names,
                            width as u32,
                            inner,
                            f32::from_bits(total),
                            f32::from_bits(start),
                            map
                        )
                    );
                    offset = offset.wrapping_add(0xc);
                    thread += 1;
                }
                frame = frame.wrapping_add(1);
                if frame >= end {
                    break;
                }
            }
        }
        let limit_value = x87_load32(e.mem.u32(limit));
        let spacing = store_float(rounded(f64::from(inner.wrapping_mul(1000)) / limit_value));
        let padding = ftol(e, x87_load32(e.mem.u32(layout + 0x1c)));
        let remainder = padding.wrapping_rem(1000);
        let scaled = rounded(f64::from(remainder) * e.mem.f64(THOUSANDTH));
        let spacing_value = x87_load32(spacing);
        let shift = ftol(e, rounded(scaled * spacing_value));
        if x87_load32(e.mem.u32(TICK_THRESHOLD)) < spacing_value {
            let mut tick = 0i32;
            let mut at = margin.wrapping_sub(shift);
            if at < e.mem.i32(layout + 0x14) {
                loop {
                    if at >= 0 {
                        let mut line = 0i32;
                        while line < height {
                            let width = e.mem.i32(layout + 0x14);
                            let image = e.mem.u32(image_out);
                            let pixel = u32::from_ne_bytes(
                                width.wrapping_mul(line).wrapping_add(at).to_ne_bytes(),
                            );
                            e.mem
                                .set_u32(image.wrapping_add(pixel.wrapping_mul(4)), 0xff00_00ff);
                            line += 1;
                        }
                    }
                    tick += 1;
                    let after = ftol(e, rounded(f64::from(tick) * spacing_value));
                    at = after.wrapping_sub(shift).wrapping_add(margin);
                    if at >= e.mem.i32(layout + 0x14) {
                        break;
                    }
                }
            }
        }
        let frame_ticks = ftol(
            e,
            rounded(f64::from(inner.wrapping_mul(0x411a)) / limit_value),
        );
        if frame_ticks > 0 {
            let mut at = margin.wrapping_sub(shift);
            if at < e.mem.i32(layout + 0x14) {
                loop {
                    if at >= 0 {
                        let mut line = 0i32;
                        while line < height {
                            let width = e.mem.i32(layout + 0x14);
                            let image = e.mem.u32(image_out);
                            let pixel = u32::from_ne_bytes(
                                width.wrapping_mul(line).wrapping_add(at).to_ne_bytes(),
                            );
                            let target = image.wrapping_add(pixel.wrapping_mul(4));
                            e.mem.set_u32(target, 0xff00_ff00);
                            e.mem.set_u32(target.wrapping_add(4), 0xff00_ff00);
                            line += 1;
                        }
                    }
                    at = at.wrapping_add(frame_ticks);
                    if at >= e.mem.i32(layout + 0x14) {
                        break;
                    }
                }
            }
        }
        if e.mem.u8(layout + 0x20) != 0 {
            // The exe walks the map's table here (skipping the unused entries) and does nothing
            // with what it finds.
            let table = e.mem.u32(map);
            let last = e.mem.i32(map + 8);
            let used = |e: &Engine, at: i32| {
                e.mem
                    .u32(table.wrapping_add((u32::from_ne_bytes(at.to_ne_bytes())).wrapping_mul(8)))
            };
            let mut at = 0i32;
            if last >= 0 {
                loop {
                    if used(e, at) != 0xffff_ffff {
                        break;
                    }
                    at += 1;
                    if at > last {
                        break;
                    }
                }
            }
            while at <= last {
                at += 1;
                if at > last {
                    break;
                }
                loop {
                    if used(e, at) != 0xffff_ffff {
                        break;
                    }
                    at += 1;
                    if at > last {
                        break;
                    }
                }
            }
        }
        let allocator = heap_allocator(e);
        e.call(COLOR_MAP_CLEAR, &args![map, allocator]);
        e.call(COLOR_MAP_DELETE, &args![map]);
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(starts + 8);
        e.mem.set_u32(starts + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(starts);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
    });
}

// Typed from 00e0e470
pub fn hk_monitor_stream_analyzer_write_statistics_details_to_tga(
    e: &mut Engine,
    trees: Ptr,
    layout: u32,
    analyzer: Ptr,
    stream: u32,
    limit_out: u32,
) {
    e.with_stack(8, |e, locals| {
        let (image_slot, height_slot) = (locals.addr(), locals.addr() + 4);
        e.mem.set_u32(image_slot, 0);
        e.mem.set_u32(height_slot, 0);
        typed_call!(FAMILY,0x00e0_e0c0, crate::havok::link_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_write_statistics_details_to_texture(e, trees, layout, analyzer, image_slot, height_slot, limit_out));
        let image = e.mem.u32(image_slot);
        if image != 0 {
            let (width, height) = (e.mem.u32(layout + 0x14), e.mem.u32(height_slot));
            typed_call!(FAMILY,0x00e0_c150, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::save_to_tga(e, image, stream, width, height));
            let allocator = heap_allocator(e);
            typed_call!(FAMILY,0x00c8_56c0, crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(e, allocator, image));
        }
    });
}

// Typed from 00e0e630
pub fn hk_monitor_stream_analyzer_make_statistics_tree_for_single_frame(
    e: &mut Engine,
    begin: u32,
    end: u32,
    record: u32,
    first_word: u32,
    flag: u32,
) -> u32 {
    let search = u8::from(flag.to_le_bytes()[0] != 0);
    e.with_stack(0x1c8, |e, frame| {
        let frame = frame.addr();
        let (stack_a, buffer_a, stack_b, buffer_b) =
            (frame + 0x24, frame + 0x30, frame + 0xf0, frame + 0xfc);
        let allocator = heap_allocator(e);
        let block = e.vcall(allocator, 4, &args![NODE_SIZE]).u32();
        let root = if block == 0 {
            0
        } else {
            typed_call!(FAMILY,0x00e0_d000, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_node_constructor_clears_the_node_and_joins_its_parent(e, Ptr::new(block), Ptr::new(0), first_word, 1))
                .cast::<()>()
                .addr()
        };
        let mut node = root;
        e.mem.set_u32(stack_b, buffer_b);
        e.mem.set_u32(stack_b + 4, 0);
        e.mem.set_u32(stack_b + 8, 0x8000_0010);
        e.mem.set_u32(stack_a, buffer_a);
        e.mem.set_u32(stack_a + 4, 0);
        e.mem.set_u32(stack_a + 8, 0x8000_0010);
        let mut at = begin;
        'commands: while at < end {
            let word = e.mem.u32(at);
            if word < 10 {
                at = at.wrapping_add(4);
                continue;
            }
            let tag = e.mem.u8(word);
            match tag {
                b'T' => {
                    node = e.call(0x00e0_d100, &args![node, word + 2, 0, search]).u32();
                    push_copy(e, stack_b, at);
                    push_copy(e, stack_a, at);
                    at = at.wrapping_add(0xc);
                }
                b'E' => {
                    if e.mem.u32(stack_b + 4) == 0 {
                        break 'commands;
                    }
                    let name = word + 2;
                    let top = top_record(e, stack_b);
                    if e.mem.u8(name) != 0 {
                        let top_name = e.mem.u32(top) + 2;
                        if typed_call!(FAMILY,0x00cb_0fa0, crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(e, Ptr::new(top_name), Ptr::new(name))) as u32 != 0 {
                            break 'commands;
                        }
                    }
                    typed_call!(FAMILY,0x00e0_c5e0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_node_set_timers(e, Ptr::new(node), Ptr::new(record), Ptr::new(top), Ptr::new(at)));
                    node = e.mem.u32(node + 0x48);
                    pop_timer(e, stack_a, stack_b);
                    at = at.wrapping_add(0xc);
                }
                b'L' => {
                    push_copy(e, stack_b, at);
                    push_copy(e, stack_a, at);
                    let first = e.call(0x00e0_d100, &args![node, word + 2, 0, search]).u32();
                    let (word1, word2, word3) =
                        (e.mem.u32(at + 4), e.mem.u32(at + 8), e.mem.u32(at + 0xc));
                    e.mem.set_u32(frame + 0x1bc, word);
                    push_words(e, stack_b, [word3, word1, word2]);
                    push_words(e, stack_a, [word3, word1, word2]);
                    node = e.call(0x00e0_d100, &args![first, word3 + 2, 0, search]).u32();
                    at = at.wrapping_add(0x10);
                }
                b'O' => {
                    push_copy(e, stack_b, at);
                    let name = e.mem.u32(at + 0xc);
                    node = e.call(0x00e0_d100, &args![node, name, 0, search]).u32();
                    push_copy(e, stack_a, at);
                    at = at.wrapping_add(0x10);
                }
                b'M' => {
                    let value = e.call(0x00e0_d100, &args![node, word + 2, 2, search]).u32();
                    let sum = rounded(x87_load32(e.mem.u32(at + 4)) +  x87_m32(e.mem.u32(value)));
                    let count = e.mem.u16(value + COUNTS);
                    e.mem.set_u16(value + COUNTS, count.wrapping_add(1));
                    e.mem.set_u32(value, store_float(sum));
                    at = at.wrapping_add(8);
                }
                b'S' => {
                    if e.mem.u32(stack_b + 4) == 0 {
                        break 'commands;
                    }
                    let top = top_record(e, stack_b);
                    typed_call!(FAMILY,0x00e0_c5e0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_node_set_timers(e, Ptr::new(node), Ptr::new(record), Ptr::new(top), Ptr::new(at)));
                    node = e.mem.u32(node + 0x48);
                    node = e.call(0x00e0_d100, &args![node, word + 2, 0, search]).u32();
                    for slot in 0..3u32 {
                        let copied = e.mem.u32(at + 4 * slot);
                        e.mem.set_u32(top + 4 * slot, copied);
                    }
                    at = at.wrapping_add(0xc);
                }
                b'l' => {
                    if e.mem.i32(stack_b + 4) <= 1 {
                        break 'commands;
                    }
                    let top = top_record(e, stack_b);
                    if e.mem.u8(e.mem.u32(top)) != b'S' {
                        break 'commands;
                    }
                    typed_call!(FAMILY,0x00e0_c5e0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_node_set_timers(e, Ptr::new(node), Ptr::new(record), Ptr::new(top), Ptr::new(at)));
                    node = e.mem.u32(node + 0x48);
                    pop_timer(e, stack_a, stack_b);
                    let top = top_record(e, stack_b);
                    typed_call!(FAMILY,0x00e0_c5e0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_node_set_timers(e, Ptr::new(node), Ptr::new(record), Ptr::new(top), Ptr::new(at)));
                    node = e.mem.u32(node + 0x48);
                    pop_timer(e, stack_a, stack_b);
                    at = at.wrapping_add(0xc);
                }
                b'P' => {
                    node = e.call(0x00e0_d100, &args![node, word + 2, 1, search]).u32();
                    at = at.wrapping_add(4);
                }
                b'p' => {
                    node = e.mem.u32(node + 0x48);
                    if node == 0 {
                        break 'commands;
                    }
                    at = at.wrapping_add(4);
                }
                b'N' => at = at.wrapping_add(4),
                b'm' => at = at.wrapping_add(0xc),
                // `F`: the exe's jump goes straight back to the loop test without moving on.
                b'F' => {}
                _ => break 'commands,
            }
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(stack_a + 8);
        e.mem.set_u32(stack_a + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(stack_a);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(12)],
            );
        }
        e.mem.set_u32(stack_a, 0);
        e.mem.set_u32(stack_a + 8, NOT_OWNED);
        let allocator = heap_allocator(e);
        e.mem.set_u32(stack_b + 4, 0);
        let capacity = e.mem.u32(stack_b + 8);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(stack_b);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(12)],
            );
        }
        root
    })
}

// Typed from 00e0ee00
pub fn hk_monitor_stream_analyzer_make_statistics_tree_for_multiple_frames(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    flag: u32,
) -> u32 {
    let this = this.addr();
    let allocator = heap_allocator(e);
    let block = e.vcall(allocator, 4, &args![NODE_SIZE]).u32();
    let root = if block == 0 {
        0
    } else {
        typed_call!(FAMILY,0x00e0_d000, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_node_constructor_clears_the_node_and_joins_its_parent(e, Ptr::new(block), Ptr::new(0), 0x0106_3cbc, 1))
            .cast::<()>()
            .addr()
    };
    let frames = e.mem.u32(this).wrapping_add(frame.wrapping_mul(12));
    let records = e.mem.u32(frames + 4);
    let allocator = heap_allocator(e);
    reserve_at_least(e, allocator, root + CHILDREN, records, 4);
    e.mem.set_u32(root + CHILDREN + 4, records);
    let mut index = 0u32;
    let mut offset = 0u32;
    let frames = e.mem.u32(this).wrapping_add(frame.wrapping_mul(12));
    if (e.mem.i32(frames + 4)) > 0 {
        loop {
            let frames = e.mem.u32(this).wrapping_add(frame.wrapping_mul(12));
            let record = e.mem.u32(frames).wrapping_add(offset);
            let buffer = e.mem.u32(this + 0xc);
            let begin = e.mem.u32(record + 0x1c).wrapping_add(buffer);
            let end = e.mem.u32(record + 0x20).wrapping_add(buffer);
            let slot = e
                .mem
                .u32(root + CHILDREN)
                .wrapping_add(index.wrapping_mul(4));
            let first_word = e.mem.u32(record);
            let tree = typed_call!(FAMILY,0x00e0_e630, crate::havok::link_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_make_statistics_tree_for_single_frame(e, begin, end, record, first_word, flag));
            offset = offset.wrapping_add(0x24);
            e.mem.set_u32(slot, tree);
            index += 1;
            let frames_now = e.mem.u32(this).wrapping_add(frame.wrapping_mul(12));
            if (index as i32) >= e.mem.i32(frames_now + 4) {
                break;
            }
        }
    }
    root
}

// Typed from 00e0f5e0
pub fn the_tga_dump_builds_the_trees_writes_the_image_and_destroys_the_trees(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    b: u32,
) {
    let analyzer = this.addr();
    let frames = e.mem.u32(analyzer + 4);
    e.with_stack(0x24, |e, local| {
        let array = local.addr();
        e.mem.set_u32(array, array + 0xc);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0006);
        let allocator = heap_allocator(e);
        reserve_at_least(e, allocator, array, frames, 4);
        e.mem.set_u32(array + 4, frames);
        for index in 0..frames as i32 {
            let data = typed_call!(FAMILY,0x00e0_ee00, crate::havok::link_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_make_statistics_tree_for_multiple_frames(e, this, index as u32, 0));
            let slots = e.mem.u32(array);
            e.mem
                .set_u32(slots.wrapping_add((index as u32).wrapping_mul(4)), data);
        }
        typed_call!(FAMILY,0x00e0_e470, crate::havok::link_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_write_statistics_details_to_tga(e, Ptr::new(array), a, this, b, 0));
        for index in 0..frames as i32 {
            let slots = e.mem.u32(array);
            let tree = e
                .mem
                .u32(slots.wrapping_add((index as u32).wrapping_mul(4)));
            if tree != 0 {
                typed_call!(FAMILY,0x00e0_d0a0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_node_destructor(e, Ptr::new(tree)));
                let allocator = heap_allocator(e);
                e.vcall(allocator, 8, &args![tree, NODE_SIZE]);
            }
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
    });
}

// Typed from 00e0fc50
pub fn print_statistics_by_type(e: &mut Engine, stream: u32, node: Ptr, threshold: f32) {
    e.with_stack(0x28, |e, frame| {
        let frame = frame.addr();
        let (flag, top_slot, scratch, map, array) =
            (frame + 3, frame + 4, frame + 8, frame + 0xc, frame + 0x1c);
        e.mem.set_u8(scratch, 0);
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
        let leftover = e.mem.u32(scratch);
        e.call(SIZE_MAP_NEW, &args![map, leftover]);
        typed_call!(FAMILY,0x00e0_f880, crate::havok::service_ops::hkmonitorstreamanalyzer::hk_build_size_per_name(e, node, map));
        let entries = e.mem.u32(map + 4);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0xc);
        reserve_at_least(e, allocator, array, entries, 4);
        let mut iterator = typed_call!(FAMILY,0x00d8_7410, crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_iterator(e, Ptr::new(map))) as u32;
        typed_call!(FAMILY,0x00d8_74b0, crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(e, Ptr::new(map), Ptr::new(flag), iterator as i32));
        while e.mem.u8(flag) != 0 {
            let value = typed_call!(FAMILY,0x00d8_7440, crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_value(e, Ptr::new(map), iterator as i32));
            let (data, size) = (e.mem.u32(array), e.mem.u32(array + 4));
            e.mem
                .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
            e.mem.set_u32(array + 4, size.wrapping_add(1));
            iterator = typed_call!(FAMILY,0x00d8_7480, crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_next(e, Ptr::new(map), iterator as i32)) as u32;
            typed_call!(FAMILY,0x00d8_74b0, crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(e, Ptr::new(map), Ptr::new(flag), iterator as i32));
        }
        let size = e.mem.i32(array + 4);
        if size > 1 {
            let data = e.mem.u32(array);
            e.call(
                QUICK_SORT,
                &args![data, 0u32, (size - 1) as u32, SORT_COMPARE],
            );
        }
        typed_call!(FAMILY,0x00d8_77d0, crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(map)));
        let (data, size) = (e.mem.u32(array), e.mem.u32(array + 4));
        let last = e
            .mem
            .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
        let top = x87_quiet_bits(e.mem.u32(last + 4));
        e.mem.set_u32(top_slot, top);
        for format in [0x0109_5188u32, 0x010e_aab0, 0x010e_aa88, 0x010e_aab0] {
            e.call(PRINTF, &args![stream, format]);
        }
        let mut index = e.mem.i32(array + 4).wrapping_sub(1);
        e.mem.set_u32(scratch, index as u32);
        if index >= 0 {
            let limit = rounded(x87_load32(e.mem.u32(top_slot)) *
                x87_m32(threshold.to_bits()));
            e.mem.set_f64(map, limit);
            loop {
                let data = e.mem.u32(array);
                let entry = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                if x87_load32(e.mem.u32(entry + 4)) > e.mem.f64(map) {
                    e.call(PRINTF, &args![stream, 0x0101_2648u32]);
                    e.call(PRINTF, &args![stream, 0x010e_aa60u32]);
                    for (list, count) in [(0x58u32, 0x5cu32), (0x64, 0x68)] {
                        if list == 0x64 {
                            let total = x87_quiet(f32::from_bits(e.mem.u32(top_slot)));
                            typed_call!(FAMILY,0x00e0_bfe0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::print_single_node_values(e, stream, total, Ptr::new(entry)));
                        }
                        let mut position = 0u32;
                        let mut offset = 0u32;
                        if e.mem.i32(entry + count) > 0 {
                            loop {
                                e.call(PRINTF, &args![stream, 0x010e_aa5cu32]);
                                let nodes = e.mem.u32(entry + list).wrapping_add(offset);
                                typed_call!(FAMILY,0x00e0_bfe0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::print_single_node_values(e, stream, 0.0f32, Ptr::new(nodes)));
                                position += 1;
                                offset = offset.wrapping_add(NODE_SIZE);
                                if (position as i32) >= e.mem.i32(entry + count) {
                                    break;
                                }
                            }
                        }
                    }
                }
                typed_call!(FAMILY,0x00e1_0930, crate::havok::service_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_print_by_type_info_destructor(e, Ptr::new(entry)));
                let allocator = object_allocator(e);
                e.vcall(allocator, 8, &args![entry, 0x70u32]);
                index = index.wrapping_sub(1);
                e.mem.set_u32(scratch, index as u32);
                if index < 0 {
                    break;
                }
            }
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0xc);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
    });
}

// Typed from 00e10630
pub fn hk_monitor_stream_analyzer_write_statistics(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    let analyzer = this.addr();
    e.with_stack(0xc, |e, local| {
        let array = local.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(analyzer + 4) {
            let tree = typed_call!(FAMILY,0x00e0_ee00, crate::havok::link_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_make_statistics_tree_for_multiple_frames(e, this, index, 0));
            let allocator = heap_allocator(e);
            push_word(e, allocator, array, tree);
            index += 1;
        }
        let (threads, spus, name) = (
            e.mem.u32(analyzer + 0x18),
            e.mem.u32(analyzer + 0x1c),
            e.mem.u32(analyzer + 0x20),
        );
        e.call(0x00e0_fec0, &args![a,
            array,
            threads as i32,
            spus as i32,
            b,
            name,
            1,]);
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(array + 4) {
            let slots = e.mem.u32(array);
            let tree = e.mem.u32(slots.wrapping_add(index.wrapping_mul(4)));
            if tree != 0 {
                typed_call!(FAMILY,0x00e0_d0a0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_node_destructor(e, Ptr::new(tree)));
                let allocator = heap_allocator(e);
                e.vcall(allocator, 8, &args![tree, NODE_SIZE]);
            }
            index += 1;
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
    });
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
