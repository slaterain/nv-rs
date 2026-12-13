use super::load_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn scalar_deleting_with_operator_delete(e: &mut Engine, this: Ptr, flags: u8, vtable: u32) -> Ptr {
    e.mem.set_u32(this.addr(), vtable);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
const OPERATOR_DELETE: u32 = 0x0040_1030;
const MESH_EDGE_TOLERANCE: u32 = 0x104;
const MESH_NORMAL_TOLERANCE: u32 = 0x108;
type Vec4 = [f32; 4];
const ZERO_LANES: u32 = 0x010c_7160;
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
fn shuffle_c9(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn shuffle_d2(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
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
const MESH_TRIANGLE_HEAD: u32 = 0x2c;
const TRIANGLE_PLANE: u32 = 0x20;
const ZERO_VECTOR: u32 = 0x0126_7e30;
fn copy_vec(e: &mut Engine, destination: u32, source: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(source + 4 * lane);
        e.mem.set_u32(destination + 4 * lane, word);
    }
}
const MESH_VERTEX_HEAD: u32 = 0x14;
const VERTEX_POSITION: u32 = 0x10;
const CALC_AABB: u32 = 0x00cb_eb70;
const QUERY_AABB: u32 = 0x00d1_d570;
const MESH_VERTEX_COUNT: u32 = 0x18;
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
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const HK_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const HK_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const HK_MAP_INSERT: u32 = 0x00cb_1870;
const HK_MAP_NO_EFFECT: u32 = 0x00a2_9680;
const HK_MAP_RESERVE: u32 = 0x00cb_1fe0;
const MESH_TRIANGLE_COUNT: u32 = 0x30;
const TRIANGLE_VERTEX_0: u32 = 0x08;
fn hk_map_init(e: &mut Engine, map: u32) {
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
}
const TRIANGLE_LINK_0: u32 = 0x14;
const TRIANGLE_INDEX: u32 = 0x30;
fn array_free_storage(e: &mut Engine, allocator: u32, array: u32, element_bytes: u32) {
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_bytes);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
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
const CRT_SQRT: u32 = 0x00ec_6040;
const MESH_DIRTY_FLAG: u32 = 0x101;
const TRIANGLE_VERTEX_1: u32 = 0x0c;
const TRIANGLE_VERTEX_2: u32 = 0x10;
fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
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
fn copy_location_record(e: &mut Engine, destination: u32, source: u32) {
    for offset in [0u32, 0x10, 0x20, 0x30] {
        copy_vec(e, destination + offset, source + offset);
    }
    let distance = x87_quiet_bits(e.mem.u32(source + 0x40));
    e.mem.set_u32(destination + 0x40, distance);
    let flag = e.mem.u8(source + 0x44);
    e.mem.set_u8(destination + 0x44, flag);
    for offset in [0x48u32, 0x4c, 0x50] {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(destination + offset, word);
    }
}
fn differs_from_zero(value: f32) -> bool {
    parity_even(fcom_ah(0.0, f64::from(value)) & 0x44)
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
const MESH_CONVEX_HULL: u32 = 0xe4;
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
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
const ELEMENT_PREVIOUS: u32 = 4;
const MESH_VERTEX_POOL: u32 = 0x08;
const POOL_COUNT: u32 = 0x10;
const POOL_HEAD: u32 = 0x0c;
const STRING_BUFFER_APPEND_INT: u32 = 0x00cc_0280;
const THIRD: u32 = 0x0106_c2e0;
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
const MESH_PROBLEM_FLAG: u32 = 0x100;
const MESH_TRIANGLE_POOL: u32 = 0x20;
const CALC_AABB_OF_POINTERS: u32 = 0x00cb_ebf0;
const NORMALIZED_TOLERANCE: u32 = 0x0101_41cc;
const TREE_BUILD: u32 = 0x00d9_d650;
const TREE_CLEAR: u32 = 0x00d9_be30;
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
fn is_normalized_3(e: &mut Engine, vector: u32, flag: u32, tolerance: u32) -> bool {
    let at = e
        .call(IS_NORMALIZED_3, &args![vector, flag, tolerance])
        .u32();
    e.mem.u8(at) != 0
}
const IS_NORMALIZED_3: u32 = 0x00c7_f520;
const COLLECTOR_VTABLE_AFTER: u32 = 0x010c_d664;
const ONES: u32 = 0x010e_c7f0;
const SPLIT_TOLERANCE: u32 = 0x0107_18c0;
const TRIANGLES_INTERSECT: u32 = 0x00de_ab10;
fn array_push_triangle(e: &mut Engine, array: u32, source: u32) {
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
                0x30u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let destination = size
        .wrapping_mul(3)
        .wrapping_shl(4)
        .wrapping_add(e.mem.u32(array));
    if destination != 0 {
        for word in 0..12u32 {
            let value = e.mem.u32(source + 4 * word);
            e.mem.set_u32(destination + 4 * word, value);
        }
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn corner_distances(plane: Vec4, corners: [Vec4; 3], epsilon: f32, zero: f32) -> [f32; 3] {
    let width = plane[3];
    corners.map(|corner| {
        let product = mul_ps(plane, corner);
        let distance = (product[2] + width) + (product[1] + product[0]);
        let magnitude = x87_quiet_bits(distance.to_bits()) & 0x7fff_ffff;
        let condition = fcom_ah(f64::from(x87_quiet(epsilon)), x87_load32(magnitude));
        if condition & 0x01 == 0 {
            zero
        } else {
            distance
        }
    })
}
fn push_new_triangle(e: &mut Engine, array: u32, scratch: u32, corners: [Vec4; 3]) {
    for (slot, corner) in corners.into_iter().enumerate() {
        store_vec(
            e,
            scratch + 0x10 * u32::try_from(slot).expect("index fits in a game word"),
            corner,
        );
    }
    array_push_triangle(e, array, scratch);
}
fn array_clear_and_deallocate(e: &mut Engine, array: u32, element_bytes: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    array_free_storage_with_capacity(e, allocator, array, capacity, element_bytes);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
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
fn next_corner(k: u32) -> u32 {
    (9i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}
fn previous_corner(k: u32) -> u32 {
    (0x12i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}
const DETERMINANT_LIMIT: u32 = 0x0104_da4c;
const POINT_TO_LINE_DISTANCE: u32 = 0x00de_94b0;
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
fn squared_distance(a: Vec4, b: Vec4) -> f32 {
    let difference = sub_ps(a, b);
    sum_of_three(mul_ps(difference, difference))
}
const MESH_SOURCE_FILE: u32 = 0x010e_aeb4;
const MINIMUM_CROSS_LENGTH: u32 = 0x0103_2980;
const QUERY_TREE_COLLISION: u32 = 0x00d1_d5a0;
const SPLIT_PARTS_MESSAGE: u32 = 0x010e_b080;
fn corner_position(e: &Engine, triangle: u32, slot: u32) -> Vec4 {
    let vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
    load_vec(e, vertex + VERTEX_POSITION)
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
const NODE_MANAGER_DESTRUCTOR: u32 = 0x00d9_c010;
const PRISM_POLICY_VTABLE: u32 = 0x010e_ae98;
const QUERY_TREE_COLLISION_POINTERS: u32 = 0x00d1_d890;
const TREE_CONSTRUCTOR: u32 = 0x00d9_c110;
const TREE_VTABLE_AFTER: u32 = 0x010d_40a4;
fn offset_prism_points(e: &mut Engine, triangle: u32, points: u32) {
    for corner in 0..3u32 {
        let vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
        let first = points + 0x20 * corner;
        copy_vec(e, first, vertex + VERTEX_POSITION);
        e.mem.set_u32(first + 12, 0x3f00_0000 + 2 * corner);
        let second = first + 0x10;
        let position = load_vec(e, vertex + VERTEX_POSITION);
        let depth = [e.mem.f32(vertex + 0x38); 4];
        let normal = load_vec(e, vertex + 0x20);
        store_vec(e, second, add_ps(mul_ps(depth, normal), position));
        e.mem.set_u32(second + 12, 0x3f00_0001 + 2 * corner);
    }
}
const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
fn scalar_deleting_with_router(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
    vtable: u32,
    size: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), vtable);
    if flags & 1 != 0 {
        let allocator = memory_allocator(e);
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
const CHECK_POINT_INSIDE_TRIANGLE: u32 = 0x00de_a6b0;
const GSK_CLOSEST_POINT: u32 = 0x00e4_c730;
const LARGEST_FLOAT: u32 = 0x0104_da48;
const OVERLAP_QUERY_COUNTER: u32 = 0x0126_ec00;
const SMALLEST_FLOAT: u32 = 0x0104_e148;
const HK_MAP_FIND_KEY: u32 = 0x00cb_18f0;
fn finish_local_hk_map(e: &mut Engine, map: u32) {
    let allocator = memory_allocator(e);
    e.call(HK_MAP_CLEAR_AND_DEALLOCATE, &args![map, allocator]);
    e.call(HK_MAP_NO_EFFECT, &args![map]);
}
fn local_hk_map(e: &mut Engine, map: u32) {
    hk_map_init(e, map);
    let allocator = memory_allocator(e);
    e.call(HK_MAP_RESERVE, &args![map, allocator, 0u32]);
}
// Typed from 00d1ba90
pub fn hkgp_mesh_prism_policy_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    scalar_deleting_with_operator_delete(e, this, flags, 0x010c_d658)
}

// Typed from 00d1bab0
pub fn hkgp_mesh_internals_triangle_overlap_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    scalar_deleting_with_operator_delete(e, this, flags, 0x010c_d664)
}

// Typed from 00e11480
pub fn hkgp_mesh_iconvex_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    scalar_deleting_with_operator_delete(e, this, flags, 0x010e_acf4)
}

// Typed from 00e11710
pub fn mesh_set_plane(
    e: &mut Engine,
    this: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    out: Ptr,
    check: u8,
) -> u8 {
    let checking = check != 0;
    let tolerance = f64::from(x87_quiet(e.mem.f32(this.addr() + MESH_EDGE_TOLERANCE)));
    let pa = load_vec(e, a.addr());
    let pb = load_vec(e, b.addr());
    let mut ok = 1u8;
    let edge_b = sub_ps(pb, pa);
    if checking {
        let squared = sum_of_three(mul_ps(edge_b, edge_b));
        let condition = fcom_ah(f64::from(squared), tolerance);
        if !parity_even(condition & 0x41) {
            e.call(0x00e1_1500, &args![this, a.addr(), b.addr()]);
            ok = 0;
        }
    }
    let pc = load_vec(e, c.addr());
    let edge_c = sub_ps(pc, pa);
    if checking {
        let squared = sum_of_three(mul_ps(edge_c, edge_c));
        let condition = fcom_ah(f64::from(squared), tolerance);
        if !parity_even(condition & 0x41) {
            e.call(0x00e1_1500, &args![this, a.addr(), c.addr()]);
            ok = 0;
        }
    }
    let pb = load_vec(e, b.addr());
    let pc = load_vec(e, c.addr());
    let edge_bc = sub_ps(pc, pb);
    if checking {
        let squared = sum_of_three(mul_ps(edge_bc, edge_bc));
        let condition = fcom_ah(f64::from(squared), tolerance);
        if !parity_even(condition & 0x41) {
            e.call(0x00e1_1500, &args![this, c.addr(), b.addr()]);
            ok = 0;
        }
    }
    // SHUFPS 0xc9 gives lanes (1, 2, 0, 3) and 0xd2 gives (2, 0, 1, 3).
    let shuffle_c9 = |v: Vec4| [v[1], v[2], v[0], v[3]];
    let shuffle_d2 = |v: Vec4| [v[2], v[0], v[1], v[3]];
    let positive = mul_ps(shuffle_c9(edge_c), shuffle_d2(edge_b));
    let negative = mul_ps(shuffle_d2(edge_c), shuffle_c9(edge_b));
    let normal = sub_ps(negative, positive);
    store_vec(e, out.addr(), normal);
    let length = sum_of_three(mul_ps(normal, normal)).sqrt();
    // FLD length; FST [out + 0xc]: the store quiets a signalling NaN.
    let stored_length = x87_quiet(length);
    e.mem.set_f32(out.addr() + 0xc, stored_length);
    if checking {
        let normal_tolerance = f64::from(x87_quiet(e.mem.f32(this.addr() + MESH_NORMAL_TOLERANCE)));
        let condition = fcom_ah(normal_tolerance, f64::from(stored_length));
        if condition & 0x41 == 0 {
            e.call(0x00e1_14f0, &args![this, a.addr(), b.addr(), c.addr()]);
            ok = 0;
        }
    }
    let length = x87_quiet(e.mem.f32(out.addr() + 0xc));
    let reciprocal = f32::from_bits(store_float(rounded(1.0 / f64::from(length))));
    let normal = load_vec(e, out.addr());
    let scaled = mul_ps([reciprocal; 4], normal);
    store_vec(e, out.addr(), scaled);
    let along = mul_ps(load_vec(e, a.addr()), scaled);
    let offset = e.mem.f32(ZERO_LANES) - sum_of_three(along);
    e.mem.set_f32(out.addr() + 0xc, x87_quiet(offset));
    ok
}

// Typed from 00e11a60
pub fn mesh_update_plane_equations(e: &mut Engine, this: Ptr) {
    let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        copy_vec(e, triangle + TRIANGLE_PLANE, ZERO_VECTOR);
        typed_call!(
            FAMILY,
            0x00e1_1910,
            crate::havok::link_ops::hkgpmesh::stores_the_plane_only_when_it_succeeds(
                e,
                this,
                Ptr::new(triangle)
            )
        );
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
}

// Typed from 00e11a90
pub fn mesh_apply_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    let mut vertex = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    while vertex != 0 {
        e.with_stack(0x10, |e, local| {
            copy_vec(e, local.addr(), vertex + VERTEX_POSITION);
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(vertex + VERTEX_POSITION),
                    transform,
                    local
                )
            );
        });
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
    typed_call!(
        FAMILY,
        0x00e1_1a60,
        crate::havok::scene_ops::hkgpmesh::mesh_update_plane_equations(e, this)
    );
    typed_call!(
        FAMILY,
        0x00e1_14c0,
        crate::havok::dispatch_ops::hkgpmesh::deletes_the_convex_hull_and_clears_the_field(e, this)
    );
}

// Typed from 00e11b00
pub fn mesh_apply_scale(e: &mut Engine, this: Ptr, scale: Ptr) {
    let mut vertex = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    while vertex != 0 {
        let position = load_vec(e, vertex + VERTEX_POSITION);
        let factor = load_vec(e, scale.addr());
        store_vec(e, vertex + VERTEX_POSITION, mul_ps(position, factor));
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
    typed_call!(
        FAMILY,
        0x00e1_1a60,
        crate::havok::scene_ops::hkgpmesh::mesh_update_plane_equations(e, this)
    );
    typed_call!(
        FAMILY,
        0x00e1_14c0,
        crate::havok::dispatch_ops::hkgpmesh::deletes_the_convex_hull_and_clears_the_field(e, this)
    );
}

// Typed from 00e12260
pub fn mesh_check_triangle_overlap(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr, c: Ptr) -> u32 {
    e.with_stack(0x60, |e, frame| {
        let aabb = frame.addr();
        let collector = frame.addr() + 0x20;
        e.mem.set_u32(collector, 0x010e_add4);
        e.mem.set_u32(collector + 4, 0);
        copy_vec(e, collector + 0x10, a.addr());
        copy_vec(e, collector + 0x20, b.addr());
        copy_vec(e, collector + 0x30, c.addr());
        e.call(CALC_AABB, &args![collector + 0x10, 3u32, aabb]);
        e.call(QUERY_AABB, &args![this.addr() + 0x40, aabb, collector]);
        e.mem.u32(collector + 4)
    })
}

// Typed from 00e12640
pub fn mesh_fetch_positions(e: &mut Engine, this: Ptr, array: Ptr) -> i32 {
    let t = this.addr();
    let count = e.mem.i32(t + MESH_VERTEX_COUNT);
    let allocator = memory_allocator(e);
    let old_size = e.mem.u32(array.addr() + 4);
    let new_size = array_reserve_for_append(e, allocator, array.addr(), count, 0x10);
    e.mem.set_i32(array.addr() + 4, new_size);
    let mut destination = old_size
        .wrapping_mul(16)
        .wrapping_add(e.mem.u32(array.addr()));
    let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
    while vertex != 0 {
        copy_vec(e, destination, vertex + VERTEX_POSITION);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        destination = destination.wrapping_add(0x10);
    }
    e.mem.i32(t + MESH_VERTEX_COUNT)
}

// Typed from 00e126c0
pub fn mesh_append_to_geometry(e: &mut Engine, this: Ptr, geometry: Ptr, flip: u8) {
    let t = this.addr();
    let g = geometry.addr();
    if e.mem.i32(t + MESH_TRIANGLE_COUNT) <= 0 {
        return;
    }
    let base = e.mem.u32(g + 4);
    let vertex_count = e.mem.i32(t + MESH_VERTEX_COUNT);
    let allocator = memory_allocator(e);
    let old_vertices = e.mem.u32(g + 4);
    array_reserve_for_append(e, allocator, g, vertex_count, 0x10);
    let size = e.mem.i32(g + 4).wrapping_add(vertex_count);
    e.mem.set_i32(g + 4, size);
    let triangle_count = e.mem.i32(t + MESH_TRIANGLE_COUNT);
    let mut vertex_destination = (old_vertices << 4).wrapping_add(e.mem.u32(g));
    let triangles = g + 0xc;
    let allocator = memory_allocator(e);
    let old_triangles = e.mem.u32(triangles + 4);
    array_reserve_for_append(e, allocator, triangles, triangle_count, 0x10);
    let size = e.mem.i32(triangles + 4).wrapping_add(triangle_count);
    e.mem.set_i32(triangles + 4, size);
    let mut triangle_destination = (old_triangles << 4).wrapping_add(e.mem.u32(triangles));
    e.with_stack(0x10, |e, map| {
        let map = map.addr();
        hk_map_init(e, map);
        let allocator = memory_allocator(e);
        e.call(HK_MAP_RESERVE, &args![map, allocator, 0u32]);
        let wanted = e.mem.u32(t + MESH_VERTEX_COUNT).wrapping_add(1);
        let allocator = memory_allocator(e);
        e.call(HK_MAP_RESERVE, &args![map, allocator, wanted]);
        let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
        while vertex != 0 {
            let index = (e.mem.u32(map + 4) & 0x7fff_ffff).wrapping_add(base);
            let allocator = memory_allocator(e);
            e.call(HK_MAP_INSERT, &args![map, allocator, vertex, index]);
            copy_vec(e, vertex_destination, vertex + VERTEX_POSITION);
            vertex = e.mem.u32(vertex + ELEMENT_NEXT);
            vertex_destination = vertex_destination.wrapping_add(0x10);
        }
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            for slot in 0..3u32 {
                let corner = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
                let index = e
                    .call(HK_MAP_GET_WITH_DEFAULT, &args![map, corner, 0xffff_ffffu32])
                    .u32();
                e.mem.set_u32(triangle_destination + 4 * slot, index);
            }
            let tail = e.mem.u32(triangle + 0x38);
            e.mem.set_u32(triangle_destination + 0xc, tail);
            if flip != 0 {
                let second = e.mem.u32(triangle_destination + 8);
                let first = e.mem.u32(triangle_destination + 4);
                e.mem.set_u32(triangle_destination + 4, second);
                e.mem.set_u32(triangle_destination + 8, first);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
            triangle_destination = triangle_destination.wrapping_add(0x10);
        }
        let allocator = memory_allocator(e);
        e.call(HK_MAP_CLEAR_AND_DEALLOCATE, &args![map, allocator]);
        e.call(HK_MAP_NO_EFFECT, &args![map]);
    });
}

// Typed from 00e12920
pub fn mesh_is_closed_manifold(e: &mut Engine, this: Ptr) -> bool {
    let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        for slot in 0..3u32 {
            if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * slot) & 0xffff_fffc == 0 {
                return false;
            }
        }
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    true
}

// Typed from 00e12960
pub fn mesh_flood_fill_detached_parts(e: &mut Engine, this: Ptr) -> i32 {
    let t = this.addr();
    let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        e.mem.set_u32(triangle + TRIANGLE_INDEX, 0xffff_ffff);
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    e.with_stack(0x10, |e, stack| {
        let array = stack.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let mut parts = 0u32;
        let mut current = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while current != 0 {
            if e.mem.u32(current + TRIANGLE_INDEX) == 0xffff_ffff {
                e.mem.set_u32(array + 4, 0);
                for edge in 0..3u32 {
                    array_push_pair(e, array, current, edge);
                }
                e.mem.set_u32(current + TRIANGLE_INDEX, parts);
                parts = parts.wrapping_add(1);
                loop {
                    let size = e.mem.u32(array + 4);
                    let data = e.mem.u32(array);
                    let top = data.wrapping_add(size.wrapping_mul(8));
                    let edge = e.mem.u32(top.wrapping_sub(4));
                    let owner = e.mem.u32(top.wrapping_sub(8));
                    let link = e.mem.u32(owner.wrapping_add(edge.wrapping_mul(4)) + 0x14);
                    let neighbour = link & 0xffff_fffc;
                    let neighbour_edge = link & 3;
                    e.mem.set_u32(array + 4, size.wrapping_sub(1));
                    if neighbour != 0 && e.mem.u32(neighbour + TRIANGLE_INDEX) == 0xffff_ffff {
                        let shift = (neighbour_edge * 2) & 31;
                        e.mem
                            .set_u32(neighbour + TRIANGLE_INDEX, parts.wrapping_sub(1));
                        let next = (9i32 >> shift) as u32 & 3;
                        array_push_pair(e, array, neighbour, next);
                        let previous = (0x12i32 >> shift) as u32 & 3;
                        array_push_pair(e, array, neighbour, previous);
                    }
                    if e.mem.u32(array + 4) == 0 {
                        break;
                    }
                }
            }
            current = e.mem.u32(current + ELEMENT_NEXT);
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(array + 4, 0);
        array_free_storage(e, allocator, array, 8);
        parts as i32
    })
}

// Typed from 00e13210
pub fn mesh_locate(e: &mut Engine, this: Ptr, point: Ptr, record: Ptr) {
    let t = this.addr();
    let r = record.addr();
    if e.mem.u8(t + MESH_DIRTY_FLAG) == 0 {
        assertion_report(e, 0x010e_aedc, 0x672b_48d7, 0x010e_aeb4, 0x525, 0x00e1_3279);
    }
    e.with_stack(0x100, |e, frame| {
        let collector = frame.addr();
        let scratch = collector + 0x70;
        let distance = x87_quiet_bits(e.mem.u32(0x0104_da48));
        e.mem.set_u32(collector + 0x20, distance);
        for word in 0..4u32 {
            let value = e.mem.u32(point.addr() + 4 * word);
            e.mem.set_u32(collector + 0x10 + 4 * word, value);
        }
        e.mem.set_u32(collector, 0x010e_adc8);
        e.mem.set_u32(collector + 0x50, 0);
        copy_vec(e, collector + 0x30, ZERO_VECTOR);
        typed_call!(FAMILY,0x00d1_dbb0, crate::havok::link_ops::support_92_grows_and_frees_a_deep_stack::grows_and_frees_a_deep_stack(e, Ptr::new(t + 0x40), point.addr(), collector));
        let triangle = e.mem.u32(collector + 0x50);
        typed_call!(FAMILY,0x00e2_2ca0, crate::havok::dispatch_ops::hkgpmesh::initialises_the_record_and_its_static_pair_once(e, Ptr::new(scratch))).cast::<()>();
        copy_location_record(e, r, scratch);
        if triangle == 0 {
            copy_vec(e, r, ZERO_VECTOR);
            let distance = x87_quiet_bits(e.mem.u32(0x0104_da48));
            copy_vec(e, r + 0x20, ZERO_VECTOR);
            e.mem.set_u32(r + 0x40, distance);
            e.mem.set_u8(r + 0x44, 0);
            let (low, high) = static_zero_pair(e);
            e.mem.set_u32(r + 0x48, 0);
            e.mem.set_u32(r + 0x4c, low);
            e.mem.set_u32(r + 0x50, high);
            return;
        }
        let best = x87_quiet_bits(e.mem.u32(collector + 0x20));
        e.mem.set_u32(r + 0x40, best);
        copy_vec(e, r + 0x20, collector + 0x40);
        copy_vec(e, r, collector + 0x30);
        let closest = load_vec(e, collector + 0x30);
        let squared = sum_of_three(mul_ps(closest, closest));
        if parity_even(fcom_ah(f64::from(x87_quiet(squared)), 0.0) & 0x44) {
            let root = e.call(CRT_SQRT, &args![f64::from(x87_quiet(squared))]).st0;
            let root = x87_load32(store_float(root));
            let inverse = f32::from_bits(store_float(rounded(1.0 /  root)));
            store_vec(e, r, mul_ps([inverse; 4], closest));
        }
        let weights = load_vec(e, r + 0x20);
        let mask = u32::from(differs_from_zero(e.mem.f32(collector + 0x40)))
            + if differs_from_zero(e.mem.f32(collector + 0x44)) {
                2
            } else {
                0
            }
            + if differs_from_zero(e.mem.f32(collector + 0x48)) {
                4
            } else {
                0
            };
        let vertex_1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
        let vertex_2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
        let vertex_0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
        let first = mul_ps([weights[0]; 4], load_vec(e, vertex_0 + VERTEX_POSITION));
        store_vec(e, r + 0x30, first);
        let weights = load_vec(e, r + 0x20);
        let second = mul_ps([weights[1]; 4], load_vec(e, vertex_1 + VERTEX_POSITION));
        let sum = add_ps(second, load_vec(e, r + 0x30));
        store_vec(e, r + 0x30, sum);
        let weights = load_vec(e, r + 0x20);
        let third = mul_ps([weights[2]; 4], load_vec(e, vertex_2 + VERTEX_POSITION));
        let sum = add_ps(third, load_vec(e, r + 0x30));
        store_vec(e, r + 0x30, sum);
        e.mem.set_u8(r + 0x44, 0);
        copy_vec(e, r + 0x10, triangle + TRIANGLE_PLANE);
        e.mem.set_u32(r + 0x48, 1);
        e.mem.set_u32(r + 0x4c, triangle);
        e.mem.set_u32(r + 0x50, 0);
        // The jump table at 00e13640, indexed by the mask less one.
        let feature = match mask {
            1 => Some((vertex_0, 0, 3)),
            2 => Some((vertex_1, 1, 3)),
            4 => Some((vertex_2, 2, 3)),
            3 | 5 | 6 => {
                let edge = match mask {
                    3 => 0,
                    6 => 1,
                    _ => 2,
                };
                let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
                if link & 0xffff_fffc != 0 {
                    let current = load_vec(e, r + 0x10);
                    let across = load_vec(e, (link & 0xffff_fffc) + TRIANGLE_PLANE);
                    store_vec(e, r + 0x10, add_ps(across, current));
                }
                Some((0, edge, 2))
            }
            _ => None,
        };
        if let Some((vertex, index, kind)) = feature {
            if kind == 3 {
                copy_vec(e, r + 0x10, vertex + 0x20);
            }
            e.mem.set_u32(r + 0x48, kind);
            e.mem.set_u32(r + 0x4c, triangle);
            e.mem.set_u32(r + 0x50, index);
        }
        let direction = load_vec(e, r);
        let normal = load_vec(e, r + 0x10);
        let dot = sum_of_three(mul_ps(normal, direction));
        let condition = fcom_ah(0.0, f64::from(dot));
        e.mem.set_u8(r + 0x44, u8::from(condition & 0x41 == 0));
    });
}

// Typed from 00e136c0
pub fn mesh_get_volume(e: &mut Engine, this: Ptr) -> f32 {
    let mut sum_bits = 0u32;
    if typed_call!(
        FAMILY,
        0x00e1_2920,
        crate::havok::scene_ops::hkgpmesh::mesh_is_closed_manifold(e, this)
    ) {
        let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let next = e.with_stack(0x40, |e, frame| {
                let columns = frame.addr();
                let result = frame.addr() + 0x30;
                for slot in 0..3u32 {
                    let vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
                    copy_vec(e, columns + 0x10 * slot, vertex + VERTEX_POSITION);
                }
                let at = typed_call!(
                    FAMILY,
                    0x00cd_51c0,
                    crate::havok::link_ops::hkmatrix3::hk_matrix3_get_determinant(
                        e,
                        Ptr::new(columns),
                        Ptr::new(result)
                    )
                )
                .addr();
                let determinant = e.mem.u32(at);
                sum_bits = store_float(rounded(x87_load32(determinant) + x87_m32(sum_bits)));
                e.mem.u32(triangle + ELEMENT_NEXT)
            });
            triangle = next;
        }
        let divisor = e.mem.f64(0x0103_4208);
        sum_bits = store_float(rounded(x87_load32(sum_bits) / divisor));
    }
    x87_quiet(f32::from_bits(sum_bits))
}

// Typed from 00e13750
pub fn mesh_rebuild_convex_hull(e: &mut Engine, this: Ptr) -> bool {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00e1_14c0,
        crate::havok::dispatch_ops::hkgpmesh::deletes_the_convex_hull_and_clears_the_field(e, this)
    );
    if e.mem.i32(t + MESH_VERTEX_COUNT) <= 3 {
        return true;
    }
    e.with_stack(0x20, |e, frame| {
        let array = frame;
        let config = frame.byte_add(0xc);
        typed_call!(
            FAMILY,
            0x00d7_4d40,
            crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_build_config_build_config(
                e, config
            )
        );
        e.mem.set_u8(config.addr() + 9, 0);
        e.mem.set_u8(config.addr() + 0xa, 1);
        let allocator = memory_allocator(e);
        let hull = e.vcall(allocator, 4, &args![0x14u32]).u32();
        e.mem.set_u16(hull + 4, 0x14);
        let hull = e.call(0x00d7_6ca0, &args![hull]).u32();
        e.mem.set_u32(t + MESH_CONVEX_HULL, hull);
        e.mem.set_u32(array.addr(), 0);
        e.mem.set_u32(array.addr() + 4, 0);
        e.mem.set_u32(array.addr() + 8, 0x8000_0000);
        typed_call!(
            FAMILY,
            0x00e1_2640,
            crate::havok::scene_ops::hkgpmesh::mesh_fetch_positions(e, this, array)
        );
        let size = e.mem.u32(array.addr() + 4);
        let data = e.mem.u32(array.addr());
        typed_call!(
            FAMILY,
            0x00d7_71c0,
            crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_build(
                e,
                Ptr::new(hull),
                Ptr::new(data),
                size as i32,
                config
            )
        );
        let dimensions = typed_call!(
            FAMILY,
            0x00d7_4e10,
            crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_get_dimensions(
                e,
                Ptr::new(hull)
            )
        ) as u32;
        let built = dimensions == 3;
        if !built {
            let hull = e.mem.u32(t + MESH_CONVEX_HULL);
            if hull != 0 {
                e.vcall(hull, 0, &args![1u32]);
            }
            e.mem.set_u32(t + MESH_CONVEX_HULL, 0);
        }
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(array.addr() + 8);
        e.mem.set_u32(array.addr() + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array.addr());
            let bytes = (capacity & 0x3fff_ffff) << 4;
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        built
    })
}

// Typed from 00e13fa0
pub fn mesh_normalize(
    e: &mut Engine,
    this: Ptr,
    centre_out: Ptr,
    extent_out: Ptr,
    size: f32,
) -> f32 {
    let t = this.addr();
    let zero = e.mem.f32(0x0101_1d78);
    store_vec(e, centre_out.addr(), [zero; 4]);
    let one = e.mem.f32(0x0101_2068);
    store_vec(e, extent_out.addr(), [one; 4]);
    if e.mem.u32(t + MESH_VERTEX_COUNT) == 0 {
        return x87_quiet(e.mem.f32(extent_out.addr()));
    }
    let had_hull = e.mem.u32(t + MESH_CONVEX_HULL) != 0;
    let head = e.mem.u32(t + MESH_VERTEX_HEAD);
    let first = load_vec(e, head + VERTEX_POSITION);
    let mut minimum = first;
    let mut maximum = first;
    let mut vertex = head;
    while vertex != 0 {
        let position = load_vec(e, vertex + VERTEX_POSITION);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        minimum = min_ps(minimum, position);
        maximum = max_ps(maximum, position);
    }
    let sum = add_ps(maximum, minimum);
    store_vec(e, centre_out.addr(), sum);
    let half = e.mem.f32(0x0102_295c);
    store_vec(e, centre_out.addr(), mul_ps([half; 4], sum));
    store_vec(e, extent_out.addr(), sub_ps(maximum, minimum));
    // The largest of three lanes, through the x87 stack: FCOM of the later lane against the
    // earlier one; TEST AH,5; JP keeps the later lane unless it is below.
    let mut biggest = x87_quiet(e.mem.f32(extent_out.addr()));
    for lane in 1..3u32 {
        let later = x87_quiet(e.mem.f32(extent_out.addr() + 4 * lane));
        let condition = fcom_ah(f64::from(later), f64::from(biggest));
        if !parity_even(condition & 0x05) {
            // later < biggest: the earlier value stays.
        } else {
            biggest = later;
        }
    }
    for lane in 0..3u32 {
        e.mem.set_f32(extent_out.addr() + 4 * lane, biggest);
    }
    typed_call!(
        FAMILY,
        0x00e1_1ca0,
        crate::havok::link_ops::hkgpmesh::builds_the_identity_rotation_with_a_translation(
            e, this, centre_out
        )
    );
    let inverse = f32::from_bits(store_float(rounded(1.0 / f64::from(x87_quiet(size)))));
    let extent = load_vec(e, extent_out.addr());
    let scaled = mul_ps([inverse; 4], extent);
    store_vec(e, extent_out.addr(), scaled);
    let fourth = e.mem.f32(0x010c_7170 + 12);
    let divisor: Vec4 = [scaled[0], scaled[1], scaled[2], fourth];
    let estimate: Vec4 = std::array::from_fn(|lane| rcp_estimate(divisor[lane]));
    let refined: Vec4 = std::array::from_fn(|lane| {
        let product = (estimate[lane] * divisor[lane]) * estimate[lane];
        (estimate[lane] + estimate[lane]) - product
    });
    store_vec(e, extent_out.addr(), refined);
    typed_call!(
        FAMILY,
        0x00e1_1b00,
        crate::havok::scene_ops::hkgpmesh::mesh_apply_scale(e, this, extent_out)
    );
    typed_call!(
        FAMILY,
        0x00e1_1a60,
        crate::havok::scene_ops::hkgpmesh::mesh_update_plane_equations(e, this)
    );
    store_vec(e, extent_out.addr(), scaled);
    let minus_one = e.mem.f32(0x0101_2054);
    let centre = load_vec(e, centre_out.addr());
    store_vec(e, centre_out.addr(), mul_ps([minus_one; 4], centre));
    if had_hull {
        typed_call!(
            FAMILY,
            0x00e1_3750,
            crate::havok::scene_ops::hkgpmesh::mesh_rebuild_convex_hull(e, this)
        );
    }
    x87_quiet(e.mem.f32(extent_out.addr()))
}

// Typed from 00e14a90
pub fn mesh_remove_orphan_vertices(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    let mut removed = 0u32;
    let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
    while vertex != 0 {
        e.mem.set_f32(vertex + 0x30, 0.0);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
    let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        for slot in 0..3u32 {
            let corner = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
            e.mem.set_f32(corner + 0x30, 1.0);
        }
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
    if vertex == 0 {
        return removed;
    }
    while vertex != 0 {
        let current = vertex;
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        // FCOM with 0.0 as ST0: TEST AH,0x44; JP skips unless the values are equal.
        let value = x87_m32(e.mem.u32(current + 0x30));
        let condition = fcom_ah(0.0, value);
        if !parity_even(condition & 0x44) {
            let next = e.mem.u32(current + ELEMENT_NEXT);
            let previous = e.mem.u32(current + ELEMENT_PREVIOUS);
            let pool = t + MESH_VERTEX_POOL;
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
            e.call(0x00e2_2f90, &args![pool, current]);
            removed += 1;
        }
    }
    if removed != 0 {
        typed_call!(
            FAMILY,
            0x00e1_14c0,
            crate::havok::dispatch_ops::hkgpmesh::deletes_the_convex_hull_and_clears_the_field(
                e, this
            )
        );
    }
    removed
}

// Typed from 00e14d10
pub fn mesh_fix_bindings(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.with_stack(0x10, |e, stack| {
        let array = stack.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let mut fixed = 0u32;
        let allocator = memory_allocator(e);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < 0x400 {
            let mut wanted = capacity.wrapping_add(capacity);
            if wanted <= 0x400 {
                wanted = 0x400;
            }
            typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(array), wanted, 8u32 as i32));
        }
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            for edge in 0..3u32 {
                if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge) & 0xffff_fffc == 0 {
                    array_push_pair(e, array, triangle, edge);
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let open = e.mem.i32(array + 4);
        let mut i = 0i32;
        let mut count = open;
        if open > 0 {
            while i < count {
                let mut j = i + 1;
                if j < count {
                    let data = e.mem.u32(array);
                    let slot_i = data.wrapping_add((i as u32).wrapping_mul(8));
                    let mut entry = slot_i.wrapping_add(8);
                    loop {
                        let triangle_j = e.mem.u32(entry);
                        let mut joined = triangle_j == 0;
                        if !joined {
                            let edge_j = e.mem.u32(entry + 4);
                            let edge_i = e.mem.u32(slot_i + 4);
                            let triangle_i = e.mem.u32(slot_i);
                            let end_j = (9i32 >> (edge_j.wrapping_mul(2) & 31)) as u32 & 3;
                            if e.mem.u32(triangle_i + 8 + 4 * edge_i)
                                == e.mem.u32(triangle_j + 8 + 4 * end_j)
                            {
                                let end_i = (9i32 >> (edge_i.wrapping_mul(2) & 31)) as u32 & 3;
                                joined = e.mem.u32(triangle_i + 8 + 4 * end_i)
                                    == e.mem.u32(triangle_j + 8 + 4 * edge_j);
                            }
                        }
                        if joined {
                            let edge_j = e.mem.u32(entry + 4);
                            let triangle_i = e.mem.u32(slot_i);
                            let edge_i = e.mem.u32(slot_i + 4);
                            e.mem.set_u32(
                                triangle_i
                                    .wrapping_add(edge_i.wrapping_mul(4))
                                    .wrapping_add(TRIANGLE_LINK_0),
                                edge_j.wrapping_add(triangle_j),
                            );
                            let other = e.mem.u32(entry);
                            if other != 0 {
                                let edge_i = e.mem.u32(slot_i + 4);
                                let triangle_i = e.mem.u32(slot_i);
                                let edge_j = e.mem.u32(entry + 4);
                                e.mem.set_u32(
                                    other
                                        .wrapping_add(edge_j.wrapping_mul(4))
                                        .wrapping_add(TRIANGLE_LINK_0),
                                    edge_i.wrapping_add(triangle_i),
                                );
                            }
                            count = e.mem.i32(array + 4).wrapping_sub(1);
                            e.mem.set_i32(array + 4, count);
                            if count != j {
                                let data = e.mem.u32(array);
                                let from = data.wrapping_add((count as u32).wrapping_mul(8));
                                let to = data.wrapping_add((j as u32).wrapping_mul(8));
                                for word in 0..2u32 {
                                    let value = e.mem.u32(from + 4 * word);
                                    e.mem.set_u32(to + 4 * word, value);
                                }
                            }
                            fixed = fixed.wrapping_add(1);
                            count = e.mem.i32(array + 4);
                            i -= 1;
                            break;
                        }
                        j += 1;
                        entry = entry.wrapping_add(8);
                        count = e.mem.i32(array + 4);
                        if j >= count {
                            break;
                        }
                    }
                }
                i += 1;
            }
        }
        if open != 0 {
            e.with_stack(0x220, |e, report| {
                let object = report.addr();
                let buffer = report.addr() + 0x10;
                typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(object), buffer, 0x200u32));
                let stream = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(object), Ptr::new(0x010e_af30u32))).addr();
                let stream = e
                    .call(STRING_BUFFER_APPEND_INT, &args![stream, open as u32])
                    .u32();
                let stream = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(stream), Ptr::new(0x010e_af44u32))).addr();
                e.call(
                    STRING_BUFFER_APPEND_INT,
                    &args![stream, fixed.wrapping_mul(2)],
                );
                let reporter = e.mem.u32(ERROR_REPORTER);
                e.vcall(
                    reporter,
                    0x0c,
                    &args![0u32, 0xffff_ffffu32, buffer, 0x010e_aeb4u32, 0xcc2u32],
                );
                typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(object)));
            });
        }
        e.mem.set_u8(t + MESH_DIRTY_FLAG, 0);
        let allocator = memory_allocator(e);
        e.mem.set_u32(array + 4, 0);
        array_free_storage(e, allocator, array, 8);
    });
}

// Typed from 00e15020
pub fn mesh_remove_part_from_classification(
    e: &mut Engine,
    this: Ptr,
    part: u32,
    transform: Ptr,
    other: Ptr,
    side: u8,
) {
    let t = this.addr();
    let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        let next = e.mem.u32(triangle + ELEMENT_NEXT);
        if e.mem.u32(triangle + TRIANGLE_INDEX) == part {
            let v1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
            let v0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
            let v2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
            let p1 = load_vec(e, v1 + VERTEX_POSITION);
            let p0 = load_vec(e, v0 + VERTEX_POSITION);
            let scale = e.mem.f32(THIRD);
            let p2 = load_vec(e, v2 + VERTEX_POSITION);
            let centroid = mul_ps(add_ps(p2, add_ps(p1, p0)), [scale; 4]);
            let matched = e.with_stack(0x70, |e, frame| {
                let point = frame.addr();
                let record = frame.addr() + 0x10;
                store_vec(e, point, centroid);
                typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(point), transform, Ptr::new(point)));
                typed_call!(FAMILY,0x00e2_2ca0, crate::havok::dispatch_ops::hkgpmesh::initialises_the_record_and_its_static_pair_once(e, Ptr::new(record))).cast::<()>();
                typed_call!(FAMILY,0x00e1_3210, crate::havok::scene_ops::hkgpmesh::mesh_locate(e, other, Ptr::new(point), Ptr::new(record)));
                let signed = i32::from(e.mem.u8(record + 0x44) as i8);
                signed == i32::from(side)
            });
            if matched {
                typed_call!(
                    FAMILY,
                    0x00e1_3f10,
                    crate::havok::link_ops::hkgpmesh::unlinks_and_releases_a_triangle(
                        e, this, triangle
                    )
                );
            }
        }
        triangle = next;
    }
    e.mem.set_u8(t + MESH_DIRTY_FLAG, 0);
}

// Typed from 00e15220
pub fn mesh_enumerate_triangle_overlaps(
    e: &mut Engine,
    this: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    out: Ptr,
) {
    let t = this.addr();
    e.with_stack(0xc0, |e, frame| {
        let query = frame.addr();
        let candidate = frame.addr() + 0x30;
        let aabb = frame.addr() + 0x60;
        let collector = frame.addr() + 0x80;
        copy_vec(e, query, a.addr());
        copy_vec(e, query + 0x10, b.addr());
        copy_vec(e, query + 0x20, c.addr());
        e.mem.set_u32(collector, 0x010e_af00);
        e.mem.set_u32(collector + 4, 0);
        e.mem.set_u32(collector + 8, 0);
        e.mem.set_u32(collector + 0xc, 0x8000_0000);
        e.call(CALC_AABB, &args![query, 3u32, aabb]);
        e.call(QUERY_AABB, &args![t + 0x40, aabb, collector]);
        let mut index = 0;
        while index < e.mem.i32(collector + 8) {
            let data = e.mem.u32(collector + 4);
            let leaf = e.mem.u32(data + 4 * index as u32);
            for slot in 0..3u32 {
                let vertex = e.mem.u32(leaf + 8 + 4 * slot);
                copy_vec(e, candidate + 0x10 * slot, vertex + VERTEX_POSITION);
            }
            let hit = e.call(0x00de_ab10, &args![query, candidate]).u32();
            if hit != 0 {
                let leaf = e.mem.u32(e.mem.u32(collector + 4) + 4 * index as u32);
                array_push_word(e, out.addr(), leaf);
            }
            index += 1;
        }
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(collector + 0xc);
        e.mem.set_u32(collector + 8, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(collector + 4);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}

// Typed from 00e153f0
pub fn get_loop_surface_area(e: &mut Engine, edges: Ptr) -> f32 {
    let a = edges.addr();
    let count = e.mem.i32(a + 4);
    if count == 0 {
        return 0.0;
    }
    e.with_stack(0x40, |e, frame| {
        let array = frame.addr();
        let aabb = frame.addr() + 0x20;
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let wanted = count.wrapping_mul(2);
        let allocator = memory_allocator(e);
        let mut capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < wanted {
            capacity = capacity.wrapping_add(capacity);
            if wanted >= capacity {
                capacity = wanted;
            }
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    capacity,
                    0x10u32 as i32
                )
            );
        }
        for index in 0..e.mem.i32(a + 4) {
            let data = e.mem.u32(a);
            let triangle = e.mem.u32(data + 8 * index as u32);
            let edge = e.mem.u32(data + 8 * index as u32 + 4);
            let start = e.mem.u32(triangle + 8 + 4 * edge) + VERTEX_POSITION;
            array_push_vec(e, array, start);
            let next = (9i32 >> ((2 * edge) & 31)) as u32 & 3;
            let end = e.mem.u32(triangle + 8 + 4 * next) + VERTEX_POSITION;
            array_push_vec(e, array, end);
        }
        let positions = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        e.call(CALC_AABB, &args![positions, size, aabb]);
        let minimum = load_vec(e, aabb);
        let maximum = load_vec(e, aabb + 0x10);
        let extent = sub_ps(maximum, minimum);
        let result = sum_of_three(extent);
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            let bytes = (capacity & 0x3fff_ffff) << 4;
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        x87_quiet(result)
    })
}

// Typed from 00e157f0
pub fn mesh_reset(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00e1_14c0,
        crate::havok::dispatch_ops::hkgpmesh::deletes_the_convex_hull_and_clears_the_field(e, this)
    );
    copy_vec(e, t + 0xf0, ZERO_VECTOR);
    typed_call!(
        FAMILY,
        0x00e2_34e0,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0xa08_pool(
            e,
            Ptr::<()>::new(t + MESH_VERTEX_POOL)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_34e0,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0xa08_pool(
            e,
            Ptr::<()>::new(t + MESH_TRIANGLE_POOL)
        )
    );
    e.mem.set_u8(t + MESH_PROBLEM_FLAG, 0);
    e.mem.set_u8(t + MESH_DIRTY_FLAG, 0);
}

// Typed from 00e15e50
pub fn mesh_rebuild_triangles_tree(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.call(TREE_CLEAR, &args![t + 0x40]);
    e.with_stack(0x70, |e, frame| {
        let s = frame.addr();
        let boxes = s + 0x2c;
        let triangles = s + 0x20;
        let remap = s + 0x38;
        let pointers = s + 0x44;
        let bounds = s + 0x50;
        let flag = s + 0x13;
        let mut count = 0u32;
        e.mem.set_u32(boxes, 0);
        e.mem.set_u32(boxes + 4, 0);
        e.mem.set_u32(boxes + 8, 0x8000_0000);
        e.mem.set_u32(triangles, 0);
        e.mem.set_u32(triangles + 4, 0);
        e.mem.set_u32(triangles + 8, 0x8000_0000);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let positions = [
                e.mem.u32(triangle + TRIANGLE_VERTEX_0) + VERTEX_POSITION,
                e.mem.u32(triangle + TRIANGLE_VERTEX_1) + VERTEX_POSITION,
                e.mem.u32(triangle + TRIANGLE_VERTEX_2) + VERTEX_POSITION,
            ];
            let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
            for (slot, position) in positions.into_iter().enumerate() {
                e.mem.set_u32(
                    pointers + 4 * u32::try_from(slot).expect("index fits in a game word"),
                    position,
                );
            }
            if is_normalized_3(e, triangle + TRIANGLE_PLANE, flag, tolerance) {
                e.call(CALC_AABB_OF_POINTERS, &args![pointers, 3u32, bounds]);
                let minimum = load_vec(e, bounds);
                let maximum = load_vec(e, bounds + 0x10);
                let extent = sub_ps(minimum, maximum);
                let length = sum_of_three(mul_ps(extent, extent)).sqrt();
                let half = store_float(rounded(
                    x87_load32(length.to_bits()) * e.mem.f64(0x0101_1588),
                ));
                let margin = f32::from_bits(store_float(rounded(
                    x87_load32(half) * e.mem.f64(0x0101_6408),
                )));
                e.mem.set_u32(triangle + 0x40, count);
                count = count.wrapping_add(1);
                store_vec(e, bounds + 0x10, add_ps(maximum, [margin; 4]));
                store_vec(e, bounds, sub_ps(minimum, [margin; 4]));
                let slot = array_next_box_slot(e, boxes);
                if slot != 0 {
                    for word in 0..8u32 {
                        let value = e.mem.u32(bounds + 4 * word);
                        e.mem.set_u32(slot + 4 * word, value);
                    }
                }
                array_push_word(e, triangles, triangle);
            } else {
                e.mem.set_u32(triangle + 0x40, 0x7fff_ffff);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        e.mem.set_u32(remap + 8, 0x8000_0000);
        let aabbs = e.mem.u32(boxes);
        let box_count = e.mem.u32(boxes + 4);
        let words = e.mem.u32(triangles);
        e.mem.set_u32(remap, 0);
        e.mem.set_u32(remap + 4, 0);
        e.call(TREE_BUILD, &args![t + 0x40, aabbs, words, box_count, remap]);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let number = e.mem.u32(triangle + 0x40);
            if number != 0x7fff_ffff {
                let table = e.mem.u32(remap);
                let mapped = e.mem.u32(table + 4 * number);
                e.mem.set_u32(triangle + 0x40, mapped);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(remap + 4, 0);
        array_free_storage(e, allocator, remap, 4);
        e.mem.set_u32(remap, 0);
        e.mem.set_u32(remap + 8, 0x8000_0000);
        let allocator = memory_allocator(e);
        e.mem.set_u32(triangles + 4, 0);
        array_free_storage(e, allocator, triangles, 4);
        e.mem.set_u32(triangles, 0);
        e.mem.set_u32(triangles + 8, 0x8000_0000);
        let allocator = memory_allocator(e);
        e.mem.set_u32(boxes + 4, 0);
        array_free_storage(e, allocator, boxes, 32);
    });
}

// Typed from 00e160f0
pub fn mesh_split_geometry(
    e: &mut Engine,
    this: Ptr,
    transform_in: Ptr,
    geometry: Ptr,
    transform_out: Ptr,
    output: Ptr,
) {
    let t = this.addr();
    let g = geometry.addr();
    e.with_stack(0x300, |e, frame| {
        let s = frame.addr();
        let queue = s + 0x18;
        let pieces = s + 0x28;
        let collector = s + 0x3c;
        let candidates = collector + 4;
        let corners = s + 0x170;
        let bounds = s + 0x140;
        let other = s + 0x50;
        let scratch = s + 0x200;
        let tolerance = e.mem.f32(SPLIT_TOLERANCE);
        e.mem.set_u32(queue + 8, 0x8000_0000);
        e.mem.set_u32(pieces + 8, 0x8000_0000);
        e.mem.set_u32(collector + 0xc, 0x8000_0000);
        e.mem.set_u32(queue, 0);
        e.mem.set_u32(queue + 4, 0);
        e.mem.set_u32(pieces, 0);
        e.mem.set_u32(pieces + 4, 0);
        e.mem.set_u32(collector, 0x010e_af00);
        e.mem.set_u32(collector + 4, 0);
        e.mem.set_u32(collector + 8, 0);
        let mut index = 0i32;
        if e.mem.i32(g + 0x10) > 0 {
            loop {
                e.mem.set_u32(pieces + 4, 0);
                e.mem.set_u32(collector + 8, 0);
                for corner in 0..3u32 {
                    let records = e.mem.u32(g + 0xc);
                    let vertex = e.mem.u32(records + 16 * index as u32 + 4 * corner);
                    let position = (vertex << 4).wrapping_add(e.mem.u32(g));
                    typed_call!(
                        FAMILY,
                        0x00c7_f640,
                        crate::havok::maths::set_transformed_pos(
                            e,
                            Ptr::new(corners + 0x10 * corner),
                            transform_in,
                            Ptr::new(position)
                        )
                    );
                }
                array_push_triangle(e, pieces, corners);
                e.call(CALC_AABB, &args![corners, 3u32, bounds]);
                let padding = e.mem.f32(0x0101_1d78);
                let maximum = load_vec(e, bounds + 0x10);
                store_vec(e, bounds + 0x10, add_ps([padding; 4], maximum));
                let minimum = load_vec(e, bounds);
                store_vec(e, bounds, sub_ps(minimum, [padding; 4]));
                e.call(QUERY_AABB, &args![t + 0x40, bounds, collector]);
                let mut candidate = 0i32;
                let found = e.mem.i32(collector + 8);
                if found > 0 {
                    loop {
                        let leaf = e.mem.u32(e.mem.u32(candidates) + 4 * candidate as u32);
                        for corner in 0..3u32 {
                            let vertex = e.mem.u32(leaf + 8 + 4 * corner);
                            for word in 0..4u32 {
                                let value = e.mem.u32(vertex + VERTEX_POSITION + 4 * word);
                                e.mem.set_u32(other + 0x10 * corner + 4 * word, value);
                            }
                        }
                        let hit = e.call(TRIANGLES_INTERSECT, &args![corners, other]).u32();
                        if hit == 0 {
                            let last = e.mem.i32(collector + 8).wrapping_sub(1);
                            e.mem.set_i32(collector + 8, last);
                            if last != candidate {
                                let data = e.mem.u32(candidates);
                                let moved = e.mem.u32(data + 4 * last as u32);
                                e.mem.set_u32(data + 4 * candidate as u32, moved);
                            }
                            candidate -= 1;
                        }
                        candidate += 1;
                        if candidate >= e.mem.i32(collector + 8) {
                            break;
                        }
                    }
                }
                let mut k = 0i32;
                if e.mem.i32(collector + 8) > 0 {
                    loop {
                        let leaf = e.mem.u32(e.mem.u32(candidates) + 4 * k as u32);
                        let plane: Vec4 = std::array::from_fn(|lane| {
                            e.mem.f32(
                                leaf + TRIANGLE_PLANE
                                    + 4 * u32::try_from(lane).expect("index fits in a game word"),
                            )
                        });
                        let width = plane[3];
                        let mut j = 0i32;
                        if e.mem.i32(pieces + 4) > 0 {
                            loop {
                                let piece = (j as u32)
                                    .wrapping_mul(3)
                                    .wrapping_shl(4)
                                    .wrapping_add(e.mem.u32(pieces));
                                let a = load_vec(e, piece);
                                let b = load_vec(e, piece + 0x10);
                                let c = load_vec(e, piece + 0x20);
                                let zero = e.mem.f32(0x0101_1d78);
                                let [da, db, dc] =
                                    corner_distances(plane, [a, b, c], tolerance, zero);
                                let ones = load_vec(e, ONES);
                                let t1 = da / (da - db);
                                let point_1 =
                                    add_ps(mul_ps(sub_ps(ones, [t1; 4]), a), mul_ps([t1; 4], b));
                                let t2 = db / (db - dc);
                                let point_2 =
                                    add_ps(mul_ps(sub_ps(ones, [t2; 4]), b), mul_ps([t2; 4], c));
                                let t3 = dc / (dc - da);
                                let point_3 =
                                    add_ps(mul_ps(sub_ps(ones, [t3; 4]), c), mul_ps([t3; 4], a));
                                let mut mask = 0u32;
                                for (bit, product) in [(1u32, da * db), (2, db * dc), (4, dc * da)]
                                {
                                    if fcom_ah(0.0, f64::from(product)) & 0x41 == 0 {
                                        mask += bit;
                                    }
                                }
                                let epsilon = f64::from(x87_quiet(tolerance));
                                for (bit, point) in [(1u32, point_1), (2, point_2), (4, point_3)] {
                                    if mask & bit == 0 {
                                        continue;
                                    }
                                    let mut drop_point = false;
                                    for corner in [a, b, c] {
                                        let offset = sub_ps(point, corner);
                                        let distance = sum_of_three(mul_ps(offset, offset)).sqrt();
                                        let condition =
                                            fcom_ah(epsilon, x87_load32(distance.to_bits()));
                                        if condition & 0x01 == 0 {
                                            drop_point = true;
                                            break;
                                        }
                                    }
                                    if !drop_point {
                                        let product = mul_ps(point, plane);
                                        let along =
                                            (product[1] + product[0]) + (product[2] + width);
                                        let magnitude =
                                            x87_quiet_bits(along.to_bits()) & 0x7fff_ffff;
                                        let condition = fcom_ah(epsilon, x87_load32(magnitude));
                                        drop_point = !parity_even(condition & 0x05);
                                    }
                                    if drop_point {
                                        mask &= !bit;
                                    }
                                }
                                match mask {
                                    1 => {
                                        push_new_triangle(e, queue, scratch, [point_1, c, a]);
                                        store_vec(e, piece, point_1);
                                    }
                                    2 => {
                                        push_new_triangle(e, queue, scratch, [point_2, a, b]);
                                        store_vec(e, piece + 0x10, point_2);
                                    }
                                    3 => {
                                        push_new_triangle(e, queue, scratch, [point_1, point_2, a]);
                                        let piece_c = load_vec(e, piece + 0x20);
                                        let piece_a = load_vec(e, piece);
                                        push_new_triangle(
                                            e,
                                            queue,
                                            scratch,
                                            [point_2, piece_c, piece_a],
                                        );
                                        store_vec(e, piece, point_1);
                                        store_vec(e, piece + 0x20, point_2);
                                    }
                                    4 => {
                                        push_new_triangle(e, queue, scratch, [point_3, b, c]);
                                        store_vec(e, piece + 0x20, point_3);
                                    }
                                    5 => {
                                        push_new_triangle(e, queue, scratch, [point_3, point_1, c]);
                                        let piece_b = load_vec(e, piece + 0x10);
                                        let piece_c = load_vec(e, piece + 0x20);
                                        push_new_triangle(
                                            e,
                                            queue,
                                            scratch,
                                            [point_1, piece_b, piece_c],
                                        );
                                        store_vec(e, piece + 0x10, point_1);
                                        store_vec(e, piece + 0x20, point_3);
                                    }
                                    6 => {
                                        push_new_triangle(e, queue, scratch, [point_2, point_3, b]);
                                        let piece_a = load_vec(e, piece);
                                        let piece_b = load_vec(e, piece + 0x10);
                                        push_new_triangle(
                                            e,
                                            queue,
                                            scratch,
                                            [point_3, piece_a, piece_b],
                                        );
                                        store_vec(e, piece, point_3);
                                        store_vec(e, piece + 0x10, point_2);
                                    }
                                    _ => {}
                                }
                                j += 1;
                                if j >= e.mem.i32(pieces + 4) {
                                    break;
                                }
                            }
                        }
                        let allocator = memory_allocator(e);
                        let source = e.mem.u32(queue);
                        let count = e.mem.i32(queue + 4);
                        typed_call!(
                            FAMILY,
                            0x00e2_2970,
                            crate::havok::scene_ops::hkgpmesh::hk_array_raw_triangle_append(
                                e,
                                Ptr::new(pieces),
                                allocator,
                                source,
                                count
                            )
                        );
                        k += 1;
                        e.mem.set_u32(queue + 4, 0);
                        if k >= e.mem.i32(collector + 8) {
                            break;
                        }
                    }
                }
                let piece_count = e.mem.i32(pieces + 4);
                let out = output.addr();
                let allocator = memory_allocator(e);
                array_reserve_for_append(e, allocator, out, piece_count.wrapping_mul(3), 0x10);
                let triangles = out + 0xc;
                let allocator = memory_allocator(e);
                array_reserve_for_append(e, allocator, triangles, piece_count, 0x10);
                let mut offset = 0u32;
                let mut m = 0i32;
                if piece_count > 0 {
                    loop {
                        let base = e.mem.u32(out + 4);
                        let allocator = memory_allocator(e);
                        let size = e.mem.i32(out + 4);
                        array_reserve_for_append(e, allocator, out, 3, 0x10);
                        let grown = e.mem.i32(out + 4).wrapping_add(3);
                        e.mem.set_i32(out + 4, grown);
                        let destination = ((size as u32) << 4).wrapping_add(e.mem.u32(out));
                        for corner in 0..3u32 {
                            let position = e.mem.u32(pieces).wrapping_add(offset) + 0x10 * corner;
                            typed_call!(
                                FAMILY,
                                0x00c7_f640,
                                crate::havok::maths::set_transformed_pos(
                                    e,
                                    Ptr::new(destination + 0x10 * corner),
                                    transform_out,
                                    Ptr::new(position)
                                )
                            );
                        }
                        let allocator = memory_allocator(e);
                        let capacity = e.mem.u32(triangles + 8) & 0x3fff_ffff;
                        if e.mem.u32(triangles + 4) == capacity {
                            typed_call!(
                                FAMILY,
                                0x00c9_0940,
                                crate::havok::world::reserve_more(
                                    e,
                                    Ptr::new(allocator),
                                    Ptr::new(triangles),
                                    0x10u32 as i32
                                )
                            );
                        }
                        let count = e.mem.u32(triangles + 4);
                        offset = offset.wrapping_add(0x30);
                        let record = (count << 4).wrapping_add(e.mem.u32(triangles));
                        e.mem.set_u32(triangles + 4, count.wrapping_add(1));
                        e.mem.set_u32(record, base);
                        e.mem.set_u32(record + 4, base.wrapping_add(1));
                        e.mem.set_u32(record + 8, base.wrapping_add(2));
                        e.mem.set_u32(record + 0xc, 0xffff_ffff);
                        m += 1;
                        if m >= e.mem.i32(pieces + 4) {
                            break;
                        }
                    }
                }
                index += 1;
                if index >= e.mem.i32(g + 0x10) {
                    break;
                }
            }
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(collector + 8, 0);
        array_free_storage(e, allocator, candidates, 4);
        e.mem.set_u32(collector + 4, 0);
        e.mem.set_u32(collector + 0xc, 0x8000_0000);
        e.mem.set_u32(collector, COLLECTOR_VTABLE_AFTER);
        let allocator = memory_allocator(e);
        e.mem.set_u32(queue + 4, 0);
        array_free_storage(e, allocator, queue, 0x30);
        e.mem.set_u32(queue, 0);
        e.mem.set_u32(queue + 8, 0x8000_0000);
        let allocator = memory_allocator(e);
        e.mem.set_u32(pieces + 4, 0);
        array_free_storage(e, allocator, pieces, 0x30);
    });
}

// Typed from 00e18a50
pub fn hkgp_mesh_destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, 0x010e_b000);
    typed_call!(
        FAMILY,
        0x00e1_57f0,
        crate::havok::scene_ops::hkgpmesh::mesh_reset(e, this)
    );
    array_clear_and_deallocate(e, t + 0xd8, 4);
    array_clear_and_deallocate(e, t + 0xcc, 16);
    array_clear_and_deallocate(e, t + 0xc0, 16);
    e.mem.set_u32(t + 0x40, 0x010d_40a4);
    e.call(0x00d9_be30, &args![t + 0x40]);
    e.call(0x00d9_c010, &args![t + 0x40 + 0x1c]);
    e.mem.set_u32(t, 0x010e_af50);
    typed_call!(
        FAMILY,
        0x00e2_34e0,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0xa08_pool(
            e,
            Ptr::<()>::new(t + MESH_TRIANGLE_POOL)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_3860,
        crate::havok::callback_ops::hkgpmesh::destroys_a_0xa08_pool(
            e,
            Ptr::<()>::new(t + MESH_TRIANGLE_POOL)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_34e0,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0xa08_pool(
            e,
            Ptr::<()>::new(t + MESH_VERTEX_POOL)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_3860,
        crate::havok::callback_ops::hkgpmesh::destroys_a_0xa08_pool(
            e,
            Ptr::<()>::new(t + MESH_VERTEX_POOL)
        )
    );
    e.mem.set_u32(t, 0x0102_e388);
}

// Typed from 00e18ed0
pub fn mesh_split_edge(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    triangle: u32,
    edge: u32,
    vertex: u32,
    recompute: u8,
) {
    let t = this.addr();
    let pool: Ptr = Ptr::new(t + MESH_TRIANGLE_POOL);
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
    let previous = previous_corner(edge);
    if link & 0xffff_fffc == 0 {
        let first = e.call(0x00e2_41a0, &args![pool, triangle]).u32();
        let previous_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
        let edge_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * edge);
        e.mem.set_u32(first + TRIANGLE_VERTEX_0, vertex);
        e.mem.set_u32(first + TRIANGLE_VERTEX_1, previous_vertex);
        e.mem.set_u32(first + TRIANGLE_VERTEX_2, edge_vertex);
        e.mem
            .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * edge, vertex);
        let across = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
        let across_edge = across & 3;
        let across_triangle = across & 0xffff_fffc;
        e.mem.set_u32(
            first + TRIANGLE_LINK_0 + 4,
            across_edge.wrapping_add(across_triangle),
        );
        if across_triangle != 0 {
            e.mem.set_u32(
                across_triangle + TRIANGLE_LINK_0 + 4 * across_edge,
                first.wrapping_add(1),
            );
        }
        e.mem
            .set_u32(first + TRIANGLE_LINK_0, previous.wrapping_add(triangle));
        if triangle != 0 {
            e.mem
                .set_u32(triangle + TRIANGLE_LINK_0 + 4 * previous, first);
        }
        link_to_static_pair(e, first, 2);
        if recompute != 0 {
            typed_call!(
                FAMILY,
                0x00e1_1910,
                crate::havok::link_ops::hkgpmesh::stores_the_plane_only_when_it_succeeds(
                    e,
                    this,
                    Ptr::new(first)
                )
            );
            typed_call!(
                FAMILY,
                0x00e1_1910,
                crate::havok::link_ops::hkgpmesh::stores_the_plane_only_when_it_succeeds(
                    e,
                    this,
                    Ptr::new(triangle)
                )
            );
        }
    } else {
        let across_edge = link & 3;
        let across = link & 0xffff_fffc;
        let first = e.call(0x00e2_41a0, &args![pool, triangle]).u32();
        let second = e.call(0x00e2_41a0, &args![pool, across]).u32();
        let across_previous = previous_corner(across_edge);
        let across_next = next_corner(across_edge);
        let a_previous = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
        e.mem.set_u32(first + TRIANGLE_VERTEX_0, vertex);
        e.mem.set_u32(first + TRIANGLE_VERTEX_1, a_previous);
        let b_next = e.mem.u32(across + TRIANGLE_VERTEX_0 + 4 * across_next);
        e.mem.set_u32(first + TRIANGLE_VERTEX_2, b_next);
        e.mem.set_u32(second + TRIANGLE_VERTEX_0, vertex);
        let a_next = e
            .mem
            .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
        let b_previous = e.mem.u32(across + TRIANGLE_VERTEX_0 + 4 * across_previous);
        e.mem.set_u32(second + TRIANGLE_VERTEX_1, b_previous);
        e.mem.set_u32(second + TRIANGLE_VERTEX_2, a_next);
        e.mem
            .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * edge, vertex);
        e.mem
            .set_u32(across + TRIANGLE_VERTEX_0 + 4 * across_edge, vertex);
        let around = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
        let around_edge = around & 3;
        let around_triangle = around & 0xffff_fffc;
        e.mem.set_u32(
            first + TRIANGLE_LINK_0 + 4,
            around_edge.wrapping_add(around_triangle),
        );
        if around_triangle != 0 {
            e.mem.set_u32(
                around_triangle + TRIANGLE_LINK_0 + 4 * around_edge,
                first.wrapping_add(1),
            );
        }
        let around = e.mem.u32(across + TRIANGLE_LINK_0 + 4 * across_previous);
        let around_edge = around & 3;
        let around_triangle = around & 0xffff_fffc;
        e.mem.set_u32(
            second + TRIANGLE_LINK_0 + 4,
            around_edge.wrapping_add(around_triangle),
        );
        if around_triangle != 0 {
            e.mem.set_u32(
                around_triangle + TRIANGLE_LINK_0 + 4 * around_edge,
                second.wrapping_add(1),
            );
        }
        e.mem
            .set_u32(first + TRIANGLE_LINK_0, triangle.wrapping_add(previous));
        if triangle != 0 {
            e.mem
                .set_u32(triangle + TRIANGLE_LINK_0 + 4 * previous, first);
        }
        e.mem.set_u32(
            second + TRIANGLE_LINK_0,
            across_previous.wrapping_add(across),
        );
        if across != 0 {
            e.mem
                .set_u32(across + TRIANGLE_LINK_0 + 4 * across_previous, second);
        }
        e.mem.set_u32(
            first + TRIANGLE_LINK_0 + 8,
            across_edge.wrapping_add(across),
        );
        if across != 0 {
            e.mem.set_u32(
                across + TRIANGLE_LINK_0 + 4 * across_edge,
                first.wrapping_add(2),
            );
        }
        e.mem
            .set_u32(second + TRIANGLE_LINK_0 + 8, edge.wrapping_add(triangle));
        if triangle != 0 {
            e.mem.set_u32(
                triangle + TRIANGLE_LINK_0 + 4 * edge,
                second.wrapping_add(2),
            );
        }
        if recompute != 0 {
            typed_call!(
                FAMILY,
                0x00e1_1910,
                crate::havok::link_ops::hkgpmesh::stores_the_plane_only_when_it_succeeds(
                    e,
                    this,
                    Ptr::new(first)
                )
            );
            typed_call!(
                FAMILY,
                0x00e1_1910,
                crate::havok::link_ops::hkgpmesh::stores_the_plane_only_when_it_succeeds(
                    e,
                    this,
                    Ptr::new(second)
                )
            );
            typed_call!(
                FAMILY,
                0x00e1_1910,
                crate::havok::link_ops::hkgpmesh::stores_the_plane_only_when_it_succeeds(
                    e,
                    this,
                    Ptr::new(triangle)
                )
            );
            typed_call!(
                FAMILY,
                0x00e1_1910,
                crate::havok::link_ops::hkgpmesh::stores_the_plane_only_when_it_succeeds(
                    e,
                    this,
                    Ptr::new(across)
                )
            );
        }
    }
    e.mem.set_u32(out.addr(), triangle);
    e.mem.set_u32(out.addr() + 4, previous);
}

// Typed from 00e1ab00
pub fn mesh_fix_t_junctions(e: &mut Engine, this: Ptr, tolerance: f32, report: u8) {
    let t = this.addr();
    let tolerance_q = x87_load32(tolerance.to_bits());
    let tol2_bits = store_float(rounded(tolerance_q * tolerance_q));
    let tol2 = x87_load32(tol2_bits);
    let mut fixes = 0u32;
    typed_call!(
        FAMILY,
        0x00e1_5e50,
        crate::havok::scene_ops::hkgpmesh::mesh_rebuild_triangles_tree(e, this)
    );
    e.with_stack(0x100, |e, frame| {
        let s = frame.addr();
        let collector = s + 0x4c;
        let candidates = collector + 4;
        let bounds = s + 0x80;
        let out = s + 0x74;
        loop {
            let mut changed = false;
            let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
            while triangle != 0 {
                for k in 0..3u32 {
                    if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * k) & 0xffff_fffc != 0 {
                        continue;
                    }
                    e.mem.set_u32(collector, 0x010e_af00);
                    e.mem.set_u32(collector + 4, 0);
                    e.mem.set_u32(collector + 8, 0);
                    e.mem.set_u32(collector + 0xc, 0x8000_0000);
                    let two_tolerance =
                        f32::from_bits(store_float(rounded(tolerance_q +  tolerance_q)));
                    let start_slot = triangle + TRIANGLE_VERTEX_0 + 4 * k;
                    let end_slot = triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(k);
                    let start_position = load_vec(e, e.mem.u32(start_slot) + VERTEX_POSITION);
                    let end_position = load_vec(e, e.mem.u32(end_slot) + VERTEX_POSITION);
                    let minimum = min_ps(start_position, end_position);
                    let maximum = max_ps(start_position, end_position);
                    store_vec(e, bounds + 0x10, add_ps([two_tolerance; 4], maximum));
                    store_vec(e, bounds, sub_ps(minimum, [two_tolerance; 4]));
                    e.call(QUERY_AABB, &args![t + 0x40, bounds, collector]);
                    let mut index = 0i32;
                    if e.mem.i32(collector + 8) > 0 {
                        loop {
                            if changed {
                                break;
                            }
                            let other = e.mem.u32(e.mem.u32(candidates) + 4 * index as u32);
                            if other != triangle {
                                for m in 0..3u32 {
                                    let own_link = e.mem.u32(other + TRIANGLE_LINK_0 + 4 * m);
                                    let previous = previous_corner(m);
                                    if own_link & 0xffff_fffc != 0
                                        && e.mem.u32(other + TRIANGLE_LINK_0 + 4 * previous)
                                            & 0xffff_fffc
                                            != 0
                                    {
                                        continue;
                                    }
                                    let vertex = e.mem.u32(other + TRIANGLE_VERTEX_0 + 4 * m);
                                    let start = e.mem.u32(start_slot);
                                    let point_position = load_vec(e, vertex + VERTEX_POSITION);
                                    let from_start = squared_distance(
                                        point_position,
                                        load_vec(e, start + VERTEX_POSITION),
                                    );
                                    if fcom_ah(x87_load32(from_start.to_bits()), tol2) & 0x41 != 0 {
                                        continue;
                                    }
                                    let end = e.mem.u32(end_slot);
                                    let from_end = squared_distance(
                                        point_position,
                                        load_vec(e, end + VERTEX_POSITION),
                                    );
                                    if fcom_ah(x87_load32(from_end.to_bits()), tol2) & 0x41 != 0 {
                                        continue;
                                    }
                                    e.mem.set_f32(s + 0x60, 0.0);
                                    let distance = e
                                        .call(
                                            POINT_TO_LINE_DISTANCE,
                                            &args![
                                                vertex + VERTEX_POSITION,
                                                start + VERTEX_POSITION,
                                                end + VERTEX_POSITION,
                                                s + 0x60
                                            ],
                                        )
                                        .st0;
                                    let distance_bits = store_float(distance);
                                    let parameter = x87_load32(e.mem.u32(s + 0x60));
                                    let epsilon = x87_load32(e.mem.u32(DETERMINANT_LIMIT));
                                    if fcom_ah(parameter, epsilon) & 0x41 != 0 {
                                        continue;
                                    }
                                    if parity_even(
                                        fcom_ah(parameter, e.mem.f64(0x010d_5370)) & 0x05,
                                    ) {
                                        continue;
                                    }
                                    if fcom_ah(tol2, x87_load32(distance_bits)) & 0x01 != 0 {
                                        continue;
                                    }
                                    typed_call!(FAMILY,0x00e1_8ed0, crate::havok::scene_ops::hkgpmesh::mesh_split_edge(e, this, Ptr::new(out), triangle, k, vertex, 0));
                                    typed_call!(FAMILY,0x00e1_5e50, crate::havok::scene_ops::hkgpmesh::mesh_rebuild_triangles_tree(e, this));
                                    fixes = fixes.wrapping_add(1);
                                    changed = true;
                                    break;
                                }
                            }
                            index += 1;
                            if index >= e.mem.i32(collector + 8) {
                                break;
                            }
                        }
                    }
                    let allocator = memory_allocator(e);
                    e.mem.set_u32(collector + 8, 0);
                    array_free_storage(e, allocator, candidates, 4);
                    e.mem.set_u32(candidates, 0);
                    e.mem.set_u32(collector + 0xc, 0x8000_0000);
                    e.mem.set_u32(collector, 0x010c_d664);
                }
                triangle = e.mem.u32(triangle + ELEMENT_NEXT);
            }
            if !changed {
                break;
            }
        }
    });
    if report != 0 && fixes != 0 {
        report_message(
            e,
            &[ReportPiece::Text(0x010e_b06c), ReportPiece::Int(fixes)],
            0xca0,
        );
        typed_call!(
            FAMILY,
            0x00e1_4d10,
            crate::havok::scene_ops::hkgpmesh::mesh_fix_bindings(e, this)
        );
        e.mem.set_u8(t + MESH_DIRTY_FLAG, 0);
    }
}

// Typed from 00e1aec0
pub fn mesh_split_parts(e: &mut Engine, this: Ptr, first_part: u32, second_part: u32) {
    let t = this.addr();
    e.with_stack(0x1c0, |e, frame| {
        let s = frame.addr();
        let pairs = s + 0x34;
        let points = s + 0x80;
        let corners_first = s + 0xb0;
        let corners_second = s + 0xe0;
        let epsilon_slot = s + 0x120;
        let first_out = s + 0x1a8;
        let second_out = s + 0x1b8;
        e.mem.set_u32(pairs, 0);
        e.mem.set_u32(pairs + 4, 0);
        e.mem.set_u32(pairs + 8, 0x8000_0000);
        let tolerance = f32::from_bits(e.mem.u32(NORMALIZED_TOLERANCE));
        store_vec(e, epsilon_slot, [tolerance, 0.0, 0.0, 0.0]);
        loop {
            let mut split = false;
            typed_call!(FAMILY,0x00e1_5e50, crate::havok::scene_ops::hkgpmesh::mesh_rebuild_triangles_tree(e, this));
            e.mem.set_u32(pairs + 4, 0);
            e.call(QUERY_TREE_COLLISION, &args![t + 0x40, t + 0x40, pairs]);
            let mut index = 0u32;
            if e.mem.i32(pairs + 4) > 0 {
                loop {
                    let data = e.mem.u32(pairs);
                    let key = e.mem.u32(data + 8 * index);
                    let node = typed_call!(FAMILY,0x00d9_a4c0, crate::havok::scalar::triangle_record_address(e, Ptr::new(t + 0x5c), key));
                    let mut first_triangle = e.mem.u32(node + 0x20);
                    let data = e.mem.u32(pairs);
                    let key = e.mem.u32(data + 8 * index + 4);
                    let node = typed_call!(FAMILY,0x00d9_a4c0, crate::havok::scalar::triangle_record_address(e, Ptr::new(t + 0x5c), key));
                    let mut second_triangle = e.mem.u32(node + 0x20);
                    if e.mem.u32(second_triangle + TRIANGLE_INDEX) == first_part {
                        std::mem::swap(&mut first_triangle, &mut second_triangle);
                    }
                    if e.mem.u32(first_triangle + TRIANGLE_INDEX) == first_part
                        && e.mem.u32(second_triangle + TRIANGLE_INDEX) == second_part
                        && fcom_ah(
                            x87_load32(triangle_cross_length(e, second_triangle).to_bits()),
                            e.mem.f64(MINIMUM_CROSS_LENGTH),
                        ) & 0x41
                            == 0
                    {
                        for corner in 0..3u32 {
                            let vertex = e.mem.u32(first_triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                            copy_vec(e, corners_first + 0x10 * corner, vertex + VERTEX_POSITION);
                            let vertex =
                                e.mem.u32(second_triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                            copy_vec(e, corners_second + 0x10 * corner, vertex + VERTEX_POSITION);
                        }
                        let hit = e
                            .call(TRIANGLES_INTERSECT, &args![corners_first, corners_second])
                            .u32();
                        if hit != 0 {
                            let plane = load_vec(e, first_triangle + TRIANGLE_PLANE);
                            let a = corner_position(e, second_triangle, 0);
                            let b = corner_position(e, second_triangle, 1);
                            let c = corner_position(e, second_triangle, 2);
                            let zero = e.mem.f32(0x0101_1d78);
                            let epsilon = e.mem.f32(epsilon_slot);
                            let [da, db, dc] = corner_distances(plane, [a, b, c], epsilon, zero);
                            let ones = load_vec(e, ONES);
                            let t1 = da / (da - db);
                            let point_1 =
                                add_ps(mul_ps(sub_ps(ones, [t1; 4]), a), mul_ps([t1; 4], b));
                            let t2 = db / (db - dc);
                            let point_2 =
                                add_ps(mul_ps(sub_ps(ones, [t2; 4]), b), mul_ps([t2; 4], c));
                            let t3 = dc / (dc - da);
                            let point_3 =
                                add_ps(mul_ps(sub_ps(ones, [t3; 4]), c), mul_ps([t3; 4], a));
                            let mut mask = 0u32;
                            for (bit, product) in [(1u32, da * db), (2, db * dc), (4, dc * da)] {
                                if fcom_ah(0.0, f64::from(product)) & 0x41 == 0 {
                                    mask += bit;
                                }
                            }
                            let epsilon = e.mem.f32(epsilon_slot);
                            let limit = x87_load32(epsilon.to_bits());
                            let corners = [a, b, c];
                            let candidates = [point_1, point_2, point_3];
                            for (corner, point) in candidates.into_iter().enumerate() {
                                let bit = 1u32 << corner;
                                if mask & bit == 0 {
                                    continue;
                                }
                                // The point stays only when it is farther than the tolerance
                                // from the corner of its edge and from the next corner.
                                let offset = sub_ps(point, corners[corner]);
                                let near = sum_of_three(mul_ps(offset, offset)).sqrt();
                                let mut remove =
                                    fcom_ah(limit, x87_load32(near.to_bits())) & 0x01 == 0;
                                if !remove {
                                    let offset = sub_ps(point, corners[(corner + 1) % 3]);
                                    let next = sum_of_three(mul_ps(offset, offset)).sqrt();
                                    remove = fcom_ah(limit, x87_load32(next.to_bits())) & 0x01 == 0;
                                }
                                if remove {
                                    mask &= !bit;
                                }
                            }
                            let width = plane[3];
                            for (corner, point) in candidates.into_iter().enumerate() {
                                if mask & (1u32 << corner) == 0 {
                                    continue;
                                }
                                let product = mul_ps(point, plane);
                                let along = (product[1] + product[0]) + (product[2] + width);
                                let magnitude = x87_quiet_bits(along.to_bits()) & 0x7fff_ffff;
                                let condition = fcom_ah(limit, x87_load32(magnitude));
                                if !parity_even(condition & 0x05) {
                                    // A point off the plane of the first triangle: the exe
                                    // jumps to the mask dispatch with the mask 0.
                                    mask = 0;
                                    break;
                                }
                            }
                            store_vec(e, points, point_1);
                            store_vec(e, points + 0x10, point_2);
                            store_vec(e, points + 0x20, point_3);
                            let this_mesh = this;
                            let split_at =
                                |e: &mut Engine, out: u32, triangle: u32, edge: u32, point: u32| {
                                    typed_call!(FAMILY,0x00e1_91a0, crate::havok::link_ops::hkgpmesh::splits_an_edge_at_a_new_vertex(e, this_mesh, Ptr::new(out), triangle, edge, Ptr::new(point), 0))
                                    .cast::<()>()
                                };
                            match mask {
                                // No edge to split.
                                0 => {}
                                1 => {
                                    split_at(e, first_out, second_triangle, 0, points);
                                    split = true;
                                }
                                2 => {
                                    split_at(e, first_out, second_triangle, 1, points + 0x10);
                                    split = true;
                                }
                                3 => {
                                    let result =
                                        split_at(e, first_out, second_triangle, 0, points).addr();
                                    let triangle = e.mem.u32(result);
                                    let edge = previous_corner(e.mem.u32(result + 4));
                                    split_at(e, second_out, triangle, edge, points + 0x10);
                                    split = true;
                                }
                                4 => {
                                    split_at(e, first_out, second_triangle, 2, points + 0x20);
                                    split = true;
                                }
                                5 => {
                                    let result =
                                        split_at(e, first_out, second_triangle, 2, points + 0x20)
                                            .addr();
                                    let triangle = e.mem.u32(result);
                                    let edge = previous_corner(e.mem.u32(result + 4));
                                    split_at(e, second_out, triangle, edge, points);
                                    split = true;
                                }
                                6 => {
                                    let result =
                                        split_at(e, first_out, second_triangle, 1, points + 0x10)
                                            .addr();
                                    let triangle = e.mem.u32(result);
                                    let edge = previous_corner(e.mem.u32(result + 4));
                                    split_at(e, second_out, triangle, edge, points + 0x20);
                                    split = true;
                                }
                                // Mask 7 (dead: the three products cannot all be negative).
                                _ => report_message(
                                    e,
                                    &[
                                        ReportPiece::Text(SPLIT_PARTS_MESSAGE),
                                        ReportPiece::Int(mask),
                                    ],
                                    0xd06,
                                ),
                            }
                        }
                    }
                    index += 1;
                    if index as i32 >= e.mem.i32(pairs + 4) {
                        break;
                    }
                }
            }
            if !split {
                break;
            }
        }
        e.mem.set_u8(t + MESH_DIRTY_FLAG, 0);
        let allocator = memory_allocator(e);
        e.mem.set_u32(pairs + 4, 0);
        array_free_storage(e, allocator, pairs, 8);
    });
}

// Typed from 00e1b750
pub fn hkgp_mesh_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t + 0xc, 0);
    e.mem.set_u32(t + 0x14, 0);
    e.mem.set_u32(t + 0x18, 0);
    e.mem.set_u32(t + 0x10, 0x8000_0000);
    e.mem.set_u32(t + 0x20, 0);
    e.mem.set_u32(t + 0x24, 0);
    e.mem.set_u32(t + 0x28, 0x8000_0000);
    e.mem.set_u32(t + 0x2c, 0);
    e.mem.set_u32(t + 0x30, 0);
    e.mem.set_u32(t, 0x010e_b000);
    e.call(0x00d9_c110, &args![t + 0x40]);
    let tolerance = e.mem.u32(0x010d_51c4);
    for offset in [0xc0u32, 0xcc, 0xd8] {
        e.mem.set_u32(t + offset, 0);
        e.mem.set_u32(t + offset + 4, 0);
        e.mem.set_u32(t + offset + 8, 0x8000_0000);
    }
    e.mem
        .set_u32(t + MESH_EDGE_TOLERANCE, x87_quiet_bits(tolerance));
    let argument = e.mem.f64(0x0102_1928);
    e.mem.set_u32(t + 0x38, 0x011b_dee0);
    e.mem.set_u32(t + MESH_CONVEX_HULL, 0);
    let root = e.call(0x00ec_6040, &args![argument]).st0;
    let root = x87_load32(store_float(root));
    let product = rounded(rounded(root * e.mem.f64(0x0102_90b0)) * e.mem.f64(0x0109_cc78));
    let doubled = rounded(product + product);
    e.mem
        .set_u32(t + MESH_NORMAL_TOLERANCE, store_float(doubled));
    e.mem.set_u32(t + 0x10c, 0);
    typed_call!(
        FAMILY,
        0x00e1_57f0,
        crate::havok::scene_ops::hkgpmesh::mesh_reset(e, this)
    );
    this
}

// Typed from 00e1c940
pub fn mesh_create_offset(e: &mut Engine, this: Ptr, offset: f32, iterations: i32) -> Ptr {
    let clone = e.call(0x00e1_c5e0, &args![this]).ptr::<()>();
    let c = clone.addr();
    // The tree 00d9c110 builds at +0xd0 is 0x80 bytes (its last vector at +0x70), so the frame
    // runs to +0x150 (the exe's tree at ESP+0xd0 reaches the top of its `SUB ESP,0x144` block).
    e.with_stack(0x150, |e, frame| {
        let s = frame.addr();
        let triangles = s + 0x14;
        let boxes = s + 0x20;
        let remap = s + 0x2c;
        let collector = s + 0x40;
        let points = s + 0x50;
        let bounds = s + 0xb0;
        let tree = s + 0xd0;
        let flag_word = e.mem.u32(this.addr() + 0x38);
        e.mem.set_u32(collector, PRISM_POLICY_VTABLE);
        e.mem.set_u32(collector + 4, 0);
        e.mem.set_u32(collector + 8, 0);
        e.mem.set_u32(collector + 12, flag_word);
        typed_call!(
            FAMILY,
            0x00e1_1a60,
            crate::havok::scene_ops::hkgpmesh::mesh_update_plane_equations(e, clone)
        );
        typed_call!(
            FAMILY,
            0x00e1_1e10,
            crate::havok::link_ops::hkgpmesh::adds_angle_weighted_planes_into_unit_vertex_normals(
                e, clone
            )
        );
        typed_call!(
            FAMILY,
            0x00e1_1d80,
            crate::havok::dispatch_ops::hkgpmesh::stores_a_float_in_one_slot_of_every_vertex(
                e, clone, 0, 0.0f32
            )
        );
        let half_bits = store_float(rounded(
            x87_load32(offset.to_bits()) * e.mem.f64(0x0101_1588),
        ));
        typed_call!(
            FAMILY,
            0x00e1_1d80,
            crate::havok::dispatch_ops::hkgpmesh::stores_a_float_in_one_slot_of_every_vertex(
                e,
                clone,
                1,
                f32::from_bits(store_float(x87_load32(half_bits)))
            )
        );
        typed_call!(
            FAMILY,
            0x00e1_1d80,
            crate::havok::dispatch_ops::hkgpmesh::stores_a_float_in_one_slot_of_every_vertex(
                e, clone, 2, offset
            )
        );
        typed_call!(
            FAMILY,
            0x00e1_1d80,
            crate::havok::dispatch_ops::hkgpmesh::stores_a_float_in_one_slot_of_every_vertex(
                e, clone, 3, 1.0f32
            )
        );
        e.call(TREE_CONSTRUCTOR, &args![tree]);
        if e.mem.u32(collector + 12) != 0 {
            e.mem.set_u32(triangles, 0);
            e.mem.set_u32(triangles + 4, 0);
            e.mem.set_u32(boxes, 0);
            e.mem.set_u32(boxes + 4, 0);
            e.mem.set_u32(triangles + 8, 0x8000_0000);
            e.mem.set_u32(boxes + 8, 0x8000_0000);
            let mut triangle = e.mem.u32(c + MESH_TRIANGLE_HEAD);
            while triangle != 0 {
                offset_prism_points(e, triangle, points);
                e.call(CALC_AABB, &args![points, 6u32, bounds]);
                let allocator = memory_allocator(e);
                let capacity = e.mem.u32(boxes + 8) & 0x3fff_ffff;
                if e.mem.u32(boxes + 4) == capacity {
                    typed_call!(
                        FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            Ptr::new(allocator),
                            Ptr::new(boxes),
                            0x20u32 as i32
                        )
                    );
                }
                let destination = (e.mem.u32(boxes + 4) << 5).wrapping_add(e.mem.u32(boxes));
                if destination != 0 {
                    for word in 0..8u32 {
                        let value = e.mem.u32(bounds + 4 * word);
                        e.mem.set_u32(destination + 4 * word, value);
                    }
                }
                let size = e.mem.u32(boxes + 4);
                e.mem.set_u32(boxes + 4, size.wrapping_add(1));
                array_push_word(e, triangles, triangle);
                triangle = e.mem.u32(triangle + ELEMENT_NEXT);
            }
            e.mem.set_u32(remap + 8, 0x8000_0000);
            e.mem.set_u32(remap, 0);
            e.mem.set_u32(remap + 4, 0);
            let aabbs = e.mem.u32(boxes);
            let words = e.mem.u32(triangles);
            let count = e.mem.u32(boxes + 4);
            e.call(TREE_BUILD, &args![tree, aabbs, words, count, remap]);
            let allocator = memory_allocator(e);
            e.mem.set_u32(remap + 4, 0);
            array_free_storage(e, allocator, remap, 4);
            e.mem.set_u32(remap, 0);
            e.mem.set_u32(remap + 8, 0x8000_0000);
            let allocator = memory_allocator(e);
            e.mem.set_u32(triangles + 4, 0);
            array_free_storage(e, allocator, triangles, 4);
            e.mem.set_u32(triangles, 0);
            e.mem.set_u32(triangles + 8, 0x8000_0000);
            let allocator = memory_allocator(e);
            e.mem.set_u32(boxes + 4, 0);
            array_free_storage(e, allocator, boxes, 0x20);
        }
        let half = e.mem.f64(0x0101_1588);
        if iterations > 0 {
            for _ in 0..iterations {
                let mut vertex = e.mem.u32(c + MESH_VERTEX_HEAD);
                while vertex != 0 {
                    e.mem.set_u32(vertex + 0x3c, 1.0f32.to_bits());
                    let sum = rounded(
                        x87_load32(e.mem.u32(vertex + 0x38)) + x87_m32(e.mem.u32(vertex + 0x30)),
                    );
                    e.mem
                        .set_u32(vertex + 0x34, store_float(rounded(sum * half)));
                    vertex = e.mem.u32(vertex + ELEMENT_NEXT);
                }
                if e.mem.u32(collector + 12) != 0 {
                    e.call(QUERY_TREE_COLLISION_POINTERS, &args![tree, tree, collector]);
                }
                let mut vertex = e.mem.u32(c + MESH_VERTEX_HEAD);
                while vertex != 0 {
                    let condition = fcom_ah(1.0, x87_m32(e.mem.u32(vertex + 0x3c)));
                    let middle = x87_load32(e.mem.u32(vertex + 0x34));
                    if !parity_even(condition & 0x44) {
                        let sum = rounded(middle + x87_m32(e.mem.u32(vertex + 0x30)));
                        e.mem
                            .set_u32(vertex + 0x30, store_float(rounded(sum * half)));
                    } else {
                        let sum = rounded(middle + x87_m32(e.mem.u32(vertex + 0x38)));
                        e.mem
                            .set_u32(vertex + 0x38, store_float(rounded(sum * half)));
                    }
                    vertex = e.mem.u32(vertex + ELEMENT_NEXT);
                }
            }
        }
        let mut vertex = e.mem.u32(c + MESH_VERTEX_HEAD);
        while vertex != 0 {
            let condition = fcom_ah(1.0, x87_m32(e.mem.u32(vertex + 0x3c)));
            let distance = if !parity_even(condition & 0x44) {
                e.mem.f32(vertex + 0x34)
            } else {
                e.mem.f32(vertex + 0x30)
            };
            let normal = load_vec(e, vertex + 0x20);
            let position = load_vec(e, vertex + VERTEX_POSITION);
            store_vec(
                e,
                vertex + VERTEX_POSITION,
                add_ps(mul_ps([distance; 4], normal), position),
            );
            vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        }
        typed_call!(
            FAMILY,
            0x00e1_1a60,
            crate::havok::scene_ops::hkgpmesh::mesh_update_plane_equations(e, clone)
        );
        typed_call!(
            FAMILY,
            0x00e1_3750,
            crate::havok::scene_ops::hkgpmesh::mesh_rebuild_convex_hull(e, clone)
        );
        e.mem.set_u32(tree, TREE_VTABLE_AFTER);
        e.call(TREE_CLEAR, &args![tree]);
        e.call(NODE_MANAGER_DESTRUCTOR, &args![tree + 0x1c]);
    });
    clone
}

// Typed from 00e1d900
pub fn mesh_append_from_convex_hull(e: &mut Engine, this: Ptr, hull: Ptr) {
    e.with_stack(0x18, |e, geometry| {
        let g = geometry.addr();
        e.mem.set_u32(g + 8, 0x8000_0000);
        e.mem.set_u32(g + 0x14, 0x8000_0000);
        e.mem.set_u32(g, 0);
        e.mem.set_u32(g + 4, 0);
        e.mem.set_u32(g + 0xc, 0);
        e.mem.set_u32(g + 0x10, 0);
        typed_call!(
            FAMILY,
            0x00d7_6410,
            crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_generate_geometry(
                e,
                hull.cast(),
                0u32,
                geometry
            )
        );
        e.call(
            0x00e1_ce10,
            &args![this, geometry, IDENTITY_TRANSFORM, 0xffff_ffffu32],
        );
        e.call(0x00cc_e530, &args![geometry]);
    });
}

// Typed from 00e21ce0
pub fn hkgp_mesh_iconvex_shape_get_max_index(e: &mut Engine, _unused_this: Ptr) -> u32 {
    assertion_report(e, 0x010e_ad80, 0xcfa7_dfcc, 0x010e_ad20, 0x118, 0x00e2_1d2e);
    0
}

// Typed from 00e21d40
pub fn hkgp_mesh_line_shape_get_supporting_vertex(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
    out: Ptr,
) {
    let direction = load_vec(e, direction.addr());
    let start = load_vec(e, this.addr() + 0x10);
    let first = sum_of_three(mul_ps(direction, start));
    let end = load_vec(e, this.addr() + 0x20);
    let second = sum_of_three(mul_ps(end, direction));
    // FCOMPP with ST0 = second, ST1 = first; TEST AH,5; JP picks the end point.
    let condition = fcom_ah(f64::from(second), f64::from(first));
    if !parity_even(condition & 0x05) {
        store_vec(e, out.addr(), start);
    } else {
        store_vec(e, out.addr(), end);
    }
}

// Typed from 00e21dd0
pub fn hkgp_mesh_line_shape_get_bounding_box(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let start = load_vec(e, this.addr() + 0x10);
    let end = load_vec(e, this.addr() + 0x20);
    store_vec(e, out.addr(), min_ps(start, end));
    store_vec(e, out.addr() + 0x10, max_ps(start, end));
    out
}

// Typed from 00e21e00
pub fn hkgp_mesh_line_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    scalar_deleting_with_router(e, this, flags, 0x010e_acf4, 0x30)
}

// Typed from 00e21e30
pub fn hkgp_mesh_triangle_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    scalar_deleting_with_router(e, this, flags, 0x010e_acf4, 8)
}

// Typed from 00e21e60
pub fn hkgp_mesh_welding_policy_add_leaf(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    let low = load_vec(e, node.addr());
    let scale = e.mem.f32(0x0101_6248);
    let high = load_vec(e, node.addr() + 0x10);
    let centre = mul_ps(add_ps(high, low), [scale; 4]);
    let point = load_vec(e, this.addr() + 0x10);
    let offset = sub_ps(centre, point);
    let squared = sum_of_three(mul_ps(offset, offset));
    let best = x87_quiet(e.mem.f32(this.addr() + 0x20));
    let condition = fcom_ah(f64::from(best), f64::from(squared));
    if condition & 0x01 == 0 {
        let leaf = e.mem.u32(node.addr() + 0x20);
        e.mem.set_u32(this.addr() + 0x24, leaf);
    }
    1.0
}

// Typed from 00e21ed0
pub fn hkgp_mesh_triangle_shape_get_supporting_vertex(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
    out: Ptr,
) {
    let triangle = e.mem.u32(this.addr() + 4);
    let direction = load_vec(e, direction.addr());
    let v0 = e.mem.u32(triangle + 8);
    let p0 = load_vec(e, v0 + VERTEX_POSITION);
    let v1 = e.mem.u32(triangle + 0xc);
    let v2 = e.mem.u32(triangle + 0x10);
    let d0 = sum_of_three(mul_ps(p0, direction));
    let p1 = load_vec(e, v1 + VERTEX_POSITION);
    let d1 = sum_of_three(mul_ps(p1, direction));
    let p2 = load_vec(e, v2 + VERTEX_POSITION);
    let d2 = sum_of_three(mul_ps(p2, direction));
    let index = if !parity_even(fcom_ah(f64::from(d1), f64::from(d0)) & 0x05) {
        if !parity_even(fcom_ah(f64::from(d2), f64::from(d0)) & 0x05) {
            0
        } else {
            2
        }
    } else if !parity_even(fcom_ah(f64::from(d2), f64::from(d1)) & 0x05) {
        1
    } else {
        2
    };
    let vertex = e.mem.u32(triangle + 8 + 4 * index);
    copy_vec(e, out.addr(), vertex + VERTEX_POSITION);
    e.mem.set_u32(out.addr() + 0xc, index | 0x3f00_0000);
}

// Typed from 00e21fc0
pub fn hkgp_mesh_triangle_shape_get_bounding_box(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let triangle = e.mem.u32(this.addr() + 4);
    e.with_stack(0x30, |e, local| {
        for slot in 0..3u32 {
            let vertex = e.mem.u32(triangle + 8 + 4 * slot);
            copy_vec(e, local.addr() + 0x10 * slot, vertex + VERTEX_POSITION);
        }
        e.call(CALC_AABB, &args![local, 3u32, out]);
    });
    out
}

// Typed from 00e22050
pub fn hkgp_mesh_collide_shape_triangle_add_leaf(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    let t = this.addr();
    let leaf = e.mem.u32(node.addr() + 0x20);
    let sign_mask = load_vec(e, 0x010c_44d0);
    let negated_bits = x87_quiet_bits(e.mem.u32(t + 4)) ^ 0x8000_0000;
    let negated = f64::from(f32::from_bits(negated_bits));
    let plane = load_vec(e, leaf + TRIANGLE_PLANE);
    let rounded = f32::from_bits(store_float(negated));
    let mut value = f64::from(rounded);
    let condition = fcom_ah(value, e.mem.f64(0x0101_7cf8));
    if !parity_even(condition & 0x05) {
        value = f64::from(x87_quiet(e.mem.f32(0x0109_59f4)));
    }
    let value = f32::from_bits(store_float(value));
    let flipped: Vec4 = std::array::from_fn(|lane| {
        f32::from_bits(plane[lane].to_bits() ^ sign_mask[lane].to_bits())
    });
    let shape = e.mem.u32(t + 0xc);
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let supporting = f + 0x20;
        let along = f + 0x40;
        let against = f + 0x50;
        store_vec(e, along, plane);
        store_vec(e, against, flipped);
        e.vcall(shape, 8, &args![along, supporting]);
        let vertex = load_vec(e, supporting);
        let plane_now = load_vec(e, leaf + TRIANGLE_PLANE);
        let products = mul_ps(plane_now, vertex);
        let distance = (products[2] + plane_now[3]) + (products[1] + products[0]);
        let condition = fcom_ah(f64::from(value), f64::from(distance));
        if condition & 0x41 == 0 {
            return 1.0;
        }
        e.vcall(shape, 8, &args![against, supporting]);
        let vertex = load_vec(e, supporting);
        let plane_now = load_vec(e, leaf + TRIANGLE_PLANE);
        let products = mul_ps(plane_now, vertex);
        let distance = (products[2] + plane_now[3]) + (products[1] + products[0]);
        let lower = e.mem.f32(ZERO_LANES) - value;
        let condition = fcom_ah(f64::from(lower), f64::from(distance));
        if !parity_even(condition & 0x05) {
            return 1.0;
        }
        let flag = u32::from(e.mem.u8(t + 0x11));
        let query = f + 0x18;
        e.mem.set_u32(query, 0x010e_adb4);
        e.mem.set_u32(query + 4, leaf);
        let other = e.mem.u32(t + 8);
        let answer = e.vcall(other, 4, &args![shape, query, flag]).f32();
        let limit = x87_quiet(e.mem.f32(t + 4));
        let condition = fcom_ah(f64::from(limit), f64::from(x87_quiet(answer)));
        if condition & 0x41 != 0 {
            return 1.0;
        }
        e.mem.set_u8(t + 0x10, 1);
        0.0
    })
}

// Typed from 00e221e0
pub fn hkgp_mesh_nearest_feature_policy_add_leaf(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    let t = this.addr();
    let triangle = e.mem.u32(node.addr() + 0x20);
    let v2 = e.mem.u32(triangle + 0x10);
    let v1 = e.mem.u32(triangle + 0xc);
    let v0 = e.mem.u32(triangle + 8);
    e.with_stack(0x20, |e, locals| {
        let result = e
            .call(
                0x00de_9f10,
                &args![
                    t + 0x10,
                    v0 + VERTEX_POSITION,
                    v1 + VERTEX_POSITION,
                    v2 + VERTEX_POSITION,
                    locals,
                    locals.addr() + 0x10
                ],
            )
            .f32();
        let result = x87_quiet(result);
        let best = x87_quiet(e.mem.f32(t + 0x20));
        let condition = fcom_ah(f64::from(best), f64::from(result));
        if condition & 0x41 == 0 {
            e.mem.set_f32(t + 0x20, result);
            copy_vec(e, t + 0x30, locals.addr());
            copy_vec(e, t + 0x40, locals.addr() + 0x10);
            e.mem.set_u32(t + 0x50, triangle);
        }
    });
    x87_quiet(e.mem.f32(t + 0x20))
}

// Typed from 00e22270
pub fn hkgp_mesh_internals_triangle_overlap_add_leaf(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    let t = this.addr();
    let triangle = e.mem.u32(node.addr() + 0x20);
    let hit = e.with_stack(0x30, |e, local| {
        for slot in 0..3u32 {
            let vertex = e.mem.u32(triangle + 8 + 4 * slot);
            copy_vec(e, local.addr() + 0x10 * slot, vertex + VERTEX_POSITION);
        }
        e.call(0x00de_ab10, &args![t + 0x10, local]).u32()
    });
    let flag = u32::from(hit != 0);
    let word = e.mem.u32(t + 4) | flag;
    e.mem.set_u32(t + 4, word);
    if word != 0 {
        0.0
    } else {
        1.0
    }
}

// Typed from 00e22320
pub fn hkgp_mesh_internals_ray_caster_add_leaf(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    let t = this.addr();
    let triangle = e.mem.u32(node.addr() + 0x20);
    let epsilon = x87_quiet(e.mem.f32(0x0104_da4c));
    let plane = load_vec(e, triangle + TRIANGLE_PLANE);
    let direction = load_vec(e, t + 0x20);
    let denominator = sum_of_three(mul_ps(plane, direction));
    let squared = denominator * denominator;
    let condition = fcom_ah(f64::from(epsilon), f64::from(squared));
    if !parity_even(condition & 0x05) {
        let start = load_vec(e, t + 0x10);
        let along = mul_ps(plane, start);
        let upper = along[2] + plane[3];
        let lower = along[1] + along[0];
        let numerator = e.mem.f32(ZERO_LANES) - (upper + lower);
        let fraction = numerator / denominator;
        let hit = add_ps(mul_ps([fraction; 4], direction), start);
        let condition = fcom_ah(0.0, f64::from(fraction));
        if !parity_even(condition & 0x05) {
            let best = x87_quiet(e.mem.f32(t + 0x34));
            let condition = fcom_ah(f64::from(best), f64::from(fraction));
            if condition & 0x41 == 0 {
                let v0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
                let v1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
                let v2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
                let tolerance = x87_quiet_bits(e.mem.u32(0x010c_8440));
                let inside = e.with_stack(0x10, |e, point| {
                    store_vec(e, point.addr(), hit);
                    e.call(
                        CHECK_POINT_INSIDE_TRIANGLE,
                        &args![
                            point,
                            v0 + VERTEX_POSITION,
                            v1 + VERTEX_POSITION,
                            v2 + VERTEX_POSITION,
                            tolerance
                        ],
                    )
                    .bool()
                });
                if inside {
                    e.mem.set_f32(t + 0x34, x87_quiet(fraction));
                    e.mem.set_u32(t + 0x30, triangle);
                }
            }
        }
    }
    x87_quiet(e.mem.f32(t + 0x34))
}

// Typed from 00e22450
pub fn hk_gsk_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    scalar_deleting_with_operator_delete(e, this, flags, 0x010e_adfc)
}

// Typed from 00e22480
pub fn shape_bridge_convert_vertex_ids_to_vertices(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    out: u32,
) -> u32 {
    let one = e.mem.f32(0x0101_2068);
    let zero = e.mem.f32(0x0101_1d78);
    e.with_stack(0x10, |e, vector| {
        store_vec(e, vector.addr(), [one, zero, zero, zero]);
        e.vcall(this.addr(), 4, &args![vector, out]).u32()
    })
}

// Typed from 00e224d0
pub fn convex_overlap_impl_check_overlap(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    limit: f32,
) -> bool {
    let distance = e.vcall(this.addr(), 4, &args![first, second, 1u32]).st0;
    let condition = fcom_ah(f64::from(x87_quiet(limit)), distance);
    condition & 0x01 == 0
}

// Typed from 00e22500
pub fn hkgp_mesh_iconvex_overlap_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    scalar_deleting_with_operator_delete(e, this, flags, 0x010e_ad08)
}

// Typed from 00e22520
pub fn hk_gsk_shape_convert_vertex_ids_to_vertices(
    e: &mut Engine,
    _unused_this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
    assertion_report(e, 0x010e_ae6c, 0x50cc_4da8, 0x010e_ae18, 0x2c, 0x00e2_256b);
}

// Typed from 00e22580
pub fn hkgp_mesh_prism_policy_add_hit(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) -> bool {
    let t = this.addr();
    let prism_a = e.mem.u32(first.addr() + 0x20);
    let prism_b = e.mem.u32(second.addr() + 0x20);
    let calls = e.mem.u32(t + 4);
    e.mem.set_u32(t + 4, calls.wrapping_add(1));
    for slot_a in 0..3u32 {
        for slot_b in 0..3u32 {
            let vertex_a = e.mem.u32(prism_a + 8 + 4 * slot_a);
            if vertex_a == e.mem.u32(prism_b + 8 + 4 * slot_b) {
                return true;
            }
        }
    }
    let pairs = e.mem.u32(t + 8);
    e.mem.set_u32(t + 8, pairs.wrapping_add(1));
    let checker = e.mem.u32(t + 0xc);
    let overlap = e.with_stack(0x10, |e, frame| {
        let shape_b = frame.addr();
        let shape_a = frame.addr() + 8;
        e.mem.set_u32(shape_b, 0x010e_aea4);
        e.mem.set_u32(shape_a, 0x010e_aea4);
        e.mem.set_u32(shape_a + 4, prism_a);
        e.mem.set_u32(shape_b + 4, prism_b);
        e.vcall(checker, 8, &args![shape_a, shape_b, 0.0f32]).bool()
    });
    if overlap {
        for prism in [prism_a, prism_b] {
            for slot in 0..3u32 {
                let vertex = e.mem.u32(prism + 8 + 4 * slot);
                e.mem.set_f32(vertex + 0x3c, 0.0);
            }
        }
    }
    false
}

// Typed from 00e226b0
pub fn hkgp_mesh_prism_shape_get_supporting_vertex(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
    out: Ptr,
) {
    let prism = e.mem.u32(this.addr() + 4);
    let direction = load_vec(e, direction.addr());
    let first = e.mem.u32(prism + 8);
    let mut start = load_vec(e, first + VERTEX_POSITION);
    start[3] = f32::from_bits(0x3f00_0000);
    store_vec(e, out.addr(), start);
    let mut best = sum_of_three(mul_ps(direction, start));
    for index in 1..6u32 {
        let vertex = e.mem.u32(prism + 8 + 4 * (index >> 1));
        let mut candidate = load_vec(e, vertex + VERTEX_POSITION);
        if index & 1 != 0 {
            let spread = load_vec(e, vertex + 0x30);
            let step = load_vec(e, vertex + 0x20);
            let offset = mul_ps([spread[1]; 4], step);
            candidate = add_ps(offset, candidate);
        }
        let tag = index | 0x3f00_0000;
        candidate[3] = f32::from_bits(tag);
        let value = sum_of_three(mul_ps(direction, candidate));
        let condition = fcom_ah(f64::from(best), f64::from(value));
        if !parity_even(condition & 0x05) {
            store_vec(e, out.addr(), candidate);
            best = value;
            e.mem.set_u32(out.addr() + 0xc, tag);
        }
    }
}

// Typed from 00e227f0
pub fn hkgp_mesh_prism_shape_get_bounding_box(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let prism = e.mem.u32(this.addr() + 4);
    e.with_stack(0x60, |e, local| {
        for index in 0..6u32 {
            let vertex = e.mem.u32(prism + 8 + 4 * (index >> 1));
            let mut point = load_vec(e, vertex + VERTEX_POSITION);
            if index & 1 != 0 {
                let spread = load_vec(e, vertex + 0x30);
                let step = load_vec(e, vertex + 0x20);
                let offset = mul_ps([spread[1]; 4], step);
                point = add_ps(offset, point);
            }
            point[3] = f32::from_bits(index | 0x3f00_0000);
            store_vec(e, local.addr() + 0x10 * index, point);
        }
        e.call(CALC_AABB, &args![local, 6u32, out]);
    });
    out
}

// Typed from 00e22970
pub fn hk_array_raw_triangle_append(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    source: u32,
    count: i32,
) {
    let array = this.addr();
    let new_size = array_reserve_for_append(e, allocator, array, count, 0x30);
    let size = e.mem.u32(array + 4);
    let mut destination = size.wrapping_mul(0x30).wrapping_add(e.mem.u32(array));
    let mut from = source;
    let mut remaining = count;
    while remaining > 0 {
        if destination != 0 {
            for word in 0..12 {
                let value = e.mem.u32(from + 4 * word);
                e.mem.set_u32(destination + 4 * word, value);
            }
        }
        destination = destination.wrapping_add(0x30);
        from = from.wrapping_add(0x30);
        remaining -= 1;
    }
    e.mem.set_i32(array + 4, new_size);
}

// Typed from 00e22d50
pub fn hkgp_mesh_welding_policy_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    scalar_deleting_with_router(e, this, flags, 0x010c_d664, 0x30)
}

// Typed from 00e22d80
pub fn hkgp_mesh_collide_shape_triangle_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    scalar_deleting_with_router(e, this, flags, 0x010c_d664, 0x14)
}

// Typed from 00e22db0
pub fn hkgp_mesh_nearest_feature_policy_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    scalar_deleting_with_router(e, this, flags, 0x010c_d664, 0x60)
}

// Typed from 00e22de0
pub fn convex_overlap_impl_distance(
    e: &mut Engine,
    _this: u32,
    first: u32,
    second: u32,
    flag: u8,
) -> f32 {
    let count = e.mem.u32(OVERLAP_QUERY_COUNTER).wrapping_add(1);
    e.mem.set_u32(OVERLAP_QUERY_COUNTER, count);
    e.with_stack(0x1f0, |e, frame| {
        let s = frame.addr();
        e.mem.set_u32(s + 0xc, second);
        e.mem.set_u32(s, 0x010e_ae0c);
        e.mem.set_u32(s + 8, 0x010e_ae0c);
        copy_vec(e, s + 0x10, 0x0126_8370);
        e.mem.set_u32(s + 4, first);
        copy_vec(e, s + 0x20, 0x0126_8380);
        e.mem.set_u32(s + 0x50, s);
        copy_vec(e, s + 0x30, 0x0126_8390);
        e.mem.set_u32(s + 0x54, s + 8);
        copy_vec(e, s + 0x40, 0x0126_83a0);
        let largest = e.mem.u32(LARGEST_FLOAT);
        e.mem.set_u32(s + 0x60, largest);
        e.mem.set_u32(s + 0x64, 0);
        e.mem.set_u32(s + 0x68, 0);
        e.mem.set_u32(s + 0x6c, 0);
        e.mem.set_u32(s + 0xa8, u32::from(flag == 0));
        let found = e
            .call(
                GSK_CLOSEST_POINT,
                &args![s + 0x90, s + 0x10, 0u32, s + 0x70],
            )
            .u32();
        if found == 0 {
            x87_quiet(e.mem.f32(s + 0x7c))
        } else {
            x87_quiet(e.mem.f32(SMALLEST_FLOAT))
        }
    })
}

// Typed from 00e230f0
pub fn mesh_check_consistency(e: &mut Engine, this: Ptr, check_vertices: u8) -> u32 {
    let t = this.addr();
    e.with_stack(0x18, |e, frame| {
        let vertices = frame.addr();
        let neighbours = frame.addr() + 0xc;
        local_hk_map(e, vertices);
        local_hk_map(e, neighbours);
        let code = 'check: {
            let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
            while triangle != 0 {
                for corner in 0..3u32 {
                    let slot = triangle + TRIANGLE_VERTEX_0 + 4 * corner;
                    let link = e.mem.u32(slot + 0xc);
                    let edge = link & 3;
                    let neighbour = link & 0xffff_fffc;
                    let vertex = e.mem.u32(slot);
                    let seen = e.call(HK_MAP_FIND_KEY, &args![vertices, vertex]).i32();
                    if seen > e.mem.i32(vertices + 8) {
                        let mut candidate = e.mem.u32(t + MESH_VERTEX_HEAD);
                        while candidate != 0 && candidate != vertex {
                            candidate = e.mem.u32(candidate + ELEMENT_NEXT);
                        }
                        if candidate == 0 {
                            break 'check 2;
                        }
                        let allocator = memory_allocator(e);
                        e.call(HK_MAP_INSERT, &args![vertices, allocator, vertex, vertex]);
                    }
                    let next_slot = triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(corner);
                    if e.mem.u32(slot) == e.mem.u32(next_slot) {
                        break 'check 7;
                    }
                    if neighbour == 0 {
                        continue;
                    }
                    if triangle == neighbour {
                        break 'check 6;
                    }
                    let seen = e.call(HK_MAP_FIND_KEY, &args![neighbours, neighbour]).i32();
                    if seen > e.mem.i32(neighbours + 8) {
                        let mut candidate = e.mem.u32(t + MESH_TRIANGLE_HEAD);
                        while candidate != 0 && candidate != neighbour {
                            candidate = e.mem.u32(candidate + ELEMENT_NEXT);
                        }
                        if candidate == 0 {
                            break 'check 3;
                        }
                        let allocator = memory_allocator(e);
                        e.call(
                            HK_MAP_INSERT,
                            &args![neighbours, allocator, neighbour, neighbour],
                        );
                    }
                    if e.mem.u32(slot)
                        != e.mem
                            .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * next_corner(edge))
                        || e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * edge)
                            != e.mem.u32(next_slot)
                    {
                        break 'check 5;
                    }
                    if e.mem
                        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous_corner(corner))
                        == e.mem
                            .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * previous_corner(edge))
                    {
                        break 'check 4;
                    }
                }
                triangle = e.mem.u32(triangle + ELEMENT_NEXT);
            }
            if check_vertices != 0
                && e.mem.u32(vertices + 4) & 0x7fff_ffff != e.mem.u32(t + MESH_VERTEX_COUNT)
            {
                break 'check 1;
            }
            0
        };
        finish_local_hk_map(e, neighbours);
        finish_local_hk_map(e, vertices);
        code
    })
}

// Typed from 00e23800
pub fn hkgp_mesh_internals_simple_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let t = this.addr();
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(t + 0xc);
    e.mem.set_u32(t + 8, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(t + 4);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(t + 4, 0);
    e.mem.set_u32(t + 0xc, 0x8000_0000);
    e.mem.set_u32(t, 0x010c_d664);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00e23b50
pub fn hkgp_abstract_mesh_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, 0x010e_af50);
    typed_call!(
        FAMILY,
        0x00e2_34e0,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0xa08_pool(
            e,
            Ptr::<()>::new(t + MESH_TRIANGLE_POOL)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_3860,
        crate::havok::callback_ops::hkgpmesh::destroys_a_0xa08_pool(
            e,
            Ptr::<()>::new(t + MESH_TRIANGLE_POOL)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_34e0,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0xa08_pool(
            e,
            Ptr::<()>::new(t + MESH_VERTEX_POOL)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_3860,
        crate::havok::callback_ops::hkgpmesh::destroys_a_0xa08_pool(
            e,
            Ptr::<()>::new(t + MESH_VERTEX_POOL)
        )
    );
    e.mem.set_u32(t, 0x0102_e388);
    if flags & 1 != 0 {
        let allocator = memory_allocator(e);
        let size = u32::from(e.mem.u16(t + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00e248b0
pub fn mesh_internals_create_ring(e: &mut Engine, triangle: u32, index: u32) -> u32 {
    if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * index) & 0xffff_fffc != 0 {
        return 0;
    }
    let allocator = memory_allocator(e);
    let ring = e.vcall(allocator, 4, &args![0xcu32]).u32();
    if ring != 0 {
        e.mem.set_u32(ring, 0);
        e.mem.set_u32(ring + 4, 0);
        e.mem.set_u32(ring + 8, 0x8000_0000);
    }
    let (mut current_triangle, mut current_index) = (triangle, index);
    loop {
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(ring + 8) & 0x3fff_ffff;
        if e.mem.u32(ring + 4) == capacity {
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(ring),
                    0x40u32 as i32
                )
            );
        }
        let size = e.mem.u32(ring + 4);
        e.mem.set_u32(ring + 4, size.wrapping_add(1));
        let entry = (size << 6).wrapping_add(e.mem.u32(ring));
        e.mem.set_u32(entry, current_triangle);
        e.mem.set_u32(entry + 4, current_index);
        let next = next_corner(current_index);
        if e.mem.u32(current_triangle + TRIANGLE_VERTEX_0 + 4 * next)
            == e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * index)
        {
            break;
        }
        current_index = next;
        while e
            .mem
            .u32(current_triangle + TRIANGLE_LINK_0 + 4 * current_index)
            & 0xffff_fffc
            != 0
        {
            let link = e
                .mem
                .u32(current_triangle + TRIANGLE_LINK_0 + 4 * current_index);
            current_triangle = link & 0xffff_fffc;
            current_index = next_corner(link & 3);
        }
        if current_index.wrapping_add(current_triangle) == index.wrapping_add(triangle) {
            break;
        }
    }
    let entry = |e: &Engine, ring: u32, position: u32, word: u32| {
        e.mem
            .u32(e.mem.u32(ring).wrapping_add(position.wrapping_mul(0x40)) + 4 * word)
    };
    let vertex = |e: &Engine, triangle: u32, corner: u32| {
        e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner)
    };
    let size = e.mem.i32(ring + 4);
    if size > 0 {
        let last = (size - 1) as u32;
        let last_next = next_corner(entry(e, ring, last, 1));
        let first_start = vertex(e, entry(e, ring, 0, 0), entry(e, ring, 0, 1));
        let last_end = vertex(e, entry(e, ring, last, 0), last_next);
        if first_start != last_end {
            e.mem.set_u32(ring + 4, 0);
        }
    }
    let size = e.mem.i32(ring + 4);
    let valid = if size >= 3 {
        true
    } else if size != 2 {
        false
    } else {
        let second_triangle = entry(e, ring, 1, 0);
        if second_triangle == 0 {
            true
        } else {
            let second_index = entry(e, ring, 1, 1);
            let first_triangle = entry(e, ring, 0, 0);
            let first_index = entry(e, ring, 0, 1);
            vertex(e, first_triangle, first_index)
                == vertex(e, second_triangle, next_corner(second_index))
                && vertex(e, first_triangle, next_corner(first_index))
                    == vertex(e, second_triangle, second_index)
        }
    };
    if valid {
        return ring;
    }
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(ring + 8);
    e.mem.set_u32(ring + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(ring);
        let bytes = (capacity & 0x3fff_ffff) << 6;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(ring, 0);
    e.mem.set_u32(ring + 8, 0x8000_0000);
    let allocator = memory_allocator(e);
    e.vcall(allocator, 8, &args![ring, 0xcu32]);
    0
}

// Typed from 00e24de0
pub fn hkgp_abstract_mesh_triangulator_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, 0x010e_b088);
    typed_call!(
        FAMILY,
        0x00e2_3a10,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0x488_pool(
            e,
            Ptr::<()>::new(t + MESH_TRIANGLE_POOL)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_3d70,
        crate::havok::callback_ops::hkgpmesh::destroys_a_0x488_pool(
            e,
            Ptr::<()>::new(t + MESH_TRIANGLE_POOL)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_39c0,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0x288_pool(
            e,
            Ptr::<()>::new(t + MESH_VERTEX_POOL)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_3cf0,
        crate::havok::callback_ops::hkgpmesh::destroys_a_0x288_pool(
            e,
            Ptr::<()>::new(t + MESH_VERTEX_POOL)
        )
    );
    e.mem.set_u32(t, 0x0102_e388);
    if flags & 1 != 0 {
        let allocator = memory_allocator(e);
        let size = u32::from(e.mem.u16(t + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00e27df0
pub fn hkgp_triangulator_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, 0x010e_b0e0);
    e.call(0x00e2_75d0, &args![this, 1u32]);
    typed_call!(
        FAMILY,
        0x00e2_3c70,
        crate::havok::callback_ops::hkgpmesh::destroys_a_0x388_pool(e, Ptr::<()>::new(t + 0x250))
    );
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(t + 0x48);
    e.mem.set_u32(t + 0x44, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(t + 0x40);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(8);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(t + 0x40, 0);
    e.mem.set_u32(t + 0x48, 0x8000_0000);
    e.mem.set_u32(t + 8, 0x010e_b088);
    typed_call!(
        FAMILY,
        0x00e2_3a10,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0x488_pool(
            e,
            Ptr::<()>::new(t + 0x28)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_3d70,
        crate::havok::callback_ops::hkgpmesh::destroys_a_0x488_pool(e, Ptr::<()>::new(t + 0x28))
    );
    typed_call!(
        FAMILY,
        0x00e2_39c0,
        crate::havok::callback_ops::hkgpmesh::releases_the_blocks_of_a_0x288_pool(
            e,
            Ptr::<()>::new(t + 0x10)
        )
    );
    typed_call!(
        FAMILY,
        0x00e2_3cf0,
        crate::havok::callback_ops::hkgpmesh::destroys_a_0x288_pool(e, Ptr::<()>::new(t + 0x10))
    );
    e.mem.set_u32(t + 8, 0x0102_e388);
    e.mem.set_u32(t, 0x0102_e388);
    if flags & 1 != 0 {
        let allocator = memory_allocator(e);
        let size = u32::from(e.mem.u16(t + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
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
