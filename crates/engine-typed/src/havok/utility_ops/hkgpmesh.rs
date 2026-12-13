use super::load_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const BOX_START: u32 = 0x0126_7e30;
const HK_MAP_INSERT: u32 = 0x00cb_1870;
const MESH_TRIANGLE_HEAD: u32 = 0x2c;
const MESH_TRIANGLE_POOL: u32 = 0x20;
const TRIANGLE_INDEX: u32 = 0x30;
const TRIANGLE_LINK_0: u32 = 0x14;
const TRIANGLE_PLANE: u32 = 0x20;
const TRIANGLE_VERTEX_0: u32 = 0x08;
const VERTEX_POSITION: u32 = 0x10;
fn array_free_storage(e: &mut Engine, allocator: u32, array: u32, element_bytes: u32) {
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_bytes);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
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
fn build_local_triangulator(e: &mut Engine, t: u32) {
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u16(t + 0xe, 1);
    e.mem.set_u32(t + 0x18, 0x8000_0000);
    e.mem.set_u32(t + 0x30, 0x8000_0000);
    e.mem.set_u32(t + 0x258, 0x8000_0000);
    e.mem.set_u32(t + 0x40, t + 0x4c);
    e.mem.set_u32(t, 0x010e_b0e0);
    e.mem.set_u32(t + 8, 0x010e_b088);
    for word in [
        0x10u32, 0x14, 0x1c, 0x20, 0x28, 0x2c, 0x34, 0x38, 0x44, 0x24c, 0x250, 0x254,
    ] {
        e.mem.set_u32(t + word, 0);
    }
    e.mem.set_u32(t + 0x48, 0x8000_0040);
}
fn copy_vec(e: &mut Engine, destination: u32, source: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(source + 4 * lane);
        e.mem.set_u32(destination + 4 * lane, word);
    }
}
fn destroy_local_triangulator(e: &mut Engine, t: u32) {
    typed_call!(
        FAMILY,
        0x00e2_7df0,
        crate::havok::scene_ops::hkgpmesh::hkgp_triangulator_scalar_deleting_destructor(
            e,
            Ptr::new(t),
            0
        )
    )
    .cast::<()>();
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
fn free_all_rings(e: &mut Engine, rings: u32) {
    let mut index = 0i32;
    while index < e.mem.i32(rings + 4) {
        let ring = e.mem.u32(
            e.mem
                .u32(rings)
                .wrapping_add((index as u32).wrapping_mul(4)),
        );
        if ring != 0 {
            free_ring(e, ring);
        }
        index += 1;
    }
}
fn free_ring(e: &mut Engine, ring: u32) {
    let allocator = memory_allocator(e);
    e.mem.set_u32(ring + 4, 0);
    array_free_storage(e, allocator, ring, 0x40);
    e.mem.set_u32(ring, 0);
    e.mem.set_u32(ring + 8, 0x8000_0000);
    let allocator = memory_allocator(e);
    e.vcall(allocator, 8, &args![ring, 0xcu32]);
}
fn grid_position(e: &mut Engine, matrix: u32, point: Vec4, low: i32) -> (i32, i32) {
    let high = 0x7fff_i32.wrapping_sub(low);
    let rows = [
        load_vec(e, matrix),
        load_vec(e, matrix + 0x10),
        load_vec(e, matrix + 0x20),
        load_vec(e, matrix + 0x30),
    ];
    let moved = add_ps(
        add_ps(
            add_ps(
                mul_ps([point[1]; 4], rows[1]),
                mul_ps([point[0]; 4], rows[0]),
            ),
            mul_ps([point[2]; 4], rows[2]),
        ),
        rows[3],
    );
    let x = limit_to_range(round_half_away(e, moved[0].to_bits()), low, high);
    let y = limit_to_range(round_half_away(e, moved[1].to_bits()), low, high);
    (x, y)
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
fn max_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] > src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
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
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn next_corner(k: u32) -> u32 {
    (9i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}
fn parity_even(masked: u8) -> bool {
    masked.count_ones() % 2 == 0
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
fn previous_corner(k: u32) -> u32 {
    (0x12i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}
fn reciprocal_length_scale(e: &Engine, squared: f32) -> f32 {
    let three = e.mem.f32(0x0101_7718);
    let half = e.mem.f32(0x0101_6248);
    let zero = e.mem.f32(0x0101_1d78);
    let estimate = rsqrt_estimate(squared);
    let refined = (half * estimate) * (three - (squared * estimate) * estimate);
    if squared == zero {
        0.0
    } else {
        refined
    }
}
fn ring_at(e: &Engine, rings: u32, index: i32) -> u32 {
    e.mem.u32(
        e.mem
            .u32(rings)
            .wrapping_add((index as u32).wrapping_mul(4)),
    )
}
fn ring_entry(e: &Engine, ring: u32, index: i32) -> u32 {
    e.mem
        .u32(ring)
        .wrapping_add((index as u32).wrapping_mul(0x40))
}
fn ring_entry_vertex(e: &Engine, entry: u32) -> u32 {
    let triangle = e.mem.u32(entry);
    let corner = e.mem.u32(entry + 4);
    e.mem.u32(
        triangle
            .wrapping_add(TRIANGLE_VERTEX_0)
            .wrapping_add(corner.wrapping_mul(4)),
    )
}
fn store_vec(e: &mut Engine, addr: u32, value: Vec4) {
    for (lane, word) in value.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_of_three(p: Vec4) -> f32 {
    p[2] + (p[1] + p[0])
}
const ELEMENT_NEXT: u32 = 0;
const ELEMENT_PREVIOUS: u32 = 4;
const HK_MAP_NO_EFFECT: u32 = 0x00a2_9680;
const POOL_COUNT: u32 = 0x10;
const POOL_HEAD: u32 = 0x0c;
type Vec4 = [f32; 4];
fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn hk_map_init(e: &mut Engine, map: u32) {
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
}
fn limit_to_range(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        return low;
    }
    if value > high {
        high
    } else {
        value
    }
}
fn round_half_away(e: &mut Engine, bits: u32) -> i32 {
    let value = x87_load32(bits);
    let half = e.mem.f64(0x0101_1588);
    let adjusted = if parity_even(fcom_ah(value, 0.0) & 5) {
        rounded(value + half)
    } else {
        rounded(value - half)
    };
    e.call(CRT_FTOL, &args![adjusted]).i32()
}
const CRT_FTOL: u32 = 0x00ec_62c0;
const CRT_SQRT: u32 = 0x00ec_6040;
const FILL_EAR_COUNT: u32 = 0xb8;
const FILL_PLANE: u32 = 0x160;
const FILL_POINTS: u32 = 0x54;
const FILL_RING_COUNT: u32 = 0xc4;
const FILL_VERTEX_LIST: u32 = 0x38;
const HULL_CONSTRUCTOR: u32 = 0x00d7_6ca0;
const MESH_DIRTY_FLAG: u32 = 0x101;
const SQUARE_TO_DIRECTION: u32 = 0x00de_9650;
const TRIANGLE_VERTEX_1: u32 = 0x0c;
const TRIANGLE_VERTEX_2: u32 = 0x10;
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
fn fill_ring_attempt(e: &mut Engine, this: Ptr, s: u32, ring: u32, seed: u32) -> bool {
    let mesh = this.addr();
    let t = s + 0x200;
    let vertices = s + FILL_VERTEX_LIST;
    let points = s + FILL_POINTS;
    let plane = s + FILL_PLANE;
    let located = s + 0xd0;
    let result = s + 0xe0;
    let edge_out = s + 0x80;
    let descriptor = s + 0x154;
    let from = s + 0x1e0;
    let to = s + 0x1f0;
    let pairs = s + 0x2c;
    let list = s + 0xf8;
    let new_triangles = s + 0x68;
    let unlinked = s + 0x74;
    let scratch = s + 0x8e0;

    build_local_triangulator(e, t);
    let minus_one = e.mem.u32(0x0101_2054);
    let zero = e.mem.u32(0x0101_1d78);
    let one = e.mem.u32(0x0101_2068);
    for (lane, value) in [minus_one, minus_one, zero, zero].into_iter().enumerate() {
        e.mem.set_u32(
            from + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
    for (lane, value) in [one, one, zero, zero].into_iter().enumerate() {
        e.mem.set_u32(
            to + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
    typed_call!(
        FAMILY,
        0x00e2_7b50,
        crate::havok::utility_ops::hkgpmesh::builds_the_transform_of_a_projection_and_resets(
            e,
            Ptr::new(t),
            Ptr::new(from),
            Ptr::new(to),
            0.0,
            1
        )
    );
    let data = e.mem.u32(points);
    let size = e.mem.u32(points + 4);
    e.mem.set_u32(descriptor, data);
    e.mem.set_u32(descriptor + 4, size);
    e.mem.set_u32(descriptor + 8, 0x10);
    let mut ok = true;
    typed_call!(
        FAMILY,
        0x00e2_7c90,
        crate::havok::utility_ops::hkgpmesh::aligns_the_projection_with_a_direction(
            e,
            Ptr::new(t),
            Ptr::new(descriptor),
            plane,
            1,
            1
        )
    );

    let mut index = 0i32;
    if e.mem.i32(vertices + 4) > 0 {
        loop {
            let vertex = e.mem.u32(
                e.mem
                    .u32(vertices)
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            let low = e.mem.i32(t + 0x65c);
            let position = load_vec(e, vertex + VERTEX_POSITION);
            let (x, y) = grid_position(e, t + 0x6a0, position, low);
            typed_call!(
                FAMILY,
                0x00e2_4200,
                crate::havok::link_ops::hkgpmesh::locates_a_grid_point_in_the_triangulation(
                    e,
                    Ptr::new(t),
                    Ptr::new(located),
                    x,
                    y
                )
            )
            .cast::<()>();
            typed_call!(
                FAMILY,
                0x00e2_7ea0,
                crate::havok::utility_ops::hkgpmesh::triangulator_insert_point(
                    e,
                    Ptr::new(t),
                    Ptr::new(result),
                    x as u32,
                    y as u32,
                    1,
                    Ptr::new(located),
                    0
                )
            )
            .cast::<()>();
            if e.mem.u32(result) == 0 {
                let inserted = e.mem.u32(result + 4);
                let corner = e.mem.u32(result + 8);
                let placed = e.mem.u32(
                    inserted
                        .wrapping_add(TRIANGLE_VERTEX_0)
                        .wrapping_add(corner.wrapping_mul(4)),
                );
                let word = e.mem.u32(placed + 0x10);
                e.mem
                    .set_u32(placed + 0x10, (word & 1) | (index as u32).wrapping_mul(2));
            } else {
                ok = false;
            }
            index += 1;
            if index >= e.mem.i32(vertices + 4) {
                break;
            }
        }
    }

    e.mem.set_u32(pairs, 0);
    e.mem.set_u32(pairs + 4, 0);
    e.mem.set_u32(pairs + 8, 0x8000_0000);
    let mut entry_index = 0i32;
    if e.mem.i32(ring + 4) > 0 {
        loop {
            let entry = e
                .mem
                .u32(ring)
                .wrapping_add((entry_index as u32).wrapping_mul(0x40));
            let entry_triangle = e.mem.u32(entry);
            let entry_edge = e.mem.u32(entry + 4);
            array_push_pair(e, pairs, entry_triangle, entry_edge);
            array_push_pair(e, pairs, entry_triangle, next_corner(entry_edge));
            array_push_pair(e, pairs, entry_triangle, previous_corner(entry_edge));
            e.mem.set_u32(list, list + 0xc);
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 8, 0x8000_0004);
            array_push_word(e, list, entry_index as u32);
            let low = e.mem.i32(t + 0x65c);
            let end_vertex = e.mem.u32(
                entry_triangle
                    .wrapping_add(TRIANGLE_VERTEX_0)
                    .wrapping_add(next_corner(entry_edge).wrapping_mul(4)),
            );
            let end_position = load_vec(e, end_vertex + VERTEX_POSITION);
            let (x2, y2) = grid_position(e, t + 0x6a0, end_position, low);
            let start_vertex = e.mem.u32(
                entry_triangle
                    .wrapping_add(TRIANGLE_VERTEX_0)
                    .wrapping_add(entry_edge.wrapping_mul(4)),
            );
            let start_position = load_vec(e, start_vertex + VERTEX_POSITION);
            let (x1, y1) = grid_position(e, t + 0x6a0, start_position, low);
            typed_call!(
                FAMILY,
                0x00e2_6010,
                crate::havok::utility_ops::hkgpmesh::triangulator_insert_edge(
                    e,
                    Ptr::new(t),
                    Ptr::new(edge_out),
                    x1,
                    y1,
                    x2,
                    y2,
                    1,
                    list
                )
            )
            .cast::<()>();
            if e.mem.u32(edge_out) != 0 {
                ok = false;
            }
            let allocator = memory_allocator(e);
            e.mem.set_u32(list + 4, 0);
            array_free_storage(e, allocator, list, 4);
            entry_index += 1;
            if entry_index >= e.mem.i32(ring + 4) {
                break;
            }
        }
    }
    if typed_call!(
        FAMILY,
        0x00e2_4b70,
        crate::havok::link_ops::hkgpmesh::labels_the_regions_between_marked_edges(e, Ptr::new(t))
    ) < 2
    {
        ok = false;
    }
    typed_call!(
        FAMILY,
        0x00e2_4fa0,
        crate::havok::link_ops::hkgpmesh::flips_edges_until_the_triangulation_is_stable(
            e,
            Ptr::new(t)
        )
    );

    let mut pass = 0i32;
    loop {
        let mut triangle = e.mem.u32(t + 0x34);
        if ok {
            while triangle != 0 {
                if has_label_one(e, triangle) {
                    let mut corner = 0u32;
                    while ok && corner < 3 {
                        let across =
                            e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner) & 0xffff_fffc;
                        if has_label_one(e, across) {
                            let first = ring_vertex_of(
                                e,
                                vertices,
                                e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner),
                            );
                            let next_vertex = e
                                .mem
                                .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(corner));
                            let second = ring_vertex_of(e, vertices, next_vertex);
                            let mut j = 0i32;
                            while j < e.mem.i32(pairs + 4) {
                                let at = e.mem.u32(pairs).wrapping_add((j as u32).wrapping_mul(8));
                                let pair_triangle = e.mem.u32(at);
                                let pair_edge = e.mem.u32(at + 4);
                                let start = e.mem.u32(pair_triangle + 8 + 4 * pair_edge);
                                let end = e.mem.u32(pair_triangle + 8 + 4 * next_corner(pair_edge));
                                let matches = (start == first && end == second)
                                    || (start == second && end == first);
                                if matches {
                                    ok &= try_flip_ring_edge(e, triangle, corner, &mut pass);
                                }
                                j += 1;
                            }
                        }
                        corner += 1;
                    }
                }
                if !ok {
                    break;
                }
                triangle = e.mem.u32(triangle);
            }
        }
        pass += 1;
        if pass >= 1 {
            break;
        }
    }
    let mut filled = false;
    let more_found = typed_call!(
        FAMILY,
        0x00e2_3bb0,
        crate::havok::service_ops::hkgpmesh::compares_the_edges_found_in_the_table_with_those_lost(
            e,
            Ptr::new(t)
        )
    );
    if !more_found && ok {
        let vertex_count = e.mem.i32(vertices + 4);
        e.mem.set_u32(new_triangles, 0);
        e.mem.set_u32(new_triangles + 4, 0);
        e.mem.set_u32(new_triangles + 8, 0x8000_0000);
        e.mem.set_u32(unlinked, 0);
        e.mem.set_u32(unlinked + 4, 0);
        e.mem.set_u32(unlinked + 8, 0x8000_0000);
        let mut local = e.mem.u32(t + 0x34);
        while local != 0 {
            if has_label_one(e, local) {
                let corners = [
                    ring_vertex_of(e, vertices, e.mem.u32(local + 8)),
                    ring_vertex_of(e, vertices, e.mem.u32(local + 0xc)),
                    ring_vertex_of(e, vertices, e.mem.u32(local + 0x10)),
                ];
                let element = typed_call!(
                    FAMILY,
                    0x00e2_41a0,
                    crate::havok::agent_ops::hkgpmesh::adds_a_copy_of_a_triangle_to_the_pool(
                        e,
                        Ptr::<()>::new(mesh + MESH_TRIANGLE_POOL),
                        Ptr::new(scratch)
                    )
                );

                let seed_part = e.mem.u32(seed + 0x30);
                e.mem.set_u32(element + 0x30, seed_part);
                for link in 0..3u32 {
                    e.mem.set_u32(element + TRIANGLE_LINK_0 + 4 * link, 0);
                }
                let seed_tag = e.mem.u32(seed + 0x38);
                e.mem.set_u32(element + 0x38, seed_tag);
                e.mem.set_u32(element + TRIANGLE_VERTEX_1, corners[1]);
                e.mem.set_u32(element + TRIANGLE_VERTEX_2, corners[2]);
                e.mem.set_u32(element + TRIANGLE_VERTEX_0, corners[0]);
                typed_call!(
                    FAMILY,
                    0x00e1_1710,
                    crate::havok::scene_ops::hkgpmesh::mesh_set_plane(
                        e,
                        this,
                        Ptr::<()>::new(corners[0] + VERTEX_POSITION),
                        Ptr::<()>::new(corners[1] + VERTEX_POSITION),
                        Ptr::<()>::new(corners[2] + VERTEX_POSITION),
                        Ptr::<()>::new(element + TRIANGLE_PLANE),
                        1
                    )
                );
                let delta = local.wrapping_sub(element);
                for corner in 0..3u32 {
                    let link = e
                        .mem
                        .u32((element + TRIANGLE_LINK_0 + 4 * corner).wrapping_add(delta));
                    let probe = s + 0x140;
                    e.mem.set_u32(probe, link & 0xffff_fffc);
                    e.mem.set_u32(probe + 4, link & 3);
                    let found = typed_call!(
                        FAMILY,
                        0x00e2_3900,
                        crate::havok::dispatch_ops::hkgpmesh::matches_both_vertices_of_the_key(
                            e,
                            Ptr::new(t),
                            Ptr::new(probe)
                        )
                    );
                    if found != 0 {
                        let words = e.mem.u32(found);
                        let ring_index = e.mem.u32(words);
                        let entry = e.mem.u32(ring).wrapping_add(ring_index.wrapping_mul(0x40));
                        let entry_triangle = e.mem.u32(entry);
                        let entry_edge = e.mem.u32(entry + 4);
                        e.mem.set_u32(
                            element + TRIANGLE_LINK_0 + 4 * corner,
                            entry_edge.wrapping_add(entry_triangle),
                        );
                        if entry_triangle != 0 {
                            e.mem.set_u32(
                                entry_triangle + TRIANGLE_LINK_0 + 4 * entry_edge,
                                corner.wrapping_add(element),
                            );
                        }
                    } else {
                        array_push_pair(e, unlinked, element, corner);
                    }
                }
                array_push_word(e, new_triangles, element);
            }
            local = e.mem.u32(local);
        }
        typed_call!(
            FAMILY,
            0x00e1_24d0,
            crate::havok::dispatch_ops::hkgpmesh::links_opposite_edges_and_drops_both_pairs(
                e,
                this,
                Ptr::new(unlinked)
            )
        );
        let rings = e.mem.u32(s + FILL_RING_COUNT);
        if e.mem.u32(unlinked + 4) == 0 {
            e.mem.set_u32(s + FILL_RING_COUNT, rings.wrapping_add(1));
            filled = true;
        } else {
            let count = e.mem.i32(new_triangles + 4);
            for index in 0..count.max(0) as u32 {
                let made = e.mem.u32(e.mem.u32(new_triangles).wrapping_add(4 * index));
                typed_call!(
                    FAMILY,
                    0x00e1_3f10,
                    crate::havok::link_ops::hkgpmesh::unlinks_and_releases_a_triangle(
                        e, this, made
                    )
                );
            }

            let allocator = memory_allocator(e);
            array_reserve_for_append(e, allocator, vertices, 0, 4);
            e.mem.set_i32(vertices + 4, vertex_count);
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(new_triangles + 4, 0);
        array_free_storage(e, allocator, new_triangles, 4);
        e.mem.set_u32(new_triangles, 0);
        e.mem.set_u32(new_triangles + 8, 0x8000_0000);
        let allocator = memory_allocator(e);
        e.mem.set_u32(unlinked + 4, 0);
        array_free_storage(e, allocator, unlinked, 8);
        e.mem.set_u32(unlinked, 0);
        e.mem.set_u32(unlinked + 8, 0x8000_0000);
    }
    let allocator = memory_allocator(e);
    e.mem.set_u32(pairs + 4, 0);
    array_free_storage(e, allocator, pairs, 8);
    e.mem.set_u32(pairs, 0);
    e.mem.set_u32(pairs + 8, 0x8000_0000);
    destroy_local_triangulator(e, t);
    filled
}
fn release_fill_points(e: &mut Engine, s: u32) {
    let allocator = memory_allocator(e);
    let points = s + FILL_POINTS;
    e.mem.set_u32(points + 4, 0);
    array_free_storage(e, allocator, points, 16);
    e.mem.set_u32(points, 0);
    e.mem.set_u32(points + 8, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00d7_6940,
        crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_destruct(e, Ptr::new(s + 0x17c))
    );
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
fn shuffle_c9(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn shuffle_d2(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}
fn static_zero_pair(e: &mut Engine) -> (u32, u32) {
    if e.mem.u8(0x0126_ebf0) & 1 == 0 {
        let guard = e.mem.u32(0x0126_ebf0);
        e.mem.set_u32(0x0126_ebf0, guard | 1);
        e.mem.set_u32(0x0126_ebe8, 0);
        e.mem.set_u32(0x0126_ebec, 0);
    }
    (e.mem.u32(0x0126_ebe8), e.mem.u32(0x0126_ebec))
}
const ERROR_REPORTER: u32 = 0x0126_8360;
const MESH_SOURCE_FILE: u32 = 0x010e_aeb4;
const STRING_BUFFER_APPEND_INT: u32 = 0x00cc_0280;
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
fn has_label_one(e: &Engine, triangle: u32) -> bool {
    e.mem.u16(triangle + 0x20) & 0xfff0 == 0x10
}
fn ring_vertex_of(e: &Engine, vertices: u32, local_vertex: u32) -> u32 {
    let index = e.mem.u32(local_vertex + 0x10) >> 1;
    e.mem
        .u32(e.mem.u32(vertices).wrapping_add(index.wrapping_mul(4)))
}
fn try_flip_ring_edge(e: &mut Engine, triangle: u32, corner: u32, pass: &mut i32) -> bool {
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
    if link & 0xffff_fffc == 0 {
        return false;
    }
    let vertex_a = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
    let vertex_b = e
        .mem
        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(corner));
    let (owner, owner_edge) = if vertex_not_above(e, vertex_a, vertex_b) {
        (triangle, corner)
    } else {
        (link & 0xffff_fffc, link & 3)
    };
    if edge_is_marked(e, owner, owner_edge) {
        return false;
    }
    let previous = previous_corner(corner);
    let edge = link & 3;
    let neighbour = link & 0xffff_fffc;
    let apex_slot = previous_corner(edge);
    let vertex_o = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * apex_slot);
    let vertex_p = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
    let (ox, oy) = (e.mem.i32(vertex_o + 8), e.mem.i32(vertex_o + 0xc));
    if orientation(e, vertex_p, vertex_a, ox, oy) <= 0 {
        return false;
    }
    let neighbour_b = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * edge);
    let (px, py) = (e.mem.i32(vertex_p + 8), e.mem.i32(vertex_p + 0xc));
    if orientation(e, vertex_o, neighbour_b, px, py) <= 0 {
        return false;
    }
    apply_edge_flip(e, triangle, corner);
    *pass = -1;
    true
}
fn apply_edge_flip(e: &mut Engine, triangle: u32, corner: u32) {
    let previous = previous_corner(corner);
    let p = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
    let a = e
        .mem
        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(previous));
    let (first_owner, first_edge) = edge_mark_owner(e, triangle, previous, p, a);
    let first_marked = edge_is_marked(e, first_owner, first_edge);
    if first_marked {
        clear_edge_mark(e, first_owner, first_edge);
    }
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
    let edge = link & 3;
    let neighbour = link & 0xffff_fffc;
    let apex_slot = previous_corner(edge);
    let vertex_o = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * apex_slot);
    let vertex_q = e
        .mem
        .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * next_corner(apex_slot));
    let (second_owner, second_edge) = edge_mark_owner(e, neighbour, apex_slot, vertex_o, vertex_q);
    let second_marked = edge_is_marked(e, second_owner, second_edge);
    if second_marked {
        clear_edge_mark(e, second_owner, second_edge);
    }

    let new_vertex = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * apex_slot);
    e.mem
        .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner, new_vertex);
    let old_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
    e.mem
        .set_u32(neighbour + TRIANGLE_VERTEX_0 + 4 * edge, old_vertex);
    let across = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
    let across_edge = across & 3;
    let across_triangle = across & 0xffff_fffc;
    e.mem.set_u32(
        neighbour + TRIANGLE_LINK_0 + 4 * edge,
        across_triangle.wrapping_add(across_edge),
    );
    if across_triangle != 0 {
        e.mem.set_u32(
            across_triangle + TRIANGLE_LINK_0 + 4 * across_edge,
            edge.wrapping_add(neighbour),
        );
    }
    let around = e.mem.u32(neighbour + TRIANGLE_LINK_0 + 4 * apex_slot);
    let around_edge = around & 3;
    let around_triangle = around & 0xffff_fffc;
    e.mem.set_u32(
        triangle + TRIANGLE_LINK_0 + 4 * corner,
        around_triangle.wrapping_add(around_edge),
    );
    if around_triangle != 0 {
        e.mem.set_u32(
            around_triangle + TRIANGLE_LINK_0 + 4 * around_edge,
            corner.wrapping_add(triangle),
        );
    }
    e.mem.set_u32(
        triangle + TRIANGLE_LINK_0 + 4 * previous,
        neighbour.wrapping_add(apex_slot),
    );
    if neighbour != 0 {
        e.mem.set_u32(
            neighbour + TRIANGLE_LINK_0 + 4 * apex_slot,
            previous.wrapping_add(triangle),
        );
    }
    if first_marked {
        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
        let slot = next_corner(link & 3);
        let owner = link & 0xffff_fffc;
        let from = e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * slot);
        let to = e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * next_corner(slot));
        let (mark_owner, mark_edge) = edge_mark_owner(e, owner, slot, from, to);
        set_edge_mark(e, mark_owner, mark_edge);
    }
    if second_marked {
        let slot = next_corner(previous);
        let from = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
        let to = e
            .mem
            .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(slot));
        let (mark_owner, mark_edge) = edge_mark_owner(e, triangle, slot, from, to);
        set_edge_mark(e, mark_owner, mark_edge);
    }
}
fn edge_is_marked(e: &Engine, triangle: u32, edge: u32) -> bool {
    (u32::from(e.mem.u16(triangle + 0x20)) & 7 & 1u32.wrapping_shl(edge)) as u8 != 0
}
fn orientation(e: &Engine, from: u32, to: u32, x: i32, y: i32) -> i32 {
    let (xa, ya) = (e.mem.i32(from + 8), e.mem.i32(from + 0xc));
    let (xb, yb) = (e.mem.i32(to + 8), e.mem.i32(to + 0xc));
    xb.wrapping_sub(xa)
        .wrapping_mul(y.wrapping_sub(ya))
        .wrapping_sub(yb.wrapping_sub(ya).wrapping_mul(x.wrapping_sub(xa)))
}
fn vertex_not_above(e: &Engine, from: u32, to: u32) -> bool {
    let (from_x, to_x) = (e.mem.i32(from + 8), e.mem.i32(to + 8));
    if from_x != to_x {
        return from_x < to_x;
    }
    e.mem.i32(from + 0xc) <= e.mem.i32(to + 0xc)
}
fn clear_edge_mark(e: &mut Engine, triangle: u32, edge: u32) {
    let flags = e.mem.u16(triangle + 0x20);
    let mask = u16::from_le_bytes(
        (!1u32.wrapping_shl(edge) | 0xfff8).to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    );
    e.mem.set_u16(triangle + 0x20, flags & mask);
}
fn edge_mark_owner(e: &Engine, triangle: u32, edge: u32, from: u32, to: u32) -> (u32, u32) {
    if !vertex_not_above(e, from, to) {
        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
        if link & 0xffff_fffc != 0 {
            return (link & 0xffff_fffc, link & 3);
        }
    }
    (triangle, edge)
}
fn mark_edge(e: &mut Engine, triangle: u32, edge: u32) {
    let from = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * edge);
    let to = e
        .mem
        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
    let (owner, owner_edge) = edge_mark_owner(e, triangle, edge, from, to);
    set_edge_mark(e, owner, owner_edge);
}
fn set_edge_mark(e: &mut Engine, triangle: u32, edge: u32) {
    let flags = u32::from(e.mem.u16(triangle + 0x20));
    let bit = 1u32.wrapping_shl(edge);
    e.mem.set_u16(
        triangle + 0x20,
        u16::from_le_bytes(
            ((((bit | flags) ^ flags) & 7) ^ flags).to_le_bytes()[..2]
                .try_into()
                .unwrap(),
        ),
    );
}
const TRIANGLE_PART: u32 = 0x34;
fn mesh_vertex_of_pair(e: &Engine, pairs: u32, local_vertex: u32) -> u32 {
    let index = e.mem.u32(local_vertex + 0x10) >> 1;
    let pair = pairs.wrapping_add(index.wrapping_mul(8));
    let triangle = e.mem.u32(pair);
    let corner = e.mem.u32(pair + 4);
    e.mem.u32(
        triangle
            .wrapping_add(TRIANGLE_VERTEX_0)
            .wrapping_add(corner.wrapping_mul(4)),
    )
}
fn set_array_of_arrays_size(e: &mut Engine, array: u32, count: i32) {
    let allocator = memory_allocator(e);
    let delta = count.wrapping_sub(e.mem.i32(array + 4));
    array_reserve_for_append(e, allocator, array, delta, 12);
    let size = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    let excess = size.wrapping_sub(count);
    let mut element = data.wrapping_add((count as u32).wrapping_mul(12));

    for _ in 0..excess.max(0) {
        let allocator = memory_allocator(e);
        e.mem.set_u32(element + 4, 0);
        array_free_storage(e, allocator, element, 8);
        e.mem.set_u32(element, 0);
        e.mem.set_u32(element + 8, 0x8000_0000);
        element = element.wrapping_add(12);
    }
    let size = e.mem.i32(array + 4);
    let missing = count.wrapping_sub(size);
    let mut element = e
        .mem
        .u32(array)
        .wrapping_add((size as u32).wrapping_mul(12));
    for _ in 0..missing.max(0) {
        if element != 0 {
            e.mem.set_u32(element, 0);
            e.mem.set_u32(element + 4, 0);
            e.mem.set_u32(element + 8, 0x8000_0000);
        }
        element = element.wrapping_add(12);
    }
    e.mem.set_i32(array + 4, count);
}
fn set_word_array_size(e: &mut Engine, array: u32, count: i32, fill: u32) {
    let allocator = memory_allocator(e);
    let delta = count.wrapping_sub(e.mem.i32(array + 4));
    array_reserve_for_append(e, allocator, array, delta, 4);
    let size = e.mem.i32(array + 4);
    let first = e.mem.u32(array).wrapping_add((size as u32).wrapping_mul(4));
    for word in 0..count.wrapping_sub(size).max(0) as u32 {
        e.mem.set_u32(first.wrapping_add(4 * word), fill);
    }
    e.mem.set_i32(array + 4, count);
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
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                frame,
                Ptr::new(text)
            )
        );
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
const MESH_VERTEX_POOL: u32 = 0x08;
fn cross_i32(a: i32, b: i32, c: i32, d: i32) -> i32 {
    a.wrapping_mul(d).wrapping_sub(b.wrapping_mul(c))
}
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn finish_inserted_edge(
    e: &mut Engine,
    this: Ptr,
    pair: u32,
    found: u32,
    triangle: u32,
    corner: u32,
    flip: u8,
    list: u32,
) -> (u32, u32) {
    let t = this.addr();
    let next = next_corner(corner);
    mark_edge(e, triangle, corner);
    e.mem.set_u32(pair, triangle);
    e.mem.set_u32(pair + 4, corner);
    if list != 0 {
        typed_call!(
            FAMILY,
            0x00e2_5cd0,
            crate::havok::agent_ops::hkgpmesh::adds_words_to_the_list_kept_for_an_edge(
                e,
                this,
                Ptr::new(pair),
                Ptr::new(list)
            )
        );
    }
    let (mut result_triangle, mut result_corner) = (triangle, corner);
    if flip != 0 {
        let first = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
        let second = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next);
        push_work(e, t, triangle, next);
        push_work(e, t, triangle, previous_corner(corner));
        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
        if link & 0xffff_fffc != 0 {
            push_work(e, t, link & 0xffff_fffc, next_corner(link & 3));
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
            push_work(e, t, link & 0xffff_fffc, previous_corner(link & 3));
        }
        typed_call!(
            FAMILY,
            0x00e2_5570,
            crate::havok::link_ops::hkgpmesh::flips_the_edges_of_the_queue(e, this)
        );
        typed_call!(
            FAMILY,
            0x00e2_4650,
            crate::havok::link_ops::hkgpmesh::turns_around_a_vertex_to_the_edge_towards_another(
                e,
                this,
                Ptr::new(found),
                triangle,
                corner,
                first,
                second
            )
        );
        result_triangle = e.mem.u32(found);
        result_corner = e.mem.u32(found + 4);
    }
    (result_triangle, result_corner)
}
fn locate_zero_pair(e: &mut Engine) -> (u32, u32) {
    if e.mem.u8(0x0126_ebfc) & 1 == 0 {
        let guard = e.mem.u32(0x0126_ebfc);
        e.mem.set_u32(0x0126_ebfc, guard | 1);
        e.mem.set_u32(0x0126_ebf4, 0);
        e.mem.set_u32(0x0126_ebf8, 0);
    }
    (e.mem.u32(0x0126_ebf4), e.mem.u32(0x0126_ebf8))
}
fn record_hint(e: &mut Engine, this: u32, triangle: u32) {
    let cell = triangle_hint_cell(e, triangle);
    e.mem.set_u32(this + 0x25c + 4 * cell, triangle);
    let flags = e.mem.u16(triangle + 0x20);
    e.mem.set_u16(triangle + 0x20, flags | 8);
}
fn push_work(e: &mut Engine, this: u32, triangle: u32, corner: u32) {
    array_push_pair(e, this + 0x40, triangle, corner);
}
fn triangle_hint_cell(e: &Engine, triangle: u32) -> u32 {
    let third = |sum: i32| -> i32 {
        let high = ((i64::from(sum) * 0x5555_5556) >> 32) as i32;
        high.wrapping_add(((high as u32) >> 31) as i32)
    };
    let vertex = |slot: u32| e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
    let sum = |offset: u32| {
        e.mem
            .i32(vertex(0) + offset)
            .wrapping_add(e.mem.i32(vertex(1) + offset))
            .wrapping_add(e.mem.i32(vertex(2) + offset))
    };
    let y = (third(sum(0xc)) >> 11).wrapping_shl(4);
    let x = third(sum(8)) >> 11;
    y.wrapping_add(x) as u32
}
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
const LARGEST_FLOAT: u32 = 0x0104_da48;
const MINIMUM_SIDE: u32 = 0x010c_bf48;
const SMALLEST_FLOAT: u32 = 0x0104_e148;
const CRT_COSINE: u32 = 0x00ec_9f70;
const CRT_SINE: u32 = 0x00ec_a0a0;
fn construct_edge_record(e: &mut Engine, record: u32) {
    e.mem.set_u8(record, 0);
    e.mem.set_u32(record + 4, record + 0x10);
    e.mem.set_u32(record + 8, 0);
    e.mem.set_u32(record + 0xc, 0x8000_0004);
}
fn copy_triangle_label(e: &mut Engine, triangle: u32, from: u32) {
    let own = e.mem.u16(triangle + 0x20);
    let source = e.mem.u16(from + 0x20);
    e.mem
        .set_u16(triangle + 0x20, ((own ^ source) & 0xf) ^ source);
    let tail = e.mem.u16(from + 0x22);
    e.mem.set_u16(triangle + 0x22, tail);
}
fn finish_edge_records(e: &mut Engine, records: u32) {
    for record in [1u32, 0] {
        typed_call!(
            FAMILY,
            0x00e2_4760,
            crate::havok::dispatch_ops::hkgpmesh::empties_the_array_at_plus_4(
                e,
                Ptr::<()>::new(records + 0x20 * record)
            )
        );
    }
}
fn new_triangulator_triangle(e: &mut Engine, this: u32, source: Ptr, vertices: [u32; 3]) -> u32 {
    let triangle = typed_call!(
        FAMILY,
        0x00e2_4850,
        crate::havok::agent_ops::hkgpmesh::adds_a_copy_of_a_0x24_byte_element_to_the_pool(
            e,
            Ptr::<()>::new(this + 0x28),
            source
        )
    );
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_0, vertices[0]);
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_1, vertices[1]);
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_2, vertices[2]);
    e.mem.set_u16(triangle + 0x20, 0);
    e.mem.set_u16(triangle + 0x22, 0);
    let cell = triangle_hint_cell(e, triangle);
    e.mem.set_u32(this + 0x25c + 4 * cell, triangle);
    let flags = e.mem.u16(triangle + 0x20);
    e.mem.set_u16(triangle + 0x20, flags | 8);
    triangle
}
fn new_triangulator_vertex(e: &mut Engine, this: u32, source: Ptr, x: u32, y: u32) -> u32 {
    let pool = this + 0x10;
    typed_call!(
        FAMILY,
        0x00e2_47c0,
        crate::havok::agent_ops::hkgpmesh::adds_a_copy_of_a_0x14_byte_element_to_the_pool(
            e,
            Ptr::new(pool),
            source
        )
    );

    let vertex = e.mem.u32(pool + POOL_HEAD);
    e.mem.set_u32(vertex + 8, x);
    e.mem.set_u32(vertex + 0xc, y);
    e.mem.set_u32(vertex + 0x10, 0xffff_ffff);
    vertex
}
fn take_edge_mark(e: &mut Engine, triangle: u32, edge: u32) -> bool {
    let from = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * edge);
    let to = e
        .mem
        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
    let (owner, owner_edge) = edge_mark_owner(e, triangle, edge, from, to);
    let marked = edge_is_marked(e, owner, owner_edge);
    if marked {
        clear_edge_mark(e, owner, owner_edge);
    }
    marked
}
fn take_over_link(e: &mut Engine, triangle: u32, link_slot: u32, old_link: u32, back_edge: u32) {
    let edge = old_link & 3;
    let neighbour = old_link & 0xffff_fffc;
    e.mem.set_u32(
        triangle + TRIANGLE_LINK_0 + 4 * link_slot,
        neighbour.wrapping_add(edge),
    );
    if neighbour != 0 {
        e.mem.set_u32(
            neighbour + TRIANGLE_LINK_0 + 4 * edge,
            triangle.wrapping_add(back_edge),
        );
    }
}
// Typed from 00e1de00
pub fn mesh_cut_and_cap(e: &mut Engine, this: Ptr, out: Ptr, plane: Ptr) -> Ptr {
    let mesh = this.addr();
    let o = out.addr();
    let p = plane.addr();
    e.with_stack(0x910, |e, frame| {
        let s = frame.addr();
        let rings = s + 0x24;
        let map_vertices = s + 0x48;
        let map_links = s + 0x54;
        let maximum = s + 0x60;
        let minimum = s + 0x70;
        let result = s + 0xe4;
        let rotation = s + 0x1f0;
        let located = s + 0x1a4;
        let edge_out = s + 0x180;
        let found_out = s + 0xb8;
        let from = s + 0x1b0;
        let to = s + 0x1c0;
        let plane_copy = s + 0xa0;
        let t = s + 0x220;
        e.mem.set_u32(rings, 0);
        e.mem.set_u32(rings + 4, 0);
        e.mem.set_u32(rings + 8, 0x8000_0000);
        let closed = typed_call!(FAMILY,0x00e1_2920, crate::havok::scene_ops::hkgpmesh::mesh_is_closed_manifold(e, this));
        typed_call!(FAMILY,0x00e1_bd30, crate::havok::agent_ops::hkgpmesh::mesh_cut(e, this, out, plane, 1)).cast::<()>();
        'cleanup: {
            if e.mem.u32(o) != 0 {
                break 'cleanup;
            }
            if closed {
                let mut side = 0u32;
                'sides: loop {
                    free_all_rings(e, rings);
                    e.mem.set_u32(rings + 4, 0);
                    // The rings of open edges of the triangles of this side.
                    let mut triangle = e.mem.u32(mesh + MESH_TRIANGLE_HEAD);
                    if triangle == 0 {
                        e.mem.set_u32(o, 3);
                        break 'cleanup;
                    }
                    while triangle != 0 {
                        if e.mem.u32(triangle + TRIANGLE_INDEX) == side {
                            for corner in 0..3u32 {
                                let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
                                if link & 0xffff_fffc != 0 {
                                    continue;
                                }
                                // Both end vertices have the float at `+0x30` equal to zero.
                                let first = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                                let value = x87_m32(e.mem.u32(first + 0x30));
                                if parity_even(fcom_ah(0.0, value) & 0x44) {
                                    continue;
                                }
                                let second = e
                                    .mem
                                    .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(corner));
                                let value = x87_m32(e.mem.u32(second + 0x30));
                                if parity_even(fcom_ah(0.0, value) & 0x44) {
                                    continue;
                                }
                                // The edge may already be on a ring.
                                let mut known = false;
                                let mut ring_index = 0i32;
                                while ring_index < e.mem.i32(rings + 4) {
                                    let ring = ring_at(e, rings, ring_index);
                                    let size = e.mem.i32(ring + 4);
                                    let mut entry = 0i32;
                                    while entry < size {
                                        let at = ring_entry(e, ring, entry);
                                        if e.mem.u32(at + 4).wrapping_add(e.mem.u32(at))
                                            == triangle.wrapping_add(corner)
                                        {
                                            known = true;
                                            break;
                                        }
                                        entry += 1;
                                    }
                                    ring_index += 1;
                                }
                                if known {
                                    continue;
                                }
                                let ring = typed_call!(FAMILY,0x00e2_48b0, crate::havok::scene_ops::hkgpmesh::mesh_internals_create_ring(e, triangle, corner));
                                if ring != 0 {
                                    array_push_word(e, rings, ring);
                                }
                            }
                        }
                        triangle = e.mem.u32(triangle);
                    }
                    if e.mem.i32(rings + 4) == 0 {
                        e.mem.set_u32(o, 3);
                        break 'cleanup;
                    }
                    // Rings of two entries are joined up and dropped; so are rings of three entries
                    // that lie in one triangle.
                    let mut ring_index = 0i32;
                    let mut count = e.mem.i32(rings + 4);
                    while ring_index < count {
                        let ring = ring_at(e, rings, ring_index);
                        let size = e.mem.i32(ring + 4);
                        let mut remove = false;
                        if size == 2 {
                            let first = ring_entry(e, ring, 0);
                            let second = ring_entry(e, ring, 1);
                            let value = e.mem.u32(second).wrapping_add(e.mem.u32(second + 4));
                            let slot = e
                                .mem
                                .u32(first)
                                .wrapping_add(TRIANGLE_LINK_0)
                                .wrapping_add(e.mem.u32(first + 4).wrapping_mul(4));
                            e.mem.set_u32(slot, value);
                            let second_triangle = e.mem.u32(second);
                            if second_triangle != 0 {
                                let value = e.mem.u32(first + 4).wrapping_add(e.mem.u32(first));
                                let slot = second_triangle
                                    .wrapping_add(TRIANGLE_LINK_0)
                                    .wrapping_add(e.mem.u32(second + 4).wrapping_mul(4));
                                e.mem.set_u32(slot, value);
                            }
                            remove = true;
                        } else if size == 3 {
                            let first = e.mem.u32(ring_entry(e, ring, 0));
                            if first == e.mem.u32(ring_entry(e, ring, 1))
                                && first == e.mem.u32(ring_entry(e, ring, 2))
                            {
                                remove = true;
                            }
                        }
                        if remove {
                            free_ring(e, ring);
                            count = e.mem.i32(rings + 4).wrapping_sub(1);
                            e.mem.set_i32(rings + 4, count);
                            if count != ring_index {
                                let last = ring_at(e, rings, count);
                                let slot = e
                                    .mem
                                    .u32(rings)
                                    .wrapping_add((ring_index as u32).wrapping_mul(4));
                                e.mem.set_u32(slot, last);
                            }
                            ring_index -= 1;
                        }
                        ring_index += 1;
                    }
                    if count != 0 {
                        // The basis: `a` is perpendicular to the plane, `b` and `c` complete it.
                        let bits = [e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8)];
                        let magnitude = |value: u32| x87_quiet_bits(value) & 0x7fff_ffff;
                        let abs_x = magnitude(bits[0]);
                        let abs_y = magnitude(bits[1]);
                        let abs_z = magnitude(bits[2]);
                        let start = [
                            e.mem.u32(BOX_START),
                            e.mem.u32(BOX_START + 4),
                            e.mem.u32(BOX_START + 8),
                            e.mem.u32(BOX_START + 12),
                        ];
                        for (lane, value) in start.into_iter().enumerate() {
                            e.mem.set_u32(minimum + 4 * u32::try_from(lane).expect("index fits in a game word"), value);
                            e.mem.set_u32(maximum + 4 * u32::try_from(lane).expect("index fits in a game word"), value);
                        }
                        let mut smaller = abs_x;
                        let mut axis_b = 1usize;
                        let mut other = 0usize;
                        if fcom_ah(x87_load32(abs_x), x87_load32(abs_y)) & 0x41 == 0 {
                            smaller = abs_y;
                            axis_b = 0;
                            other = 1;
                        }
                        let mut axis_c = 2usize;
                        if fcom_ah(x87_load32(smaller), x87_load32(abs_z)) & 0x41 == 0 {
                            axis_c = other;
                        }
                        let mut raw = [0u32; 4];
                        raw[axis_b] = x87_quiet_bits(bits[axis_c]);
                        raw[axis_c] = x87_quiet_bits(bits[axis_b]) ^ 0x8000_0000;
                        let raw = raw.map(f32::from_bits);
                        let squared = sum_of_three(mul_ps(raw, raw));
                        let scale = reciprocal_length_scale(e, squared);
                        let a = mul_ps([scale; 4], raw);
                        let normal = load_vec(e, p);
                        let normal_d2 = [normal[2], normal[0], normal[1], normal[3]];
                        let normal_c9 = [normal[1], normal[2], normal[0], normal[3]];
                        let a_d2 = [a[2], a[0], a[1], a[3]];
                        let a_c9 = [a[1], a[2], a[0], a[3]];
                        let first = sub_ps(mul_ps(normal_c9, a_d2), mul_ps(normal_d2, a_c9));
                        let squared = sum_of_three(mul_ps(first, first));
                        let scale = reciprocal_length_scale(e, squared);
                        let b = mul_ps([scale; 4], first);
                        let b_d2 = [b[2], b[0], b[1], b[3]];
                        let b_c9 = [b[1], b[2], b[0], b[3]];
                        let second = sub_ps(mul_ps(b_d2, a_c9), mul_ps(b_c9, a_d2));
                        let squared = sum_of_three(mul_ps(second, second));
                        let scale = reciprocal_length_scale(e, squared);
                        let c = mul_ps([scale; 4], second);
                        let a = if side != 0 {
                            let minus_one = e.mem.f32(0x0101_2054);
                            mul_ps([minus_one; 4], a)
                        } else {
                            a
                        };
                        let zero = e.mem.f32(0x0101_1d78);
                        store_vec(e, rotation, [a[0], b[0], c[0], zero]);
                        store_vec(e, rotation + 0x10, [a[1], b[1], c[1], zero]);
                        store_vec(e, rotation + 0x20, [a[2], b[2], c[2], zero]);
                        // Every entry's position is rotated and the bounding box taken.
                        let mut ring_index = 0i32;
                        let mut largest = load_vec(e, maximum);
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring = ring_at(e, rings, ring_index);
                            let mut entry_index = 0i32;
                            while entry_index < e.mem.i32(ring + 4) {
                                let entry = ring_entry(e, ring, entry_index);
                                let vertex = ring_entry_vertex(e, entry);
                                typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(entry + 0x10), Ptr::new(rotation), Ptr::new(vertex + VERTEX_POSITION)));
                                let rotated = load_vec(e, entry + 0x10);
                                if ring_index == 0 && entry_index == 0 {
                                    store_vec(e, minimum, rotated);
                                    largest = rotated;
                                } else {
                                    let lowest = min_ps(load_vec(e, minimum), rotated);
                                    store_vec(e, minimum, lowest);
                                    largest = max_ps(load_vec(e, maximum), rotated);
                                }
                                store_vec(e, maximum, largest);
                                entry_index += 1;
                            }
                            ring_index += 1;
                        }
                        let extent = sub_ps(largest, load_vec(e, minimum));
                        let limit = x87_load32(e.mem.u32(0x0104_da4c));
                        if fcom_ah(limit, x87_m32(extent[0].to_bits())) & 0x41 == 0
                            || fcom_ah(limit, x87_m32(extent[1].to_bits())) & 0x41 == 0
                        {
                            e.mem.set_u32(o, 4);
                            memory_allocator(e);
                            break 'sides;
                        }
                        // The triangulator, first with the unit square and then with the box.
                        let minus_one = e.mem.u32(0x0101_2054);
                        let zero = e.mem.u32(0x0101_1d78);
                        let one = e.mem.u32(0x0101_2068);
                        for (lane, value) in
                            [minus_one, minus_one, zero, zero].into_iter().enumerate()
                        {
                            e.mem.set_u32(from + 4 * u32::try_from(lane).expect("index fits in a game word"), value);
                        }
                        for (lane, value) in [one, one, zero, zero].into_iter().enumerate() {
                            e.mem.set_u32(to + 4 * u32::try_from(lane).expect("index fits in a game word"), value);
                        }
                        build_local_triangulator(e, t);
                        typed_call!(FAMILY,0x00e2_7b50, crate::havok::utility_ops::hkgpmesh::builds_the_transform_of_a_projection_and_resets(e, Ptr::new(t), Ptr::new(from), Ptr::new(to), 0.0, 1));
                        typed_call!(FAMILY,0x00e2_7b50, crate::havok::utility_ops::hkgpmesh::builds_the_transform_of_a_projection_and_resets(e, Ptr::new(t), Ptr::new(minimum), Ptr::new(maximum), 0.0, 1));
                        // Every entry's position goes to the grid.
                        let mut ring_index = 0i32;
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring = ring_at(e, rings, ring_index);
                            let mut entry_index = 0i32;
                            while entry_index < e.mem.i32(ring + 4) {
                                let entry = ring_entry(e, ring, entry_index);
                                let low = e.mem.i32(t + 0x65c);
                                let point = load_vec(e, entry + 0x10);
                                let (x, y) = grid_position(e, t + 0x6a0, point, low);
                                e.mem.set_u32(entry + 0x28, x as u32);
                                e.mem.set_u32(entry + 0x2c, y as u32);
                                entry_index += 1;
                            }
                            ring_index += 1;
                        }
                        // An edge whose end points are on one grid point is collapsed, and the side
                        // starts again.
                        let mut ring_index = 0i32;
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring = ring_at(e, rings, ring_index);
                            let size = e.mem.i32(ring + 4);
                            if size > 0 {
                                let mut entry_index = 0i32;
                                loop {
                                    let entry = ring_entry(e, ring, entry_index);
                                    entry_index += 1;
                                    let next = ring_entry(e, ring, entry_index.wrapping_rem(size));
                                    if e.mem.u32(entry + 0x28) == e.mem.u32(next + 0x28)
                                        && e.mem.u32(entry + 0x2c) == e.mem.u32(next + 0x2c)
                                    {
                                        let first = e.mem.u32(entry);
                                        let second = e.mem.u32(entry + 4);
                                        typed_call!(FAMILY,0x00e1_5ab0, crate::havok::link_ops::hkgpmesh::collapses_an_edge_and_removes_the_two_triangles(e, this, first, second, 0));
                                        destroy_local_triangulator(e, t);
                                        memory_allocator(e);
                                        continue 'sides;
                                    }
                                    if entry_index >= size {
                                        break;
                                    }
                                }
                            }
                            ring_index += 1;
                        }
                        // Entries of different rings on one grid point share their vertex.
                        let mut ring_index = 0i32;
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring_a = ring_at(e, rings, ring_index);
                            if e.mem.i32(ring_a + 4) > 0 {
                                let mut index_a = 0i32;
                                loop {
                                    let entry_a = ring_entry(e, ring_a, index_a);
                                    let mut other_index = 0i32;
                                    if e.mem.i32(rings + 4) > 0 {
                                        loop {
                                            let ring_b = ring_at(e, rings, other_index);
                                            if e.mem.i32(ring_b + 4) > 0 {
                                                let mut index_b = 0i32;
                                                loop {
                                                    let entry_b = ring_entry(e, ring_b, index_b);
                                                    if entry_a != entry_b
                                                        && e.mem.u32(entry_a + 0x28)
                                                            == e.mem.u32(entry_b + 0x28)
                                                        && e.mem.u32(entry_a + 0x2c)
                                                            == e.mem.u32(entry_b + 0x2c)
                                                    {
                                                        let vertex_b =
                                                            ring_entry_vertex(e, entry_b);
                                                        let vertex_a =
                                                            ring_entry_vertex(e, entry_a);
                                                        if vertex_a != vertex_b {
                                                            typed_call!(FAMILY,0x00e1_2bc0, crate::havok::link_ops::hkgpmesh::replaces_a_vertex_joins_the_new_edges_and_releases_it(e, this, vertex_a, vertex_b));
                                                        }
                                                    }
                                                    index_b += 1;
                                                    if index_b >= e.mem.i32(ring_b + 4) {
                                                        break;
                                                    }
                                                }
                                            }
                                            other_index += 1;
                                            if other_index >= e.mem.i32(rings + 4) {
                                                break;
                                            }
                                        }
                                    }
                                    index_a += 1;
                                    if index_a >= e.mem.i32(ring_a + 4) {
                                        break;
                                    }
                                }
                            }
                            ring_index += 1;
                        }
                        // The points go into the triangulator; the first map takes the new vertex
                        // to the entry's (triangle + edge).
                        local_hk_map(e, map_vertices);
                        let mut ring_index = 0i32;
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring = ring_at(e, rings, ring_index);
                            if e.mem.i32(ring + 4) > 0 {
                                let mut entry_index = 0i32;
                                loop {
                                    let entry = ring_entry(e, ring, entry_index);
                                    let x = e.mem.i32(entry + 0x28);
                                    let y = e.mem.i32(entry + 0x2c);
                                    typed_call!(FAMILY,0x00e2_4200, crate::havok::link_ops::hkgpmesh::locates_a_grid_point_in_the_triangulation(e, Ptr::new(t), Ptr::new(located), x, y)).cast::<()>();
                                    typed_call!(FAMILY,0x00e2_7ea0, crate::havok::utility_ops::hkgpmesh::triangulator_insert_point(e, Ptr::new(t), Ptr::new(result), x as u32, y as u32, 1, Ptr::new(located), 0)).cast::<()>();
                                    let status = e.mem.i32(result);
                                    if !(0..=1).contains(&status) {
                                        e.mem.set_u32(o, 5);
                                        finish_local_hk_map(e, map_vertices);
                                        destroy_local_triangulator(e, t);
                                        memory_allocator(e);
                                        break 'sides;
                                    }
                                    let value = e.mem.u32(entry + 4).wrapping_add(e.mem.u32(entry));
                                    let inserted = e.mem.u32(result + 4);
                                    let corner = e.mem.u32(result + 8);
                                    let vertex = e.mem.u32(
                                        inserted
                                            .wrapping_add(TRIANGLE_VERTEX_0)
                                            .wrapping_add(corner.wrapping_mul(4)),
                                    );
                                    let allocator = memory_allocator(e);
                                    e.call(
                                        HK_MAP_INSERT,
                                        &args![map_vertices, allocator, vertex, value],
                                    );
                                    entry_index += 1;
                                    if entry_index >= e.mem.i32(ring + 4) {
                                        break;
                                    }
                                }
                            }
                            ring_index += 1;
                        }
                        // The edges between consecutive entries go in.
                        let mut ring_index = 0i32;
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring = ring_at(e, rings, ring_index);
                            let mut entry_index = 0i32;
                            loop {
                                let size = e.mem.i32(ring + 4);
                                if entry_index >= size {
                                    break;
                                }
                                let entry = ring_entry(e, ring, entry_index);
                                entry_index += 1;
                                let next = ring_entry(e, ring, entry_index.wrapping_rem(size));
                                let x1 = e.mem.i32(entry + 0x28);
                                let y1 = e.mem.i32(entry + 0x2c);
                                let x2 = e.mem.i32(next + 0x28);
                                let y2 = e.mem.i32(next + 0x2c);
                                typed_call!(FAMILY,0x00e2_6010, crate::havok::utility_ops::hkgpmesh::triangulator_insert_edge(e, Ptr::new(t), Ptr::new(edge_out), x1, y1, x2, y2, 1, 0)).cast::<()>();
                                if e.mem.u32(edge_out) != 0 {
                                    e.mem.set_u32(o, 6);
                                    finish_local_hk_map(e, map_vertices);
                                    destroy_local_triangulator(e, t);
                                    memory_allocator(e);
                                    break 'sides;
                                }
                            }
                            ring_index += 1;
                        }
                        typed_call!(FAMILY,0x00e2_4b70, crate::havok::link_ops::hkgpmesh::labels_the_regions_between_marked_edges(e, Ptr::new(t)));
                        // The second map takes the triangulator's edge to the entry's (triangle +
                        // edge).
                        local_hk_map(e, map_links);
                        let mut ring_index = 0i32;
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring = ring_at(e, rings, ring_index);
                            let mut size = e.mem.i32(ring + 4);
                            let mut entry_index = 0i32;
                            if size > 0 {
                                loop {
                                    let entry = ring_entry(e, ring, entry_index);
                                    let entry_triangle = e.mem.u32(entry);
                                    let entry_edge = e.mem.u32(entry + 4);
                                    let next_index = entry_index + 1;
                                    let next = ring_entry(e, ring, next_index.wrapping_rem(size));
                                    let x1 = e.mem.i32(entry + 0x28);
                                    let y1 = e.mem.i32(entry + 0x2c);
                                    let x2 = e.mem.i32(next + 0x28);
                                    let y2 = e.mem.i32(next + 0x2c);
                                    typed_call!(FAMILY,0x00e2_4aa0, crate::havok::link_ops::hkgpmesh::finds_the_edge_between_two_grid_points(e, Ptr::new(t), Ptr::new(found_out), x1, y1, x2, y2))
                                        ;
                                    let allocator = memory_allocator(e);
                                    let key =
                                        e.mem.u32(found_out + 4).wrapping_add(e.mem.u32(found_out));
                                    let value = entry_edge.wrapping_add(entry_triangle);
                                    e.call(HK_MAP_INSERT, &args![map_links, allocator, key, value]);
                                    size = e.mem.i32(ring + 4);
                                    entry_index = next_index;
                                    if entry_index >= size {
                                        break;
                                    }
                                }
                            }
                            ring_index += 1;
                        }
                        // The plane the new triangles get: negated for side 0.
                        for word in 0..4u32 {
                            let value = e.mem.u32(p + 4 * word);
                            e.mem.set_u32(plane_copy + 4 * word, value);
                        }
                        if side == 0 {
                            let minus_one = e.mem.f32(0x0101_2054);
                            let negated = mul_ps([minus_one; 4], load_vec(e, plane_copy));
                            store_vec(e, plane_copy, negated);
                        }
                        // Every triangle of the triangulator that is kept becomes a mesh triangle.
                        let mut local = e.mem.u32(t + 0x34);
                        while local != 0 {
                            if e.mem.u8(local + 0x20) & 0x10 != 0 {
                                let pool = mesh + MESH_TRIANGLE_POOL;
                                let element = pool_take_element(e, pool, 0xa08, |e| {
                                    typed_call!(FAMILY,0x00e2_3530, crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(e, Ptr::new(pool)))
                                });
                                // The exe copies 15 uninitialised stack words over +8..+0x40 here; the
                                // words it does not set below (+0x34 to +0x40) keep them.
                                pool_link_front(e, pool, element);
                                let mut corners = [0u32; 3];
                                for (corner, found) in corners.iter_mut().enumerate() {
                                    let key =
                                        e.mem.u32(local + TRIANGLE_VERTEX_0 + 4 * u32::try_from(corner).expect("index fits in a game word"));
                                    *found = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(map_vertices), key, 0u32));
                                }
                                for (corner, found) in corners.into_iter().enumerate() {
                                    let vertex = e.mem.u32(
                                        (found & 0xffff_fffc)
                                            .wrapping_add(TRIANGLE_VERTEX_0)
                                            .wrapping_add((found & 3).wrapping_mul(4)),
                                    );
                                    e.mem.set_u32(
                                        element + TRIANGLE_VERTEX_0 + 4 * u32::try_from(corner).expect("index fits in a game word"),
                                        vertex,
                                    );
                                }
                                e.mem.set_u32(element + TRIANGLE_INDEX, side);
                                copy_vec(e, element + TRIANGLE_PLANE, plane_copy);
                                let delta = local.wrapping_sub(element);
                                for k in 0..3u32 {
                                    let link = e.mem.u32(local + TRIANGLE_LINK_0 + 4 * k);
                                    let key = (link & 3).wrapping_add(link & 0xffff_fffc);
                                    let found = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(map_links), key, 0u32));
                                    let found_edge = found & 3;
                                    let found_triangle = found & 0xffff_fffc;
                                    let slot = element + TRIANGLE_LINK_0 + 4 * k;
                                    if found_triangle == 0 {
                                        let allocator = memory_allocator(e);
                                        let value = element.wrapping_add(k);
                                        e.call(
                                            HK_MAP_INSERT,
                                            &args![
                                                map_links,
                                                allocator,
                                                value.wrapping_add(delta),
                                                value
                                            ],
                                        );
                                        e.mem.set_u32(slot, 0);
                                    } else {
                                        e.mem
                                            .set_u32(slot, found_edge.wrapping_add(found_triangle));
                                        e.mem.set_u32(
                                            found_triangle + TRIANGLE_LINK_0 + 4 * found_edge,
                                            element.wrapping_add(k),
                                        );
                                        typed_call!(FAMILY,0x00cb_1fb0, crate::havok::group_ops::hkmap::remove_by_key_answers_whether_the_key_was_there(e, Ptr::new(map_links), key));
                                    }
                                }
                            }
                            local = e.mem.u32(local);
                        }
                        finish_local_hk_map(e, map_links);
                        finish_local_hk_map(e, map_vertices);
                        destroy_local_triangulator(e, t);
                        memory_allocator(e);
                    }
                    side += 1;
                    if side >= 2 {
                        break;
                    }
                }
            }
            // The check of the result.
            if e.mem.u32(o) == 0 {
                let mut triangle = e.mem.u32(mesh + MESH_TRIANGLE_HEAD);
                while triangle != 0 {
                    for corner in 0..3u32 {
                        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
                        let neighbour = link & 0xffff_fffc;
                        if neighbour != 0 {
                            let own = e
                                .mem
                                .u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous_corner(corner));
                            let other = e
                                .mem
                                .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * previous_corner(link & 3));
                            if own == other {
                                e.mem.set_u32(o, 7);
                                break 'cleanup;
                            }
                        }
                    }
                    triangle = e.mem.u32(triangle);
                }
                if closed && !typed_call!(FAMILY,0x00e1_2920, crate::havok::scene_ops::hkgpmesh::mesh_is_closed_manifold(e, this)) {
                    e.mem.set_u32(o, 9);
                }
            }
        }
        free_all_rings(e, rings);
        e.mem.set_u32(rings + 4, 0);
        typed_call!(FAMILY,0x00e1_4a90, crate::havok::scene_ops::hkgpmesh::mesh_remove_orphan_vertices(e, this));
        let allocator = memory_allocator(e);
        e.mem.set_u32(rings + 4, 0);
        array_free_storage(e, allocator, rings, 4);
    });
    out
}

// Typed from 00e1f360
pub fn mesh_cut_and_cap_ov2(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    plane: Ptr,
    parts: Ptr,
    minimum_volume: f32,
    minimum_sphericity: f32,
) -> Ptr {
    let o = out.addr();
    let clone = typed_call!(
        FAMILY,
        0x00e1_c5e0,
        crate::havok::agent_ops::hkgpmesh::mesh_clone(e, this)
    )
    .cast::<()>();
    let clone_address = clone.addr();
    e.mem.set_u32(o, 10);
    e.with_stack(0x20, |e, frame| {
        let code_slot = frame.addr();
        let list = frame.addr() + 0x10;
        let code = typed_call!(
            FAMILY,
            0x00e1_de00,
            crate::havok::utility_ops::hkgpmesh::mesh_cut_and_cap(
                e,
                clone,
                Ptr::new(code_slot),
                plane
            )
        )
        .cast::<()>();
        let code = e.mem.u32(code.addr());
        e.mem.set_u32(o, code);
        if code == 0 {
            e.mem.set_u32(list, 0);
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 8, 0x8000_0000);
            typed_call!(
                FAMILY,
                0x00e1_2960,
                crate::havok::scene_ops::hkgpmesh::mesh_flood_fill_detached_parts(e, clone)
            );
            typed_call!(
                FAMILY,
                0x00e1_b820,
                crate::havok::agent_ops::hkgpmesh::mesh_explode_parts(
                    e,
                    clone,
                    Ptr::new(list),
                    1,
                    1
                )
            );
            let mut index = 0i32;
            while index < e.mem.i32(list + 4) {
                let part = e
                    .mem
                    .u32(e.mem.u32(list).wrapping_add((index as u32).wrapping_mul(4)));
                let hull = typed_call!(
                    FAMILY,
                    0x00e1_14a0,
                    crate::havok::dispatch_ops::hkgpmesh::returns_the_word_at_0xe4(
                        e,
                        Ptr::new(part)
                    )
                );
                if hull == 0 {
                    e.mem.set_u32(o, 2);
                } else {
                    let sphericity = f64::from(typed_call!(
                        FAMILY,
                        0x00d7_5440,
                        crate::havok::service_ops::hkgpconvexhull::hkgp_convex_hull_get_sphericity(
                            e,
                            Ptr::new(hull)
                        )
                    ));
                    let wanted = x87_load32(minimum_sphericity.to_bits());
                    let mut too_small = fcom_ah(wanted, sphericity) & 0x41 == 0;
                    if !too_small {
                        let volume = f64::from(typed_call!(
                            FAMILY,
                            0x00d7_52e0,
                            crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_get_volume(
                                e,
                                Ptr::new(hull)
                            )
                        ));
                        let wanted = x87_load32(minimum_volume.to_bits());
                        too_small = fcom_ah(wanted, volume) & 0x41 == 0;
                    }
                    if too_small {
                        e.mem.set_u32(o, 8);
                    }
                }
                index += 1;
            }
            let size = e.mem.i32(list + 4);
            if e.mem.u32(o) == 0 {
                for index in 0..size.max(0) as u32 {
                    let part = e
                        .mem
                        .u32(e.mem.u32(list).wrapping_add(index.wrapping_mul(4)));
                    array_push_word(e, parts.addr(), part);
                }
            } else {
                for index in 0..size.max(0) as u32 {
                    let part = e
                        .mem
                        .u32(e.mem.u32(list).wrapping_add(index.wrapping_mul(4)));
                    if part != 0 {
                        e.vcall(part, 0, &args![1u32]);
                    }
                }
            }
            let allocator = memory_allocator(e);
            e.mem.set_u32(list + 4, 0);
            array_free_storage(e, allocator, list, 4);
        }
    });
    if clone_address != 0 {
        e.vcall(clone_address, 0, &args![1u32]);
    }
    out
}

// Typed from 00e1f4e0
pub fn mesh_fill_holes(e: &mut Engine, this: Ptr, config: Ptr) {
    let mesh = this.addr();
    let cfg = config.addr();
    e.with_stack(0xb40, |e, frame| {
        let s = frame.addr();
        let triangles_before = e.mem.u32(mesh + 0x30);
        let vertices_before = e.mem.u32(mesh + 0x18);
        let directions = s + 0xa8;
        let plane = s + FILL_PLANE;
        let point = s + 0x80;
        let vertices = s + FILL_VERTEX_LIST;
        let points = s + FILL_POINTS;
        let hull = s + 0x17c;
        let build_config = s + 0x1a0;
        let strided = s + 0x148;
        let scratch = s + 0x8e0;
        e.mem.set_u32(s + FILL_RING_COUNT, 0);
        e.mem.set_u32(s + FILL_EAR_COUNT, 0);
        e.mem.set_u32(directions, 0);
        e.mem.set_u32(directions + 4, 0);
        e.mem.set_u32(directions + 8, 0x8000_0000);
        store_vec(e, plane, [0.0; 4]);
        for y in 0..8i32 {
            copy_vec(e, point, plane);
            let seventh = e.mem.f64(0x0101_5a40);
            let height = store_float(rounded(f64::from(y) /  seventh));
            e.mem.set_u32(point + 4, height);
            for x in 0..8i32 {
                let width = store_float(rounded(f64::from(x) /  e.mem.f64(0x0101_5a40)));
                e.mem.set_u32(point, width);
                let allocator = memory_allocator(e);
                let capacity = e.mem.u32(directions + 8) & 0x3fff_ffff;
                if e.mem.u32(directions + 4) == capacity {
                    typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(directions), 0x10u32 as i32));
                }
                let count = e.mem.u32(directions + 4);
                let slot = (count << 4).wrapping_add(e.mem.u32(directions));
                e.mem.set_u32(directions + 4, count.wrapping_add(1));
                e.call(SQUARE_TO_DIRECTION, &args![point, slot]);
            }
        }
        if e.mem.u32(cfg + 4) != 0 {
            e.mem.set_u32(vertices, 0);
            e.mem.set_u32(vertices + 4, 0);
            e.mem.set_u32(vertices + 8, 0x8000_0000);
            'restart: loop {
                let mut triangle = e.mem.u32(mesh + MESH_TRIANGLE_HEAD);
                while triangle != 0 {
                    for corner in 0..3u32 {
                        if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner) & 0xffff_fffc != 0 {
                            continue;
                        }
                        let ring = typed_call!(FAMILY,0x00e2_48b0, crate::havok::scene_ops::hkgpmesh::mesh_internals_create_ring(e, triangle, corner));
                        if ring == 0 || e.mem.i32(ring + 4) < 3 {
                            continue;
                        }
                        // The ring's vertices.
                        e.mem.set_u32(vertices + 4, 0);
                        for entry_index in 0..e.mem.i32(ring + 4).max(0) as u32 {
                            let entry =
                                e.mem.u32(ring).wrapping_add(entry_index.wrapping_mul(0x40));
                            let entry_triangle = e.mem.u32(entry);
                            let entry_edge = e.mem.u32(entry + 4);
                            let vertex = e.mem.u32(
                                entry_triangle
                                    .wrapping_add(TRIANGLE_VERTEX_0)
                                    .wrapping_add(entry_edge.wrapping_mul(4)),
                            );
                            array_push_word(e, vertices, vertex);
                        }
                        e.call(HULL_CONSTRUCTOR, &args![hull]);
                        let count = e.mem.i32(vertices + 4);
                        e.mem.set_u32(points, 0);
                        e.mem.set_u32(points + 4, 0);
                        e.mem.set_u32(points + 8, 0x8000_0000);
                        let allocator = memory_allocator(e);
                        array_reserve_for_append(e, allocator, points, count, 0x10);
                        e.mem.set_i32(points + 4, count);
                        for index in 0..count.max(0) as u32 {
                            let vertex = e.mem.u32(e.mem.u32(vertices) + 4 * index);
                            let target = e.mem.u32(points).wrapping_add(16 * index);
                            copy_vec(e, target, vertex + VERTEX_POSITION);
                        }
                        typed_call!(FAMILY,0x00d7_4d40, crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_build_config_build_config(e, Ptr::new(build_config)));
                        let data = e.mem.u32(points);
                        let size = e.mem.u32(points + 4);
                        e.mem.set_u32(strided, data);
                        e.mem.set_u32(strided + 4, size);
                        e.mem.set_u32(strided + 8, 0x10);
                        e.mem.set_u8(build_config, 1);
                        typed_call!(FAMILY,0x00d7_7200, crate::havok::agent_ops::hkgpconvexhull::hkgp_convex_hull_build_ov2(e, Ptr::new(hull), Ptr::new(strided), Ptr::new(build_config)));
                        let dimensions = typed_call!(FAMILY,0x00d7_4e10, crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_get_dimensions(e, Ptr::new(hull)));
                        let mut filled = false;
                        if dimensions >= 2 {
                            typed_call!(FAMILY,0x00d7_6d90, crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_get_best_projection_plane(e, Ptr::new(hull), Ptr::new(plane)));
                            let mut iteration = 0i32;
                            while iteration < e.mem.i32(directions + 4).wrapping_add(1) {
                                filled = fill_ring_attempt(e, this, s, ring, triangle);
                                if !filled {
                                    let source = e
                                        .mem
                                        .u32(directions)
                                        .wrapping_add((iteration as u32).wrapping_shl(4))
                                        .wrapping_sub(0x10);
                                    copy_vec(e, plane, source);
                                }
                                iteration += 1;
                                if filled {
                                    break;
                                }
                            }
                        }
                        typed_call!(FAMILY,0x00e2_3af0, crate::havok::dispatch_ops::hkgpmesh::empties_the_array_of_0x40_byte_elements(e, Ptr::new(ring), 1)).cast::<()>();
                        release_fill_points(e, s);
                        if filled {
                            continue 'restart;
                        }
                    }
                    triangle = e.mem.u32(triangle);
                }
                break;
            }
            let allocator = memory_allocator(e);
            e.mem.set_u32(vertices + 4, 0);
            array_free_storage(e, allocator, vertices, 4);
        }
        if e.mem.u32(cfg + 8) != 0 {
            let mut strict = true;
            'search: loop {
                let (first_triangle, first_edge) = static_zero_pair(e);
                let (second_triangle, second_edge) = static_zero_pair(e);
                let mut best = (first_triangle, first_edge, second_triangle, second_edge);
                let mut best_angle = x87_quiet_bits(e.mem.u32(0x0104_da48));
                let mut triangle = e.mem.u32(mesh + MESH_TRIANGLE_HEAD);
                while triangle != 0 {
                    for corner in 0..3u32 {
                        if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner) & 0xffff_fffc != 0 {
                            continue;
                        }
                        let next = next_corner(corner);
                        if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * next) & 0xffff_fffc == 0 {
                            continue;
                        }
                        // Round the end vertex of the edge, across the links, to the next open edge.
                        let mut current = triangle;
                        let mut index = next;
                        let (other, other_edge) = loop {
                            let link = e.mem.u32(current + TRIANGLE_LINK_0 + 4 * index);
                            let across = link & 0xffff_fffc;
                            index = next_corner(link & 3);
                            current = across;
                            if e.mem.u32(across + TRIANGLE_LINK_0 + 4 * index) & 0xffff_fffc == 0 {
                                break (across, index);
                            }
                        };
                        if other == triangle {
                            continue;
                        }
                        let end_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next);
                        let start_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                        let far_vertex = e.mem.u32(
                            other
                                .wrapping_add(TRIANGLE_VERTEX_0)
                                .wrapping_add(next_corner(other_edge).wrapping_mul(4)),
                        );
                        let origin = load_vec(e, end_vertex + VERTEX_POSITION);
                        let u = sub_ps(load_vec(e, start_vertex + VERTEX_POSITION), origin);
                        let w = sub_ps(load_vec(e, far_vertex + VERTEX_POSITION), origin);
                        let normal = sub_ps(
                            mul_ps(shuffle_d2(w), shuffle_c9(u)),
                            mul_ps(shuffle_c9(w), shuffle_d2(u)),
                        );
                        if strict {
                            let first_facing = sum_of_three(mul_ps(
                                load_vec(e, triangle + TRIANGLE_PLANE),
                                normal,
                            ));
                            if parity_even(fcom_ah(0.0, x87_m32(first_facing.to_bits())) & 0x05) {
                                continue;
                            }
                            let second_facing =
                                sum_of_three(mul_ps(load_vec(e, other + TRIANGLE_PLANE), normal));
                            if parity_even(fcom_ah(0.0, x87_m32(second_facing.to_bits())) & 0x05) {
                                continue;
                            }
                        }
                        let squared_u = sum_of_three(mul_ps(u, u));
                        if !parity_even(fcom_ah(x87_load32(squared_u.to_bits()), 0.0) & 0x44) {
                            continue;
                        }
                        let root = e
                            .call(CRT_SQRT, &args![x87_load32(squared_u.to_bits())])
                            .st0;
                        let inverse_u = store_float(rounded(1.0 /  x87_load32(store_float(root))));
                        let unit_u = mul_ps([f32::from_bits(inverse_u); 4], u);
                        let squared_w = sum_of_three(mul_ps(w, w));
                        if !parity_even(fcom_ah(x87_load32(squared_w.to_bits()), 0.0) & 0x44) {
                            continue;
                        }
                        let root = e
                            .call(CRT_SQRT, &args![x87_load32(squared_w.to_bits())])
                            .st0;
                        let inverse_w = store_float(rounded(1.0 /  x87_load32(store_float(root))));
                        let unit_w = mul_ps([f32::from_bits(inverse_w); 4], w);
                        let cosine = sum_of_three(mul_ps(unit_w, unit_u));
                        let angle = f64::from(typed_call!(FAMILY,0x00c7_4a70, crate::havok::maths::acos(e, x87_quiet(cosine))));
                        let angle_bits = store_float(angle);
                        if fcom_ah(x87_load32(best_angle), x87_load32(angle_bits)) & 0x41 == 0 {
                            best_angle = angle_bits;
                            best = (triangle, corner, other, other_edge);
                        }
                    }
                    triangle = e.mem.u32(triangle);
                }
                let (first, first_edge, second, second_edge) = best;
                if first == 0 {
                    if !strict {
                        break 'search;
                    }
                    strict = false;
                    continue 'search;
                }
                // The triangle between the two edges.
                let first_start = e.mem.u32(first + TRIANGLE_VERTEX_0 + 4 * first_edge);
                let first_end = e
                    .mem
                    .u32(first + TRIANGLE_VERTEX_0 + 4 * next_corner(first_edge));
                let second_far = e.mem.u32(
                    second
                        .wrapping_add(TRIANGLE_VERTEX_0)
                        .wrapping_add(next_corner(second_edge).wrapping_mul(4)),
                );
                let element = typed_call!(FAMILY,0x00e2_41a0, crate::havok::agent_ops::hkgpmesh::adds_a_copy_of_a_triangle_to_the_pool(e, Ptr::<()>::new(mesh + MESH_TRIANGLE_POOL), Ptr::new(scratch)));
                // The exe copies uninitialised stack words over the triangle here; the words it
                // does not set below (+0x34, +0x3c and +0x40) keep them.
                let part = e.mem.u32(first + 0x30);
                e.mem.set_u32(element + 0x30, part);
                for link in 0..3u32 {
                    e.mem.set_u32(element + TRIANGLE_LINK_0 + 4 * link, 0);
                }
                let tag = e.mem.u32(first + 0x38);
                e.mem.set_u32(element + 0x38, tag);
                e.mem.set_u32(element + TRIANGLE_VERTEX_0, first_end);
                e.mem.set_u32(element + TRIANGLE_VERTEX_1, first_start);
                e.mem.set_u32(element + TRIANGLE_VERTEX_2, second_far);
                typed_call!(FAMILY,0x00e1_1710, crate::havok::scene_ops::hkgpmesh::mesh_set_plane(e, this, Ptr::<()>::new(first_end + VERTEX_POSITION), Ptr::<()>::new(first_start + VERTEX_POSITION), Ptr::<()>::new(second_far + VERTEX_POSITION), Ptr::<()>::new(element + TRIANGLE_PLANE), 1));
                e.mem
                    .set_u32(first + TRIANGLE_LINK_0 + 4 * first_edge, element);
                e.mem
                    .set_u32(element + TRIANGLE_LINK_0, first_edge.wrapping_add(first));
                e.mem.set_u32(
                    element + TRIANGLE_LINK_0 + 8,
                    second_edge.wrapping_add(second),
                );
                if second != 0 {
                    e.mem.set_u32(
                        second + TRIANGLE_LINK_0 + 4 * second_edge,
                        element.wrapping_add(2),
                    );
                }
                let ears = e.mem.u32(s + FILL_EAR_COUNT);
                e.mem.set_u32(s + FILL_EAR_COUNT, ears.wrapping_add(1));
                strict = true;
            }
        }
        e.mem.set_u8(mesh + MESH_DIRTY_FLAG, 0);
        let created_triangles = e.mem.u32(mesh + 0x30).wrapping_sub(triangles_before);
        let created_vertices = e.mem.u32(mesh + 0x18).wrapping_sub(vertices_before);
        report_message(e, &[ReportPiece::Text(0x010e_b128)], 0xc62);
        report_message(
            e,
            &[
                ReportPiece::Text(0x010e_b100),
                ReportPiece::Int(created_triangles),
                ReportPiece::Text(0x010e_b10c),
                ReportPiece::Int(created_vertices),
                ReportPiece::Text(0x010e_b11c),
            ],
            0xc63,
        );
        let rings = e.mem.u32(s + FILL_RING_COUNT);
        let ears = e.mem.u32(s + FILL_EAR_COUNT);
        report_message(
            e,
            &[
                ReportPiece::Text(0x010e_b0ec),
                ReportPiece::Int(rings),
                ReportPiece::Text(0x010e_b0f8),
                ReportPiece::Int(ears),
            ],
            0xc64,
        );
        let allocator = memory_allocator(e);
        e.mem.set_u32(directions + 4, 0);
        array_free_storage(e, allocator, directions, 16);
    });
}

// Typed from 00e21100
pub fn mesh_retriangulate_from_planes(e: &mut Engine, this: Ptr) {
    let mesh = this.addr();
    let count = e.mem.i32(mesh + 0xd0);
    if count == 0 {
        return;
    }
    e.with_stack(0x870, |e, frame| {
        let s = frame.addr();
        // The locals, at the exe's frame offsets: the arrays of pairs (`a`), vectors (`c`) and labels
        // (`b`), the list for one edge, the located and inserted records and the triangulator `t`.
        let a = s + 0x1c;
        let c = s + 0x28;
        let b = s + 0x34;
        let list = s + 0x58;
        let result = s + 0x94;
        let points = s + 0xa0;
        let located = s + 0x144;
        let to = s + 0x150;
        let from = s + 0x160;
        let edge_out = s + 0x174;
        let t = s + 0x180;
        e.mem.set_u32(a, 0);
        e.mem.set_u32(a + 4, 0);
        e.mem.set_u32(a + 8, 0x8000_0000);
        e.mem.set_u32(b, 0);
        e.mem.set_u32(b + 4, 0);
        e.mem.set_u32(b + 8, 0x8000_0000);
        set_array_of_arrays_size(e, a, count);
        let count_again = e.mem.i32(mesh + 0xd0);
        set_word_array_size(e, b, count_again, 0xffff_ffff);
        let mut triangle = e.mem.u32(mesh + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let part = e.mem.i32(triangle + TRIANGLE_PART);
            if part >= 0 {
                let label = e.mem.u32(triangle + 0x38);
                let labels = e.mem.u32(b);
                e.mem
                    .set_u32(labels.wrapping_add((part as u32).wrapping_mul(4)), label);
                for corner in 0..3u32 {
                    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
                    if link & 0xffff_fffc == 0
                        || e.mem.i32((link & 0xffff_fffc) + TRIANGLE_PART) != part
                    {
                        let part_pairs = e.mem.u32(a).wrapping_add((part as u32).wrapping_mul(12));
                        array_push_pair(e, part_pairs, triangle, corner);
                    }
                }
            }
            triangle = e.mem.u32(triangle);
        }
        let mut part = 0i32;
        if e.mem.i32(a + 4) > 0 {
            // The corners the transform is built from: `(-1, -1, 0, 0)` and `(1, 1, 0, 0)` (the
            // floats at `01012054`, `01011d78` and `01012068`; every lane of the exe's UNPCKLPS
            // chain comes from one of them) and the stride of the points descriptor.
            let minus_one = e.mem.u32(0x0101_2054);
            let zero = e.mem.u32(0x0101_1d78);
            let one = e.mem.u32(0x0101_2068);
            e.mem.set_u32(s + 0xa8, 0x10);
            for (lane, value) in [minus_one, minus_one, zero, zero].into_iter().enumerate() {
                e.mem.set_u32(from + 4 * u32::try_from(lane).expect("index fits in a game word"), value);
            }
            for (lane, value) in [one, one, zero, zero].into_iter().enumerate() {
                e.mem.set_u32(to + 4 * u32::try_from(lane).expect("index fits in a game word"), value);
            }
            loop {
                let part_pairs = e.mem.u32(a).wrapping_add((part as u32).wrapping_mul(12));
                // The part's vertex positions, one vector per pair.
                e.mem.set_u32(c, 0);
                e.mem.set_u32(c + 4, 0);
                e.mem.set_u32(c + 8, 0x8000_0000);
                let pair_count = e.mem.i32(part_pairs + 4);
                let allocator = memory_allocator(e);
                array_reserve_for_append(e, allocator, c, pair_count, 0x10);
                e.mem.set_i32(c + 4, pair_count);
                let mut index = 0i32;
                while index < e.mem.i32(part_pairs + 4) {
                    let pair = e
                        .mem
                        .u32(part_pairs)
                        .wrapping_add((index as u32).wrapping_mul(8));
                    let pair_triangle = e.mem.u32(pair);
                    let pair_corner = e.mem.u32(pair + 4);
                    let vertex = e.mem.u32(
                        pair_triangle
                            .wrapping_add(TRIANGLE_VERTEX_0)
                            .wrapping_add(pair_corner.wrapping_mul(4)),
                    );
                    let target = e.mem.u32(c).wrapping_add((index as u32).wrapping_mul(16));
                    copy_vec(e, target, vertex + VERTEX_POSITION);
                    index += 1;
                }
                build_local_triangulator(e, t);
                typed_call!(FAMILY,0x00e2_7b50, crate::havok::utility_ops::hkgpmesh::builds_the_transform_of_a_projection_and_resets(e, Ptr::new(t), Ptr::new(from), Ptr::new(to), 0.0, 1));
                let vector_data = e.mem.u32(c);
                let vector_count = e.mem.u32(c + 4);
                e.mem.set_u32(points, vector_data);
                e.mem.set_u32(points + 4, vector_count);
                let plane_offset = (part as u32).wrapping_mul(16);
                let planes = e.mem.u32(mesh + 0xcc);
                typed_call!(FAMILY,0x00e2_7c90, crate::havok::utility_ops::hkgpmesh::aligns_the_projection_with_a_direction(e, Ptr::new(t), Ptr::new(points), planes.wrapping_add(plane_offset), 1, 1));
                // Every vertex goes into the triangulator.
                let mut index = 0i32;
                if e.mem.i32(c + 4) > 0 {
                    loop {
                        let point = load_vec(
                            e,
                            e.mem.u32(c).wrapping_add((index as u32).wrapping_mul(16)),
                        );
                        let low = e.mem.i32(t + 0x65c);
                        let (x, y) = grid_position(e, t + 0x6a0, point, low);
                        typed_call!(FAMILY,0x00e2_4200, crate::havok::link_ops::hkgpmesh::locates_a_grid_point_in_the_triangulation(e, Ptr::new(t), Ptr::new(located), x, y)).cast::<()>();
                        typed_call!(FAMILY,0x00e2_7ea0, crate::havok::utility_ops::hkgpmesh::triangulator_insert_point(e, Ptr::new(t), Ptr::new(result), x as u32, y as u32, 1, Ptr::new(located), 0)).cast::<()>();
                        if e.mem.u32(result) == 0 {
                            let inserted = e.mem.u32(result + 4);
                            let corner = e.mem.u32(result + 8);
                            let vertex = e.mem.u32(
                                inserted
                                    .wrapping_add(TRIANGLE_VERTEX_0)
                                    .wrapping_add(corner.wrapping_mul(4)),
                            );
                            let word = e.mem.u32(vertex + 0x10);
                            e.mem.set_u32(
                                vertex + 0x10,
                                (word & 1) | (index as u32).wrapping_mul(2),
                            );
                        }
                        index += 1;
                        if index >= e.mem.i32(c + 4) {
                            break;
                        }
                    }
                }
                // Every border edge goes in between its two end points.
                let mut k = 0i32;
                if e.mem.i32(part_pairs + 4) > 0 {
                    loop {
                        let pair = e
                            .mem
                            .u32(part_pairs)
                            .wrapping_add((k as u32).wrapping_mul(8));
                        let pair_triangle = e.mem.u32(pair);
                        let pair_corner = e.mem.u32(pair + 4);
                        let low = e.mem.i32(t + 0x65c);
                        let start = e.mem.u32(
                            pair_triangle
                                .wrapping_add(TRIANGLE_VERTEX_0)
                                .wrapping_add(pair_corner.wrapping_mul(4)),
                        );
                        let start_point = load_vec(e, start + VERTEX_POSITION);
                        let (x1, y1) = grid_position(e, t + 0x6a0, start_point, low);
                        let next = next_corner(pair_corner);
                        let end = e.mem.u32(
                            pair_triangle
                                .wrapping_add(TRIANGLE_VERTEX_0)
                                .wrapping_add(next.wrapping_mul(4)),
                        );
                        let end_point = load_vec(e, end + VERTEX_POSITION);
                        let (x2, y2) = grid_position(e, t + 0x6a0, end_point, low);
                        e.mem.set_u32(list, list + 0xc);
                        e.mem.set_u32(list + 4, 0);
                        e.mem.set_u32(list + 8, 0x8000_0004);
                        array_push_word(e, list, pair);
                        typed_call!(FAMILY,0x00e2_6010, crate::havok::utility_ops::hkgpmesh::triangulator_insert_edge(e, Ptr::new(t), Ptr::new(edge_out), x1, y1, x2, y2, 1, list)).cast::<()>();
                        let allocator = memory_allocator(e);
                        e.mem.set_u32(list + 4, 0);
                        array_free_storage(e, allocator, list, 4);
                        k += 1;
                        if k >= e.mem.i32(part_pairs + 4) {
                            break;
                        }
                    }
                }
                if typed_call!(FAMILY,0x00e2_4b70, crate::havok::link_ops::hkgpmesh::labels_the_regions_between_marked_edges(e, Ptr::new(t))) > 1 {
                    typed_call!(FAMILY,0x00e2_4fa0, crate::havok::link_ops::hkgpmesh::flips_edges_until_the_triangulation_is_stable(e, Ptr::new(t)));
                    typed_call!(FAMILY,0x00e1_2230, crate::havok::dispatch_ops::hkgpmesh::renames_a_part(e, this, part as u32, count as u32));
                    let mut local = e.mem.u32(t + 0x34);
                    while local != 0 {
                        // Bit 4 of the triangle's flags: the triangle is kept.
                        if e.mem.u8(local + 0x20) & 0x10 != 0 {
                            let pairs = e.mem.u32(part_pairs);
                            let first_vertex = e.mem.u32(local + 8);
                            let second_vertex = e.mem.u32(local + 0xc);
                            let third_vertex = e.mem.u32(local + 0x10);
                            let vertex_0 = mesh_vertex_of_pair(e, pairs, first_vertex);
                            let vertex_1 = mesh_vertex_of_pair(e, pairs, second_vertex);
                            let vertex_2 = mesh_vertex_of_pair(e, pairs, third_vertex);
                            let pool = mesh + MESH_TRIANGLE_POOL;
                            let element = pool_take_element(e, pool, 0xa08, |e| {
                                typed_call!(FAMILY,0x00e2_3530, crate::havok::callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(e, Ptr::new(pool)))
                            });
                            // The exe copies 15 uninitialised stack words over +8..+0x40 here; the
                            // words it does not set below (+0x3c and +0x40) keep them.
                            pool_link_front(e, pool, element);
                            e.mem.set_u32(element + TRIANGLE_INDEX, 0xffff_ffff);
                            for link in 0..3u32 {
                                e.mem.set_u32(element + TRIANGLE_LINK_0 + 4 * link, 0);
                            }
                            let planes = e.mem.u32(mesh + 0xcc);
                            copy_vec(
                                e,
                                element + TRIANGLE_PLANE,
                                planes.wrapping_add((part as u32).wrapping_mul(16)),
                            );
                            e.mem.set_u32(element + TRIANGLE_PART, part as u32);
                            let labels = e.mem.u32(b);
                            let label = e
                                .mem
                                .u32(labels.wrapping_add((part as u32).wrapping_mul(4)));
                            e.mem.set_u32(element + 0x38, label);
                            e.mem.set_u32(element + TRIANGLE_VERTEX_0, vertex_0);
                            e.mem.set_u32(element + TRIANGLE_VERTEX_1, vertex_1);
                            e.mem.set_u32(element + TRIANGLE_VERTEX_2, vertex_2);
                        }
                        local = e.mem.u32(local);
                    }
                    // The exe asks the router again here and ignores the answer.
                    memory_allocator(e);
                }
                // The triangulator is destroyed (what `00e27df0` does, without freeing the
                // object).
                typed_call!(FAMILY,0x00e2_7df0, crate::havok::scene_ops::hkgpmesh::hkgp_triangulator_scalar_deleting_destructor(e, Ptr::new(t), 0)).cast::<()>();
                // The part's vectors are freed.
                let allocator = memory_allocator(e);
                e.mem.set_u32(c + 4, 0);
                array_free_storage(e, allocator, c, 16);
                part += 1;
                e.mem.set_u32(c, 0);
                e.mem.set_u32(c + 8, 0x8000_0000);
                if part >= e.mem.i32(a + 4) {
                    break;
                }
            }
        }
        typed_call!(FAMILY,0x00e1_4fe0, crate::havok::link_ops::hkgpmesh::removes_the_triangles_of_a_part(e, this, count as u32));
        typed_call!(FAMILY,0x00e1_4a90, crate::havok::scene_ops::hkgpmesh::mesh_remove_orphan_vertices(e, this));
        typed_call!(FAMILY,0x00e1_5e50, crate::havok::scene_ops::hkgpmesh::mesh_rebuild_triangles_tree(e, this));
        e.mem.set_u8(mesh + 0x101, 0);
        // The labels are freed.
        let allocator = memory_allocator(e);
        e.mem.set_u32(b + 4, 0);
        array_free_storage(e, allocator, b, 4);
        e.mem.set_u32(b, 0);
        e.mem.set_u32(b + 8, 0x8000_0000);
        // Every part's array of pairs is emptied, then the array of arrays is freed.
        let allocator = memory_allocator(e);
        let mut element = e.mem.u32(a);
        for _ in 0..e.mem.i32(a + 4).max(0) {
            let allocator = memory_allocator(e);
            e.mem.set_u32(element + 4, 0);
            array_free_storage(e, allocator, element, 8);
            e.mem.set_u32(element, 0);
            e.mem.set_u32(element + 8, 0x8000_0000);
            element = element.wrapping_add(12);
        }
        e.mem.set_u32(a + 4, 0);
        array_free_storage(e, allocator, a, 12);
    });
}

// Typed from 00e22f90
pub fn pool_allocator_release(e: &mut Engine, this: Ptr, element: u32) {
    pool_release(e, this.addr(), element, 0xa08, 0x50, 0x00e2_3012);
}

// Typed from 00e238e0
pub fn hkgp_abstract_mesh_reset(e: &mut Engine, this: Ptr) {
    typed_call!(
        FAMILY,
        0x00e2_34e0,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0xa08_pool(
            e,
            Ptr::<()>::new(this.addr() + MESH_VERTEX_POOL)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_34e0,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0xa08_pool(
            e,
            Ptr::<()>::new(this.addr() + MESH_TRIANGLE_POOL)
        )
    );
}

// Typed from 00e24a80
pub fn hkgp_abstract_mesh_reset_ov2(e: &mut Engine, this: Ptr) {
    typed_call!(
        FAMILY,
        0x00e2_39c0,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0x288_pool(
            e,
            Ptr::<()>::new(this.addr() + MESH_VERTEX_POOL)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_3a10,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0x488_pool(
            e,
            Ptr::<()>::new(this.addr() + MESH_TRIANGLE_POOL)
        )
    );
}

// Typed from 00e26010
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn triangulator_insert_edge(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    flip: u8,
    list: u32,
) -> Ptr {
    let t = this.addr();
    let o = out.addr();
    let finish_with = |e: &mut Engine, code: u32, triangle: u32, corner: u32| {
        e.mem.set_u32(o, code);
        e.mem.set_u32(o + 4, triangle);
        e.mem.set_u32(o + 8, corner);
    };
    let fail_with = |e: &mut Engine, code: u32| {
        let (low, high) = locate_zero_pair(e);
        e.mem.set_u32(o, code);
        e.mem.set_u32(o + 4, low);
        e.mem.set_u32(o + 8, high);
    };
    if x1 == x2 && y1 == y2 {
        fail_with(e, 9);
        return out;
    }
    e.with_stack(0x30, |e, frame| {
        let s = frame.addr();
        let located = s;
        let pair = s + 0x10;
        let found = s + 0x20;
        let vertex = |e: &Engine, triangle: u32, index: u32| {
            e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * index)
        };
        let x_of = |e: &Engine, v: u32| e.mem.i32(v + 8);
        let y_of = |e: &Engine, v: u32| e.mem.i32(v + 0xc);
        typed_call!(
            FAMILY,
            0x00e2_4200,
            crate::havok::link_ops::hkgpmesh::locates_a_grid_point_in_the_triangulation(
                e,
                this,
                Ptr::new(located),
                x1,
                y1
            )
        );
        if e.mem.u32(located) != 2 {
            fail_with(e, 6);
            return;
        }
        let mut triangle = e.mem.u32(located + 4);
        let mut corner = e.mem.u32(located + 8);
        let a = vertex(e, triangle, corner);
        // Turn around `a` until the second point is not to the right of the edge `corner`.
        let mut turn = orientation(e, a, vertex(e, triangle, next_corner(corner)), x2, y2);
        while turn < 0 {
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
            triangle = link & 0xffff_fffc;
            corner = next_corner(link & 3);
            let base = vertex(e, triangle, corner);
            turn = orientation(e, base, vertex(e, triangle, next_corner(corner)), x2, y2);
        }
        if triangle == 0 {
            fail_with(e, 8);
            return;
        }
        // And back the other way until it is strictly to the left of the edge before the corner.
        loop {
            let before = previous_corner(corner);
            let before_vertex = vertex(e, triangle, before);
            let corner_vertex = vertex(e, triangle, next_corner(before));
            if orientation(e, before_vertex, corner_vertex, x2, y2) > 0 {
                break;
            }
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * before);
            corner = link & 3;
            triangle = link & 0xffff_fffc;
            if triangle == 0 {
                fail_with(e, 8);
                return;
            }
        }
        let wedge_triangle = triangle;
        let wedge_corner = corner;
        let wedge_next = next_corner(wedge_corner);
        let next_vertex = vertex(e, wedge_triangle, wedge_next);
        if x_of(e, next_vertex) == x2 && y_of(e, next_vertex) == y2 {
            // The edge exists already.
            let from = vertex(e, wedge_triangle, wedge_corner);
            let (owner, owner_edge) =
                edge_mark_owner(e, wedge_triangle, wedge_corner, from, next_vertex);
            if edge_is_marked(e, owner, owner_edge) {
                finish_with(e, 1, wedge_triangle, wedge_corner);
                return;
            }
            let (result_triangle, result_corner) = finish_inserted_edge(
                e,
                this,
                pair,
                found,
                wedge_triangle,
                wedge_corner,
                flip,
                list,
            );
            record_hint(e, t, result_triangle);
            finish_with(e, 0, result_triangle, result_corner);
            return;
        }
        // Points on the frame edges that would need an edge along the frame.
        if x2 == x1 {
            if x2 == 0 {
                if y2 < y1 {
                    fail_with(e, 8);
                    return;
                }
            } else if x2 == 0x7fff && y1 < y2 {
                fail_with(e, 8);
                return;
            }
        }
        if y2 == y1 {
            if y2 == 0 {
                if x1 < x2 {
                    fail_with(e, 8);
                    return;
                }
            } else if y2 == 0x7fff && x2 < x1 {
                fail_with(e, 8);
                return;
            }
        }
        // The walk from `a` towards the second point: `walk_triangle` and `walk_index` name the
        // far edge the point is beyond.
        let mut walk_triangle = wedge_triangle;
        let mut walk_index = wedge_next;
        let apex_vertex = vertex(e, wedge_triangle, next_corner(wedge_next));
        let mut beyond = orientation(e, next_vertex, apex_vertex, x2, y2);
        while beyond < 0 {
            let from = vertex(e, walk_triangle, walk_index);
            let to = vertex(e, walk_triangle, next_corner(walk_index));
            let (owner, owner_edge) = edge_mark_owner(e, walk_triangle, walk_index, from, to);
            if edge_is_marked(e, owner, owner_edge) {
                let v = vertex(e, walk_triangle, walk_index);
                let (vx, vy) = (x_of(e, v), y_of(e, v));
                if cross_i32(
                    x1.wrapping_sub(vx),
                    y1.wrapping_sub(vy),
                    x2.wrapping_sub(vx),
                    y2.wrapping_sub(vy),
                ) == 0
                {
                    finish_with(e, 4, walk_triangle, walk_index);
                    return;
                }
                let following = next_corner(walk_index);
                let w = vertex(e, walk_triangle, following);
                let (wx, wy) = (x_of(e, w), y_of(e, w));
                if cross_i32(
                    x1.wrapping_sub(wx),
                    y1.wrapping_sub(wy),
                    x2.wrapping_sub(wx),
                    y2.wrapping_sub(wy),
                ) == 0
                {
                    finish_with(e, 4, walk_triangle, following);
                    return;
                }
                finish_with(e, 3, walk_triangle, walk_index);
                return;
            }
            let link = e.mem.u32(walk_triangle + TRIANGLE_LINK_0 + 4 * walk_index);
            let neighbour_edge = link & 3;
            let neighbour = link & 0xffff_fffc;
            let apex_slot = previous_corner(neighbour_edge);
            let apex = vertex(e, neighbour, apex_slot);
            let side = orientation(e, a, apex, x2, y2);
            let new_index = if side < 0 {
                next_corner(neighbour_edge)
            } else {
                if side <= 0 {
                    let v = vertex(e, neighbour, apex_slot);
                    if x_of(e, v) != x2 || y_of(e, v) != y2 {
                        finish_with(e, 4, neighbour, previous_corner(neighbour_edge));
                        return;
                    }
                }
                apex_slot
            };
            walk_triangle = neighbour;
            walk_index = new_index;
            let base = vertex(e, walk_triangle, walk_index);
            beyond = orientation(
                e,
                base,
                vertex(e, walk_triangle, next_corner(walk_index)),
                x2,
                y2,
            );
        }
        // The triangle the walk ended in.
        let target = vertex(e, walk_triangle, walk_index);
        if a == target {
            fail_with(e, 9);
            return;
        }
        let target_next = vertex(e, walk_triangle, next_corner(walk_index));
        if orientation(e, target, target_next, x2, y2) != 0 {
            fail_with(e, 7);
            return;
        }
        if x_of(e, target) != x2 || y_of(e, target) != y2 {
            finish_with(e, 4, walk_triangle, walk_index);
            return;
        }
        let (ax, ay) = (x_of(e, a), y_of(e, a));
        if (ax == x2 && (ax == 0 || ax == 0x7fff)) || (ay == y2 && (ay == 0 || ay == 0x7fff)) {
            finish_with(e, 8, walk_triangle, walk_index);
            return;
        }
        let wedge_orientation = orientation(e, a, next_vertex, x2, y2);
        if wedge_orientation == 0 {
            finish_with(e, 4, wedge_triangle, wedge_next);
            return;
        }
        if wedge_orientation < 0 {
            finish_with(e, 4, walk_triangle, walk_index);
            return;
        }
        // Flip the crossed edges until the edge from `a` to the target exists.
        let (target_x, target_y) = (x_of(e, target), y_of(e, target));
        let toward = |e: &Engine, w: u32| {
            cross_i32(
                target_x.wrapping_sub(ax),
                target_y.wrapping_sub(ay),
                x_of(e, w).wrapping_sub(ax),
                y_of(e, w).wrapping_sub(ay),
            )
        };
        let mut current_triangle = wedge_triangle;
        let mut current_corner = wedge_corner;
        let mut backward = 0i32;
        if vertex(e, current_triangle, wedge_next) != target {
            loop {
                let c = current_corner;
                let nc = next_corner(c);
                let before_vertex = vertex(e, current_triangle, next_corner(nc));
                let (mut rotated_triangle, mut rotated_index) = (current_triangle, nc);
                if toward(e, before_vertex) > 0 {
                    loop {
                        let link = e
                            .mem
                            .u32(rotated_triangle + TRIANGLE_LINK_0 + 4 * rotated_index);
                        rotated_triangle = link & 0xffff_fffc;
                        rotated_index = next_corner(link & 3);
                        let w = vertex(e, rotated_triangle, next_corner(rotated_index));
                        if toward(e, w) <= 0 {
                            break;
                        }
                    }
                }
                let corner_vertex = vertex(e, current_triangle, c);
                let rotated_next = vertex(e, rotated_triangle, next_corner(rotated_index));
                let rotated_vertex = vertex(e, rotated_triangle, rotated_index);
                let (cx, cy) = (x_of(e, corner_vertex), y_of(e, corner_vertex));
                let check = cross_i32(
                    x_of(e, rotated_vertex).wrapping_sub(cx),
                    y_of(e, rotated_vertex).wrapping_sub(cy),
                    x_of(e, rotated_next).wrapping_sub(cx),
                    y_of(e, rotated_next).wrapping_sub(cy),
                );
                let (mut position_triangle, mut position_index) = (rotated_triangle, rotated_index);
                if check <= 0 {
                    backward += 1;
                } else {
                    // Walk along the edges crossed by the line, flipping those that can be.
                    let mut counter = 0i32;
                    let mut index = nc;
                    let mut walking = current_triangle;
                    while vertex(e, walking, next_corner(index)) != rotated_next {
                        let link = e.mem.u32(walking + TRIANGLE_LINK_0 + 4 * index);
                        let mut blocked = link & 0xffff_fffc == 0;
                        if !blocked {
                            let from = vertex(e, walking, index);
                            let to = vertex(e, walking, next_corner(index));
                            let (owner, owner_edge) = edge_mark_owner(e, walking, index, from, to);
                            blocked = edge_is_marked(e, owner, owner_edge);
                        }
                        if !blocked {
                            let neighbour_edge = link & 3;
                            let neighbour = link & 0xffff_fffc;
                            let current = vertex(e, walking, index);
                            let before = vertex(e, walking, previous_corner(index));
                            let apex = vertex(e, neighbour, previous_corner(neighbour_edge));
                            let across = vertex(e, neighbour, neighbour_edge);
                            let (bx, by) = (x_of(e, before), y_of(e, before));
                            let first = cross_i32(
                                x_of(e, current).wrapping_sub(bx),
                                y_of(e, current).wrapping_sub(by),
                                x_of(e, apex).wrapping_sub(bx),
                                y_of(e, apex).wrapping_sub(by),
                            );
                            blocked = first <= 0;
                            if !blocked {
                                let (qx, qy) = (x_of(e, apex), y_of(e, apex));
                                let second = cross_i32(
                                    x_of(e, across).wrapping_sub(qx),
                                    y_of(e, across).wrapping_sub(qy),
                                    x_of(e, before).wrapping_sub(qx),
                                    y_of(e, before).wrapping_sub(qy),
                                );
                                blocked = second <= 0;
                            }
                        }
                        if blocked {
                            counter += 1;
                            walking = link & 0xffff_fffc;
                            index = next_corner(link & 3);
                        } else {
                            apply_edge_flip(e, walking, index);
                            // e26fe0: the link of the corner before the flipped edge, which the
                            // flip has just set to the neighbour (e26ed9).
                            let after = e
                                .mem
                                .u32(walking + TRIANGLE_LINK_0 + 4 * previous_corner(index));
                            let after_edge = after & 3;
                            let after_triangle = after & 0xffff_fffc;
                            if counter == 0 {
                                walking = after_triangle;
                                index = previous_corner(after_edge);
                            } else {
                                let following = e.mem.u32(
                                    after_triangle + TRIANGLE_LINK_0 + 4 * next_corner(after_edge),
                                );
                                walking = following & 0xffff_fffc;
                                index = following & 3;
                                counter -= 1;
                            }
                        }
                    }
                    let following = e
                        .mem
                        .u32(walking + TRIANGLE_LINK_0 + 4 * next_corner(index));
                    position_index = following & 3;
                    position_triangle = following & 0xffff_fffc;
                    if backward != 0 {
                        let w = vertex(e, position_triangle, previous_corner(position_index));
                        if toward(e, w) > 0 {
                            loop {
                                let link = e.mem.u32(
                                    position_triangle
                                        + TRIANGLE_LINK_0
                                        + 4 * previous_corner(position_index),
                                );
                                position_index = link & 3;
                                position_triangle = link & 0xffff_fffc;
                                let w =
                                    vertex(e, position_triangle, previous_corner(position_index));
                                if toward(e, w) <= 0 {
                                    break;
                                }
                            }
                        }
                        position_index = previous_corner(position_index);
                        backward -= 1;
                    }
                }
                current_triangle = position_triangle;
                current_corner = position_index;
                if vertex(e, current_triangle, next_corner(current_corner)) == target {
                    break;
                }
            }
        }
        let (result_triangle, result_corner) = finish_inserted_edge(
            e,
            this,
            pair,
            found,
            current_triangle,
            current_corner,
            flip,
            list,
        );
        record_hint(e, t, result_triangle);
        finish_with(e, 0, result_triangle, result_corner);
    });
    out
}

// Typed from 00e27450
pub fn takes_an_edge_out_of_the_table(e: &mut Engine, this: Ptr, edge: Ptr) {
    let t = this.addr();
    let table = e.mem.u32(t + 0x24c);
    if table == 0 {
        return;
    }
    let triangle = e.mem.u32(edge.addr());
    let index = e.mem.u32(edge.addr() + 4);
    let vertex_a = e.mem.u32(triangle + 8 + 4 * index);
    let next = (9i32 >> ((2 * index) & 31)) as u32 & 3;
    let vertex_b = e.mem.u32(triangle + 8 + 4 * next);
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
    if let Some(position) = find_edge_entry(e, bucket, vertex_a, vertex_b) {
        let entries = e.mem.u32(bucket);
        let entry = entries.wrapping_add(12 * position as u32);
        if entry != 0 {
            let value = e.mem.u32(entry + 8);
            typed_call!(FAMILY,0x00e2_4e40, crate::havok::dispatch_ops::hkgpmesh::empties_the_element_array_and_releases_the_element_ov2(e, Ptr::<()>::new(t + 0x250), value));
            let table = e.mem.u32(t + 0x24c);
            let hash = e
                .mem
                .u32(vertex_b + 8)
                .wrapping_shl(15)
                .wrapping_add(e.mem.u32(vertex_b + 0xc))
                .wrapping_mul(0x0019_58e9)
                ^ e.mem
                    .u32(vertex_a + 8)
                    .wrapping_shl(15)
                    .wrapping_add(e.mem.u32(vertex_a + 0xc))
                    .wrapping_mul(0x0034_42a5);
            let bucket_index = hash % e.mem.u32(table + 4);
            let count = e.mem.u32(table + 0xc).wrapping_sub(1);
            e.mem.set_u32(table + 0xc, count);
            let bucket = e.mem.u32(table).wrapping_add(bucket_index.wrapping_mul(12));
            let size = e.mem.i32(bucket + 4);
            if size > 0 {
                let entries = e.mem.u32(bucket);
                if find_edge_entry(e, bucket, vertex_a, vertex_b).is_some() {
                    let removed = find_edge_entry(e, bucket, vertex_a, vertex_b).unwrap_or(-1);
                    let last = size - 1;
                    e.mem.set_i32(bucket + 4, last);
                    if last != removed {
                        let source = entries.wrapping_add(12u32.wrapping_mul(last as u32));
                        let destination = entries.wrapping_add(12u32.wrapping_mul(removed as u32));
                        for word in 0..3u32 {
                            let value = e.mem.u32(source + 4 * word);
                            e.mem.set_u32(destination + 4 * word, value);
                        }
                    }
                }
            }
        }
    }
    let table = e.mem.u32(t + 0x24c);
    if e.mem.u32(table + 0xc) == 0 {
        typed_call!(
            FAMILY,
            0x00e2_7400,
            crate::havok::service_ops::hkgpmesh::destroys_the_object_at_plus_0x24c(e, this)
        );
    }
}

// Typed from 00e275d0
pub fn triangulator_reset(e: &mut Engine, this: Ptr, with_frame: u8) {
    let t = this.addr();
    e.vcall(t + 8, 0x0c, &args![]);
    for word in 0..0x100u32 {
        e.mem.set_u32(t + 0x25c + 4 * word, 0);
    }
    if e.mem.u32(t + 0x24c) != 0 {
        let allocator = memory_allocator(e);
        let table = e.mem.u32(t + 0x24c);
        typed_call!(
            FAMILY,
            0x00e2_5f00,
            crate::havok::dispatch_ops::hkgpmesh::empties_the_nested_arrays(e, Ptr::new(table), 0)
        )
        .cast::<()>();
        let table = e.mem.u32(t + 0x24c);
        e.vcall(allocator, 8, &args![table, 0x10u32]);
        e.mem.set_u32(t + 0x24c, 0);
    }
    if e.mem.i32(t + 0x254) > 0 {
        let mut index = 0u32;
        loop {
            let block = e.mem.u32(e.mem.u32(t + 0x250) + 4 * index);
            let allocator = memory_allocator(e);
            e.vcall(allocator, 8, &args![block, 0x388u32]);
            index += 1;
            if index as i32 >= e.mem.i32(t + 0x254) {
                break;
            }
        }
    }
    e.mem.set_u32(t + 0x254, 0);
    if with_frame == 0 {
        return;
    }
    e.with_stack(0x24, |e, source| {
        let vertex_pool = t + 0x10;
        let triangle_pool = t + 0x28;
        let mut corners = [0u32; 4];
        for (slot, (x, y)) in [(0u32, 0u32), (0, 0x7fff), (0x7fff, 0), (0x7fff, 0x7fff)]
            .into_iter()
            .enumerate()
        {
            typed_call!(
                FAMILY,
                0x00e2_47c0,
                crate::havok::agent_ops::hkgpmesh::adds_a_copy_of_a_0x14_byte_element_to_the_pool(
                    e,
                    Ptr::new(vertex_pool),
                    source
                )
            );
            // The element the call returns in EAX is the new head of the pool's list.
            let vertex = e.mem.u32(vertex_pool + POOL_HEAD);
            e.mem.set_u32(vertex + 8, x);
            e.mem.set_u32(vertex + 0xc, y);
            e.mem.set_u32(vertex + 0x10, 0xffff_fffe);
            corners[slot] = vertex;
        }
        let [vertex_a, vertex_b, vertex_c, vertex_d] = corners;
        let first = typed_call!(
            FAMILY,
            0x00e2_4850,
            crate::havok::agent_ops::hkgpmesh::adds_a_copy_of_a_0x24_byte_element_to_the_pool(
                e,
                Ptr::new(triangle_pool),
                source
            )
        );
        e.mem.set_u16(first + 0x20, 0);
        e.mem.set_u32(first + TRIANGLE_VERTEX_1, vertex_c);
        e.mem.set_u32(first + TRIANGLE_VERTEX_0, vertex_a);
        e.mem.set_u32(first + TRIANGLE_VERTEX_2, vertex_d);
        e.mem.set_u16(first + 0x22, 0);
        let cell = triangle_hint_cell(e, first);
        e.mem.set_u32(t + 0x25c + 4 * cell, first);
        let flags = e.mem.u16(first + 0x20);
        e.mem.set_u16(first + 0x20, flags | 8);
        let second = typed_call!(
            FAMILY,
            0x00e2_4850,
            crate::havok::agent_ops::hkgpmesh::adds_a_copy_of_a_0x24_byte_element_to_the_pool(
                e,
                Ptr::new(triangle_pool),
                source
            )
        );
        e.mem.set_u32(second + TRIANGLE_VERTEX_2, vertex_b);
        e.mem.set_u16(second + 0x22, 0);
        e.mem.set_u32(second + TRIANGLE_VERTEX_0, vertex_a);
        e.mem.set_u32(second + TRIANGLE_VERTEX_1, vertex_d);
        e.mem.set_u16(second + 0x20, 0);
        let cell = triangle_hint_cell(e, second);
        e.mem.set_u32(t + 0x25c + 4 * cell, second);
        let flags = e.mem.u16(second + 0x20);
        e.mem.set_u16(second + 0x20, flags | 8);
        e.mem.set_u32(first + TRIANGLE_LINK_0 + 4, 0);
        e.mem.set_u32(first + TRIANGLE_LINK_0, 0);
        e.mem.set_u32(second + TRIANGLE_LINK_0 + 8, 0);
        e.mem.set_u32(second + TRIANGLE_LINK_0 + 4, 0);
        e.mem.set_u32(first + TRIANGLE_LINK_0 + 8, second);
        e.mem
            .set_u32(second + TRIANGLE_LINK_0, first.wrapping_add(2));
    });
}

// Typed from 00e27850
pub fn fits_the_points_into_the_grid(
    e: &mut Engine,
    this: Ptr,
    points: Ptr,
    matrix: Ptr,
    flag: u8,
    square: u8,
) {
    let t = this.addr();
    let (points, matrix) = (points.addr(), matrix.addr());
    let largest = e.mem.f32(LARGEST_FLOAT);
    let smallest = e.mem.f32(SMALLEST_FLOAT);
    let zero = e.mem.f32(0x0101_1d78);
    let mut minimum = [largest, largest, largest, zero];
    let mut maximum = [smallest, smallest, smallest, zero];
    let count = e.mem.i32(points + 4);
    if count > 0 {
        let stride = e.mem.u32(points + 8);
        let mut point = e.mem.u32(points);
        let rows = [
            load_vec(e, matrix),
            load_vec(e, matrix + 0x10),
            load_vec(e, matrix + 0x20),
            load_vec(e, matrix + 0x30),
        ];
        for _ in 0..count {
            let x = e.mem.f32(point);
            let y = e.mem.f32(point + 4);
            let z = e.mem.f32(point + 8);
            point = point.wrapping_add(stride);
            let transformed = add_ps(
                add_ps(
                    add_ps(mul_ps([x; 4], rows[0]), mul_ps([y; 4], rows[1])),
                    mul_ps([z; 4], rows[2]),
                ),
                rows[3],
            );
            maximum = max_ps(maximum, transformed);
            minimum = min_ps(minimum, transformed);
        }
    }
    let widen = e.mem.f64(MINIMUM_SIDE);
    let difference = rounded(x87_load32(maximum[0].to_bits()) - x87_load32(minimum[0].to_bits()));
    if fcom_ah(widen, difference) & 0x41 == 0 {
        minimum[0] = f32::from_bits(store_float(rounded(
            x87_load32(minimum[0].to_bits()) - widen,
        )));
        maximum[0] = f32::from_bits(store_float(rounded(
            x87_load32(maximum[0].to_bits()) + widen,
        )));
    }
    let difference = rounded(x87_load32(maximum[1].to_bits()) - x87_load32(minimum[1].to_bits()));
    if !parity_even(fcom_ah(difference, widen) & 0x05) {
        minimum[1] = f32::from_bits(store_float(rounded(
            x87_load32(minimum[1].to_bits()) - widen,
        )));
        maximum[1] = f32::from_bits(store_float(rounded(
            widen + x87_load32(maximum[1].to_bits()),
        )));
    }
    let mut range = sub_ps(maximum, minimum);
    if square != 0 {
        let condition = fcom_ah(
            x87_load32(range[1].to_bits()),
            x87_load32(range[0].to_bits()),
        );
        let wide = if parity_even(condition & 0x05) { 1 } else { 0 };
        let narrow = 1 - wide;
        let half = store_float(rounded(
            rounded(x87_load32(range[wide].to_bits()) - x87_m32(range[narrow].to_bits()))
                * e.mem.f64(0x0101_1588),
        ));
        minimum[narrow] = f32::from_bits(store_float(rounded(
            x87_load32(minimum[narrow].to_bits()) - x87_load32(half),
        )));
        // The exe also widens the maximum of that side by `half` and stores it; nothing reads
        // the maximum afterwards.
        range[narrow] = x87_quiet(range[wide]);
    }
    let flag = u32::from(flag != 0);
    e.mem.set_u32(t + 0x65c, flag);
    e.with_stack(0x40, |e, frame| {
        let out = frame.addr();
        for word in 0..16u32 {
            let value = e.mem.u32(0x0126_a3e0 + 4 * word);
            e.mem.set_u32(out + 4 * word, value);
        }
        let flag_value = f64::from(flag);
        let scale_bits = store_float(rounded(
            e.mem.f64(0x0102_9790) - rounded(flag_value + flag_value),
        ));
        let scale = x87_load32(scale_bits);
        e.mem.set_u32(
            out,
            store_float(rounded(scale / x87_m32(range[0].to_bits()))),
        );
        e.mem.set_u32(
            out + 0x14,
            store_float(rounded(scale / x87_m32(range[1].to_bits()))),
        );
        let first = x87_load32(e.mem.u32(out));
        e.mem.set_u32(
            out + 0x30,
            store_float(rounded(
                flag_value - rounded(first * x87_m32(minimum[0].to_bits())),
            )),
        );
        let second = x87_load32(e.mem.u32(out + 0x14));
        e.mem.set_u32(
            out + 0x34,
            store_float(rounded(
                flag_value - rounded(second * x87_m32(minimum[1].to_bits())),
            )),
        );
        typed_call!(
            FAMILY,
            0x00de_8da0,
            crate::havok::matrix_four::product_four(
                e,
                Ptr::new(t + 0x6a0),
                Ptr::new(out),
                Ptr::new(matrix)
            )
        );
    });
    typed_call!(
        FAMILY,
        0x00de_8c50,
        crate::havok::matrix_four::invert_source(
            e,
            Ptr::new(t + 0x660),
            Ptr::new(t + 0x6a0),
            0.0f32
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_75d0,
        crate::havok::utility_ops::hkgpmesh::triangulator_reset(e, this, 1)
    );
}

// Typed from 00e27b50
pub fn builds_the_transform_of_a_projection_and_resets(
    e: &mut Engine,
    this: Ptr,
    from: Ptr,
    to: Ptr,
    angle: f32,
    flag: u8,
) {
    let t = this.addr();
    let flag = u32::from(flag != 0);
    e.mem.set_u32(t + 0x65c, flag);
    let scale_bits = store_float(rounded(
        e.mem.f64(0x0102_9790) - rounded(f64::from(flag) + f64::from(flag)),
    ));
    let sine_bits = {
        let st0 = e.call(CRT_SINE, &args![x87_load32(angle.to_bits())]).st0;
        store_float(x87_load32(store_float(st0)))
    };
    let cosine_bits = {
        let st0 = e.call(CRT_COSINE, &args![x87_load32(angle.to_bits())]).st0;
        store_float(x87_load32(store_float(st0)))
    };
    let (from, to) = (from.addr(), to.addr());
    let delta_x = rounded(x87_load32(e.mem.u32(to)) - x87_m32(e.mem.u32(from)));
    let scale = x87_load32(scale_bits);
    let step_x_bits = store_float(rounded(delta_x / scale));
    let delta_y = rounded(x87_load32(e.mem.u32(to + 4)) - x87_m32(e.mem.u32(from + 4)));
    let step_y_bits = store_float(rounded(delta_y / x87_load32(scale_bits)));
    let matrix = t + 0x660;
    copy_vec(e, matrix, 0x0126_a3e0);
    copy_vec(e, matrix + 0x10, 0x0126_a3f0);
    copy_vec(e, matrix + 0x20, 0x0126_a400);
    copy_vec(e, matrix + 0x30, 0x0126_a410);
    let step_x = x87_load32(step_x_bits);
    let step_y = x87_load32(step_y_bits);
    let cosine = x87_load32(cosine_bits);
    let sine = x87_load32(sine_bits);
    e.mem.set_u32(matrix, store_float(rounded(step_x * cosine)));
    e.mem
        .set_u32(matrix + 0x10, store_float(rounded(step_y * sine)));
    let origin_x = e.mem.u32(from);
    e.mem.set_u32(t + 0x690, store_float(x87_load32(origin_x)));
    e.mem
        .set_u32(matrix + 4, store_float(rounded(step_x * -sine)));
    e.mem
        .set_u32(t + 0x674, store_float(rounded(step_y * cosine)));
    let origin_y = e.mem.u32(from + 4);
    e.mem.set_u32(t + 0x694, store_float(x87_load32(origin_y)));
    typed_call!(
        FAMILY,
        0x00de_8c50,
        crate::havok::matrix_four::invert_source(e, Ptr::new(t + 0x6a0), Ptr::new(matrix), 0.0f32)
    );
    typed_call!(
        FAMILY,
        0x00e2_75d0,
        crate::havok::utility_ops::hkgpmesh::triangulator_reset(e, this, 1)
    );
}

// Typed from 00e27c90
pub fn aligns_the_projection_with_a_direction(
    e: &mut Engine,
    this: Ptr,
    points: Ptr,
    direction: u32,
    flag: u32,
    square: u32,
) {
    e.with_stack(0xe0, |e, frame| {
        let s = frame.addr();
        let zero = e.mem.u32(0x0101_1d78);
        let one = e.mem.u32(0x0101_2068);
        let axis = s + 0x10;
        e.mem.set_u32(axis, zero);
        e.mem.set_u32(axis + 4, zero);
        e.mem.set_u32(axis + 8, one);
        e.mem.set_u32(axis + 12, 0);
        typed_call!(FAMILY,0x00cd_9d10, crate::havok::link_ops::support_90_quaternion_identity_and_half_turn::quaternion_identity_and_half_turn(e, Ptr::new(s + 0x50), Ptr::new(direction), Ptr::new(axis)));
        copy_vec(e, s + 0x20, 0x0126_8370);
        copy_vec(e, s + 0x40, 0x0126_8380);
        copy_vec(e, s + 0x30, 0x0126_8390);
        copy_vec(e, s + 0x10, 0x0126_83a0);
        copy_vec(e, s + 0x60, s + 0x20);
        copy_vec(e, s + 0x70, s + 0x40);
        copy_vec(e, s + 0x80, s + 0x30);
        copy_vec(e, s + 0x90, s + 0x10);
        typed_call!(FAMILY,0x00cb_2d90, crate::havok::maths::rotation_from_quaternion(e, Ptr::new(s + 0x60), Ptr::new(s + 0x50)));
        typed_call!(FAMILY,0x00de_90f0, crate::havok::matrix_four::copy_affine(e, Ptr::new(s + 0xa0), Ptr::new(s + 0x60)));
        typed_call!(FAMILY,0x00e2_7850, crate::havok::utility_ops::hkgpmesh::fits_the_points_into_the_grid(e, this, points, Ptr::<()>::new(s + 0xa0), flag.to_le_bytes()[0], square.to_le_bytes()[0]));
    });
}

// Typed from 00e27ea0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn triangulator_insert_point(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    x: u32,
    y: u32,
    flip: u8,
    located: Ptr,
    constrained: u8,
) -> Ptr {
    let t = this.addr();
    let o = out.addr();
    let kind = e.mem.u32(located.addr());
    let triangle = e.mem.u32(located.addr() + 4);
    let corner = e.mem.u32(located.addr() + 8);
    e.with_stack(0xc0, |e, frame| {
        let s = frame.addr();
        let pair = s + 0x4c;
        let source = Ptr::new(s + 0x5c);
        let records = s + 0x80;
        e.mem.set_u32(pair, triangle);
        e.mem.set_u32(pair + 4, corner);
        let next = next_corner(corner);
        let previous = previous_corner(corner);
        match kind {
            0 => {
                let vertex = new_triangulator_vertex(e, t, source, x, y);
                let first_marked = take_edge_mark(e, triangle, next);
                let second_marked = take_edge_mark(e, triangle, previous);
                let first_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next);
                let second_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
                let first =
                    new_triangulator_triangle(e, t, source, [first_vertex, second_vertex, vertex]);
                let corner_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                let second =
                    new_triangulator_triangle(e, t, source, [second_vertex, corner_vertex, vertex]);
                e.mem
                    .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous, vertex);
                copy_triangle_label(e, first, triangle);
                copy_triangle_label(e, second, triangle);
                let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * next);
                take_over_link(e, first, 0, link, 0);
                let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
                take_over_link(e, second, 0, link, 0);
                e.mem
                    .set_u32(first + TRIANGLE_LINK_0 + 4, second.wrapping_add(2));
                e.mem
                    .set_u32(second + TRIANGLE_LINK_0 + 8, first.wrapping_add(1));
                e.mem
                    .set_u32(first + TRIANGLE_LINK_0 + 8, next.wrapping_add(triangle));
                e.mem
                    .set_u32(triangle + TRIANGLE_LINK_0 + 4 * next, first.wrapping_add(2));
                e.mem.set_u32(
                    second + TRIANGLE_LINK_0 + 4,
                    previous.wrapping_add(triangle),
                );
                e.mem.set_u32(
                    triangle + TRIANGLE_LINK_0 + 4 * previous,
                    second.wrapping_add(1),
                );
                if first_marked {
                    mark_edge(e, first, 0);
                }
                if second_marked {
                    mark_edge(e, second, 0);
                }
                let mut result = (first, 2u32);
                if flip != 0 {
                    let found_vertex = e.mem.u32(first + TRIANGLE_VERTEX_2);
                    push_work(e, t, first, 0);
                    push_work(e, t, second, 0);
                    push_work(e, t, triangle, corner);
                    typed_call!(FAMILY,0x00e2_5570, crate::havok::link_ops::hkgpmesh::flips_the_edges_of_the_queue(e, this));
                    e.with_stack(8, |e, found| {
                        typed_call!(FAMILY,0x00e2_3df0, crate::havok::link_ops::hkgpmesh::finds_the_corner_of_a_vertex(e, this, found, first, 2, found_vertex))
                            ;
                        result = (e.mem.u32(found.addr()), e.mem.u32(found.addr() + 4));
                    });
                }
                e.mem.set_u32(o, 0);
                e.mem.set_u32(o + 4, result.0);
                e.mem.set_u32(o + 8, result.1);
            }
            1 => {
                if constrained == 0 {
                    let from = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                    let to = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next);
                    let (owner, owner_edge) = edge_mark_owner(e, triangle, corner, from, to);
                    if edge_is_marked(e, owner, owner_edge) {
                        typed_call!(FAMILY,0x00e2_2c80, crate::havok::dispatch_ops::hkgpmesh::fills_a_three_word_record(e, out, 2, Ptr::new(pair))).cast::<()>();
                        return;
                    }
                }
                let vertex = new_triangulator_vertex(e, t, source, x, y);
                let was_marked = take_edge_mark(e, triangle, corner);
                for record in 0..2u32 {
                    construct_edge_record(e, records + 0x20 * record);
                }
                if was_marked {
                    typed_call!(FAMILY,0x00e2_7ae0, crate::havok::service_ops::hkgpmesh::reads_the_table_values_of_an_edge_and_its_neighbour(e, this, triangle, corner, Ptr::new(records)));
                }
                let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
                let mut result_triangle = triangle;
                let mut result_corner = corner;
                if link & 0xffff_fffc == 0 {
                    // The edge has no neighbour: one new triangle.
                    let before_marked = take_edge_mark(e, triangle, previous);
                    let before_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
                    let corner_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                    let new = new_triangulator_triangle(
                        e,
                        t,
                        source,
                        [before_vertex, corner_vertex, vertex],
                    );
                    copy_triangle_label(e, new, triangle);
                    e.mem
                        .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner, vertex);
                    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
                    take_over_link(e, new, 0, link, 0);
                    let (pair_triangle, pair_edge) = locate_zero_pair(e);
                    e.mem.set_u32(
                        new + TRIANGLE_LINK_0 + 4,
                        pair_edge.wrapping_add(pair_triangle),
                    );
                    if pair_triangle != 0 {
                        e.mem.set_u32(
                            pair_triangle + TRIANGLE_LINK_0 + 4 * pair_edge,
                            new.wrapping_add(1),
                        );
                    }
                    e.mem
                        .set_u32(new + TRIANGLE_LINK_0 + 8, previous.wrapping_add(triangle));
                    e.mem.set_u32(
                        triangle + TRIANGLE_LINK_0 + 4 * previous,
                        new.wrapping_add(2),
                    );
                    if before_marked {
                        mark_edge(e, new, 0);
                    }
                    if constrained != 0 && was_marked {
                        mark_edge(e, new, 1);
                        let across = e.mem.u32(new + TRIANGLE_LINK_0 + 8);
                        let across_triangle = across & 0xffff_fffc;
                        let across_edge = next_corner(across & 3);
                        mark_edge(e, across_triangle, across_edge);
                        typed_call!(FAMILY,0x00e2_5fb0, crate::havok::dispatch_ops::hkgpmesh::runs_the_apply_step_for_each_flagged_record(e, this, new, 1, Ptr::new(records)));
                        let across = e.mem.u32(new + TRIANGLE_LINK_0 + 8);
                        typed_call!(FAMILY,0x00e2_5fb0, crate::havok::dispatch_ops::hkgpmesh::runs_the_apply_step_for_each_flagged_record(e, this, across & 0xffff_fffc, next_corner(across & 3), Ptr::new(records)));
                    }
                    if flip == 0 {
                        e.mem.set_u32(o, 0);
                        e.mem.set_u32(o + 4, triangle);
                        e.mem.set_u32(o + 8, corner);
                        finish_edge_records(e, records);
                        return;
                    }
                    push_work(e, t, triangle, next);
                    push_work(e, t, new, 0);
                } else {
                    // The edge has a neighbour: two new triangles.
                    let neighbour_edge = link & 3;
                    let neighbour = link & 0xffff_fffc;
                    let before_marked = take_edge_mark(e, triangle, previous);
                    let neighbour_before = previous_corner(neighbour_edge);
                    let neighbour_marked = take_edge_mark(e, neighbour, neighbour_before);
                    let before_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
                    let corner_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                    let first = new_triangulator_triangle(
                        e,
                        t,
                        source,
                        [before_vertex, corner_vertex, vertex],
                    );
                    let neighbour_vertex = e
                        .mem
                        .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * neighbour_edge);
                    let neighbour_before_vertex = e
                        .mem
                        .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * neighbour_before);
                    let second = new_triangulator_triangle(
                        e,
                        t,
                        source,
                        [neighbour_before_vertex, neighbour_vertex, vertex],
                    );
                    copy_triangle_label(e, first, triangle);
                    copy_triangle_label(e, second, neighbour);
                    e.mem
                        .set_u32(neighbour + TRIANGLE_VERTEX_0 + 4 * neighbour_edge, vertex);
                    e.mem
                        .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner, vertex);
                    let old = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
                    take_over_link(e, first, 0, old, 0);
                    let old = e
                        .mem
                        .u32(neighbour + TRIANGLE_LINK_0 + 4 * neighbour_before);
                    take_over_link(e, second, 0, old, 0);
                    e.mem.set_u32(
                        first + TRIANGLE_LINK_0 + 4,
                        neighbour.wrapping_add(neighbour_edge),
                    );
                    e.mem.set_u32(
                        neighbour + TRIANGLE_LINK_0 + 4 * neighbour_edge,
                        first.wrapping_add(1),
                    );
                    e.mem
                        .set_u32(second + TRIANGLE_LINK_0 + 4, triangle.wrapping_add(corner));
                    e.mem.set_u32(
                        triangle + TRIANGLE_LINK_0 + 4 * corner,
                        second.wrapping_add(1),
                    );
                    e.mem
                        .set_u32(first + TRIANGLE_LINK_0 + 8, previous.wrapping_add(triangle));
                    e.mem.set_u32(
                        triangle + TRIANGLE_LINK_0 + 4 * previous,
                        first.wrapping_add(2),
                    );
                    e.mem.set_u32(
                        second + TRIANGLE_LINK_0 + 8,
                        neighbour.wrapping_add(neighbour_before),
                    );
                    e.mem.set_u32(
                        neighbour + TRIANGLE_LINK_0 + 4 * neighbour_before,
                        second.wrapping_add(2),
                    );
                    if before_marked {
                        mark_edge(e, first, 0);
                    }
                    if neighbour_marked {
                        mark_edge(e, second, 0);
                    }
                    if constrained != 0 && was_marked {
                        mark_edge(e, first, 1);
                        mark_edge(e, second, 1);
                        typed_call!(FAMILY,0x00e2_5fb0, crate::havok::dispatch_ops::hkgpmesh::runs_the_apply_step_for_each_flagged_record(e, this, first, 1, Ptr::new(records)));
                        let across = e.mem.u32(second + TRIANGLE_LINK_0 + 4);
                        typed_call!(FAMILY,0x00e2_5fb0, crate::havok::dispatch_ops::hkgpmesh::runs_the_apply_step_for_each_flagged_record(e, this, across & 0xffff_fffc, across & 3, Ptr::new(records)));
                    }
                    if flip == 0 {
                        e.mem.set_u32(o, 0);
                        e.mem.set_u32(o + 4, triangle);
                        e.mem.set_u32(o + 8, corner);
                        finish_edge_records(e, records);
                        return;
                    }
                    push_work(e, t, triangle, next);
                    push_work(e, t, neighbour, next_corner(neighbour_edge));
                    push_work(e, t, first, 0);
                    push_work(e, t, second, 0);
                }
                let found_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                typed_call!(FAMILY,0x00e2_5570, crate::havok::link_ops::hkgpmesh::flips_the_edges_of_the_queue(e, this));
                e.with_stack(8, |e, found| {
                    typed_call!(FAMILY,0x00e2_3df0, crate::havok::link_ops::hkgpmesh::finds_the_corner_of_a_vertex(e, this, found, triangle, corner, found_vertex))
                    ;
                    result_triangle = e.mem.u32(found.addr());
                    result_corner = e.mem.u32(found.addr() + 4);
                });
                e.mem.set_u32(o, 0);
                e.mem.set_u32(o + 4, result_triangle);
                e.mem.set_u32(o + 8, result_corner);
                finish_edge_records(e, records);
            }
            2 => {
                let vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                if e.mem.u8(vertex + 0x10) & 1 != 0 {
                    typed_call!(FAMILY,0x00e2_2c80, crate::havok::dispatch_ops::hkgpmesh::fills_a_three_word_record(e, out, 1, Ptr::new(pair))).cast::<()>();
                } else {
                    let flags = e.mem.u32(vertex + 0x10);
                    e.mem.set_u32(vertex + 0x10, flags | 1);
                    typed_call!(FAMILY,0x00e2_2c80, crate::havok::dispatch_ops::hkgpmesh::fills_a_three_word_record(e, out, 0, Ptr::new(pair))).cast::<()>();
                }
            }
            _ => {
                let (low, high) = locate_zero_pair(e);
                e.mem.set_u32(o, 10);
                e.mem.set_u32(o + 4, low);
                e.mem.set_u32(o + 8, high);
            }
        }
    });
    out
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

enum ReportPiece {
    Text(u32),
    Int(u32),
}
