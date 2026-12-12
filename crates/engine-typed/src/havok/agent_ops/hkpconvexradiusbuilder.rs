use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const MINUS_THOUSAND: u32 = 0x0101_b31c;
fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn release_vector_array(e: &mut Engine, array: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK) << 4],
        );
    }
}
fn sum_of_three(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

type Vec4 = [f32; 4];
const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
const MINUS_ONE: u32 = 0x0101_2054;
const MINUS_ZERO: u32 = 0x010c_4990;
const ONE: u32 = 0x0101_2068;
const ZERO: u32 = 0x0101_1d78;

fn allocate(e: &mut Engine, size: u32) -> u32 {
    let allocator = memory_allocator(e);
    e.vcall(allocator, 4, &args![size]).u32()
}
// Typed from 00de10e0
pub fn hkp_user_convex_radius_builder_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    let this = this.addr();
    let allocator = memory_allocator(e);
    e.mem.set_u32(this + 0xc, 0);
    let capacity = e.mem.u32(this + 0x10);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(this + 8);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK) << 3],
        );
    }
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this + 0x10, EMPTY_CAPACITY);
    e.mem.set_u32(this, BASE_VTABLE);
    if flags & 1 != 0 {
        let allocator = memory_allocator(e);
        let size = u32::from(e.mem.u16(this + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    Ptr::new(this)
}

// Typed from 00de3110
pub fn get_plane_to_surface_distance(e: &mut Engine, shape: Ptr) -> f32 {
    let shape = shape.addr();
    let planes = typed_call!(
        FAMILY,
        0x00d5_8d50,
        crate::havok::sdk::hkpconvexverticesshape::hkp_convex_vertices_shape_get_plane_equations(
            e,
            Ptr::new(shape)
        )
    )
    .addr();
    e.with_stack(0xc, |e, vertices| {
        let vertices = vertices.addr();
        e.mem.set_u32(vertices + 8, EMPTY_CAPACITY);
        typed_call!(FAMILY,0x00d5_9200, crate::havok::dispatch_ops::hkpconvexverticesshape::hkp_convex_vertices_shape_get_original_vertices(e, Ptr::new(shape), Ptr::new(vertices)));
        let mut farthest = x87_quiet(e.global::<f32>(MINUS_THOUSAND));
        let plane_count = e.mem.i32(planes + 4);
        let vertex_count = e.mem.i32(vertices + 4);
        let mut vertex = e.mem.u32(vertices);
        for _ in 0..vertex_count.max(0) {
            if plane_count > 0 {
                let point = load_vec(e, vertex);
                let mut plane = e.mem.u32(planes);
                for _ in 0..plane_count {
                    let products = mulps(load_vec(e, plane), point);
                    let dot = sum_of_three(products);
                    let w = e.mem.f32(plane + 0xc);
                    let value = crate::native::to_float(f64::from(w) + f64::from(dot));
                    if farthest < value {
                        farthest = value;
                    }
                    plane += 0x10;
                }
            }
            vertex += 0x10;
        }
        release_vector_array(e, vertices);
        x87_quiet(farthest)
    })
}

// Typed from 00de3200
pub fn add_bounding_planes(e: &mut Engine, array: Ptr, shape: Ptr, radius: f32) {
    let array = array.addr();
    let radius = x87_quiet(radius);
    e.with_stack(0x20, |e, aabb| {
        let aabb = aabb.addr();
        e.vcall(shape.addr(), 0x1c, &args![IDENTITY_TRANSFORM, radius, aabb]);
        let allocator = memory_allocator(e);
        let wanted = e.mem.u32(array + 4).wrapping_add(6) as i32;
        let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
        if capacity < wanted {
            let doubled = capacity + capacity;
            let new_capacity = if wanted < doubled { doubled } else { wanted };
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
        let size = e.mem.u32(array + 4) + 6;
        e.mem.set_u32(array + 4, size);
        let zero = e.global::<f32>(ZERO);
        let minus_zero = e.global::<f32>(MINUS_ZERO);
        let one = e.global::<f32>(ONE);
        let minus_one = e.global::<f32>(MINUS_ONE);
        let low = load_vec(e, aabb);
        let high = load_vec(e, aabb + 0x10);
        let planes = [
            [one, zero, zero, minus_zero - high[0]],
            [zero, one, zero, minus_zero - high[1]],
            [zero, zero, one, minus_zero - high[2]],
            [minus_one, zero, zero, low[0]],
            [zero, minus_one, zero, low[1]],
            [zero, zero, minus_one, low[2]],
        ];
        let data = e.mem.u32(array);
        for (index, plane) in planes.into_iter().enumerate() {
            store_vec(
                e,
                data + (size - 6 + u32::try_from(index).expect("index fits in a game word")) * 16,
                plane,
            );
        }
    });
}

// Typed from 00de3360
pub fn create_convex_display_from_planes(e: &mut Engine, planes: Ptr, transform: Ptr) -> u32 {
    e.with_stack(0x24, |e, frame| {
        let vertices = frame.addr();
        let moved = vertices + 0xc;
        let strided = vertices + 0x18;
        e.mem.set_u32(vertices + 8, EMPTY_CAPACITY);
        typed_call!(FAMILY,0x00d5_a6a0, crate::havok::sdk::hkgeometryutility::hk_geometry_utility_create_vertices_from_plane_equations(e, planes.addr(), vertices));
        let count = e.mem.i32(vertices + 4);
        if count < 1 {
            release_vector_array(e, vertices);
            return 0;
        }
        e.mem.set_u32(moved + 8, EMPTY_CAPACITY);
        let allocator = memory_allocator(e);
        let capacity = (e.mem.u32(moved + 8) & CAPACITY_MASK) as i32;
        if capacity < count {
            let new_capacity = (capacity + capacity).max(count);
            typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(moved), new_capacity, 0x10u32 as i32));
        }
        e.mem.set_i32(moved + 4, count);
        for index in 0..count as u32 {
            let target = e.mem.u32(moved) + index * 16;
            let source = e.mem.u32(vertices) + index * 16;
            typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(target), transform, Ptr::new(source)));
        }
        let geometry = allocate(e, 0x18);
        if geometry != 0 {
            for (offset, value) in [
                (0, 0),
                (4, 0),
                (8, EMPTY_CAPACITY),
                (0xc, 0),
                (0x10, 0),
                (0x14, EMPTY_CAPACITY),
            ] {
                e.mem.set_u32(geometry + offset, value);
            }
        }
        let moved_data = e.mem.u32(moved);
        let moved_size = e.mem.u32(moved + 4);
        e.mem.set_u32(strided, moved_data);
        e.mem.set_u32(strided + 4, moved_size);
        e.mem.set_u32(strided + 8, 0x10);
        typed_call!(FAMILY,0x00d5_a5e0, crate::havok::dispatch_ops::hkgeometryutility::hk_geometry_utility_create_convex_geometry(e, strided, geometry));
        let block = allocate(e, 0x60);
        e.mem.set_u16(block + 4, 0x60);
        let display = typed_call!(FAMILY,0x00de_1d20, crate::havok::group_ops::hkdisplayconvex::hk_display_convex_constructor(e, Ptr::new(block), Ptr::new(geometry))).addr();
        release_vector_array(e, moved);
        e.mem.set_u32(moved, 0);
        e.mem.set_u32(moved + 8, EMPTY_CAPACITY);
        release_vector_array(e, vertices);
        display
    })
}

// Typed from 00de4420
pub fn hkp_convex_radius_builder_build_display_geometries(
    e: &mut Engine,
    this: Ptr,
    shape: Ptr,
    out: Ptr,
) {
    e.with_stack(0x40, |e, identity| {
        let identity = identity.addr();
        for row in 0..3u32 {
            e.mem.set_f32(identity + 0x14 * row, 1.0);
        }
        e.call(0x00de_3090, &args![this]);
        e.mem.set_u32(out.addr() + 4, 0);
        e.call(0x00de_3520, &args![this, shape, identity, out]);
    });
}
