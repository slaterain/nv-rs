use super::load_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_vec(e: &mut Engine, destination: u32, source: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(source + 4 * lane);
        e.mem.set_u32(destination + 4 * lane, word);
    }
}
const MESH_REGION_PLANES: u32 = 0xcc;
const MESH_REGION_SEEDS: u32 = 0xd8;
const MESH_TRIANGLE_COUNT: u32 = 0x30;
const NORMALIZED_TOLERANCE: u32 = 0x0101_41cc;
const TRIANGLE_LINK_0: u32 = 0x14;
const TRIANGLE_PART: u32 = 0x34;
const TRIANGLE_PLANE: u32 = 0x20;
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

fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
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
const IS_NORMALIZED_3: u32 = 0x00c7_f520;
type Vec4 = [f32; 4];
fn follow_link(e: &Engine, triangle: u32, index: u32) -> Option<(u32, u32)> {
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * index);
    if link & 0xffff_fffc == 0 {
        None
    } else {
        Some((link & 0xffff_fffc, link & 3))
    }
}
// Typed from 00e13660
pub fn returns_the_distance_and_copies_the_location(
    e: &mut Engine,
    this: Ptr,
    point: u32,
    out: Ptr,
    found_out: u32,
) -> f32 {
    e.with_stack(0x60, |e, record| {
        typed_call!(
            FAMILY,
            0x00e2_2ca0,
            crate::havok::dispatch_ops::hkgpmesh::initialises_the_record_and_its_static_pair_once(
                e, record
            )
        )
        .cast::<()>();
        e.call(0x00e1_3210, &args![this, point, record]);
        let distance = x87_quiet(e.mem.f32(record.addr() + 0x40));
        if found_out != 0 {
            let found = e.mem.u8(record.addr() + 0x44) != 0;
            e.mem.set_u8(found_out, u8::from(found));
        }
        copy_vec(e, out.addr(), record.addr());
        distance
    })
}

// Typed from 00e13b00
pub fn groups_triangles_into_regions_of_similar_planes(
    e: &mut Engine,
    this: Ptr,
    min_dot: f32,
    tolerance: f32,
    same_part: u8,
) -> u32 {
    let t = this.addr();
    e.mem.set_u32(t + MESH_REGION_PLANES + 4, 0);
    e.mem.set_u32(t + MESH_REGION_SEEDS + 4, 0);
    if e.mem.u32(t + MESH_TRIANGLE_COUNT) == 0 {
        return 0;
    }
    e.with_stack(0x40, |e, frame| {
        let sorted = frame.addr();
        let pending = frame.addr() + 0x10;
        let plane = frame.addr() + 0x20;
        let flag = frame.addr() + 0x30;
        e.mem.set_u32(sorted, 0);
        e.mem.set_u32(sorted + 4, 0);
        e.mem.set_u32(sorted + 8, 0x8000_0000);
        typed_call!(
            FAMILY,
            0x00e1_2890,
            crate::havok::dispatch_ops::hkgpmesh::collects_and_sorts_the_triangles(
                e,
                this,
                Ptr::new(sorted),
                1
            )
        );
        e.mem.set_u32(pending, 0);
        e.mem.set_u32(pending + 4, 0);
        e.mem.set_u32(pending + 8, 0x8000_0000);
        let count = e.mem.i32(sorted + 4);
        let mut index = 0i32;
        if count > 0 {
            loop {
                let seed = e.mem.u32(e.mem.u32(sorted) + 4 * index as u32);
                if e.mem.i32(seed + TRIANGLE_PART) < 0 {
                    let tolerance_bits = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
                    if is_normalized_3(e, seed + TRIANGLE_PLANE, flag, tolerance_bits) {
                        for word in 0..4u32 {
                            let value = e.mem.u32(seed + TRIANGLE_PLANE + 4 * word);
                            e.mem.set_u32(plane + 4 * word, value);
                        }
                        let region = e.mem.u32(t + MESH_REGION_PLANES + 4);
                        e.mem.set_u32(seed + TRIANGLE_PART, region);
                        e.mem.set_u32(pending + 4, 0);
                        for edge in 0..3u32 {
                            array_push_pair(e, pending, seed, edge);
                        }
                        array_push_vec(e, t + MESH_REGION_PLANES, plane);
                        array_push_word(e, t + MESH_REGION_SEEDS, seed);
                        while e.mem.u32(pending + 4) != 0 {
                            let size = e.mem.u32(pending + 4);
                            let data = e.mem.u32(pending);
                            let top = data.wrapping_add(size.wrapping_mul(8));
                            let edge = e.mem.u32(top.wrapping_sub(4));
                            let owner = e.mem.u32(top.wrapping_sub(8));
                            let link = e.mem.u32(owner.wrapping_add(4 * edge) + TRIANGLE_LINK_0);
                            let neighbour = link & 0xffff_fffc;
                            let neighbour_edge = link & 3;
                            e.mem.set_u32(pending + 4, size.wrapping_sub(1));
                            if neighbour == 0 || e.mem.u32(neighbour + TRIANGLE_PART) != 0xffff_ffff
                            {
                                continue;
                            }
                            if same_part != 0
                                && e.mem.u32(neighbour + 0x38) != e.mem.u32(seed + 0x38)
                            {
                                continue;
                            }
                            let across = load_vec(e, neighbour + TRIANGLE_PLANE);
                            let region_plane = load_vec(e, plane);
                            let dot = sum_of_three(mul_ps(across, region_plane));
                            let condition =
                                fcom_ah(f64::from(x87_quiet(min_dot)), x87_load32(dot.to_bits()));
                            if parity_even(condition & 0x41) {
                                continue;
                            }
                            let difference = store_float(rounded(
                                x87_load32(e.mem.u32(plane + 0xc))
                                    - x87_m32(e.mem.u32(neighbour + TRIANGLE_PLANE + 0xc)),
                            ));
                            let magnitude = x87_quiet_bits(difference) & 0x7fff_ffff;
                            let condition =
                                fcom_ah(f64::from(x87_quiet(tolerance)), x87_load32(magnitude));
                            if condition & 0x01 != 0 {
                                continue;
                            }
                            let part = e.mem.u32(seed + TRIANGLE_PART);
                            let shift = (neighbour_edge * 2) & 31;
                            e.mem.set_u32(neighbour + TRIANGLE_PART, part);
                            let next = (9i32 >> shift) as u32 & 3;
                            array_push_pair(e, pending, neighbour, next);
                            let previous = (0x12i32 >> shift) as u32 & 3;
                            array_push_pair(e, pending, neighbour, previous);
                        }
                    }
                }
                index += 1;
                if index >= e.mem.i32(sorted + 4) {
                    break;
                }
            }
        }
        let regions = e.mem.u32(t + MESH_REGION_PLANES + 4);
        let allocator = memory_allocator(e);
        e.mem.set_u32(pending + 4, 0);
        array_free_storage(e, allocator, pending, 8);
        e.mem.set_u32(pending, 0);
        e.mem.set_u32(pending + 8, 0x8000_0000);
        let allocator = memory_allocator(e);
        e.mem.set_u32(sorted + 4, 0);
        array_free_storage(e, allocator, sorted, 4);
        regions
    })
}

// Typed from 00e23bb0
pub fn compares_the_edges_found_in_the_table_with_those_lost(e: &mut Engine, this: Ptr) -> bool {
    let mut found = 0i32;
    let mut lost = 0i32;
    e.with_stack(0x10, |e, frame| {
        let own = frame.addr();
        let neighbour = frame.addr() + 8;
        let mut triangle = e.mem.u32(this.addr() + 0x34);
        while triangle != 0 {
            if e.mem.u8(triangle + 0x20) & 0x10 != 0 {
                for index in 0..3u32 {
                    let link = e.mem.u32(triangle + 0x14 + 4 * index);
                    e.mem.set_u32(own, triangle);
                    e.mem.set_u32(own + 4, index);
                    if link & 0xffff_fffc == 0 {
                        if typed_call!(
                            FAMILY,
                            0x00e2_3900,
                            crate::havok::dispatch_ops::hkgpmesh::matches_both_vertices_of_the_key(
                                e,
                                this,
                                Ptr::new(own)
                            )
                        ) != 0
                        {
                            found += 1;
                        } else {
                            lost += 1;
                        }
                    } else {
                        e.mem.set_u32(neighbour + 4, link & 3);
                        e.mem.set_u32(neighbour, link & 0xffff_fffc);
                        if typed_call!(
                            FAMILY,
                            0x00e2_3900,
                            crate::havok::dispatch_ops::hkgpmesh::matches_both_vertices_of_the_key(
                                e,
                                this,
                                Ptr::new(own)
                            )
                        ) != 0
                        {
                            found += 1;
                        } else if typed_call!(
                            FAMILY,
                            0x00e2_3900,
                            crate::havok::dispatch_ops::hkgpmesh::matches_both_vertices_of_the_key(
                                e,
                                this,
                                Ptr::new(neighbour)
                            )
                        ) != 0
                        {
                            lost += 1;
                        }
                    }
                }
            }
            triangle = e.mem.u32(triangle);
        }
    });
    found > lost
}

// Typed from 00e27400
pub fn destroys_the_object_at_plus_0x24c(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u32(t + 0x24c) == 0 {
        return;
    }
    let allocator = memory_allocator(e);
    let object = e.mem.u32(t + 0x24c);
    typed_call!(
        FAMILY,
        0x00e2_5f00,
        crate::havok::dispatch_ops::hkgpmesh::empties_the_nested_arrays(e, Ptr::new(object), 0)
    )
    .cast::<()>();
    let object = e.mem.u32(t + 0x24c);
    e.vcall(allocator, 8, &args![object, 0x10u32]);
    e.mem.set_u32(t + 0x24c, 0);
}

// Typed from 00e27ae0
pub fn reads_the_table_values_of_an_edge_and_its_neighbour(
    e: &mut Engine,
    this: Ptr,
    triangle: u32,
    index: u32,
    out: Ptr,
) {
    let mut records = out.addr();
    e.mem.set_u8(records, 0);
    e.mem.set_u8(records + 0x20, 0);
    // The edge lives in the exe's own parameter words, whose address the callees are given.
    e.with_stack(8, |e, pair| {
        e.mem.set_u32(pair.addr(), triangle);
        e.mem.set_u32(pair.addr() + 4, index);
        for _ in 0..2 {
            let value = typed_call!(FAMILY,0x00e2_3900, crate::havok::dispatch_ops::hkgpmesh::matches_both_vertices_of_the_key(e, this, pair));
            if value != 0 {
                typed_call!(FAMILY,0x00e2_3a60, crate::havok::dispatch_ops::hkgpmesh::copies_an_array_of_words_growing_the_destination(e, Ptr::<()>::new(records + 4), Ptr::new(value)))
                    .cast::<()>();
                e.mem.set_u8(records, 1);
                e.call(0x00e2_7450, &args![this, pair]);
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
            records += 0x20;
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

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
