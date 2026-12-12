use super::load_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const TRIANGLE_VERTEX_0: u32 = 0x08;
const TRIANGLE_VERTEX_1: u32 = 0x0c;
const TRIANGLE_VERTEX_2: u32 = 0x10;
const VERTEX_POSITION: u32 = 0x10;
const TRIANGLE_PLANE: u32 = 0x20;
fn copy_vec(e: &mut Engine, destination: u32, source: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(source + 4 * lane);
        e.mem.set_u32(destination + 4 * lane, word);
    }
}
const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
const CRT_SQRT: u32 = 0x00ec_6040;
const ELEMENT_NEXT: u32 = 0;
const MESH_DIRTY_FLAG: u32 = 0x101;
const MESH_TRIANGLE_HEAD: u32 = 0x2c;
const MESH_VERTEX_HEAD: u32 = 0x14;
const NORMALIZED_TOLERANCE: u32 = 0x0101_41cc;
const ZERO_VECTOR: u32 = 0x0126_7e30;
fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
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
fn is_normalized_3(e: &mut Engine, vector: u32, flag: u32, tolerance: u32) -> bool {
    let at = e
        .call(IS_NORMALIZED_3, &args![vector, flag, tolerance])
        .u32();
    e.mem.u8(at) != 0
}

fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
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
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_of_three(p: Vec4) -> f32 {
    p[2] + (p[1] + p[0])
}
const IS_NORMALIZED_3: u32 = 0x00c7_f520;
type Vec4 = [f32; 4];
const ELEMENT_PREVIOUS: u32 = 4;
const MESH_VERTEX_POOL: u32 = 0x08;
const POOL_COUNT: u32 = 0x10;
const POOL_HEAD: u32 = 0x0c;
const TRIANGLE_LINK_0: u32 = 0x14;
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
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const MESH_TRIANGLE_POOL: u32 = 0x20;
fn join_across_and_clear(e: &mut Engine, a: u32, a_edge: u32, b: u32, b_edge: u32) {
    let b_link = e.mem.u32(b + TRIANGLE_LINK_0 + 4 * b_edge);
    if a != b_link & 0xffff_fffc {
        let a_link = e.mem.u32(a + TRIANGLE_LINK_0 + 4 * a_edge);
        let (mut first, mut first_edge) = (a_link & 0xffff_fffc, a_link & 3);
        let (mut second, mut second_edge) = (b_link & 0xffff_fffc, b_link & 3);
        if second != 0 {
            std::mem::swap(&mut first, &mut second);
            std::mem::swap(&mut first_edge, &mut second_edge);
        }
        if first != 0 {
            e.mem.set_u32(
                first + TRIANGLE_LINK_0 + 4 * first_edge,
                second_edge.wrapping_add(second),
            );
            if second != 0 {
                e.mem.set_u32(
                    second + TRIANGLE_LINK_0 + 4 * second_edge,
                    first_edge.wrapping_add(first),
                );
            }
        }
    }
    link_to_static_pair(e, b, b_edge);
    link_to_static_pair(e, a, a_edge);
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
fn static_zero_pair(e: &mut Engine) -> (u32, u32) {
    if e.mem.u8(0x0126_ebf0) & 1 == 0 {
        let guard = e.mem.u32(0x0126_ebf0);
        e.mem.set_u32(0x0126_ebf0, guard | 1);
        e.mem.set_u32(0x0126_ebe8, 0);
        e.mem.set_u32(0x0126_ebec, 0);
    }
    (e.mem.u32(0x0126_ebe8), e.mem.u32(0x0126_ebec))
}
const PROJECTION_SCALE: u32 = 0x0104_a494;
const THIRD: u32 = 0x0106_c2e0;
fn add_located_distance(e: &mut Engine, this: Ptr, point: Vec4, sum_bits: &mut u32) {
    e.with_stack(0x30, |e, frame| {
        store_vec(e, frame.addr(), point);
        let distance = typed_call!(
            FAMILY,
            0x00e1_3660,
            crate::havok::service_ops::hkgpmesh::returns_the_distance_and_copies_the_location(
                e,
                this,
                frame.addr(),
                Ptr::<()>::new(frame.addr() + 0x10),
                0
            )
        );
        let root = e.call(CRT_SQRT, &args![f64::from(distance)]).st0;
        let root_bits = store_float(root);
        *sum_bits = store_float(rounded(x87_load32(root_bits) + x87_m32(*sum_bits)));
    });
}
fn projected_point(direction: Vec4, position: Vec4, scale: f32) -> Vec4 {
    let along = sum_of_three(mul_ps(direction, position)) * scale;
    add_ps(mul_ps([along; 4], direction), position)
}
const HULL_PLANE_VECTOR: u32 = 0x00d7_5600;
const SQUARE_TO_DIRECTION: u32 = 0x00de_9650;
const ZERO_LANES: u32 = 0x010c_7160;
const HALVES: u32 = 0x010c_71d0;
const HULL_BUILD: u32 = 0x00d7_7200;
const HULL_CONSTRUCTOR: u32 = 0x00d7_6ca0;
fn array_next_box_slot(e: &mut Engine, array: u32) -> u32 {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0x20u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = (size << 5).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    slot
}
fn array_push_vec(e: &mut Engine, array: u32, source: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0x10u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    copy_vec(e, data + size * 16, source);
    e.mem.set_u32(array + 4, size + 1);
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
fn min_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] < src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
const TRIANGLE_PART: u32 = 0x34;
fn release_router_scratch_array(e: &mut Engine, array: u32, saved: u32) {
    if saved == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, saved);
    let allocator = memory_allocator(e);
    e.mem.set_u32(array + 4, 0);
    array_free_storage(e, allocator, array, 4);
}
fn join_edges(e: &mut Engine, first: (u32, u32), second: (u32, u32)) {
    if first.0 == 0 {
        return;
    }
    e.mem.set_u32(
        first.0 + TRIANGLE_LINK_0 + 4 * first.1,
        second.1.wrapping_add(second.0),
    );
    if second.0 != 0 {
        e.mem.set_u32(
            second.0 + TRIANGLE_LINK_0 + 4 * second.1,
            first.1.wrapping_add(first.0),
        );
    }
}
fn neighbour_pairs(
    e: &Engine,
    triangle: u32,
    next: u32,
    previous: u32,
) -> ((u32, u32), (u32, u32)) {
    let across_next = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * next);
    let across_previous = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
    let next_pair = (across_next & 0xffff_fffc, across_next & 3);
    let previous_pair = (across_previous & 0xffff_fffc, across_previous & 3);
    if previous_pair.0 != 0 {
        (previous_pair, next_pair)
    } else {
        (next_pair, previous_pair)
    }
}
fn located_signed_distance(e: &mut Engine, this: Ptr, point: u32, located: u32, flag: u32) -> u32 {
    let squared = typed_call!(
        FAMILY,
        0x00e1_3660,
        crate::havok::service_ops::hkgpmesh::returns_the_distance_and_copies_the_location(
            e,
            this,
            point,
            Ptr::new(located),
            flag
        )
    );
    let root = e.call(CRT_SQRT, &args![f64::from(squared)]).st0;
    let distance = x87_quiet_bits(store_float(root));
    if e.mem.u8(flag) != 0 {
        distance ^ 0x8000_0000
    } else {
        distance
    }
}
const CRT_FTOL: u32 = 0x00ec_62c0;
const DETERMINANT_LIMIT: u32 = 0x0104_da4c;
const ONES: u32 = 0x010e_c7f0;
const LINE_SHAPE_VTABLE: u32 = 0x010e_ad94;
const TRIANGLE_INDEX: u32 = 0x30;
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
fn loop_ends(e: &Engine, edge_loop: u32) -> (u32, u32) {
    let data = e.mem.u32(edge_loop);
    let first_edge = e.mem.u32(data + 4);
    let first_triangle = e.mem.u32(data);
    let start = e.mem.u32(first_triangle + 8 + 4 * first_edge);
    let size = e.mem.u32(edge_loop + 4);
    let last = data.wrapping_add(size.wrapping_mul(8)).wrapping_sub(8);
    let last_edge = e.mem.u32(last + 4);
    let last_triangle = e.mem.u32(last);
    let end_slot = (9i32 >> (last_edge.wrapping_mul(2) & 31)) as u32 & 3;
    let end = e.mem.u32(last_triangle + 8 + 4 * end_slot);
    (start, end)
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
fn remove_loop_entry(e: &mut Engine, list: u32, index: u32) {
    let size = e.mem.u32(list + 4).wrapping_sub(1);
    e.mem.set_u32(list + 4, size);
    if size != index {
        let data = e.mem.u32(list);
        let moved = e.mem.u32(data + 4 * size);
        e.mem.set_u32(data + 4 * index, moved);
    }
}
struct CollapseState {
    smallest_dot: u32,
    area_before: u32,
    area_after: u32,
}
fn add_to_end_vertices(e: &mut Engine, array: u32, amount: u32) {
    let size = e.mem.i32(array + 4);
    for index in 0..size.max(0) as u32 {
        let data = e.mem.u32(array);
        let edge = e.mem.u32(data + 8 * index + 4);
        let triangle = e.mem.u32(data + 8 * index);
        let vertex = e
            .mem
            .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
        let word = e.mem.u32(vertex + 0x44);
        e.mem.set_u32(vertex + 0x44, word.wrapping_add(amount));
    }
}
fn collapse_step(
    e: &mut Engine,
    this: Ptr,
    triangle: u32,
    slot: u32,
    target: Vec4,
    planes: (u32, u32),
    state: &mut CollapseState,
) {
    let before = triangle_cross_length(e, triangle);
    state.area_before = store_float(rounded(
        x87_load32(before.to_bits()) + x87_m32(state.area_before),
    ));
    typed_call!(
        FAMILY,
        0x00e1_18e0,
        crate::havok::link_ops::hkgpmesh::is_set_plane_on_the_triangle_vertices(
            e,
            this,
            Ptr::new(triangle),
            Ptr::<()>::new(planes.0),
            1
        )
    );
    let vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
    let saved = load_vec(e, vertex + VERTEX_POSITION);
    store_vec(e, vertex + VERTEX_POSITION, target);
    let after = triangle_cross_length(e, triangle);
    typed_call!(
        FAMILY,
        0x00e1_18e0,
        crate::havok::link_ops::hkgpmesh::is_set_plane_on_the_triangle_vertices(
            e,
            this,
            Ptr::new(triangle),
            Ptr::<()>::new(planes.1),
            1
        )
    );
    store_vec(e, vertex + VERTEX_POSITION, saved);
    let condition = fcom_ah(
        x87_load32(after.to_bits()),
        x87_load32(e.mem.u32(DETERMINANT_LIMIT)),
    );
    if condition & 0x41 == 0 {
        let first = load_vec(e, planes.0);
        let second = load_vec(e, planes.1);
        let dot = sum_of_three(mul_ps(first, second));
        let compared = fcom_ah(x87_load32(dot.to_bits()), x87_load32(state.smallest_dot));
        if compared & 0x41 != 0 {
            state.smallest_dot = x87_quiet_bits(dot.to_bits());
        }
        state.area_after = store_float(rounded(
            x87_load32(after.to_bits()) + x87_m32(state.area_after),
        ));
    }
}
fn collect_fan(e: &mut Engine, array: u32, triangle: u32, edge: u32) {
    let mut current = triangle;
    let mut current_edge = edge;
    loop {
        array_push_pair(e, array, current, current_edge);
        let link = e
            .mem
            .u32(current + TRIANGLE_LINK_0 + 4 * previous_corner(current_edge));
        current_edge = link & 3;
        current = link & 0xffff_fffc;
        if current == 0 {
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
            let mut slot = next_corner(link & 3);
            let mut other = link & 0xffff_fffc;
            while other != 0 {
                array_push_pair(e, array, other, slot);
                let link = e.mem.u32(other + TRIANGLE_LINK_0 + 4 * slot);
                slot = next_corner(link & 3);
                other = link & 0xffff_fffc;
            }
            return;
        }
        if current.wrapping_add(current_edge) == edge.wrapping_add(triangle) {
            return;
        }
    }
}
fn next_corner(k: u32) -> u32 {
    (9i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}
fn previous_corner(k: u32) -> u32 {
    (0x12i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}
fn reset_local_pairs(e: &mut Engine, array: u32) {
    let allocator = memory_allocator(e);
    e.mem.set_u32(array + 4, 0);
    array_free_storage(e, allocator, array, 8);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn triangle_cross_length(e: &Engine, triangle: u32) -> f32 {
    let v0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
    let p0 = load_vec(e, v0 + VERTEX_POSITION);
    let v1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
    let p1 = load_vec(e, v1 + VERTEX_POSITION);
    let v2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
    let p2 = load_vec(e, v2 + VERTEX_POSITION);
    let cross = cross_ps(sub_ps(p1, p0), sub_ps(p2, p0));
    sum_of_three(mul_ps(cross, cross)).sqrt()
}
fn cross_ps(first: Vec4, second: Vec4) -> Vec4 {
    let negative = mul_ps(shuffle_d2(second), shuffle_c9(first));
    let positive = mul_ps(shuffle_c9(second), shuffle_d2(first));
    sub_ps(negative, positive)
}
fn shuffle_c9(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn shuffle_d2(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}
fn new_vertex_with_position(e: &mut Engine, this: Ptr, position: Ptr) -> u32 {
    e.with_stack(0x48, |e, source| {
        e.mem.set_u32(source.addr() + 0x40, 0xffff_ffff);
        e.mem.set_u32(source.addr() + 0x44, 0xffff_ffff);

        let vertex = e
            .call(
                0x00e2_4140,
                &args![Ptr::<()>::new(this.addr() + MESH_VERTEX_POOL), source],
            )
            .u32();
        copy_vec(e, vertex + 0x30, ZERO_VECTOR);
        copy_vec(e, vertex + VERTEX_POSITION, position.addr());
        vertex
    })
}
fn cycle_assertion(e: &mut Engine, int3_address: u32) {
    assertion_report(
        e,
        LOCATE_MESSAGE,
        0xb8c6_6b5f,
        LOCATE_SOURCE_FILE,
        0x34f,
        int3_address,
    );
}
fn locate_walk(e: &mut Engine, this: u32, first: (u32, u32), x: i32, y: i32) -> Option<Located> {
    let mut outer = e.mem.u32(this + 0x34);
    if outer == 0 {
        return None;
    }
    let budget = e.mem.i32(this + 0x38);
    let (mut triangle, mut corner) = first;
    loop {
        let vertex = |e: &Engine, triangle: u32, corner: u32| e.mem.u32(triangle + 8 + 4 * corner);
        let from = vertex(e, triangle, corner);
        let to = vertex(e, triangle, next_corner(corner));
        let mut carried = orientation(e, from, to, x, y);
        while carried < 0 {
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
            triangle = link & 0xffff_fffc;
            corner = next_corner(link & 3);
            let from = vertex(e, triangle, corner);
            let to = vertex(e, triangle, next_corner(corner));
            carried = orientation(e, from, to, x, y);
        }
        let mut remaining = budget;
        while remaining > 0 {
            let next = next_corner(corner);
            let previous = previous_corner(corner);
            let corner_vertex = vertex(e, triangle, corner);
            let next_vertex = vertex(e, triangle, next);
            let previous_vertex = vertex(e, triangle, previous);
            let d0 = orientation(e, next_vertex, previous_vertex, x, y);
            let d1 = orientation(e, previous_vertex, corner_vertex, x, y);
            let (worst, crossing) = if d0 >= d1 { (d1, previous) } else { (d0, next) };
            if worst >= 0 {
                let case = if d1 != 0 { 0 } else { 4 }
                    + if d0 != 0 { 0 } else { 2 }
                    + u32::from(carried == 0);
                return Some(Located {
                    case,
                    triangle,
                    corner,
                    next,
                    previous,
                });
            }
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * crossing);
            carried = worst.wrapping_neg();
            corner = link & 3;
            triangle = link & 0xffff_fffc;
            remaining -= 1;
        }
        triangle = outer;
        outer = e.mem.u32(outer);
        corner = 0;
        if outer == 0 {
            return None;
        }
    }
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
const LOCATE_MESSAGE: u32 = 0x010e_afd4;
const LOCATE_SOURCE_FILE: u32 = 0x010e_af60;
struct Located {
    case: u32,
    triangle: u32,
    corner: u32,
    next: u32,
    previous: u32,
}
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
fn orientation(e: &Engine, from: u32, to: u32, x: i32, y: i32) -> i32 {
    let (xa, ya) = (e.mem.i32(from + 8), e.mem.i32(from + 0xc));
    let (xb, yb) = (e.mem.i32(to + 8), e.mem.i32(to + 0xc));
    xb.wrapping_sub(xa)
        .wrapping_mul(y.wrapping_sub(ya))
        .wrapping_sub(yb.wrapping_sub(ya).wrapping_mul(x.wrapping_sub(xa)))
}
const ERROR_REPORTER: u32 = 0x0126_8360;
fn flip_edge_if_needed(e: &mut Engine, triangle: u32, corner: u32) -> bool {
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
    let corner_of = |vertex: u32| (e.mem.i32(vertex + 8), e.mem.i32(vertex + 0xc));
    let (ax, ay) = {
        let (x, y) = corner_of(vertex_a);
        let (ox, oy) = corner_of(vertex_o);
        (x.wrapping_sub(ox), y.wrapping_sub(oy))
    };
    let (px, py) = {
        let (x, y) = corner_of(vertex_p);
        let (ox, oy) = corner_of(vertex_o);
        (x.wrapping_sub(ox), y.wrapping_sub(oy))
    };
    let (bx, by) = {
        let (x, y) = corner_of(vertex_b);
        let (ox, oy) = corner_of(vertex_o);
        (x.wrapping_sub(ox), y.wrapping_sub(oy))
    };
    let p_squared = px.wrapping_mul(px).wrapping_add(py.wrapping_mul(py));
    let cross_ab = ax.wrapping_mul(by).wrapping_sub(ay.wrapping_mul(bx));
    let a_squared = ax.wrapping_mul(ax).wrapping_add(ay.wrapping_mul(ay));
    let cross_bp = py.wrapping_mul(bx).wrapping_sub(px.wrapping_mul(by));
    let b_squared = bx.wrapping_mul(bx).wrapping_add(by.wrapping_mul(by));
    let cross_pa = px.wrapping_mul(ay).wrapping_sub(py.wrapping_mul(ax));
    let determinant = i64::from(p_squared)
        .wrapping_mul(i64::from(cross_ab))
        .wrapping_add(i64::from(a_squared).wrapping_mul(i64::from(cross_bp)))
        .wrapping_add(i64::from(b_squared).wrapping_mul(i64::from(cross_pa)));

    if determinant.wrapping_neg() >= 0 {
        return false;
    }
    let (owner, owner_edge) = if vertex_not_above(e, vertex_a, vertex_b) {
        (triangle, corner)
    } else {
        (link & 0xffff_fffc, link & 3)
    };
    if edge_is_marked(e, owner, owner_edge) {
        return false;
    }
    if orientation(
        e,
        vertex_p,
        vertex_a,
        e.mem.i32(vertex_o + 8),
        e.mem.i32(vertex_o + 0xc),
    ) <= 0
    {
        return false;
    }
    let neighbour_b = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * edge);
    if orientation(
        e,
        vertex_o,
        neighbour_b,
        e.mem.i32(vertex_p + 8),
        e.mem.i32(vertex_p + 0xc),
    ) <= 0
    {
        return false;
    }
    apply_edge_flip(e, triangle, corner);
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
// Typed from 00e118e0
pub fn is_set_plane_on_the_triangle_vertices(
    e: &mut Engine,
    this: Ptr,
    triangle: Ptr,
    out: Ptr,
    check: u8,
) -> u8 {
    let t = triangle.addr();
    let v0 = e.mem.u32(t + TRIANGLE_VERTEX_0);
    let v1 = e.mem.u32(t + TRIANGLE_VERTEX_1);
    let v2 = e.mem.u32(t + TRIANGLE_VERTEX_2);
    e.call(
        0x00e1_1710,
        &args![
            this,
            Ptr::<()>::new(v0 + VERTEX_POSITION),
            Ptr::<()>::new(v1 + VERTEX_POSITION),
            Ptr::<()>::new(v2 + VERTEX_POSITION),
            out,
            check,
        ],
    )
    .u8()
}

// Typed from 00e11910
pub fn stores_the_plane_only_when_it_succeeds(e: &mut Engine, this: Ptr, triangle: Ptr) -> bool {
    let t = triangle.addr();
    let v0 = e.mem.u32(t + TRIANGLE_VERTEX_0);
    let v1 = e.mem.u32(t + TRIANGLE_VERTEX_1);
    let v2 = e.mem.u32(t + TRIANGLE_VERTEX_2);
    e.with_stack(0x20, |e, plane| {
        let ok = e
            .call(
                0x00e1_1710,
                &args![
                    this,
                    Ptr::<()>::new(v0 + VERTEX_POSITION),
                    Ptr::<()>::new(v1 + VERTEX_POSITION),
                    Ptr::<()>::new(v2 + VERTEX_POSITION),
                    plane,
                    1,
                ],
            )
            .u8();
        if ok == 0 {
            return false;
        }
        copy_vec(e, t + TRIANGLE_PLANE, plane.addr());
        true
    })
}

// Typed from 00e11b40
pub fn builds_a_transform_from_three_columns(e: &mut Engine, this: Ptr, rotation: Ptr) {
    e.with_stack(0x40, |e, transform| {
        let t = transform.addr();
        for word in 0..4 {
            let value = e.mem.u32(IDENTITY_TRANSFORM + 0x30 + 4 * word);
            e.mem.set_u32(t + 0x30 + 4 * word, value);
        }
        copy_vec(e, t, rotation.addr());
        copy_vec(e, t + 0x10, rotation.addr() + 0x10);
        copy_vec(e, t + 0x20, rotation.addr() + 0x20);
        e.call(0x00e1_1a90, &args![this, transform]);
    });
}

// Typed from 00e11ba0
pub fn sets_the_rotation_of_the_identity_from_the_quaternion(
    e: &mut Engine,
    this: Ptr,
    quaternion: Ptr,
) {
    e.with_stack(0x40, |e, transform| {
        for word in 0..16 {
            let value = e.mem.u32(IDENTITY_TRANSFORM + 4 * word);
            e.mem.set_u32(transform.addr() + 4 * word, value);
        }
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, transform, quaternion)
        );
        e.call(0x00e1_1a90, &args![this, transform]);
    });
}

// Typed from 00e11ca0
pub fn builds_the_identity_rotation_with_a_translation(
    e: &mut Engine,
    this: Ptr,
    translation: Ptr,
) {
    e.with_stack(0x40, |e, transform| {
        for word in 0..12 {
            let value = e.mem.u32(IDENTITY_TRANSFORM + 4 * word);
            e.mem.set_u32(transform.addr() + 4 * word, value);
        }
        copy_vec(e, transform.addr() + 0x30, translation.addr());
        e.call(0x00e1_1a90, &args![this, transform]);
    });
}

// Typed from 00e11e10
pub fn adds_angle_weighted_planes_into_unit_vertex_normals(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
    while vertex != 0 {
        copy_vec(e, vertex + 0x20, ZERO_VECTOR);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
    e.with_stack(0x10, |e, frame| {
        let flag = frame.addr();
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
            if is_normalized_3(e, triangle + TRIANGLE_PLANE, flag, tolerance) {
                for corner in 0..3u32 {
                    let own = e.mem.u32(triangle + 8 + 4 * corner);
                    let position = load_vec(e, own + VERTEX_POSITION);
                    let before = e.mem.u32(triangle + 8 + 4 * ((corner + 1) % 3));
                    let edge_a = sub_ps(load_vec(e, before + VERTEX_POSITION), position);
                    let after = e.mem.u32(triangle + 8 + 4 * ((corner + 2) % 3));
                    let edge_b = sub_ps(load_vec(e, after + VERTEX_POSITION), position);
                    let squared_a = sum_of_three(mul_ps(edge_a, edge_a));
                    if !parity_even(fcom_ah(f64::from(x87_quiet(squared_a)), 0.0) & 0x44) {
                        continue;
                    }
                    let root = e
                        .call(CRT_SQRT, &args![f64::from(x87_quiet(squared_a))])
                        .st0;
                    let root = x87_load32(store_float(root));
                    let inverse_a = f32::from_bits(store_float(rounded(1.0 / root)));
                    let unit_a = mul_ps([inverse_a; 4], edge_a);
                    let squared_b = sum_of_three(mul_ps(edge_b, edge_b));
                    if !parity_even(fcom_ah(f64::from(x87_quiet(squared_b)), 0.0) & 0x44) {
                        continue;
                    }
                    let root = e
                        .call(CRT_SQRT, &args![f64::from(x87_quiet(squared_b))])
                        .st0;
                    let root = x87_load32(store_float(root));
                    let inverse_b = f32::from_bits(store_float(rounded(1.0 / root)));
                    let unit_b = mul_ps(mul_ps([inverse_b; 4], edge_b), unit_a);
                    let dot = sum_of_three(unit_b);
                    let angle = f64::from(typed_call!(
                        FAMILY,
                        0x00c7_4a70,
                        crate::havok::maths::acos(e, f32::from_bits(x87_quiet_bits(dot.to_bits())))
                    ));
                    let angle = f32::from_bits(store_float(angle));
                    let plane = load_vec(e, triangle + TRIANGLE_PLANE);
                    let accumulated = load_vec(e, own + 0x20);
                    store_vec(
                        e,
                        own + 0x20,
                        add_ps(mul_ps([angle; 4], plane), accumulated),
                    );
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
        if vertex != 0 {
            let three = e.mem.f32(0x0101_7718);
            let half = e.mem.f32(0x0101_6248);
            while vertex != 0 {
                let normal = load_vec(e, vertex + 0x20);
                let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
                let squared = sum_of_three(mul_ps(normal, normal));
                let estimate = rsqrt_estimate(squared);
                let refined = (half * estimate) * (three - (squared * estimate) * estimate);
                let scale = if squared == 0.0 { 0.0 } else { refined };
                let scaled = mul_ps([scale; 4], normal);
                store_vec(e, vertex + 0x20, scaled);
                if !is_normalized_3(e, vertex + 0x20, flag, tolerance) {
                    copy_vec(e, vertex + 0x20, ZERO_VECTOR);
                }
                e.mem.set_f32(vertex + 0x2c, 0.0);
                vertex = e.mem.u32(vertex + ELEMENT_NEXT);
            }
        }
    });
    e.mem.set_u8(t + MESH_DIRTY_FLAG, 1);
}

// Typed from 00e12bc0
pub fn replaces_a_vertex_joins_the_new_edges_and_releases_it(
    e: &mut Engine,
    this: Ptr,
    from: u32,
    to: u32,
) {
    let t = this.addr();
    e.with_stack(0x10, |e, stack| {
        let array = stack.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            for slot in 0..3u32 {
                let corner = triangle + TRIANGLE_VERTEX_0 + 4 * slot;
                let vertex = e.mem.u32(corner);
                if vertex == from {
                    array_push_word(e, array, triangle);
                    e.mem.set_u32(corner, to);
                } else if vertex == to {
                    array_push_word(e, array, triangle);
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let count = e.mem.i32(array + 4);
        let mut first = 0u32;
        while first < count.max(0) as u32 {
            let data = e.mem.u32(array);
            let x = e.mem.u32(data + 4 * first);
            let mut second = first + 1;
            while (second as i32) < count {
                let data = e.mem.u32(array);
                let y = e.mem.u32(data + 4 * second);
                for k in 0..3u32 {
                    if e.mem.u32(x + TRIANGLE_LINK_0 + 4 * k) & 0xffff_fffc != 0 {
                        continue;
                    }
                    let start = e.mem.u32(x + TRIANGLE_VERTEX_0 + 4 * k);
                    let end_slot = (9i32 >> ((2 * k) & 31)) as u32 & 3;
                    // (link of Y, vertex of Y that must be X's start, vertex of Y that must be X's end)
                    for (link, start_slot, end_vertex) in [(0u32, 1u32, 0u32), (1, 2, 1), (2, 0, 2)]
                    {
                        if e.mem.u32(y + TRIANGLE_LINK_0 + 4 * link) & 0xffff_fffc != 0 {
                            continue;
                        }
                        if start != e.mem.u32(y + TRIANGLE_VERTEX_0 + 4 * start_slot) {
                            continue;
                        }
                        let end = e.mem.u32(x + TRIANGLE_VERTEX_0 + 4 * end_slot);
                        if end != e.mem.u32(y + TRIANGLE_VERTEX_0 + 4 * end_vertex) {
                            continue;
                        }
                        e.mem
                            .set_u32(x + TRIANGLE_LINK_0 + 4 * k, y.wrapping_add(link));
                        e.mem
                            .set_u32(y + TRIANGLE_LINK_0 + 4 * link, k.wrapping_add(x));
                    }
                }
                second += 1;
            }
            first += 1;
        }
        let next = e.mem.u32(from + ELEMENT_NEXT);
        let previous = e.mem.u32(from + ELEMENT_PREVIOUS);
        let pool = t + MESH_VERTEX_POOL;
        if next != 0 {
            e.mem.set_u32(next + ELEMENT_PREVIOUS, previous);
        }
        if previous != 0 {
            e.mem.set_u32(previous + ELEMENT_NEXT, next);
        } else {
            e.mem.set_u32(pool + POOL_HEAD, next);
        }
        let vertices = e.mem.u32(pool + POOL_COUNT);
        e.mem.set_u32(pool + POOL_COUNT, vertices.wrapping_sub(1));
        e.call(0x00e2_2f90, &args![pool, from]);
        let allocator = memory_allocator(e);
        e.mem.set_u32(array + 4, 0);
        array_free_storage(e, allocator, array, 4);
    });
}

// Typed from 00e12e10
pub fn removes_two_triangles_and_joins_their_neighbours(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    a_edge: u32,
    b: u32,
    b_edge: u32,
) -> bool {
    let t = this.addr();
    let (mut a_edge, mut b_edge) = (a_edge, b_edge);
    for _ in 0..3 {
        join_across_and_clear(e, a, a_edge, b, b_edge);
        a_edge = (9i32 >> (a_edge.wrapping_mul(2) & 31)) as u32 & 3;
        b_edge = (0x12i32 >> (b_edge.wrapping_mul(2) & 31)) as u32 & 3;
    }
    let pool = t + MESH_TRIANGLE_POOL;
    unlink_from_pool(e, pool, a);
    e.call(0x00e2_2f90, &args![pool, a]);
    unlink_from_pool(e, pool, b);
    e.call(0x00e2_2f90, &args![pool, b]);
    true
}

// Typed from 00e13f10
pub fn unlinks_and_releases_a_triangle(e: &mut Engine, this: Ptr, triangle: u32) {
    for slot in 0..3u32 {
        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * slot);
        if link & 0xffff_fffc != 0 {
            let neighbour = link & 0xffff_fffc;
            let neighbour_slot = link & 3;
            e.mem
                .set_u32(neighbour + TRIANGLE_LINK_0 + 4 * neighbour_slot, 0);
        }
        e.mem.set_u32(triangle + TRIANGLE_LINK_0 + 4 * slot, 0);
    }
    let next = e.mem.u32(triangle + ELEMENT_NEXT);
    let previous = e.mem.u32(triangle + ELEMENT_PREVIOUS);
    let pool = this.addr() + MESH_TRIANGLE_POOL;
    if next != 0 {
        e.mem.set_u32(next + ELEMENT_PREVIOUS, previous);
    }
    if previous != 0 {
        e.mem.set_u32(previous + ELEMENT_NEXT, next);
        let count = e.mem.u32(pool + POOL_COUNT);
        e.mem.set_u32(pool + POOL_COUNT, count.wrapping_sub(1));
    } else {
        let count = e.mem.u32(pool + POOL_COUNT);
        e.mem.set_u32(pool + POOL_COUNT, count.wrapping_sub(1));
        e.mem.set_u32(pool + POOL_HEAD, next);
    }
    e.call(0x00e2_2f90, &args![pool, triangle]);
}

// Typed from 00e14160
pub fn sums_the_distances_of_vertices_then_triangles(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
    limit: f32,
) -> f32 {
    let t = this.addr();
    let mut sum_bits = 0u32;
    let limit = f64::from(x87_quiet(limit));
    let scale = e.mem.f32(PROJECTION_SCALE);
    let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
    while vertex != 0 {
        let dir = load_vec(e, direction.addr());
        let position = load_vec(e, vertex + VERTEX_POSITION);
        let point = projected_point(dir, position, scale);
        add_located_distance(e, this, point, &mut sum_bits);
        let condition = fcom_ah(limit, x87_load32(sum_bits));
        if !parity_even(condition & 0x41) {
            break;
        }
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
    let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        let v0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
        let v1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
        let v2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
        let p0 = load_vec(e, v0 + VERTEX_POSITION);
        let p1 = load_vec(e, v1 + VERTEX_POSITION);
        let third = e.mem.f32(THIRD);
        let p2 = load_vec(e, v2 + VERTEX_POSITION);
        let centroid = mul_ps(add_ps(add_ps(p1, p0), p2), [third; 4]);
        let dir = load_vec(e, direction.addr());
        let scale = e.mem.f32(PROJECTION_SCALE);
        let point = projected_point(dir, centroid, scale);
        add_located_distance(e, this, point, &mut sum_bits);
        let condition = fcom_ah(limit, x87_load32(sum_bits));
        if !parity_even(condition & 0x41) {
            break;
        }
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    x87_quiet(f32::from_bits(sum_bits))
}

// Typed from 00e142d0
pub fn searches_the_best_plane_over_seven_refinements(e: &mut Engine, this: Ptr, out: Ptr) -> f32 {
    let hull = typed_call!(
        FAMILY,
        0x00e1_14a0,
        crate::havok::dispatch_ops::hkgpmesh::returns_the_word_at_0xe4(e, this)
    );
    let direction_at = e.call(HULL_PLANE_VECTOR, &args![hull]).u32();
    let quarter = e.mem.f64(0x0102_90b0);
    let half_factor = e.mem.f64(0x0101_1588);
    e.with_stack(0x40, |e, frame| {
        let direction = frame.addr();
        let point = frame.addr() + 0x10;
        let normal = frame.addr() + 0x20;
        for word in 0..4u32 {
            let value = e.mem.u32(direction_at + 4 * word);
            e.mem.set_u32(direction + 4 * word, value);
        }
        // `u0`, `v0` and the size of the square, as the floats the exe keeps on its stack.
        let mut u0 = 0u32;
        let mut v0 = 0u32;
        let mut square = 0x3f80_0000u32;
        let mut best = 0u32;
        for _ in 0..7 {
            let size = rounded(x87_load32(square) -  x87_m32(u0));
            let size_quarter = store_float(rounded(size *  quarter));
            let half = store_float(rounded(x87_load32(size_quarter) *  half_factor));
            let size = store_float(size);
            best = x87_quiet_bits(e.mem.u32(0x0104_da48));
            let mut best_x = 0i32;
            let mut best_y = 0i32;
            for y in 0..4i32 {
                let v = store_float(rounded(rounded(rounded(rounded(f64::from(y) *  quarter) *  x87_m32(size)) +
                        x87_m32(v0)) +
                    x87_m32(half)));
                for x in 0..4i32 {
                    let u = store_float(rounded(rounded(rounded(rounded(quarter *  f64::from(x)) *  x87_m32(size)) +
                            x87_m32(u0)) +
                        x87_m32(half)));
                    e.mem.set_u32(point, u);
                    e.mem.set_u32(point + 4, x87_quiet_bits(v));
                    e.mem.set_u32(point + 8, 0);
                    e.mem.set_u32(point + 0xc, 0);
                    e.call(SQUARE_TO_DIRECTION, &args![point, normal]);
                    let along = sum_of_three(mul_ps(load_vec(e, normal), load_vec(e, direction)));
                    let offset = e.mem.f32(ZERO_LANES) - along;
                    e.mem
                        .set_u32(normal + 0xc, x87_quiet_bits(offset.to_bits()));
                    let limit = f32::from_bits(x87_quiet_bits(best));
                    let score = typed_call!(FAMILY,0x00e1_4160, crate::havok::link_ops::hkgpmesh::sums_the_distances_of_vertices_then_triangles(e, this, Ptr::new(normal), limit));
                    let condition = fcom_ah(f64::from(limit), f64::from(x87_quiet(score)));
                    if condition & 0x41 == 0 {
                        copy_vec(e, out.addr(), normal);
                        best = x87_quiet_bits(score.to_bits());
                        best_x = x;
                        best_y = y;
                    }
                }
            }
            let across = rounded(rounded(f64::from(best_x) *  quarter) *  x87_load32(size));
            u0 = store_float(rounded(across +  x87_load32(u0)));
            let down = rounded(x87_load32(size) *  rounded(f64::from(best_y) *  quarter));
            v0 = store_float(rounded(down +  x87_load32(v0)));
            square = store_float(rounded(x87_load32(size_quarter) +  x87_m32(u0)));
        }
        x87_quiet(f32::from_bits(best))
    })
}

// Typed from 00e144d0
pub fn moves_the_point_along_the_direction_by_the_clamped_distance(
    e: &mut Engine,
    this: Ptr,
    limit: f32,
    direction: Ptr,
    point: Ptr,
    count: i32,
) -> f32 {
    let half = store_float(rounded(
        x87_load32(limit.to_bits()) * e.mem.f64(0x0101_1588),
    ));
    e.with_stack(0x20, |e, frame| {
        let located = frame.addr();
        let side = frame.addr() + 0x10;
        for word in 0..4u32 {
            let value = e.mem.u32(ZERO_VECTOR + 4 * word);
            e.mem.set_u32(located + 4 * word, value);
        }
        e.mem.set_u8(side, 0);
        if count <= 0 {
            return 0.0;
        }
        let negative_half = x87_quiet_bits(half) ^ 0x8000_0000;
        let mut count = count;
        let mut signed: u32;
        loop {
            let squared = typed_call!(
                FAMILY,
                0x00e1_3660,
                crate::havok::service_ops::hkgpmesh::returns_the_distance_and_copies_the_location(
                    e,
                    this,
                    point.addr(),
                    Ptr::new(located),
                    side
                )
            );
            let root = e.call(CRT_SQRT, &args![f64::from(squared)]).st0;
            let distance = x87_load32(store_float(root));
            let low = x87_load32(negative_half);
            let clamped = if fcom_ah(low, distance) & 0x41 == 0 {
                low
            } else {
                let high = x87_load32(half);
                if !parity_even(fcom_ah(high, distance) & 0x05) {
                    high
                } else {
                    distance
                }
            };
            signed = store_float(clamped);
            if e.mem.u8(side) != 0 {
                signed = x87_quiet_bits(signed) ^ 0x8000_0000;
            }
            count -= 1;
            let step = store_float(rounded(x87_load32(limit.to_bits()) - x87_load32(signed)));
            let step = f32::from_bits(step);
            let along = load_vec(e, direction.addr());
            let scaled = mul_ps(mul_ps([step; 4], load_vec(e, located)), along);
            let sum = sum_of_three(scaled);
            let moved = add_ps(mul_ps([sum; 4], along), load_vec(e, point.addr()));
            store_vec(e, point.addr(), moved);
            if count == 0 {
                break;
            }
        }
        x87_quiet(f32::from_bits(signed))
    })
}

// Typed from 00e14620
pub fn samples_the_surface_with_a_subdivision_of_the_bounding_box(
    e: &mut Engine,
    this: Ptr,
    max_depth: i32,
    scale: f32,
    out: Ptr,
    invert: u8,
) {
    let t = this.addr();
    e.with_stack(0xc0, |e, frame| {
        let s = frame.addr();
        let hull = s + 0x7c;
        let positions = s + 0x20;
        let strided = s + 0x60;
        let stack = s + 0x14;
        let bounds = s + 0x40;
        let centre = s + 0x60;
        let found_flag = s + 0x13;
        e.mem.set_u32(s + 0x74, t);
        e.call(HULL_CONSTRUCTOR, &args![hull]);
        e.mem.set_u32(positions, 0);
        e.mem.set_u32(positions + 4, 0);
        e.mem.set_u32(positions + 8, 0x8000_0000);
        e.call(0x00e1_2640, &args![this, positions]).i32();
        let data = e.mem.u32(positions);
        let count = e.mem.u32(positions + 4);
        e.mem.set_u32(strided, data);
        e.mem.set_u32(strided + 4, count);
        e.mem.set_u32(strided + 8, 0x10);
        let config = typed_call!(FAMILY,0x00d7_4d40, crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_build_config_build_config(e, Ptr::new(s + 0x90))).addr();
        let dimensions = e.call(HULL_BUILD, &args![hull, strided, config]).u32();
        let allocator = memory_allocator(e);
        e.mem.set_u32(positions + 4, 0);
        array_free_storage(e, allocator, positions, 16);
        if dimensions != 3 {
            e.mem.set_u32(positions, 0);
            e.mem.set_u32(positions + 8, 0x8000_0000);
            typed_call!(FAMILY,0x00d7_6940, crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_destruct(e, Ptr::new(hull)));
            return;
        }
        e.mem.set_u32(stack, 0);
        e.mem.set_u32(stack + 4, 0);
        e.mem.set_u32(stack + 8, 0x8000_0000);
        typed_call!(FAMILY,0x00e1_1530, crate::havok::dispatch_ops::hkgpmesh::gives_the_bounding_box_of_the_vertices(e, this, Ptr::new(bounds))).cast::<()>();
        let slot = array_next_box_slot(e, stack);
        for word in 0..8u32 {
            let value = e.mem.u32(bounds + 4 * word);
            e.mem.set_u32(slot + 4 * word, value);
        }
        let first = e.mem.u32(stack);
        typed_call!(FAMILY,0x00de_9590, crate::havok::vector_ops::hkgeometryprocessing::the_box_becomes_a_cube_along_its_longest_axis(e, Ptr::new(first)));
        let first = e.mem.u32(stack);
        e.mem.set_u32(first + 0xc, 0x3f00_0000);
        loop {
            let size = e.mem.u32(stack + 4);
            let data = e.mem.u32(stack);
            let top = (size << 5).wrapping_add(data).wrapping_sub(0x20);
            for word in 0..8u32 {
                let value = e.mem.u32(top + 4 * word);
                e.mem.set_u32(bounds + 4 * word, value);
            }
            let maximum = load_vec(e, bounds + 0x10);
            let minimum = load_vec(e, bounds);
            let tag = e.mem.u32(bounds + 0xc);
            let sum = add_ps(maximum, minimum);
            e.mem.set_u32(stack + 4, size.wrapping_sub(1));
            store_vec(e, s + 0x90, sum);
            let middle = mul_ps(sum, load_vec(e, HALVES));
            store_vec(e, centre, middle);
            let offset = sub_ps(middle, maximum);
            let squared = mul_ps(offset, offset);
            let level = tag & 0xc0ff_ffff;
            let radius = sum_of_three(squared);
            e.mem.set_u8(found_flag, 0);
            e.mem.set_f32(s + 0x78, radius);
            let distance = typed_call!(FAMILY,0x00e1_3660, crate::havok::service_ops::hkgpmesh::returns_the_distance_and_copies_the_location(e, this, centre, Ptr::<()>::new(s + 0xa0), found_flag));
            let distance_bits = store_float(f64::from(distance));
            e.mem.set_u32(s + 0x3c, distance_bits);
            let found = e.mem.u8(found_flag);
            let set = if invert != 0 { found == 0 } else { found != 0 };
            let condition = fcom_ah(
                x87_load32(e.mem.u32(s + 0x78)),
                x87_load32(e.mem.u32(s + 0x3c)),
            );
            if !parity_even(condition & 0x05) {
                if !set {
                    let inside = typed_call!(FAMILY,0x00d7_6100, crate::havok::link_ops::hkgpconvexhull::contains_tests_the_planes_exactly_or_the_grid_triangles(e, Ptr::new(hull), Ptr::new(centre), 0u32, 0.0f32));
                    if inside {
                        for word in 0..4u32 {
                            let value = e.mem.u32(centre + 4 * word);
                            e.mem.set_u32(s + 0x20 + 4 * word, value);
                        }
                        let root = e
                            .call(CRT_SQRT, &args![x87_load32(e.mem.u32(s + 0x3c))])
                            .st0;
                        let root_bits = store_float(root);
                        e.mem.set_u32(s + 0x3c, root_bits);
                        let scaled =
                            store_float(rounded(x87_load32(root_bits) *  x87_m32(scale.to_bits())));
                        e.mem.set_u32(s + 0x2c, scaled);
                        array_push_vec(e, out.addr(), s + 0x20);
                    }
                }
            } else if (level as i32) < max_depth {
                let sub_tag = level.wrapping_add(1) | 0x3f00_0000;
                let corner_w = e.mem.f32(0x0101_1d78);
                for corner in 0..8u32 {
                    let slot = array_next_box_slot(e, stack);
                    // Which of the box's minimum (`+0x40`) and maximum (`+0x50`) each axis takes.
                    let (x_high, y_high, z_high) = match corner {
                        0 => (false, false, false),
                        1 => (true, false, false),
                        2 => (true, true, false),
                        3 => (false, true, false),
                        4 => (false, false, true),
                        5 => (true, false, true),
                        6 => (true, true, true),
                        _ => (false, true, true),
                    };
                    let corner_vector: Vec4 = if corner <= 7 {
                        [
                            e.mem.f32(bounds + if x_high { 0x10 } else { 0 }),
                            e.mem.f32(bounds + 4 + if y_high { 0x10 } else { 0 }),
                            e.mem.f32(bounds + 8 + if z_high { 0x10 } else { 0 }),
                            corner_w,
                        ]
                    } else {
                        // Unreachable: the loop ends at 8; the exe's default case is the centre.
                        mul_ps(load_vec(e, s + 0x90), load_vec(e, HALVES))
                    };
                    let middle = load_vec(e, centre);
                    store_vec(e, slot, min_ps(middle, corner_vector));
                    let middle = load_vec(e, centre);
                    store_vec(e, slot + 0x10, max_ps(middle, corner_vector));
                    e.mem.set_u32(slot + 0xc, sub_tag);
                }
            }
            if e.mem.u32(stack + 4) == 0 {
                break;
            }
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(stack + 4, 0);
        array_free_storage(e, allocator, stack, 32);
        e.mem.set_u32(stack, 0);
        e.mem.set_u32(stack + 8, 0x8000_0000);
        typed_call!(FAMILY,0x00d7_6940, crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_destruct(e, Ptr::new(hull)));
    });
}

// Typed from 00e14fe0
pub fn removes_the_triangles_of_a_part(e: &mut Engine, this: Ptr, part: u32) {
    let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        let next = e.mem.u32(triangle + ELEMENT_NEXT);
        if e.mem.u32(triangle + TRIANGLE_PART) == part {
            typed_call!(
                FAMILY,
                0x00e1_3f10,
                crate::havok::link_ops::hkgpmesh::unlinks_and_releases_a_triangle(
                    e, this, triangle
                )
            );
        }
        triangle = next;
    }
    e.mem.set_u8(this.addr() + MESH_DIRTY_FLAG, 0);
}

// Typed from 00e155b0
pub fn checks_that_every_record_triangle_is_covered(
    e: &mut Engine,
    records: Ptr,
    count: i32,
) -> u32 {
    e.with_stack(0x10, |e, stack| {
        let array = stack.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let saved = e.mem.u32(router);
        e.mem.set_u32(router, saved.wrapping_add(0x100));
        e.mem.set_u32(array, saved);
        e.mem.set_u32(array + 8, 0x8000_0040);
        if count > 0 {
            let mut cursor = records.addr();
            let mut remaining = count;
            loop {
                let record = e.mem.u32(cursor);
                let mut triangle = e.mem.u32(record + 4);
                let mut edge = e.mem.u32(record + 8);
                match e.mem.u32(record) {
                    1 => array_push_word(e, array, triangle),
                    2 => {
                        array_push_word(e, array, triangle);
                        let across = e
                            .mem
                            .u32(triangle.wrapping_add(edge.wrapping_mul(4)) + TRIANGLE_LINK_0)
                            & 0xffff_fffc;
                        if across != 0 {
                            array_push_word(e, array, across);
                        }
                    }
                    3 => loop {
                        array_push_word(e, array, triangle);
                        let previous = (0x12i32 >> (edge.wrapping_mul(2) & 31)) as u32 & 3;
                        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
                        edge = link & 3;
                        triangle = link & 0xffff_fffc;
                        if triangle == 0 {
                            break;
                        }
                        let record = e.mem.u32(cursor);
                        let start = e.mem.u32(record + 8).wrapping_add(e.mem.u32(record + 4));
                        if edge.wrapping_add(triangle) == start {
                            break;
                        }
                    },
                    _ => {}
                }
                cursor += 4;
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
        let mut index = 0u32;
        if count > 0 {
            while (index as i32) < count {
                let record = e.mem.u32(records.addr() + 4 * index);
                let triangle = e.mem.u32(record + 4);
                let size = e.mem.i32(array + 4);
                let data = e.mem.u32(array);
                let mut found = None;
                let mut position = 0i32;
                while position < size {
                    if e.mem.u32(data + 4 * position as u32) == triangle {
                        found = Some(position);
                        break;
                    }
                    position += 1;
                }
                match found {
                    Some(position) if position != -1 => index += 1,
                    _ => {
                        release_router_scratch_array(e, array, saved);
                        return 0;
                    }
                }
            }
        }
        release_router_scratch_array(e, array, saved);
        1
    })
}

// Typed from 00e15ab0
pub fn collapses_an_edge_and_removes_the_two_triangles(
    e: &mut Engine,
    this: Ptr,
    triangle: u32,
    edge: u32,
    recompute: u8,
) {
    let t = this.addr();
    let target_slot = (9i32 >> (edge.wrapping_mul(2) & 31)) as u32 & 3;
    let target = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * target_slot);
    let mut current = triangle;
    let mut current_edge = edge;
    loop {
        e.mem
            .set_u32(current + TRIANGLE_VERTEX_0 + 4 * current_edge, target);
        if recompute != 0 {
            typed_call!(
                FAMILY,
                0x00e1_1910,
                crate::havok::link_ops::hkgpmesh::stores_the_plane_only_when_it_succeeds(
                    e,
                    this,
                    Ptr::new(current)
                )
            );
        }
        let previous = (0x12i32 >> (current_edge.wrapping_mul(2) & 31)) as u32 & 3;
        let link = e.mem.u32(current + TRIANGLE_LINK_0 + 4 * previous);
        current_edge = link & 3;
        current = link & 0xffff_fffc;
        if current == 0 {
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
            let mut slot = (9i32 >> ((link & 3).wrapping_mul(2) & 31)) as u32 & 3;
            let mut other = link & 0xffff_fffc;
            while other != 0 {
                e.mem.set_u32(other + TRIANGLE_VERTEX_0 + 4 * slot, target);
                if recompute != 0 {
                    typed_call!(
                        FAMILY,
                        0x00e1_1910,
                        crate::havok::link_ops::hkgpmesh::stores_the_plane_only_when_it_succeeds(
                            e,
                            this,
                            Ptr::new(other)
                        )
                    );
                }
                let link = e.mem.u32(other + TRIANGLE_LINK_0 + 4 * slot);
                slot = (9i32 >> ((link & 3).wrapping_mul(2) & 31)) as u32 & 3;
                other = link & 0xffff_fffc;
            }
            break;
        }
        if current_edge.wrapping_add(current) == edge.wrapping_add(triangle) {
            break;
        }
    }
    let pool = t + MESH_TRIANGLE_POOL;
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
    let across_edge = link & 3;
    let across = link & 0xffff_fffc;
    if across != 0 {
        let next = (9i32 >> (across_edge.wrapping_mul(2) & 31)) as u32 & 3;
        let previous = (0x12i32 >> (across_edge.wrapping_mul(2) & 31)) as u32 & 3;
        let (first, second) = neighbour_pairs(e, across, next, previous);
        if first.0 != 0 {
            join_edges(e, first, second);
            link_to_static_pair(e, across, next);
            link_to_static_pair(e, across, previous);
        }
        let back = e.mem.u32(across + TRIANGLE_LINK_0 + 4 * across_edge);
        if back & 0xffff_fffc != 0 {
            e.mem
                .set_u32((back & 0xffff_fffc) + TRIANGLE_LINK_0 + 4 * (back & 3), 0);
        }
        e.mem.set_u32(across + TRIANGLE_LINK_0 + 4 * across_edge, 0);
        unlink_from_pool(e, pool, across);
        e.call(0x00e2_2f90, &args![pool, across]);
    }
    let next = (9i32 >> (edge.wrapping_mul(2) & 31)) as u32 & 3;
    let previous = (0x12i32 >> (edge.wrapping_mul(2) & 31)) as u32 & 3;
    let (first, second) = neighbour_pairs(e, triangle, next, previous);
    if first.0 != 0 {
        join_edges(e, first, second);
        link_to_static_pair(e, triangle, next);
        link_to_static_pair(e, triangle, previous);
    }
    unlink_from_pool(e, pool, triangle);
    e.call(0x00e2_2f90, &args![pool, triangle]);
}

// Typed from 00e16e50
pub fn moves_the_point_to_the_mean_of_its_steps(
    e: &mut Engine,
    this: Ptr,
    limit: f32,
    point: Ptr,
    count: i32,
) -> f32 {
    e.with_stack(0x240, |e, frame| {
        let s = frame.addr();
        let located = s + 0x20;
        let flag = s + 0x1b;
        let array = s + 0x30;
        e.mem.set_u8(flag, 0);
        e.mem.set_u32(array, s + 0x40);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0020);
        let allocator = memory_allocator(e);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let mut wanted = capacity.wrapping_add(capacity);
            if count >= wanted {
                wanted = count;
            }
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    wanted,
                    0x10u32 as i32
                )
            );
        }
        let p = point.addr();
        let mut remaining = count;
        while remaining > 0 {
            let distance = located_signed_distance(e, this, p, located, flag);
            let step = store_float(rounded(
                rounded(x87_load32(limit.to_bits()) - x87_m32(distance)) * e.mem.f64(0x0101_1588),
            ));
            let moved = add_ps(
                mul_ps([f32::from_bits(step); 4], load_vec(e, located)),
                load_vec(e, p),
            );
            let slot = (e.mem.u32(array + 4) << 4).wrapping_add(e.mem.u32(array));
            store_vec(e, p, moved);
            store_vec(e, slot, moved);
            let size = e.mem.u32(array + 4);
            e.mem.set_u32(array + 4, size.wrapping_add(1));
            remaining -= 1;
        }
        let size = e.mem.i32(array + 4);
        copy_vec(e, p, ZERO_VECTOR);
        let mut entry = e.mem.u32(array);
        let mut left = size;
        while left > 0 {
            let sum = add_ps(load_vec(e, p), load_vec(e, entry));
            store_vec(e, p, sum);
            entry = entry.wrapping_add(0x10);
            left -= 1;
        }
        let inverse = store_float(rounded(1.0 / f64::from(size)));
        let mean = mul_ps([f32::from_bits(inverse); 4], load_vec(e, p));
        store_vec(e, p, mean);
        let distance = located_signed_distance(e, this, p, located, flag);
        let allocator = memory_allocator(e);
        e.mem.set_u32(array + 4, 0);
        array_free_storage(e, allocator, array, 16);
        x87_quiet(f32::from_bits(distance))
    })
}

// Typed from 00e17010
pub fn samples_the_vertices_and_the_edges_of_the_mesh(
    e: &mut Engine,
    this: Ptr,
    params: Ptr,
    out: Ptr,
) {
    let t = this.addr();
    let p = params.addr();
    let o = out.addr();
    let f0 = e.mem.u32(p);
    let area_a = store_float(rounded(x87_load32(e.mem.u32(p + 8)) * x87_m32(f0)));
    let area_b = store_float(rounded(x87_load32(e.mem.u32(p + 0xc)) * x87_m32(f0)));
    let limit = f32::from_bits(x87_quiet_bits(f0));
    e.with_stack(0x100, |e, frame| {
        let s = frame.addr();
        let point = s + 0x50;
        let direction = s + 0x40;
        let flag = s + 0x33;
        let flag_across = s + 0x23;
        if e.mem.u8(p + 0x15) != 0 {
            let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
            while vertex != 0 {
                let normal = load_vec(e, vertex + 0x20);
                let position = load_vec(e, vertex + VERTEX_POSITION);
                let sample = add_ps(mul_ps([f32::from_bits(area_b); 4], normal), position);
                store_vec(e, point, sample);
                let count = e.mem.i32(p + 0x18);
                let result = typed_call!(FAMILY,0x00e1_6e50, crate::havok::link_ops::hkgpmesh::moves_the_point_to_the_mean_of_its_steps(e, this, limit, Ptr::new(point), count));
                let condition = fcom_ah(x87_load32(area_a), x87_load32(result.to_bits()));
                if !parity_even(condition & 0x05) {
                    let magnitude = x87_quiet_bits(result.to_bits()) & 0x7fff_ffff;
                    e.mem.set_u32(point + 0xc, magnitude);
                    array_push_vec(e, o, point);
                }
                vertex = e.mem.u32(vertex + ELEMENT_NEXT);
            }
        }
        if e.mem.u8(p + 0x16) == 0 {
            return;
        }
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
            if is_normalized_3(e, triangle + TRIANGLE_PLANE, flag, tolerance) {
                for k in 0..3u32 {
                    let next_slot = (9i32 >> ((2 * k) & 31)) as u32 & 3;
                    let start = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * k);
                    let end = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_slot);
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
                    if left_to_neighbour {
                        continue;
                    }
                    let plane: Vec4 = load_vec(e, triangle + TRIANGLE_PLANE);
                    store_vec(e, direction, plane);
                    let link = e.mem.u32(link_slot);
                    if link & 0xffff_fffc != 0 {
                        let across = link & 0xffff_fffc;
                        let across_edge = link & 3;
                        let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
                        if !is_normalized_3(e, across + TRIANGLE_PLANE, flag_across, tolerance) {
                            continue;
                        }
                        let across_plane = load_vec(e, across + TRIANGLE_PLANE);
                        let dot = sum_of_three(mul_ps(across_plane, plane));
                        let condition =
                            fcom_ah(x87_load32(e.mem.u32(p + 0x10)), x87_load32(dot.to_bits()));
                        if !parity_even(condition & 0x05) {
                            continue;
                        }
                        let plane = load_vec(e, direction);
                        store_vec(e, direction, add_ps(across_plane, plane));
                        if e.mem.u8(p + 0x14) != 0 {
                            let previous_slot = (0x12i32 >> ((2 * k) & 31)) as u32 & 3;
                            let previous =
                                e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous_slot);
                            let across_previous_slot =
                                (0x12i32 >> ((2 * across_edge) & 31)) as u32 & 3;
                            let across_previous = e
                                .mem
                                .u32(across + TRIANGLE_VERTEX_0 + 4 * across_previous_slot);
                            let origin = load_vec(e, start + VERTEX_POSITION);
                            let towards_end = load_vec(e, end + VERTEX_POSITION);
                            let towards_previous = load_vec(e, previous + VERTEX_POSITION);
                            let towards_across = load_vec(e, across_previous + VERTEX_POSITION);
                            let matrix = s + 0xb0;
                            store_vec(e, matrix, sub_ps(towards_end, origin));
                            store_vec(e, matrix + 0x10, sub_ps(towards_previous, origin));
                            store_vec(e, matrix + 0x20, sub_ps(towards_across, origin));
                            let at = typed_call!(FAMILY,0x00cd_51c0, crate::havok::link_ops::hkmatrix3::hk_matrix3_get_determinant(e, Ptr::new(matrix), Ptr::new(s + 0xe0))).addr();
                            let determinant = e.mem.u32(at);
                            let condition = fcom_ah(
                                x87_load32(e.mem.u32(DETERMINANT_LIMIT)),
                                x87_m32(determinant),
                            );
                            if condition & 0x41 == 0 {
                                continue;
                            }
                        }
                    }
                    let vector = load_vec(e, direction);
                    let squared = sum_of_three(mul_ps(vector, vector));
                    if !parity_even(fcom_ah(x87_load32(squared.to_bits()), 0.0) & 0x44) {
                        continue;
                    }
                    let root = e.call(CRT_SQRT, &args![x87_load32(squared.to_bits())]).st0;
                    let inverse = store_float(rounded(1.0 /  x87_load32(store_float(root))));
                    store_vec(e, direction, mul_ps([f32::from_bits(inverse); 4], vector));
                    let start_position = load_vec(e, start + VERTEX_POSITION);
                    let end_position = load_vec(e, end + VERTEX_POSITION);
                    let along = sub_ps(start_position, end_position);
                    let length = sum_of_three(mul_ps(along, along)).sqrt();
                    let samples_double = rounded(rounded(x87_load32(length.to_bits()) /  x87_m32(e.mem.u32(p + 4))) +
                        e.mem.f64(0x0101_1588));
                    let whole = e.call(CRT_FTOL, &args![samples_double]).i32();
                    let mut samples = whole.wrapping_add(3);
                    if samples > 0x40 {
                        samples = 0x40;
                    }
                    if samples < 0 {
                        continue;
                    }
                    let mut sample = 0i32;
                    loop {
                        let fraction = if e.mem.u8(p + 0x17) != 0 {
                            e.mem.f64(0x0101_1588)
                        } else {
                            rounded(f64::from(sample) /  f64::from(samples))
                        };
                        let fraction = f32::from_bits(store_float(fraction));
                        let ones = load_vec(e, ONES);
                        let from_start = mul_ps(sub_ps(ones, [fraction; 4]), start_position);
                        let to_end = mul_ps(end_position, [fraction; 4]);
                        let pushed = mul_ps([f32::from_bits(area_b); 4], load_vec(e, direction));
                        let moved = add_ps(add_ps(from_start, to_end), pushed);
                        store_vec(e, s + 0xa0, moved);
                        let count = e.mem.i32(p + 0x18);
                        let result = typed_call!(FAMILY,0x00e1_6e50, crate::havok::link_ops::hkgpmesh::moves_the_point_to_the_mean_of_its_steps(e, this, limit, Ptr::<()>::new(s + 0xa0), count));
                        let difference =
                            store_float(rounded(x87_load32(result.to_bits()) -  x87_m32(f0)));
                        let magnitude = x87_quiet_bits(difference) & 0x7fff_ffff;
                        let condition = fcom_ah(x87_load32(area_a), x87_load32(magnitude));
                        if condition & 0x41 == 0 {
                            let result_magnitude = x87_quiet_bits(result.to_bits()) & 0x7fff_ffff;
                            e.mem.set_u32(s + 0xa0 + 0xc, result_magnitude);
                            array_push_vec(e, o, s + 0xa0);
                        }
                        if e.mem.u8(p + 0x17) != 0 {
                            break;
                        }
                        sample += 1;
                        if sample > samples {
                            break;
                        }
                    }
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
    });
}

// Typed from 00e175b0
pub fn keeps_the_edges_whose_sample_line_hits_nothing(
    e: &mut Engine,
    this: Ptr,
    size: f32,
    out: Ptr,
) {
    let t = this.addr();
    let o = out.addr();
    let step = f32::from_bits(store_float(rounded(
        x87_load32(size.to_bits()) * e.mem.f64(0x0101_ffa0),
    )));
    e.with_stack(0x100, |e, frame| {
        let s = frame.addr();
        let samples = s + 0x20;
        let point = s + 0x30;
        let direction = s + 0x50;
        let flag = s + 0x2f;
        let flag_across = s + 0x2e;
        let shape = s + 0x70;
        e.mem.set_u32(samples, 0);
        e.mem.set_u32(samples + 4, 0);
        e.mem.set_u32(samples + 8, 0x8000_0000);
        let limit = f32::from_bits(x87_quiet_bits(size.to_bits()));
        let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
        while vertex != 0 {
            let normal = load_vec(e, vertex + 0x20);
            let position = load_vec(e, vertex + VERTEX_POSITION);
            store_vec(e, point, add_ps(mul_ps([step; 4], normal), position));
            let result = typed_call!(FAMILY,0x00e1_44d0, crate::havok::link_ops::hkgpmesh::moves_the_point_along_the_direction_by_the_clamped_distance(e, this, limit, Ptr::<()>::new(vertex + 0x20), Ptr::new(point), 2i32));
            if fcom_ah(f64::from(result), 0.0) & 0x41 != 0 {
                e.mem.set_u32(vertex + 0x44, 0xffff_ffff);
            } else {
                let magnitude = x87_quiet_bits(result.to_bits()) & 0x7fff_ffff;
                e.mem.set_u32(point + 0xc, magnitude);
                array_push_vec(e, samples, point);
                let index = e.mem.u32(samples + 4).wrapping_sub(1);
                e.mem.set_u32(vertex + 0x44, index);
            }
            vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        }
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
            if is_normalized_3(e, triangle + TRIANGLE_PLANE, flag, tolerance) {
                for k in 0..3u32 {
                    let next_slot = (9i32 >> ((2 * k) & 31)) as u32 & 3;
                    let start = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * k);
                    let end = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_slot);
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
                    if left_to_neighbour {
                        continue;
                    }
                    let plane = load_vec(e, triangle + TRIANGLE_PLANE);
                    store_vec(e, direction, plane);
                    let link = e.mem.u32(link_slot);
                    if link & 0xffff_fffc != 0 {
                        let across = link & 0xffff_fffc;
                        let across_edge = link & 3;
                        let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
                        if !is_normalized_3(e, across + TRIANGLE_PLANE, flag_across, tolerance) {
                            continue;
                        }
                        let across_plane = load_vec(e, across + TRIANGLE_PLANE);
                        let dot = sum_of_three(mul_ps(across_plane, plane));
                        let condition = fcom_ah(x87_load32(dot.to_bits()), e.mem.f64(0x010c_c5d0));
                        if condition & 0x41 == 0 {
                            continue;
                        }
                        let previous_slot = (0x12i32 >> ((2 * k) & 31)) as u32 & 3;
                        let previous = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous_slot);
                        let across_previous_slot = (0x12i32 >> ((2 * across_edge) & 31)) as u32 & 3;
                        let across_previous = e
                            .mem
                            .u32(across + TRIANGLE_VERTEX_0 + 4 * across_previous_slot);
                        let origin = load_vec(e, start + VERTEX_POSITION);
                        let towards_end = load_vec(e, end + VERTEX_POSITION);
                        let towards_previous = load_vec(e, previous + VERTEX_POSITION);
                        let towards_across = load_vec(e, across_previous + VERTEX_POSITION);
                        store_vec(e, direction, add_ps(across_plane, plane));
                        let matrix = s + 0x70;
                        store_vec(e, matrix, sub_ps(towards_end, origin));
                        store_vec(e, matrix + 0x10, sub_ps(towards_previous, origin));
                        store_vec(e, matrix + 0x20, sub_ps(towards_across, origin));
                        let at = typed_call!(FAMILY,0x00cd_51c0, crate::havok::link_ops::hkmatrix3::hk_matrix3_get_determinant(e, Ptr::new(matrix), Ptr::new(s + 0xd0))).addr();
                        let determinant = e.mem.u32(at);
                        let condition = fcom_ah(
                            x87_load32(e.mem.u32(DETERMINANT_LIMIT)),
                            x87_m32(determinant),
                        );
                        if condition & 0x41 == 0 {
                            continue;
                        }
                    }
                    let vector = load_vec(e, direction);
                    let squared = sum_of_three(mul_ps(vector, vector));
                    if !parity_even(fcom_ah(0.0, f64::from(squared)) & 0x44) {
                        continue;
                    }
                    let first = e.mem.i32(start + 0x44);
                    if first < 0 {
                        continue;
                    }
                    let second = e.mem.i32(end + 0x44);
                    if second < 0 {
                        continue;
                    }
                    let data = e.mem.u32(samples);
                    let first_point = data.wrapping_add((first as u32) << 4);
                    let second_point = data.wrapping_add((second as u32) << 4);
                    e.mem.set_u32(shape, LINE_SHAPE_VTABLE);
                    copy_vec(e, shape + 0x10, first_point);
                    copy_vec(e, shape + 0x20, second_point);
                    e.mem.set_u32(shape + 0x1c, 0x3f00_0000);
                    e.mem.set_u32(shape + 0x2c, 0x3f00_0001);
                    let hit = typed_call!(FAMILY,0x00e1_20e0, crate::havok::dispatch_ops::hkgpmesh::queries_the_tree_with_a_shape(e, this, Ptr::new(shape), 0.0f32, 1));
                    if hit == 0 {
                        array_push_vec(e, o, first_point);
                        array_push_vec(e, o, second_point);
                    }
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(samples + 4, 0);
        array_free_storage(e, allocator, samples, 16);
    });
}

// Typed from 00e17b00
pub fn joins_the_open_edges_into_loops_with_the_largest_first(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    part: u32,
) -> u32 {
    let t = this.addr();
    e.with_stack(0x10, |e, frame| {
        let list = frame.addr();
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            if part == 0xffff_ffff || e.mem.u32(triangle + TRIANGLE_INDEX) == part {
                for edge in 0..3u32 {
                    if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge) & 0xffff_fffc != 0 {
                        continue;
                    }
                    let allocator = memory_allocator(e);
                    let block = e.vcall(allocator, 4, &args![0xcu32]).u32();
                    if block != 0 {
                        e.mem.set_u32(block, 0);
                        e.mem.set_u32(block + 4, 0);
                        e.mem.set_u32(block + 8, 0x8000_0000);
                    }
                    array_push_pair(e, block, triangle, edge);
                    array_push_word(e, list, block);
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        if e.mem.u32(list + 4) == 0 {
            let allocator = memory_allocator(e);
            e.mem.set_u32(list + 4, 0);
            array_free_storage(e, allocator, list, 4);
            return 0;
        }
        let mut marker = 0i32;
        loop {
            let mut size = e.mem.i32(list + 4);
            if size > 0 {
                let mut i = 0u32;
                loop {
                    let mut j = i + 1;
                    if (j as i32) < size {
                        loop {
                            let data = e.mem.u32(list);
                            let loop_i = e.mem.u32(data + 4 * i);
                            let (start_i, end_i) = loop_ends(e, loop_i);
                            if start_i != end_i {
                                let loop_j = e.mem.u32(data + 4 * j);
                                let (start_j, end_j) = loop_ends(e, loop_j);
                                if start_j != end_j {
                                    if start_j == end_i {
                                        let size_j = e.mem.u32(loop_j + 4);
                                        let data_j = e.mem.u32(loop_j);
                                        let allocator = memory_allocator(e);
                                        typed_call!(FAMILY,0x00e2_2640, crate::havok::dispatch_ops::hkgpmesh::appends_eight_byte_elements(e, Ptr::new(loop_i), allocator, data_j, size_j as i32));
                                        let data = e.mem.u32(list);
                                        let loop_j = e.mem.u32(data + 4 * j);
                                        if loop_j != 0 {
                                            release_array_block(e, loop_j, 8);
                                        }
                                        remove_loop_entry(e, list, j);
                                        j = j.wrapping_sub(1);
                                        marker = -1;
                                    } else if start_i == end_j {
                                        let size_i = e.mem.u32(loop_i + 4);
                                        let data_i = e.mem.u32(loop_i);
                                        let allocator = memory_allocator(e);
                                        typed_call!(FAMILY,0x00e2_2640, crate::havok::dispatch_ops::hkgpmesh::appends_eight_byte_elements(e, Ptr::new(loop_j), allocator, data_i, size_i as i32));
                                        let data = e.mem.u32(list);
                                        let moved_j = e.mem.u32(data + 4 * j);
                                        let moved_i = e.mem.u32(data + 4 * i);
                                        e.mem.set_u32(data + 4 * i, moved_j);
                                        e.mem.set_u32(data + 4 * j, moved_i);
                                        let data = e.mem.u32(list);
                                        let old_i = e.mem.u32(data + 4 * j);
                                        if old_i != 0 {
                                            release_array_block(e, old_i, 8);
                                        }
                                        remove_loop_entry(e, list, j);
                                        j = j.wrapping_sub(1);
                                        marker = -1;
                                    }
                                }
                            }
                            size = e.mem.i32(list + 4);
                            j = j.wrapping_add(1);
                            if (j as i32) >= size {
                                break;
                            }
                        }
                    }
                    i += 1;
                    if (i as i32) >= size {
                        break;
                    }
                }
            }
            marker += 1;
            if marker >= 1 {
                break;
            }
        }
        let data = e.mem.u32(list);
        let mut best_index = 0u32;
        let first = e.mem.u32(data);
        let mut best = store_float(f64::from(e.call(0x00e1_53f0, &args![first]).f32()));
        let count = e.mem.i32(list + 4);
        if count > 1 {
            for index in 1..count as u32 {
                let data = e.mem.u32(list);
                let candidate = e.mem.u32(data + 4 * index);
                let area = e.call(0x00e1_53f0, &args![candidate]).f32();
                let area_bits = store_float(f64::from(area));
                let condition = fcom_ah(x87_load32(best), x87_load32(area_bits));
                if !parity_even(condition & 0x05) {
                    best = area_bits;
                    best_index = index;
                }
            }
            if best_index != 0 {
                let data = e.mem.u32(list);
                let chosen = e.mem.u32(data + 4 * best_index);
                let front = e.mem.u32(data);
                e.mem.set_u32(data, chosen);
                e.mem.set_u32(data + 4 * best_index, front);
            }
        }
        let count = e.mem.i32(list + 4);
        let words = e.mem.u32(list);
        let allocator = memory_allocator(e);
        typed_call!(FAMILY,0x00e2_29f0, crate::havok::dispatch_ops::hkgpmesh::appends_words(e, out, allocator, words, count));
        let result = e.mem.u32(list + 4);
        let allocator = memory_allocator(e);
        e.mem.set_u32(list + 4, 0);
        array_free_storage(e, allocator, list, 4);
        result
    })
}

// Typed from 00e17f40
pub fn collapses_flat_edges_of_a_closed_mesh(e: &mut Engine, this: Ptr, limits: Ptr) {
    let t = this.addr();
    let l = limits.addr();
    e.with_stack(0x200, |e, frame| {
        let s = frame.addr();
        let first_fan = s;
        let first_buffer = s + 0x10;
        let second_fan = s + 0x90;
        let second_buffer = s + 0xa0;
        let planes = (s + 0x120, s + 0x130);
        let planes_across = (s + 0x140, s + 0x150);
        loop {
            let mut changed = false;
            let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
            while triangle != 0 {
                let mut next_triangle = e.mem.u32(triangle);
                for k in 0..3u32 {
                    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * k);
                    let across_edge = link & 3;
                    let across = link & 0xffff_fffc;
                    if across == 0 {
                        continue;
                    }
                    let mut state = CollapseState {
                        smallest_dot: 0x3f80_0000,
                        area_before: 0,
                        area_after: 0,
                    };
                    let target_vertex =
                        e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(k));
                    let target = load_vec(e, target_vertex + VERTEX_POSITION);
                    let mut current = triangle;
                    let mut current_edge = k;
                    loop {
                        collapse_step(e, this, current, current_edge, target, planes, &mut state);
                        let link = e
                            .mem
                            .u32(current + TRIANGLE_LINK_0 + 4 * previous_corner(current_edge));
                        current_edge = link & 3;
                        current = link & 0xffff_fffc;
                        if current == 0 {
                            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * k);
                            let mut slot = next_corner(link & 3);
                            let mut other = link & 0xffff_fffc;
                            while other != 0 {
                                collapse_step(
                                    e,
                                    this,
                                    other,
                                    slot,
                                    target,
                                    planes_across,
                                    &mut state,
                                );
                                let link = e.mem.u32(other + TRIANGLE_LINK_0 + 4 * slot);
                                slot = next_corner(link & 3);
                                other = link & 0xffff_fffc;
                            }
                            break;
                        }
                        if current.wrapping_add(current_edge) == k.wrapping_add(triangle) {
                            break;
                        }
                    }
                    let condition =
                        fcom_ah(x87_load32(e.mem.u32(l)), x87_load32(state.smallest_dot));
                    if parity_even(condition & 0x41) {
                        continue;
                    }
                    let difference = store_float(rounded(x87_load32(state.area_before) -
                        x87_m32(state.area_after)));
                    let magnitude = x87_quiet_bits(difference) & 0x7fff_ffff;
                    let condition = fcom_ah(x87_load32(e.mem.u32(l + 4)), x87_load32(magnitude));
                    if condition & 0x01 != 0 {
                        continue;
                    }
                    e.mem.set_u32(first_fan, first_buffer);
                    e.mem.set_u32(first_fan + 4, 0);
                    e.mem.set_u32(first_fan + 8, 0x8000_0010);
                    collect_fan(e, first_fan, triangle, k);
                    let first_size = e.mem.i32(first_fan + 4);
                    let mut open = false;
                    for index in 0..first_size.max(0) as u32 {
                        let data = e.mem.u32(first_fan);
                        let edge = e.mem.u32(data + 8 * index + 4);
                        let owner = e.mem.u32(data + 8 * index);
                        if e.mem.u32(owner + TRIANGLE_LINK_0 + 4 * edge) & 0xffff_fffc == 0
                            || e.mem.u32(owner + TRIANGLE_LINK_0 + 4 * next_corner(edge))
                                & 0xffff_fffc
                                == 0
                        {
                            open = true;
                            break;
                        }
                    }
                    if open {
                        reset_local_pairs(e, first_fan);
                        continue;
                    }
                    e.mem.set_u32(second_fan, second_buffer);
                    e.mem.set_u32(second_fan + 4, 0);
                    e.mem.set_u32(second_fan + 8, 0x8000_0010);
                    collect_fan(e, second_fan, across, across_edge);
                    for fan in [first_fan, second_fan] {
                        let size = e.mem.i32(fan + 4);
                        for index in 0..size.max(0) as u32 {
                            let data = e.mem.u32(fan);
                            let edge = e.mem.u32(data + 8 * index + 4);
                            let owner = e.mem.u32(data + 8 * index);
                            let vertex =
                                e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
                            e.mem.set_u32(vertex + 0x44, 0);
                        }
                    }
                    add_to_end_vertices(e, first_fan, 1);
                    add_to_end_vertices(e, second_fan, 2);
                    let mut shared = 0;
                    let size = e.mem.i32(first_fan + 4);
                    for index in 0..size.max(0) as u32 {
                        let data = e.mem.u32(first_fan);
                        let edge = e.mem.u32(data + 8 * index + 4);
                        let owner = e.mem.u32(data + 8 * index);
                        let vertex = e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
                        if e.mem.u32(vertex + 0x44) == 3 {
                            shared += 1;
                        }
                    }
                    if shared != 2 {
                        reset_local_pairs(e, second_fan);
                        reset_local_pairs(e, first_fan);
                        continue;
                    }
                    if next_triangle == triangle || next_triangle == across {
                        let moved = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * next_corner(k));
                        next_triangle = moved & 0xffff_fffc;
                    }
                    typed_call!(FAMILY,0x00e1_5ab0, crate::havok::link_ops::hkgpmesh::collapses_an_edge_and_removes_the_two_triangles(e, this, triangle, k, 0));
                    changed = true;
                    reset_local_pairs(e, second_fan);
                    reset_local_pairs(e, first_fan);
                    break;
                }
                triangle = next_triangle;
            }
            if !changed {
                break;
            }
        }
        e.call(0x00e1_4a90, &args![this]).u32();
        typed_call!(FAMILY,0x00e1_14c0, crate::havok::dispatch_ops::hkgpmesh::deletes_the_convex_hull_and_clears_the_field(e, this));
        typed_call!(FAMILY,0x00e1_1da0, crate::havok::dispatch_ops::hkgpmesh::stores_a_word_in_every_vertex(e, this, u32::MAX));
    });
}

// Typed from 00e191a0
pub fn splits_an_edge_at_a_new_vertex(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    first: u32,
    second: u32,
    position: Ptr,
    flag: u32,
) -> Ptr {
    let vertex = new_vertex_with_position(e, this, position);
    e.call(0x00e1_8ed0, &args![this, out, first, second, vertex, flag]);
    out
}

// Typed from 00e19200
pub fn splits_a_triangle_into_three(
    e: &mut Engine,
    this: Ptr,
    triangle: u32,
    position: Ptr,
    _unused_3: u32,
) -> u32 {
    let vertex = new_vertex_with_position(e, this, position);
    let pool = Ptr::<()>::new(this.addr() + MESH_TRIANGLE_POOL);
    let first_copy = e.call(0x00e2_41a0, &args![pool, triangle]).u32();
    let second_copy = e.call(0x00e2_41a0, &args![pool, triangle]).u32();
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_0, vertex);
    e.mem.set_u32(first_copy + TRIANGLE_VERTEX_1, vertex);
    e.mem.set_u32(second_copy + TRIANGLE_VERTEX_2, vertex);
    let link = e.mem.u32(triangle + 0x1c);
    let slot = link & 3;
    let neighbour = link & 0xffff_fffc;
    e.mem
        .set_u32(first_copy + 0x1c, neighbour.wrapping_add(slot));
    if neighbour != 0 {
        e.mem
            .set_u32(neighbour + 0x14 + 4 * slot, first_copy.wrapping_add(2));
    }
    let link = e.mem.u32(triangle + 0x14);
    let slot = link & 3;
    let neighbour = link & 0xffff_fffc;
    e.mem
        .set_u32(second_copy + 0x14, slot.wrapping_add(neighbour));
    if neighbour != 0 {
        e.mem.set_u32(neighbour + 0x14 + 4 * slot, second_copy);
    }
    e.mem.set_u32(triangle + 0x14, second_copy.wrapping_add(1));
    e.mem.set_u32(second_copy + 0x18, triangle);
    e.mem
        .set_u32(first_copy + 0x14, second_copy.wrapping_add(2));
    e.mem.set_u32(second_copy + 0x1c, first_copy);
    e.mem.set_u32(first_copy + 0x18, triangle.wrapping_add(2));
    e.mem.set_u32(triangle + 0x1c, first_copy.wrapping_add(1));
    second_copy
}

// Typed from 00e19cf0
pub fn adds_a_triangle_with_its_plane(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) -> u32 {
    let triangle = e.with_stack(0x50, |e, source| {
        // The source is uninitialised stack in the exe (zero here).
        e.call(
            0x00e2_41a0,
            &args![Ptr::<()>::new(this.addr() + MESH_TRIANGLE_POOL), source],
        )
        .u32()
    });
    e.mem.set_u32(triangle + TRIANGLE_INDEX, 0xffff_ffff);
    e.mem.set_u32(triangle + TRIANGLE_LINK_0, 0);
    e.mem.set_u32(triangle + TRIANGLE_LINK_0 + 4, 0);
    e.mem.set_u32(triangle + TRIANGLE_LINK_0 + 8, 0);
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_2, c);
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_1, b);
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_0, a);
    e.call(
        0x00e1_1710,
        &args![
            this,
            Ptr::<()>::new(a + VERTEX_POSITION),
            Ptr::<()>::new(b + VERTEX_POSITION),
            Ptr::<()>::new(c + VERTEX_POSITION),
            Ptr::<()>::new(triangle + TRIANGLE_PLANE),
            1,
        ],
    )
    .u8();
    triangle
}

// Typed from 00e22a50
pub fn sorts_the_triangles_by_decreasing_area(
    e: &mut Engine,
    array: u32,
    low: i32,
    high: i32,
    fourth_word: u32,
) {
    visit_sorts_the_triangles_by_decreasing_area(e, array, low, high, fourth_word)
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_sorts_the_triangles_by_decreasing_area(
    e: &mut Engine,
    array: u32,
    low: i32,
    high: i32,
    fourth_word: u32,
) {
    let (mut low, high) = (low, high);
    let at = |index: i32| array.wrapping_add((index as u32).wrapping_mul(4));
    loop {
        let pivot = e.mem.u32(at(low.wrapping_add(high) >> 1));
        let mut left = low;
        let mut right = high;
        loop {
            let pivot_area = triangle_cross_length(e, pivot);
            loop {
                let element = e.mem.u32(at(left));
                let area = triangle_cross_length(e, element);
                let condition =
                    fcom_ah(x87_load32(pivot_area.to_bits()), x87_load32(area.to_bits()));
                if parity_even(condition & 0x05) {
                    break;
                }
                left += 1;
            }
            let pivot_area = triangle_cross_length(e, pivot);
            loop {
                let element = e.mem.u32(at(right));
                let area = triangle_cross_length(e, element);
                let condition =
                    fcom_ah(x87_load32(area.to_bits()), x87_load32(pivot_area.to_bits()));
                if parity_even(condition & 0x05) {
                    break;
                }
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                let from_left = e.mem.u32(at(left));
                let from_right = e.mem.u32(at(right));
                e.mem.set_u32(at(right), from_left);
                e.mem.set_u32(at(left), from_right);
            }
            right -= 1;
            left += 1;
            if left > right {
                break;
            }
        }
        if low < right {
            visit_sorts_the_triangles_by_decreasing_area(e, array, low, right, fourth_word);
        }
        if left < high {
            low = left;
        } else {
            return;
        }
    }
}

// Typed from 00e23df0
pub fn finds_the_corner_of_a_vertex(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    triangle: u32,
    corner: u32,
    vertex: u32,
) -> Ptr {
    let t = this.addr();
    let (result_triangle, result_corner) = if e.mem.u32(triangle + 8 + 4 * corner) == vertex {
        (triangle, corner)
    } else {
        let y = e.mem.i32(vertex + 0xc);
        let x = e.mem.i32(vertex + 8);
        match locate_walk(e, t, (triangle, corner), x, y) {
            Some(found) => match found.case {
                0 | 1 | 5 => (found.triangle, found.corner),
                2 | 3 => (found.triangle, found.next),
                4 | 6 => (found.triangle, found.previous),
                _ => {
                    let (low, high) = locate_zero_pair(e);
                    (low, high)
                }
            },
            None => {
                cycle_assertion(e, 0x00e2_4064);
                let (low, high) = locate_zero_pair(e);
                (low, high)
            }
        }
    };
    e.mem.set_u32(out.addr() + 4, result_corner);
    e.mem.set_u32(out.addr(), result_triangle);
    out
}

// Typed from 00e24200
pub fn locates_a_grid_point_in_the_triangulation(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    x: i32,
    y: i32,
) -> Ptr {
    let t = this.addr();
    let cell = (y >> 11).wrapping_shl(4).wrapping_add(x >> 11) as u32;
    let mut hint = e
        .mem
        .u32(t.wrapping_add(cell.wrapping_mul(4)).wrapping_add(0x25c));
    if hint == 0 {
        hint = e.mem.u32(t + 0x34);
    }
    match locate_walk(e, t, (hint, 0), x, y) {
        Some(found) => {
            let (kind, corner) = match found.case {
                0 => (0, found.corner),
                1 => (1, found.corner),
                2 => (1, found.next),
                3 => (2, found.next),
                4 => (1, found.previous),
                5 => (2, found.corner),
                6 => (2, found.previous),
                _ => {
                    // All three orientations zero: a degenerate triangle.
                    let (low, high) = locate_zero_pair(e);
                    e.mem.set_u32(out.addr(), 3);
                    e.mem.set_u32(out.addr() + 4, low);
                    e.mem.set_u32(out.addr() + 8, high);
                    return out;
                }
            };
            e.mem.set_u32(out.addr(), kind);
            e.mem.set_u32(out.addr() + 4, found.triangle);
            e.mem.set_u32(out.addr() + 8, corner);
        }
        None => {
            cycle_assertion(e, 0x00e2_448b);
            let (low, high) = locate_zero_pair(e);
            e.mem.set_u32(out.addr(), 4);
            e.mem.set_u32(out.addr() + 4, low);
            e.mem.set_u32(out.addr() + 8, high);
        }
    }
    out
}

// Typed from 00e24650
pub fn turns_around_a_vertex_to_the_edge_towards_another(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    triangle: u32,
    corner: u32,
    first: u32,
    second: u32,
) {
    let (mut found_triangle, mut found_corner) = e.with_stack(8, |e, local| {
        typed_call!(
            FAMILY,
            0x00e2_3df0,
            crate::havok::link_ops::hkgpmesh::finds_the_corner_of_a_vertex(
                e, this, local, triangle, corner, first
            )
        )
        .cast::<()>();
        (e.mem.u32(local.addr()), e.mem.u32(local.addr() + 4))
    });
    let next_vertex =
        |e: &Engine, triangle: u32, corner: u32| e.mem.u32(triangle + 8 + 4 * next_corner(corner));
    if next_vertex(e, found_triangle, found_corner) != second {
        let vertex = e.mem.u32(found_triangle + 8 + 4 * found_corner);
        let x = e.mem.u32(vertex + 8);
        let on_border = x == 0 || x == 0x7fff || {
            let y = e.mem.u32(vertex + 0xc);
            y == 0 || y == 0x7fff
        };
        if on_border {
            while e
                .mem
                .u32(found_triangle + TRIANGLE_LINK_0 + 4 * found_corner)
                & 0xffff_fffc
                != 0
            {
                let link = e
                    .mem
                    .u32(found_triangle + TRIANGLE_LINK_0 + 4 * found_corner);
                found_triangle = link & 0xffff_fffc;
                found_corner = next_corner(link & 3);
            }
        }
        while next_vertex(e, found_triangle, found_corner) != second {
            let link = e
                .mem
                .u32(found_triangle + TRIANGLE_LINK_0 + 4 * previous_corner(found_corner));
            found_corner = link & 3;
            found_triangle = link & 0xffff_fffc;
        }
    }
    e.mem.set_u32(out.addr() + 4, found_corner);
    e.mem.set_u32(out.addr(), found_triangle);
}

// Typed from 00e24aa0
pub fn finds_the_edge_between_two_grid_points(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
) -> Ptr {
    e.with_stack(0x18, |e, frame| {
        let first = frame.addr();
        let second = frame.addr() + 0xc;
        typed_call!(
            FAMILY,
            0x00e2_4200,
            crate::havok::link_ops::hkgpmesh::locates_a_grid_point_in_the_triangulation(
                e,
                this,
                Ptr::new(first),
                x1,
                y1
            )
        )
        .cast::<()>();
        typed_call!(
            FAMILY,
            0x00e2_4200,
            crate::havok::link_ops::hkgpmesh::locates_a_grid_point_in_the_triangulation(
                e,
                this,
                Ptr::new(second),
                x2,
                y2
            )
        )
        .cast::<()>();
        if e.mem.u32(first) == 2 && e.mem.u32(second) == 2 {
            let second_vertex = {
                let triangle = e.mem.u32(second + 4);
                let corner = e.mem.u32(second + 8);
                e.mem.u32(triangle + 8 + 4 * corner)
            };
            let triangle = e.mem.u32(first + 4);
            let corner = e.mem.u32(first + 8);
            let first_vertex = e.mem.u32(triangle + 8 + 4 * corner);
            typed_call!(
                FAMILY,
                0x00e2_4650,
                crate::havok::link_ops::hkgpmesh::turns_around_a_vertex_to_the_edge_towards_another(
                    e,
                    this,
                    out,
                    triangle,
                    corner,
                    first_vertex,
                    second_vertex
                )
            );
        } else {
            let (low, high) = locate_zero_pair(e);
            e.mem.set_u32(out.addr(), low);
            e.mem.set_u32(out.addr() + 4, high);
        }
    });
    out
}

// Typed from 00e24b70
pub fn labels_the_regions_between_marked_edges(e: &mut Engine, this: Ptr) -> i32 {
    let t = this.addr();
    let mut triangle = e.mem.u32(t + 0x34);
    while triangle != 0 {
        let flags = e.mem.u16(triangle + 0x20);
        e.mem.set_u16(triangle + 0x20, flags | 0xfff0);
        triangle = e.mem.u32(triangle);
    }
    e.with_stack(0x230, |e, frame| {
        let out = frame.addr();
        let local_queue = frame.addr() + 0x10;
        let buffer = frame.addr() + 0x1c;
        e.mem.set_u32(local_queue, buffer);
        e.mem.set_u32(local_queue + 4, 0);
        e.mem.set_u32(local_queue + 8, 0x8000_0040);
        typed_call!(
            FAMILY,
            0x00e2_4200,
            crate::havok::link_ops::hkgpmesh::locates_a_grid_point_in_the_triangulation(
                e,
                this,
                Ptr::new(out),
                0i32,
                0i32
            )
        )
        .cast::<()>();
        let start_triangle = e.mem.u32(out + 4);
        let start_corner = e.mem.u32(out + 8);
        array_push_pair(e, local_queue, start_triangle, start_corner);
        let mut current = local_queue;
        let mut other = t + 0x40;
        let mut label = -1i32;
        loop {
            label += 1;
            e.mem.set_u32(other + 4, 0);
            loop {
                let size = e.mem.i32(current + 4);
                let data = e.mem.u32(current);
                let triangle = e.mem.u32(
                    data.wrapping_add((size as u32).wrapping_mul(8))
                        .wrapping_sub(8),
                );
                e.mem.set_i32(current + 4, size.wrapping_sub(1));
                let flags = e.mem.u16(triangle + 0x20);
                if flags & 0xfff0 == 0xfff0 {
                    let labelled = u32::from(flags & 0xf) | ((label as u32) << 4);
                    e.mem.set_u16(
                        triangle + 0x20,
                        u16::from_le_bytes([labelled.to_le_bytes()[0], labelled.to_le_bytes()[1]]),
                    );
                    for slot in 0..3u32 {
                        let link = e.mem.u32(triangle + 0x14 + 4 * slot);
                        let edge = link & 3;
                        let neighbour = link & 0xffff_fffc;
                        if neighbour == 0 || e.mem.u16(neighbour + 0x20) & 0xfff0 != 0xfff0 {
                            continue;
                        }
                        let start = e.mem.u32(neighbour + 8 + 4 * edge);
                        let end = e.mem.u32(neighbour + 8 + 4 * next_corner(edge));
                        let (start_x, end_x) = (e.mem.i32(start + 8), e.mem.i32(end + 8));
                        let own_side = start_x < end_x
                            || (start_x == end_x && e.mem.i32(start + 0xc) <= e.mem.i32(end + 0xc));
                        let (mut chosen, mut chosen_edge) = (neighbour, edge);
                        if !own_side {
                            let back = e.mem.u32(neighbour + 0x14 + 4 * edge);
                            if back & 0xffff_fffc != 0 {
                                chosen = back & 0xffff_fffc;
                                chosen_edge = back & 3;
                            }
                        }
                        let marked = u32::from(e.mem.u16(chosen + 0x20))
                            & 7
                            & 1u32.wrapping_shl(chosen_edge);
                        if marked.to_le_bytes()[0] != 0 {
                            array_push_pair(e, other, neighbour, edge);
                        } else {
                            array_push_pair(e, current, neighbour, edge);
                        }
                    }
                }
                if e.mem.i32(current + 4) <= 0 {
                    break;
                }
            }
            if e.mem.i32(other + 4) <= 0 {
                break;
            }
            std::mem::swap(&mut current, &mut other);
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(local_queue + 4, 0);
        array_free_storage(e, allocator, local_queue, 8);
        label + 1
    })
}

// Typed from 00e24fa0
pub fn flips_edges_until_the_triangulation_is_stable(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    loop {
        let mut changed = false;
        let mut triangle = e.mem.u32(t + 0x34);
        if triangle == 0 {
            return;
        }
        while triangle != 0 {
            for corner in 0..3u32 {
                if flip_edge_if_needed(e, triangle, corner) {
                    changed = true;
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        if !changed {
            return;
        }
    }
}

// Typed from 00e25570
pub fn flips_the_edges_of_the_queue(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    loop {
        let size = e.mem.i32(t + 0x44);
        let data = e.mem.u32(t + 0x40);
        let pair = data
            .wrapping_add((size as u32).wrapping_mul(8))
            .wrapping_sub(8);
        let triangle = e.mem.u32(pair);
        let corner = e.mem.u32(pair + 4);
        e.mem.set_i32(t + 0x44, size.wrapping_sub(1));
        if flip_edge_if_needed(e, triangle, corner) {
            let previous = previous_corner(corner);
            array_push_pair(e, t + 0x40, triangle, next_corner(previous));
            let across = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
            array_push_pair(
                e,
                t + 0x40,
                across & 0xffff_fffc,
                previous_corner(across & 3),
            );
        }
        if e.mem.i32(t + 0x44) <= 0 {
            break;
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

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
