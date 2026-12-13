use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Narrow,
    Float16,
    Wide,
}
fn next_slot(e: &mut Engine, array: u32, element_size: u32) -> u32 {
    let alloc = allocator(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(alloc),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    e.mem
        .u32(array)
        .wrapping_add(size.wrapping_mul(element_size))
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn query_aabb_internal(
    e: &mut Engine,
    kind: Kind,
    tree: u32,
    query: u32,
    collector: u32,
    array: u32,
    cursor: u32,
    max_count: i32,
) -> u32 {
    let mut node = e.mem.u32(tree + 0x10);
    if node == 0 || (collector == 0 && cursor == 0 && array == 0) {
        return 0;
    }
    let mut count = 0i32;
    while node != 0 {
        let next = kind.next(e, tree, node);
        let (lower, upper) = kind.bounds(e, tree, node);
        let query_min = load_vec(e, query);
        let query_max = load_vec(e, query + 0x10);
        if boxes_overlap(lower, upper, query_min, query_max) {
            if !kind.is_leaf(e, node) {
                node = kind.first_child(e, tree, node);
                continue;
            }
            if collector != 0 {
                let result = e.vcall(collector, 4, &args![node]);
                let zero = f64::from(e.mem.f32(FLOAT_ZERO));
                if result.st0 == zero {
                    return count as u32;
                }
                count += 1;
            } else if cursor != 0 {
                let at = e.mem.u32(cursor);
                let data = kind.leaf_data(e, node);
                e.mem.set_u32(at, data);
                e.mem.set_u32(cursor, at.wrapping_add(4));
                if count >= max_count {
                    return count as u32;
                }
                count += 1;
            } else {
                let data = kind.leaf_data(e, node);
                let slot = next_slot(e, array, 4);
                e.mem.set_u32(slot, data);
                let size = e.mem.u32(array + 4);
                e.mem.set_u32(array + 4, size.wrapping_add(1));
                count += 1;
            }
        }
        node = next;
    }
    count as u32
}
fn boxes_overlap(lower: Vec4, upper: Vec4, query_min: Vec4, query_max: Vec4) -> bool {
    all_three_le(lower, query_max) && all_three_le(query_min, upper)
}
fn all_three_le(a: Vec4, b: Vec4) -> bool {
    (0..3).all(|lane| a[lane] <= b[lane])
}
type Vec4 = [f32; 4];
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
const FLOAT_ZERO: u32 = 0x0101_1d78;
struct PairStack {
    header: u32,
    depth: i32,
    capacity: i32,
}
fn wide_is_leaf(e: &Engine, node: u32) -> bool {
    e.mem.u32(node + 0x28) & LEAF_WIDE != 0
}
fn wide_nodes_overlap(e: &Engine, node_a: u32, node_b: u32) -> bool {
    all_three_le(load_vec(e, node_b), load_vec(e, node_a + 0x10))
        && all_three_le(load_vec(e, node_a), load_vec(e, node_b + 0x10))
}
const LEAF_WIDE: u32 = 0x8000_0000;
// Typed from 00d1bcb0
pub fn hk_aabb_tree_query_utils_pair_collector_add_hit(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> bool {
    let array = e.mem.u32(this.addr() + 4);
    let slot = next_slot(e, array, 8);
    if slot != 0 {
        e.mem.set_u32(slot, first);
        e.mem.set_u32(slot + 4, second);
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    false
}

// Typed from 00d1c560
pub fn query_aabb_narrow_applies_scale_and_offset(
    e: &mut Engine,
    tree: Ptr,
    query: Ptr,
    collector: Ptr,
    array: Ptr,
    cursor: Ptr,
    max_count: i32,
) -> u32 {
    query_aabb_internal(
        e,
        Kind::Narrow,
        tree.addr(),
        query.addr(),
        collector.addr(),
        array.addr(),
        cursor.addr(),
        max_count,
    )
}

// Typed from 00d1d4a0
pub fn query_aabb_into_array_wrapper(e: &mut Engine, tree: Ptr, query: Ptr, array: Ptr) -> u32 {
    if tree.addr() == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00d1_c560, crate::havok::movement_ops::hkaabbtreequeryutils::query_aabb_narrow_applies_scale_and_offset(e, tree, query, Ptr::new(0), array, Ptr::new(0), 0i32))
}

// Typed from 00d1d4d0
pub fn query_aabb_into_buffer_wrapper(
    e: &mut Engine,
    tree: Ptr,
    query: Ptr,
    cursor: Ptr,
    max_count: i32,
) -> u32 {
    if tree.addr() == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00d1_c560, crate::havok::movement_ops::hkaabbtreequeryutils::query_aabb_narrow_applies_scale_and_offset(e, tree, query, Ptr::new(0), Ptr::new(0), cursor, max_count))
}

// Typed from 00d1d500
pub fn query_aabb_with_collector_wrapper(
    e: &mut Engine,
    tree: Ptr,
    query: Ptr,
    collector: Ptr,
) -> u32 {
    if tree.addr() == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00d1_c560, crate::havok::movement_ops::hkaabbtreequeryutils::query_aabb_narrow_applies_scale_and_offset(e, tree, query, collector, Ptr::new(0), Ptr::new(0), 0i32))
}

// Typed from 00d1d540
pub fn query_aabb_float16_into_buffer_wrapper(
    e: &mut Engine,
    tree: Ptr,
    query: Ptr,
    cursor: Ptr,
    max_count: i32,
) -> u32 {
    if tree.addr() == 0 {
        return 0;
    }
    e.call(0x00d1_ce50, &args![tree, query, 0, 0, cursor, max_count])
        .u32()
}

// Typed from 00d1d570
pub fn hk_aabb_tree_query_utils_query_aabb_uint(
    e: &mut Engine,
    tree: Ptr,
    query: Ptr,
    collector: Ptr,
) -> u32 {
    if tree.addr() == 0 {
        return 0;
    }
    e.call(0x00d1_d240, &args![tree, query, collector, 0, 0, 0,])
        .u32()
}

// Typed from 00d1d5a0
pub fn hk_aabb_tree_query_utils_query_tree_collision_uint(
    e: &mut Engine,
    tree_a: Ptr,
    tree_b: Ptr,
    pairs: Ptr,
) -> u32 {
    let (tree_a, tree_b, pairs) = (tree_a.addr(), tree_b.addr(), pairs.addr());
    if e.mem.u32(tree_a + 0x10) == 0 || e.mem.u32(tree_b + 0x10) == 0 {
        return 0;
    }
    let mut count = 0u32;
    e.with_stack(0xc + 0x40 * 8, |e, block| {
        let first = (e.mem.u32(tree_a + 0x14), e.mem.u32(tree_b + 0x14));
        let mut stack = PairStack::start(e, block.addr(), first);
        while stack.depth != 0 {
            let (a, b) = stack.pop(e);
            let node_a = Kind::Wide.node_at(e, tree_a, a);
            let node_b = Kind::Wide.node_at(e, tree_b, b);
            let leaf_a = wide_is_leaf(e, node_a);
            let leaf_b = wide_is_leaf(e, node_b);
            if node_a == node_b {
                if !leaf_a {
                    let child0 = e.mem.u32(node_a + 0x20);
                    let child1 = e.mem.u32(node_a + 0x24);
                    stack.push(e, child0, child0);
                    stack.push(e, child0, child1);
                    stack.push(e, child1, child1);
                }
                continue;
            }
            if !wide_nodes_overlap(e, node_a, node_b) {
                continue;
            }
            match (leaf_a, leaf_b) {
                (true, true) => {
                    let slot = next_slot(e, pairs, 8);
                    if slot != 0 {
                        e.mem.set_u32(slot, a);
                        e.mem.set_u32(slot + 4, b);
                    }
                    let size = e.mem.u32(pairs + 4);
                    e.mem.set_u32(pairs + 4, size.wrapping_add(1));
                    count += 1;
                }
                (true, false) => {
                    let child0 = e.mem.u32(node_b + 0x20);
                    let child1 = e.mem.u32(node_b + 0x24);
                    stack.push(e, a, child0);
                    stack.push(e, a, child1);
                }
                (false, true) => {
                    let child0 = e.mem.u32(node_a + 0x20);
                    let child1 = e.mem.u32(node_a + 0x24);
                    stack.push(e, child0, b);
                    stack.push(e, child1, b);
                }
                (false, false) => {
                    let a0 = e.mem.u32(node_a + 0x20);
                    let a1 = e.mem.u32(node_a + 0x24);
                    let b0 = e.mem.u32(node_b + 0x20);
                    let b1 = e.mem.u32(node_b + 0x24);
                    stack.push(e, a0, b0);
                    stack.push(e, a0, b1);
                    stack.push(e, a1, b0);
                    stack.push(e, a1, b1);
                }
            }
        }
        stack.finish(e);
    });
    count
}

// Typed from 00d1d890
pub fn hk_aabb_tree_query_utils_query_tree_collision_ov2_uint(
    e: &mut Engine,
    tree_a: Ptr,
    tree_b: Ptr,
    collector: Ptr,
) -> u32 {
    let (tree_a, tree_b, collector) = (tree_a.addr(), tree_b.addr(), collector.addr());
    let root_a = e.mem.u32(tree_a + 0x10);
    let root_b = e.mem.u32(tree_b + 0x10);
    if root_a == 0 || root_b == 0 {
        return 0;
    }
    e.with_stack(0xc + 0x40 * 8, |e, block| {
        let mut stack = PairStack::start(e, block.addr(), (root_a, root_b));
        while stack.depth != 0 {
            let (node_a, node_b) = stack.pop(e);
            let leaf_a = wide_is_leaf(e, node_a);
            let leaf_b = wide_is_leaf(e, node_b);
            if node_a == node_b {
                if !leaf_a {
                    let index0 = e.mem.u32(node_a + 0x20);
                    let child0 = Kind::Wide.node_at(e, tree_a, index0);
                    let index1 = e.mem.u32(node_a + 0x24);
                    let child1 = Kind::Wide.node_at(e, tree_a, index1);
                    stack.push(e, child0, child0);
                    stack.push(e, child0, child1);
                    stack.push(e, child1, child1);
                }
                continue;
            }
            if !wide_nodes_overlap(e, node_a, node_b) {
                continue;
            }
            match (leaf_a, leaf_b) {
                (true, true) => {
                    if e.vcall(collector, 4, &args![node_a, node_b]).bool() {
                        break;
                    }
                }
                (true, false) => {
                    let index0 = e.mem.u32(node_b + 0x20);
                    let child0 = Kind::Wide.node_at(e, tree_b, index0);
                    let index1 = e.mem.u32(node_b + 0x24);
                    let child1 = Kind::Wide.node_at(e, tree_b, index1);
                    stack.push(e, node_a, child0);
                    stack.push(e, node_a, child1);
                }
                (false, true) => {
                    let index0 = e.mem.u32(node_a + 0x20);
                    let child0 = Kind::Wide.node_at(e, tree_a, index0);
                    let index1 = e.mem.u32(node_a + 0x24);
                    let child1 = Kind::Wide.node_at(e, tree_a, index1);
                    stack.push(e, child0, node_b);
                    stack.push(e, child1, node_b);
                }
                (false, false) => {
                    let index_a0 = e.mem.u32(node_a + 0x20);
                    let a0 = Kind::Wide.node_at(e, tree_a, index_a0);
                    let index_a1 = e.mem.u32(node_a + 0x24);
                    let a1 = Kind::Wide.node_at(e, tree_a, index_a1);
                    let index_b0 = e.mem.u32(node_b + 0x20);
                    let b0 = Kind::Wide.node_at(e, tree_b, index_b0);
                    let index_b1 = e.mem.u32(node_b + 0x24);
                    let b1 = Kind::Wide.node_at(e, tree_b, index_b1);
                    stack.push(e, a0, b0);
                    stack.push(e, a0, b1);
                    stack.push(e, a1, b0);
                    stack.push(e, a1, b1);
                }
            }
        }
        stack.finish(e);
    });
    0
}

impl Kind {
    /// The node of `index` (calls the manager's accessor with the manager at tree +0x1c).
    fn node_at(self, e: &mut Engine, tree: u32, index: u32) -> u32 {
        let accessor = match self {
            Kind::Narrow => NODE_AT_NARROW,
            Kind::Float16 => NODE_AT_FLOAT16,
            Kind::Wide => NODE_AT_WIDE,
        };
        e.call(accessor, &args![tree + 0x1c, index]).u32()
    }

    /// The node the traversal continues with after `node` (its subtree skipped), or 0.
    fn next(self, e: &mut Engine, tree: u32, node: u32) -> u32 {
        match self {
            Kind::Narrow | Kind::Float16 => {
                let link_at = if matches!(self, Kind::Narrow) {
                    0x12
                } else {
                    0x26
                };
                let link = e.mem.u16(node + link_at);
                if link == NONE_NARROW {
                    0
                } else {
                    self.node_at(e, tree, u32::from(link))
                }
            }
            Kind::Wide => {
                let link = e.mem.u32(node + 0x2c);
                if link == NONE_WIDE {
                    0
                } else {
                    self.node_at(e, tree, link)
                }
            }
        }
    }

    fn is_leaf(self, e: &Engine, node: u32) -> bool {
        match self {
            Kind::Narrow => e.mem.u16(node + 0x10) & LEAF_NARROW != 0,
            Kind::Float16 => e.mem.u16(node + 0x24) & LEAF_NARROW != 0,
            Kind::Wide => e.mem.u32(node + 0x28) & LEAF_WIDE != 0,
        }
    }

    /// The first child of an inner node.
    fn first_child(self, e: &mut Engine, tree: u32, node: u32) -> u32 {
        let index = match self {
            Kind::Narrow => u32::from(e.mem.u16(node + 0xc)),
            Kind::Float16 => u32::from(e.mem.u16(node + 0x20)),
            Kind::Wide => e.mem.u32(node + 0x20),
        };
        self.node_at(e, tree, index)
    }

    /// The data dword of a leaf.
    fn leaf_data(self, e: &Engine, node: u32) -> u32 {
        match self {
            Kind::Narrow => e.mem.u32(node + 0xc),
            Kind::Float16 | Kind::Wide => e.mem.u32(node + 0x20),
        }
    }

    /// The (lower, upper) corners of the node's bounds in tree space.
    fn bounds(self, e: &Engine, tree: u32, node: u32) -> (Vec4, Vec4) {
        match self {
            Kind::Narrow => narrow_world_bounds(e, tree, node),
            Kind::Float16 | Kind::Wide => (load_vec(e, node), load_vec(e, node + 0x10)),
        }
    }
}
impl PairStack {
    /// Sets up the header, makes room for 64 pairs (the capacity already is 64, so the
    /// reserve call is never made) and pushes the first pair.
    fn start(e: &mut Engine, header: u32, first: (u32, u32)) -> Self {
        e.mem.set_u32(header, header + 0xc);
        e.mem.set_u32(header + 4, 0);
        e.mem.set_u32(header + 8, 0x8000_0040);
        reserve_at_least(e, header, 0x40, 8);
        e.mem.set_u32(header + 4, 0x40);
        let data = e.mem.u32(header);
        e.mem.set_u32(data, first.0);
        e.mem.set_u32(data + 4, first.1);
        PairStack {
            header,
            depth: 1,
            capacity: 0x40,
        }
    }

    /// Pops the top pair; when fewer than 4 free slots remain the stack's capacity doubles
    /// (reserving storage when the array is smaller) and the size word is set to it.
    fn pop(&mut self, e: &mut Engine) -> (u32, u32) {
        let data = e.mem.u32(self.header);
        let at = data
            .wrapping_add((self.depth as u32).wrapping_mul(8))
            .wrapping_sub(8);
        let pair = (e.mem.u32(at), e.mem.u32(at + 4));
        self.depth -= 1;
        if self.depth > self.capacity.wrapping_sub(4) {
            self.capacity = self.capacity.wrapping_add(self.capacity);
            reserve_at_least(e, self.header, self.capacity, 8);
            e.mem.set_u32(self.header + 4, self.capacity as u32);
        }
        pair
    }

    fn push(&mut self, e: &mut Engine, first: u32, second: u32) {
        let data = e.mem.u32(self.header);
        let at = data.wrapping_add((self.depth as u32).wrapping_mul(8));
        e.mem.set_u32(at, first);
        e.mem.set_u32(at + 4, second);
        self.depth += 1;
    }

    /// Gives the storage back when the array owns it (the allocator's function at +0x10).
    fn finish(self, e: &mut Engine) {
        release_array(e, self.header, 8);
    }
}
const NODE_AT_FLOAT16: u32 = 0x00d1_bb40;
fn narrow_world_bounds(e: &Engine, tree: u32, node: u32) -> (Vec4, Vec4) {
    let zero = e.mem.f32(FLOAT_ZERO);
    let words = narrow_bounds(e, node);
    let upper_lanes = [
        grid_lane(words[0]),
        grid_lane(words[1]),
        grid_lane(words[2]),
        zero,
    ];
    let lower_lanes = [
        grid_lane(words[3]),
        grid_lane(words[4]),
        grid_lane(words[5]),
        zero,
    ];
    let scale = load_vec(e, tree + 0x70);
    let offset = load_vec(e, tree + 0x40);
    let lower = sub_ps(mul_ps(lower_lanes, scale), offset);
    let upper = sub_ps(mul_ps(scale, upper_lanes), offset);
    (lower, upper)
}
fn grid_lane(word: u16) -> f32 {
    (u32::from(word) << 15) as i32 as f32
}

pub(crate) const LEAF_NARROW: u16 = 0x8000;
pub(crate) const NODE_AT_NARROW: u32 = 0x00d9_a4d0;
pub(crate) const NODE_AT_WIDE: u32 = 0x00d9_a4c0;
pub(crate) const NONE_NARROW: u16 = 0x7fff;
pub(crate) const NONE_WIDE: u32 = 0x7fff_ffff;
pub(crate) fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
pub(crate) fn narrow_bounds(e: &Engine, node: u32) -> [u16; 6] {
    std::array::from_fn(|word| {
        e.mem
            .u16(node + 2 * u32::try_from(word).expect("index fits in a game word"))
    })
}
pub(crate) fn release_array(e: &mut Engine, array: u32, element_size: u32) {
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
pub(crate) fn reserve_at_least(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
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
pub(crate) fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}

use crate::havok::tree_ops::hkaabbtree::{add_ps, max_ps, min_ps};
use engine_core::estimate::rcp as rcp_estimate;
const ZERO_VECTOR: u32 = 0x0126_7e30;
const ONES_VECTOR: u32 = 0x010c_7170;
const FLOAT_ONE: u32 = 0x0101_2068;
const BIG_VECTOR: u32 = 0x010c_d670;
const RAY_BITS: u32 = 0x010c_92e0;
const ACTIVE_RAY_LANES: u32 = 0x0126_8460;
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn ray_inverse_direction(e: &Engine, origin: Vec4, target: Vec4) -> Vec4 {
    let direction = sub_ps(target, origin);
    let zero = load_vec(e, ZERO_VECTOR);
    let ones = load_vec(e, ONES_VECTOR);
    let big = load_vec(e, BIG_VECTOR);
    let was_zero: [bool; 4] = std::array::from_fn(|lane| zero[lane] == direction[lane]);
    let safe: Vec4 = std::array::from_fn(|lane| {
        if was_zero[lane] {
            ones[lane]
        } else {
            direction[lane]
        }
    });
    let v = [safe[0], safe[1], safe[2], ones[3]];
    let estimate: Vec4 = std::array::from_fn(|lane| rcp_estimate(v[lane]));
    let refined = sub_ps(
        add_ps(estimate, estimate),
        mul_ps(mul_ps(estimate, v), estimate),
    );
    std::array::from_fn(|lane| {
        if was_zero[lane] {
            big[lane]
        } else {
            refined[lane]
        }
    })
}
fn ray_enters(e: &Engine, t_low: Vec4, t_high: Vec4, limit: Vec4) -> bool {
    let zero = load_vec(e, ZERO_VECTOR);
    let t_min = min_ps(t_low, t_high);
    let t_max = max_ps(t_low, t_high);
    let exit = min_ps(
        min_ps(t_max, limit),
        min_ps(splat(t_max[1]), splat(t_max[2])),
    );
    let entry = max_ps(
        max_ps(t_min, zero),
        max_ps(splat(t_min[1]), splat(t_min[2])),
    );
    entry[0] < exit[0]
}
fn cast_ray(
    e: &mut Engine,
    kind: Kind,
    tree: u32,
    origin: u32,
    target: u32,
    collector: u32,
    max_fraction: f32,
) {
    if tree == 0 {
        return;
    }
    let mut node = e.mem.u32(tree + 0x10);
    if node == 0 {
        return;
    }
    let origin_v = load_vec(e, origin);
    let target_v = load_vec(e, target);
    let inverse = ray_inverse_direction(e, origin_v, target_v);
    let mut limit = splat(max_fraction);
    while node != 0 {
        let next = kind.next(e, tree, node);
        let (lower, upper) = kind.bounds(e, tree, node);
        let t_low = mul_ps(sub_ps(lower, origin_v), inverse);
        let t_high = mul_ps(sub_ps(upper, origin_v), inverse);
        if ray_enters(e, t_low, t_high, limit) {
            if !kind.is_leaf(e, node) {
                node = kind.first_child(e, tree, node);
                continue;
            }
            limit = splat(e.vcall(collector, 4, &args![node]).f32());
        }
        node = next;
    }
}
#[allow(clippy::too_many_arguments)] // The traversal also needs the tree layout.
fn cast_four_rays(
    e: &mut Engine,
    kind: Kind,
    tree: u32,
    start: u32,
    stop: u32,
    rays: u32,
    collectors: u32,
    fractions: u32,
) {
    let mut limit = load_vec(e, fractions);
    let mut node = start;
    loop {
        let next = kind.next(e, tree, node);
        let (lower, upper) = kind.bounds(e, tree, node);
        let slabs: [(Vec4, Vec4); 3] = std::array::from_fn(|axis| {
            let origin = load_vec(
                e,
                rays + 16 * u32::try_from(axis).expect("axis fits in a game word"),
            );
            let inverse = load_vec(
                e,
                rays + 0x30 + 16 * u32::try_from(axis).expect("axis fits in a game word"),
            );
            let t0 = mul_ps(sub_ps(splat(lower[axis]), origin), inverse);
            let t1 = mul_ps(sub_ps(splat(upper[axis]), origin), inverse);
            (min_ps(t0, t1), max_ps(t0, t1))
        });
        let zero = load_vec(e, ZERO_VECTOR);
        let entry = max_ps(max_ps(max_ps(slabs[0].0, slabs[1].0), slabs[2].0), zero);
        let exit = min_ps(min_ps(min_ps(slabs[0].1, slabs[1].1), slabs[2].1), limit);
        let active = e.mem.u32(rays + 0x60);
        let lanes_at = ACTIVE_RAY_LANES.wrapping_add(active.wrapping_shl(4));
        let mut hit = 0u32;
        for lane in 0..4u32 {
            let below = u32::from(entry[lane as usize] < exit[lane as usize]);
            let allowed = e.mem.u32(lanes_at + 4 * lane) >> 31;
            hit |= (below & allowed) << lane;
        }
        let mut descended = false;
        if active & hit != 0 {
            if !kind.is_leaf(e, node) {
                node = kind.first_child(e, tree, node);
                descended = true;
            } else {
                for (lane, fraction) in limit.iter_mut().enumerate() {
                    if e.mem
                        .u32(RAY_BITS + 4 * u32::try_from(lane).expect("lane fits in a game word"))
                        & hit
                        != 0
                    {
                        let collector = e.mem.u32(
                            collectors + 4 * u32::try_from(lane).expect("lane fits in a game word"),
                        );
                        *fraction = e.vcall(collector, 4, &args![node]).f32();
                    }
                }
            }
        }
        if descended {
            continue;
        }
        node = next;
        if node == stop {
            return;
        }
    }
}
#[allow(clippy::too_many_arguments)] // The query accepts a collector or an output buffer.
fn cast_padded_ray(
    e: &mut Engine,
    kind: Kind,
    tree: u32,
    ray: u32,
    collector: u32,
    padding: f32,
    cursor: u32,
    max_count: i32,
) -> u32 {
    if tree == 0 {
        return 0;
    }
    let mut node = e.mem.u32(tree + 0x10);
    if node == 0 {
        return 0;
    }
    let origin = load_vec(e, ray);
    let target = load_vec(e, ray + 0x10);
    let inverse = ray_inverse_direction(e, origin, target);
    let pad = add_ps(splat(padding), load_vec(e, ray + 0x20));
    let mut limit = splat(e.mem.f32(FLOAT_ONE));
    let mut cursor = cursor;
    let mut count = 0i32;
    while node != 0 {
        let next = kind.next(e, tree, node);
        let (lower, upper) = kind.bounds(e, tree, node);
        let lower = sub_ps(lower, pad);
        let upper = add_ps(upper, pad);
        let t_low = mul_ps(sub_ps(lower, origin), inverse);
        let t_high = mul_ps(sub_ps(upper, origin), inverse);
        if ray_enters(e, t_low, t_high, limit) {
            if !kind.is_leaf(e, node) {
                node = kind.first_child(e, tree, node);
                continue;
            }
            if collector != 0 {
                limit = splat(e.vcall(collector, 4, &args![node]).f32());
            } else if cursor != 0 {
                let data = kind.leaf_data(e, node);
                e.mem.set_u32(cursor, data);
                cursor = cursor.wrapping_add(4);
                if count >= max_count {
                    return count as u32;
                }
            }
            count += 1;
        }
        node = next;
    }
    count as u32
}

// Typed from 00d1bd00
pub fn cast_ray_narrow(
    e: &mut Engine,
    tree: Ptr,
    origin: Ptr,
    target: Ptr,
    collector: Ptr,
    max_fraction: f32,
) {
    cast_ray(
        e,
        Kind::Narrow,
        tree.addr(),
        origin.addr(),
        target.addr(),
        collector.addr(),
        max_fraction,
    );
}

// Typed from 00d1bfa0
pub fn cast_four_rays_narrow(
    e: &mut Engine,
    tree: Ptr,
    start: Ptr,
    stop: Ptr,
    rays: Ptr,
    collectors: Ptr,
    fractions: Ptr,
) {
    cast_four_rays(
        e,
        Kind::Narrow,
        tree.addr(),
        start.addr(),
        stop.addr(),
        rays.addr(),
        collectors.addr(),
        fractions.addr(),
    );
}

// The original entry includes an unused argument.
#[allow(clippy::too_many_arguments)]
// Typed from 00d1c2b0
pub fn cast_padded_ray_narrow(
    e: &mut Engine,
    tree: Ptr,
    _unused_1: u32,
    ray: Ptr,
    collector: Ptr,
    padding: f32,
    cursor: Ptr,
    max_count: i32,
) -> u32 {
    cast_padded_ray(
        e,
        Kind::Narrow,
        tree.addr(),
        ray.addr(),
        collector.addr(),
        padding,
        cursor.addr(),
        max_count,
    )
}

// Typed from 00d1ca00
pub fn cast_four_rays_float16(
    e: &mut Engine,
    tree: Ptr,
    start: Ptr,
    stop: Ptr,
    rays: Ptr,
    collectors: Ptr,
    fractions: Ptr,
) {
    cast_four_rays(
        e,
        Kind::Float16,
        tree.addr(),
        start.addr(),
        stop.addr(),
        rays.addr(),
        collectors.addr(),
        fractions.addr(),
    );
}

// The original entry includes an unused argument.
#[allow(clippy::too_many_arguments)]
// Typed from 00d1cc50
pub fn cast_padded_ray_float16(
    e: &mut Engine,
    tree: Ptr,
    _unused_1: u32,
    ray: Ptr,
    collector: Ptr,
    padding: f32,
    cursor: Ptr,
    max_count: i32,
) -> u32 {
    cast_padded_ray(
        e,
        Kind::Float16,
        tree.addr(),
        ray.addr(),
        collector.addr(),
        padding,
        cursor.addr(),
        max_count,
    )
}

// Typed from 00d1ce50
pub fn query_aabb_float16(
    e: &mut Engine,
    tree: Ptr,
    query: Ptr,
    collector: Ptr,
    array: Ptr,
    cursor: Ptr,
    max_count: i32,
) -> u32 {
    query_aabb_internal(
        e,
        Kind::Float16,
        tree.addr(),
        query.addr(),
        collector.addr(),
        array.addr(),
        cursor.addr(),
        max_count,
    )
}

// Typed from 00d1d0b0
pub fn cast_ray_wide(
    e: &mut Engine,
    tree: Ptr,
    origin: Ptr,
    target: Ptr,
    collector: Ptr,
    max_fraction: f32,
) {
    cast_ray(
        e,
        Kind::Wide,
        tree.addr(),
        origin.addr(),
        target.addr(),
        collector.addr(),
        max_fraction,
    );
}

// Typed from 00d1d240
pub fn query_aabb_wide(
    e: &mut Engine,
    tree: Ptr,
    query: Ptr,
    collector: Ptr,
    array: Ptr,
    cursor: Ptr,
    max_count: i32,
) -> u32 {
    query_aabb_internal(
        e,
        Kind::Wide,
        tree.addr(),
        query.addr(),
        collector.addr(),
        array.addr(),
        cursor.addr(),
        max_count,
    )
}

// Typed from 00d1d490
pub fn forward_four_rays_narrow(
    e: &mut Engine,
    tree: Ptr,
    start: Ptr,
    stop: Ptr,
    rays: Ptr,
    collectors: Ptr,
    fractions: Ptr,
) {
    typed_call!(
        FAMILY,
        0x00d1_bfa0,
        crate::havok::movement_ops::hkaabbtreequeryutils::cast_four_rays_narrow(
            e, tree, start, stop, rays, collectors, fractions
        )
    );
}

// Typed from 00d1d530
pub fn forward_four_rays_float16(
    e: &mut Engine,
    tree: Ptr,
    start: Ptr,
    stop: Ptr,
    rays: Ptr,
    collectors: Ptr,
    fractions: Ptr,
) {
    typed_call!(
        FAMILY,
        0x00d1_ca00,
        crate::havok::movement_ops::hkaabbtreequeryutils::cast_four_rays_float16(
            e, tree, start, stop, rays, collectors, fractions
        )
    );
}
