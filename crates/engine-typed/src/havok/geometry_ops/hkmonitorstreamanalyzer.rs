use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BAR_SCALE: u32 = 0x0102_fc70;
const BY_TYPE_THRESHOLD: u32 = 0x0101_3ea4;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CHILDREN: u32 = 0x30;
const COMBINED_NAME: u32 = 0x0101_1584;
const CRT_MEMSET: u32 = 0x00ec_61c0;
const DEFAULT_TOTAL: u32 = 0x0101_3974;
const HAVOK_VERSION: u32 = 0x010c_f830;
const NODE_NAME: u32 = 0x4c;
const NODE_SIZE: u32 = 0x58;
const NOT_OWNED: u32 = 0x8000_0000;
const PRINTF: u32 = 0x00cc_0410;
const ROOT_NAME: u32 = 0x010e_ac88;
const UNKNOWN_NAME: u32 = 0x0106_f148;
fn ftol(e: &mut Engine, value: f64) -> i32 {
    e.call(FTOL, &args![value]).i32()
}
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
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
const FTOL: u32 = 0x00ec_62c0;
// Typed from 00e0fec0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_monitor_stream_analyzer_write_statistics_details(
    e: &mut Engine,
    stream: u32,
    trees: Ptr,
    threads: i32,
    spus: i32,
    flags: u32,
    name: u32,
    combine: u8,
) {
    let trees = trees.addr();
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        let (scalar, local, saved, total_slot, scratch) =
            (frame, frame + 4, frame + 0x10, frame + 0x14, frame + 0x18);
        let (ratio_slot, root_slot, name_slot, node) =
            (frame + 0x1c, frame + 0x20, frame + 0x24, frame + 0x28);
        e.call(PRINTF, &args![stream, 0x010e_ac8cu32, HAVOK_VERSION]);
        e.mem.set_u32(total_slot, 0);
        let first_tree = e.mem.u32(e.mem.u32(trees));
        let root_children = first_tree + CHILDREN;
        e.mem.set_u32(root_slot, root_children);
        typed_call!(FAMILY,0x00e0_d000, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_node_constructor_clears_the_node_and_joins_its_parent(e, Ptr::new(node), Ptr::new(0), ROOT_NAME, 1))
            ;
        let frames = e.mem.u32(root_children + 4);
        e.mem.set_u32(scratch, frames);
        let inverse = store_float(rounded(1.0 /  f64::from(frames as i32)));
        e.mem.set_u32(scalar, inverse);
        if (frames as i32) > 0 {
            let mut index = 0u32;
            loop {
                let data = e.mem.u32(root_children);
                let frame_node = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
                typed_call!(FAMILY,0x00e0_d880, crate::havok::service_ops::hkmonitorstreamanalyzer::adding_trees_sums_the_values_and_makes_missing_children(e, node, frame_node));
                index += 1;
                if (index as i32) >= e.mem.i32(root_children + 4) {
                    break;
                }
            }
        }
        let mut positive = false;
        let mut child = typed_call!(FAMILY,0x00e0_cb80, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_named_child_lookup_can_fall_back_to_the_first_child(e, node, name, 1));
        if child != 0 {
            loop {
                let product = rounded(x87_load32(e.mem.u32(child)) *  x87_m32(e.mem.u32(scalar)));
                let sum = rounded(product +  x87_m32(e.mem.u32(total_slot)));
                e.mem.set_u32(total_slot, store_float(sum));
                child = typed_call!(FAMILY,0x00e0_cbe0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_next_named_child_lookup_starts_after_the_given_child(e, node, child, name));
                if child == 0 {
                    break;
                }
            }
            // e0ff88..e0ff91: `TEST AH,1; JNZ` keeps the total, also a NaN one.
            positive = !(0.0).partial_cmp(&(x87_m32(e.mem.u32(total_slot)))).is_some_and(|order| order.is_ge());
        }
        if !positive {
            let total = store_float(x87_load32(e.mem.u32(DEFAULT_TOTAL)));
            e.mem.set_u32(total_slot, total);
        }
        if flags & 1 != 0 {
            for format in [
                0x0109_5188u32,
                0x010e_ac64,
                0x010e_ac40,
                0x010e_ac64,
                0x010e_ac24,
            ] {
                e.call(PRINTF, &args![stream, format]);
            }
            let scale = x87_quiet(f32::from_bits(e.mem.u32(scalar)));
            typed_call!(FAMILY,0x00e0_c8e0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_write_rec(e, stream, Ptr::new(node), 0, scale));
        }
        typed_call!(FAMILY,0x00e0_d0a0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_node_destructor(e, Ptr::new(node)));
        if flags & 2 != 0 {
            for format in [
                0x0109_5188u32,
                0x010e_ac64,
                0x010e_ac00,
                0x010e_ac64,
                0x010e_abe0,
            ] {
                e.call(PRINTF, &args![stream, format]);
            }
            typed_call!(FAMILY,0x00cb_1280, crate::havok::callback_ops::hkstring::hk_string_mem_set(e, Ptr::new(node), 0x20u32 as i32, 0x28u32));
            e.mem.set_u8(node + 0x28, 0);
            e.mem.set_u32(scratch, 0);
            if e.mem.i32(root_children + 4) > 0 {
                let mut index = 0u32;
                loop {
                    let data = e.mem.u32(root_children);
                    let frame_node = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
                    if e.mem.u32(frame_node + CHILDREN + 4) != 0 {
                        e.mem.set_u32(scalar, 0);
                        e.mem.set_u32(name_slot, UNKNOWN_NAME);
                        let mut child = typed_call!(FAMILY,0x00e0_cb80, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_named_child_lookup_can_fall_back_to_the_first_child(e, frame_node, name, 1));
                        while child != 0 {
                            let sum =
                                rounded(x87_load32(e.mem.u32(child)) +  x87_m32(e.mem.u32(scalar)));
                            let child_name = e.mem.u32(child + NODE_NAME);
                            e.mem.set_u32(name_slot, child_name);
                            e.mem.set_u32(scalar, store_float(sum));
                            child = typed_call!(FAMILY,0x00e0_cbe0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_next_named_child_lookup_starts_after_the_given_child(e, frame_node, child, name));
                        }
                        let ratio = rounded(rounded(x87_load32(e.mem.u32(scalar)) *  e.mem.f64(BAR_SCALE)) /
                            x87_m32(e.mem.u32(total_slot)));
                        e.mem.set_u32(ratio_slot, store_float(ratio));
                        let bar = ftol(e, x87_load32(e.mem.u32(ratio_slot)));
                        let bar = if bar < 0 {
                            0
                        } else if bar >= 0x28 {
                            0x27
                        } else {
                            bar
                        };
                        let mut position = node;
                        let mut written = 0i32;
                        if bar > 4 {
                            let mut stop = 4i32;
                            loop {
                                e.mem.set_u8(position, 9);
                                stop += 4;
                                position += 1;
                                written += 4;
                                if stop >= bar {
                                    break;
                                }
                            }
                        }
                        let mut column = written;
                        if written < bar {
                            let spaces = bar - written;
                            e.call(CRT_MEMSET, &args![position, 0x20u32, u32::from_le_bytes(spaces.to_le_bytes())]);
                            position = position.wrapping_add(u32::from_le_bytes(spaces.to_le_bytes()));
                            column = spaces + written;
                        }
                        e.mem.set_u8(position, 0x23);
                        column += 1;
                        written += 4;
                        position += 1;
                        if column < written {
                            let spaces = written - column;
                            e.call(CRT_MEMSET, &args![position, 0x20u32, u32::from_le_bytes(spaces.to_le_bytes())]);
                            position = position.wrapping_add(u32::from_le_bytes(spaces.to_le_bytes()));
                        }
                        if written < 0x28 {
                            let tabs = ((0x27 - written) as u32 >> 2) + 1;
                            e.call(CRT_MEMSET, &args![position, 9u32, tabs]);
                            position = position.wrapping_add(tabs);
                        }
                        e.mem.set_u8(position, 0);
                        e.call(PRINTF, &args![stream, node]);
                        let shown = x87_load32(e.mem.u32(scalar));
                        let last_name = e.mem.u32(name_slot);
                        e.call(
                            PRINTF,
                            &args![stream, 0x010e_abd0u32, index, last_name, shown],
                        );
                    }
                    index += 1;
                    e.mem.set_u32(scratch, index);
                    if (index as i32) >= e.mem.i32(root_children + 4) {
                        break;
                    }
                }
            }
        }
        if flags & 4 != 0 {
            let thread_count = e.mem.i32(trees + 4);
            if thread_count != 1 && combine != 0 {
                let tree_zero = e.mem.u32(e.mem.u32(trees));
                if e.mem.i32(tree_zero + CHILDREN + 4) > 0 {
                    e.mem.set_u32(ratio_slot, flags & 8);
                    let mut frame_index = 0u32;
                    e.mem.set_u32(scalar, 0);
                    loop {
                        e.call(PRINTF, &args![stream, 0x0101_2648u32]);
                        e.call(PRINTF, &args![stream, 0x010e_aba4u32]);
                        e.call(PRINTF, &args![stream, 0x010e_ab84u32, frame_index]);
                        e.call(PRINTF, &args![stream, 0x010e_aba4u32]);
                        let count = e.mem.u32(trees + 4);
                        e.mem.set_u32(local, 0);
                        e.mem.set_u32(local + 4, 0);
                        e.mem.set_u32(local + 8, NOT_OWNED);
                        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                        let bump = e.mem.u32(router);
                        e.mem.set_u32(
                            router,
                            (count.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80)
                                .wrapping_add(bump),
                        );
                        e.mem.set_u32(local + 8, count | NOT_OWNED);
                        let wanted = e.mem.u32(trees + 4);
                        e.mem.set_u32(local, bump);
                        e.mem.set_u32(saved, bump);
                        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                        let allocator = e.mem.u32(router + 0x10);
                        reserve_at_least(e, allocator, local, wanted, 4);
                        e.mem.set_u32(local + 4, wanted);
                        let mut thread = 0u32;
                        if e.mem.i32(trees + 4) > 0 {
                            loop {
                                let allocator = heap_allocator(e);
                                let block = e.vcall(allocator, 4, &args![NODE_SIZE]).u32();
                                let created = if block == 0 {
                                    0
                                } else {
                                    typed_call!(FAMILY,0x00e0_d000, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_node_constructor_clears_the_node_and_joins_its_parent(e, Ptr::new(block), Ptr::new(0), COMBINED_NAME, 1))

                                        .addr()
                                };
                                let slots = e.mem.u32(local);
                                e.mem
                                    .set_u32(slots.wrapping_add(thread.wrapping_mul(4)), created);
                                let tree = e
                                    .mem
                                    .u32(e.mem.u32(trees).wrapping_add(thread.wrapping_mul(4)));
                                if e.mem.i32(tree + CHILDREN + 4) > frame_index as i32 {
                                    let source = e.mem.u32(
                                        e.mem
                                            .u32(tree + CHILDREN)
                                            .wrapping_add(frame_index.wrapping_mul(4)),
                                    );
                                    let slots = e.mem.u32(local);
                                    let dest =
                                        e.mem.u32(slots.wrapping_add(thread.wrapping_mul(4)));
                                    typed_call!(FAMILY,0x00e0_d880, crate::havok::service_ops::hkmonitorstreamanalyzer::adding_trees_sums_the_values_and_makes_missing_children(e, dest, source));
                                }
                                thread += 1;
                                if (thread as i32) >= e.mem.i32(trees + 4) {
                                    break;
                                }
                            }
                        }
                        let config = node;
                        e.mem.set_u32(config + 8, 4);
                        e.mem.set_u32(config + 0xc, 2);
                        e.mem.set_u32(config + 4, 0x10);
                        e.mem.set_u8(config + 0x10, 0);
                        e.mem.set_u8(config + 0x1a, 0);
                        let mut other = 1u32;
                        if e.mem.i32(local + 4) > 1 {
                            loop {
                                let slots = e.mem.u32(local);
                                let first = e.mem.u32(slots);
                                let next = e.mem.u32(slots.wrapping_add(other.wrapping_mul(4)));
                                typed_call!(FAMILY,0x00e0_d280, crate::havok::link_ops::hkmonitorstreamanalyzer::the_scaled_merge_scales_the_destination_first(e, Ptr::new(first), next, other as i32, 0, 0.0f32));
                                other += 1;
                                if (other as i32) >= e.mem.i32(local + 4) {
                                    break;
                                }
                            }
                        }
                        let first = e.mem.u32(e.mem.u32(local));
                        typed_call!(FAMILY,0x00e0_d640, crate::havok::link_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_show_combined_thread_summary_for_single_frame(e, first, threads, spus, stream, config));
                        if e.mem.u32(ratio_slot) != 0 {
                            let first = e.mem.u32(e.mem.u32(local));
                            let threshold = x87_quiet(f32::from_bits(e.mem.u32(BY_TYPE_THRESHOLD)));
                            typed_call!(FAMILY,0x00e0_fc50, crate::havok::link_ops::hkmonitorstreamanalyzer::print_statistics_by_type(e, stream, Ptr::new(first), threshold));
                        }
                        let mut index = 0u32;
                        if e.mem.i32(trees + 4) > 0 {
                            loop {
                                let slots = e.mem.u32(local);
                                let combined = e.mem.u32(slots.wrapping_add(index.wrapping_mul(4)));
                                if combined != 0 {
                                    typed_call!(FAMILY,0x00e0_d0a0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_node_destructor(e, Ptr::new(combined)));
                                    let allocator = heap_allocator(e);
                                    e.vcall(allocator, 8, &args![combined, NODE_SIZE]);
                                }
                                index += 1;
                                if (index as i32) >= e.mem.i32(trees + 4) {
                                    break;
                                }
                            }
                        }
                        let bump = e.mem.u32(saved);
                        if bump == e.mem.u32(local) {
                            e.mem.set_u32(local + 4, 0);
                        }
                        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                        e.mem.set_u32(router, bump);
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
                        frame_index += 1;
                        let tree_zero = e.mem.u32(e.mem.u32(trees));
                        e.mem.set_u32(local, 0);
                        e.mem.set_u32(local + 8, NOT_OWNED);
                        e.mem.set_u32(scalar, frame_index);
                        if (frame_index as i32) >= e.mem.i32(tree_zero + CHILDREN + 4) {
                            break;
                        }
                    }
                }
            } else {
                let tree_zero = e.mem.u32(e.mem.u32(trees));
                if e.mem.i32(tree_zero + CHILDREN + 4) > 0 {
                    let mut frame_index = 0u32;
                    loop {
                        let mut thread = 0u32;
                        if e.mem.i32(trees + 4) > 0 {
                            loop {
                                let tree = e
                                    .mem
                                    .u32(e.mem.u32(trees).wrapping_add(thread.wrapping_mul(4)));
                                if (frame_index as i32) < e.mem.i32(tree + CHILDREN + 4) {
                                    typed_call!(FAMILY,0x00e0_d000, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_node_constructor_clears_the_node_and_joins_its_parent(e, Ptr::new(node), Ptr::new(0), ROOT_NAME, 1))
                                        ;
                                    let source = e.mem.u32(
                                        e.mem
                                            .u32(tree + CHILDREN)
                                            .wrapping_add(frame_index.wrapping_mul(4)),
                                    );
                                    typed_call!(FAMILY,0x00e0_d880, crate::havok::service_ops::hkmonitorstreamanalyzer::adding_trees_sums_the_values_and_makes_missing_children(e, node, source));
                                    e.call(PRINTF, &args![stream, 0x0101_2648u32]);
                                    e.call(PRINTF, &args![stream, 0x010e_aba4u32]);
                                    e.call(
                                        PRINTF,
                                        &args![stream, 0x010e_ab58u32, frame_index, thread],
                                    );
                                    e.call(PRINTF, &args![stream, 0x010e_aba4u32]);
                                    let frame_name = e.mem.u32(
                                        e.mem.u32(
                                            e.mem
                                                .u32(tree + CHILDREN)
                                                .wrapping_add(frame_index.wrapping_mul(4)),
                                        ) + NODE_NAME,
                                    );
                                    e.call(PRINTF, &args![stream, 0x010c_e5ccu32, frame_name]);
                                    typed_call!(FAMILY,0x00e0_c8e0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_write_rec(e, stream, Ptr::new(node), 0, 1.0f32));
                                    if flags & 8 != 0 {
                                        let threshold =
                                            x87_quiet(f32::from_bits(e.mem.u32(BY_TYPE_THRESHOLD)));
                                        typed_call!(FAMILY,0x00e0_fc50, crate::havok::link_ops::hkmonitorstreamanalyzer::print_statistics_by_type(e, stream, Ptr::new(node), threshold));
                                    }
                                    typed_call!(FAMILY,0x00e0_d0a0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_node_destructor(e, Ptr::new(node)));
                                }
                                thread += 1;
                                if (thread as i32) >= e.mem.i32(trees + 4) {
                                    break;
                                }
                            }
                        }
                        frame_index += 1;
                        let tree_zero = e.mem.u32(e.mem.u32(trees));
                        if (frame_index as i32) >= e.mem.i32(tree_zero + CHILDREN + 4) {
                            break;
                        }
                    }
                }
            }
        }
        if flags & 0x10 != 0 {
            let tree_zero = e.mem.u32(e.mem.u32(trees));
            if e.mem.i32(tree_zero + CHILDREN + 4) > 0 {
                let mut frame_index = 0u32;
                loop {
                    if e.mem.i32(trees + 4) > 0 {
                        e.mem.set_u32(scalar, threads.wrapping_neg() as u32);
                        let mut thread = 0i32;
                        loop {
                            let tree = e.mem.u32(
                                e.mem
                                    .u32(trees)
                                    .wrapping_add((thread as u32).wrapping_mul(4)),
                            );
                            if (frame_index as i32) < e.mem.i32(tree + CHILDREN + 4) {
                                e.call(PRINTF, &args![stream, 0x0109_5188u32]);
                                e.call(PRINTF, &args![stream, 0x010e_ab2cu32]);
                                if thread < threads {
                                    e.call(
                                        PRINTF,
                                        &args![stream, 0x010e_ab00u32, frame_index, thread as u32],
                                    );
                                } else {
                                    let shifted = e.mem.u32(scalar);
                                    e.call(
                                        PRINTF,
                                        &args![stream, 0x010e_aad8u32, frame_index, shifted],
                                    );
                                }
                                e.call(PRINTF, &args![stream, 0x010e_ab2cu32]);
                                let frame_node = e.mem.u32(
                                    e.mem
                                        .u32(tree + CHILDREN)
                                        .wrapping_add(frame_index.wrapping_mul(4)),
                                );
                                let frame_name = e.mem.u32(frame_node + NODE_NAME);
                                e.call(PRINTF, &args![stream, 0x010c_e5ccu32, frame_name]);
                                let frame_node = e.mem.u32(
                                    e.mem
                                        .u32(tree + CHILDREN)
                                        .wrapping_add(frame_index.wrapping_mul(4)),
                                );
                                typed_call!(FAMILY,0x00e0_c8e0, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::hk_write_rec(e, stream, Ptr::new(frame_node), 0, 1.0f32));
                            }
                            let shifted = e.mem.u32(scalar);
                            e.mem.set_u32(scalar, shifted.wrapping_add(1));
                            thread += 1;
                            if thread >= e.mem.i32(trees + 4) {
                                break;
                            }
                        }
                    }
                    frame_index += 1;
                    let tree_zero = e.mem.u32(e.mem.u32(trees));
                    if (frame_index as i32) >= e.mem.i32(tree_zero + CHILDREN + 4) {
                        break;
                    }
                }
            }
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
