use super::load_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ELEMENT_NEXT: u32 = 0;
const HK_MAP_INSERT: u32 = 0x00cb_1870;
const HK_MAP_NO_EFFECT: u32 = 0x00a2_9680;
const MESH_TRIANGLE_HEAD: u32 = 0x2c;
const MESH_VERTEX_POOL: u32 = 0x08;
const TRIANGLE_INDEX: u32 = 0x30;
const TRIANGLE_VERTEX_0: u32 = 0x08;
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
fn hk_map_next_slot(e: &Engine, map: u32, start: i32) -> i32 {
    let mask = e.mem.i32(map + 8);
    let data = e.mem.u32(map);
    let mut index = start;
    while index <= mask
        && e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(8))) == 0xffff_ffff
    {
        index += 1;
    }
    index
}
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn pool_link_front(e: &mut Engine, pool: u32, element: u32) {
    e.mem.set_u32(element + ELEMENT_PREVIOUS, 0);
    let head = e.mem.u32(pool + POOL_HEAD);
    e.mem.set_u32(element + ELEMENT_NEXT, head);
    let head = e.mem.u32(pool + POOL_HEAD);
    if head != 0 {
        e.mem.set_u32(head + ELEMENT_PREVIOUS, element);
    }
    let count = e.mem.u32(pool + POOL_COUNT);
    e.mem.set_u32(pool + POOL_COUNT, count.wrapping_add(1));
    e.mem.set_u32(pool + POOL_HEAD, element);
}
fn pool_take_element(
    e: &mut Engine,
    pool: u32,
    block_size: u32,
    new_block: impl FnOnce(&mut Engine) -> u32,
) -> u32 {
    let free_head = block_size - 8;
    let mut block = 0;
    let mut usable = false;
    if e.mem.i32(pool + 4) != 0 {
        let data = e.mem.u32(pool);
        block = e.mem.u32(data);
        usable = e.mem.u32(block + free_head) != 0;
    }
    if !usable {
        block = new_block(e);
    }
    let element = e.mem.u32(block + free_head);
    let next_free = e.mem.u32(element);
    let live = e.mem.u32(block + free_head + 4);
    e.mem.set_u32(block + free_head + 4, live.wrapping_add(1));
    e.mem.set_u32(block + free_head, next_free);
    element
}
fn release_array_block(e: &mut Engine, block: u32, element_bytes: u32) {
    let allocator = memory_allocator(e);
    e.mem.set_u32(block + 4, 0);
    array_free_storage(e, allocator, block, element_bytes);
    e.mem.set_u32(block, 0);
    e.mem.set_u32(block + 8, 0x8000_0000);
    let allocator = memory_allocator(e);
    e.vcall(allocator, 8, &args![block, 0xcu32]);
}
const ELEMENT_PREVIOUS: u32 = 4;
const POOL_COUNT: u32 = 0x10;
const POOL_HEAD: u32 = 0x0c;
fn array_free_storage(e: &mut Engine, allocator: u32, array: u32, element_bytes: u32) {
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_bytes);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
const MESH_TRIANGLE_POOL: u32 = 0x20;
const MESH_VERTEX_HEAD: u32 = 0x14;
const TRIANGLE_LINK_0: u32 = 0x14;
fn finish_local_hk_map(e: &mut Engine, map: u32) {
    let allocator = memory_allocator(e);
    typed_call!(
        FAMILY,
        0x00cb_1a90,
        crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(
            e,
            Ptr::new(map),
            Ptr::new(allocator)
        )
    );
    e.call(HK_MAP_NO_EFFECT, &args![map]);
}
fn local_hk_map(e: &mut Engine, map: u32) {
    hk_map_init(e, map);
    let allocator = memory_allocator(e);
    typed_call!(
        FAMILY,
        0x00cb_1fe0,
        crate::havok::group_ops::hkmap::hk_map_base_u32_reserve(
            e,
            Ptr::new(map),
            Ptr::new(allocator),
            0u32 as i32
        )
    );
}
fn hk_map_init(e: &mut Engine, map: u32) {
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
}
const MESH_TRIANGLE_COUNT: u32 = 0x30;
const TRIANGLE_PLANE: u32 = 0x20;
const TRIANGLE_VERTEX_1: u32 = 0x0c;
const TRIANGLE_VERTEX_2: u32 = 0x10;
const VERTEX_POSITION: u32 = 0x10;
fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn array_push_pair(e: &mut Engine, array: u32, first: u32, second: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 8u32 as i32)
        );
    }
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    let slot = data.wrapping_add(size.wrapping_mul(8));
    if slot != 0 {
        e.mem.set_u32(slot, first);
        e.mem.set_u32(slot + 4, second);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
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
fn link_to_static_pair(e: &mut Engine, triangle: u32, edge: u32) {
    let (target, target_edge) = static_zero_pair(e);
    e.mem.set_u32(
        triangle + TRIANGLE_LINK_0 + edge.wrapping_mul(4),
        target_edge.wrapping_add(target),
    );
    let target = e.mem.u32(0x0126_ebe8);
    if target != 0 {
        let target_edge = e.mem.u32(0x0126_ebec);
        e.mem.set_u32(
            target
                .wrapping_add(TRIANGLE_LINK_0)
                .wrapping_add(target_edge.wrapping_mul(4)),
            edge.wrapping_add(triangle),
        );
    }
}

fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn next_corner(k: u32) -> u32 {
    (9i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}
fn parity_even(masked: u8) -> bool {
    masked.count_ones() % 2 == 0
}
fn store_vec(e: &mut Engine, addr: u32, value: Vec4) {
    for (lane, word) in value.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}
fn sum_of_three(p: Vec4) -> f32 {
    p[2] + (p[1] + p[0])
}
type Vec4 = [f32; 4];
fn static_zero_pair(e: &mut Engine) -> (u32, u32) {
    if e.mem.u8(0x0126_ebf0) & 1 == 0 {
        let guard = e.mem.u32(0x0126_ebf0);
        e.mem.set_u32(0x0126_ebf0, guard | 1);
        e.mem.set_u32(0x0126_ebe8, 0);
        e.mem.set_u32(0x0126_ebec, 0);
    }
    (e.mem.u32(0x0126_ebe8), e.mem.u32(0x0126_ebec))
}
const CUT_PRODUCT_LIMIT: u32 = 0x0101_2060;
const ZERO_VECTOR: u32 = 0x0126_7e30;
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
fn copy_vec(e: &mut Engine, destination: u32, source: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(source + 4 * lane);
        e.mem.set_u32(destination + 4 * lane, word);
    }
}
fn previous_corner(k: u32) -> u32 {
    (0x12i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn unlink_from_pool(e: &mut Engine, pool: u32, element: u32) {
    let next = e.mem.u32(element + ELEMENT_NEXT);
    let previous = e.mem.u32(element + ELEMENT_PREVIOUS);
    if next != 0 {
        e.mem.set_u32(next + ELEMENT_PREVIOUS, previous);
    }
    if previous != 0 {
        e.mem.set_u32(previous + ELEMENT_NEXT, next);
    } else {
        e.mem.set_u32(pool + POOL_HEAD, next);
    }
    let count = e.mem.u32(pool + POOL_COUNT);
    e.mem.set_u32(pool + POOL_COUNT, count.wrapping_sub(1));
}
const INVALID_TRIANGLES_TEXT: u32 = 0x010e_b0a4;
const NODE_MANAGER_DESTRUCTOR: u32 = 0x00d9_c010;
const NORMALIZED_TOLERANCE: u32 = 0x0101_41cc;
const QUERY_AABB: u32 = 0x00d1_d570;
const REMOVING_TEXT: u32 = 0x010e_b098;
const TREE_CLEAR: u32 = 0x00d9_be30;
const TREE_CONSTRUCTOR: u32 = 0x00d9_c110;
const TREE_INSERT: u32 = 0x00d9_d110;
const TREE_VTABLE_AFTER: u32 = 0x010d_40a4;
const WELDING_POLICY_VTABLE: u32 = 0x010e_ad18;
fn append_edge_bucket(e: &Engine, buckets: u32, first: u32, second: u32) -> u32 {
    let (low, high) = if (first as i32) <= (second as i32) {
        (first, second)
    } else {
        (second, first)
    };
    let mixed = (low.wrapping_mul(0x02b7_43e5) ^ high.wrapping_mul(0x05b2_3451)) as i32;
    let index = ((mixed % 0x0054_e9d7) as u32) % e.mem.u32(buckets + 4);
    e.mem.u32(buckets).wrapping_add(index.wrapping_mul(12))
}
fn clear_edge_buckets(e: &mut Engine, first: u32, count: i32) {
    for index in 0..count.max(0) as u32 {
        let bucket = first + 12 * index;
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(bucket + 8);
        e.mem.set_u32(bucket + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(bucket);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(20);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(bucket, 0);
        e.mem.set_u32(bucket + 8, 0x8000_0000);
    }
}
fn is_normalized_3(e: &mut Engine, vector: u32, flag: u32, tolerance: u32) -> bool {
    let at = e
        .call(IS_NORMALIZED_3, &args![vector, flag, tolerance])
        .u32();
    e.mem.u8(at) != 0
}
fn report_message(e: &mut Engine, pieces: &[ReportPiece], line: u32) {
    e.with_stack(0x220, |e, frame| {
        let object = frame.addr();
        let buffer = frame.addr() + 0x10;
        typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(object), buffer, 0x200u32));
        let mut stream = object;
        for piece in pieces {
            stream = match piece {
                ReportPiece::Text(text) => {
                    typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(stream), Ptr::new(*text))).addr()
                }
                ReportPiece::Int(value) => e
                    .call(STRING_BUFFER_APPEND_INT, &args![stream, *value])
                    .u32(),
            };
        }
        let reporter = e.mem.u32(ERROR_REPORTER);
        e.vcall(
            reporter,
            0x0c,
            &args![0u32, 0xffff_ffffu32, buffer, MESH_SOURCE_FILE, line],
        );
        typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(object)));
    });
}
const ERROR_REPORTER: u32 = 0x0126_8360;
const IS_NORMALIZED_3: u32 = 0x00c7_f520;
const MESH_SOURCE_FILE: u32 = 0x010e_aeb4;
const STRING_BUFFER_APPEND_INT: u32 = 0x00cc_0280;
fn edge_table_bucket(e: &Engine, table: u32, hash: u32) -> u32 {
    let bucket = hash % e.mem.u32(table + 4);
    e.mem.u32(table).wrapping_add(bucket.wrapping_mul(12))
}
fn find_edge_entry(e: &Engine, bucket: u32, vertex_a: u32, vertex_b: u32) -> Option<i32> {
    let size = e.mem.i32(bucket + 4);
    if size <= 0 {
        return None;
    }
    let entries = e.mem.u32(bucket);
    (0..size).find(|&position| {
        let entry = entries.wrapping_add(12 * position as u32);
        e.mem.u32(entry) == vertex_a && e.mem.u32(entry + 4) == vertex_b
    })
}
// Typed from 00e18b70
pub fn mesh_segregate_vertices_based_on_part_id(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    let parts = typed_call!(
        FAMILY,
        0x00e1_1960,
        crate::havok::dispatch_ops::hkgpmesh::is_one_more_than_the_largest_triangle_word(e, this)
    );
    let mut made = 0u32;
    e.with_stack(0x10, |e, map| {
        let map = map.addr();
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let allocator = memory_allocator(e);
        typed_call!(FAMILY,0x00cb_1fe0, crate::havok::group_ops::hkmap::hk_map_base_u32_reserve(e, Ptr::new(map), Ptr::new(allocator), 0u32 as i32));
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            for corner in 0..3u32 {
                let slot = triangle + TRIANGLE_VERTEX_0 + 4 * corner;
                let vertex = e.mem.u32(slot);
                let mut array = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(map), vertex, 0u32));
                if array == 0 {
                    let allocator = memory_allocator(e);
                    let block = e.vcall(allocator, 4, &args![0xcu32]).u32();
                    if block != 0 {
                        e.mem.set_u32(block, 0);
                        e.mem.set_u32(block + 4, 0);
                        e.mem.set_u32(block + 8, 0x8000_0000);
                        array = block;
                    }
                    let allocator = memory_allocator(e);
                    array_reserve_for_append(e, allocator, array, parts, 4);
                    let size = e.mem.i32(array + 4);
                    let data = e.mem.u32(array);
                    let missing = parts.wrapping_sub(size);
                    let mut fill = data.wrapping_add((size as u32).wrapping_mul(4));
                    if missing > 0 {
                        for _ in 0..missing {
                            e.mem.set_u32(fill, 0);
                            fill = fill.wrapping_add(4);
                        }
                    }
                    e.mem.set_i32(array + 4, parts);
                    let key = e.mem.u32(slot);
                    let allocator = memory_allocator(e);
                    e.call(HK_MAP_INSERT, &args![map, allocator, key, array]);
                }
                let vertex = e.mem.u32(slot);
                let part = e.mem.u32(triangle + TRIANGLE_INDEX);
                let data = e.mem.u32(array);
                e.mem
                    .set_u32(data.wrapping_add(part.wrapping_mul(4)), vertex);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let mut slot = hk_map_next_slot(e, map, 0);
        while slot <= e.mem.i32(map + 8) {
            let data = e.mem.u32(map);
            let array = e
                .mem
                .u32(data.wrapping_add((slot as u32).wrapping_mul(8)) + 4);
            let mut first = 0u32;
            let mut index = 0u32;
            while (index as i32) < e.mem.i32(array + 4) {
                let words = e.mem.u32(array);
                let entry = words.wrapping_add(4 * index);
                if e.mem.u32(entry) != 0 {
                    if first == 0 {
                        first = e.mem.u32(entry);
                    } else {
                        let pool = t + MESH_VERTEX_POOL;
                        let element = pool_take_element(e, pool, 0xa08, |e| {
                            typed_call!(FAMILY,0x00e2_3530, crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(e, Ptr::new(pool)))
                        });
                        for word in 0..14u32 {
                            let value = e.mem.u32(first + 0x10 + 4 * word);
                            e.mem.set_u32(element + 0x10 + 4 * word, value);
                        }
                        pool_link_front(e, pool, element);
                        made = made.wrapping_add(1);
                        let words = e.mem.u32(array);
                        e.mem.set_u32(words.wrapping_add(4 * index), element);
                    }
                }
                index += 1;
            }
            slot = hk_map_next_slot(e, map, slot + 1);
        }
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            for corner in 0..3u32 {
                let slot = triangle + TRIANGLE_VERTEX_0 + 4 * corner;
                let vertex = e.mem.u32(slot);
                let array = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(map), vertex, 0u32));
                let part = e.mem.u32(triangle + TRIANGLE_INDEX);
                let data = e.mem.u32(array);
                let replacement = e.mem.u32(data.wrapping_add(part.wrapping_mul(4)));
                e.mem.set_u32(slot, replacement);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let mut slot = hk_map_next_slot(e, map, 0);
        while slot <= e.mem.i32(map + 8) {
            let data = e.mem.u32(map);
            let array = e
                .mem
                .u32(data.wrapping_add((slot as u32).wrapping_mul(8)) + 4);
            if array != 0 {
                release_array_block(e, array, 4);
            }
            slot = hk_map_next_slot(e, map, slot + 1);
        }
        let allocator = memory_allocator(e);
        typed_call!(FAMILY,0x00cb_1a90, crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(e, Ptr::new(map), Ptr::new(allocator)));
        e.call(HK_MAP_NO_EFFECT, &args![map]);
    });
    made
}

// Typed from 00e192c0
pub fn mesh_append(e: &mut Engine, this: Ptr, other: Ptr) {
    let t = this.addr();
    let o = other.addr();
    e.with_stack(0x20, |e, frame| {
        let vertex_map = frame.addr();
        let link_map = frame.addr() + 0x10;
        local_hk_map(e, vertex_map);
        local_hk_map(e, link_map);
        let mut vertex = e.mem.u32(o + MESH_VERTEX_HEAD);
        while vertex != 0 {
            let pool = t + MESH_VERTEX_POOL;
            let element =
                pool_take_element(e, pool, 0xa08, |e| typed_call!(FAMILY,0x00e2_3530, crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(e, Ptr::new(pool))));
            for word in 0..14u32 {
                let value = e.mem.u32(vertex + 0x10 + 4 * word);
                e.mem.set_u32(element + 0x10 + 4 * word, value);
            }
            pool_link_front(e, pool, element);
            let allocator = memory_allocator(e);
            e.call(
                HK_MAP_INSERT,
                &args![vertex_map, allocator, vertex, element],
            );
            vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        }
        let mut source = e.mem.u32(o + MESH_TRIANGLE_HEAD);
        while source != 0 {
            let pool = t + MESH_TRIANGLE_POOL;
            let element =
                pool_take_element(e, pool, 0xa08, |e| typed_call!(FAMILY,0x00e2_3530, crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(e, Ptr::new(pool))));
            for word in 0..15u32 {
                let value = e.mem.u32(source + 8 + 4 * word);
                e.mem.set_u32(element + 8 + 4 * word, value);
            }
            pool_link_front(e, pool, element);
            for corner in 0..3u32 {
                let old = e.mem.u32(element + TRIANGLE_VERTEX_0 + 4 * corner);
                let new = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(vertex_map), old, 0u32));
                e.mem.set_u32(element + TRIANGLE_VERTEX_0 + 4 * corner, new);
            }
            let delta = element.wrapping_sub(source);
            let mut key = source;
            for slot in 0..3u32 {
                let link_slot = element + TRIANGLE_LINK_0 + 4 * slot;
                let link = e.mem.u32(link_slot);
                if link & 0xffff_fffc != 0 {
                    let old = (link & 3).wrapping_add(link & 0xffff_fffc);
                    let mapped = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(link_map), old, 0u32));
                    let mapped_edge = mapped & 3;
                    let mapped_triangle = mapped & 0xffff_fffc;
                    if mapped_triangle == 0 {
                        let allocator = memory_allocator(e);
                        e.call(
                            HK_MAP_INSERT,
                            &args![link_map, allocator, key, key.wrapping_add(delta)],
                        );
                    } else {
                        typed_call!(FAMILY,0x00cb_1fb0, crate::havok::group_ops::hkmap::remove_by_key_answers_whether_the_key_was_there(e, Ptr::new(link_map), key));
                        e.mem
                            .set_u32(link_slot, mapped_edge.wrapping_add(mapped_triangle));
                        e.mem.set_u32(
                            mapped_triangle + TRIANGLE_LINK_0 + 4 * mapped_edge,
                            delta.wrapping_add(key),
                        );
                    }
                }
                key = key.wrapping_add(1);
            }
            source = e.mem.u32(source + ELEMENT_NEXT);
        }
        typed_call!(FAMILY,0x00e1_14c0, crate::havok::dispatch_ops::hkgpmesh::deletes_the_convex_hull_and_clears_the_field(e, this));
        finish_local_hk_map(e, link_map);
        finish_local_hk_map(e, vertex_map);
    });
}

// Typed from 00e195c0
pub fn adds_a_degenerate_triangle_for_each_sharp_edge(
    e: &mut Engine,
    this: Ptr,
    threshold: f32,
    offset: f32,
    other: Ptr,
) {
    let t = this.addr();
    let o = other.addr();
    e.with_stack(0x80, |e, frame| {
        let pairs = frame.addr();
        let floats = frame.addr() + 0x10;
        // The uninitialised stack the exe copies words from.
        let scratch = frame.addr() + 0x20;
        e.mem.set_u32(pairs, 0);
        e.mem.set_u32(pairs + 4, 0);
        e.mem.set_u32(floats, 0);
        e.mem.set_u32(floats + 4, 0);
        e.mem.set_u32(pairs + 8, 0x8000_0000);
        e.mem.set_u32(floats + 8, 0x8000_0000);
        let count = e.mem.i32(o + MESH_TRIANGLE_COUNT).wrapping_mul(3);
        let allocator = memory_allocator(e);
        array_reserve_for_append(e, allocator, pairs, count, 8);
        let count = e.mem.i32(o + MESH_TRIANGLE_COUNT).wrapping_mul(3);
        let allocator = memory_allocator(e);
        array_reserve_for_append(e, allocator, floats, count, 4);
        let mut triangle = e.mem.u32(o + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            for k in 0..3u32 {
                let start = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * k);
                let end = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(k));
                let link_slot = triangle + TRIANGLE_LINK_0 + 4 * k;
                let mut left_to_neighbour = false;
                for lane in 0..3u32 {
                    let from = x87_load32(e.mem.u32(start + VERTEX_POSITION + 4 * lane));
                    let to = x87_load32(e.mem.u32(end + VERTEX_POSITION + 4 * lane));
                    if fcom_ah(to, from) & 0x41 == 0 {
                        break;
                    }
                    if !parity_even(fcom_ah(to, from) & 0x05) {
                        left_to_neighbour = e.mem.u32(link_slot) & 0xffff_fffc != 0;
                        break;
                    }
                }
                if left_to_neighbour || e.mem.u32(link_slot) & 0xffff_fffc == 0 {
                    continue;
                }
                let determinant = typed_call!(
                    FAMILY,
                    0x00e1_3870,
                    crate::havok::dispatch_ops::hkgpmesh::takes_the_determinant_of_the_edge_vectors(
                        e,
                        Ptr::new(triangle),
                        k
                    )
                );
                let zero = e.mem.f32(0x0101_1d78);
                if fcom_ah(f64::from(determinant), f64::from(zero)) & 0x41 != 0 {
                    continue;
                }
                array_push_pair(e, pairs, triangle, k);
                let allocator = memory_allocator(e);
                let capacity = e.mem.u32(floats + 8) & 0x3fff_ffff;
                if e.mem.u32(floats + 4) == capacity {
                    typed_call!(
                        FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            Ptr::new(allocator),
                            Ptr::new(floats),
                            4u32 as i32
                        )
                    );
                }
                let size = e.mem.u32(floats + 4);
                let data = e.mem.u32(floats);
                e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), 0);
                e.mem.set_u32(floats + 4, size.wrapping_add(1));
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let total = e.mem.i32(pairs + 4);
        for index in 0..total.max(0) as u32 {
            let data = e.mem.u32(pairs);
            let owner = e.mem.u32(data + 8 * index);
            let edge = e.mem.u32(data + 8 * index + 4);
            let link = e.mem.u32(owner + TRIANGLE_LINK_0 + 4 * edge) & 0xffff_fffc;
            let dot = sum_of_three(mul_ps(
                load_vec(e, link + TRIANGLE_PLANE),
                load_vec(e, owner + TRIANGLE_PLANE),
            ));
            let angle = f64::from(typed_call!(
                FAMILY,
                0x00c7_4a70,
                crate::havok::maths::acos(e, x87_quiet(dot))
            ));
            let values = e.mem.u32(floats);
            e.mem
                .set_u32(values.wrapping_add(4 * index), store_float(angle));
        }
        let mut largest = 0u32;
        let values = e.mem.u32(floats);
        for index in 0..total.max(0) as u32 {
            let value = x87_quiet_bits(e.mem.u32(values.wrapping_add(4 * index)));
            let condition = fcom_ah(x87_load32(largest), x87_load32(value));
            if !parity_even(condition & 0x05) {
                largest = value;
            }
        }
        if total > 0 {
            for index in 0..total as u32 {
                let values = e.mem.u32(floats);
                let value = e.mem.u32(values.wrapping_add(4 * index));
                let scaled = store_float(rounded(x87_load32(value) / x87_load32(largest)));
                e.mem.set_u32(values.wrapping_add(4 * index), scaled);
            }
        }
        for index in 0..total.max(0) as u32 {
            let values = e.mem.u32(floats);
            let value = e.mem.u32(values.wrapping_add(4 * index));
            let condition = fcom_ah(x87_load32(threshold.to_bits()), x87_load32(value));
            if parity_even(condition & 0x05) {
                continue;
            }
            let data = e.mem.u32(pairs);
            let owner = e.mem.u32(data + 8 * index);
            let edge = e.mem.u32(data + 8 * index + 4);
            let first = e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * edge);
            let first_position = load_vec(e, first + VERTEX_POSITION);
            let first_normal = load_vec(e, first + 0x20);
            let second = e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
            let second_position = load_vec(e, second + VERTEX_POSITION);
            let second_normal = load_vec(e, second + 0x20);
            let moved_first = add_ps(mul_ps([offset; 4], first_normal), first_position);
            let moved_second = add_ps(mul_ps([offset; 4], second_normal), second_position);
            let vertex_pool = t + MESH_VERTEX_POOL;
            let mut made = [0u32; 2];
            for slot in made.iter_mut() {
                let element = pool_take_element(e, vertex_pool, 0xa08, |e| {
                    typed_call!(
                        FAMILY,
                        0x00e2_3530,
                        crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(
                            e,
                            Ptr::new(vertex_pool)
                        )
                    )
                });
                for word in 0..12u32 {
                    let value = e.mem.u32(scratch + 4 * word);
                    e.mem.set_u32(element + 0x10 + 4 * word, value);
                }
                e.mem.set_u32(element + 0x40, 0xffff_ffff);
                e.mem.set_u32(element + 0x44, 0xffff_ffff);
                pool_link_front(e, vertex_pool, element);
                *slot = element;
            }
            store_vec(e, made[0] + VERTEX_POSITION, moved_first);
            store_vec(e, made[1] + VERTEX_POSITION, moved_second);
            let triangle_pool = t + MESH_TRIANGLE_POOL;
            let element = pool_take_element(e, triangle_pool, 0xa08, |e| {
                typed_call!(
                    FAMILY,
                    0x00e2_3530,
                    crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(
                        e,
                        Ptr::new(triangle_pool)
                    )
                )
            });
            for word in 0..15u32 {
                let value = e.mem.u32(scratch + 4 * word);
                e.mem.set_u32(element + 8 + 4 * word, value);
            }
            pool_link_front(e, triangle_pool, element);
            e.mem.set_u32(element + TRIANGLE_VERTEX_0, made[0]);
            e.mem.set_u32(element + TRIANGLE_VERTEX_1, made[1]);
            e.mem.set_u32(element + TRIANGLE_VERTEX_2, made[0]);
            typed_call!(
                FAMILY,
                0x00e1_1910,
                crate::havok::link_ops::hkgpmesh::stores_the_plane_only_when_it_succeeds(
                    e,
                    this,
                    Ptr::new(element)
                )
            );
            for link in 0..3u32 {
                link_to_static_pair(e, element, link);
            }
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(floats + 4, 0);
        array_free_storage(e, allocator, floats, 4);
        e.mem.set_u32(floats, 0);
        e.mem.set_u32(floats + 8, 0x8000_0000);
        let allocator = memory_allocator(e);
        e.mem.set_u32(pairs + 4, 0);
        array_free_storage(e, allocator, pairs, 8);
    });
}

// Typed from 00e1b820
pub fn mesh_explode_parts(
    e: &mut Engine,
    this: Ptr,
    array: Ptr,
    collapse: u8,
    rebuild_hull: u8,
) -> i32 {
    let t = this.addr();
    let array = array.addr();
    let parts = typed_call!(
        FAMILY,
        0x00e1_1960,
        crate::havok::dispatch_ops::hkgpmesh::is_one_more_than_the_largest_triangle_word(e, this)
    );
    if parts == 0 {
        return 0;
    }
    e.with_stack(0x20, |e, frame| {
        let maps = frame.addr();
        let link_map = frame.addr() + 0xc;
        let limits = frame.addr() + 0x18;
        e.mem.set_u32(maps, 0);
        e.mem.set_u32(maps + 4, 0);
        e.mem.set_u32(maps + 8, 0x8000_0000);
        local_hk_map(e, link_map);
        let allocator = memory_allocator(e);
        let old_size = e.mem.u32(array + 4);
        array_reserve_for_append(e, allocator, array, parts, 4);
        let new_size = e.mem.u32(array + 4).wrapping_add(parts as u32);
        e.mem.set_u32(array + 4, new_size);
        let triangle_count = e.mem.u32(t + 0x30);
        let slots = e.mem.u32(array).wrapping_add(old_size.wrapping_mul(4));
        let allocator = memory_allocator(e);
        typed_call!(FAMILY,0x00cb_1fe0, crate::havok::group_ops::hkmap::hk_map_base_u32_reserve(e, Ptr::new(link_map), Ptr::new(allocator), triangle_count.wrapping_mul(3) as i32));
        let allocator = memory_allocator(e);
        array_reserve_for_append(e, allocator, maps, parts, 4);
        e.mem.set_u32(maps + 4, parts as u32);
        for index in 0..parts.max(0) as u32 {
            e.mem.set_u32(slots + 4 * index, 0);
            let allocator = memory_allocator(e);
            let map = e.vcall(allocator, 4, &args![0xcu32]).u32();
            if map != 0 {
                local_hk_map(e, map);
            }
            let data = e.mem.u32(maps);
            e.mem.set_u32(data + 4 * index, map);
        }
        let mut source = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while source != 0 {
            let part = e.mem.u32(source + TRIANGLE_INDEX);
            if part != 0xffff_ffff {
                let slot = slots.wrapping_add(part.wrapping_mul(4));
                if e.mem.u32(slot) == 0 {
                    let allocator = memory_allocator(e);
                    let block = e.vcall(allocator, 4, &args![0x110u32]).u32();
                    e.mem.set_u16(block + 4, 0x110);
                    let mesh = typed_call!(FAMILY,0x00e1_b750, crate::havok::scene_ops::hkgpmesh::hkgp_mesh_constructor(e, Ptr::new(block))).cast::<()>().addr();
                    e.mem.set_u32(slot, mesh);
                    let word = e.mem.u32(t + 0x38);
                    e.mem.set_u32(mesh + 0x38, word);
                }
                let mesh = e.mem.u32(slot);
                let part_index = e.mem.u32(source + TRIANGLE_INDEX);
                let part_map = e
                    .mem
                    .u32(e.mem.u32(maps).wrapping_add(part_index.wrapping_mul(4)));
                let pool = mesh + MESH_TRIANGLE_POOL;
                let element =
                    pool_take_element(e, pool, 0xa08, |e| typed_call!(FAMILY,0x00e2_3530, crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(e, Ptr::new(pool))));
                for word in 0..15u32 {
                    let value = e.mem.u32(source + 8 + 4 * word);
                    e.mem.set_u32(element + 8 + 4 * word, value);
                }
                pool_link_front(e, pool, element);
                let delta = source.wrapping_sub(element);
                for corner in 0..3u32 {
                    let old = e.mem.u32(source + TRIANGLE_VERTEX_0 + 4 * corner);
                    let mut vertex = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(part_map), old, 0u32));
                    if vertex == 0 {
                        let owner = e.mem.u32(slots.wrapping_add(part.wrapping_mul(4)));
                        let vertex_pool = owner + MESH_VERTEX_POOL;
                        vertex = pool_take_element(e, vertex_pool, 0xa08, |e| {
                            typed_call!(FAMILY,0x00e2_3530, crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(e, Ptr::new(vertex_pool)))
                        });
                        for word in 0..14u32 {
                            let value = e.mem.u32(old + 0x10 + 4 * word);
                            e.mem.set_u32(vertex + 0x10 + 4 * word, value);
                        }
                        pool_link_front(e, vertex_pool, vertex);
                        let allocator = memory_allocator(e);
                        e.call(HK_MAP_INSERT, &args![part_map, allocator, old, vertex]);
                    }
                    e.mem
                        .set_u32(element + TRIANGLE_VERTEX_0 + 4 * corner, vertex);
                    e.mem.set_u32(element + TRIANGLE_LINK_0 + 4 * corner, 0);
                }
                for edge in 0..3u32 {
                    let link = e.mem.u32(source + TRIANGLE_LINK_0 + 4 * edge);
                    let neighbour = link & 0xffff_fffc;
                    if neighbour == 0
                        || e.mem.u32(neighbour + TRIANGLE_INDEX)
                            != e.mem.u32(source + TRIANGLE_INDEX)
                    {
                        continue;
                    }
                    let old = (link & 3).wrapping_add(neighbour);
                    let mapped = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(link_map), old, 0u32));
                    let mapped_edge = mapped & 3;
                    let mapped_triangle = mapped & 0xffff_fffc;
                    let link_slot = element + TRIANGLE_LINK_0 + 4 * edge;
                    if mapped_triangle != 0 {
                        e.mem
                            .set_u32(link_slot, mapped_edge.wrapping_add(mapped_triangle));
                        e.mem.set_u32(
                            mapped_triangle + TRIANGLE_LINK_0 + 4 * mapped_edge,
                            element.wrapping_add(edge),
                        );
                        typed_call!(FAMILY,0x00cb_1fb0, crate::havok::group_ops::hkmap::remove_by_key_answers_whether_the_key_was_there(e, Ptr::new(link_map), old));
                    } else {
                        let allocator = memory_allocator(e);
                        e.call(
                            HK_MAP_INSERT,
                            &args![
                                link_map,
                                allocator,
                                element.wrapping_add(edge).wrapping_add(delta),
                                element.wrapping_add(edge)
                            ],
                        );
                        e.mem.set_u32(link_slot, old);
                    }
                }
            }
            source = e.mem.u32(source + ELEMENT_NEXT);
        }
        for index in 0..parts.max(0) as u32 {
            let map = e.mem.u32(e.mem.u32(maps) + 4 * index);
            if map != 0 {
                let allocator = memory_allocator(e);
                typed_call!(FAMILY,0x00cb_1a90, crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(e, Ptr::new(map), Ptr::new(allocator)));
                e.call(HK_MAP_NO_EFFECT, &args![map]);
                let allocator = memory_allocator(e);
                e.vcall(allocator, 8, &args![map, 0xcu32]);
            }
            if collapse != 0 {
                let first = e.mem.u32(0x0106_ea1c);
                e.mem.set_u32(limits, store_float(x87_load32(first)));
                let second = e.mem.u32(0x0101_41cc);
                e.mem.set_u32(limits + 4, store_float(x87_load32(second)));
                let mesh = e.mem.u32(slots + 4 * index);
                typed_call!(FAMILY,0x00e1_7f40, crate::havok::link_ops::hkgpmesh::collapses_flat_edges_of_a_closed_mesh(e, Ptr::new(mesh), Ptr::new(limits)));
            }
            if rebuild_hull != 0 {
                let mesh = e.mem.u32(slots + 4 * index);
                typed_call!(FAMILY,0x00e1_3750, crate::havok::scene_ops::hkgpmesh::mesh_rebuild_convex_hull(e, Ptr::new(mesh)));
            }
        }
        // The exe asks the router twice more before the one it uses.
        memory_allocator(e);
        memory_allocator(e);
        finish_local_hk_map(e, link_map);
        let allocator = memory_allocator(e);
        e.mem.set_u32(maps + 4, 0);
        array_free_storage(e, allocator, maps, 4);
    });
    parts
}

// Typed from 00e1bd30
pub fn mesh_cut(e: &mut Engine, this: Ptr, out: Ptr, plane: Ptr, segregate: u8) -> Ptr {
    let t = this.addr();
    let classes = typed_call!(
        FAMILY,
        0x00e1_1990,
        crate::havok::dispatch_ops::hkgpmesh::classifies_the_vertices_against_a_plane(
            e, this, plane, 0
        )
    );
    if classes != 3 {
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            e.mem.set_u32(triangle + TRIANGLE_INDEX, 0);
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        e.mem.set_u32(out.addr(), 1);
        return out;
    }
    copy_vec(e, t + 0xf0, plane.addr());
    loop {
        let mut changed = false;
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let mut corner = 0u32;
            while corner < 3 {
                let a = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                let b = e
                    .mem
                    .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(corner));
                let mut neighbour_skip = false;
                for lane in 0..3u32 {
                    let a_lane = x87_load32(e.mem.u32(a + VERTEX_POSITION + 4 * lane));
                    let b_lane = x87_load32(e.mem.u32(b + VERTEX_POSITION + 4 * lane));
                    let condition = fcom_ah(b_lane, a_lane);
                    if condition & 0x41 == 0 {
                        break;
                    }
                    if !parity_even(condition & 0x05) {
                        neighbour_skip =
                            e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner) & 0xffff_fffc != 0;
                        break;
                    }
                }
                if !neighbour_skip {
                    let first_bits = store_float(x87_load32(e.mem.u32(a + 0x30)));
                    let second_bits = store_float(x87_load32(e.mem.u32(b + 0x30)));
                    let first = x87_load32(first_bits);
                    let second = x87_load32(second_bits);
                    let product = rounded(second * first);
                    let condition = fcom_ah(product, e.mem.f64(CUT_PRODUCT_LIMIT));
                    if !parity_even(condition & 0x05) {
                        let ratio_bits = store_float(rounded(first / rounded(first - second)));
                        let ratio = f32::from_bits(ratio_bits);
                        let vertex_pool = t + MESH_VERTEX_POOL;
                        let vertex = pool_take_element(e, vertex_pool, 0xa08, |e| {
                            typed_call!(FAMILY,0x00e2_3530, crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(e, Ptr::new(vertex_pool)))
                        });
                        e.mem.set_u32(vertex + 0x40, 0xffff_ffff);
                        e.mem.set_u32(vertex + 0x44, 0xffff_ffff);
                        pool_link_front(e, vertex_pool, vertex);
                        let start = load_vec(e, a + VERTEX_POSITION);
                        let end = load_vec(e, b + VERTEX_POSITION);
                        let moved = add_ps(mul_ps(sub_ps(end, start), [ratio; 4]), start);
                        store_vec(e, vertex + VERTEX_POSITION, moved);
                        copy_vec(e, vertex + 0x30, ZERO_VECTOR);
                        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
                        let triangle_pool: Ptr = Ptr::new(t + MESH_TRIANGLE_POOL);
                        let previous = previous_corner(corner);
                        if link & 0xffff_fffc == 0 {
                            let copy = typed_call!(FAMILY,0x00e2_41a0, crate::havok::agent_ops::hkgpmesh::adds_a_copy_of_a_triangle_to_the_pool(e, triangle_pool.cast(), Ptr::new(triangle)));
                            let start_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                            e.mem.set_u32(copy + TRIANGLE_VERTEX_0, start_vertex);
                            e.mem.set_u32(copy + TRIANGLE_VERTEX_1, vertex);
                            let before = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
                            e.mem.set_u32(copy + TRIANGLE_VERTEX_2, before);
                            e.mem
                                .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner, vertex);
                            let across = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
                            let across_edge = across & 3;
                            let across_triangle = across & 0xffff_fffc;
                            e.mem.set_u32(
                                copy + TRIANGLE_LINK_0 + 8,
                                across_triangle.wrapping_add(across_edge),
                            );
                            if across_triangle != 0 {
                                e.mem.set_u32(
                                    across_triangle + TRIANGLE_LINK_0 + 4 * across_edge,
                                    copy.wrapping_add(2),
                                );
                            }
                            e.mem.set_u32(
                                copy + TRIANGLE_LINK_0 + 4,
                                previous.wrapping_add(triangle),
                            );
                            e.mem.set_u32(
                                triangle + TRIANGLE_LINK_0 + 4 * previous,
                                copy.wrapping_add(1),
                            );
                            link_to_static_pair(e, copy, 0);
                        } else {
                            let edge = link & 3;
                            let across = link & 0xffff_fffc;
                            let first_copy = typed_call!(FAMILY,0x00e2_41a0, crate::havok::agent_ops::hkgpmesh::adds_a_copy_of_a_triangle_to_the_pool(e, triangle_pool.cast(), Ptr::new(triangle)));
                            let second_copy = typed_call!(FAMILY,0x00e2_41a0, crate::havok::agent_ops::hkgpmesh::adds_a_copy_of_a_triangle_to_the_pool(e, triangle_pool.cast(), Ptr::new(across)));
                            let start_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                            e.mem.set_u32(first_copy + TRIANGLE_VERTEX_0, start_vertex);
                            e.mem.set_u32(first_copy + TRIANGLE_VERTEX_1, vertex);
                            let before = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
                            e.mem.set_u32(first_copy + TRIANGLE_VERTEX_2, before);
                            let across_vertex = e.mem.u32(across + TRIANGLE_VERTEX_0 + 4 * edge);
                            e.mem
                                .set_u32(second_copy + TRIANGLE_VERTEX_0, across_vertex);
                            e.mem.set_u32(second_copy + TRIANGLE_VERTEX_1, vertex);
                            let across_before = previous_corner(edge);
                            let across_apex =
                                e.mem.u32(across + TRIANGLE_VERTEX_0 + 4 * across_before);
                            e.mem.set_u32(second_copy + TRIANGLE_VERTEX_2, across_apex);
                            e.mem.set_u32(across + TRIANGLE_VERTEX_0 + 4 * edge, vertex);
                            e.mem
                                .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner, vertex);
                            let outer = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
                            let outer_edge = outer & 3;
                            let outer_triangle = outer & 0xffff_fffc;
                            e.mem.set_u32(
                                first_copy + TRIANGLE_LINK_0 + 8,
                                outer_triangle.wrapping_add(outer_edge),
                            );
                            if outer_triangle != 0 {
                                e.mem.set_u32(
                                    outer_triangle + TRIANGLE_LINK_0 + 4 * outer_edge,
                                    first_copy.wrapping_add(2),
                                );
                            }
                            e.mem.set_u32(
                                first_copy + TRIANGLE_LINK_0 + 4,
                                previous.wrapping_add(triangle),
                            );
                            e.mem.set_u32(
                                triangle + TRIANGLE_LINK_0 + 4 * previous,
                                first_copy.wrapping_add(1),
                            );
                            e.mem
                                .set_u32(first_copy + TRIANGLE_LINK_0, across.wrapping_add(edge));
                            e.mem
                                .set_u32(across + TRIANGLE_LINK_0 + 4 * edge, first_copy);
                            let around = e.mem.u32(across + TRIANGLE_LINK_0 + 4 * across_before);
                            let around_edge = around & 3;
                            let around_triangle = around & 0xffff_fffc;
                            e.mem.set_u32(
                                second_copy + TRIANGLE_LINK_0 + 8,
                                around_triangle.wrapping_add(around_edge),
                            );
                            if around_triangle != 0 {
                                e.mem.set_u32(
                                    around_triangle + TRIANGLE_LINK_0 + 4 * around_edge,
                                    second_copy.wrapping_add(2),
                                );
                            }
                            e.mem.set_u32(
                                second_copy + TRIANGLE_LINK_0 + 4,
                                across.wrapping_add(across_before),
                            );
                            e.mem.set_u32(
                                across + TRIANGLE_LINK_0 + 4 * across_before,
                                second_copy.wrapping_add(1),
                            );
                            e.mem.set_u32(
                                second_copy + TRIANGLE_LINK_0,
                                corner.wrapping_add(triangle),
                            );
                            e.mem
                                .set_u32(triangle + TRIANGLE_LINK_0 + 4 * corner, second_copy);
                        }
                        corner = corner.wrapping_sub(1);
                        changed = true;
                    }
                }
                corner = corner.wrapping_add(1);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        if !changed {
            break;
        }
    }
    e.with_stack(0x10, |e, coplanar| {
        let coplanar = coplanar.addr();
        e.mem.set_u32(coplanar, 0);
        e.mem.set_u32(coplanar + 4, 0);
        e.mem.set_u32(coplanar + 8, 0x8000_0000);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let first = store_float(x87_load32(
                e.mem.u32(e.mem.u32(triangle + TRIANGLE_VERTEX_0) + 0x30),
            ));
            let second = store_float(x87_load32(
                e.mem.u32(e.mem.u32(triangle + TRIANGLE_VERTEX_1) + 0x30),
            ));
            let third = store_float(x87_load32(
                e.mem.u32(e.mem.u32(triangle + TRIANGLE_VERTEX_2) + 0x30),
            ));
            let sum_bits = store_float(rounded(
                rounded(x87_load32(second) + x87_m32(first)) + x87_m32(third),
            ));
            let sum = x87_load32(sum_bits);
            let equal = fcom_ah(sum, 0.0);
            if !parity_even(equal & 0x44) {
                array_push_word(e, coplanar, triangle);
            } else {
                let below = fcom_ah(sum, 0.0) & 0x01 != 0;
                e.mem.set_u32(triangle + TRIANGLE_INDEX, u32::from(below));
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let count = e.mem.i32(coplanar + 4);
        for index in 0..count.max(0) as u32 {
            for link_offset in [0x14u32, 0x18, 0x1c] {
                let removed = e.mem.u32(e.mem.u32(coplanar) + 4 * index);
                let link = e.mem.u32(removed + link_offset);
                if link & 0xffff_fffc != 0 {
                    e.mem
                        .set_u32((link & 0xffff_fffc) + TRIANGLE_LINK_0 + 4 * (link & 3), 0);
                }
                e.mem.set_u32(removed + link_offset, 0);
            }
        }
        for index in 0..count.max(0) as u32 {
            let removed = e.mem.u32(e.mem.u32(coplanar) + 4 * index);
            unlink_from_pool(e, t + MESH_TRIANGLE_POOL, removed);
            e.call(
                0x00e2_2f90,
                &args![Ptr::<()>::new(t + MESH_TRIANGLE_POOL), removed],
            );
        }
        if count > 0 {
            typed_call!(
                FAMILY,
                0x00e1_4a90,
                crate::havok::scene_ops::hkgpmesh::mesh_remove_orphan_vertices(e, this)
            );
            typed_call!(
                FAMILY,
                0x00e1_14c0,
                crate::havok::dispatch_ops::hkgpmesh::deletes_the_convex_hull_and_clears_the_field(
                    e, this
                )
            );
        }
        if segregate != 0 {
            let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
            while triangle != 0 {
                for link_offset in [0x14u32, 0x18, 0x1c] {
                    let link = e.mem.u32(triangle + link_offset);
                    if link & 0xffff_fffc != 0
                        && e.mem.u32(triangle + TRIANGLE_INDEX)
                            != e.mem.u32((link & 0xffff_fffc) + TRIANGLE_INDEX)
                    {
                        e.mem
                            .set_u32((link & 0xffff_fffc) + TRIANGLE_LINK_0 + 4 * (link & 3), 0);
                        e.mem.set_u32(triangle + link_offset, 0);
                    }
                }
                triangle = e.mem.u32(triangle + ELEMENT_NEXT);
            }
            typed_call!(
                FAMILY,
                0x00e1_8b70,
                crate::havok::agent_ops::hkgpmesh::mesh_segregate_vertices_based_on_part_id(
                    e, this
                )
            );
        }
        e.mem.set_u32(out.addr(), 0);
        let allocator = memory_allocator(e);
        e.mem.set_u32(coplanar + 4, 0);
        array_free_storage(e, allocator, coplanar, 4);
    });
    out
}

// Typed from 00e1c5e0
pub fn mesh_clone(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    let allocator = memory_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x110u32]).u32();
    e.mem.set_u16(block + 4, 0x110);
    let clone = typed_call!(
        FAMILY,
        0x00e1_b750,
        crate::havok::scene_ops::hkgpmesh::hkgp_mesh_constructor(e, Ptr::new(block))
    )
    .cast::<()>()
    .addr();
    e.with_stack(0x18, |e, frame| {
        let vertex_map = frame.addr();
        let link_map = frame.addr() + 0xc;
        local_hk_map(e, vertex_map);
        let count_word = e.mem.u32(t + 0x38);
        e.mem.set_u32(clone + 0x38, count_word);
        let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
        while vertex != 0 {
            let pool = clone + MESH_VERTEX_POOL;
            let element =
                pool_take_element(e, pool, 0xa08, |e| typed_call!(FAMILY,0x00e2_3530, crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(e, Ptr::new(pool))));
            for word in 0..14u32 {
                let value = e.mem.u32(vertex + 0x10 + 4 * word);
                e.mem.set_u32(element + 0x10 + 4 * word, value);
            }
            pool_link_front(e, pool, element);
            let allocator = memory_allocator(e);
            e.call(
                HK_MAP_INSERT,
                &args![vertex_map, allocator, vertex, element],
            );
            vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        }
        local_hk_map(e, link_map);
        let mut source = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while source != 0 {
            let pool = clone + MESH_TRIANGLE_POOL;
            let element =
                pool_take_element(e, pool, 0xa08, |e| typed_call!(FAMILY,0x00e2_3530, crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(e, Ptr::new(pool))));
            for word in 0..15u32 {
                let value = e.mem.u32(source + 8 + 4 * word);
                e.mem.set_u32(element + 8 + 4 * word, value);
            }
            pool_link_front(e, pool, element);
            let delta = source.wrapping_sub(element);
            for corner in 0..3u32 {
                let old = e
                    .mem
                    .u32((element + TRIANGLE_VERTEX_0 + 4 * corner).wrapping_add(delta));
                let new = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(vertex_map), old, 0u32));
                e.mem.set_u32(element + TRIANGLE_VERTEX_0 + 4 * corner, new);
            }
            for slot in 0..3u32 {
                let link_slot = element + TRIANGLE_LINK_0 + 4 * slot;
                let link = e.mem.u32(link_slot.wrapping_add(delta));
                if link & 0xffff_fffc == 0 {
                    link_to_static_pair(e, element, slot);
                } else {
                    let old = (link & 3).wrapping_add(link & 0xffff_fffc);
                    let mapped = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(link_map), old, 0u32));
                    let mapped_edge = mapped & 3;
                    let mapped_triangle = mapped & 0xffff_fffc;
                    if mapped_triangle == 0 {
                        let allocator = memory_allocator(e);
                        e.call(
                            HK_MAP_INSERT,
                            &args![
                                link_map,
                                allocator,
                                element.wrapping_add(slot).wrapping_add(delta),
                                element.wrapping_add(slot)
                            ],
                        );
                    } else {
                        e.mem
                            .set_u32(link_slot, mapped_edge.wrapping_add(mapped_triangle));
                        e.mem.set_u32(
                            mapped_triangle + TRIANGLE_LINK_0 + 4 * mapped_edge,
                            element.wrapping_add(slot),
                        );
                        typed_call!(FAMILY,0x00cb_1fb0, crate::havok::group_ops::hkmap::remove_by_key_answers_whether_the_key_was_there(e, Ptr::new(link_map), element.wrapping_add(slot).wrapping_add(delta)));
                    }
                }
            }
            source = e.mem.u32(source + ELEMENT_NEXT);
        }
        finish_local_hk_map(e, link_map);
        finish_local_hk_map(e, vertex_map);
    });
    Ptr::new(clone)
}

// Typed from 00e1ce10
pub fn mesh_append_from_geometry(
    e: &mut Engine,
    this: Ptr,
    geometry: Ptr,
    transform: Ptr,
    part: u32,
) {
    let t = this.addr();
    let g = geometry.addr();
    e.with_stack(0x1d0, |e, frame| {
        let s = frame.addr();
        let tree = s + 0x150;
        let vertex_map = s + 0x40;
        let buckets = s + 0x28;
        let invalid = s + 0x1c;
        let point = s + 0x50;
        let positions = s + 0x70;
        let collector = s + 0xb0;
        e.mem.set_u32(vertex_map, 0);
        e.mem.set_u32(vertex_map + 4, 0);
        e.mem.set_u32(vertex_map + 8, 0x8000_0000);
        e.call(TREE_CONSTRUCTOR, &args![tree]);
        e.mem.set_u32(buckets + 8, 0x8000_0000);
        e.mem.set_u32(buckets, 0);
        e.mem.set_u32(buckets + 4, 0);
        let vertex_count = e.mem.i32(g + 4);
        let allocator = memory_allocator(e);
        array_reserve_for_append(e, allocator, vertex_map, vertex_count, 4);
        let size = e.mem.i32(vertex_map + 4);
        if vertex_count.wrapping_sub(size) > 0 {
            let start = e
                .mem
                .u32(vertex_map)
                .wrapping_add((size as u32).wrapping_mul(4));
            for word in 0..vertex_count.wrapping_sub(size) as u32 {
                e.mem.set_u32(start + 4 * word, 0);
            }
        }
        e.mem.set_i32(vertex_map + 4, vertex_count);
        // Any buckets from before are cleared (there are none), then the table is made 0x2000
        // empty buckets.
        let bucket_count = e.mem.i32(buckets + 4);
        if bucket_count > 0 {
            let first = e.mem.u32(buckets);
            clear_edge_buckets(e, first, bucket_count);
        }
        e.mem.set_u32(buckets + 4, 0);
        let allocator = memory_allocator(e);
        let capacity = (e.mem.u32(buckets + 8) & 0x3fff_ffff) as i32;
        if capacity < 0x2000 {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if doubled > 0x2000 { doubled } else { 0x2000 };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(buckets),
                    wanted,
                    0xcu32 as i32
                )
            );
        }
        let size = e.mem.i32(buckets + 4);
        if size.wrapping_sub(0x2000) > 0 {
            let first = e.mem.u32(buckets).wrapping_add(0x18000);
            clear_edge_buckets(e, first, size.wrapping_sub(0x2000));
        }
        let missing = 0x2000i32.wrapping_sub(size);
        let mut slot = e
            .mem
            .u32(buckets)
            .wrapping_add((size as u32).wrapping_mul(12));
        for _ in 0..missing.max(0) {
            if slot != 0 {
                e.mem.set_u32(slot, 0);
                e.mem.set_u32(slot + 4, 0);
                e.mem.set_u32(slot + 8, 0x8000_0000);
            }
            slot = slot.wrapping_add(12);
        }
        e.mem.set_u32(buckets + 4, 0x2000);
        for bucket in 0..0x2000u32 {
            let data = e.mem.u32(buckets);
            e.mem.set_u32(data + 12 * bucket + 4, 0);
        }
        // The vertices.
        let count = e.mem.i32(g + 4);
        for index in 0..count.max(0) as u32 {
            let position = e.mem.u32(g).wrapping_add(16 * index);
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(point),
                    Ptr::new(transform.addr()),
                    Ptr::new(position)
                )
            );
            let tolerance_raw = e.mem.u32(t + 0x10c);
            let tolerance_bits = store_float(x87_load32(tolerance_raw));
            let tolerance = x87_load32(tolerance_bits);
            let squared_bits = store_float(rounded(tolerance * tolerance));
            let centre = load_vec(e, point);
            let spread = [f32::from_bits(tolerance_raw); 4];
            let mut low = sub_ps(centre, spread);
            low[3] = 0.0;
            store_vec(e, positions, low);
            let mut high = add_ps(spread, centre);
            high[3] = 0.0;
            store_vec(e, positions + 0x10, high);
            copy_vec(e, collector + 0x10, point);
            e.mem.set_u32(collector + 0x20, squared_bits);
            e.mem.set_u32(collector, WELDING_POLICY_VTABLE);
            e.mem.set_u32(collector + 0x24, 0);
            e.call(QUERY_AABB, &args![tree, positions, collector]);
            let found = e.mem.u32(collector + 0x24);
            if found != 0 {
                let data = e.mem.u32(vertex_map);
                e.mem.set_u32(data + 4 * index, found);
            } else {
                let pool = t + MESH_VERTEX_POOL;
                let vertex = pool_take_element(e, pool, 0xa08, |e| {
                    typed_call!(
                        FAMILY,
                        0x00e2_3530,
                        crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(
                            e,
                            Ptr::new(pool)
                        )
                    )
                });
                e.mem.set_u32(vertex + 0x40, 0xffff_ffff);
                e.mem.set_u32(vertex + 0x44, 0xffff_ffff);
                pool_link_front(e, pool, vertex);
                copy_vec(e, vertex + VERTEX_POSITION, point);
                copy_vec(e, vertex + 0x30, ZERO_VECTOR);
                let data = e.mem.u32(vertex_map);
                e.mem.set_u32(data + 4 * index, vertex);
                e.call(TREE_INSERT, &args![tree, positions, vertex]);
            }
        }
        // The triangles.
        let triangle_count = e.mem.i32(g + 0x10);
        for index in 0..triangle_count.max(0) as u32 {
            let record = e.mem.u32(g + 0xc).wrapping_add(16 * index);
            let map = e.mem.u32(vertex_map);
            let first = e.mem.u32(map.wrapping_add(4 * e.mem.u32(record)));
            let second = e.mem.u32(map.wrapping_add(4 * e.mem.u32(record + 4)));
            let third = e.mem.u32(map.wrapping_add(4 * e.mem.u32(record + 8)));
            if first == second || second == third || third == first {
                continue;
            }
            copy_vec(e, positions, first + VERTEX_POSITION);
            copy_vec(e, positions + 0x10, second + VERTEX_POSITION);
            copy_vec(e, positions + 0x20, third + VERTEX_POSITION);
            let pool = t + MESH_TRIANGLE_POOL;
            let triangle = pool_take_element(e, pool, 0xa08, |e| {
                typed_call!(
                    FAMILY,
                    0x00e2_3530,
                    crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(
                        e,
                        Ptr::new(pool)
                    )
                )
            });
            pool_link_front(e, pool, triangle);
            e.mem.set_u32(triangle + TRIANGLE_INDEX, part);
            for link in 0..3u32 {
                e.mem.set_u32(triangle + TRIANGLE_LINK_0 + 4 * link, 0);
            }
            let tag = e.mem.u32(e.mem.u32(g + 0xc) + 16 * index + 0xc);
            e.mem.set_u32(triangle + 0x38, tag);
            e.mem.set_u32(triangle + TRIANGLE_VERTEX_0, first);
            e.mem.set_u32(triangle + TRIANGLE_VERTEX_1, second);
            e.mem.set_u32(triangle + TRIANGLE_VERTEX_2, third);
            typed_call!(
                FAMILY,
                0x00e1_1710,
                crate::havok::scene_ops::hkgpmesh::mesh_set_plane(
                    e,
                    this,
                    Ptr::new(positions),
                    Ptr::<()>::new(positions + 0x10),
                    Ptr::<()>::new(positions + 0x20),
                    Ptr::<()>::new(triangle + TRIANGLE_PLANE),
                    1
                )
            );
            let mut previous = 2u32;
            for corner in 0..3u32 {
                let vertex_u = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                let vertex_w = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
                let mut bucket = append_edge_bucket(e, buckets, vertex_w, vertex_u);
                let entry_count = e.mem.i32(bucket + 4);
                let entries = e.mem.u32(bucket);
                let mut entry = 0u32;
                for position in 0..entry_count.max(0) as u32 {
                    let candidate = entries.wrapping_add(20 * position);
                    let (a, b) = (e.mem.u32(candidate), e.mem.u32(candidate + 4));
                    if (vertex_w == a && vertex_u == b) || (vertex_w == b && vertex_u == a) {
                        entry = candidate;
                        break;
                    }
                }
                if entry == 0 {
                    bucket = append_edge_bucket(e, buckets, vertex_w, vertex_u);
                    let allocator = memory_allocator(e);
                    let capacity = e.mem.u32(bucket + 8) & 0x3fff_ffff;
                    if e.mem.u32(bucket + 4) == capacity {
                        typed_call!(
                            FAMILY,
                            0x00c9_0940,
                            crate::havok::world::reserve_more(
                                e,
                                Ptr::new(allocator),
                                Ptr::new(bucket),
                                0x14u32 as i32
                            )
                        );
                    }
                    let slot = e
                        .mem
                        .u32(bucket)
                        .wrapping_add(e.mem.u32(bucket + 4).wrapping_mul(20));
                    if slot != 0 {
                        for word in 0..5u32 {
                            e.mem.set_u32(slot + 4 * word, 0);
                        }
                    }
                    let size = e.mem.u32(bucket + 4);
                    let slot = e.mem.u32(bucket).wrapping_add(size.wrapping_mul(20));
                    e.mem.set_u32(bucket + 4, size.wrapping_add(1));
                    e.mem.set_u32(slot, vertex_w);
                    e.mem.set_u32(slot + 4, vertex_u);
                    for word in 2..5u32 {
                        e.mem.set_u32(slot + 4 * word, 0);
                    }
                    entry = e
                        .mem
                        .u32(bucket)
                        .wrapping_add(e.mem.u32(bucket + 4).wrapping_mul(20))
                        .wrapping_sub(20);
                }
                let users = e.mem.u32(entry + 0x10).wrapping_add(1);
                e.mem.set_u32(entry + 0x10, users);
                match users {
                    1 => {
                        e.mem.set_u32(entry + 8, triangle);
                        e.mem.set_u32(entry + 0xc, previous);
                    }
                    2 => {
                        if vertex_w == e.mem.u32(entry + 4) && vertex_u == e.mem.u32(entry) {
                            let first_triangle = e.mem.u32(entry + 8);
                            let first_edge = e.mem.u32(entry + 0xc);
                            e.mem.set_u32(
                                triangle + TRIANGLE_LINK_0 + 4 * previous,
                                first_edge.wrapping_add(first_triangle),
                            );
                            if first_triangle != 0 {
                                e.mem.set_u32(
                                    first_triangle + TRIANGLE_LINK_0 + 4 * first_edge,
                                    previous.wrapping_add(triangle),
                                );
                            }
                            let (pair_triangle, pair_edge) = static_zero_pair(e);
                            e.mem.set_u32(entry + 8, pair_triangle);
                            e.mem.set_u32(entry + 0xc, pair_edge);
                        } else {
                            e.call(
                                0x00e1_1520,
                                &args![
                                    this,
                                    vertex_w + VERTEX_POSITION,
                                    vertex_u + VERTEX_POSITION,
                                ],
                            );
                        }
                    }
                    _ => {
                        e.call(
                            0x00e1_1510,
                            &args![this, vertex_w + VERTEX_POSITION, vertex_u + VERTEX_POSITION,],
                        );
                    }
                }
                previous = corner;
            }
        }
        // Triangles whose plane cannot be made or is not normalised are removed.
        e.mem.set_u32(invalid, 0);
        e.mem.set_u32(invalid + 4, 0);
        e.mem.set_u32(invalid + 8, 0x8000_0000);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let made = typed_call!(
                FAMILY,
                0x00e1_18e0,
                crate::havok::link_ops::hkgpmesh::is_set_plane_on_the_triangle_vertices(
                    e,
                    this,
                    Ptr::new(triangle),
                    Ptr::new(point),
                    1
                )
            );
            let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
            if made == 0 || !is_normalized_3(e, point, s + 0x6f, tolerance) {
                array_push_word(e, invalid, triangle);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let removed = e.mem.i32(invalid + 4);
        if removed != 0 {
            report_message(
                e,
                &[
                    ReportPiece::Text(REMOVING_TEXT),
                    ReportPiece::Int(removed as u32),
                    ReportPiece::Text(INVALID_TRIANGLES_TEXT),
                ],
                0x695,
            );
        }
        for index in 0..removed.max(0) as u32 {
            for link_offset in [0x14u32, 0x18, 0x1c] {
                let bad = e.mem.u32(e.mem.u32(invalid) + 4 * index);
                let link = e.mem.u32(bad + link_offset);
                if link & 0xffff_fffc != 0 {
                    e.mem
                        .set_u32((link & 0xffff_fffc) + TRIANGLE_LINK_0 + 4 * (link & 3), 0);
                }
                e.mem.set_u32(bad + link_offset, 0);
            }
        }
        for index in 0..removed.max(0) as u32 {
            let bad = e.mem.u32(e.mem.u32(invalid) + 4 * index);
            unlink_from_pool(e, t + MESH_TRIANGLE_POOL, bad);
            e.call(
                0x00e2_2f90,
                &args![Ptr::<()>::new(t + MESH_TRIANGLE_POOL), bad],
            );
        }
        typed_call!(
            FAMILY,
            0x00e1_4a90,
            crate::havok::scene_ops::hkgpmesh::mesh_remove_orphan_vertices(e, this)
        );
        typed_call!(
            FAMILY,
            0x00e1_14c0,
            crate::havok::dispatch_ops::hkgpmesh::deletes_the_convex_hull_and_clears_the_field(
                e, this
            )
        );
        let allocator = memory_allocator(e);
        e.mem.set_u32(invalid + 4, 0);
        array_free_storage(e, allocator, invalid, 4);
        e.mem.set_u32(invalid, 0);
        e.mem.set_u32(invalid + 8, 0x8000_0000);
        let saved_allocator = memory_allocator(e);
        let bucket_count = e.mem.i32(buckets + 4);
        if bucket_count > 0 {
            let first = e.mem.u32(buckets);
            clear_edge_buckets(e, first, bucket_count);
        }
        e.mem.set_u32(buckets + 4, 0);
        array_free_storage(e, saved_allocator, buckets, 12);
        e.mem.set_u32(buckets, 0);
        e.mem.set_u32(buckets + 8, 0x8000_0000);
        e.mem.set_u32(tree, TREE_VTABLE_AFTER);
        e.call(TREE_CLEAR, &args![tree]);
        e.call(NODE_MANAGER_DESTRUCTOR, &args![tree + 0x1c]);
        let allocator = memory_allocator(e);
        e.mem.set_u32(vertex_map + 4, 0);
        array_free_storage(e, allocator, vertex_map, 4);
    });
}

// Typed from 00e24140
pub fn adds_a_copy_of_a_vertex_to_the_pool(e: &mut Engine, this: Ptr, source: Ptr) -> u32 {
    let pool = this.addr();
    let element = pool_take_element(e, pool, 0xa08, |e| {
        typed_call!(
            FAMILY,
            0x00e2_3530,
            crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(e, this)
        )
    });
    typed_call!(
        FAMILY,
        0x00e2_2ec0,
        crate::havok::dispatch_ops::hkgpmesh::copies_the_vertex_payload(
            e,
            Ptr::new(element),
            source
        )
    )
    .cast::<()>();
    pool_link_front(e, pool, element);
    element
}

// Typed from 00e241a0
pub fn adds_a_copy_of_a_triangle_to_the_pool(e: &mut Engine, this: Ptr, source: Ptr) -> u32 {
    let pool = this.addr();
    let element = pool_take_element(e, pool, 0xa08, |e| {
        typed_call!(
            FAMILY,
            0x00e2_3530,
            crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(e, this)
        )
    });
    typed_call!(
        FAMILY,
        0x00e2_2f20,
        crate::havok::dispatch_ops::hkgpmesh::copies_the_triangle_payload(
            e,
            Ptr::new(element),
            source
        )
    )
    .cast::<()>();
    pool_link_front(e, pool, element);
    element
}

// Typed from 00e247c0
pub fn adds_a_copy_of_a_0x14_byte_element_to_the_pool(e: &mut Engine, this: Ptr, source: Ptr) {
    let pool = this.addr();
    let element = pool_take_element(e, pool, 0x288, |e| {
        typed_call!(
            FAMILY,
            0x00e2_3670,
            crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x14_byte_elements(e, this)
        )
    });
    let s = source.addr();
    let first = e.mem.u32(s + 8);
    e.mem.set_u32(element + 8, first);
    let second = e.mem.u32(s + 0xc);
    e.mem.set_u32(element + 0xc, second);
    let destination = e.mem.u32(element + 0x10);
    let step_one = destination ^ ((destination ^ e.mem.u32(s + 0x10)) & 1);
    e.mem.set_u32(element + 0x10, step_one);
    let step_two = ((e.mem.u32(s + 0x10) ^ step_one) & 1) ^ e.mem.u32(s + 0x10);
    e.mem.set_u32(element + 0x10, step_two);
    pool_link_front(e, pool, element);
}

// Typed from 00e24850
pub fn adds_a_copy_of_a_0x24_byte_element_to_the_pool(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> u32 {
    let pool = this.addr();
    let element = pool_take_element(e, pool, 0x488, |e| {
        typed_call!(
            FAMILY,
            0x00e2_3710,
            crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x24_byte_elements(e, this)
        )
    });
    typed_call!(
        FAMILY,
        0x00e2_3080,
        crate::havok::dispatch_ops::hkgpmesh::copies_the_element_including_both_halfwords(
            e,
            Ptr::new(element),
            source
        )
    )
    .cast::<()>();
    pool_link_front(e, pool, element);
    element
}

// Typed from 00e25cd0
pub fn adds_words_to_the_list_kept_for_an_edge(e: &mut Engine, this: Ptr, edge: Ptr, list: Ptr) {
    let t = this.addr();
    let list = list.addr();
    if e.mem.u32(t + 0x24c) == 0 {
        typed_call!(
            FAMILY,
            0x00e2_5ba0,
            crate::havok::dispatch_ops::hkgpmesh::makes_the_edge_table_of_1031_buckets(e, this)
        );
    }
    let triangle = e.mem.u32(edge.addr());
    let index = e.mem.u32(edge.addr() + 4);
    let vertex_a = e.mem.u32(triangle + 8 + 4 * index);
    let next = (9i32 >> ((2 * index) & 31)) as u32 & 3;
    let vertex_b = e.mem.u32(triangle + 8 + 4 * next);
    let table = e.mem.u32(t + 0x24c);
    let hash = e
        .mem
        .u32(vertex_a + 8)
        .wrapping_mul(0x2152_8000)
        .wrapping_add(e.mem.u32(vertex_a + 0xc).wrapping_mul(0x0034_42a5))
        ^ e.mem
            .u32(vertex_b + 0xc)
            .wrapping_mul(0x0019_58e9)
            .wrapping_sub(e.mem.u32(vertex_b + 8).wrapping_mul(0x538b_8000));
    let bucket = edge_table_bucket(e, table, hash);
    let mut entry = match find_edge_entry(e, bucket, vertex_a, vertex_b) {
        Some(position) if position != -1 => e
            .mem
            .u32(bucket)
            .wrapping_add(12u32.wrapping_mul(position as u32)),
        _ => 0,
    };
    if entry == 0 {
        let hash = e
            .mem
            .u32(vertex_a + 8)
            .wrapping_shl(15)
            .wrapping_add(e.mem.u32(vertex_a + 0xc))
            .wrapping_mul(0x0034_42a5)
            ^ e.mem
                .u32(vertex_b + 8)
                .wrapping_shl(15)
                .wrapping_add(e.mem.u32(vertex_b + 0xc))
                .wrapping_mul(0x0019_58e9);
        let bucket_index = hash % e.mem.u32(table + 4);
        let count = e.mem.u32(table + 0xc).wrapping_add(1);
        e.mem.set_u32(table + 0xc, count);
        let bucket = e.mem.u32(table).wrapping_add(bucket_index.wrapping_mul(12));
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(bucket + 8) & 0x3fff_ffff;
        if e.mem.u32(bucket + 4) == capacity {
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(bucket),
                    0xcu32 as i32
                )
            );
        }
        let slot = e
            .mem
            .u32(bucket)
            .wrapping_add(e.mem.u32(bucket + 4).wrapping_mul(12));
        if slot != 0 {
            e.mem.set_u32(slot + 4, 0);
            e.mem.set_u32(slot, 0);
            e.mem.set_u32(slot + 8, 0);
        }
        let size = e.mem.u32(bucket + 4);
        let slot = e.mem.u32(bucket).wrapping_add(size.wrapping_mul(12));
        e.mem.set_u32(bucket + 4, size.wrapping_add(1));
        e.mem.set_u32(slot, vertex_a);
        e.mem.set_u32(slot + 4, vertex_b);
        e.mem.set_u32(slot + 8, 0);
        entry = e
            .mem
            .u32(bucket)
            .wrapping_add(e.mem.u32(bucket + 4).wrapping_mul(12))
            .wrapping_sub(12);
        let pool = t + 0x250;
        let element = pool_take_element(e, pool, 0x388, |e| {
            typed_call!(FAMILY,0x00e2_35d0, crate::havok::dispatch_ops::hkgpmesh::empties_the_element_array_and_releases_the_element(e, Ptr::new(pool)))
        });
        e.mem.set_u32(element, element + 0xc);
        e.mem.set_u32(element + 4, 0);
        e.mem.set_u32(element + 8, 0x8000_0004);
        e.mem.set_u32(entry + 8, element);
    }
    let words = e.mem.u32(entry + 8);
    let count = e.mem.i32(list + 4);
    for position in 0..count.max(0) as u32 {
        let value = e.mem.u32(e.mem.u32(list) + 4 * position);
        let size = e.mem.i32(words + 4);
        let data = e.mem.u32(words);
        let present = size > 0 && (0..size as u32).any(|slot| e.mem.u32(data + 4 * slot) == value);
        if present {
            continue;
        }
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(words + 8) & 0x3fff_ffff;
        if e.mem.u32(words + 4) == capacity {
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(words),
                    4u32 as i32
                )
            );
        }
        let size = e.mem.u32(words + 4);
        let value = e.mem.u32(e.mem.u32(list) + 4 * position);
        e.mem.set_u32(e.mem.u32(words) + 4 * size, value);
        e.mem.set_u32(words + 4, size.wrapping_add(1));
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

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

#[derive(Clone, Copy)]
enum ReportPiece {
    Text(u32),
    Int(u32),
}
