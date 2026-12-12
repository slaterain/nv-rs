use super::{load_vec, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
const ONE_DOUBLE: u32 = 0x0101_2070;
fn reserve_at_least(e: &mut Engine, array: u32, wanted: i32) {
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let new_capacity = wanted.max(capacity.wrapping_add(capacity));
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity,
                0x10u32 as i32
            )
        );
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    let factor = inverse_length(e, sum3(zip_with(v, v, |a, b| a * b)));
    v.map(|lane| factor * lane)
}

fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;

const FACES: [[u32; 3]; 20] = [
    [1, 4, 0],
    [4, 9, 0],
    [4, 5, 9],
    [8, 5, 4],
    [1, 8, 4],
    [1, 10, 8],
    [10, 3, 8],
    [8, 3, 5],
    [3, 2, 5],
    [3, 7, 2],
    [3, 10, 7],
    [10, 6, 7],
    [6, 11, 7],
    [6, 0, 11],
    [6, 1, 0],
    [10, 1, 6],
    [11, 0, 9],
    [2, 11, 9],
    [5, 2, 9],
    [11, 2, 7],
];
const ICOSAHEDRON_LARGE: u32 = 0x010e_a648;
const ICOSAHEDRON_SMALL: u32 = 0x010e_a650;
const MINUS_ZERO: u32 = 0x010c_4990;
const START_DEPTH: u32 = 0x0101_62c0;
fn allocate_geometry_block(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![GEOMETRY_BLOCK_SIZE]).u32();
    if block != 0 {
        for array in [0, 0xc] {
            e.mem.set_u32(block + array, 0);
            e.mem.set_u32(block + array + 4, 0);
            e.mem.set_u32(block + array + 8, 0x8000_0000);
        }
    }
    block
}
const GEOMETRY_BLOCK_SIZE: u32 = 0x18;

// Typed from 00e0afe0
pub fn subdivide_recursive(e: &mut Engine, block: u32, triangle: u32, radius: f32, depth: f32) {
    visit_subdivide_recursive(e, block, triangle, radius, depth)
}

fn visit_subdivide_recursive(e: &mut Engine, block: u32, triangle: u32, radius: f32, depth: f32) {
    if depth == 0.0 {
        return;
    }
    let offset = triangle << 4;
    let mut depth = depth;
    loop {
        let new_base = e.mem.u32(block + 4);
        let old_triangles = e.mem.u32(block + 0x10);
        reserve_at_least(e, block, (new_base as i32).wrapping_add(3));
        e.mem.set_u32(block + 4, new_base.wrapping_add(3));
        let triangle_count = e.mem.u32(block + 0x10);
        reserve_at_least(e, block + 0xc, (triangle_count as i32).wrapping_add(3));
        let counted = e.mem.u32(block + 0x10).wrapping_add(3);
        e.mem.set_u32(block + 0x10, counted);
        let triangles = e.mem.u32(block + 0xc);
        let vertices = e.mem.u32(block);
        let record = triangles.wrapping_add(offset);
        let (a, b, c) = (
            e.mem.u32(record),
            e.mem.u32(record + 4),
            e.mem.u32(record + 8),
        );
        let corner = |e: &Engine, index: u32| load_vec(e, vertices.wrapping_add(index << 4));
        let (corner_a, corner_b, corner_c) = (corner(e, a), corner(e, b), corner(e, c));
        let midpoint = |e: &Engine, first, second| {
            normalised(e, zip_with(first, second, |x, y| x + y)).map(|lane| radius * lane)
        };
        let vertex = |index: u32| vertices.wrapping_add(new_base.wrapping_add(index) << 4);
        let middle = midpoint(e, corner_b, corner_a);
        store_vec(e, vertex(0), middle);
        let middle = midpoint(e, corner_c, corner_b);
        store_vec(e, vertex(1), middle);
        let next_depth =
            crate::native::to_float(f64::from(x87_quiet(depth)) - e.global::<f64>(ONE_DOUBLE));
        let middle = midpoint(e, corner_c, corner_a);
        store_vec(e, vertex(2), middle);
        let fresh = triangles.wrapping_add(old_triangles << 4);
        let middle_index = new_base.wrapping_add(2);
        for (slot, words) in [
            (0u32, [a, new_base, middle_index]),
            (0x10, [new_base, b, new_base.wrapping_add(1)]),
            (0x20, [middle_index, new_base.wrapping_add(1), c]),
        ] {
            for (word, value) in words.into_iter().enumerate() {
                e.mem.set_u32(
                    fresh + slot + 4 * u32::try_from(word).expect("index fits in a game word"),
                    value,
                );
            }
        }
        e.mem.set_u32(record, new_base);
        e.mem.set_u32(record + 4, new_base.wrapping_add(1));
        e.mem.set_u32(record + 8, middle_index);
        for step in 0..3u32 {
            visit_subdivide_recursive(
                e,
                block,
                old_triangles.wrapping_add(step),
                x87_quiet(radius),
                next_depth,
            );
        }
        depth = next_depth;
        if depth == 0.0 {
            break;
        }
    }
}

// Typed from 00e0b360
pub fn hk_display_sphere_build_geometry(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let block = allocate_geometry_block(e);
    e.mem.set_u32(me + 8, block);
    let radius = x87_quiet(e.mem.f32(me + 0x6c));
    let small: f64 = e.global(ICOSAHEDRON_SMALL);
    let large: f64 = e.global(ICOSAHEDRON_LARGE);
    let a = crate::native::to_float(small * f64::from(radius));
    let b = crate::native::to_float(f64::from(radius) * large);
    reserve_at_least(e, block, 12);
    let minus_zero: f32 = e.global(MINUS_ZERO);
    let (minus_a, minus_b) = (minus_zero - a, minus_zero - b);
    let vertices = e.mem.u32(block);
    e.mem.set_u32(block + 4, 12);
    let positions: [[f32; 4]; 12] = [
        [minus_a, 0.0, b, 0.0],
        [a, 0.0, b, 0.0],
        [minus_a, 0.0, minus_b, 0.0],
        [a, 0.0, minus_b, 0.0],
        [0.0, b, a, 0.0],
        [0.0, b, minus_a, 0.0],
        [0.0, minus_b, a, 0.0],
        [0.0, minus_b, minus_a, 0.0],
        [b, a, 0.0, 0.0],
        [minus_b, a, 0.0, 0.0],
        [b, minus_a, 0.0, 0.0],
        [minus_b, minus_a, 0.0, 0.0],
    ];
    for (index, position) in positions.into_iter().enumerate() {
        store_vec(
            e,
            vertices + 16 * u32::try_from(index).expect("index fits in a game word"),
            position,
        );
    }
    let triangles = e.mem.u32(me + 8) + 0xc;
    reserve_at_least(e, triangles, 20);
    let records = e.mem.u32(triangles);
    e.mem.set_u32(triangles + 4, 20);
    for (index, face) in FACES.into_iter().enumerate() {
        let record = records + 16 * u32::try_from(index).expect("index fits in a game word");
        for (word, value) in face.into_iter().enumerate() {
            e.mem.set_u32(
                record + 4 * u32::try_from(word).expect("index fits in a game word"),
                value,
            );
        }
        e.mem.set_u32(record + 0xc, 0xffff_ffff);
    }
    for face in 0..20u32 {
        let block = e.mem.u32(me + 8);
        let depth: f32 = x87_quiet(e.global(START_DEPTH));
        typed_call!(
            FAMILY,
            0x00e0_afe0,
            crate::havok::link_ops::hkdisplaysphere::subdivide_recursive(
                e, block, face, radius, depth
            )
        );
    }
}
