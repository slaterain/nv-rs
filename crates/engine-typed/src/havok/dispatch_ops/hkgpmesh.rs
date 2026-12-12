use super::load_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MESH_CONVEX_HULL: u32 = 0xe4;
const ELEMENT_NEXT: u32 = 0;
const MESH_VERTEX_HEAD: u32 = 0x14;
const VERTEX_POSITION: u32 = 0x10;

fn max_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] > src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
fn min_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] < src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
fn store_vec(e: &mut Engine, addr: u32, value: Vec4) {
    for (lane, word) in value.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}
type Vec4 = [f32; 4];
const MESH_TRIANGLE_HEAD: u32 = 0x2c;
const TRIANGLE_INDEX: u32 = 0x30;
const MESH_EDGE_TOLERANCE: u32 = 0x104;
fn fcom_ah(st0: f64, st1: f64) -> u8 {
    if st0.is_nan() || st1.is_nan() {
        0x45
    } else if st0 > st1 {
        0
    } else if st0 < st1 {
        0x01
    } else {
        0x40
    }
}
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn parity_even(masked: u8) -> bool {
    masked.count_ones() % 2 == 0
}
fn sum_of_three(p: Vec4) -> f32 {
    p[2] + (p[1] + p[0])
}
const QUERY_AABB: u32 = 0x00d1_d570;
const TRIANGLE_PART: u32 = 0x34;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const GET_DETERMINANT: u32 = 0x00cd_51c0;
const TRIANGLE_LINK_0: u32 = 0x14;
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn array_reserve_for_append(
    e: &mut Engine,
    allocator: u32,
    array: u32,
    count: i32,
    element_size: u32,
) -> i32 {
    let new_size = e.mem.i32(array + 4).wrapping_add(count);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                element_size as i32
            )
        );
    }
    new_size
}
const ZERO_VECTOR: u32 = 0x0126_7e30;
fn static_zero_pair(e: &mut Engine) -> (u32, u32) {
    if e.mem.u8(0x0126_ebf0) & 1 == 0 {
        let guard = e.mem.u32(0x0126_ebf0);
        e.mem.set_u32(0x0126_ebf0, guard | 1);
        e.mem.set_u32(0x0126_ebe8, 0);
        e.mem.set_u32(0x0126_ebec, 0);
    }
    (e.mem.u32(0x0126_ebe8), e.mem.u32(0x0126_ebec))
}
fn pool_new_block(e: &mut Engine, pool: u32, block_size: u32, stride: u32) -> u32 {
    let allocator = memory_allocator(e);
    let block = e.vcall(allocator, 4, &args![block_size]).u32();
    let mut previous = 0u32;
    let mut element = block + block_size - 8 - stride;
    let mut head = 0u32;
    for _ in 0..32 {
        e.mem.set_u32(element, previous);
        head = element;
        previous = element;
        element = element.wrapping_sub(stride);
    }
    e.mem.set_u32(block + block_size - 4, 0);
    e.mem.set_u32(block + block_size - 8, head);
    array_push_word(e, pool, block);
    let size = e.mem.i32(pool + 4);
    if size > 1 {
        let data = e.mem.u32(pool);
        let last_slot = data + (size as u32) * 4 - 4;
        let last = e.mem.u32(last_slot);
        let first = e.mem.u32(data);
        e.mem.set_u32(data, last);
        e.mem.set_u32(last_slot, first);
    }
    block
}
fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    let allocator = memory_allocator(e);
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
    e.mem.set_u32(data + size * 4, value);
    e.mem.set_u32(array + 4, size + 1);
}
fn pool_release(
    e: &mut Engine,
    pool: u32,
    element: u32,
    block_size: u32,
    stride: u32,
    int3_address: u32,
) {
    if element == 0 {
        return;
    }
    let last_element = block_size - 8 - stride;
    let count = e.mem.i32(pool + 4);
    let data = e.mem.u32(pool);
    let mut found = None;
    let mut index = 0;
    while index < count {
        let block = e.mem.u32(data + 4 * index as u32);
        if element >= block && element <= block + last_element {
            found = Some(index as u32);
            break;
        }
        index += 1;
    }
    let Some(index) = found else {
        pool_assertion(e, int3_address);
        return;
    };
    let block = e.mem.u32(data + 4 * index);
    let live = e.mem.u32(block + block_size - 4).wrapping_sub(1);
    e.mem.set_u32(block + block_size - 4, live);
    if live != 0 {
        return;
    }
    let data = e.mem.u32(pool);
    let block = e.mem.u32(data + 4 * index);
    let allocator = memory_allocator(e);
    e.vcall(allocator, 8, &args![block, block_size]);
    let size = e.mem.i32(pool + 4).wrapping_sub(1);
    e.mem.set_i32(pool + 4, size);
    if size as u32 != index {
        let data = e.mem.u32(pool);
        let last = e.mem.u32(data + 4 * size as u32);
        e.mem.set_u32(data + 4 * index, last);
    }
}
fn pool_assertion(e: &mut Engine, int3_address: u32) {
    assertion_report(
        e,
        POOL_MESSAGE_TEXT,
        POOL_MESSAGE_HASH,
        POOL_SOURCE_FILE,
        0xaf,
        int3_address,
    );
}
const POOL_MESSAGE_HASH: u32 = 0x9035_5365;
const POOL_MESSAGE_TEXT: u32 = 0x010d_365c;
const POOL_SOURCE_FILE: u32 = 0x010d_35f0;
fn assertion_report(e: &mut Engine, text: u32, hash: u32, file: u32, line: u32, int3_address: u32) {
    e.with_stack(0x20c, |e, frame| {
        let buffer = frame.addr() + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e, frame, buffer, 0x200u32
            )
        );
        e.call(STRING_BUFFER_APPEND, &args![frame, text]);
        let reporter = e.mem.u32(ERROR_REPORTER);
        let handled = e
            .vcall(reporter, 0x0c, &args![3u32, hash, buffer, file, line])
            .u32();
        if handled != 0 {
            panic!("INT3 at {int3_address:08x}");
        }
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                frame.cast()
            )
        );
    });
}
const ERROR_REPORTER: u32 = 0x0126_8360;
const STRING_BUFFER_APPEND: u32 = 0x00cc_01c0;
fn array_free_storage_with_capacity(
    e: &mut Engine,
    allocator: u32,
    array: u32,
    capacity: u32,
    element_bytes: u32,
) {
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_bytes);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn follow_link(e: &Engine, triangle: u32, index: u32) -> Option<(u32, u32)> {
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * index);
    if link & 0xffff_fffc == 0 {
        None
    } else {
        Some((link & 0xffff_fffc, link & 3))
    }
}
// Typed from 00e114a0
pub fn returns_the_word_at_0xe4(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + MESH_CONVEX_HULL)
}

// Typed from 00e114c0
pub fn deletes_the_convex_hull_and_clears_the_field(e: &mut Engine, this: Ptr) {
    let hull = e.mem.u32(this.addr() + MESH_CONVEX_HULL);
    if hull != 0 {
        e.vcall(hull, 0, &args![1u32]);
    }
    e.mem.set_u32(this.addr() + MESH_CONVEX_HULL, 0);
}

// Typed from 00e11530
pub fn gives_the_bounding_box_of_the_vertices(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let head = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    let first = load_vec(e, head + VERTEX_POSITION);
    store_vec(e, out.addr(), first);
    store_vec(e, out.addr() + 0x10, first);
    if head == 0 {
        return out;
    }
    let mut minimum = first;
    let mut maximum = first;
    let mut vertex = head;
    while vertex != 0 {
        let position = load_vec(e, vertex + VERTEX_POSITION);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        minimum = min_ps(minimum, position);
        maximum = max_ps(maximum, position);
    }
    store_vec(e, out.addr(), minimum);
    store_vec(e, out.addr() + 0x10, maximum);
    out
}

// Typed from 00e11960
pub fn is_one_more_than_the_largest_triangle_word(e: &mut Engine, this: Ptr) -> i32 {
    let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
    let mut largest = -1i32;
    while triangle != 0 {
        let index = e.mem.i32(triangle + TRIANGLE_INDEX);
        if index > largest {
            largest = index;
        }
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    largest + 1
}

// Typed from 00e11990
pub fn classifies_the_vertices_against_a_plane(
    e: &mut Engine,
    this: Ptr,
    plane: Ptr,
    slot: u32,
) -> u32 {
    let mut vertex = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    let mut positive = false;
    let mut negative = false;
    while vertex != 0 {
        let plane_vector = load_vec(e, plane.addr());
        let position = load_vec(e, vertex + VERTEX_POSITION);
        let sum = sum_of_three(mul_ps(position, plane_vector));
        let distance = sum + plane_vector[3];
        let mut kept = f64::from(x87_quiet(distance));
        let squared = crate::native::to_float(rounded(kept * kept));
        let tolerance = f64::from(x87_quiet(e.mem.f32(this.addr() + MESH_EDGE_TOLERANCE)));
        let condition = fcom_ah(tolerance, f64::from(x87_quiet(squared)));
        if condition & 0x01 == 0 {
            kept = 0.0;
        }
        let stored = crate::native::to_float(kept);
        e.mem.set_f32(vertex + 0x30 + 4 * slot, stored);
        let condition = fcom_ah(f64::from(stored), 0.0);
        if !parity_even(condition & 0x05) {
            negative = true;
        } else {
            let condition = fcom_ah(f64::from(stored), 0.0);
            if condition & 0x41 == 0 {
                positive = true;
            }
        }
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
    u32::from(positive) + if negative { 2 } else { 0 }
}

// Typed from 00e11d80
pub fn stores_a_float_in_one_slot_of_every_vertex(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    value: f32,
) {
    let mut vertex = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    if vertex == 0 {
        return;
    }
    let stored = x87_quiet(value);
    while vertex != 0 {
        e.mem.set_f32(vertex + 0x30 + 4 * index, stored);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
}

// Typed from 00e11da0
pub fn stores_a_word_in_every_vertex(e: &mut Engine, this: Ptr, value: u32) {
    let mut vertex = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    while vertex != 0 {
        e.mem.set_u32(vertex + 0x44, value);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
}

// Typed from 00e120e0
pub fn queries_the_tree_with_a_shape(
    e: &mut Engine,
    this: Ptr,
    shape: Ptr,
    tolerance: f32,
    flag: u8,
) -> u8 {
    let t = this.addr();
    e.with_stack(0x40, |e, frame| {
        let collector = frame.addr();
        let buffer = frame.addr() + 0x20;
        e.mem.set_u32(collector, 0x010e_ada8);
        e.mem
            .set_u32(collector + 4, x87_quiet_bits(tolerance.to_bits()));
        let word = e.mem.u32(t + 0x38);
        e.mem.set_u32(collector + 8, word);
        e.mem.set_u32(collector + 0xc, shape.addr());
        e.mem.set_u8(collector + 0x10, 0);
        e.mem.set_u8(collector + 0x11, flag);
        let boxed = e.vcall(shape.addr(), 0x0c, &args![buffer]).u32();
        e.call(QUERY_AABB, &args![t + 0x40, boxed, collector]);
        e.mem.u8(collector + 0x10)
    })
}

// Typed from 00e12230
pub fn renames_a_part(e: &mut Engine, this: Ptr, from: u32, to: u32) {
    let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        if e.mem.u32(triangle + TRIANGLE_PART) == from {
            e.mem.set_u32(triangle + TRIANGLE_PART, to);
        }
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
}

// Typed from 00e124d0
pub fn links_opposite_edges_and_drops_both_pairs(e: &mut Engine, _unused_this: Ptr, edges: Ptr) {
    let a = edges.addr();
    if e.mem.i32(a + 4) <= 0 {
        return;
    }
    let mut i = 0i32;
    let mut start = 1i32;
    loop {
        let mut linked = false;
        if start < e.mem.i32(a + 4) {
            let data = e.mem.u32(a);
            let mut j = start;
            let mut entry = data.wrapping_add((j as u32).wrapping_mul(8));
            loop {
                let slot_i = data.wrapping_add((i as u32).wrapping_mul(8));
                let triangle_j = e.mem.u32(entry);
                if triangle_j == 0 {
                    linked = true;
                } else {
                    let edge_i = e.mem.u32(slot_i + 4);
                    let triangle_i = e.mem.u32(slot_i);
                    let edge_j = e.mem.u32(entry + 4);
                    let end_j = (9i32 >> (edge_j.wrapping_mul(2) & 31)) as u32 & 3;
                    if e.mem.u32(triangle_i + 8 + 4 * edge_i)
                        == e.mem.u32(triangle_j + 8 + 4 * end_j)
                    {
                        let end_i = (9i32 >> (edge_i.wrapping_mul(2) & 31)) as u32 & 3;
                        let triangle_i = e.mem.u32(slot_i);
                        if e.mem.u32(triangle_i + 8 + 4 * end_i)
                            == e.mem.u32(triangle_j + 8 + 4 * edge_j)
                        {
                            linked = true;
                        }
                    }
                }
                if linked {
                    let triangle_i = e.mem.u32(slot_i);
                    let edge_i = e.mem.u32(slot_i + 4);
                    let edge_j = e.mem.u32(entry + 4);
                    e.mem.set_u32(
                        triangle_i
                            .wrapping_add(0x14)
                            .wrapping_add(edge_i.wrapping_mul(4)),
                        triangle_j.wrapping_add(edge_j),
                    );
                    let other = e.mem.u32(entry);
                    if other != 0 {
                        let triangle_i = e.mem.u32(slot_i);
                        let edge_i = e.mem.u32(slot_i + 4);
                        let edge_j = e.mem.u32(entry + 4);
                        e.mem.set_u32(
                            other
                                .wrapping_add(0x14)
                                .wrapping_add(edge_j.wrapping_mul(4)),
                            triangle_i.wrapping_add(edge_i),
                        );
                    }
                    for removed in [j, i] {
                        let size = e.mem.i32(a + 4).wrapping_sub(1);
                        e.mem.set_i32(a + 4, size);
                        if size != removed {
                            let data = e.mem.u32(a);
                            let from = data.wrapping_add((size as u32).wrapping_mul(8));
                            let to = data.wrapping_add((removed as u32).wrapping_mul(8));
                            for word in 0..2u32 {
                                let value = e.mem.u32(from + 4 * word);
                                e.mem.set_u32(to + 4 * word, value);
                            }
                        }
                    }
                    break;
                }
                j += 1;
                entry = entry.wrapping_add(8);
                if j >= e.mem.i32(a + 4) {
                    break;
                }
            }
        }
        if !linked {
            i += 1;
            start += 1;
        }
        if i >= e.mem.i32(a + 4) {
            return;
        }
    }
}

// Typed from 00e12890
pub fn collects_and_sorts_the_triangles(e: &mut Engine, this: Ptr, array: Ptr, reset: u8) {
    let t = this.addr();
    let a = array.addr();
    e.mem.set_u32(a + 4, 0);
    let count = e.mem.i32(t + 0x30);
    let allocator = memory_allocator(e);
    let capacity = (e.mem.u32(a + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(a), count, 4u32 as i32)
        );
    }
    let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        if reset != 0 {
            e.mem.set_u32(triangle + TRIANGLE_PART, 0xffff_ffff);
        }
        let size = e.mem.u32(a + 4);
        let data = e.mem.u32(a);
        e.mem.set_u32(data + size * 4, triangle);
        e.mem.set_u32(a + 4, size + 1);
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    let size = e.mem.i32(a + 4);
    if size > 1 {
        let data = e.mem.u32(a);
        e.call(0x00e2_2a50, &args![data, 0u32, size - 1, 0u32]);
    }
}

// Typed from 00e13870
pub fn takes_the_determinant_of_the_edge_vectors(e: &mut Engine, triangle: Ptr, index: u32) -> f32 {
    let t = triangle.addr();
    let link = e.mem.u32(t + TRIANGLE_LINK_0 + 4 * index);
    let neighbour_index = link & 3;
    let neighbour = link & 0xffff_fffc;
    if neighbour == 0 {
        return 0.0;
    }
    let own = e.mem.u32(t + 8 + 4 * index);
    let p = load_vec(e, own + VERTEX_POSITION);
    let other = e.mem.u32(neighbour + 8 + 4 * neighbour_index);
    let q = load_vec(e, other + VERTEX_POSITION);
    let previous = (0x12i32 >> ((2 * index) & 31)) as u32 & 3;
    let neighbour_previous = (0x12i32 >> ((2 * neighbour_index) & 31)) as u32 & 3;
    let own_previous = e.mem.u32(t + 8 + 4 * previous);
    let r = load_vec(e, own_previous + VERTEX_POSITION);
    let far = e.mem.u32(neighbour + 8 + 4 * neighbour_previous);
    let s = load_vec(e, far + VERTEX_POSITION);
    e.with_stack(0x40, |e, frame| {
        let columns = frame.addr();
        store_vec(e, columns, sub_ps(q, p));
        store_vec(e, columns + 0x10, sub_ps(r, p));
        store_vec(e, columns + 0x20, sub_ps(s, p));
        let at = e
            .call(GET_DETERMINANT, &args![columns, columns + 0x30])
            .u32();
        x87_quiet(e.mem.f32(at))
    })
}

// Typed from 00e22640
pub fn appends_eight_byte_elements(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    source: u32,
    count: i32,
) {
    let array = this.addr();
    let new_size = array_reserve_for_append(e, allocator, array, count, 8);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let mut destination = data.wrapping_add(size.wrapping_mul(8));
    let mut from = source;
    let mut remaining = count;
    while remaining > 0 {
        if destination != 0 {
            let low = e.mem.u32(from);
            e.mem.set_u32(destination, low);
            let high = e.mem.u32(from + 4);
            e.mem.set_u32(destination + 4, high);
        }
        destination = destination.wrapping_add(8);
        from = from.wrapping_add(8);
        remaining -= 1;
    }
    e.mem.set_i32(array + 4, new_size);
}

// Typed from 00e229f0
pub fn appends_words(e: &mut Engine, this: Ptr, allocator: u32, source: u32, count: i32) {
    let array = this.addr();
    let new_size = array_reserve_for_append(e, allocator, array, count, 4);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let mut destination = data.wrapping_add(size.wrapping_mul(4));
    let mut from = source;
    let mut remaining = count;
    while remaining > 0 {
        let value = e.mem.u32(from);
        e.mem.set_u32(destination, value);
        destination = destination.wrapping_add(4);
        from = from.wrapping_add(4);
        remaining -= 1;
    }
    e.mem.set_i32(array + 4, new_size);
}

// Typed from 00e22c80
pub fn fills_a_three_word_record(e: &mut Engine, this: Ptr, first: u32, pair: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), first);
    let low = e.mem.u32(pair.addr());
    let high = e.mem.u32(pair.addr() + 4);
    e.mem.set_u32(this.addr() + 4, low);
    e.mem.set_u32(this.addr() + 8, high);
    this
}

// Typed from 00e22ca0
pub fn initialises_the_record_and_its_static_pair_once(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    let large = e.mem.u32(0x0104_da48);
    for offset in [0u32, 0x10, 0x20] {
        for word in 0..4 {
            let value = e.mem.u32(ZERO_VECTOR + 4 * word);
            e.mem.set_u32(t + offset + 4 * word, value);
        }
    }
    e.mem.set_u32(t + 0x40, x87_quiet_bits(large));
    e.mem.set_u8(t + 0x44, 0);
    e.mem.set_u32(t + 0x48, 0);
    let (low, high) = static_zero_pair(e);
    e.mem.set_u32(t + 0x4c, low);
    e.mem.set_u32(t + 0x50, high);
    this
}

// Typed from 00e22ec0
pub fn copies_the_vertex_payload(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    for word in 0..14u32 {
        let value = e.mem.u32(source.addr() + 0x10 + 4 * word);
        e.mem.set_u32(this.addr() + 0x10 + 4 * word, value);
    }
    this
}

// Typed from 00e22f20
pub fn copies_the_triangle_payload(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    for word in 0..15u32 {
        let value = e.mem.u32(source.addr() + 8 + 4 * word);
        e.mem.set_u32(this.addr() + 8 + 4 * word, value);
    }
    this
}

// Typed from 00e23080
pub fn copies_the_element_including_both_halfwords(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let t = this.addr();
    let s = source.addr();
    for word in 0..6u32 {
        let value = e.mem.u32(s + 8 + 4 * word);
        e.mem.set_u32(t + 8 + 4 * word, value);
    }
    let destination = e.mem.u16(t + 0x20);
    let step_one = destination ^ ((destination ^ e.mem.u16(s + 0x20)) & 7);
    e.mem.set_u16(t + 0x20, step_one);
    let step_two = ((e.mem.u16(s + 0x20) ^ step_one) & 8) ^ step_one;
    e.mem.set_u16(t + 0x20, step_two);
    let step_three = ((e.mem.u16(s + 0x20) ^ step_two) & 0xf) ^ e.mem.u16(s + 0x20);
    e.mem.set_u16(t + 0x20, step_three);
    let tail = e.mem.u16(s + 0x22);
    e.mem.set_u16(t + 0x22, tail);
    this
}

// Typed from 00e235d0
pub fn empties_the_element_array_and_releases_the_element(e: &mut Engine, this: Ptr) -> u32 {
    pool_new_block(e, this.addr(), 0x388, 0x1c)
}

// Typed from 00e23900
pub fn matches_both_vertices_of_the_key(e: &mut Engine, this: Ptr, edge: Ptr) -> u32 {
    let triangle = e.mem.u32(edge.addr());
    if triangle == 0 {
        return 0;
    }
    let table = e.mem.u32(this.addr() + 0x24c);
    if table == 0 {
        return 0;
    }
    let index = e.mem.u32(edge.addr() + 4);
    let vertex_a = e.mem.u32(triangle + 8 + 4 * index);
    let next = (9i32 >> ((2 * index) & 31)) as u32 & 3;
    let vertex_b = e.mem.u32(triangle + 8 + 4 * next);
    let first = e
        .mem
        .u32(vertex_a + 0xc)
        .wrapping_mul(0x0034_42a5)
        .wrapping_add(e.mem.u32(vertex_a + 8).wrapping_mul(0x2152_8000));
    let second = e
        .mem
        .u32(vertex_b + 0xc)
        .wrapping_mul(0x0019_58e9)
        .wrapping_sub(e.mem.u32(vertex_b + 8).wrapping_mul(0x538b_8000));
    let bucket_count = e.mem.u32(table + 4);
    let bucket = (first ^ second) % bucket_count;
    let bucket_address = e.mem.u32(table).wrapping_add(bucket.wrapping_mul(12));
    let size = e.mem.i32(bucket_address + 4);
    if size <= 0 {
        return 0;
    }
    let entries = e.mem.u32(bucket_address);
    let mut entry = entries;
    let mut position = 0;
    while position < size {
        if e.mem.u32(entry) == vertex_a && e.mem.u32(entry + 4) == vertex_b {
            return e.mem.u32(entry + 8);
        }
        position += 1;
        entry = entry.wrapping_add(12);
    }
    0
}

// Typed from 00e23a60
pub fn copies_an_array_of_words_growing_the_destination(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let t = this.addr();
    let s = source.addr();
    let allocator = memory_allocator(e);
    let capacity_word = e.mem.u32(t + 8);
    let capacity = capacity_word & 0x3fff_ffff;
    let size = e.mem.i32(s + 4);
    if (capacity as i32) < size {
        if (capacity_word as i32) >= 0 {
            let data = e.mem.u32(t);
            e.vcall(allocator, 0x10, &args![data, capacity.wrapping_mul(4)]);
        }
        e.with_stack(4, |e, request| {
            e.mem.set_u32(request.addr(), (size as u32).wrapping_mul(4));
            let storage = e.vcall(allocator, 0x0c, &args![request]).u32();
            e.mem.set_u32(t, storage);
            let granted = e.mem.i32(request.addr());
            // CDQ; AND EDX,3; ADD EAX,EDX; SAR EAX,2: a signed division by 4.
            let rounded = granted.wrapping_add((granted >> 31) & 3) >> 2;
            e.mem.set_i32(t + 8, rounded);
        });
    }
    let count = e.mem.i32(s + 4);
    e.mem.set_i32(t + 4, count);
    let from = e.mem.u32(s);
    let to = e.mem.u32(t);
    for word in 0..count.max(0) as u32 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
    this
}

// Typed from 00e23af0
pub fn empties_the_array_of_0x40_byte_elements(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let t = this.addr();
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(t + 8);
    e.mem.set_u32(t + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(t);
        let bytes = (capacity & 0x3fff_ffff) << 6;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(t, 0);
    e.mem.set_u32(t + 8, 0x8000_0000);
    if flags & 1 != 0 {
        let allocator = memory_allocator(e);
        e.vcall(allocator, 8, &args![this, 0xcu32]);
    }
    this
}

// Typed from 00e24760
pub fn empties_the_array_at_plus_4(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(t + 0xc);
    e.mem.set_u32(t + 8, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(t + 4);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(t + 0xc, 0x8000_0000);
    e.mem.set_u32(t + 4, 0);
}

// Typed from 00e24e40
pub fn empties_the_element_array_and_releases_the_element_ov2(
    e: &mut Engine,
    this: Ptr,
    element: u32,
) {
    if element == 0 {
        return;
    }
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(element + 8);
    e.mem.set_u32(element + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(element);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(element, 0);
    e.mem.set_u32(element + 8, 0x8000_0000);
    pool_release(e, this.addr(), element, 0x388, 0x1c, 0x00e2_4f01);
}

// Typed from 00e25ba0
pub fn makes_the_edge_table_of_1031_buckets(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let allocator = memory_allocator(e);
    let table = e.vcall(allocator, 4, &args![0x10u32]).u32();
    if table == 0 {
        e.mem.set_u32(t + 0x24c, 0);
        return;
    }
    e.mem.set_u32(table, 0);
    e.mem.set_u32(table + 8, 0x8000_0000);
    e.mem.set_u32(table + 4, 0);
    e.mem.set_u32(table + 0xc, 0);
    let allocator = memory_allocator(e);
    let mut capacity = (e.mem.u32(table + 8) & 0x3fff_ffff) as i32;
    if capacity < 0x407 {
        capacity = capacity.wrapping_add(capacity);
        if capacity <= 0x407 {
            capacity = 0x407;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(table),
                capacity,
                0xcu32 as i32
            )
        );
    }
    let size = e.mem.i32(table + 4);
    let data = e.mem.u32(table);
    let surplus = size - 0x407;
    let mut buckets = data.wrapping_add(0x3054);
    if surplus > 0 {
        // Unreachable: the size was set to 0 above.
        for _ in 0..surplus {
            let bucket_allocator = memory_allocator(e);
            let bucket_capacity = e.mem.u32(buckets + 8);
            e.mem.set_u32(buckets + 4, 0);
            array_free_storage_with_capacity(e, bucket_allocator, buckets, bucket_capacity, 12);
            e.mem.set_u32(buckets, 0);
            e.mem.set_u32(buckets + 8, 0x8000_0000);
            buckets = buckets.wrapping_add(12);
        }
    }
    let size = e.mem.i32(table + 4);
    let data = e.mem.u32(table);
    let mut slot = data.wrapping_add((size as u32).wrapping_mul(12));
    for _ in 0..(0x407 - size).max(0) {
        if slot != 0 {
            e.mem.set_u32(slot, 0);
            e.mem.set_u32(slot + 4, 0);
            e.mem.set_u32(slot + 8, 0x8000_0000);
        }
        slot = slot.wrapping_add(12);
    }
    e.mem.set_u32(table + 4, 0x407);
    let data = e.mem.u32(table);
    for bucket in 0..0x407u32 {
        e.mem.set_u32(data + bucket * 12 + 4, 0);
    }
    e.mem.set_u32(t + 0x24c, table);
}

// Typed from 00e25f00
pub fn empties_the_nested_arrays(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let t = this.addr();
    let allocator = memory_allocator(e);
    let size = e.mem.i32(t + 4);
    let data = e.mem.u32(t);
    if size > 0 {
        let mut entry = data;
        let mut remaining = size;
        while remaining != 0 {
            let entry_allocator = memory_allocator(e);
            let capacity = e.mem.u32(entry + 8);
            e.mem.set_u32(entry + 4, 0);
            if (capacity as i32) >= 0 {
                let storage = e.mem.u32(entry);
                let bytes = (capacity & 0x3fff_ffff).wrapping_mul(12);
                e.vcall(entry_allocator, 0x10, &args![storage, bytes]);
            }
            e.mem.set_u32(entry, 0);
            e.mem.set_u32(entry + 8, 0x8000_0000);
            entry += 12;
            remaining -= 1;
        }
    }
    let capacity = e.mem.u32(t + 8);
    e.mem.set_u32(t + 4, 0);
    if (capacity as i32) >= 0 {
        let storage = e.mem.u32(t);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(12);
        e.vcall(allocator, 0x10, &args![storage, bytes]);
    }
    e.mem.set_u32(t, 0);
    e.mem.set_u32(t + 8, 0x8000_0000);
    if flags & 1 != 0 {
        let allocator = memory_allocator(e);
        e.vcall(allocator, 8, &args![this, 0x10u32]);
    }
    this
}

// Typed from 00e25fb0
pub fn runs_the_apply_step_for_each_flagged_record(
    e: &mut Engine,
    this: Ptr,
    triangle: u32,
    index: u32,
    records: Ptr,
) {
    let mut record = records.addr();
    e.with_stack(8, |e, pair| {
        e.mem.set_u32(pair.addr(), triangle);
        e.mem.set_u32(pair.addr() + 4, index);
        for _ in 0..2 {
            if e.mem.u8(record) != 0 {
                e.call(0x00e2_5cd0, &args![this, pair, record + 4]);
            }
            let current = e.mem.u32(pair.addr());
            let slot = e.mem.u32(pair.addr() + 4);
            match follow_link(e, current, slot) {
                Some(next) => {
                    e.mem.set_u32(pair.addr(), next.0);
                    e.mem.set_u32(pair.addr() + 4, next.1);
                }
                None => return,
            }
            record += 0x20;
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
