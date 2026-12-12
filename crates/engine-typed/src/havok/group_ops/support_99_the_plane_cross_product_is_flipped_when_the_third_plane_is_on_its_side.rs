use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SIGN_MASK: u32 = 0x010c_44d0;
fn plane_at(e: &Engine, planes: u32, index: u32) -> Vec4 {
    let data = e.mem.u32(planes);
    load_vec4(e, data.wrapping_add(index << 4))
}
fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
}
fn load_bits(e: &Engine, at: u32) -> [u32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.u32(at + 4 * i))
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
type Vec4 = [f32; 4];
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn rotate_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
fn rotate_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}
const DETERMINANT_TOLERANCE: u32 = 0x0104_da4c;
const NEGATIVE_ZERO: u32 = 0x010c_4990;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn cross_form(p: Vec4, q: Vec4) -> Vec4 {
    sub4(
        mul4(rotate_c9(p), rotate_d2(q)),
        mul4(rotate_d2(p), rotate_c9(q)),
    )
}
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
const FAR_DISTANCE: u32 = 0x010b_9be8;
const SIDE_TOLERANCE: u32 = 0x010c_8440;
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
const FACING_LIMIT: u32 = 0x0109_afc4;
const LARGEST_FLOAT: u32 = 0x0104_da48;
const TIE_TOLERANCE: u32 = 0x0103_2980;
const ZERO_VECTOR: u32 = 0x010c_7160;
fn push_record(e: &mut Engine, array: u32, from: u32, words: u32) {
    make_room(e, array, words * 4);
    let slot = e
        .mem
        .u32(array + 4)
        .wrapping_mul(words * 4)
        .wrapping_add(e.mem.u32(array));
    if slot != 0 {
        for word in 0..words {
            let value = e.mem.u32(from + 4 * word);
            e.mem.set_u32(slot + 4 * word, value);
        }
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn make_room(e: &mut Engine, array: u32, element: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element as i32
            )
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const WINDOW: u32 = 0x0101_6408;
fn container_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn release_storage(e: &mut Engine, array: u32, unit_shift: u32) {
    let allocator = container_allocator(e);
    let capacity = e.mem.u32(array + 8);
    let data = e.mem.u32(array);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & CAPACITY_MASK) << unit_shift;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
const PAIR_DOT_LIMIT: u32 = 0x0106_b9e8;
const SMALLEST_FLOAT: u32 = 0x0104_e148;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x14)
}
const KEY_COMPARE: u32 = 0x00dd_6ea0;
// Typed from 00dd62e0
pub fn the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side(
    e: &mut Engine,
    planes: u32,
    i: i32,
    j: i32,
    k: i32,
    out: u32,
) {
    let a = plane_at(e, planes, j as u32);
    let b = plane_at(e, planes, i as u32);
    let n = sub4(
        mul4(rotate_d2(a), rotate_c9(b)),
        mul4(rotate_c9(a), rotate_d2(b)),
    );
    store_vec4(e, out, n);
    let c = plane_at(e, planes, k as u32);
    let along = sum3(mul4(c, n));
    let flags = compare_flags(0.0, x87_m32(along.to_bits()));
    if !test_parity_even(flags, 5) {
        let mask = load_bits(e, SIGN_MASK);
        for lane in 0..4 {
            let bits = n[lane].to_bits() ^ mask[lane];
            e.mem.set_u32(
                out + 4 * u32::try_from(lane).expect("index fits in a game word"),
                bits,
            );
        }
    }
}

// Typed from 00dd6380
pub fn three_planes_meet_in_a_point_and_parallel_ones_do_not(
    e: &mut Engine,
    planes: u32,
    ia: i32,
    ib: i32,
    ic: i32,
    out: u32,
) -> u32 {
    let c = plane_at(e, planes, ic as u32);
    let b = plane_at(e, planes, ib as u32);
    let x1 = cross_form(b, c);
    let a = plane_at(e, planes, ia as u32);
    let x2 = cross_form(c, a);
    let x3 = cross_form(a, b);
    let det = sum3(mul4(a, x1));
    let det_loaded = x87_load32(det.to_bits());
    let magnitude = store_float(det_loaded.abs());
    let tolerance = x87_m32(e.mem.u32(DETERMINANT_TOLERANCE));
    let flags = compare_flags(x87_load32(magnitude), tolerance);
    if !test_parity_even(flags, 5) {
        return 1;
    }
    let inverse = f32::from_bits(store_float(rounded(1.0 / det_loaded)));
    let negative_zero = f32::from_bits(e.mem.u32(NEGATIVE_ZERO));
    let zero = f32::from_bits(e.mem.u32(ZERO_FLOAT));
    let lane = |p: Vec4| negative_zero - p[3];
    let v: Vec4 = [lane(a), lane(b), lane(c), zero];
    let sum = add4(
        add4(mul4([v[1]; 4], x2), mul4([v[0]; 4], x1)),
        mul4([v[2]; 4], x3),
    );
    store_vec4(e, out, sum);
    store_vec4(e, out, mul4([inverse; 4], sum));
    e.mem.set_i32(out + 0x10, ia);
    e.mem.set_i32(out + 0x14, ib);
    e.mem.set_i32(out + 0x18, ic);
    if ia > ib {
        e.mem.set_i32(out + 0x10, ib);
        e.mem.set_i32(out + 0x14, ia);
    }
    0
}

// Typed from 00dd6510
pub fn the_two_ends_of_an_edge_are_found_along_the_direction(
    e: &mut Engine,
    direction: u32,
    planes: u32,
    i1: i32,
    i2: i32,
    out_b: u32,
    out_a: u32,
) -> u32 {
    let none = 0xffff_ffffu32;
    for offset in [0x10u32, 0x14, 0x18] {
        e.mem.set_u32(out_b + offset, none);
    }
    for offset in [0x10u32, 0x14, 0x18] {
        e.mem.set_u32(out_a + offset, none);
    }
    let mut seeded = false;
    if e.mem.i32(planes + 4) > 0 {
        // The exe aligns ESP, then `SUB ESP,0x54` and three pushes: a 0x60-byte frame, the hit at
        // +0x40 (00dd6574).
        with_aligned_frame(e, 0x60, |e, frame| {
            let hit = frame + 0x40;
            let mut i = 0i32;
            loop {
                if i != i1 && i != i2 && typed_call!(FAMILY,0x00dd_6380, crate::havok::group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::three_planes_meet_in_a_point_and_parallel_ones_do_not(e, planes, i1, i2, i, hit)) == 0 {
                    let vertex = load_vec4(e, hit);
                    if !seeded {
                        let far = f32::from_bits(e.mem.u32(FAR_DISTANCE));
                        let along = load_vec4(e, direction);
                        let seed = add4(mul4([far; 4], along), vertex);
                        store_vec4(e, out_a, seed);
                        let mask = load_bits(e, SIGN_MASK);
                        for lane in 0..4 {
                            let bits = seed[lane].to_bits() ^ mask[lane];
                            e.mem.set_u32(out_b + 4 * u32::try_from(lane).expect("index fits in a game word"), bits);
                        }
                        seeded = true;
                    }
                    let tolerance = x87_load32(e.mem.u32(SIDE_TOLERANCE));
                    let indices = [0x10u32, 0x14, 0x18].map(|o| e.mem.u32(hit + o));
                    for out in [out_a, out_b] {
                        let plane = plane_at(e, planes, i as u32);
                        let current = load_vec4(e, out);
                        let side = sum3(mul4(sub4(current, vertex), plane));
                        let flags = compare_flags(tolerance, x87_m32(side.to_bits()));
                        if !test_parity_even(flags, 5) {
                            store_vec4(e, out, vertex);
                            for (offset, index) in [0x10u32, 0x14, 0x18].into_iter().zip(indices) {
                                e.mem.set_u32(out + offset, index);
                            }
                        }
                    }
                }
                i += 1;
                if i >= e.mem.i32(planes + 4) {
                    break;
                }
            }
        });
    }
    if e.mem.u32(out_b + 0x10) == none {
        let first = e.mem.u32(out_a + 0x10);
        if first == none {
            return 1;
        }
        for offset in [0x10u32, 0x14, 0x18] {
            let word = e.mem.u32(out_a + offset);
            e.mem.set_u32(out_b + offset, word);
        }
    }
    if e.mem.u32(out_a + 0x10) == none {
        let first = e.mem.u32(out_b + 0x10);
        if first == none {
            return 1;
        }
        for offset in [0x10u32, 0x14, 0x18] {
            let word = e.mem.u32(out_b + offset);
            e.mem.set_u32(out_a + offset, word);
        }
    }
    0
}

// Typed from 00dd66d0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_nearest_plane_along_the_direction_gives_the_vertex_record(
    e: &mut Engine,
    out_flag: u32,
    direction: u32,
    planes: u32,
    i1: i32,
    i2: i32,
    point: u32,
    results: u32,
) -> u32 {
    let mut best = x87_quiet_bits(e.mem.u32(LARGEST_FLOAT));
    let mut found = 0u8;
    if e.mem.i32(planes + 4) > 0 {
        // The exe aligns ESP, then `SUB ESP,0x54` and three pushes: a 0x60-byte frame, the hit at
        // +0x40 (00dd67cb).
        with_aligned_frame(e, 0x60, |e, frame| {
            let hit = frame + 0x40;
            let mut i = 0i32;
            let mut offset = 0u32;
            loop {
                if i != i1 && i != i2 {
                    let data = e.mem.u32(planes);
                    let plane = load_vec4(e, data.wrapping_add(offset));
                    let along = load_vec4(e, direction);
                    let dot = sum3(mul4(plane, along));
                    let limit = x87_load32(e.mem.u32(FACING_LIMIT));
                    let dot_loaded = x87_load32(dot.to_bits());
                    let flags = compare_flags(dot_loaded, limit);
                    if flags & 0x41 == 0 {
                        e.mem.set_u32(point + 0xc, 1.0f32.to_bits());
                        let data = e.mem.u32(planes);
                        let position = load_vec4(e, point);
                        let normal = load_vec4(e, data.wrapping_add(offset));
                        let product = mul4(normal, position);
                        let pairs = add4(shufps(product, product, 0x4e), product);
                        let total = add4(shufps(pairs, pairs, 0xb1), pairs)[0];
                        let zero = f32::from_bits(e.mem.u32(ZERO_VECTOR));
                        let negated = zero - total;
                        let magnitude = store_float(dot_loaded.abs());
                        let distance = store_float(rounded(
                            x87_load32(negated.to_bits()) / x87_m32(magnitude),
                        ));
                        let tolerance = e.mem.f64(TIE_TOLERANCE);
                        let reach = rounded(x87_load32(best) + tolerance);
                        let flags = compare_flags(reach, x87_load32(distance));
                        if flags & 0x41 == 0 && typed_call!(FAMILY,0x00dd_6380, crate::havok::group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::three_planes_meet_in_a_point_and_parallel_ones_do_not(e, planes, i1, i2, i, hit)) == 0 {
                            found = 1;
                            let difference =
                                store_float(rounded(x87_load32(distance) -  x87_m32(best)));
                            let size = store_float(x87_load32(difference).abs());
                            let flags = compare_flags(x87_load32(size), tolerance);
                            if test_parity_even(flags, 5) {
                                e.mem.set_u32(results + 4, 0);
                                push_record(e, results, hit, 8);
                                best = x87_quiet_bits(distance);
                            } else {
                                push_record(e, results, hit, 8);
                            }
                        }
                    }
                }
                i += 1;
                offset = offset.wrapping_add(0x10);
                if i >= e.mem.i32(planes + 4) {
                    break;
                }
            }
        });
    }
    e.mem.set_u8(out_flag, found);
    out_flag
}

// Typed from 00dd68d0
pub fn vertices_within_the_tolerance_of_a_kept_one_are_dropped(
    e: &mut Engine,
    tolerance: f32,
    array: u32,
    out_count: u32,
) {
    let data = e.mem.u32(array);
    let mut remaining = e.mem.i32(array + 4).wrapping_sub(1);
    let mut source = data;
    let mut kept_end = data;
    let mut scan = data.wrapping_sub(0x10);
    if remaining >= 0 {
        let tolerance = x87_load32(tolerance.to_bits());
        let window = e.mem.f64(WINDOW);
        loop {
            let mut keep = true;
            if scan >= e.mem.u32(array) {
                let first_lane = x87_load32(e.mem.u32(source));
                let lowest = rounded(first_lane - window);
                let mut at = scan;
                loop {
                    let flags = compare_flags(x87_load32(e.mem.u32(at)), lowest);
                    if !test_parity_even(flags, 5) {
                        break;
                    }
                    let difference = sub4(load_vec4(e, at), load_vec4(e, source));
                    let squared = sum3(mul4(difference, difference));
                    let flags = compare_flags(x87_load32(squared.to_bits()), tolerance);
                    if !test_parity_even(flags, 5) {
                        keep = false;
                        let mut inner = remaining.wrapping_sub(1);
                        if inner >= 0 {
                            let matched = load_vec4(e, at);
                            loop {
                                let next = load_vec4(e, source + 0x10);
                                let difference = sub4(matched, next);
                                let squared = sum3(mul4(difference, difference));
                                let flags = compare_flags(x87_load32(squared.to_bits()), tolerance);
                                if test_parity_even(flags, 5) {
                                    break;
                                }
                                source = source.wrapping_add(0x10);
                                remaining = remaining.wrapping_sub(1);
                                inner = inner.wrapping_sub(1);
                                if inner < 0 {
                                    break;
                                }
                            }
                        }
                        break;
                    }
                    at = at.wrapping_sub(0x10);
                    if at < e.mem.u32(array) {
                        break;
                    }
                }
            }
            if keep {
                let vector = load_vec4(e, source);
                store_vec4(e, kept_end, vector);
                kept_end = kept_end.wrapping_add(0x10);
                scan = scan.wrapping_add(0x10);
            }
            source = source.wrapping_add(0x10);
            remaining = remaining.wrapping_sub(1);
            if remaining < 0 {
                break;
            }
        }
    }
    let count = (kept_end.wrapping_sub(e.mem.u32(array)) as i32) >> 4;
    e.mem.set_i32(out_count, count);
    let allocator = container_allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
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
    e.mem.set_i32(array + 4, count);
}

// Typed from 00dd6a10
pub fn a_known_edge_ends_the_walk_at_once(
    e: &mut Engine,
    edge: u32,
    planes: u32,
    edges: u32,
    results: u32,
) {
    visit_a_known_edge_ends_the_walk_at_once(e, edge, planes, edges, results)
}

fn visit_a_known_edge_ends_the_walk_at_once(
    e: &mut Engine,
    edge: u32,
    planes: u32,
    edges: u32,
    results: u32,
) {
    let count = e.mem.i32(edges + 4);
    if count > 0 {
        let first = e.mem.u32(edge);
        let mut record = e.mem.u32(edges);
        let mut index = 0i32;
        loop {
            let a = e.mem.u32(record);
            let b = e.mem.u32(record + 4);
            let matched = (a == first && b == e.mem.u32(edge + 4))
                || (b == e.mem.u32(edge) && a == e.mem.u32(edge + 4));
            if matched && index != -1 {
                return;
            }
            if matched {
                break;
            }
            index += 1;
            record = record.wrapping_add(0x20);
            if index >= e.mem.i32(edges + 4) {
                break;
            }
        }
    }
    push_record(e, edges, edge, 8);
    // The exe aligns ESP, then `SUB ESP,0x54` and three pushes: a 0x60-byte frame with the
    // result array at +0x14 (00dd6aac), the flag byte at +0xf (00dd6aba), the edge records at
    // +0x20 and +0x40 (00dd6b3b..00dd6b4d, 00dd6b7b..00dd6b8d).
    with_aligned_frame(e, 0x60, |e, frame| {
        let local = frame + 0x14;
        e.mem.set_u32(local, 0);
        e.mem.set_u32(local + 4, 0);
        e.mem.set_u32(local + 8, 0x8000_0000);
        let flag = frame + 0xf;
        let i1 = e.mem.i32(edge);
        let i2 = e.mem.i32(edge + 4);
        let point = e.mem.u32(edge + 8);
        let status = typed_call!(FAMILY,0x00dd_66d0, crate::havok::group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::the_nearest_plane_along_the_direction_gives_the_vertex_record(e, flag, edge + 0x10, planes, i1, i2, point, local));
        if e.mem.u8(status) != 0 {
            let first_record = e.mem.u32(local);
            make_room(e, results, 0x10);
            let vector = load_vec4(e, first_record);
            let slot = e
                .mem
                .u32(results + 4)
                .wrapping_mul(0x10)
                .wrapping_add(e.mem.u32(results));
            store_vec4(e, slot, vector);
            let size = e.mem.u32(results + 4);
            e.mem.set_u32(results + 4, size.wrapping_add(1));
            if e.mem.i32(local + 4) > 0 {
                let mut index = 0i32;
                let mut offset = 0u32;
                loop {
                    let record = e.mem.u32(local).wrapping_add(offset);
                    let w4 = e.mem.i32(record + 0x10);
                    let w5 = e.mem.i32(record + 0x14);
                    let w6 = e.mem.i32(record + 0x18);
                    let first_edge = frame + 0x20;
                    e.mem.set_i32(first_edge, w4);
                    e.mem.set_i32(first_edge + 4, w6);
                    e.mem.set_u32(first_edge + 8, record);
                    typed_call!(FAMILY,0x00dd_62e0, crate::havok::group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side(e, planes, w4, w6, w5, first_edge + 0x10));
                    visit_a_known_edge_ends_the_walk_at_once(e, first_edge, planes, edges, results);
                    let record = e.mem.u32(local).wrapping_add(offset);
                    let w4 = e.mem.i32(record + 0x10);
                    let w5 = e.mem.i32(record + 0x14);
                    let w6 = e.mem.i32(record + 0x18);
                    let second_edge = frame + 0x40;
                    e.mem.set_i32(second_edge, w5);
                    e.mem.set_i32(second_edge + 4, w6);
                    e.mem.set_u32(second_edge + 8, record);
                    typed_call!(FAMILY,0x00dd_62e0, crate::havok::group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side(e, planes, w5, w6, w4, second_edge + 0x10));
                    visit_a_known_edge_ends_the_walk_at_once(
                        e,
                        second_edge,
                        planes,
                        edges,
                        results,
                    );
                    index += 1;
                    offset = offset.wrapping_add(0x20);
                    if index >= e.mem.i32(local + 4) {
                        break;
                    }
                }
            }
        }
        release_storage(e, local, 5);
    });
}

// Typed from 00dd6c10
pub fn the_first_edge_of_the_cube_is_found_from_the_planes(
    e: &mut Engine,
    planes: u32,
    out_i: u32,
    out_j: u32,
    out_a: u32,
    out_b: u32,
) -> u32 {
    // The exe aligns ESP, then `SUB ESP,0x154` and three pushes: a 0x160-byte frame with the
    // tried-pairs array at +0x50, its 0x20 inline pairs at +0x5c (00dd6c21..00dd6c32), and the
    // cross product at +0x40 (00dd6dc4).
    with_aligned_frame(e, 0x160, |e, frame| {
        let tried = frame + 0x50;
        e.mem.set_u32(tried, tried + 0xc);
        e.mem.set_u32(tried + 4, 0);
        e.mem.set_u32(tried + 8, 0x8000_0020);
        let cross_at = frame + 0x40;
        let result = 'rounds: loop {
            let mut best_i = 0xffff_ffffu32;
            let mut best_j = 0xffff_ffffu32;
            let mut best = x87_quiet_bits(e.mem.u32(SMALLEST_FLOAT));
            let limit = e.mem.f64(PAIR_DOT_LIMIT);
            let mut count = e.mem.i32(planes + 4);
            if count < 1 {
                break 'rounds 1;
            }
            let mut i = 0i32;
            let mut i_offset = 0u32;
            loop {
                let next = i + 1;
                if next < count {
                    let mut j = next;
                    let mut j_offset = i_offset.wrapping_add(0x10);
                    loop {
                        let data = e.mem.u32(planes);
                        let pj = load_vec4(e, data.wrapping_add(j_offset));
                        let pi = load_vec4(e, data.wrapping_add(i_offset));
                        let dot = sum3(mul4(pi, pj));
                        let dot_loaded = x87_load32(dot.to_bits());
                        let above_best = compare_flags(x87_load32(best), dot_loaded);
                        let below_limit = compare_flags(dot_loaded, limit);
                        if !test_parity_even(above_best, 5) && !test_parity_even(below_limit, 5) {
                            let size = e.mem.i32(tried + 4);
                            let pairs = e.mem.u32(tried);
                            let mut seen = false;
                            if size > 0 {
                                let mut k = 0i32;
                                loop {
                                    let at = pairs.wrapping_add((k as u32).wrapping_mul(8));
                                    if e.mem.u32(at) == i as u32 && e.mem.u32(at + 4) == j as u32 {
                                        // Any match counts: the code's `-1` index test cannot hold.
                                        seen = true;
                                        break;
                                    }
                                    k += 1;
                                    if k >= size {
                                        break;
                                    }
                                }
                            }
                            if !seen {
                                best = store_float(dot_loaded);
                                e.mem.set_i32(out_i, i);
                                e.mem.set_i32(out_j, j);
                                best_i = i as u32;
                                best_j = j as u32;
                            }
                        }
                        j += 1;
                        j_offset = j_offset.wrapping_add(0x10);
                        if j >= e.mem.i32(planes + 4) {
                            break;
                        }
                    }
                }
                i_offset = i_offset.wrapping_add(0x10);
                count = e.mem.i32(planes + 4);
                i = next;
                if i >= count {
                    break;
                }
            }
            if best_i == 0xffff_ffff {
                break 'rounds 1;
            }
            make_room(e, tried, 8);
            let slot = e
                .mem
                .u32(tried)
                .wrapping_add(e.mem.u32(tried + 4).wrapping_mul(8));
            if slot != 0 {
                e.mem.set_u32(slot, best_i);
                e.mem.set_u32(slot + 4, best_j);
            }
            let j = e.mem.u32(out_j);
            let i = e.mem.u32(out_i);
            let size = e.mem.u32(tried + 4);
            e.mem.set_u32(tried + 4, size.wrapping_add(1));
            let pj = plane_at(e, planes, j);
            let pi = plane_at(e, planes, i);
            let cross = sub4(
                mul4(rotate_d2(pj), rotate_c9(pi)),
                mul4(rotate_c9(pj), rotate_d2(pi)),
            );
            store_vec4(e, cross_at, cross);
            let status = typed_call!(FAMILY,0x00dd_6510, crate::havok::group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::the_two_ends_of_an_edge_are_found_along_the_direction(e, cross_at, planes, i as i32, j as i32, out_b, out_a));
            if status == 1 {
                break 'rounds 1;
            }
            let side = {
                let a = load_vec4(e, out_a);
                let b = load_vec4(e, out_b);
                let cross = load_vec4(e, cross_at);
                sum3(mul4(sub4(b, a), cross))
            };
            let tolerance = x87_load32(e.mem.u32(SIDE_TOLERANCE));
            let flags = compare_flags(tolerance, x87_m32(side.to_bits()));
            if !test_parity_even(flags, 5) {
                break 'rounds 0;
            }
        };
        release_storage(e, tried, 3);
        result
    })
}

// Typed from 00dd6ea0
pub fn compares_the_words_the_pointers_lead_to(
    e: &mut Engine,
    out: Ptr,
    first: Ptr,
    second: Ptr,
) -> u32 {
    let first_word = e.mem.u32(first.addr());
    let second_word = e.mem.u32(second.addr());
    e.mem.set_u8(out.addr(), u8::from(first_word < second_word));
    out.addr()
}

// Typed from 00dd6ec0
pub fn the_keyed_object_is_released_and_cleared(e: &mut Engine, this: u32) {
    let keys = e.mem.u32(this);
    if keys != 0 {
        let count = e.mem.u32(this + 8);
        let allocator = heap_allocator(e);
        e.vcall(allocator, 8, &args![keys, count.wrapping_mul(4)]);
        let count = e.mem.u32(this + 8);
        let records = e.mem.u32(this + 4);
        let allocator = heap_allocator(e);
        e.vcall(allocator, 8, &args![records, count.wrapping_mul(0x48)]);
    }
    e.mem.set_u32(this, 0);
    e.mem.set_u32(this + 4, 0);
    e.mem.set_u32(this + 8, 0);
}

// Typed from 00dd6f20
pub fn keys_and_records_are_sorted_together(e: &mut Engine, this: u32) {
    let count = e.mem.i32(this + 8);
    if count <= 1 {
        return;
    }
    let allocator = heap_allocator(e);
    let pointers = e
        .vcall(allocator, 4, &args![(count as u32).wrapping_mul(4)])
        .u32();
    if e.mem.i32(this + 8) > 0 {
        let mut i = 0u32;
        loop {
            let keys = e.mem.u32(this);
            e.mem
                .set_u32(pointers + 4 * i, keys.wrapping_add(i.wrapping_mul(4)));
            i += 1;
            if i as i32 >= e.mem.i32(this + 8) {
                break;
            }
        }
    }
    let count = e.mem.i32(this + 8);
    if count > 1 {
        typed_call!(FAMILY,0x00dd_7d00, crate::havok::dispatch_ops::hkpworldoperationutil::hk_algorithm_quick_sort_recursive_hkp_simulation_island(e, pointers, 0u32 as i32, count - 1, KEY_COMPARE));
    }
    let count_for_keys = e.mem.u32(this + 8);
    let allocator = heap_allocator(e);
    let new_keys = e
        .vcall(allocator, 4, &args![count_for_keys.wrapping_mul(4)])
        .u32();
    let count_for_records = e.mem.u32(this + 8);
    let allocator = heap_allocator(e);
    let new_records = e
        .vcall(allocator, 4, &args![count_for_records.wrapping_mul(0x48)])
        .u32();
    if e.mem.i32(this + 8) > 0 {
        let mut j = 0u32;
        loop {
            let key_at = e.mem.u32(pointers + 4 * j);
            let key = e.mem.u32(key_at);
            e.mem.set_u32(new_keys + 4 * j, key);
            let old_keys = e.mem.u32(this);
            let index = (key_at.wrapping_sub(old_keys) as i32) >> 2;
            let from = e
                .mem
                .u32(this + 4)
                .wrapping_add((index as u32).wrapping_mul(0x48));
            let to = new_records.wrapping_add(j.wrapping_mul(0x48));
            for word in 0..0x12 {
                let value = e.mem.u32(from + 4 * word);
                e.mem.set_u32(to + 4 * word, value);
            }
            j += 1;
            if j as i32 >= e.mem.i32(this + 8) {
                break;
            }
        }
    }
    let count = e.mem.u32(this + 8);
    let allocator = heap_allocator(e);
    e.vcall(allocator, 8, &args![pointers, count.wrapping_mul(4)]);
    let count = e.mem.u32(this + 8);
    let old_keys = e.mem.u32(this);
    let allocator = heap_allocator(e);
    e.vcall(allocator, 8, &args![old_keys, count.wrapping_mul(4)]);
    let count = e.mem.u32(this + 8);
    let old_records = e.mem.u32(this + 4);
    let allocator = heap_allocator(e);
    e.vcall(allocator, 8, &args![old_records, count.wrapping_mul(0x48)]);
    e.mem.set_u32(this, new_keys);
    e.mem.set_u32(this + 4, new_records);
}

// Typed from 00dd7090
pub fn keys_found_in_the_other_object_are_cleared_after_sorting_both(
    e: &mut Engine,
    this: u32,
    other: u32,
) {
    typed_call!(FAMILY,0x00dd_6f20, crate::havok::group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::keys_and_records_are_sorted_together(e, this));
    typed_call!(FAMILY,0x00dd_6f20, crate::havok::group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::keys_and_records_are_sorted_together(e, other));
    let mut a = e.mem.u32(this);
    let a_end = a.wrapping_add(e.mem.u32(this + 8).wrapping_mul(4));
    let mut b = e.mem.u32(other);
    let b_end = b.wrapping_add(e.mem.u32(other + 8).wrapping_mul(4));
    if a >= a_end {
        return;
    }
    while b < b_end {
        let x = e.mem.u32(a);
        let y = e.mem.u32(b);
        if x == y {
            e.mem.set_u32(a, 0);
            a = a.wrapping_add(4);
            b = b.wrapping_add(4);
        } else if x < y {
            a = a.wrapping_add(4);
        } else {
            b = b.wrapping_add(4);
        }
        if a >= a_end {
            return;
        }
    }
}

// Typed from 00dd70f0
pub fn compares_the_words_themselves(e: &mut Engine, out: Ptr, first: u32, second: u32) -> u32 {
    e.mem.set_u8(out.addr(), u8::from(first < second));
    out.addr()
}

// Typed from 00dd7140
pub fn a_chain_of_aligned_elements_in_a_block_is_accepted(
    e: &mut Engine,
    this: u32,
    out: u32,
) -> u32 {
    let mut element = e.mem.u32(this);
    loop {
        if element == 0 {
            e.mem.set_u8(out, 1);
            return out;
        }
        let alignment = e.mem.u32(this + 0x18).wrapping_sub(1);
        if element & alignment != 0 {
            break;
        }
        let mut block = e.mem.u32(this + 0xc);
        let start = loop {
            if block == 0 {
                e.mem.set_u8(out, 0);
                return out;
            }
            let checker = e.mem.u32(this + 0x30);
            // The exe's frame (`PUSH ECX` and three pushes): 0x10 bytes, the answer byte at +0xf,
            // the high byte of the pushed `ECX` (00dd7169).
            let valid = e.with_stack(0x10, |e, frame| {
                let answer = e
                    .vcall(checker, 0xc, &args![frame.addr() + 0xf, block])
                    .u32();
                e.mem.u8(answer) != 0
            });
            if !valid {
                e.mem.set_u8(out, 0);
                return out;
            }
            let start = e.mem.u32(block + 8);
            if element >= start {
                let end = e
                    .mem
                    .u32(block + 0xc)
                    .wrapping_mul(e.mem.u32(this + 4))
                    .wrapping_add(start);
                if element < end {
                    break start;
                }
            }
            block = e.mem.u32(block);
        };
        let size = e.mem.u32(this + 4);
        assert!(size != 0, "divide by zero at 00dd71a3 (element size 0)");
        if element.wrapping_sub(start) % size != 0 {
            break;
        }
        element = e.mem.u32(element);
    }
    e.mem.set_u8(out, 0);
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
