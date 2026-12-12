use super::layouts::HkgpConvexHull;
use super::{load_vec, mul, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SEARCH_START_NEAREST: u32 = 0x0104_da48;
fn vertex_search(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    mode: u32,
    query: Ptr,
    out: Ptr,
    start: f32,
    better: fn(f64, f64) -> bool,
) {
    let mut best = start;
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    copy_vec(e, query.addr(), out.addr());
    let mut node = e.mem.u32(implementation + 0x24);
    while node != 0 {
        let position = if mode == 0 {
            load_vec(e, node + 0x10)
        } else {
            grid_position(e, implementation, node)
        };
        let difference = sub(load_vec(e, query.addr()), position);
        let distance = sum3(mul(difference, difference));
        if better(fld(best), fld(distance)) {
            best = distance;
            store_vec(e, out.addr(), position);
        }
        node = e.mem.u32(node);
    }
}
fn fld(value: f32) -> f64 {
    f64::from(x87_quiet(value))
}
fn grid_position(e: &Engine, implementation: u32, vertex: u32) -> Vec4 {
    let coordinates = [
        e.mem.i32(vertex + 0x20) as f32,
        e.mem.i32(vertex + 0x24) as f32,
        e.mem.i32(vertex + 0x28) as f32,
        e.mem.f32(ZERO_F32),
    ];
    let scale = load_vec(e, implementation + 0x110);
    let offset = load_vec(e, implementation + 0xf0);
    add_lanes(mul(coordinates, scale), offset)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

type Vec4 = [f32; 4];

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

const ZERO_F32: u32 = 0x0101_1d78;
fn with_padded_points(
    e: &mut Engine,
    source: u32,
    body: impl FnOnce(&mut Engine, u32, i32) -> i32,
) -> i32 {
    let data = e.mem.u32(source);
    let count = e.mem.i32(source + 4);
    e.with_stack(0x10, |e, list| {
        let list = list.addr();
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(list + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_add(capacity);
            let target = if count < doubled { doubled } else { count };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(list),
                    target,
                    0x10u32 as i32
                )
            );
        }
        e.mem.set_i32(list + 4, count);
        let mut cursor = data;
        let mut index = 0;
        while index < e.mem.i32(source + 4) {
            let x = e.mem.f32(cursor);
            let y = e.mem.f32(cursor + 4);
            let z = e.mem.f32(cursor + 8);
            let vector = [x, y, z, e.mem.f32(ZERO_F32)];
            let destination = e.mem.u32(list).wrapping_add(0x10 * index as u32);
            store_vec(e, destination, vector);
            cursor = cursor.wrapping_add(e.mem.u32(source + 8));
            index += 1;
        }
        let size = e.mem.i32(list + 4);
        let points = if size != 0 { e.mem.u32(list) } else { 0 };
        let result = body(e, points, size);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(list + 8);
        e.mem.set_u32(list + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(list);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 4]);
        }
        result
    })
}
fn list_link_front(e: &mut Engine, list: u32, item: u32) {
    e.mem.set_u32(item + 4, 0);
    let head = e.mem.u32(list + 0xc);
    e.mem.set_u32(item, head);
    let head = e.mem.u32(list + 0xc);
    if head != 0 {
        e.mem.set_u32(head + 4, item);
    }
    let count = e.mem.u32(list + 0x10);
    e.mem.set_u32(list + 0x10, count.wrapping_add(1));
    e.mem.set_u32(list + 0xc, item);
}
fn list_take_item(
    e: &mut Engine,
    list: u32,
    head_offset: u32,
    count_offset: u32,
    allocate_new: fn(&mut Engine, u32) -> u32,
) -> u32 {
    let mut block;
    if e.mem.u32(list + 4) == 0 {
        block = allocate_new(e, list);
    } else {
        let blocks = e.mem.u32(list);
        block = e.mem.u32(blocks);
        if e.mem.u32(block + head_offset) == 0 {
            block = allocate_new(e, list);
        }
    }
    let item = e.mem.u32(block + head_offset);
    let next = e.mem.u32(item);
    e.mem.set_u32(block + head_offset, next);
    let used = e.mem.u32(block + count_offset);
    e.mem.set_u32(block + count_offset, used.wrapping_add(1));
    item
}
// Typed from 00d75cb0
pub fn nearest_and_farthest_vertex_searches(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    mode: u32,
    query: Ptr,
    out: Ptr,
) {
    let start = e.mem.f32(SEARCH_START_NEAREST);
    vertex_search(e, this, mode, query, out, start, |best, distance| {
        best > distance
    });
}

// Typed from 00d75e30
pub fn nearest_and_farthest_vertex_searches_ov2(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    mode: u32,
    query: Ptr,
    out: Ptr,
) {
    let start = e.mem.f32(ZERO_F32);
    vertex_search(e, this, mode, query, out, start, |best, distance| {
        best < distance
    });
}

// Typed from 00d77200
pub fn hkgp_convex_hull_build_ov2(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    source: Ptr,
    vector: Ptr,
) -> i32 {
    if e.mem.u32(source.addr() + 8) == 0x10 {
        let data = e.mem.u32(source.addr());
        let count = e.mem.i32(source.addr() + 4);
        return typed_call!(
            FAMILY,
            0x00d7_71c0,
            crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_build(
                e,
                this.cast(),
                Ptr::new(data),
                count,
                vector
            )
        );
    }
    with_padded_points(e, source.addr(), |e, points, count| {
        typed_call!(
            FAMILY,
            0x00d7_71c0,
            crate::havok::link_ops::hkgpconvexhull::hkgp_convex_hull_build(
                e,
                this.cast(),
                Ptr::new(points),
                count,
                vector
            )
        )
    })
}

// Typed from 00d77380
pub fn builds_a_strided_array_in_the_given_plane(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    source: Ptr,
    second: Ptr,
    first: Ptr,
) -> i32 {
    if e.mem.u32(source.addr() + 8) == 0x10 {
        let data = e.mem.u32(source.addr());
        let count = e.mem.i32(source.addr() + 4);
        return typed_call!(
            FAMILY,
            0x00d7_7320,
            crate::havok::link_ops::hkgpconvexhull::builds_in_the_given_plane(
                e,
                this.cast(),
                Ptr::new(data),
                count,
                second,
                first
            )
        );
    }
    with_padded_points(e, source.addr(), |e, points, count| {
        typed_call!(
            FAMILY,
            0x00d7_7320,
            crate::havok::link_ops::hkgpconvexhull::builds_in_the_given_plane(
                e,
                this.cast(),
                Ptr::new(points),
                count,
                second,
                first
            )
        )
    })
}

// Typed from 00d7ef20
pub fn list_allocation_copies_and_links_vertices_and_triangles(
    e: &mut Engine,
    this: Ptr,
    vertex: Ptr,
) -> u32 {
    let list = this.addr();
    let item = list_take_item(e, list, 0x800, 0x804, |e, pool| {
        typed_call!(FAMILY,0x00d7_c2a0, crate::havok::link_ops::hkgpconvexhull::hk_geometry_processing_pool_allocator_vertex_allocate_new_pool(e, Ptr::new(pool)))
    });
    let source = vertex.addr();
    for word in 0..10u32 {
        let value = e.mem.u32(source + 0x10 + 4 * word);
        let value = if word == 7 {
            x87_quiet_bits(value)
        } else {
            value
        };
        e.mem.set_u32(item + 0x10 + 4 * word, value);
    }
    list_link_front(e, list, item);
    item
}

// Typed from 00d7efc0
pub fn list_allocation_copies_and_links_vertices_and_triangles_ov2(
    e: &mut Engine,
    this: Ptr,
    triangle: Ptr,
) -> u32 {
    let list = this.addr();
    let item = list_take_item(e, list, 0x900, 0x904, |e, pool| {
        typed_call!(FAMILY,0x00d7_c340, crate::havok::link_ops::hkgpconvexhull::hk_geometry_processing_pool_allocator_triangle_allocate_new_pool(e, Ptr::new(pool)))
    });
    let source = triangle.addr();
    for word in 0..16u32 {
        let value = e.mem.u32(source + 8 + 4 * word);
        e.mem.set_u32(item + 8 + 4 * word, value);
    }
    list_link_front(e, list, item);
    item
}
