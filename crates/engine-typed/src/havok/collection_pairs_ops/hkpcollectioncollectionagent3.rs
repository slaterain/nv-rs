use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CALC_AABB_AND_QUERY_TREE: u32 = 0x00d2_d4f0;
const LABEL_LT_COLL_COLL3: u32 = 0x010c_ed1c;
const LABEL_MI_NUM_HITS: u32 = 0x010c_ecc8;
const LABEL_ST_1_AXIS: u32 = 0x010c_ece0;
const LABEL_ST_CONVERT_HITLIST: u32 = 0x010c_ecfc;
const LABEL_ST_INIT: u32 = 0x010c_c5bc;
const LABEL_ST_NARROW: u32 = 0x010c_e7d4;
const LABEL_ST_QUERY_TREE: u32 = 0x010c_ed10;
const LABEL_ST_SORT_HITS: u32 = 0x010c_ecd4;
const LABEL_ST_SORT_HIT_LIST: u32 = 0x010c_ecec;
const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;
const SOURCE_OF: u32 = 0x00d2_d4b0;
fn at_least_cached_boxes(e: &Engine, body: u32, count: i32) -> i32 {
    if has_own_cache(e, body) && e.mem.u32(body + 0x20) <= e.mem.u32(body + 0x30) {
        count.max(i32::from(e.mem.u16(body + 0x40)))
    } else {
        count
    }
}
fn box_buffer_size(count: i32) -> u32 {
    ((count as u32) << 5).wrapping_add(0xff) & 0xffff_ff80
}
fn dispatcher_bit_clear(e: &Engine, dispatcher: u32, body: u32) -> bool {
    let shape_type = e.mem.u32(e.mem.u32(body) + 0xc);
    let word = e.mem.u32(
        dispatcher
            .wrapping_add(shape_type.wrapping_mul(4))
            .wrapping_add(0x110),
    );
    (word >> 8) & 1 == 0
}
fn pad_with_end_markers(e: &mut Engine, buffer: u32, count: i32) {
    let mut at = buffer.wrapping_add((count as u32) << 5);
    for _ in 0..4 {
        e.mem.set_u32(at, u32::MAX);
        at = at.wrapping_add(0x20);
    }
}
fn profile_number(e: &mut Engine, label: u32, value: i32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_f32(cursor + 4, value as f32);
        e.mem.set_u32(stream + 4, cursor + 8);
    }
}
fn query_second_when_unflagged(e: &mut Engine, first: u32, second: u32) -> bool {
    let (first_own, second_own) = (has_own_cache(e, first), has_own_cache(e, second));
    if first_own != second_own {
        return first_own;
    }
    let first_leaf = e.call(LEAF_SHAPE_OF, &args![first]).u32();
    let second_leaf = e.call(LEAF_SHAPE_OF, &args![second]).u32();
    let first_cost = leaf_cost(e, first_leaf);
    let second_cost = leaf_cost(e, second_leaf);
    match (first_cost, second_cost) {
        (Some(first_cost), Some(second_cost)) => first_cost <= second_cost,
        (Some(_), None) => true,
        (None, Some(_)) => false,
        (None, None) => {
            let first_mass = e.mem.f32(e.mem.u32(first + 8) + 0xa0);
            let second_mass = e.mem.f32(e.mem.u32(second + 8) + 0xa0);
            first_mass <= second_mass
        }
    }
}
fn reset_stack_top(e: &mut Engine, top: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
}
fn sort_boxes(e: &mut Engine, out: u32, count: u32) -> u32 {
    if count as i32 > 1 {
        typed_call!(FAMILY,0x00d3_6360, crate::havok::scene_ops::hkpcollectioncollectionagent3::hk_algorithm_quick_sort_recursive_hk1_axis_sweep_aabb_int_hk_algorithm_less_hk1_axis_sweep_aabb_int(e, Ptr::new(out), 0, count as i32 - 1, 0));
    }
    count
}
fn take_from_stack(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    e.mem.set_u32(router, top.wrapping_add(size));
    top
}
const LEAF_SHAPE_OF: u32 = 0x00d2_d4c0;
fn has_own_cache(e: &Engine, body: u32) -> bool {
    e.mem.u32(body + 0xc) == 0 && e.mem.u32(body + 0x44) != 0
}
fn leaf_cost(e: &Engine, leaf: u32) -> Option<i32> {
    if leaf != 0 && e.mem.u32(leaf + 0xc) == 9 {
        Some(
            e.mem
                .i32(leaf + 0x1c)
                .wrapping_sub(i32::from(e.mem.u16(leaf + 0x26))),
        )
    } else {
        None
    }
}
fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
const LABEL_END: u32 = 0x0107_6f38;
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00d35770
pub fn hkp_collection_collection_agent3_process(
    e: &mut Engine,
    agent: Ptr,
    _unused_1: u32,
    result_block: Ptr,
    _unused_2: u32,
    last: u32,
) -> Ptr {
    profile_start_record(e, LABEL_LT_COLL_COLL3, LABEL_ST_INIT);
    let agent = agent.addr();
    let first = e.mem.u32(agent);
    let second = e.mem.u32(agent + 4);
    let input = e.mem.u32(agent + 0xc);
    let dispatcher = e.mem.u32(input);
    let first_clear = dispatcher_bit_clear(e, dispatcher, first);
    let second_clear = dispatcher_bit_clear(e, dispatcher, second);
    let query_second = if first_clear || second_clear {
        first_clear
    } else {
        query_second_when_unflagged(e, first, second)
    };
    e.with_stack(0x4970, |e, frame| {
        let frame = frame.addr();
        let first_source = e.call(SOURCE_OF, &args![first, frame + 0x170]).u32();
        let second_source = e.call(SOURCE_OF, &args![second, frame + 0x378]).u32();
        let pairs = take_from_stack(e, 0x8000);
        let (tree, other, other_source, boxes1, count1) = if first_clear && second_clear {
            let listed = e.vcall(first_source, 4, &args![]).i32();
            let count = at_least_cached_boxes(e, first, listed);
            let boxes = take_from_stack(e, box_buffer_size(count));
            let contact = e.mem.u32(agent + 8);
            let count = typed_call!(FAMILY,0x00d3_51c0, crate::havok::contact_features_ops::hkpcollectioncollectionagent3::hk_collection_bv_tree_agent3_extract_cached_aabbs_or_recalculate(e, Ptr::new(first), contact, Ptr::new(first_source), Ptr::new(input), Ptr::new(boxes))) as i32;
            (first, second, second_source, boxes, count)
        } else {
            profile_record(e, LABEL_ST_QUERY_TREE);
            let hits = frame + 0x970;
            let (tree, other, tree_source, other_source, found) = if query_second {
                let inverse = frame + 0xf0;
                typed_call!(FAMILY,0x00cb_21e0, crate::havok::maths::set_inverse(e, Ptr::new(inverse), Ptr::new(agent + 0x20)));
                let found = e
                    .call(
                        CALC_AABB_AND_QUERY_TREE,
                        &args![
                            first,
                            second,
                            inverse,
                            agent + 0x70,
                            input,
                            0u32,
                            hits,
                            0x1000i32
                        ],
                    )
                    .i32();
                (second, first, second_source, first_source, found)
            } else {
                let negated = frame + 0xd0;
                let velocity = load_bits(e, agent + 0x70);
                let mask = load_bits(e, NEGATE_XYZ_MASK);
                store_bits(
                    e,
                    negated,
                    std::array::from_fn(|lane| velocity[lane] ^ mask[lane]),
                );
                let found = e
                    .call(
                        CALC_AABB_AND_QUERY_TREE,
                        &args![
                            second,
                            first,
                            agent + 0x20,
                            negated,
                            input,
                            0u32,
                            hits,
                            0x1000i32
                        ],
                    )
                    .i32();
                (first, second, first_source, second_source, found)
            };
            let boxes = take_from_stack(e, box_buffer_size(found));
            profile_record(e, LABEL_ST_CONVERT_HITLIST);
            typed_call!(FAMILY,0x00d3_4e10, crate::havok::numeric_ops::hkpcollectioncollectionagent3::writes_scaled_rounded_and_clamped_boxes(e, Ptr::new(agent), Ptr::new(tree_source), Ptr::new(tree), Ptr::new(hits), found, Ptr::new(boxes)));
            profile_record(e, LABEL_ST_SORT_HIT_LIST);
            sort_boxes(e, boxes, found as u32);
            (tree, other, other_source, boxes, found)
        };
        let (boxes2, count2) = if count1 != 0 {
            let listed = e.vcall(other_source, 4, &args![]).i32();
            let wanted = at_least_cached_boxes(e, other, listed);
            let boxes = take_from_stack(e, box_buffer_size(wanted));
            let count = typed_call!(FAMILY,0x00d3_51c0, crate::havok::contact_features_ops::hkpcollectioncollectionagent3::hk_collection_bv_tree_agent3_extract_cached_aabbs_or_recalculate(e, Ptr::new(other), 0, Ptr::new(other_source), Ptr::new(input), Ptr::new(boxes))) as i32;
            (boxes, count)
        } else {
            (take_from_stack(e, 0x80), 0)
        };
        pad_with_end_markers(e, boxes1, count1);
        pad_with_end_markers(e, boxes2, count2);
        profile_record(e, LABEL_ST_1_AXIS);
        let cell = frame + 0x24;
        e.mem.set_u32(cell, 0);
        let pair_count = if tree == first {
            typed_call!(FAMILY,0x00db_00f0, crate::havok::geometry_ops::support_98_a_second_list_query_meets_the_first_lists_groups::a_second_list_query_meets_the_first_lists_groups(e, boxes1, count1, boxes2, count2, pairs, 0xfffu32 as i32, cell))
        } else {
            typed_call!(FAMILY,0x00db_00f0, crate::havok::geometry_ops::support_98_a_second_list_query_meets_the_first_lists_groups::a_second_list_query_meets_the_first_lists_groups(e, boxes2, count2, boxes1, count1, pairs, 0xfffu32 as i32, cell))
        }
        ;
        reset_stack_top(e, boxes2);
        reset_stack_top(e, boxes1);
        profile_record(e, LABEL_ST_SORT_HITS);
        profile_number(e, LABEL_MI_NUM_HITS, pair_count);
        if pair_count > 1 {
            typed_call!(FAMILY,0x00d3_6520, crate::havok::link_ops::support_92_sorts_the_pairs_by_both_words::sorts_the_pairs_by_both_words(e, Ptr::new(pairs), 0i32, pair_count - 1i32, 0u32));
        }
        let end_pair = pairs.wrapping_add((pair_count as u32).wrapping_mul(8));
        e.mem.set_u32(end_pair, u32::MAX);
        e.mem.set_u32(end_pair + 4, u32::MAX);
        let after_end = pair_count.wrapping_add(1);
        if after_end < 0x1000 {
            let used = ((after_end as u32).wrapping_mul(8).wrapping_add(0x7f)) & 0xffff_ff80;
            reset_stack_top(e, pairs.wrapping_add(used));
        }
        profile_record(e, LABEL_ST_NARROW);
        if e.mem.u32(agent + 8) == 0 {
            typed_call!(FAMILY,0x00da_5b80, crate::havok::agent_tracks_ops::hkpagent1nmachineprocess::hk_agent_nm_machine_process(e, result_block, Ptr::new(agent), Ptr::new(first_source), Ptr::new(second_source), Ptr::new(pairs), Ptr::new(last)));
        } else {
            let seconds = take_from_stack(
                e,
                (pair_count as u32).wrapping_mul(4).wrapping_add(0x83) & 0xffff_ff80,
            );
            if pair_count >= 0 {
                for index in 0..=pair_count as u32 {
                    let word = e.mem.u32(pairs + 4 + 8 * index);
                    e.mem.set_u32(seconds + 4 * index, word);
                }
            }
            let object = frame + 0xf0;
            typed_call!(FAMILY,0x00d3_3260, crate::havok::dispatch_ops::hkpconvexlistagent3::copy_record(e, Ptr::new(object), Ptr::new(agent)));
            for (from, to) in [
                (0x60, 0x150),
                (0x70, 0x160),
                (0x78, 0x168),
                (0x74, 0x164),
                (0x7c, 0x16c),
            ] {
                let word = e.mem.u32(agent + from);
                e.mem.set_u32(frame + to, word);
            }
            let contact = e.mem.u32(agent + 8);
            e.mem.set_u32(object, contact);
            e.mem.set_u32(object + 8, 0);
            typed_call!(FAMILY,0x00da_4aa0, crate::havok::agent_tracks_ops::hkpagent1nmachineprocess::hk_agent1n_machine_process(e, result_block, Ptr::new(object), Ptr::new(second_source), Ptr::new(seconds), Ptr::new(last)));
            reset_stack_top(e, seconds);
        }
        reset_stack_top(e, pairs);
        profile_record(e, LABEL_END);
    });
    Ptr::new(result_block.addr().wrapping_add(0x10))
}
