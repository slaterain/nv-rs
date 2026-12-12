use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BALANCE_FACTOR: f64 = 5.0;
const MIN_WIDTH: u32 = 0x3a83_126f;
const NEGATIVE_DEPTH_FACTOR: f64 = -0.029999999329447746;
const SEARCH_START_COST: u32 = 0x4b18_9680;
fn add_word(e: &mut Engine, at: u32, delta: u32) {
    let value = e.mem.u32(at).wrapping_add(delta);
    e.mem.set_u32(at, value);
}
fn mul_f32(a: f32, factor: f64) -> f32 {
    crate::native::to_float(f64::from(a) * factor)
}
fn sub_f32(a: f32, b: f32) -> f32 {
    crate::native::to_float(f64::from(a) - f64::from(b))
}
const FLOAT_TO_INT: u32 = 0x00cb_fef0;
fn copy_record(e: &mut Engine, to: u32, from: u32) {
    for i in 0..5 {
        let value = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, value);
    }
}
fn div20(bytes: u32) -> i32 {
    (bytes as i32) / 20
}
fn run_out_of_nodes(e: &mut Engine, me: u32) {
    let assembler = e.mem.u32(me + 0x24);
    let root = e.mem.u32(me + 0x2c);
    e.vcall(assembler, 0x14, &args![root, me, 0x800u32]);
}
fn sort_if_several(e: &mut Engine, items: u32) {
    let count = e.mem.u32(items + 4) as i32;
    if count > 1 {
        let primitives = e.mem.u32(items);
        typed_call!(
            FAMILY,
            0x00e0_ab60,
            crate::havok::records::sort_records(e, primitives, 0u32 as i32, count - 1, 0u32)
        );
    }
}
fn side_cost(e: &Engine, settings: u32, s: u32, key_offset: u32, zero_when_positive: bool) -> f32 {
    let wide = |value: f32| f64::from(x87_quiet(value));
    let key = wide(e.mem.f32(s + key_offset));
    let middle = crate::native::to_float(rounded(
        rounded(wide(e.mem.f32(s + 0xc)) + x87_m32(e.mem.u32(s + 8))) * HALF,
    ));
    let offset = crate::native::to_float(rounded(key - x87_m32(middle.to_bits())));
    let inverse = if (e.mem.u32(s) as i32) >= (e.mem.u32(s + 4) as i32) {
        e.mem.f32(s + 0x10)
    } else {
        let width = crate::native::to_float(rounded(
            wide(e.mem.f32(s + 0xc)) - x87_m32(e.mem.u32(s + 8)),
        ));
        let limit = x87_quiet(e.mem.f32(settings + 0x1c));
        let smaller = if limit < width { limit } else { width };
        let sum = rounded(wide(width) + x87_m32(smaller.to_bits()));
        if 0.0 < sum {
            crate::native::to_float(rounded(1.0 / sum))
        } else {
            f32::from_bits(HUGE_COST)
        }
    };
    let scaled = crate::native::to_float(rounded(wide(inverse) * x87_m32(offset.to_bits())));
    let outside = if zero_when_positive {
        scaled > 0.0
    } else {
        scaled < 0.0
    };
    if outside {
        return 0.0;
    }
    let square = crate::native::to_float(rounded(f64::from(scaled) * f64::from(scaled)));
    let fourth = crate::native::to_float(rounded(f64::from(square) * f64::from(square)));

    let polynomial =
        rounded(rounded(f64::from(fourth) * THREE) + rounded(f64::from(square) * TWO_NINE));
    let eighth = crate::native::to_float(rounded(f64::from(fourth) * f64::from(fourth)));
    let sum = crate::native::to_float(rounded(
        polynomial + rounded(f64::from(eighth) * FIFTEEN_HUNDRED),
    ));
    crate::native::to_float(rounded(
        f64::from(sum) * x87_m32(e.mem.u32(settings + 0x14)),
    ))
}
const FIFTEEN_HUNDRED: f64 = 1500.0;
const HALF: f64 = 0.5;
const HUGE_COST: u32 = 0x7dcc_ccbf;
const THREE: f64 = 3.0;
const TWO_NINE: f64 = 2.9000000953674316;
fn read_record(e: &Engine, at: u32) -> [u32; 5] {
    let mut record = [0u32; 5];
    for (i, slot) in record.iter_mut().enumerate() {
        *slot = e
            .mem
            .u32(at + 4 * u32::try_from(i).expect("index fits in a game word"));
    }
    record
}
fn write_record(e: &mut Engine, at: u32, record: [u32; 5]) {
    for (i, value) in record.iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            *value,
        );
    }
}
// Typed from 00e09be0
pub fn a_cut_is_found_between_two_separate_primitives(
    e: &mut Engine,
    this: Ptr,
    best: Ptr,
    axis: Ptr,
    items: Ptr,
    range: Ptr,
    depth: u32,
) {
    let me = this.addr();
    let best = best.addr();
    let axis = axis.addr();
    let items = items.addr();
    let range = range.addr();
    e.with_stack(0x80, |e, frame| {
        // The state record the cost functions read, in the layout of the exe's frame.
        let s = frame.addr();
        let count = e.mem.u32(items + 4) as i32;
        e.mem.set_u32(s, depth);
        let directions = e.mem.u32(me + 0x38);
        e.mem.set_u32(s + 4, directions);
        let range_low = x87_quiet(e.mem.f32(range));
        e.mem.set_f32(s + 8, range_low);
        let range_high = x87_quiet(e.mem.f32(range + 4));
        e.mem.set_f32(s + 0xc, range_high);
        e.mem.set_u32(s + 0x18, count as u32);
        e.mem.set_u32(s + 0x24, axis);
        let inverse_count = crate::native::to_float(1.0f64 / f64::from(count));
        e.mem.set_f32(s + 0x1c, inverse_count);
        let first_key = e.mem.u32(e.mem.u32(items));
        let (mut low, mut high) = (first_key, first_key);
        e.mem.set_u32(s + 0x28, low);
        e.mem.set_u32(s + 0x2c, high);
        let width = sub_f32(e.mem.f32(range + 4), e.mem.f32(range));
        let inverse_width = if width < f32::from_bits(MIN_WIDTH) {
            1.0
        } else {
            crate::native::to_float(1.0f64 / f64::from(width))
        };
        e.mem.set_f32(s + 0x10, inverse_width);
        let manager = e.mem.u32(me + 8);
        let limit = (e.mem.u32(items + 8) as i32).min(e.mem.u32(manager + 8) as i32);
        let mut index = 0i32;
        let mut best_position = 0i32;
        while index < e.mem.u32(items + 4) as i32 {
            let element = e
                .mem
                .u32(items)
                .wrapping_add((index as u32).wrapping_mul(0x14));
            let key = x87_quiet(e.mem.f32(element + 8));
            e.mem.set_f32(s + 0x20, key);
            e.mem.set_u32(s + 0x14, index as u32);
            let value = e.mem.u32(element);
            low = low.min(value);
            high = high.max(value);
            e.mem.set_u32(s + 0x28, low);
            e.mem.set_u32(s + 0x2c, high);
            let queue = e.mem.u32(me + 0xc);
            typed_call!(FAMILY,0x00e0_97a0, crate::havok::dispatch_ops::hkpmoppdefaultsplitter::taking_off_removes_the_nodes_below_the_key_from_the_end(e, Ptr::new(queue), key));
            let mut slot = (e.mem.u32(queue) as i32).wrapping_sub(1);
            while slot > limit {
                let at = e
                    .mem
                    .u32(queue + 8)
                    .wrapping_add((slot as u32).wrapping_mul(4));
                let entry = e.mem.u32(at);
                e.mem.set_u32(queue + 0xc, entry);
                e.mem.set_u32(at, 0);
                add_word(e, queue, 0xffff_ffff);
                slot -= 1;
            }
            let manager = e.mem.u32(me + 8);
            let manager_c = e.mem.u32(manager + 0xc) as i32;
            let settings = e.mem.u32(me + 0x20);
            let manager_10 = e.mem.u32(manager + 0x10) as i32;
            let node_cost = typed_call!(FAMILY,0x00e0_a750, crate::havok::link_ops::hkpmoppdefaultsplitter::the_side_costs_are_zero_on_their_own_side_of_the_middle(e, Ptr::new(settings), Ptr::new(s)));
            let span = e.mem.u32(s + 0x2c).wrapping_sub(e.mem.u32(s + 0x28)) as i32;
            let axis_cost = x87_quiet(e.mem.f32(axis + 0x10));
            let depth_term = if span < 0x10 {
                mul_f32(e.mem.f32(settings + 0x18), NEGATIVE_DEPTH_FACTOR)
            } else {
                0.0
            };
            let base_cost =
                crate::native::to_float((f64::from(axis_cost) + f64::from(node_cost)) + f64::from(depth_term));
            let half = manager_c >> 1;
            let queue_count = e.mem.u32(queue) as i32;
            let mut position = 0i32;
            let mut lower = 0i32;
            let mut best_cost = f32::from_bits(SEARCH_START_COST);
            let mut first_node = None;
            let mut search = true;
            if queue_count == 0 {
                let node = e.mem.u32(queue + 0xc);
                if node == 0 {
                    search = false;
                } else {
                    first_node = Some(node);
                }
            } else if e.mem.f32(best + 0x6c) < base_cost {
                search = false;
            } else {
                let upper = if manager_10 > 0 {
                    lower = (best_position - half).max(0);
                    (half + best_position).min(queue_count)
                } else {
                    queue_count
                };
                position = upper - 1;
            }
            if search {
                loop {
                    if position < lower {
                        best_position -= 1;
                        break;
                    }
                    let node = match first_node.take() {
                        Some(node) => node,
                        None => {
                            if position > e.mem.u32(queue) as i32 {
                                0
                            } else {
                                let array = e.mem.u32(queue + 8);
                                e.mem
                                    .u32(array.wrapping_add((position as u32).wrapping_mul(4)))
                            }
                        }
                    };
                    let node_key = x87_quiet(e.mem.f32(node + 0xc));
                    e.mem.set_f32(s + 0x38, node_key);
                    let remaining = e
                        .mem
                        .u32(items + 4)
                        .wrapping_sub(index as u32)
                        .wrapping_add(position as u32);
                    e.mem.set_u32(s + 0x30, position as u32);
                    e.mem.set_u32(s + 0x34, remaining);
                    let split_cost = typed_call!(FAMILY,0x00e0_a850, crate::havok::link_ops::hkpmoppdefaultsplitter::the_side_costs_are_zero_on_their_own_side_of_the_middle_ov2(e, Ptr::new(settings), Ptr::new(s)));
                    let size_cost = typed_call!(FAMILY,0x00e0_a6c0, crate::havok::dispatch_ops::hkpmoppdefaultsplitter::the_size_cost_is_the_fourth_power_of_the_scaled_distance(e, Ptr::new(settings), Ptr::new(s)));
                    let ratio = crate::native::to_float(f64::from(position) * f64::from(inverse_count));
                    let balance = crate::native::to_float((f64::from(ratio) * BALANCE_FACTOR)
                        * f64::from(e.mem.f32(settings + 8)));
                    let distance = sub_f32(node_key, key);
                    let distance = crate::native::to_float(f64::from(distance) * f64::from(inverse_width));
                    let distance =
                        crate::native::to_float(f64::from(distance) * f64::from(e.mem.f32(settings + 0xc)));
                    let sum = crate::native::to_float(((f64::from(size_cost) + f64::from(split_cost))
                        + f64::from(balance))
                        + f64::from(distance));
                    let cost = crate::native::to_float(f64::from(sum) + f64::from(base_cost));
                    if best_cost > cost {
                        best_cost = cost;
                        best_position = position;
                        if e.mem.f32(best + 0x6c) > cost {
                            e.mem.set_f32(best + 0x6c, cost);
                            e.mem.set_f32(best + 0x64, key);
                            e.mem.set_u32(best + 0x60, axis);
                            e.mem.set_f32(best + 0x68, node_key);
                            let candidate = position - half;
                            if candidate < lower {
                                lower = candidate.max(0);
                            }
                        }
                    }
                    position -= 1;
                }
            }
            let queue = e.mem.u32(me + 0xc);
            let element = e
                .mem
                .u32(items)
                .wrapping_add((index as u32).wrapping_mul(0x14));
            typed_call!(FAMILY,0x00e0_9670, crate::havok::dispatch_ops::hkpmoppdefaultsplitter::inserting_keeps_the_queue_in_descending_key_order(e, Ptr::new(queue), Ptr::new(element)));
            index += 1;
        }
        let queue = e.mem.u32(me + 0xc);
        let mut slot = (e.mem.u32(queue) as i32).wrapping_sub(1);
        while slot > 0 {
            let at = e
                .mem
                .u32(queue + 8)
                .wrapping_add((slot as u32).wrapping_mul(4));
            e.mem.set_u32(at, 0);
            slot -= 1;
        }
        e.mem.set_u32(queue, 0);
        e.mem.set_u32(queue + 0xc, 0);
    });
}

// Typed from 00e0a0b0
pub fn splitting_keeps_the_records_in_place_when_they_are_in_their_halves(
    e: &mut Engine,
    this: Ptr,
    items: Ptr,
    node: Ptr,
    depth: u32,
    left: Ptr,
    right: Ptr,
) {
    let items = items.addr();
    let node_at = node.addr();
    let left = left.addr();
    let right = right.addr();
    e.with_stack(0x40, |e, frame| {
        let f = frame.addr();
        // The cursors and counters the exe keeps in its frame and hands on by address.
        let (cursor_a, cursor_b, cursor_c, cursor_d) = (f, f + 4, f + 8, f + 0xc);
        let (second_count, moved, base, end, d_copy) =
            (f + 0x10, f + 0x14, f + 0x18, f + 0x1c, f + 0x20);
        let start = e.mem.u32(items);
        let first_count = e.mem.u32(items + 4);
        let second = e.mem.u32(items + 8);
        let end_value = start.wrapping_add(first_count.wrapping_add(second).wrapping_mul(0x14));
        let middle = start.wrapping_add(first_count.wrapping_mul(0x14));
        e.mem.set_u32(cursor_d, end_value);
        e.mem.set_u32(second_count, second);
        e.mem.set_u32(cursor_c, end_value);
        e.mem.set_u32(base, start);
        e.mem.set_u32(cursor_a, start);
        e.mem.set_u32(moved, 0);
        e.mem.set_u32(end, end_value);
        e.mem.set_u32(cursor_b, middle);
        if start < middle {
            loop {
                let element = e.mem.u32(cursor_a);
                let low = e.mem.f32(element + 8);
                let high = e.mem.f32(element + 0xc);
                let cut_low = e.mem.f32(node_at + 0x64);
                let cut_high = e.mem.f32(node_at + 0x68);
                let below = cut_high < high;
                let case = if cut_low > low {
                    if below || cut_high.is_nan() || high.is_nan() {
                        3
                    } else {
                        1
                    }
                } else if below {
                    2
                } else {
                    0
                };
                typed_call!(FAMILY,0x00e0_a950, crate::havok::link_ops::hkpmoppdefaultsplitter::case_0_rotates_four_records(e, this, case, node, depth, Ptr::new(second_count), Ptr::new(moved), Ptr::new(cursor_a), Ptr::new(cursor_b), Ptr::new(cursor_c), Ptr::new(cursor_d)));
                if e.mem.u32(cursor_a) >= e.mem.u32(cursor_b) {
                    break;
                }
            }
        }
        let d_value = e.mem.u32(cursor_d);
        e.mem.set_u32(d_copy, d_value);
        typed_call!(FAMILY,0x00e0_acb0, crate::havok::link_ops::hkpmoppdefaultsplitter::balancing_does_nothing_without_a_tail_and_otherwise_projects_the_widest_other_axis(e, this, Ptr::new(base), Ptr::new(cursor_b), Ptr::new(cursor_c), Ptr::new(d_copy), Ptr::new(cursor_d), Ptr::new(end), node));
        let middle_now = e.mem.u32(cursor_b);
        let base_now = e.mem.u32(base);
        let left_count = div20(middle_now.wrapping_sub(base_now));
        e.mem.set_u32(left + 4, left_count as u32);
        let second_now = e.mem.u32(second_count) as i32;
        let share = crate::native::to_float((f64::from(left_count) * f64::from(second_now))
            / f64::from(first_count as i32));
        let scaled = e.call(FLOAT_TO_INT, &args![share]).u32();
        e.mem.set_u32(left + 8, scaled);
        let c_now = e.mem.u32(cursor_c);
        let d_now = e.mem.u32(d_copy);
        let right_count = div20(d_now.wrapping_sub(c_now));
        e.mem.set_u32(right + 4, right_count as u32);
        let right_second = (second_now as u32).wrapping_sub(scaled);
        e.mem.set_u32(right + 8, right_second);
        e.mem.set_u32(left, base_now);
        let right_start = middle_now.wrapping_add(scaled.wrapping_mul(0x14));
        e.mem.set_u32(right, right_start);
        if right_second != 0 {
            let mut source = c_now;
            let mut target = right_start;
            while source < d_now {
                copy_record(e, target, source);
                source = source.wrapping_add(0x14);
                target = target.wrapping_add(0x14);
            }
        }
    });
}

// Typed from 00e0a270
pub fn a_single_primitive_becomes_a_leaf_of_its_parent(
    e: &mut Engine,
    this: Ptr,
    parent: u32,
    items: Ptr,
    side: u32,
    depth: u32,
) -> Ptr {
    visit_a_single_primitive_becomes_a_leaf_of_its_parent(e, this, parent, items, side, depth)
}

fn visit_a_single_primitive_becomes_a_leaf_of_its_parent(
    e: &mut Engine,
    this: Ptr,
    parent: u32,
    items: Ptr,
    side: u32,
    depth: u32,
) -> Ptr {
    let me = this.addr();
    let items_at = items.addr();
    let count = e.mem.u32(items_at + 4) as i32;
    let compiler = e.mem.u32(me + 8);
    if count == 1 {
        if e.mem.u8(compiler + 0x14) != 0 && e.mem.u32(me + 0x1c) == 0 {
            run_out_of_nodes(e, me);
        }
        return typed_call!(FAMILY,0x00e0_9f80, crate::havok::service_ops::hkpmoppdefaultsplitter::a_leaf_comes_off_the_second_free_list_with_its_extents(e, this, Ptr::new(parent), items)).cast::<()>();
    }
    if e.mem.u8(compiler + 0x14) != 0 && e.mem.u32(me + 0x14) == 0 {
        run_out_of_nodes(e, me);
    }
    let node = typed_call!(FAMILY,0x00e0_a020, crate::havok::dispatch_ops::hkpmoppdefaultsplitter::a_new_node_comes_off_the_first_free_list_and_is_cleared(e, this)).cast::<()>().addr();
    e.mem.set_u32(node + 0x78, count as u32);
    e.mem.set_u32(node, parent);
    if parent == 0 {
        e.mem.set_u32(me + 0x2c, node);
    } else {
        if side == 0 {
            e.mem.set_u32(parent + 0x70, node);
        } else {
            e.mem.set_u32(parent + 0x74, node);
        }
        for offset in [0xc, 0x10, 0x14, 0x18, 0x1c, 0x20] {
            let value = e.mem.u32(parent + offset);
            e.mem.set_u32(node + offset, value);
        }
    }
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let (axes, values) = (f, f + 0x10);
        let (left, right) = (f + 0x20, f + 0x30);
        let (low_high, scratch) = (f + 0x40, f + 0x50);
        typed_call!(FAMILY,0x00e0_9970, crate::havok::dispatch_ops::hkpmoppdefaultsplitter::without_a_node_the_axes_are_in_order_and_the_values_zero(e, this, Ptr::new(parent), Ptr::new(axes), Ptr::new(values)));
        let mut last_descriptor = 0u32;
        let mut index = 0u32;
        while index < 3 {
            let axis = e.mem.u32(axes + 4 * index);
            let descriptor = e.mem.u32(me + 0x34).wrapping_add(axis << 5);
            let bound = crate::native::to_float(f64::from(e.mem.f32(values + 4 * index))
                + f64::from(e.mem.f32(descriptor + 0x10)));
            if e.mem.f32(node + 0x6c) < bound {
                // The node already costs less: only the extents of the remaining axes.
                for rest in index..3 {
                    let axis = e.mem.u32(axes + 4 * rest);
                    let descriptor = e.mem.u32(me + 0x34).wrapping_add(axis << 5);
                    let mediator = e.mem.u32(me + 0x28);
                    let primitives = e.mem.u32(items_at);
                    let pair = node + 0xc + axis * 8;
                    e.vcall(
                        mediator,
                        0x1c,
                        &args![descriptor, axis, primitives, count as u32, pair, pair + 4],
                    );
                }
                break;
            }
            let pair = node + 0xc + axis * 8;
            let mediator = e.mem.u32(me + 0x28);
            let primitives = e.mem.u32(items_at);
            let total = e.mem.u32(items_at + 4);
            e.vcall(
                mediator,
                0x18,
                &args![descriptor, axis, primitives, total, pair, pair + 4],
            );
            sort_if_several(e, items_at);
            typed_call!(FAMILY,0x00e0_9be0, crate::havok::link_ops::hkpmoppdefaultsplitter::a_cut_is_found_between_two_separate_primitives(e, this, Ptr::new(node), Ptr::new(descriptor), items, Ptr::new(pair), depth));
            last_descriptor = descriptor;
            index += 1;
        }
        let directions = e.mem.u32(me + 0x30) as i32;
        let mut direction = 3i32;
        let mut offset = 0x60u32;
        while direction < directions {
            let descriptor = e.mem.u32(me + 0x34).wrapping_add(offset);
            if e.mem.f32(node + 0x6c) < e.mem.f32(descriptor + 0x10) {
                break;
            }
            let mediator = e.mem.u32(me + 0x28);
            let primitives = e.mem.u32(items_at);
            let total = e.mem.u32(items_at + 4);
            e.vcall(
                mediator,
                0x18,
                &args![
                    descriptor,
                    direction,
                    primitives,
                    total,
                    low_high,
                    low_high + 4
                ],
            );
            sort_if_several(e, items_at);
            typed_call!(FAMILY,0x00e0_9be0, crate::havok::link_ops::hkpmoppdefaultsplitter::a_cut_is_found_between_two_separate_primitives(e, this, Ptr::new(node), Ptr::new(descriptor), items, Ptr::new(low_high), depth));
            last_descriptor = descriptor;
            direction += 1;
            offset += 0x20;
        }
        typed_call!(FAMILY,0x00e0_98b0, crate::havok::dispatch_ops::hkpmoppdefaultsplitter::properties_give_the_ranges_of_the_keys_and_of_each_property(e, this, items, Ptr::new(node)));
        let chosen = e.mem.u32(node + 0x60);
        if last_descriptor != chosen {
            let mediator = e.mem.u32(me + 0x28);
            let axis = e.mem.u32(chosen + 0x14);
            let primitives = e.mem.u32(items_at);
            let total = e.mem.u32(items_at + 4);
            e.vcall(
                mediator,
                0x18,
                &args![chosen, axis, primitives, total, scratch + 4, scratch],
            );
        }
        typed_call!(FAMILY,0x00e0_a0b0, crate::havok::link_ops::hkpmoppdefaultsplitter::splitting_keeps_the_records_in_place_when_they_are_in_their_halves(e, this, items, Ptr::new(node), depth, Ptr::new(left), Ptr::new(right)));
        let right_child = visit_a_single_primitive_becomes_a_leaf_of_its_parent(e, this, node, Ptr::new(right), 1, depth.wrapping_add(1));
        e.mem.set_u32(node + 0x74, right_child.addr());
        let left_child = visit_a_single_primitive_becomes_a_leaf_of_its_parent(e, this, node, Ptr::new(left), 0, depth.wrapping_add(1));
        e.mem.set_u32(node + 0x70, left_child.addr());
    });
    Ptr::new(node)
}

// Typed from 00e0a550
pub fn hkp_mopp_default_splitter_build_tree(
    e: &mut Engine,
    this: Ptr,
    mediator: Ptr,
    settings: Ptr,
    assembler: Ptr,
    compiler: Ptr,
    pool: Ptr,
) -> Ptr {
    let me = this.addr();
    let mediator = mediator.addr();
    let assembler = assembler.addr();
    let compiler = compiler.addr();
    let pool = pool.addr();
    e.mem.set_u32(me + 0x20, settings.addr());
    e.mem.set_u32(me + 8, compiler);
    e.mem.set_u32(me + 0x28, mediator);
    e.mem.set_u32(me + 0x24, assembler);
    let primitives = e.vcall(mediator, 0x10, &args![]).u32();
    let extra = e.mem.u32(compiler + 4);
    let first = e.mem.u32(pool);
    e.mem.set_u32(me + 0x38, 0);
    if primitives != 0 {
        let mut rest = primitives as i32;
        let mut bits = 0;
        loop {
            rest >>= 1;
            bits += 1;
            if rest == 0 {
                break;
            }
        }
        e.mem.set_u32(me + 0x38, bits);
    }
    let units = if e.mem.u8(compiler + 0x14) != 0 {
        0x1000
    } else {
        extra.wrapping_add(primitives)
    };
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 0x14, 0);
    let mut node = e.mem.u32(pool + 4);
    for _ in 0..(units as i32).max(0) {
        let head = e.mem.u32(me + 0x10);
        e.mem.set_u32(node, head);
        add_word(e, me + 0x14, 1);
        e.mem.set_u32(me + 0x10, node);
        node = node.wrapping_add(0x7c);
    }
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u32(me + 0x1c, 0);
    let mut node = e.mem.u32(pool + 8);
    for _ in 0..(units as i32).max(0) {
        let head = e.mem.u32(me + 0x18);
        e.mem.set_u32(node, head);
        add_word(e, me + 0x1c, 1);
        e.mem.set_u32(me + 0x18, node);
        node = node.wrapping_add(0x64);
    }
    let directions = e.vcall(assembler, 0xc, &args![]).u32();
    e.mem.set_u32(me + 0x30, directions);
    let array = e.vcall(assembler, 0x10, &args![]).u32();
    e.mem.set_u32(me + 0x34, array);
    let slots = e.mem.u32(e.mem.u32(me + 8) + 8).wrapping_add(2);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let queue_array = typed_call!(
        FAMILY,
        0x00c8_5690,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(
            e,
            allocator,
            slots.wrapping_mul(4)
        )
    );
    let root = e.with_stack(0x20, |e, frame| {
        // The queue (count, size, array, last removed) and the description of the primitives
        // (array, count, the compiler's word `+4`), as the exe keeps them in its frame.
        let queue = frame.addr();
        let list = queue + 0x10;
        e.mem.set_u32(queue, 0);
        e.mem.set_u32(queue + 4, slots);
        e.mem.set_u32(queue + 8, queue_array);
        e.mem.set_u32(queue + 0xc, 0);
        e.mem.set_u32(list, first);
        e.mem.set_u32(list + 4, primitives);
        e.mem.set_u32(list + 8, extra);
        e.mem.set_u32(me + 0xc, queue);
        let root = typed_call!(FAMILY,0x00e0_a270, crate::havok::link_ops::hkpmoppdefaultsplitter::a_single_primitive_becomes_a_leaf_of_its_parent(e, this, 0, Ptr::new(list), 0, 0)).cast::<()>().addr();
        e.vcall(assembler, 0x14, &args![root, me, units.wrapping_add(units)]);
        root
    });
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x34, 0);
    e.mem.set_u32(me + 0x30, 0);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    typed_call!(
        FAMILY,
        0x00c8_56c0,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(
            e,
            allocator,
            queue_array
        )
    );
    Ptr::new(root)
}

// Typed from 00e0a750
pub fn the_side_costs_are_zero_on_their_own_side_of_the_middle(
    e: &mut Engine,
    this: Ptr,
    state: Ptr,
) -> f32 {
    side_cost(e, this.addr(), state.addr(), 0x20, false)
}

// Typed from 00e0a850
pub fn the_side_costs_are_zero_on_their_own_side_of_the_middle_ov2(
    e: &mut Engine,
    this: Ptr,
    state: Ptr,
) -> f32 {
    side_cost(e, this.addr(), state.addr(), 0x38, true)
}

// Typed from 00e0a950
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn case_0_rotates_four_records(
    e: &mut Engine,
    this: Ptr,
    case: u32,
    node: Ptr,
    depth: u32,
    count_a: Ptr,
    count_b: Ptr,
    cursor_a: Ptr,
    cursor_b: Ptr,
    cursor_c: Ptr,
    cursor_d: Ptr,
) {
    let me = this.addr();
    let (a, b, c, d) = (
        cursor_a.addr(),
        cursor_b.addr(),
        cursor_c.addr(),
        cursor_d.addr(),
    );
    match case {
        0 => {
            add_word(e, c, 0xffff_ffec);
            add_word(e, d, 0xffff_ffec);
            add_word(e, b, 0xffff_ffec);
            let at_b = e.mem.u32(b);
            let at_a = e.mem.u32(a);
            let record_a = read_record(e, at_a);
            let record_b = read_record(e, at_b);
            let at_c = e.mem.u32(c);
            let at_d = e.mem.u32(d);
            copy_record(e, at_c, at_d);
            let at_d = e.mem.u32(d);
            write_record(e, at_d, record_a);
            let at_a = e.mem.u32(a);
            if at_a != e.mem.u32(b) {
                write_record(e, at_a, record_b);
            }
        }
        1 => add_word(e, a, 0x14),
        2 => {
            add_word(e, c, 0xffff_ffec);
            add_word(e, b, 0xffff_ffec);
            let at_b = e.mem.u32(b);
            let at_a = e.mem.u32(a);
            let at_c = e.mem.u32(c);
            if at_a != at_c {
                let record_b = read_record(e, at_b);
                copy_record(e, at_c, at_a);
                let at_a = e.mem.u32(a);
                write_record(e, at_a, record_b);
            }
        }
        3 => {
            add_word(e, count_a.addr(), 0xffff_ffff);
            add_word(e, count_b.addr(), 1);
            let node = node.addr();
            add_word(e, c, 0xffff_ffec);
            let low = e.mem.f32(node + 0x64);
            let high = e.mem.f32(node + 0x68);
            let middle = crate::native::to_float((f64::from(high) + f64::from(low)) * HALF);
            let plane = e.mem.u32(node + 0x60);
            let mediator = e.mem.u32(me + 0x28);
            let at_c = e.mem.u32(c);
            let at_a = e.mem.u32(a);
            e.vcall(mediator, 0x20, &args![at_a, plane, middle, depth, at_c]);
            let lanes: Vec<u32> = (0..4)
                .map(|i| e.mem.u32(plane + 4 * i) ^ 0x8000_0000)
                .collect();
            let at_a = e.mem.u32(a);
            e.with_stack(0x10, |e, negated| {
                let negated = negated.addr();
                for (i, lane) in lanes.iter().enumerate() {
                    e.mem.set_u32(
                        negated + 4 * u32::try_from(i).expect("index fits in a game word"),
                        *lane,
                    );
                }
                e.vcall(mediator, 0x20, &args![at_a, negated, -middle, depth, at_a]);
            });
            add_word(e, a, 0x14);
        }
        _ => {}
    }
}

// Typed from 00e0acb0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn balancing_does_nothing_without_a_tail_and_otherwise_projects_the_widest_other_axis(
    e: &mut Engine,
    this: Ptr,
    base: Ptr,
    middle: Ptr,
    cursor_c: Ptr,
    d_copy: Ptr,
    cursor_d: Ptr,
    end: Ptr,
    node: Ptr,
) {
    let me = this.addr();
    let (base, middle, c, d_copy, d, end, node) = (
        base.addr(),
        middle.addr(),
        cursor_c.addr(),
        d_copy.addr(),
        cursor_d.addr(),
        end.addr(),
        node.addr(),
    );
    let tail = div20(e.mem.u32(end).wrapping_sub(e.mem.u32(d)));
    if tail == 0 {
        return;
    }
    let cut_axis = e.mem.u32(e.mem.u32(node + 0x60) + 0x14);
    let mut top = 0.0f32;
    let mut axis = 0u32;
    if cut_axis != 0 {
        let width = sub_f32(e.mem.f32(node + 0x10), e.mem.f32(node + 0xc));
        if width > 0.0 {
            top = width;
        }
    }
    if cut_axis != 1 {
        let width = sub_f32(e.mem.f32(node + 0x18), e.mem.f32(node + 0x14));
        if top < width {
            top = width;
            axis = 1;
        }
    }
    if cut_axis != 2 {
        let width = sub_f32(e.mem.f32(node + 0x20), e.mem.f32(node + 0x1c));
        if top < width {
            axis = 2;
        }
    }
    let mediator = e.mem.u32(me + 0x28);
    let descriptor = e.mem.u32(me + 0x34).wrapping_add(axis << 5);
    let tail_start = e.mem.u32(d);
    e.with_stack(0x10, |e, range| {
        let range = range.addr();
        e.vcall(
            mediator,
            0x18,
            &args![descriptor, axis, tail_start, tail as u32, range, range + 4],
        );
    });
    if tail > 1 {
        let start = e.mem.u32(d);
        typed_call!(
            FAMILY,
            0x00e0_ab60,
            crate::havok::records::sort_records(e, start, 0u32 as i32, tail - 1, 0u32)
        );
    }
    let first_group = div20(e.mem.u32(middle).wrapping_sub(e.mem.u32(base)));
    let second_group = div20(e.mem.u32(d_copy).wrapping_sub(e.mem.u32(c)));
    let mut first_smaller = first_group < second_group;
    while e.mem.u32(d) < e.mem.u32(end) {
        let first_group = div20(e.mem.u32(middle).wrapping_sub(e.mem.u32(base)));
        let second_group = div20(e.mem.u32(d_copy).wrapping_sub(e.mem.u32(c)));
        let (ours, theirs) = if first_smaller {
            (first_group, second_group.wrapping_mul(4))
        } else {
            (first_group.wrapping_mul(4), second_group)
        };
        if ours < theirs {
            let last = e.mem.u32(end).wrapping_sub(0x14);
            let last_record = read_record(e, last);
            let at_d = e.mem.u32(d);
            copy_record(e, last, at_d);
            let at_c = e.mem.u32(c);
            let record_c = read_record(e, at_c);
            let at_middle = e.mem.u32(middle);
            write_record(e, at_middle, last_record);
            let at_d = e.mem.u32(d);
            write_record(e, at_d, record_c);
            add_word(e, middle, 0x14);
            add_word(e, c, 0x14);
            add_word(e, d, 0x14);
            add_word(e, d_copy, 0x14);
            first_smaller = true;
        } else {
            add_word(e, d_copy, 0x14);
            add_word(e, d, 0x14);
            first_smaller = false;
        }
    }
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
