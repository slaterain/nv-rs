use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LEAF_WIDE: u32 = 0x8000_0000;
const NONE_WIDE: u32 = 0x7fff_ffff;
pub(in crate::havok) fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn all_three_le(a: Vec4, b: Vec4) -> bool {
    (0..3).all(|lane| a[lane] <= b[lane])
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
pub(in crate::havok) fn max_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] > src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
pub(in crate::havok) fn min_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] < src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn nearer_child_sign(d0: Vec4, d1: Vec4) -> u32 {
    let diff = sub_ps(d1, d0);
    sign_bit(diff[2] + (diff[1] + diff[0]))
}
fn node_wide(e: &mut Engine, manager: u32, index: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00d9_a4c0,
        crate::havok::scalar::triangle_record_address(e, Ptr::new(manager), index)
    )
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
type Vec4 = [f32; 4];
fn sign_bit(value: f32) -> u32 {
    value.to_bits() >> 31
}
const LEAF_NARROW: u16 = 0x8000;
const NONE_NARROW: u16 = 0x7fff;
fn narrow_bounds(e: &Engine, node: u32) -> [u16; 6] {
    std::array::from_fn(|word| {
        e.mem
            .u16(node + 2 * u32::try_from(word).expect("index fits in a game word"))
    })
}
fn narrow_centre(e: &Engine, bounds: [u16; 6]) -> Vec4 {
    let zero = e.mem.f32(FLOAT_ZERO);
    let half = e.mem.f32(FLOAT_HALF);
    let low = [
        f32::from(bounds[3]),
        f32::from(bounds[4]),
        f32::from(bounds[5]),
        zero,
    ];
    let high = [
        f32::from(bounds[0]),
        f32::from(bounds[1]),
        f32::from(bounds[2]),
        zero,
    ];
    mul_ps(add_ps(low, high), [half; 4])
}
fn node_narrow(e: &mut Engine, manager: u32, index: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00d9_a4d0,
        crate::havok::scalar::packed_record_address(e, Ptr::new(manager), index)
    )
}
fn union_words(a: [u16; 6], b: [u16; 6]) -> [u16; 6] {
    std::array::from_fn(|word| {
        if word < 3 {
            a[word].max(b[word])
        } else {
            a[word].min(b[word])
        }
    })
}
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_ZERO: u32 = 0x0101_1d78;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn reserve_at_least(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let alloc = allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let new_capacity = capacity.wrapping_mul(2).max(wanted);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(alloc),
                Ptr::new(array),
                new_capacity,
                element_size as i32
            )
        );
    }
}
fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let alloc = allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            alloc,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
const WIDE_TREE_VTABLE: u32 = 0x010d_40a4;
const NARROW_TREE_VTABLE: u32 = 0x010d_40ac;
fn grid_words(e: &Engine, tree: u32, min: Vec4, max: Vec4) -> [u16; 6] {
    let offset_min = load_vec(e, tree + 0x40);
    let offset_max = load_vec(e, tree + 0x50);
    let scale = load_vec(e, tree + 0x60);
    let limit = load_vec(e, CLAMP_LIMIT);
    let floor = load_vec(e, ZERO_VECTOR);
    let low = max_ps(min_ps(mul_ps(add_ps(offset_min, min), scale), limit), floor);
    let high = max_ps(min_ps(mul_ps(add_ps(max, offset_max), scale), limit), floor);
    [
        quantise(high[0]),
        quantise(high[1]),
        quantise(high[2]),
        quantise(low[0]),
        quantise(low[1]),
        quantise(low[2]),
    ]
}
const CLAMP_LIMIT: u32 = 0x011b_6d70;
const ZERO_VECTOR: u32 = 0x0126_7e30;
fn quantise(lane: f32) -> u16 {
    let rounded = engine_core::x87::fistp(f64::from(lane));
    let bytes = (rounded >> 15).to_le_bytes();
    u16::from_le_bytes([bytes[0], bytes[1]])
}
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn build_tree(
    e: &mut Engine,
    kind: Primitives,
    tree: u32,
    sources: (u32, u32),
    count: i32,
    root_node: u32,
    out_indices: u32,
    reuse: bool,
) {
    let (aabbs, _) = sources;
    e.with_stack(BUILD_FRAME, |e, frame| {
        let f = frame.addr();
        let index_header = f + INDEX_HEADER;
        let work_header = f + WORK_HEADER;
        e.mem.set_u32(index_header, 0);
        e.mem.set_u32(index_header + 4, 0);
        e.mem.set_u32(index_header + 8, 0x8000_0000);
        reserve_at_least(e, index_header, count, kind.index_size());
        e.mem.set_u32(index_header + 4, count as u32);
        if count > 0 {
            for position in 0..count as u32 {
                let data = e.mem.u32(index_header);
                kind.write_index(e, data, position, position);
            }
        }
        let mut centre_box = (
            [e.mem.f32(BOUNDS_START_MIN); 4],
            [e.mem.f32(BOUNDS_START_MAX); 4],
        );
        if count > 0 {
            for position in 0..count as u32 {
                let centroid = primitive_centroid(e, kind, aabbs, position);
                grow(&mut centre_box, centroid);
            }
        }
        e.mem.set_u32(work_header, f + WORK_INLINE);
        e.mem.set_u32(work_header + 8, 0x8000_0040);
        let first_item = f + WORK_INLINE;
        store_vec(e, first_item, centre_box.0);
        store_vec(e, first_item + 0x10, centre_box.1);
        kind.set_item_start(e, first_item, 0);
        e.mem.set_u32(first_item + 0x24, count as u32);
        e.mem.set_u32(first_item + 0x28, root_node);
        e.mem.set_u32(work_header + 4, 1);
        let slot = f + NODE_INDEX_SLOT;
        let item = f + CURRENT_ITEM;
        let counts = f + GROUP_COUNTS;
        loop {
            let size = e.mem.u32(work_header + 4);
            if size == 0 {
                break;
            }
            let data = e.mem.u32(work_header);
            let top = data
                .wrapping_add(size.wrapping_mul(0x30))
                .wrapping_sub(0x30);
            copy_words(e, top, item, 12);
            e.mem.set_u32(work_header + 4, size.wrapping_sub(1));
            let item_count = e.mem.i32(item + 0x24);
            let node = e.mem.u32(item + 0x28);
            let start = kind.item_start(e, item);
            if item_count <= 2 {
                for which in 0..2u32 {
                    let data = e.mem.u32(index_header);
                    let leaf = kind.read_index(e, data, start.wrapping_add(which));
                    let index = place_leaf(e, kind, tree, sources, out_indices, reuse, slot, leaf);
                    kind.set_child(e, node, which, index);
                }
            } else {
                let out1 = f + GROUP_BOXES;
                let out2 = out1 + 0x20;
                partition_primitives(
                    e,
                    kind,
                    item,
                    aabbs,
                    index_header,
                    start as i32,
                    item_count,
                    (out1, out2),
                    (counts, counts + 4),
                );
                let first_count = e.mem.i32(counts);
                let mut running = 0u32;
                for which in 0..2u32 {
                    let group_count = e.mem.i32(counts + 4 * which);
                    let child = f + CHILD_ITEMS + 0x30 * which;
                    let index = if group_count > 1 {
                        let (child_node, child_index) = kind.new_node(e, tree, slot);
                        copy_words(e, out1 + 0x20 * which, child, 8);
                        let child_start = (which as i32)
                            .wrapping_mul(first_count)
                            .wrapping_add(start as i32);
                        kind.set_item_start(e, child, child_start as u32);
                        e.mem.set_u32(child + 0x24, group_count as u32);
                        e.mem.set_u32(child + 0x28, child_node);
                        child_index
                    } else {
                        let data = e.mem.u32(index_header);
                        let position = start.wrapping_add(running);
                        let leaf = kind.read_index(e, data, position);
                        place_leaf(e, kind, tree, sources, out_indices, reuse, slot, leaf)
                    };
                    kind.set_child(e, node, which, index);
                    running = running.wrapping_add(first_count as u32);
                }
                for which in (0..2u32).rev() {
                    if e.mem.i32(counts + 4 * which) > 1 {
                        let alloc = allocator(e);
                        let size = e.mem.u32(work_header + 4);
                        if size == e.mem.u32(work_header + 8) & CAPACITY_MASK {
                            typed_call!(
                                FAMILY,
                                0x00c9_0940,
                                crate::havok::world::reserve_more(
                                    e,
                                    Ptr::new(alloc),
                                    Ptr::new(work_header),
                                    0x30u32 as i32
                                )
                            );
                        }
                        let size = e.mem.u32(work_header + 4);
                        let data = e.mem.u32(work_header);
                        let target = data.wrapping_add(size.wrapping_mul(0x30));

                        if target != 0 {
                            copy_words(e, f + CHILD_ITEMS + 0x30 * which, target, 12);
                        }
                        e.mem.set_u32(work_header + 4, size.wrapping_add(1));
                    }
                }
            }
        }
        release_array(e, work_header, 0x30);
        release_array(e, index_header, kind.index_size());
    });
}
const BOUNDS_START_MAX: u32 = 0x0104_e148;
const BOUNDS_START_MIN: u32 = 0x0104_da48;
const BUILD_FRAME: u32 = WORK_INLINE + 0x40 * 0x30;
const CHILD_ITEMS: u32 = 0xb0;
const CURRENT_ITEM: u32 = 0x40;
const GROUP_BOXES: u32 = 0x70;
const GROUP_COUNTS: u32 = 0x20;
const INDEX_HEADER: u32 = 0x00;
const NODE_INDEX_SLOT: u32 = 0x30;
const WORK_HEADER: u32 = 0x10;
const WORK_INLINE: u32 = 0x110;
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}
fn grow(bounds: &mut (Vec4, Vec4), centroid: Vec4) {
    bounds.0 = min_ps(bounds.0, centroid);
    bounds.1 = max_ps(bounds.1, centroid);
}
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
pub(in crate::havok) fn partition_primitives(
    e: &mut Engine,
    kind: Primitives,
    bounds: u32,
    aabbs: u32,
    indices: u32,
    start: i32,
    count: i32,
    outputs: (u32, u32),
    counts: (u32, u32),
) {
    let (out1, out2) = outputs;
    let (out_count1, out_count2) = counts;
    let start = match kind {
        Primitives::Wide => start,
        Primitives::Narrow => i32::from(u16::from_le_bytes([
            start.to_le_bytes()[0],
            start.to_le_bytes()[1],
        ])),
    };
    let low = [e.mem.f32(BOUNDS_START_MIN); 4];
    let high = [e.mem.f32(BOUNDS_START_MAX); 4];
    for out in [out1, out2] {
        store_vec(e, out, low);
        store_vec(e, out + 0x10, high);
    }
    let box_min = load_vec(e, bounds);
    let box_max = load_vec(e, bounds + 0x10);
    let sums = add_ps(box_min, box_max);
    let span = sub_ps(box_max, box_min);
    let mask: [u32; 4] = std::array::from_fn(|lane| {
        e.mem
            .u32(ABS_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"))
    });
    let extent: Vec4 =
        std::array::from_fn(|lane| f32::from_bits(span[lane].to_bits() & mask[lane]));
    let axis = if extent[1] > extent[0] {
        if extent[2] > extent[1] {
            2
        } else {
            1
        }
    } else if extent[2] > extent[0] {
        2
    } else {
        0
    };
    let centre = crate::native::to_float(f64::from(sums[axis]) * e.mem.f64(DOUBLE_HALF));
    let tolerance = e.mem.f32(SPLIT_TOLERANCE);
    let upper_gap = crate::native::to_float(f64::from(box_max[axis]) - f64::from(centre));
    let lower_gap = crate::native::to_float(f64::from(centre) - f64::from(box_min[axis]));
    let splits = tolerance < upper_gap && tolerance < lower_gap;
    if !splits {
        store_vec(e, out1, box_min);
        store_vec(e, out1 + 0x10, box_max);
        store_vec(e, out2, box_min);
        store_vec(e, out2 + 0x10, box_max);
        let first = count >> 1;
        e.mem.set_u32(out_count1, first as u32);
        e.mem.set_u32(out_count2, count.wrapping_sub(first) as u32);
        return;
    }
    let mut first_box = (low, high);
    let mut second_box = (low, high);
    let mut left = start;
    let mut right = start.wrapping_add(count).wrapping_sub(1);
    loop {
        loop {
            let base = e.mem.u32(indices);
            let index = kind.read_index(e, base, left as u32);
            let centroid = primitive_centroid(e, kind, aabbs, index);
            let stays = matches!(
                centroid[axis].partial_cmp(&centre),
                Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
            );
            if !stays {
                break;
            }
            grow(&mut first_box, centroid);
            left = left.wrapping_add(1);
        }

        loop {
            let base = e.mem.u32(indices);
            let index = kind.read_index(e, base, right as u32);
            let centroid = primitive_centroid(e, kind, aabbs, index);
            let stays = matches!(
                centroid[axis].partial_cmp(&centre),
                Some(std::cmp::Ordering::Greater)
            );
            if !stays {
                break;
            }
            grow(&mut second_box, centroid);
            right = right.wrapping_sub(1);
        }
        if left >= right {
            break;
        }
        let base = e.mem.u32(indices);
        let left_index = kind.read_index(e, base, left as u32);
        let right_index = kind.read_index(e, base, right as u32);
        kind.write_index(e, base, left as u32, right_index);
        kind.write_index(e, base, right as u32, left_index);
        let base = e.mem.u32(indices);
        let now_left = kind.read_index(e, base, left as u32);
        let now_right = kind.read_index(e, base, right as u32);
        let left_centroid = primitive_centroid(e, kind, aabbs, now_left);
        let right_centroid = primitive_centroid(e, kind, aabbs, now_right);
        grow(&mut first_box, left_centroid);
        grow(&mut second_box, right_centroid);
        right = right.wrapping_sub(1);
        left = left.wrapping_add(1);
        if left > right {
            break;
        }
    }
    store_vec(e, out1, first_box.0);
    store_vec(e, out1 + 0x10, first_box.1);
    store_vec(e, out2, second_box.0);
    store_vec(e, out2 + 0x10, second_box.1);
    let first = left.wrapping_sub(start);
    e.mem.set_u32(out_count1, first as u32);
    e.mem.set_u32(out_count2, count.wrapping_sub(first) as u32);
}
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn place_leaf(
    e: &mut Engine,
    kind: Primitives,
    tree: u32,
    sources: (u32, u32),
    out_indices: u32,
    reuse: bool,
    slot: u32,
    leaf: u32,
) -> u32 {
    let (aabbs, userdata) = sources;
    let (node, index) = if reuse {
        let data = e.mem.u32(out_indices);
        let index = kind.read_index(e, data, leaf);
        (kind.node_at(e, tree, index), index)
    } else {
        kind.new_node(e, tree, slot)
    };
    let data = e.mem.u32(out_indices);
    kind.write_index(e, data, leaf, index);
    let data_word = e.mem.u32(userdata.wrapping_add(leaf.wrapping_mul(4)));
    match kind {
        Primitives::Wide => {
            let from = aabbs.wrapping_add(leaf << 5);
            copy_words(e, from, node, 8);
            let flags = e.mem.u32(node + 0x28);
            e.mem.set_u32(node + 0x28, flags | LEAF_WIDE);
            e.mem.set_u32(node + 0x20, data_word);
        }
        Primitives::Narrow => {
            let from = aabbs.wrapping_add(leaf.wrapping_mul(0xc));
            copy_words(e, from, node, 3);
            e.mem.set_u32(node + 0xc, data_word);
            let flags = e.mem.u16(node + 0x10);
            e.mem.set_u16(node + 0x10, flags | LEAF_NARROW);
        }
    }
    index
}
fn primitive_centroid(e: &Engine, kind: Primitives, aabbs: u32, index: u32) -> Vec4 {
    match kind {
        Primitives::Wide => {
            let at = aabbs.wrapping_add(index << 5);
            let half = e.mem.f32(FLOAT_HALF);
            let sum = add_ps(load_vec(e, at + 0x10), load_vec(e, at));
            mul_ps([half; 4], sum)
        }
        Primitives::Narrow => {
            let at = aabbs.wrapping_add(index.wrapping_mul(0xc));
            narrow_centre(e, narrow_bounds(e, at))
        }
    }
}
const ABS_MASK: u32 = 0x0101_7d10;
const DOUBLE_HALF: u32 = 0x0101_1588;
const SPLIT_TOLERANCE: u32 = 0x010d_409c;
// Typed from 00d9afe0
pub fn wide_leaf_joins_a_root_leaf_under_a_new_root(
    e: &mut Engine,
    this: Ptr,
    root: u32,
    leaf: u32,
    new_node: u32,
) {
    let me = this.addr();
    let manager = me + 0x1c;
    let leaf_node = node_wide(e, manager, leaf);
    let joint = node_wide(e, manager, new_node);
    let leaf_min = load_vec(e, leaf_node);
    let leaf_max = load_vec(e, leaf_node + 0x10);
    let sum = add_ps(leaf_min, leaf_max);
    let mut current_index = root;
    let mut current = node_wide(e, manager, root);
    let mut direction = 0u32;
    while e.mem.u32(current + 0x28) & LEAF_WIDE == 0 {
        let first_index = e.mem.u32(current + 0x20);
        let first = node_wide(e, manager, first_index);
        let second_index = e.mem.u32(current + 0x24);
        let second = node_wide(e, manager, second_index);
        let first_offset = sub_ps(add_ps(load_vec(e, first + 0x10), load_vec(e, first)), sum);
        let second_offset = sub_ps(add_ps(load_vec(e, second + 0x10), load_vec(e, second)), sum);
        let d0 = mul_ps(first_offset, first_offset);
        let d1 = mul_ps(second_offset, second_offset);
        direction = !nearer_child_sign(d0, d1) & 1;
        current_index = e.mem.u32(current + 0x20 + direction * 4);
        current = node_wide(e, manager, current_index);
    }
    let parent_index = e.mem.u32(current + 0x28) & 0x7fff_ffff;
    let parent = if parent_index != NONE_WIDE {
        node_wide(e, manager, parent_index)
    } else {
        0
    };
    let union_min = min_ps(load_vec(e, leaf_node), load_vec(e, current));
    store_vec(e, joint, union_min);
    let union_max = max_ps(load_vec(e, leaf_node + 0x10), load_vec(e, current + 0x10));
    store_vec(e, joint + 0x10, union_max);
    e.mem.set_u32(joint + 0x20, current_index);
    e.mem.set_u32(joint + 0x24, leaf);
    let flags = e.mem.u32(current + 0x28) & LEAF_WIDE;
    e.mem.set_u32(current + 0x28, flags | new_node);
    let flags = e.mem.u32(leaf_node + 0x28) & LEAF_WIDE;
    e.mem.set_u32(leaf_node + 0x28, flags | new_node);
    let old_next = e.mem.u32(current + 0x2c);
    e.mem.set_u32(current + 0x2c, leaf);
    e.mem.set_u32(leaf_node + 0x2c, old_next);
    e.mem.set_u32(joint + 0x2c, old_next);
    if parent == 0 {
        e.mem.set_u32(me + 0x10, joint);
        let flags = e.mem.u32(joint + 0x28);
        e.mem.set_u32(joint + 0x28, flags | NONE_WIDE);
        e.mem.set_u32(me + 0x14, new_node);
        return;
    }
    e.mem.set_u32(parent + 0x20 + direction * 4, new_node);
    let flags = e.mem.u32(joint + 0x28) & LEAF_WIDE;
    e.mem.set_u32(joint + 0x28, flags | parent_index);
    if direction == 1 {
        let first_index = e.mem.u32(parent + 0x20);
        let mut walker = node_wide(e, manager, first_index);
        e.mem.set_u32(walker + 0x2c, new_node);
        while e.mem.u32(walker + 0x28) & LEAF_WIDE == 0 {
            let next_index = e.mem.u32(walker + 0x24);
            walker = node_wide(e, manager, next_index);
            e.mem.set_u32(walker + 0x2c, new_node);
        }
    }
    let mut ancestor = parent;
    loop {
        let ancestor_min = load_vec(e, ancestor);
        let ancestor_max = load_vec(e, ancestor + 0x10);
        let contained =
            all_three_le(ancestor_min, leaf_min) && all_three_le(leaf_max, ancestor_max);
        if contained {
            break;
        }
        store_vec(e, ancestor, min_ps(ancestor_min, leaf_min));
        store_vec(e, ancestor + 0x10, max_ps(ancestor_max, leaf_max));
        let up = e.mem.u32(ancestor + 0x28) & 0x7fff_ffff;
        if up == NONE_WIDE {
            break;
        }
        ancestor = node_wide(e, manager, up);
        if ancestor == 0 {
            break;
        }
    }
}

// Typed from 00d9b240
pub fn wide_remove_leaf_replaces_the_parent_by_the_sibling(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    parent_out: Ptr,
) -> u32 {
    let me = this.addr();
    let manager = me + 0x1c;
    let node = node_wide(e, manager, index);
    let parent_index = e.mem.u32(node + 0x28) & 0x7fff_ffff;
    let parent = if parent_index != NONE_WIDE {
        node_wide(e, manager, parent_index)
    } else {
        0
    };
    let grand_index = e.mem.u32(parent + 0x28) & 0x7fff_ffff;
    let grand = if grand_index != NONE_WIDE {
        node_wide(e, manager, grand_index)
    } else {
        0
    };
    let first_index = e.mem.u32(parent + 0x20);
    let first = node_wide(e, manager, first_index);
    let second_index = e.mem.u32(parent + 0x24);
    let second = node_wide(e, manager, second_index);
    let sibling = first ^ second ^ node;
    let sibling_index = first_index ^ second_index ^ index;
    e.mem.set_u32(parent_out.addr(), parent_index);
    let answer = if grand == 0 {
        e.mem.set_u32(me + 0x10, sibling);
        let flags = e.mem.u32(sibling + 0x28);
        e.mem.set_u32(sibling + 0x28, flags | NONE_WIDE);
        e.mem.set_u32(me + 0x14, sibling_index);
        e.mem.u32(me + 0x10)
    } else {
        let right_index = e.mem.u32(grand + 0x24);
        let right = node_wide(e, manager, right_index);
        let slot = u32::from(right == parent);
        e.mem.set_u32(grand + 0x20 + slot * 4, sibling_index);
        let flags = e.mem.u32(sibling + 0x28) & LEAF_WIDE;
        e.mem.set_u32(sibling + 0x28, flags | grand_index);
        let mut found = e.mem.u32(me + 0x10);
        if slot == 1 {
            let left_index = e.mem.u32(grand + 0x20);
            let mut walker = node_wide(e, manager, left_index);
            let is_leaf = e.mem.u32(walker + 0x28) & LEAF_WIDE != 0;
            e.mem.set_u32(walker + 0x2c, sibling_index);
            if !is_leaf {
                loop {
                    let next_index = e.mem.u32(walker + 0x24);
                    walker = node_wide(e, manager, next_index);
                    e.mem.set_u32(walker + 0x2c, sibling_index);
                    if e.mem.u32(walker + 0x28) & LEAF_WIDE != 0 {
                        break;
                    }
                }
            }
        }
        let mut ancestor = grand;
        loop {
            let right_index = e.mem.u32(ancestor + 0x24);
            let right = node_wide(e, manager, right_index);
            let left_index = e.mem.u32(ancestor + 0x20);
            let left = node_wide(e, manager, left_index);
            let new_min = min_ps(load_vec(e, left), load_vec(e, right));
            let new_max = max_ps(load_vec(e, left + 0x10), load_vec(e, right + 0x10));
            let old_max = load_vec(e, ancestor + 0x10);
            if (0..3).all(|lane| old_max[lane] == new_max[lane]) {
                found = ancestor;
                break;
            }
            store_vec(e, ancestor, new_min);
            store_vec(e, ancestor + 0x10, new_max);
            let up = e.mem.u32(ancestor + 0x28) & 0x7fff_ffff;
            if up == NONE_WIDE {
                break;
            }
            ancestor = node_wide(e, manager, up);
            if ancestor == 0 {
                break;
            }
        }
        found
    };
    let left_index = e.mem.u32(parent + 0x20);
    let left = node_wide(e, manager, left_index);
    if left == sibling {
        let is_leaf = e.mem.u32(sibling + 0x28) & LEAF_WIDE != 0;
        let next = e.mem.u32(parent + 0x2c);
        e.mem.set_u32(sibling + 0x2c, next);
        if !is_leaf {
            let mut walker = sibling;
            loop {
                let next_index = e.mem.u32(walker + 0x24);
                walker = node_wide(e, manager, next_index);
                e.mem.set_u32(walker + 0x2c, next);
                if e.mem.u32(walker + 0x28) & LEAF_WIDE != 0 {
                    break;
                }
            }
        }
    }
    answer
}

// Typed from 00d9b580
pub fn hk_aabb_tree_aabb16_add_leaf_internal(
    e: &mut Engine,
    this: Ptr,
    root: u32,
    leaf: u32,
    new_node: u32,
) {
    let me = this.addr();
    let manager = me + 0x1c;
    let leaf_node = node_narrow(e, manager, leaf);
    let joint = node_narrow(e, manager, new_node);
    let leaf_words = narrow_bounds(e, leaf_node);
    let leaf_centre = narrow_centre(e, leaf_words);
    let new_node = u16::from_le_bytes([new_node.to_le_bytes()[0], new_node.to_le_bytes()[1]]);
    let leaf = u16::from_le_bytes([leaf.to_le_bytes()[0], leaf.to_le_bytes()[1]]);
    let mut current_index = u32::from(u16::from_le_bytes([
        root.to_le_bytes()[0],
        root.to_le_bytes()[1],
    ]));
    let mut direction = 0u32;
    let mut current = node_narrow(e, manager, root);
    while e.mem.u16(current + 0x10) & LEAF_NARROW == 0 {
        let first_index = u32::from(e.mem.u16(current + 0xc));
        let first = node_narrow(e, manager, first_index);
        let second_index = u32::from(e.mem.u16(current + 0xe));
        let second = node_narrow(e, manager, second_index);
        let first_centre = narrow_centre(e, narrow_bounds(e, first));
        let second_centre = narrow_centre(e, narrow_bounds(e, second));
        let first_offset = sub_ps(first_centre, leaf_centre);
        let second_offset = sub_ps(second_centre, leaf_centre);
        let d0 = mul_ps(first_offset, first_offset);
        let d1 = mul_ps(second_offset, second_offset);
        direction = nearer_child_sign(d0, d1);
        current_index = u32::from(e.mem.u16(current + 0xc + direction * 2));
        current = node_narrow(e, manager, current_index);
    }
    let parent_index = e.mem.u16(current + 0x10) & NONE_NARROW;
    let parent = if parent_index != NONE_NARROW {
        node_narrow(e, manager, u32::from(parent_index))
    } else {
        0
    };
    let current_words = narrow_bounds(e, current);
    let union = union_words(leaf_words, current_words);
    for (word, value) in union.into_iter().enumerate() {
        e.mem.set_u16(
            joint + 2 * u32::try_from(word).expect("index fits in a game word"),
            value,
        );
    }
    e.mem.set_u16(
        joint + 0xc,
        u16::from_le_bytes([
            current_index.to_le_bytes()[0],
            current_index.to_le_bytes()[1],
        ]),
    );
    e.mem.set_u16(joint + 0xe, leaf);
    let flags = e.mem.u16(current + 0x10) & LEAF_NARROW;
    e.mem.set_u16(current + 0x10, flags | new_node);
    let flags = e.mem.u16(leaf_node + 0x10) & LEAF_NARROW;
    e.mem.set_u16(leaf_node + 0x10, flags | new_node);
    let old_next = e.mem.u16(current + 0x12);
    e.mem.set_u16(current + 0x12, leaf);
    e.mem.set_u16(leaf_node + 0x12, old_next);
    e.mem.set_u16(joint + 0x12, old_next);
    if parent == 0 {
        e.mem.set_u32(me + 0x10, joint);
        let flags = e.mem.u16(joint + 0x10);
        e.mem.set_u16(joint + 0x10, flags | NONE_NARROW);
        e.mem.set_u16(me + 0x14, new_node);
        return;
    }
    e.mem.set_u16(parent + 0xc + direction * 2, new_node);
    let flags = e.mem.u16(joint + 0x10) & LEAF_NARROW;
    e.mem.set_u16(joint + 0x10, flags | parent_index);
    if direction == 1 {
        let first_index = u32::from(e.mem.u16(parent + 0xc));
        let mut walker = node_narrow(e, manager, first_index);
        e.mem.set_u16(walker + 0x12, new_node);
        while e.mem.u16(walker + 0x10) & LEAF_NARROW == 0 {
            let next_index = u32::from(e.mem.u16(walker + 0xe));
            walker = node_narrow(e, manager, next_index);
            e.mem.set_u16(walker + 0x12, new_node);
        }
    }
    let mut ancestor = parent;
    loop {
        let ancestor_words = narrow_bounds(e, ancestor);
        // The upper words must not be below the leaf's, the lower words not above them.
        let expand = (0..3).any(|word| {
            ancestor_words[word] < leaf_words[word]
                || leaf_words[word + 3] < ancestor_words[word + 3]
        });
        if !expand {
            return;
        }
        let merged = union_words(ancestor_words, leaf_words);
        for (word, value) in merged.into_iter().enumerate() {
            e.mem.set_u16(
                ancestor + 2 * u32::try_from(word).expect("index fits in a game word"),
                value,
            );
        }
        let up = e.mem.u16(ancestor + 0x10) & NONE_NARROW;
        if up == NONE_NARROW {
            return;
        }
        ancestor = node_narrow(e, manager, u32::from(up));
        if ancestor == 0 {
            return;
        }
    }
}

// Typed from 00d9bb50
pub fn narrow_remove_leaf_replaces_the_parent_by_the_sibling(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    parent_out: Ptr,
) -> u32 {
    let me = this.addr();
    let manager = me + 0x1c;
    let index16 = u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]);
    let node = node_narrow(e, manager, u32::from(index16));
    let parent_index = e.mem.u16(node + 0x10) & NONE_NARROW;
    let parent = if parent_index != NONE_NARROW {
        node_narrow(e, manager, u32::from(parent_index))
    } else {
        0
    };
    let grand_index = e.mem.u16(parent + 0x10) & NONE_NARROW;
    let grand = if grand_index != NONE_NARROW {
        node_narrow(e, manager, u32::from(grand_index))
    } else {
        0
    };
    let second_index = e.mem.u16(parent + 0xe);
    let first_index = e.mem.u16(parent + 0xc);
    let first = node_narrow(e, manager, u32::from(first_index));
    let second = node_narrow(e, manager, u32::from(second_index));
    let sibling_index = first_index ^ second_index ^ index16;
    let sibling = first ^ second ^ node;
    e.mem.set_u16(parent_out.addr(), parent_index);
    let answer = if grand == 0 {
        e.mem.set_u32(me + 0x10, sibling);
        let flags = e.mem.u16(sibling + 0x10);
        e.mem.set_u16(sibling + 0x10, flags | NONE_NARROW);
        let root = e.mem.u32(me + 0x10);
        e.mem.set_u16(me + 0x14, sibling_index);
        root
    } else {
        let right_index = u32::from(e.mem.u16(grand + 0xe));
        let right = node_narrow(e, manager, right_index);
        let slot = u32::from(right == parent);
        e.mem.set_u16(grand + 0xc + slot * 2, sibling_index);
        let flags = e.mem.u16(sibling + 0x10) & LEAF_NARROW;
        e.mem.set_u16(sibling + 0x10, flags | grand_index);
        let mut found = e.mem.u32(me + 0x10);
        if slot == 1 {
            let left_index = u32::from(e.mem.u16(grand + 0xc));
            let mut walker = node_narrow(e, manager, left_index);
            e.mem.set_u16(walker + 0x12, sibling_index);
            while e.mem.u16(walker + 0x10) & LEAF_NARROW == 0 {
                let next_index = u32::from(e.mem.u16(walker + 0xe));
                walker = node_narrow(e, manager, next_index);
                e.mem.set_u16(walker + 0x12, sibling_index);
            }
        }
        let mut ancestor = grand;
        loop {
            let second_index = u32::from(e.mem.u16(ancestor + 0xe));
            let second = node_narrow(e, manager, second_index);
            let first_index = u32::from(e.mem.u16(ancestor + 0xc));
            let first = node_narrow(e, manager, first_index);
            let first_words = narrow_bounds(e, first);
            let second_words = narrow_bounds(e, second);
            let fitted = union_words(first_words, second_words);
            if narrow_bounds(e, ancestor) == fitted {
                found = ancestor;
                break;
            }
            for (word, value) in fitted.into_iter().enumerate() {
                e.mem.set_u16(
                    ancestor + 2 * u32::try_from(word).expect("index fits in a game word"),
                    value,
                );
            }
            let up = e.mem.u16(ancestor + 0x10) & NONE_NARROW;
            if up == NONE_NARROW {
                break;
            }
            ancestor = node_narrow(e, manager, u32::from(up));
            if ancestor == 0 {
                break;
            }
        }
        found
    };
    let left_index = u32::from(e.mem.u16(parent + 0xc));
    let left = node_narrow(e, manager, left_index);
    if left == sibling {
        let next = e.mem.u16(parent + 0x12);
        e.mem.set_u16(sibling + 0x12, next);
        let mut walker = sibling;
        while e.mem.u16(walker + 0x10) & LEAF_NARROW == 0 {
            let next_index = u32::from(e.mem.u16(walker + 0xe));
            walker = node_narrow(e, manager, next_index);
            e.mem.set_u16(walker + 0x12, next);
        }
    }
    answer
}

// Typed from 00d9be30
pub fn hk_aabb_tree_aabb_uint_clear(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    typed_call!(
        FAMILY,
        0x00d9_be20,
        crate::havok::movement_ops::hkaabbtree::manager_reset_clears_the_node_and_free_counts(
            e,
            Ptr::<()>::new(me + 0x1c)
        )
    );
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 0x14, NONE_WIDE);
    e.mem.set_u32(me + 0x18, 0);
}

// Typed from 00d9be50
pub fn set_bounds_of_the_root_leaf_only_overwrites(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    bounds: Ptr,
) {
    let me = this.addr();
    let manager = me + 0x1c;
    if e.mem.u32(me + 0x14) == index {
        let node = node_wide(e, manager, index);
        let max = load_vec(e, bounds.addr() + 0x10);
        store_vec(e, node + 0x10, max);
        let min = load_vec(e, bounds.addr());
        store_vec(e, node, min);
        return;
    }
    let joint = e.with_stack(4, |e, slot| {
        typed_call!(
            FAMILY,
            0x00d9_b240,
            crate::havok::tree_ops::hkaabbtree::wide_remove_leaf_replaces_the_parent_by_the_sibling(
                e, this, index, slot
            )
        );
        e.mem.u32(slot.addr())
    });
    let node = node_wide(e, manager, index);
    let max = load_vec(e, bounds.addr() + 0x10);
    let min = load_vec(e, bounds.addr());
    store_vec(e, node, min);
    store_vec(e, node + 0x10, max);
    let root = e.mem.u32(me + 0x14);
    typed_call!(
        FAMILY,
        0x00d9_afe0,
        crate::havok::tree_ops::hkaabbtree::wide_leaf_joins_a_root_leaf_under_a_new_root(
            e, this, root, index, joint
        )
    );
}

// Typed from 00d9bed0
pub fn clear_empties_the_narrow_tree_and_keeps_the_high_word(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    typed_call!(
        FAMILY,
        0x00d9_be20,
        crate::havok::movement_ops::hkaabbtree::manager_reset_clears_the_node_and_free_counts(
            e,
            Ptr::<()>::new(me + 0x1c)
        )
    );
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u16(me + 0x14, NONE_NARROW);
    e.mem.set_u32(me + 0x18, 0);
}

// Typed from 00d9bef0
pub fn free_list_push_grows_only_when_full(e: &mut Engine, this: Ptr, value: u16) {
    let list = this.addr() + 0xc;
    let alloc = allocator(e);
    if e.mem.u32(list + 4) == e.mem.u32(list + 8) & CAPACITY_MASK {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(alloc), Ptr::new(list), 2u32 as i32)
        );
    }
    let data = e.mem.u32(list);
    let size = e.mem.u32(list + 4);
    e.mem
        .set_u16(data.wrapping_add(size.wrapping_mul(2)), value);
    e.mem.set_u32(list + 4, size.wrapping_add(1));
}

// Typed from 00d9bf30
pub fn hk_aabb_tree_aabb16_node_manager_reserve(
    e: &mut Engine,
    this: Ptr,
    count: u32,
    root_out: Ptr,
    root_index: Ptr,
) {
    let me = this.addr();
    let old_size = e.mem.i32(me + 4);
    let count = i32::from(u16::from_le_bytes([
        count.to_le_bytes()[0],
        count.to_le_bytes()[1],
    ]));
    reserve_at_least(e, me, count, 0x14);
    let size = e.mem.u32(me + 4);
    let data = e.mem.u32(me);
    let mut node = data.wrapping_add(size.wrapping_mul(0x14));
    let mut left = count.wrapping_sub(size as i32);
    if left > 0 {
        loop {
            if node != 0 {
                e.mem.set_u16(node + 0x10, 0);
            }
            node = node.wrapping_add(0x14);
            left -= 1;
            if left == 0 {
                break;
            }
        }
    }
    e.mem.set_u32(me + 4, count as u32);
    let list = me + 0xc;
    reserve_at_least(e, list, count, 2);
    let mut index = count - 1;
    if index >= old_size {
        loop {
            let list_data = e.mem.u32(list);
            let list_size = e.mem.u32(list + 4);
            e.mem.set_u16(
                list_data.wrapping_add(list_size.wrapping_mul(2)),
                u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
            );
            e.mem.set_u32(list + 4, list_size.wrapping_add(1));
            index -= 1;
            if index < old_size {
                break;
            }
        }
    }
    let root = e.mem.u16(root_index.addr());
    if root != NONE_NARROW {
        let data = e.mem.u32(me);
        e.mem.set_u32(
            root_out.addr(),
            data.wrapping_add(u32::from(root).wrapping_mul(0x14)),
        );
    }
}

// Typed from 00d9c010
pub fn hk_aabb_tree_aabb_uint_node_manager_destruct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    release_array(e, me + 0xc, 4);
    release_array(e, me, 0x30);
}

// Typed from 00d9c090
pub fn narrow_manager_destructor_frees_words_and_nodes(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    release_array(e, me + 0xc, 2);
    release_array(e, me, 0x14);
}

// Typed from 00d9c210
pub fn hk_aabb_tree_aabb16_node_manager_push_back(
    e: &mut Engine,
    this: Ptr,
    root_out: Ptr,
    root_index: Ptr,
    node: Ptr,
) -> u32 {
    let me = this.addr();
    if e.mem.u32(me + 0x10) == 0 {
        let count = 0x80u16.wrapping_add(e.mem.u16(me + 4));
        typed_call!(
            FAMILY,
            0x00d9_bf30,
            crate::havok::tree_ops::hkaabbtree::hk_aabb_tree_aabb16_node_manager_reserve(
                e,
                this,
                u32::from(count),
                root_out,
                root_index
            )
        );
    }
    let list_size = e.mem.u32(me + 0x10);
    let list = e.mem.u32(me + 0xc);
    let index = u32::from(
        e.mem
            .u16(list.wrapping_add(list_size.wrapping_mul(2)).wrapping_sub(2)),
    );
    e.mem.set_u32(me + 0x10, list_size.wrapping_sub(1));
    let target = e.mem.u32(me).wrapping_add(index.wrapping_mul(0x14));
    for word in 0..5u32 {
        let value = e.mem.u32(node.addr() + 4 * word);
        e.mem.set_u32(target + 4 * word, value);
    }
    index
}

// Typed from 00d9c280
pub fn hk_aabb_tree_aabb16_node_manager_new_node(
    e: &mut Engine,
    this: Ptr,
    root_out: Ptr,
    root_index: Ptr,
    index_out: Ptr,
) -> u32 {
    let me = this.addr();
    if e.mem.u32(me + 0x10) == 0 {
        let count = 0x80u16.wrapping_add(e.mem.u16(me + 4));
        typed_call!(
            FAMILY,
            0x00d9_bf30,
            crate::havok::tree_ops::hkaabbtree::hk_aabb_tree_aabb16_node_manager_reserve(
                e,
                this,
                u32::from(count),
                root_out,
                root_index
            )
        );
    }
    let list = e.mem.u32(me + 0xc);
    let list_size = e.mem.u32(me + 0x10);
    let index = e
        .mem
        .u16(list.wrapping_add(list_size.wrapping_mul(2)).wrapping_sub(2));
    e.mem.set_u16(index_out.addr(), index);
    e.mem.set_u32(me + 0x10, list_size.wrapping_sub(1));
    let index = e.mem.u16(index_out.addr());
    e.mem
        .u32(me)
        .wrapping_add(u32::from(index).wrapping_mul(0x14))
}

// Typed from 00d9c2d0
pub fn free_list_push_grows_only_when_full_ov2(e: &mut Engine, this: Ptr, value: u16) {
    typed_call!(
        FAMILY,
        0x00d9_bef0,
        crate::havok::tree_ops::hkaabbtree::free_list_push_grows_only_when_full(e, this, value)
    );
}

// Typed from 00d9c2e0
pub fn hk_aabb_tree_aabb_uint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, WIDE_TREE_VTABLE);
    typed_call!(
        FAMILY,
        0x00d9_be30,
        crate::havok::tree_ops::hkaabbtree::hk_aabb_tree_aabb_uint_clear(e, this)
    );
    typed_call!(
        FAMILY,
        0x00d9_c010,
        crate::havok::tree_ops::hkaabbtree::hk_aabb_tree_aabb_uint_node_manager_destruct(
            e,
            Ptr::<()>::new(me + 0x1c)
        )
    );
    if flags & 1 != 0 {
        let alloc = allocator(e);
        e.vcall(alloc, 8, &args![this, 0x80u32]);
    }
    this
}

// Typed from 00d9c320
pub fn hk_aabb_tree_aabb16_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, NARROW_TREE_VTABLE);
    typed_call!(
        FAMILY,
        0x00d9_bed0,
        crate::havok::tree_ops::hkaabbtree::clear_empties_the_narrow_tree_and_keeps_the_high_word(
            e, this
        )
    );
    typed_call!(
        FAMILY,
        0x00d9_c090,
        crate::havok::tree_ops::hkaabbtree::narrow_manager_destructor_frees_words_and_nodes(
            e,
            Ptr::<()>::new(me + 0x1c)
        )
    );
    if flags & 1 != 0 {
        let alloc = allocator(e);
        e.vcall(alloc, 8, &args![this, 0x80u32]);
    }
    this
}

// Typed from 00d9c360
pub fn walks_leave_the_tree_alone_and_ignore_a_null_start(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    _unused_1: u32,
) {
    if node == 0 {
        return;
    }
    let manager = this.addr() + 0x1c;
    e.with_stack(0x210, |e, frame| {
        let header = frame.addr();
        e.mem.set_u32(header, header + 0x10);
        e.mem.set_u32(header + 4, 0);
        e.mem.set_u32(header + 8, 0x8000_0080);
        let mut current = node;
        loop {
            while e.mem.u32(current + 0x28) & LEAF_WIDE == 0 {
                let first_index = e.mem.u32(current + 0x20);
                current = node_wide(e, manager, first_index);
                let link = e.mem.u32(current + 0x2c);
                let next = if link == NONE_WIDE {
                    0
                } else {
                    node_wide(e, manager, link)
                };
                let alloc = allocator(e);
                if e.mem.u32(header + 4) == e.mem.u32(header + 8) & CAPACITY_MASK {
                    typed_call!(
                        FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            Ptr::new(alloc),
                            Ptr::new(header),
                            4u32 as i32
                        )
                    );
                }
                let data = e.mem.u32(header);
                let size = e.mem.u32(header + 4);
                e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), next);
                e.mem.set_u32(header + 4, size.wrapping_add(1));
            }
            let size = e.mem.u32(header + 4);
            if size == 0 {
                break;
            }
            let data = e.mem.u32(header);
            current = e
                .mem
                .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
            e.mem.set_u32(header + 4, size - 1);
        }
        release_array(e, header, 4);
    });
}

// Typed from 00d9c450
pub fn wide_manager_reserve_adds_nodes_and_refreshes_the_root(
    e: &mut Engine,
    this: Ptr,
    count: i32,
    root_out: Ptr,
    root_index: Ptr,
) {
    let me = this.addr();
    let old_size = e.mem.i32(me + 4);
    reserve_at_least(e, me, count, 0x30);
    let size = e.mem.u32(me + 4);
    let data = e.mem.u32(me);
    let mut node = size.wrapping_mul(0x30).wrapping_add(data);
    let mut left = count.wrapping_sub(size as i32);
    if left > 0 {
        loop {
            if node != 0 {
                e.mem.set_u32(node + 0x28, 0);
            }
            node = node.wrapping_add(0x30);
            left -= 1;
            if left == 0 {
                break;
            }
        }
    }
    e.mem.set_u32(me + 4, count as u32);
    let list = me + 0xc;
    reserve_at_least(e, list, count, 4);
    let mut index = count - 1;
    if index >= old_size {
        loop {
            let list_data = e.mem.u32(list);
            let list_size = e.mem.u32(list + 4);
            e.mem.set_u32(
                list_data.wrapping_add(list_size.wrapping_mul(4)),
                index as u32,
            );
            e.mem.set_u32(list + 4, list_size.wrapping_add(1));
            index -= 1;
            if index < old_size {
                break;
            }
        }
    }
    let root = e.mem.u32(root_index.addr());
    if root != NONE_WIDE {
        let data = e.mem.u32(me);
        e.mem
            .set_u32(root_out.addr(), root.wrapping_mul(0x30).wrapping_add(data));
    }
}

// Typed from 00d9c520
pub fn walks_leave_the_tree_alone_and_ignore_a_null_start_ov2(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    _unused_1: u32,
) {
    if node == 0 {
        return;
    }
    let manager = this.addr() + 0x1c;
    e.with_stack(0x210, |e, frame| {
        let header = frame.addr();
        e.mem.set_u32(header, header + 0x10);
        e.mem.set_u32(header + 4, 0);
        e.mem.set_u32(header + 8, 0x8000_0080);
        let mut current = node;
        loop {
            while e.mem.u16(current + 0x10) & LEAF_NARROW == 0 {
                let first_index = u32::from(e.mem.u16(current + 0xc));
                current = node_narrow(e, manager, first_index);
                let link = e.mem.u16(current + 0x12);
                let next = if link == NONE_NARROW {
                    0
                } else {
                    node_narrow(e, manager, u32::from(link))
                };
                let alloc = allocator(e);
                if e.mem.u32(header + 4) == e.mem.u32(header + 8) & CAPACITY_MASK {
                    typed_call!(
                        FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            Ptr::new(alloc),
                            Ptr::new(header),
                            4u32 as i32
                        )
                    );
                }
                let data = e.mem.u32(header);
                let size = e.mem.u32(header + 4);
                e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), next);
                e.mem.set_u32(header + 4, size.wrapping_add(1));
            }
            let size = e.mem.u32(header + 4);
            if size == 0 {
                break;
            }
            let data = e.mem.u32(header);
            current = e
                .mem
                .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
            e.mem.set_u32(header + 4, size - 1);
        }
        release_array(e, header, 4);
    });
}

// Typed from 00d9c610
pub fn hk_aabb_tree_aabb16_add(e: &mut Engine, this: Ptr, bounds: Ptr, data: u32) -> u16 {
    let me = this.addr();
    let manager = me + 0x1c;
    let min = load_vec(e, bounds.addr());
    let max = load_vec(e, bounds.addr() + 0x10);
    let words = grid_words(e, me, min, max);
    let index = e.with_stack(0x14, |e, block| {
        let at = block.addr();
        for (word, value) in words.into_iter().enumerate() {
            e.mem.set_u16(
                at + 2 * u32::try_from(word).expect("index fits in a game word"),
                value,
            );
        }
        e.mem.set_u32(at + 0xc, data);
        e.mem.set_u16(at + 0x10, LEAF_NARROW);
        u16::from_le_bytes(
            (typed_call!(
                FAMILY,
                0x00d9_c210,
                crate::havok::tree_ops::hkaabbtree::hk_aabb_tree_aabb16_node_manager_push_back(
                    e,
                    Ptr::new(manager),
                    Ptr::<()>::new(me + 0x10),
                    Ptr::<()>::new(me + 0x14),
                    block
                )
            ))
            .to_le_bytes()[..2]
                .try_into()
                .unwrap(),
        )
    });
    if e.mem.u16(me + 0x14) == NONE_NARROW {
        let node = node_narrow(e, manager, u32::from(index));
        let flags = e.mem.u16(node + 0x10);
        e.mem.set_u16(node + 0x10, flags | NONE_NARROW);
        e.mem.set_u16(node + 0x12, NONE_NARROW);
        let count = e.mem.u32(me + 0x18);
        e.mem.set_u32(me + 0x18, count.wrapping_add(1));
        e.mem.set_u32(me + 0x10, node);
        e.mem.set_u16(me + 0x14, index);
        return index;
    }
    let joint = e.with_stack(4, |e, slot| {
        typed_call!(
            FAMILY,
            0x00d9_c280,
            crate::havok::tree_ops::hkaabbtree::hk_aabb_tree_aabb16_node_manager_new_node(
                e,
                Ptr::new(manager),
                Ptr::<()>::new(me + 0x10),
                Ptr::<()>::new(me + 0x14),
                slot
            )
        );
        e.mem.u16(slot.addr())
    });
    let root = u32::from(e.mem.u16(me + 0x14));
    typed_call!(
        FAMILY,
        0x00d9_b580,
        crate::havok::tree_ops::hkaabbtree::hk_aabb_tree_aabb16_add_leaf_internal(
            e,
            this,
            root,
            u32::from(index),
            u32::from(joint)
        )
    );
    let count = e.mem.u32(me + 0x18);
    e.mem.set_u32(me + 0x18, count.wrapping_add(1));
    index
}

// Typed from 00d9c7d0
pub fn narrow_remove_empties_a_single_leaf_tree_and_frees_two_nodes_otherwise(
    e: &mut Engine,
    this: Ptr,
    index: u32,
) {
    let me = this.addr();
    let manager = Ptr::new(me + 0x1c);
    let root = e.mem.u32(me + 0x10);
    if e.mem.u16(root + 0x10) & LEAF_NARROW == 0 {
        let joint = e.with_stack(4, |e, slot| {
            typed_call!(FAMILY,0x00d9_bb50, crate::havok::tree_ops::hkaabbtree::narrow_remove_leaf_replaces_the_parent_by_the_sibling(e, this, index, slot));
            e.mem.u16(slot.addr())
        });
        typed_call!(
            FAMILY,
            0x00d9_c2d0,
            crate::havok::tree_ops::hkaabbtree::free_list_push_grows_only_when_full_ov2(
                e, manager, joint
            )
        );
        typed_call!(
            FAMILY,
            0x00d9_c2d0,
            crate::havok::tree_ops::hkaabbtree::free_list_push_grows_only_when_full_ov2(
                e,
                manager,
                u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]])
            )
        );
    } else {
        e.mem.set_u16(me + 0x14, NONE_NARROW);
        e.mem.set_u32(me + 0x10, 0);
        typed_call!(
            FAMILY,
            0x00d9_c2d0,
            crate::havok::tree_ops::hkaabbtree::free_list_push_grows_only_when_full_ov2(
                e,
                manager,
                u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]])
            )
        );
    }
    let count = e.mem.u32(me + 0x18);
    e.mem.set_u32(me + 0x18, count.wrapping_sub(1));
}

// Typed from 00d9c840
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn narrow_core_can_reuse_the_nodes_named_in_the_output_array(
    e: &mut Engine,
    this: Ptr,
    aabbs: Ptr,
    userdata: Ptr,
    count: i32,
    root_node: u32,
    out_indices: Ptr,
    reuse: bool,
) {
    build_tree(
        e,
        Primitives::Narrow,
        this.addr(),
        (aabbs.addr(), userdata.addr()),
        count,
        root_node,
        out_indices.addr(),
        reuse,
    );
}

// Typed from 00d9cd80
pub fn wide_push_back_copies_the_whole_node(
    e: &mut Engine,
    this: Ptr,
    root_out: Ptr,
    root_index: Ptr,
    node: Ptr,
) -> u32 {
    let me = this.addr();
    if e.mem.u32(me + 0x10) == 0 {
        let count = e.mem.u32(me + 4).wrapping_add(0x80);
        typed_call!(FAMILY,0x00d9_c450, crate::havok::tree_ops::hkaabbtree::wide_manager_reserve_adds_nodes_and_refreshes_the_root(e, this, count as i32, root_out, root_index));
    }
    let list = e.mem.u32(me + 0xc);
    let list_size = e.mem.u32(me + 0x10);
    let index = e
        .mem
        .u32(list.wrapping_add(list_size.wrapping_mul(4)).wrapping_sub(4));
    e.mem.set_u32(me + 0x10, list_size.wrapping_sub(1));
    let target = index.wrapping_mul(0x30).wrapping_add(e.mem.u32(me));
    for word in 0..12u32 {
        let value = e.mem.u32(node.addr() + 4 * word);
        e.mem.set_u32(target + 4 * word, value);
    }
    index
}

// Typed from 00d9ce00
pub fn wide_new_node_returns_the_node_and_its_index(
    e: &mut Engine,
    this: Ptr,
    root_out: Ptr,
    root_index: Ptr,
    index_out: Ptr,
) -> u32 {
    let me = this.addr();
    if e.mem.u32(me + 0x10) == 0 {
        let count = e.mem.u32(me + 4).wrapping_add(0x80);
        typed_call!(FAMILY,0x00d9_c450, crate::havok::tree_ops::hkaabbtree::wide_manager_reserve_adds_nodes_and_refreshes_the_root(e, this, count as i32, root_out, root_index));
    }
    let list_size = e.mem.u32(me + 0x10);
    let list = e.mem.u32(me + 0xc);
    let index = e
        .mem
        .u32(list.wrapping_add(list_size.wrapping_mul(4)).wrapping_sub(4));
    e.mem.set_u32(index_out.addr(), index);
    e.mem.set_u32(me + 0x10, list_size.wrapping_sub(1));
    let index = e.mem.u32(index_out.addr());
    index.wrapping_mul(0x30).wrapping_add(e.mem.u32(me))
}

// Typed from 00d9ce50
pub fn hk_aabb_tree_aabb16_build(
    e: &mut Engine,
    this: Ptr,
    aabbs: Ptr,
    userdata: Ptr,
    count: i32,
    out_indices: Ptr,
) {
    let me = this.addr();
    e.mem.set_u32(me + 0x18, count as u32);
    if count == 0 {
        return;
    }
    let out = out_indices.addr();
    reserve_at_least(e, out, count, 2);
    e.mem.set_u32(out + 4, count as u32);
    let manager = Ptr::new(me + 0x1c);
    let nodes = count.wrapping_mul(2).wrapping_sub(1);
    typed_call!(
        FAMILY,
        0x00d9_bf30,
        crate::havok::tree_ops::hkaabbtree::hk_aabb_tree_aabb16_node_manager_reserve(
            e,
            manager,
            nodes as u32,
            Ptr::<()>::new(me + 0x10),
            Ptr::<()>::new(me + 0x14)
        )
    );
    let root = typed_call!(
        FAMILY,
        0x00d9_c280,
        crate::havok::tree_ops::hkaabbtree::hk_aabb_tree_aabb16_node_manager_new_node(
            e,
            manager,
            Ptr::<()>::new(me + 0x10),
            Ptr::<()>::new(me + 0x14),
            Ptr::<()>::new(me + 0x14)
        )
    );
    e.mem.set_u32(me + 0x10, root);
    let flags = e.mem.u16(root + 0x10);
    e.mem.set_u16(root + 0x10, flags | NONE_NARROW);
    e.with_stack(0x10, |e, header| {
        let header = header.addr();
        e.mem.set_u32(header, 0);
        e.mem.set_u32(header + 4, 0);
        e.mem.set_u32(header + 8, 0x8000_0000);
        reserve_at_least(e, header, count, 0xc);
        e.mem.set_u32(header + 4, count as u32);
        if count > 0 {
            for position in 0..count as u32 {
                let from = aabbs.addr().wrapping_add(position << 5);
                let min = load_vec(e, from);
                let max = load_vec(e, from + 0x10);
                let words = grid_words(e, me, min, max);
                let data = e.mem.u32(header);
                let to = data.wrapping_add(position.wrapping_mul(0xc));
                for (word, value) in words.into_iter().enumerate() {
                    e.mem.set_u16(to + 2 * u32::try_from(word).expect("index fits in a game word"), value);
                }
            }
        }
        let data = e.mem.u32(header);
        if count == 1 {
            let node = e.mem.u32(me + 0x10);
            let first = e.mem.u32(userdata.addr());
            e.mem.set_u32(node + 0xc, first);
            let flags = e.mem.u16(node + 0x10);
            e.mem.set_u16(node + 0x10, flags | LEAF_NARROW);
            let node = e.mem.u32(me + 0x10);
            e.mem.set_u16(node + 0x12, NONE_NARROW);
            copy_words(e, data, node, 3);
            let out_data = e.mem.u32(out);
            let root_index = e.mem.u16(me + 0x14);
            e.mem.set_u16(out_data, root_index);
        } else {
            let node = e.mem.u32(me + 0x10);
            typed_call!(FAMILY,0x00d9_c840, crate::havok::tree_ops::hkaabbtree::narrow_core_can_reuse_the_nodes_named_in_the_output_array(e, this, Ptr::new(data), userdata, count, node, out_indices, false));
        }
        let root_index = u32::from(e.mem.u16(me + 0x14));
        let node = e.mem.u32(me + 0x10);
        typed_call!(FAMILY,0x00d9_b450, crate::havok::dispatch_ops::support_97_the_parent_takes_larger_first_words_and_smaller_second_words::the_parent_takes_larger_first_words_and_smaller_second_words(e, this, node, root_index, u32::from(NONE_NARROW)));
        let node = e.mem.u32(me + 0x10);
        typed_call!(FAMILY,0x00d9_c520, crate::havok::tree_ops::hkaabbtree::walks_leave_the_tree_alone_and_ignore_a_null_start_ov2(e, this, node, 0));
        release_array(e, header, 0xc);
    });
}

// Typed from 00d9d110
pub fn wide_add_makes_the_first_leaf_the_root_and_joins_later_ones(
    e: &mut Engine,
    this: Ptr,
    bounds: Ptr,
    data: u32,
) -> u32 {
    let me = this.addr();
    let manager = me + 0x1c;
    let index = e.with_stack(0x30, |e, block| {
        let at = block.addr();
        let min = load_vec(e, bounds.addr());
        store_vec(e, at, min);
        let max = load_vec(e, bounds.addr() + 0x10);
        store_vec(e, at + 0x10, max);
        e.mem.set_u32(at + 0x20, data);
        e.mem.set_u32(at + 0x28, LEAF_WIDE);
        typed_call!(
            FAMILY,
            0x00d9_cd80,
            crate::havok::tree_ops::hkaabbtree::wide_push_back_copies_the_whole_node(
                e,
                Ptr::new(manager),
                Ptr::<()>::new(me + 0x10),
                Ptr::<()>::new(me + 0x14),
                block
            )
        )
    });
    if e.mem.u32(me + 0x14) == NONE_WIDE {
        let node = node_wide(e, manager, index);
        let flags = e.mem.u32(node + 0x28);
        e.mem.set_u32(node + 0x28, flags | NONE_WIDE);
        e.mem.set_u32(node + 0x2c, NONE_WIDE);
        let count = e.mem.u32(me + 0x18);
        e.mem.set_u32(me + 0x18, count.wrapping_add(1));
        e.mem.set_u32(me + 0x10, node);
        e.mem.set_u32(me + 0x14, index);
        return index;
    }
    let joint = e.with_stack(4, |e, slot| {
        typed_call!(
            FAMILY,
            0x00d9_ce00,
            crate::havok::tree_ops::hkaabbtree::wide_new_node_returns_the_node_and_its_index(
                e,
                Ptr::new(manager),
                Ptr::<()>::new(me + 0x10),
                Ptr::<()>::new(me + 0x14),
                slot
            )
        );
        e.mem.u32(slot.addr())
    });
    let root = e.mem.u32(me + 0x14);
    typed_call!(
        FAMILY,
        0x00d9_afe0,
        crate::havok::tree_ops::hkaabbtree::wide_leaf_joins_a_root_leaf_under_a_new_root(
            e, this, root, index, joint
        )
    );
    let count = e.mem.u32(me + 0x18);
    e.mem.set_u32(me + 0x18, count.wrapping_add(1));
    index
}

// Typed from 00d9d1c0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn wide_core_can_reuse_the_nodes_named_in_the_output_array(
    e: &mut Engine,
    this: Ptr,
    aabbs: Ptr,
    userdata: Ptr,
    count: i32,
    root_node: u32,
    out_indices: Ptr,
    reuse: bool,
) {
    build_tree(
        e,
        Primitives::Wide,
        this.addr(),
        (aabbs.addr(), userdata.addr()),
        count,
        root_node,
        out_indices.addr(),
        reuse,
    );
}

// Typed from 00d9d650
pub fn hk_aabb_tree_aabb_uint_build(
    e: &mut Engine,
    this: Ptr,
    aabbs: Ptr,
    userdata: Ptr,
    count: i32,
    out_indices: Ptr,
) {
    let me = this.addr();
    e.mem.set_u32(me + 0x18, count as u32);
    if count == 0 {
        return;
    }
    let out = out_indices.addr();
    reserve_at_least(e, out, count, 4);
    e.mem.set_u32(out + 4, count as u32);
    let manager = Ptr::new(me + 0x1c);
    let nodes = count.wrapping_mul(2).wrapping_sub(1);
    typed_call!(
        FAMILY,
        0x00d9_c450,
        crate::havok::tree_ops::hkaabbtree::wide_manager_reserve_adds_nodes_and_refreshes_the_root(
            e,
            manager,
            nodes,
            Ptr::<()>::new(me + 0x10),
            Ptr::<()>::new(me + 0x14)
        )
    );
    let root = typed_call!(
        FAMILY,
        0x00d9_ce00,
        crate::havok::tree_ops::hkaabbtree::wide_new_node_returns_the_node_and_its_index(
            e,
            manager,
            Ptr::<()>::new(me + 0x10),
            Ptr::<()>::new(me + 0x14),
            Ptr::<()>::new(me + 0x14)
        )
    );
    e.mem.set_u32(me + 0x10, root);
    let flags = e.mem.u32(root + 0x28);
    e.mem.set_u32(root + 0x28, flags | NONE_WIDE);
    e.with_stack(0x10, |e, header| {
        let header = header.addr();
        e.mem.set_u32(header, 0);
        e.mem.set_u32(header + 4, 0);
        e.mem.set_u32(header + 8, 0x8000_0000);
        reserve_at_least(e, header, count, 0x20);
        e.mem.set_u32(header + 4, count as u32);
        if count > 0 {
            for position in 0..count as u32 {
                let data = e.mem.u32(header);
                copy_words(
                    e,
                    aabbs.addr().wrapping_add(position << 5),
                    data.wrapping_add(position << 5),
                    8,
                );
            }
        }
        let data = e.mem.u32(header);
        if count == 1 {
            let first = e.mem.u32(userdata.addr());
            let node = e.mem.u32(me + 0x10);
            let flags = e.mem.u32(node + 0x28);
            e.mem.set_u32(node + 0x28, flags | LEAF_WIDE);
            e.mem.set_u32(node + 0x20, first);
            let node = e.mem.u32(me + 0x10);
            e.mem.set_u32(node + 0x2c, NONE_WIDE);
            let node = e.mem.u32(me + 0x10);
            copy_words(e, data, node, 8);
            let out_data = e.mem.u32(out);
            let root_index = e.mem.u32(me + 0x14);
            e.mem.set_u32(out_data, root_index);
        } else {
            let node = e.mem.u32(me + 0x10);
            typed_call!(FAMILY,0x00d9_d1c0, crate::havok::tree_ops::hkaabbtree::wide_core_can_reuse_the_nodes_named_in_the_output_array(e, this, Ptr::new(data), userdata, count, node, out_indices, false));
        }
        let root_index = e.mem.u32(me + 0x14);
        let node = e.mem.u32(me + 0x10);
        typed_call!(FAMILY,0x00d9_af30, crate::havok::dispatch_ops::support_97_an_inner_node_takes_the_union_of_its_children_and_tags_them::an_inner_node_takes_the_union_of_its_children_and_tags_them(e, this, node, root_index, NONE_WIDE));
        let node = e.mem.u32(me + 0x10);
        typed_call!(FAMILY,0x00d9_c360, crate::havok::tree_ops::hkaabbtree::walks_leave_the_tree_alone_and_ignore_a_null_start(e, this, node, 0));
        release_array(e, header, 0x20);
    });
}
#[derive(Clone, Copy)]
pub(in crate::havok) enum Primitives {
    /// 0x20-byte float bounds, dword indices, 0x30-byte tree nodes.
    Wide,
    /// 0xC-byte word bounds, word indices, 0x14-byte tree nodes.
    Narrow,
}
impl Primitives {
    fn index_size(self) -> u32 {
        match self {
            Primitives::Wide => 4,
            Primitives::Narrow => 2,
        }
    }

    fn read_index(self, e: &Engine, base: u32, position: u32) -> u32 {
        let at = base.wrapping_add(position.wrapping_mul(self.index_size()));
        match self {
            Primitives::Wide => e.mem.u32(at),
            Primitives::Narrow => u32::from(e.mem.u16(at)),
        }
    }

    fn write_index(self, e: &mut Engine, base: u32, position: u32, value: u32) {
        let at = base.wrapping_add(position.wrapping_mul(self.index_size()));
        match self {
            Primitives::Wide => e.mem.set_u32(at, value),
            Primitives::Narrow => e.mem.set_u16(
                at,
                u16::from_le_bytes((value).to_le_bytes()[..2].try_into().unwrap()),
            ),
        }
    }
}

// Typed from 00d9a520
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn wide_partition_swaps_misplaced_primitives(
    e: &mut Engine,
    bounds: Ptr,
    aabbs: Ptr,
    indices: Ptr,
    start: i32,
    count: i32,
    out1: Ptr,
    out2: Ptr,
    out_count1: Ptr,
    out_count2: Ptr,
) {
    partition_primitives(
        e,
        Primitives::Wide,
        bounds.addr(),
        aabbs.addr(),
        indices.addr(),
        start,
        count,
        (out1.addr(), out2.addr()),
        (out_count1.addr(), out_count2.addr()),
    );
}

impl Primitives {
    fn node_at(self, e: &mut Engine, tree: u32, index: u32) -> u32 {
        match self {
            Primitives::Wide => node_wide(e, tree + 0x1c, index),
            Primitives::Narrow => node_narrow(e, tree + 0x1c, index),
        }
    }

    /// Takes a free node from the node manager (`newNode`); the index lands in `slot`.
    /// Returns the node address and its index.
    fn new_node(self, e: &mut Engine, tree: u32, slot: u32) -> (u32, u32) {
        let manager = Ptr::new(tree + 0x1c);
        let root_out = Ptr::new(tree + 0x10);
        let root_index = Ptr::new(tree + 0x14);
        match self {
            Primitives::Wide => {
                let node = typed_call!(FAMILY,0x00d9_ce00,crate::havok::tree_ops::hkaabbtree::wide_new_node_returns_the_node_and_its_index(e,manager,root_out,root_index,Ptr::new(slot)));
                (node, e.mem.u32(slot))
            }
            Primitives::Narrow => {
                let node = typed_call!(
                    FAMILY,
                    0x00d9_c280,
                    crate::havok::tree_ops::hkaabbtree::hk_aabb_tree_aabb16_node_manager_new_node(
                        e,
                        manager,
                        root_out,
                        root_index,
                        Ptr::new(slot)
                    )
                );
                (node, u32::from(e.mem.u16(slot)))
            }
        }
    }

    /// Stores child number `which` of an inner node.
    fn set_child(self, e: &mut Engine, node: u32, which: u32, index: u32) {
        match self {
            Primitives::Wide => e.mem.set_u32(node + 0x20 + 4 * which, index),
            Primitives::Narrow => e.mem.set_u16(
                node + 0xc + 2 * which,
                u16::from_le_bytes((index).to_le_bytes()[..2].try_into().unwrap()),
            ),
        }
    }

    /// The first-primitive field of a work item (+0x20): a dword, or a word for narrow trees.
    fn item_start(self, e: &Engine, item: u32) -> u32 {
        match self {
            Primitives::Wide => e.mem.u32(item + 0x20),
            Primitives::Narrow => u32::from(e.mem.u16(item + 0x20)),
        }
    }

    fn set_item_start(self, e: &mut Engine, item: u32, start: u32) {
        match self {
            Primitives::Wide => e.mem.set_u32(item + 0x20, start),
            Primitives::Narrow => e.mem.set_u16(
                item + 0x20,
                u16::from_le_bytes((start).to_le_bytes()[..2].try_into().unwrap()),
            ),
        }
    }
}
