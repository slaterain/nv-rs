use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
#[derive(Clone, Copy)]
struct Build {
    this: u32,
    shape: u32,
    transform: u32,
    array: u32,
    frame: u32,
}
fn build_bounds(e: &mut Engine, b: Build) {
    let s = b.frame;
    let tolerance = crate::havok::quiet_bits(e.global::<u32>(BOUNDS_TOLERANCE));
    e.vcall(
        b.shape,
        0x1c,
        &args![IDENTITY_TRANSFORM, tolerance, s + 0xe0],
    );
    let maximum = load_vec(e, s + 0xf0);
    let minimum = load_vec(e, s + 0xe0);
    let mask = load_bits(e, ABSOLUTE_MASK);
    store_bits(e, s + 0x80, [0; 4]);
    let extent = zip_with(maximum, minimum, |high, low| high - low);
    let absolute = [
        extent[0].to_bits() & mask[0],
        extent[1].to_bits() & mask[1],
        extent[2].to_bits() & mask[2],
        extent[3].to_bits() & mask[3],
    ];
    store_bits(e, s + 0x40, absolute);
    let (x, y, z) = (
        f32::from_bits(absolute[0]),
        f32::from_bits(absolute[1]),
        f32::from_bits(absolute[2]),
    );
    let axis: u32 = if y > x {
        if z > y {
            2
        } else {
            1
        }
    } else if z > x {
        2
    } else {
        0
    };
    let half = f32::from_bits(e.global::<u32>(HALF_F32));
    e.mem.set_u32(s + 0x80 + 4 * axis, 1.0f32.to_bits());
    let half_extent = zip_with([half; 4], extent, |factor, value| factor * value);
    store_vec(e, s + 0xc0, half_extent);
    let centre = zip_with(half_extent, minimum, |value, low| value + low);
    store_vec(e, s + 0xa0, centre);
    let object = allocate_object(e, 0xa0);
    let made = typed_call!(
        FAMILY,
        0x00de_4f20,
        crate::havok::vector_ops::hkdisplayplane::builds_the_header_and_copies_the_vectors(
            e,
            Ptr::new(object),
            Ptr::new(b.shape + 0x10),
            Ptr::new(s + 0x80),
            Ptr::new(s + 0xa0),
            Ptr::new(s + 0xc0)
        )
    )
    .addr();
    finish_object(e, b, made);
}
fn build_box(e: &mut Engine, b: Build) {
    let object = allocate_object(e, 0x70);
    let made = typed_call!(
        FAMILY,
        0x00de_1f50,
        crate::havok::sdk::hkdisplaybox::hk_display_box_construct(
            e,
            Ptr::new(object),
            Ptr::new(b.shape + 0x20)
        )
    )
    .addr();
    finish_object(e, b, made);
}
fn build_capsule(e: &mut Engine, b: Build) {
    let object = allocate_object(e, 0x90);
    let radius = crate::havok::quiet_bits(e.mem.u32(b.shape + 0x10));
    e.mem.set_u32(b.frame + 0xc, radius);
    let made = typed_call!(
        FAMILY,
        0x00d2_2dc0,
        crate::havok::sdk::hkdisplaycapsule::hk_display_capsule_construct(
            e,
            Ptr::new(object),
            Ptr::new(b.shape + 0x30),
            Ptr::new(b.shape + 0x20),
            f32::from_bits(radius),
            6u32,
            1u32
        )
    )
    .addr();
    finish_object(e, b, made);
}
fn build_child(e: &mut Engine, b: Build, child: u32, transform: u32) {
    visit_shape(
        e,
        Ptr::new(b.this),
        Ptr::new(child),
        Ptr::new(transform),
        Ptr::new(b.array),
    );
}
fn build_container_children(e: &mut Engine, b: Build) {
    let container = e.vcall(b.shape, 0x10, &args![]).u32();
    let mut key = e.vcall(container, 8, &args![]).u32();
    while key != NO_KEY {
        let child = e.vcall(container, 0x14, &args![key, b.frame + 0x160]).u32();
        build_child(e, b, child, b.transform);
        key = e.vcall(container, 0xc, &args![key]).u32();
    }
}
fn build_convex_vertices(e: &mut Engine, b: Build) {
    let s = b.frame;
    let count = e.vcall(b.shape, 0x2c, &args![]).u32();
    e.mem.set_u32(s + 0x40, 0);
    e.mem.set_u32(s + 0x44, 0);
    e.mem.set_u32(s + 0x48, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    let rounded = ((count << 4).wrapping_add(0x7f)) & 0xffff_ff80;
    e.mem.set_u32(router, rounded.wrapping_add(top));
    e.mem.set_u32(s + 0x40, top);
    e.mem.set_u32(s + 0x48, count | 0x8000_0000);
    e.mem.set_u32(s + 0x4c, top);
    reserve_to(e, s + 0x40, count as i32);
    let scratch = e.mem.u32(s + 0x40);
    e.mem.set_u32(s + 0x44, count);
    let vertices = e.vcall(b.shape, 0x30, &args![scratch]).u32();
    e.mem.set_u32(s + 0xc, vertices);
    e.mem.set_u32(s + 0x80, 0);
    e.mem.set_u32(s + 0x84, 0);
    e.mem.set_u32(s + 0x88, 0x8000_0000);
    reserve_to(e, s + 0x80, count as i32);
    e.mem.set_u32(s + 0x84, count);
    if (count as i32) > 0 {
        let mut offset = 0;
        let mut left = count;
        loop {
            let source = e.mem.u32(s + 0xc);
            let target = e.mem.u32(s + 0x80);
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(target + offset),
                    Ptr::new(b.transform),
                    Ptr::new(source + offset)
                )
            );
            offset += 0x10;
            left = left.wrapping_sub(1);
            if left == 0 {
                break;
            }
        }
    }
    let allocator = router_allocator(e);
    let allocated = e.vcall(allocator, 4, &args![0x18u32]).u32();
    let mut record = 0;
    if allocated != 0 {
        e.mem.set_u32(allocated, 0);
        e.mem.set_u32(allocated + 4, 0);
        e.mem.set_u32(allocated + 8, 0x8000_0000);
        e.mem.set_u32(allocated + 0xc, 0);
        e.mem.set_u32(allocated + 0x10, 0);
        e.mem.set_u32(allocated + 0x14, 0x8000_0000);
        record = allocated;
    }
    let data = e.mem.u32(s + 0x80);
    let size = e.mem.u32(s + 0x84);
    e.mem.set_u32(s + 0xd4, data);
    e.mem.set_u32(s + 0xd8, size);
    e.mem.set_u32(s + 0xdc, 0x10);
    typed_call!(
        FAMILY,
        0x00d5_a5e0,
        crate::havok::dispatch_ops::hkgeometryutility::hk_geometry_utility_create_convex_geometry(
            e,
            s + 0xd4,
            record
        )
    );
    let convex = allocate_object(e, 0x60);
    let made = typed_call!(
        FAMILY,
        0x00de_1d20,
        crate::havok::group_ops::hkdisplayconvex::hk_display_convex_constructor(
            e,
            Ptr::new(convex),
            Ptr::new(record)
        )
    )
    .addr();
    push_back(e, b.array, made);
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(s + 0x88);
    e.mem.set_u32(s + 0x84, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(s + 0x80);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 4]);
    }
    let saved = e.mem.u32(s + 0x4c);
    e.mem.set_u32(s + 0x80, 0);
    e.mem.set_u32(s + 0x88, 0x8000_0000);
    if saved == e.mem.u32(s + 0x40) {
        e.mem.set_u32(s + 0x44, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, saved);
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(s + 0x48);
    e.mem.set_u32(s + 0x44, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(s + 0x40);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 4]);
    }
}
fn build_cylinder(e: &mut Engine, b: Build) {
    let s = b.frame;
    typed_call!(
        FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            Ptr::new(s + 0xc0),
            Ptr::new(b.transform),
            Ptr::new(b.shape + 0x30)
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            Ptr::new(s + 0xa0),
            Ptr::new(b.transform),
            Ptr::new(b.shape + 0x20)
        )
    );
    let object = allocate_object(e, 0x90);

    let radius = f64::from(typed_call!(
        FAMILY,
        0x00d5_71a0,
        crate::havok::sdk::hkpcylindershape::hkp_cylinder_shape_get_cylinder_radius(
            e,
            Ptr::new(b.shape)
        )
    ));
    let made = typed_call!(
        FAMILY,
        0x00d5_8510,
        crate::havok::vector_ops::hkdisplaycylinder::hk_display_cylinder_constructor(
            e,
            Ptr::new(object),
            Ptr::new(s + 0xc0),
            Ptr::new(s + 0xa0),
            crate::native::to_float(radius),
            9i32,
            1i32
        )
    )
    .addr();
    finish_object(e, b, made);
}
fn build_extra(e: &mut Engine, b: Build) {
    let shape_type = e.mem.u32(b.shape + 0xc);
    let table: u32 = e.global(EXTRA_BUILDERS);
    let mut index = 0;
    if e.mem.i32(table + 0xc) > 0 {
        let mut table = table;
        loop {
            let entry = e.mem.u32(table + 8) + 8 * index as u32;
            if e.mem.u32(entry + 4) == shape_type {
                let builder = e.mem.u32(entry);
                e.call(builder, &args![b.shape, b.transform, b.array, b.this]);
                table = e.global(EXTRA_BUILDERS);
            }
            index += 1;
            if index >= e.mem.i32(table + 0xc) {
                break;
            }
        }
    }
}
fn build_height_field(e: &mut Engine, b: Build) {
    let s = b.frame;
    let current = typed_call!(FAMILY,0x00dd_fc30, crate::havok::sweep_ops::hkpshapedisplaybuilder::hkp_shape_display_builder_get_current_raw_geometry(e, Ptr::<()>::new(b.this), Ptr::<()>::new(b.array)));
    let raw = e.mem.u32(current + 8);
    e.mem.set_u32(s + 0x10, raw);
    let scale = load_bits(e, b.shape + 0x20);
    store_bits(e, s + 0x40, scale);
    e.mem.set_u32(s + 0x28, 0);
    if e.mem.i32(b.shape + 0x10) - 1 <= 0 {
        return;
    }
    let one: f64 = e.global(DOUBLE_ONE);
    let zero: f64 = e.global(DOUBLE_ZERO);
    let zero_float = f32::from_bits(e.global::<u32>(ZERO_F32));
    loop {
        let x = e.mem.i32(s + 0x28);
        e.mem.set_u32(s + 0xc, 0);
        if e.mem.i32(b.shape + 0x14) - 1 > 0 {
            let faces = raw + 0xc;
            let x_float = x as f32;
            let x_low = crate::native::to_float(f64::from(x_float) + zero);
            let x_high = crate::native::to_float(f64::from(x_float) + one);
            e.mem.set_u32(s + 0x2c, x_low.to_bits());
            e.mem.set_u32(s + 0x90, x_high.to_bits());
            loop {
                let z = e.mem.i32(s + 0xc);
                let height_00 = e.vcall(b.shape, 0x34, &args![x, z]).f32();
                let z_float = z as f32;
                let z_low = crate::native::to_float(f64::from(z_float) + zero);
                let height_01 = e.vcall(b.shape, 0x34, &args![x, z + 1]).f32();
                let z_high = crate::native::to_float(f64::from(z_float) + one);
                let height_10 = e.vcall(b.shape, 0x34, &args![x + 1, z]).f32();
                let height_11 = e.vcall(b.shape, 0x34, &args![x + 1, z + 1]).f32();
                e.mem.set_i32(s + 0xc, z + 1);
                let scale = load_vec(e, s + 0x40);
                let corner = |left: f32, height: f32, depth: f32| {
                    zip_with([left, height, depth, zero_float], scale, |point, factor| {
                        point * factor
                    })
                };
                store_vec(e, s + 0xa0, corner(x_low, height_00, z_low));
                store_vec(e, s + 0xc0, corner(x_low, height_01, z_high));
                store_vec(e, s + 0x80, corner(x_high, height_10, z_low));
                store_vec(e, s + 0xe0, corner(x_high, height_11, z_high));
                let base = e.mem.u32(raw + 4);
                e.mem.set_u32(s + 0x30, base);
                let first = reserve_more(e, raw, 4);
                e.mem.set_u32(raw + 4, first + 4);
                let slot = element(e, raw, first);
                for (index, corner_at) in [0xa0, 0xc0, 0x80, 0xe0].iter().enumerate() {
                    typed_call!(
                        FAMILY,
                        0x00c7_f640,
                        crate::havok::maths::set_transformed_pos(
                            e,
                            Ptr::new(
                                slot + 0x10
                                    * u32::try_from(index).expect("index fits in a game word")
                            ),
                            Ptr::new(b.transform),
                            Ptr::new(s + corner_at)
                        )
                    );
                }
                e.vcall(b.shape, 0x38, &args![s + 0x5f]);
                let flipped = e.mem.u8(s + 0x5f) != 0;
                let face = reserve_more(e, faces, 2);
                e.mem.set_u32(faces + 4, face + 2);
                let record = element(e, faces, face);
                if flipped {
                    set_triangle(e, record, base, base + 1, base + 3);
                    set_triangle(e, record + 0x10, base, base + 3, base + 2);
                } else {
                    set_triangle(e, record, base, base + 1, base + 2);
                    set_triangle(e, record + 0x10, base + 3, base + 2, base + 1);
                }
                if e.mem.i32(s + 0xc) >= e.mem.i32(b.shape + 0x14) - 1 {
                    break;
                }
            }
        }
        let next = e.mem.i32(s + 0x28) + 1;
        e.mem.set_i32(s + 0x28, next);
        if next >= e.mem.i32(b.shape + 0x10) - 1 {
            break;
        }
    }
}
fn build_list_children(e: &mut Engine, b: Build) {
    let container = b.shape + 0x10;
    let mut key = e.vcall(container, 8, &args![]).u32();
    while key != NO_KEY {
        let records = e.mem.u32(b.shape + 0x18);
        let child = e.mem.u32(records + 16 * key);
        build_child(e, b, child, b.transform);
        key = e.vcall(container, 0xc, &args![key]).u32();
    }
}
fn build_positioned_spheres(e: &mut Engine, b: Build) {
    let s = b.frame;
    if e.mem.i32(b.shape + 0x10) <= 0 {
        return;
    }
    store_bits(e, s + 0x80, [0; 4]);
    let mut cursor = b.shape + 0x20;
    let mut index = 0;
    loop {
        let tail = load_bits(e, POSITION_TAIL);
        store_bits(e, s + 0x40, tail);
        let radius = crate::havok::quiet_bits(e.mem.u32(cursor + 0xc));
        e.mem.set_u32(s + 0x4c, radius);
        let object = allocate_object(e, 0x80);
        let (second, first) = environment_words(e, b);
        let made = typed_call!(
            FAMILY,
            0x00e0_af50,
            crate::havok::object_ops::hkdisplaysphere::hk_display_sphere_constructor(
                e,
                Ptr::new(object),
                Ptr::new(s + 0x40),
                second,
                first
            )
        )
        .addr();
        let zeros = load_bits(e, s + 0x80);
        store_bits(e, made + 0x10, zeros);
        store_bits(e, made + 0x20, zeros);
        store_bits(e, made + 0x30, zeros);
        e.mem.set_u32(made + 0x10, 1.0f32.to_bits());
        e.mem.set_u32(made + 0x24, 1.0f32.to_bits());
        e.mem.set_u32(made + 0x38, 1.0f32.to_bits());
        store_bits(e, made + 0x40, zeros);
        let position = load_bits(e, cursor);
        store_bits(e, made + 0x40, position);
        push_back(e, b.array, made);
        cursor += 0x10;
        index += 1;
        if index >= e.mem.i32(b.shape + 0x10) {
            break;
        }
    }
}
fn build_segments(e: &mut Engine, b: Build) {
    let current = typed_call!(FAMILY,0x00dd_fc30, crate::havok::sweep_ops::hkpshapedisplaybuilder::hkp_shape_display_builder_get_current_raw_geometry(e, Ptr::<()>::new(b.this), Ptr::<()>::new(b.array)));
    let raw = e.mem.u32(current + 8);
    if e.mem.i32(b.shape + 0x14) <= 0 {
        return;
    }
    let zero = f32::from_bits(e.global::<u32>(ZERO_F32));
    let small = f32::from_bits(e.global::<u32>(SMALL_FLOAT));
    let offset = [small, zero, zero, zero];
    let faces = raw + 0xc;
    let mut index: u32 = 2;
    let mut byte_offset = 0;
    let mut item = 0;
    loop {
        let data = e.mem.u32(b.shape + 0x10) + byte_offset;
        let first_point = load_bits(e, data);
        let second_point = load_bits(e, data + 0x10);
        let at = reserve_more(e, raw, 1);
        e.mem.set_u32(raw + 4, at + 1);
        let slot = element(e, raw, at);
        store_bits(e, slot, first_point);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(slot),
                Ptr::new(b.transform),
                Ptr::new(slot)
            )
        );
        let at = reserve_more(e, raw, 1);
        e.mem.set_u32(raw + 4, at + 1);
        let slot = element(e, raw, at);
        let moved = zip_with(first_point.map(f32::from_bits), offset, |x, y| x + y);
        store_vec(e, slot, moved);
        let at = reserve_more(e, raw, 1);
        e.mem.set_u32(raw + 4, at + 1);
        let slot = element(e, raw, at);
        store_bits(e, slot, second_point);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(slot),
                Ptr::new(b.transform),
                Ptr::new(slot)
            )
        );
        let face = reserve_more(e, faces, 1);
        e.mem.set_u32(raw + 0x10, face + 1);
        let record = element(e, faces, face);
        set_triangle(e, record, index - 2, index - 1, index);
        byte_offset += 0x20;
        index += 3;
        item += 1;
        if item >= e.mem.i32(b.shape + 0x14) {
            break;
        }
    }
}
fn build_sphere(e: &mut Engine, b: Build) {
    let s = b.frame;
    store_bits(e, s + 0x40, [0; 4]);
    let radius = crate::havok::quiet_bits(e.mem.u32(b.shape + 0x10));
    e.mem.set_u32(s + 0x4c, radius);
    let object = allocate_object(e, 0x80);
    let (second, first) = environment_words(e, b);
    let made = typed_call!(
        FAMILY,
        0x00e0_af50,
        crate::havok::object_ops::hkdisplaysphere::hk_display_sphere_constructor(
            e,
            Ptr::new(object),
            Ptr::new(s + 0x40),
            second,
            first
        )
    )
    .addr();
    finish_object(e, b, made);
}
fn build_transformed_child(e: &mut Engine, b: Build, offset: u32, child_offset: u32) {
    let s = b.frame;
    typed_call!(
        FAMILY,
        0x00cb_2240,
        crate::havok::maths::set_mul(
            e,
            Ptr::new(s + 0x120),
            Ptr::new(b.transform),
            Ptr::new(b.shape + offset)
        )
    );
    let child = e.mem.u32(b.shape + child_offset);
    build_child(e, b, child, s + 0x120);
}
fn build_translated_child(e: &mut Engine, b: Build) {
    let s = b.frame;
    for row in 0..3 {
        store_bits(e, s + 0xe0 + 0x10 * row, [0; 4]);
        e.mem.set_u32(s + 0xe0 + 0x14 * row, 1.0f32.to_bits());
    }
    let translation = load_bits(e, b.shape + 0x20);
    store_bits(e, s + 0x110, translation);
    typed_call!(
        FAMILY,
        0x00cb_2240,
        crate::havok::maths::set_mul(
            e,
            Ptr::new(s + 0x120),
            Ptr::new(b.transform),
            Ptr::new(s + 0xe0)
        )
    );
    let child = e.mem.u32(b.shape + 0x18);
    build_child(e, b, child, s + 0x120);
}
fn build_triangle(e: &mut Engine, b: Build) {
    let s = b.frame;
    let current = typed_call!(FAMILY,0x00dd_fc30, crate::havok::sweep_ops::hkpshapedisplaybuilder::hkp_shape_display_builder_get_current_raw_geometry(e, Ptr::<()>::new(b.this), Ptr::<()>::new(b.array)));
    let raw = e.mem.u32(current + 8);
    let base = e.mem.u32(raw + 4);
    e.mem.set_u32(s + 0x2c, base);
    let first = reserve_more(e, raw, 3);
    e.mem.set_u32(raw + 4, first + 3);
    let slot = element(e, raw, first);
    typed_call!(
        FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            Ptr::new(slot),
            Ptr::new(b.transform),
            Ptr::new(b.shape + 0x20)
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            Ptr::new(slot + 0x10),
            Ptr::new(b.transform),
            Ptr::new(b.shape + 0x30)
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            Ptr::new(slot + 0x20),
            Ptr::new(b.transform),
            Ptr::new(b.shape + 0x40)
        )
    );
    let faces = raw + 0xc;
    let face = reserve_more(e, faces, 1);
    e.mem.set_u32(faces + 4, face + 1);
    let record = element(e, faces, face);
    set_triangle(e, record, base, base + 1, base + 2);
    let extrusion = load_vec(e, b.shape + 0x50);
    let squares = zip_with(extrusion, extrusion, |x, y| x * y);
    let sum = squares[2] + (squares[1] + squares[0]);
    let length = sum.sqrt();
    e.mem.set_u32(s + 0xc, length.to_bits());
    if 0.0 < length {
        let extrusion = load_vec(e, b.shape + 0x50);
        let first_point = load_vec(e, b.shape + 0x20);
        let second_point = load_vec(e, b.shape + 0x30);
        let third_point = load_vec(e, b.shape + 0x40);
        store_vec(e, s + 0xa0, zip_with(extrusion, first_point, |x, y| x + y));
        store_vec(e, s + 0xc0, zip_with(second_point, extrusion, |x, y| x + y));
        store_vec(e, s + 0x40, zip_with(third_point, extrusion, |x, y| x + y));
        let first = reserve_more(e, raw, 3);
        e.mem.set_u32(raw + 4, first + 3);
        let slot = element(e, raw, first);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(slot),
                Ptr::new(b.transform),
                Ptr::new(s + 0xa0)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(slot + 0x10),
                Ptr::new(b.transform),
                Ptr::new(s + 0xc0)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(slot + 0x20),
                Ptr::new(b.transform),
                Ptr::new(s + 0x40)
            )
        );
        let face = reserve_more(e, faces, 7);
        e.mem.set_u32(faces + 4, face + 7);
        let record = element(e, faces, face);
        let sides = [
            [base + 3, base + 1, base],
            [base + 3, base + 4, base + 1],
            [base + 4, base + 5, base + 1],
            [base + 5, base + 2, base + 1],
            [base + 5, base, base + 2],
            [base + 5, base + 3, base],
            [base + 5, base + 4, base + 3],
        ];
        for (index, side) in sides.iter().enumerate() {
            set_triangle(
                e,
                record + 16 * u32::try_from(index).expect("index fits in a game word"),
                side[0],
                side[1],
                side[2],
            );
        }
    }
}
fn build_triangle_list(e: &mut Engine, b: Build) {
    let s = b.frame;
    let allocator = router_allocator(e);
    let allocated = e.vcall(allocator, 4, &args![0x18u32]).u32();
    let raw = if allocated != 0 {
        e.call(RAW_GEOMETRY_CONSTRUCTOR, &args![allocated]).u32()
    } else {
        0
    };
    e.mem.set_u32(s + 0x28, 0);
    if e.mem.i32(b.shape + 0x28) > 0 {
        loop {
            let index = e.mem.u32(s + 0x28);
            let container = e.mem.u32(b.shape + 0x20);
            let keys = e.mem.u32(b.shape + 0x24);
            let key = e.mem.u32(keys + 4 * index);
            let child = e
                .vcall(container + 0x10, 0x14, &args![key, s + 0x160])
                .u32();
            e.mem.set_u32(s + 0xc, child);
            let faces = raw + 0xc;
            let face = reserve_more(e, faces, 1);
            e.mem.set_u32(raw + 0x10, face + 1);
            let base = e.mem.u32(raw + 4);
            let record = element(e, faces, face);
            set_triangle(e, record, base, base + 1, base + 2);
            let mut point = child + 0x20;
            for _ in 0..3 {
                let vertex = reserve_more(e, raw, 1);
                e.mem.set_u32(raw + 4, vertex + 1);
                let slot = element(e, raw, vertex);
                typed_call!(
                    FAMILY,
                    0x00c7_f640,
                    crate::havok::maths::set_transformed_pos(
                        e,
                        Ptr::new(slot),
                        Ptr::new(b.transform),
                        Ptr::new(point)
                    )
                );
                point += 0x10;
            }
            let next = index + 1;
            e.mem.set_u32(s + 0x28, next);
            if (next as i32) >= e.mem.i32(b.shape + 0x28) {
                break;
            }
        }
    }
    let convex = allocate_object(e, 0x60);
    let made = typed_call!(
        FAMILY,
        0x00de_1d20,
        crate::havok::group_ops::hkdisplayconvex::hk_display_convex_constructor(
            e,
            Ptr::new(convex),
            Ptr::new(raw)
        )
    )
    .addr();
    push_back(e, b.array, made);
}
const ABSOLUTE_MASK: u32 = 0x0101_7d10;
const BOUNDS_TOLERANCE: u32 = 0x0101_7d00;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const EXTRA_BUILDERS: u32 = 0x0126_9ce0;
const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
const NO_KEY: u32 = 0xffff_ffff;
const POSITION_TAIL: u32 = 0x0126_7e30;
const RAW_GEOMETRY_CONSTRUCTOR: u32 = 0x00cc_e5e0;
const SMALL_FLOAT: u32 = 0x0101_3ea4;
fn allocate_object(e: &mut Engine, size: u32) -> u32 {
    let allocator = router_allocator(e);
    let object = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        object + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    object
}
fn element(e: &Engine, array: u32, index: u32) -> u32 {
    e.mem.u32(array) + 16 * index
}
fn environment_words(e: &Engine, b: Build) -> (u32, u32) {
    (e.mem.u32(b.this + 0xc), e.mem.u32(b.this + 8))
}
fn finish_object(e: &mut Engine, b: Build, object: u32) {
    e.call(SET_TRANSFORM, &args![object + 0x10, b.transform]);
    push_back(e, b.array, object);
}
fn push_back(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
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
    e.mem.set_u32(data + 4 * size, value);
    e.mem.set_u32(array + 4, size + 1);
}
fn reserve_more(e: &mut Engine, array: u32, more: i32) -> u32 {
    let size = e.mem.u32(array + 4);
    reserve_to(e, array, (size as i32).wrapping_add(more));
    size
}
fn reserve_to(e: &mut Engine, array: u32, need: i32) {
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < need {
        let doubled = capacity.wrapping_add(capacity);
        let target = if need >= doubled { need } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target,
                0x10u32 as i32
            )
        );
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn set_triangle(e: &mut Engine, at: u32, first: u32, second: u32, third: u32) {
    e.mem.set_u32(at, first);
    e.mem.set_u32(at + 4, second);
    e.mem.set_u32(at + 8, third);
    e.mem.set_u32(at + 0xc, NO_KEY);
}
const SET_TRANSFORM: u32 = 0x00c6_cd60;
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
const HALF_F32: u32 = 0x0101_6248;
const ZERO_F32: u32 = 0x0101_1d78;
// Typed from 00ddfd10
pub fn hkp_shape_display_builder_build_shape_display(
    e: &mut Engine,
    this: Ptr,
    shape: Ptr,
    transform: Ptr,
    array: Ptr,
) {
    visit_shape(e, this, shape, transform, array)
}

fn visit_shape(e: &mut Engine, this: Ptr, shape: Ptr, transform: Ptr, array: Ptr) {
    let shape_address = shape.addr();
    let shape_type = e.mem.u32(shape_address + 0xc);
    e.with_stack(0x400, |e, frame| {
        let b = Build {
            this: this.addr(),
            shape: shape_address,
            transform: transform.addr(),
            array: array.addr(),
            frame: frame.addr(),
        };
        match shape_type {
            1 => build_sphere(e, b),
            2 => build_cylinder(e, b),
            3 => build_triangle(e, b),
            4 => build_box(e, b),
            5 => build_capsule(e, b),
            6 => build_convex_vertices(e, b),
            7 | 8 | 10 | 14 | 16 | 22 | 23 => build_container_children(e, b),
            9 => build_list_children(e, b),
            11 => build_translated_child(e, b),
            12 => build_transformed_child(e, b, 0x20, 0x18),
            13 => build_height_field(e, b),
            15 => build_transformed_child(e, b, 0x30, 0x14),
            20 => build_triangle_list(e, b),
            21 => build_positioned_spheres(e, b),
            24 => build_segments(e, b),
            27 => {
                let child = e.mem.u32(b.shape + 0x10);
                build_child(e, b, child, b.transform);
            }
            28 => build_bounds(e, b),
            _ => build_extra(e, b),
        }
    });
}
