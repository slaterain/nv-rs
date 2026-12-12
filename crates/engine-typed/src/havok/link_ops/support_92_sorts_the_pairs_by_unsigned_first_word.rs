use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn key(e: &Engine, array: u32, index: i32) -> u32 {
    e.mem
        .u32(array.wrapping_add((index as u32).wrapping_mul(8)))
}
const FILL_FLOAT: u32 = 0x010c_d644;
fn leaf_key(e: &Engine, end: u32) -> u32 {
    u32::from(e.mem.u16(end.wrapping_sub(8))) | (u32::from(e.mem.u16(end)) << 16)
}
fn leaf_overlaps(e: &Engine, query: u32, scale: u32, offset: u32, end: u32, fill: f32) -> bool {
    let word = |index: u32| e.mem.u16(end.wrapping_sub(0xe).wrapping_add(2 * index));
    let decoded = |index: u32| (0.0f32 * fill) + f32::from(word(index));
    let lanes = |at: u32| [0u32, 1, 2, 3].map(|lane| e.mem.f32(at.wrapping_add(4 * lane)));
    let factor = lanes(LANE_FACTOR);
    let scale = lanes(scale);
    let offset = lanes(offset);
    let query_minimum = lanes(query);
    let query_maximum = lanes(query.wrapping_add(0x10));
    (0..3).all(|lane| {
        let s = scale[lane] * factor[lane];
        let minimum =
            decoded(u32::try_from(lane).expect("index fits in a game word")) * s + offset[lane];
        let maximum =
            decoded(4 + u32::try_from(lane).expect("index fits in a game word")) * s + offset[lane];
        minimum <= query_maximum[lane] && query_minimum[lane] <= maximum
    })
}
fn push_key(e: &mut Engine, array: u32, key: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0xc);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), key);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn split_bound(e: &Engine, value: u32, scale: u32, offset: u32, axis: u32) -> f64 {
    let divisor = e.mem.f64(BOUND_DIVISOR);
    let scaled = rounded(
        rounded(f64::from(value) / divisor) * x87_m32(e.mem.u32(scale.wrapping_add(axis * 4))),
    );
    let shifted = rounded(scaled + x87_m32(e.mem.u32(offset.wrapping_add(axis * 4))));
    x87_load32(store_float(shifted))
}
const BOUND_DIVISOR: u32 = 0x0102_17d0;
const LANE_FACTOR: u32 = 0x011b_3810;
fn tree_vectors(e: &mut Engine, tree: u32, frame: u32) {
    for index in 0..4 {
        let bits = e.mem.u32(tree + 0x30 + index * 4);
        e.mem.set_u32(frame + index * 4, bits);
    }
    for index in 0..4 {
        let difference = e.mem.f32(tree + 0x40 + index * 4) - e.mem.f32(tree + 0x30 + index * 4);
        e.mem.set_f32(frame + 0x10 + index * 4, difference);
    }
}
fn stack_words(e: &Engine, tree: u32) -> u32 {
    let words = e.mem.i32(tree + 0xc);
    if words > 0 {
        words as u32
    } else {
        0x80
    }
}
fn profile_record(e: &mut Engine, label: u32) -> Option<u32> {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor >= e.mem.u32(stream + 0xc) {
        return None;
    }
    let stamp = time_stamp_low();
    e.mem.set_u32(cursor, label);
    e.mem.set_u32(cursor + 4, stamp);
    e.mem.set_u32(stream + 4, cursor + 12);
    Some(stamp)
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d1b1d0
pub fn sorts_the_pairs_by_unsigned_first_word(
    e: &mut Engine,
    array: Ptr,
    low: i32,
    high: i32,
    unused_4: u32,
) {
    visit_sorts_the_pairs_by_unsigned_first_word(e, array, low, high, unused_4)
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_sorts_the_pairs_by_unsigned_first_word(
    e: &mut Engine,
    array: Ptr,
    mut low: i32,
    high: i32,
    unused_4: u32,
) {
    let array = array.addr();
    loop {
        let pivot = key(e, array, low.wrapping_add(high) >> 1);
        let (mut i, mut j) = (low, high);
        loop {
            while key(e, array, i) < pivot {
                i = i.wrapping_add(1);
            }
            while pivot < key(e, array, j) {
                j = j.wrapping_sub(1);
            }
            if j < i {
                break;
            }
            if j != i {
                let at = |index: i32| array.wrapping_add((index as u32).wrapping_mul(8));
                let (from, to) = (at(i), at(j));
                let (a0, a1) = (e.mem.u32(to), e.mem.u32(to + 4));
                let (b0, b1) = (e.mem.u32(from), e.mem.u32(from + 4));
                e.mem.set_u32(to, b0);
                e.mem.set_u32(to + 4, b1);
                e.mem.set_u32(from, a0);
                e.mem.set_u32(from + 4, a1);
            }
            j = j.wrapping_sub(1);
            i = i.wrapping_add(1);
            if i > j {
                break;
            }
        }
        if low < j {
            visit_sorts_the_pairs_by_unsigned_first_word(e, Ptr::new(array), low, j, unused_4);
        }
        if i < high {
            low = i;
        } else {
            return;
        }
    }
}

// Typed from 00d1b290
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn grows_a_full_array(
    e: &mut Engine,
    context: u32,
    node: u32,
    leaves: u32,
    scale: u32,
    offset: u32,
    query: u32,
    out: u32,
) {
    visit_grows_a_full_array(e, context, node, leaves, scale, offset, query, out)
}

#[allow(clippy::too_many_arguments)] // The recursive step carries the same inputs.
#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_grows_a_full_array(
    e: &mut Engine,
    context: u32,
    node: u32,
    leaves: u32,
    scale: u32,
    offset: u32,
    query: u32,
    out: u32,
) {
    let mut node = node;
    let mut word = e.mem.u32(node);
    let mut second = e.mem.u32(node.wrapping_add(4));
    while (word as i32) < 0 {
        let first_child = node.wrapping_add(word & 0x7fff_fffc);
        let second_child = first_child.wrapping_add(8);
        let axis = word & 3;
        let maximum = x87_load32(e.mem.u32(query.wrapping_add(axis * 4).wrapping_add(0x10)));
        let low_bound = split_bound(e, second & 0xffff, scale, offset, axis);
        if low_bound > maximum {
            node = first_child;
        } else {
            let minimum = x87_load32(e.mem.u32(query.wrapping_add(axis * 4)));
            let high_bound = split_bound(e, second >> 16, scale, offset, axis);
            if high_bound < minimum {
                node = second_child;
            } else {
                visit_grows_a_full_array(
                    e,
                    context,
                    first_child,
                    leaves,
                    scale,
                    offset,
                    query,
                    out,
                );
                node = second_child;
            }
        }
        word = e.mem.u32(node);
        second = e.mem.u32(node.wrapping_add(4));
    }
    if word == 0x7fff_ffff || (second as i32) <= 0 {
        return;
    }
    let fill = f32::from_bits(x87_quiet_bits(e.mem.u32(FILL_FLOAT)));
    let mut end = leaves
        .wrapping_add((word & 0x7fff_ffff) << 4)
        .wrapping_add(0xe);
    for _ in 0..second {
        let key = leaf_key(e, end);
        if leaf_overlaps(e, query, scale, offset, end, fill) {
            push_key(e, out, key);
        }
        end = end.wrapping_add(0x10);
    }
}

// Typed from 00d1b4d0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn gives_hits_to_the_callback_until_it_answers_nonzero(
    e: &mut Engine,
    node: u32,
    leaves: u32,
    scale: u32,
    offset: u32,
    query: u32,
    stack_words: u32,
    out: u32,
    callback: u32,
    cursor: u32,
    limit: u32,
) -> u32 {
    let mut current = node;
    let mut word = e.mem.u32(node);
    let mut second = e.mem.u32(node.wrapping_add(4));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let arena_start = e.mem.u32(router);
    let fill = f32::from_bits(x87_quiet_bits(e.mem.u32(FILL_FLOAT)));
    let bump = (stack_words.wrapping_mul(4).wrapping_add(0x7f)) & 0xffff_ff80;
    let mut stack_top = arena_start;
    e.mem.set_u32(router, bump.wrapping_add(arena_start));
    let local_query: Vec<u32> = (0..8)
        .map(|word_index| e.mem.u32(query.wrapping_add(word_index * 4)))
        .collect();
    let mut stored = 0u32;
    'walk: loop {
        while (word as i32) < 0 {
            let first_child = current.wrapping_add(word & 0x7fff_fffc);
            let axis = (word & 3) as usize;
            let second_child = first_child.wrapping_add(8);
            let maximum = x87_load32(local_query[4 + axis]);
            let low_bound = split_bound(
                e,
                second & 0xffff,
                scale,
                offset,
                u32::try_from(axis).expect("index fits in a game word"),
            );
            if low_bound > maximum {
                current = first_child;
            } else {
                let minimum = x87_load32(local_query[axis]);
                let high_bound = split_bound(
                    e,
                    second >> 16,
                    scale,
                    offset,
                    u32::try_from(axis).expect("index fits in a game word"),
                );
                if high_bound < minimum {
                    current = second_child;
                } else {
                    e.mem.set_u32(stack_top, second_child);
                    stack_top = stack_top.wrapping_add(4);
                    current = first_child;
                }
            }
            word = e.mem.u32(current);
            second = e.mem.u32(current.wrapping_add(4));
        }
        if word != 0x7fff_ffff && (second as i32) > 0 {
            let mut end = leaves
                .wrapping_add((word & 0x7fff_ffff) << 4)
                .wrapping_add(0xe);
            let mut index = 0u32;
            while (index as i32) < (second as i32) {
                let last_key = leaf_key(e, end);
                if leaf_overlaps(e, query, scale, offset, end, fill) {
                    if callback != 0 {
                        let stop = e.with_stack(4, |e, flag| {
                            let answer = e.vcall(callback, 4, &args![flag, last_key]).u32();
                            e.mem.u8(answer) != 0
                        });
                        if stop {
                            break 'walk;
                        }
                    } else if out != 0 {
                        push_key(e, out, last_key);
                    } else if cursor != 0 {
                        let slot = e.mem.u32(cursor);
                        e.mem.set_u32(slot, last_key);
                        e.mem.set_u32(cursor, slot.wrapping_add(4));
                        stored = stored.wrapping_add(1);
                        if (stored as i32) >= (limit as i32) {
                            break 'walk;
                        }
                    }
                }
                index = index.wrapping_add(1);
                end = end.wrapping_add(0x10);
            }
        }
        if stack_top == arena_start {
            break;
        }
        stack_top = stack_top.wrapping_sub(4);
        current = e.mem.u32(stack_top);
        word = e.mem.u32(current);
        second = e.mem.u32(current.wrapping_add(4));
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, arena_start);
    // 00d1b7e0..00d1b7e4: `POP EDI; POP ESI; MOV EAX,[ESP+0x20]` reads the body's [ESP+0x28],
    // the stored-key counter (00d1b52f, 00d1b78a..00d1b792), not the key at [ESP+0x20].
    stored
}

// Typed from 00d1b7f0
pub fn queries_with_the_trees_vectors(e: &mut Engine, tree: u32, query: u32, out: u32) {
    e.with_stack(0x20, |e, frame| {
        let f = frame.addr();
        tree_vectors(e, tree, f);
        let root = e.mem.u32(tree);
        let leaves = e.mem.u32(tree + 0x1c);
        typed_call!(FAMILY,0x00d1_b290, crate::havok::link_ops::support_92_sorts_the_pairs_by_unsigned_first_word::grows_a_full_array(e, root, root, leaves, f + 0x10, f, query, out));
    });
}

// Typed from 00d1b850
pub fn queries_between_two_profiling_records(e: &mut Engine, tree: u32, query: u32, out: u32) {
    profile_record(e, 0x010c_d648);
    e.with_stack(0x20, |e, frame| {
        let f = frame.addr();
        tree_vectors(e, tree, f);
        let root = e.mem.u32(tree);
        let leaves = e.mem.u32(tree + 0x1c);
        let words = stack_words(e, tree);
        typed_call!(FAMILY,0x00d1_b4d0, crate::havok::link_ops::support_92_sorts_the_pairs_by_unsigned_first_word::gives_hits_to_the_callback_until_it_answers_nonzero(e, root, leaves, f + 0x10, f, query, words, out, 0, 0, 0));
    });
    profile_record(e, 0x010c_41f8);
}

// Typed from 00d1b930
pub fn queries_into_the_cursor(
    e: &mut Engine,
    tree: u32,
    query: u32,
    cursor: u32,
    limit: u32,
) -> u32 {
    // 00d1b997..00d1b9a3: `CALL 00d1b4d0; ADD ESP,0x28; POP ESI; MOV ESP,EBP; POP EBP; RET`.
    e.with_stack(0x20, |e, frame| {
        let f = frame.addr();
        tree_vectors(e, tree, f);
        let root = e.mem.u32(tree);
        let leaves = e.mem.u32(tree + 0x1c);
        let words = stack_words(e, tree);
        typed_call!(FAMILY,0x00d1_b4d0, crate::havok::link_ops::support_92_sorts_the_pairs_by_unsigned_first_word::gives_hits_to_the_callback_until_it_answers_nonzero(e, root, leaves, f + 0x10, f, query, words, 0, 0, cursor, limit))
    })
}

// Typed from 00d1b9b0
pub fn queries_through_the_callback_between_two_records(
    e: &mut Engine,
    tree: u32,
    query: u32,
    callback: u32,
) {
    profile_record(e, 0x010c_d648);
    e.with_stack(0x20, |e, frame| {
        let f = frame.addr();
        tree_vectors(e, tree, f);
        let root = e.mem.u32(tree);
        let leaves = e.mem.u32(tree + 0x1c);
        let words = stack_words(e, tree);
        typed_call!(FAMILY,0x00d1_b4d0, crate::havok::link_ops::support_92_sorts_the_pairs_by_unsigned_first_word::gives_hits_to_the_callback_until_it_answers_nonzero(e, root, leaves, f + 0x10, f, query, words, 0, callback, 0, 0));
    });
    profile_record(e, 0x010c_41f8);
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
