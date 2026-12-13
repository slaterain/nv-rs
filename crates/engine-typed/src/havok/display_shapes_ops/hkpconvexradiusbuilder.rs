use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const BUILDER_TOLERANCE: u32 = 0x08;
const SHAPE_RADIUS: u32 = 0x10;
const SHAPE_TYPE: u32 = 0x0c;
const USER_BUILDER: u32 = 0x0126_9ce4;
fn build_box_display(e: &mut Engine, shape: u32, transform: u32, out: u32, radius: f32) {
    let extents = addps(splat(radius), load_vec(e, shape + 0x20));
    e.with_stack(0x10, |e, scratch| {
        let scratch = scratch.addr();
        store_vec(e, scratch, extents);
        let block = allocate(e, 0x70);
        e.mem.set_u16(block + 4, 0x70);
        let display = typed_call!(
            FAMILY,
            0x00de_1f50,
            crate::havok::sdk::hkdisplaybox::hk_display_box_construct(
                e,
                Ptr::new(block),
                Ptr::new(scratch)
            )
        )
        .addr();
        e.call(SET_DISPLAY_TRANSFORM, &args![display + 0x10, transform]);
        push_back_pointer(e, out, display);
    });
}
fn build_child(e: &mut Engine, this: u32, child: u32, transform: u32, out: u32) {
    visit_shape(
        e,
        Ptr::new(this),
        Ptr::new(child),
        Ptr::new(transform),
        Ptr::new(out),
    );
}
fn build_container_children(e: &mut Engine, this: u32, container: u32, transform: u32, out: u32) {
    e.with_stack(0x200, |e, buffer| {
        let buffer = buffer.addr();
        let mut key = e.vcall(container, 8, &args![]).i32();
        while key != -1 {
            let child = e.vcall(container, 0x14, &args![key, buffer]).u32();
            build_child(e, this, child, transform, out);
            key = e.vcall(container, 0xc, &args![key]).i32();
        }
    });
}
fn build_convex_vertices_display(
    e: &mut Engine,
    shape: u32,
    transform: u32,
    out: u32,
    radius: f32,
) {
    let planes = typed_call!(
        FAMILY,
        0x00d5_8d50,
        crate::havok::sdk::hkpconvexverticesshape::hkp_convex_vertices_shape_get_plane_equations(
            e,
            Ptr::new(shape)
        )
    )
    .addr();
    let surface = typed_call!(
        FAMILY,
        0x00de_3110,
        crate::havok::agent_ops::hkpconvexradiusbuilder::get_plane_to_surface_distance(
            e,
            Ptr::new(shape)
        )
    );
    e.with_stack(12, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array + 8, EMPTY_CAPACITY);
        let allocator = memory_allocator(e);
        let plane_count = e.mem.i32(planes + 4);
        let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
        if capacity < plane_count {
            if e.mem.i32(array + 8) >= 0 {
                let data = e.mem.u32(array);
                e.vcall(allocator, 0x10, &args![data, (capacity as u32) << 4]);
            }
            let (data, count) = e.with_stack(4, |e, cell| {
                let cell = cell.addr();
                e.mem.set_u32(cell, (plane_count as u32) << 4);
                let data = e.vcall(allocator, 0xc, &args![cell]).u32();
                (data, sixteen_byte_elements(e.mem.i32(cell)))
            });
            e.mem.set_u32(array, data);
            e.mem.set_i32(array + 8, count);
        }
        e.mem.set_i32(array + 4, plane_count);
        let data = e.mem.u32(array);
        let source = e.mem.u32(planes);
        let count = plane_count.max(0) as u32;
        for index in 0..count {
            let plane = load_vec(e, source + index * 16);
            store_vec(e, data + index * 16, plane);
        }
        let margin = crate::native::to_float(e.mem.f64(RADIUS_MARGIN) - f64::from(radius));
        if margin < surface {
            for index in 0..count {
                let w = data + index * 16 + 0xc;
                let moved = crate::native::to_float(f64::from(e.mem.f32(w)) - f64::from(radius));
                e.mem.set_f32(w, moved);
            }
        }
        typed_call!(
            FAMILY,
            0x00de_3200,
            crate::havok::agent_ops::hkpconvexradiusbuilder::add_bounding_planes(
                e,
                Ptr::new(array),
                Ptr::new(shape),
                radius
            )
        );
        let display = typed_call!(
            FAMILY,
            0x00de_3360,
            crate::havok::agent_ops::hkpconvexradiusbuilder::create_convex_display_from_planes(
                e,
                Ptr::new(array),
                Ptr::new(transform)
            )
        );
        if display != 0 {
            push_back_pointer(e, out, display);
        }
        release_vector_array(e, array);
    });
}
fn build_cylinder_display(e: &mut Engine, shape: u32, transform: u32, out: u32, radius: f32) {
    let cylinder_radius = typed_call!(
        FAMILY,
        0x00d5_71a0,
        crate::havok::sdk::hkpcylindershape::hkp_cylinder_shape_get_cylinder_radius(
            e,
            Ptr::new(shape)
        )
    );
    e.with_stack(0x20, |e, scratch| {
        let first = scratch.addr();
        let second = first + 0x10;
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(first),
                Ptr::new(transform),
                Ptr::new(shape + 0x30)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(second),
                Ptr::new(transform),
                Ptr::new(shape + 0x20)
            )
        );
        let a = load_vec(e, first);
        let b = load_vec(e, second);
        let zero = e.global::<f32>(ZERO);
        let three = e.global::<f32>(THREE);
        let half = e.global::<f32>(HALF);
        let difference = subps(a, b);
        let sum = sum_of_three(mulps(difference, difference));
        let scale = normalising_scale(sum, zero, half, three);
        let shift = mulps(mulps(splat(scale), difference), splat(radius));
        store_vec(e, first, addps(shift, a));
        store_vec(e, second, subps(b, shift));
        let block = allocate(e, 0x90);
        e.mem.set_u16(block + 4, 0x90);
        let total = crate::native::to_float(f64::from(radius) + f64::from(cylinder_radius));
        let display = typed_call!(
            FAMILY,
            0x00d5_8510,
            crate::havok::vector_ops::hkdisplaycylinder::hk_display_cylinder_constructor(
                e,
                Ptr::new(block),
                Ptr::new(first),
                Ptr::new(second),
                total,
                9u32 as i32,
                1u32 as i32
            )
        )
        .addr();
        e.call(SET_DISPLAY_TRANSFORM, &args![display + 0x10, transform]);
        push_back_pointer(e, out, display);
    });
}
fn build_transformed_child(
    e: &mut Engine,
    this: u32,
    (child, local): (u32, u32),
    transform: u32,
    out: u32,
) {
    e.with_stack(0x40, |e, composed| {
        let composed = composed.addr();
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(composed),
                Ptr::new(transform),
                Ptr::new(local)
            )
        );
        build_child(e, this, child, composed, out);
    });
}
fn build_triangle_display(e: &mut Engine, shape: u32, transform: u32, out: u32, radius: f32) {
    let (vertex_a, vertex_b, vertex_c) = (shape + 0x20, shape + 0x30, shape + 0x40);
    let epsilon = crate::havok::quiet_bits(e.mem.u32(TRIANGLE_EPSILON));
    let degenerate = e.with_stack(1, |e, flag| {
        let result = typed_call!(
            FAMILY,
            0x00ce_b8d0,
            crate::havok::scene_ops::hkptriangleutil::hkp_triangle_util_is_degenerate(
                e,
                Ptr::new(flag.addr()),
                Ptr::new(vertex_a),
                Ptr::new(vertex_b),
                Ptr::new(vertex_c),
                f32::from_bits(epsilon)
            )
        )
        .addr();
        e.mem.u8(result) != 0
    });
    if degenerate {
        return;
    }
    let a = load_vec(e, vertex_a);
    let b = load_vec(e, vertex_b);
    let c = load_vec(e, vertex_c);
    let zero = e.global::<f32>(ZERO);
    let three = e.global::<f32>(THREE);
    let half = e.global::<f32>(HALF);
    let direction = |from: Vec4, to: Vec4| {
        let difference = subps(to, from);
        let sum = sum_of_three(mulps(difference, difference));
        mulps(splat(normalising_scale(sum, zero, half, three)), difference)
    };
    let side_ab = direction(a, b);
    let side_bc = direction(b, c);
    let side_ca = direction(a, c);
    let normal = cross(side_ab, side_ca);
    e.with_stack(12, |e, array| {
        let array = array.addr();
        make_eight_plane_array(e, array);
        let data = e.mem.u32(array);
        let sign: Vec4 = std::array::from_fn(|lane| {
            f32::from_bits(
                e.mem
                    .u32(SIGN_MASK + 4 * u32::try_from(lane).expect("index fits in a game word")),
            )
        });
        let flipped: Vec4 = std::array::from_fn(|lane| {
            f32::from_bits(normal[lane].to_bits() ^ sign[lane].to_bits())
        });
        let planes = [
            (normal, a),
            (flipped, a),
            (cross(side_ab, normal), a),
            (cross(side_bc, normal), b),
            (cross(normal, side_ca), c),
        ];
        for (index, (plane, point)) in planes.into_iter().enumerate() {
            let target = data + 0x10 * u32::try_from(index).expect("index fits in a game word");
            store_vec(e, target, plane);
            set_face_offset(e, target, radius, point);
        }
        set_bisector_plane(e, data + 0x50, (data + 0x30, data + 0x20), radius, b);
        set_bisector_plane(e, data + 0x60, (data + 0x40, data + 0x30), radius, c);
        set_bisector_plane(e, data + 0x70, (data + 0x40, data + 0x20), radius, a);
        let display = typed_call!(
            FAMILY,
            0x00de_3360,
            crate::havok::agent_ops::hkpconvexradiusbuilder::create_convex_display_from_planes(
                e,
                Ptr::new(array),
                Ptr::new(transform)
            )
        );
        if display != 0 {
            push_back_pointer(e, out, display);
        }
        release_vector_array(e, array);
    });
}
fn convex_radius(e: &Engine, shape: u32) -> f32 {
    crate::havok::quiet(e.mem.f32(shape + SHAPE_RADIUS))
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const HALF: u32 = 0x0101_6248;
const RADIUS_MARGIN: u32 = 0x0102_3b88;
const SET_DISPLAY_TRANSFORM: u32 = 0x00c6_cd60;
const SIGN_MASK: u32 = 0x010c_44d0;
const THREE: u32 = 0x0101_7718;
const TRIANGLE_EPSILON: u32 = 0x0101_7d00;
const ZERO: u32 = 0x0101_1d78;
fn addps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let allocator = memory_allocator(e);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn cross(left: Vec4, right: Vec4) -> Vec4 {
    subps(
        mulps(shufps(left, left, 0xc9), shufps(right, right, 0xd2)),
        mulps(shufps(left, left, 0xd2), shufps(right, right, 0xc9)),
    )
}
fn make_eight_plane_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array + 8, EMPTY_CAPACITY);
    let allocator = memory_allocator(e);
    let (data, count) = e.with_stack(4, |e, cell| {
        let cell = cell.addr();
        e.mem.set_u32(cell, 0x80);
        let data = e.vcall(allocator, 0xc, &args![cell]).u32();
        (data, sixteen_byte_elements(e.mem.i32(cell)))
    });
    let capacity_word = if count == 0 {
        EMPTY_CAPACITY
    } else {
        count as u32
    };
    e.mem.set_u32(array, data);
    e.mem.set_i32(array + 4, count);
    e.mem.set_u32(array + 8, capacity_word);
    let allocator = memory_allocator(e);
    let capacity = (capacity_word & CAPACITY_MASK) as i32;
    if capacity < 8 {
        let new_capacity = if capacity + capacity > 8 {
            capacity + capacity
        } else {
            8
        };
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
    e.mem.set_u32(array + 4, 8);
}
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn normalising_scale(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let value = (half * estimate) * (three - (sum * estimate) * estimate);
    if sum == zero {
        0.0
    } else {
        value
    }
}
fn push_back_pointer(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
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
fn set_bisector_plane(
    e: &mut Engine,
    target: u32,
    (first, second): (u32, u32),
    radius: f32,
    point: Vec4,
) {
    let zero = e.global::<f32>(ZERO);
    let three = e.global::<f32>(THREE);
    let half = e.global::<f32>(HALF);
    let sum = addps(load_vec(e, first), load_vec(e, second));
    let scale = normalising_scale(sum_of_three(mulps(sum, sum)), zero, half, three);
    store_vec(e, target, mulps(splat(scale), sum));
    set_face_offset(e, target, radius, point);
}
fn set_face_offset(e: &mut Engine, plane: u32, radius: f32, point: Vec4) {
    let normal = load_vec(e, plane);
    let moved = mulps(addps(mulps(splat(radius), normal), point), normal);
    let zero = e.mem.f32(ZERO_VECTOR);
    e.mem
        .set_f32(plane + 0xc, crate::havok::quiet(zero - sum_of_three(moved)));
}
fn sixteen_byte_elements(bytes: i32) -> i32 {
    (bytes + ((bytes >> 31) & 0xf)) >> 4
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn subps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_of_three(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
const ZERO_VECTOR: u32 = 0x010c_7160;
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00de3520
pub fn hkp_convex_radius_builder_build_shape_display(
    e: &mut Engine,
    this: Ptr,
    shape: Ptr,
    transform: Ptr,
    out: Ptr,
) {
    visit_shape(e, this, shape, transform, out)
}

fn visit_shape(e: &mut Engine, this: Ptr, shape: Ptr, transform: Ptr, out: Ptr) {
    let (this, shape, transform, out) = (this.addr(), shape.addr(), transform.addr(), out.addr());
    let shape_type = e.mem.u32(shape + SHAPE_TYPE);
    let tolerance = e.mem.f32(this + BUILDER_TOLERANCE);
    match shape_type {
        2 | 3 | 4 | 6 => {
            let radius = convex_radius(e, shape);
            if tolerance < radius {
                match shape_type {
                    2 => build_cylinder_display(e, shape, transform, out, radius),
                    3 => build_triangle_display(e, shape, transform, out, radius),
                    4 => build_box_display(e, shape, transform, out, radius),
                    _ => build_convex_vertices_display(e, shape, transform, out, radius),
                }
            }
        }
        7..=10 | 22 | 23 => {
            let container = e.vcall(shape, 0x10, &args![]).u32();
            build_container_children(e, this, container, transform, out);
        }
        11 => e.with_stack(0x40, |e, local| {
            let local = local.addr();
            for (row, lane) in [(0, 0), (0x10, 1), (0x20, 2)] {
                for column in 0..4 {
                    let value = if column == lane { 1.0f32 } else { 0.0 };
                    e.mem.set_f32(local + row + 4 * column, value);
                }
            }
            let translation = load_vec(e, shape + 0x20);
            store_vec(e, local + 0x30, translation);
            let child = e.mem.u32(shape + 0x18);
            build_transformed_child(e, this, (child, local), transform, out);
        }),
        12 => {
            let child = e.mem.u32(shape + 0x18);
            build_transformed_child(e, this, (child, shape + 0x20), transform, out);
        }
        15 => {
            let child = e.mem.u32(shape + 0x14);
            build_transformed_child(e, this, (child, shape + 0x30), transform, out);
        }
        20 => {
            if tolerance < e.mem.f32(shape + SHAPE_RADIUS) {
                e.with_stack(0x200, |e, buffer| {
                    let buffer = buffer.addr();
                    let mut index = 0u32;
                    while (index as i32) < e.mem.i32(shape + 0x28) {
                        let container = e.mem.u32(shape + 0x20) + 0x10;
                        let keys = e.mem.u32(shape + 0x24);
                        let key = e.mem.u32(keys + index * 4);
                        let child = e.vcall(container, 0x14, &args![key, buffer]).u32();
                        build_child(e, this, child, transform, out);
                        index += 1;
                    }
                });
            }
        }
        27 => {
            let child = e.mem.u32(shape + 0x10);
            build_child(e, this, child, transform, out);
        }
        1 | 5 | 13 | 21 | 24 | 28 => {}
        _ => {
            let mut list = e.mem.u32(USER_BUILDER);
            let mut index = 0u32;
            while (index as i32) < e.mem.i32(list + 0xc) {
                let entries = e.mem.u32(list + 8);
                let function = e.mem.u32(entries + index * 8);
                let kind = e.mem.u32(entries + index * 8 + 4);
                if kind == shape_type {
                    e.call(function, &args![shape, transform, out, this]);
                    list = e.mem.u32(USER_BUILDER);
                }
                index += 1;
            }
        }
    }
}
