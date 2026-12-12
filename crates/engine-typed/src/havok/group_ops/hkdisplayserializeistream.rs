use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const GEOMETRY_CONSTRUCT: u32 = 0x00cc_e5e0;
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let allocator = router_allocator(e);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn allocate_object(e: &mut Engine, size: u16) -> u32 {
    let object = allocate(e, u32::from(size));
    e.mem.set_u16(object + 4, size);
    object
}
fn finish_with_transform(e: &mut Engine, out: Ptr, shape: u32, transform: u32) {
    e.mem.set_u32(out.addr(), shape);
    e.call(COPY_TRANSFORM, &args![shape + 0x10, transform]);
}
fn quiet_float(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}
fn read(e: &mut Engine, this: Ptr, buffer: u32, size: u32, count: u32) {
    typed_call!(
        FAMILY,
        0x00dd_8fe0,
        crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
            e,
            this.cast(),
            buffer,
            size,
            count as i32
        )
    );
}
const COPY_TRANSFORM: u32 = 0x00c6_cd60;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00ddada0
pub fn hk_display_serialize_i_stream_read_display_geometry(e: &mut Engine, this: Ptr, out: Ptr) {
    e.with_stack(0xb0, |e, block| {
        let b = (block.addr() + 0xf) & !0xf;
        read(e, this, b + 0x17, 1, 1);
        let kind = i32::from(e.mem.i8(b + 0x17)).wrapping_sub(1) as u32;
        let transform = b + 0x50;
        match kind {
            5 => {
                typed_call!(FAMILY,0x00dd_ac80, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_transform(e, this, Ptr::new(transform)));
                let geometry = allocate(e, 0x18);
                let geometry = if geometry != 0 {
                    e.call(GEOMETRY_CONSTRUCT, &args![geometry]).u32()
                } else {
                    0
                };
                typed_call!(FAMILY,0x00dd_acd0, crate::havok::service_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_geometry(e, this, Ptr::new(geometry)));
                let shape = allocate_object(e, 0x60);
                let shape = typed_call!(FAMILY,0x00de_1d20, crate::havok::group_ops::hkdisplayconvex::hk_display_convex_constructor(e, Ptr::new(shape), Ptr::new(geometry))).addr();
                finish_with_transform(e, out, shape, transform);
            }
            0 => {
                typed_call!(FAMILY,0x00dd_ac80, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_transform(e, this, Ptr::new(transform)));
                read(e, this, b + 0xc, 4, 1);
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                let radius = quiet_float(e, b + 0xc);
                let vector = load_vec(e, b + 0x20);
                store_vec(e, b + 0x30, vector);
                e.mem.set_f32(b + 0x3c, radius);
                read(e, this, b + 0x10, 4, 1);
                read(e, this, b + 0xc, 4, 1);
                let shape = allocate_object(e, 0x80);
                let (second, first) = (e.mem.u32(b + 0xc), e.mem.u32(b + 0x10));
                let shape = typed_call!(FAMILY,0x00e0_af50, crate::havok::object_ops::hkdisplaysphere::hk_display_sphere_constructor(e, Ptr::new(shape), Ptr::new(b + 0x30), first, second)).addr();
                finish_with_transform(e, out, shape, transform);
            }
            1 => {
                typed_call!(FAMILY,0x00dd_ac80, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_transform(e, this, Ptr::new(transform)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                let shape = allocate_object(e, 0x70);
                let shape = typed_call!(FAMILY,0x00de_1f50, crate::havok::sdk::hkdisplaybox::hk_display_box_construct(e, Ptr::new(shape), Ptr::new(b + 0x20))).addr();
                finish_with_transform(e, out, shape, transform);
            }
            2 => {
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x30)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                let shape = allocate_object(e, 0x80);
                let shape = typed_call!(FAMILY,0x00de_1190, crate::havok::sdk::hkdisplayaabb::construct_with_extents_copies_them_word_by_word(e, Ptr::new(shape), Ptr::new(b + 0x30), Ptr::new(b + 0x20))).addr();
                e.mem.set_u32(out.addr(), shape);
            }
            3 => {
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x30)));
                read(e, this, b + 0xc, 4, 1);
                read(e, this, b + 0x10, 4, 1);
                read(e, this, b + 0x18, 4, 1);
                let shape = allocate_object(e, 0x90);
                let (angle, scale) = (quiet_float(e, b + 0xc), quiet_float(e, b + 0x10));
                let sides = e.mem.u32(b + 0x18);
                let shape = typed_call!(FAMILY,0x00de_53b0, crate::havok::vector_ops::support_101_the_setter_copies_the_vectors_and_the_parameters_group_49::the_parameter_constructor_builds_the_block_and_copies_the_vectors(e, Ptr::new(shape), angle, scale, sides, Ptr::new(b + 0x30), Ptr::new(b + 0x20))).addr();
                e.mem.set_u32(out.addr(), shape);
            }
            4 => {
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x40)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x30)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                read(e, this, b + 0x10, 4, 1);
                read(e, this, b + 0x1c, 4, 1);
                read(e, this, b + 0xc, 4, 1);
                read(e, this, b + 0x18, 4, 1);
                let shape = allocate_object(e, 0xa0);
                let words = (
                    quiet_float(e, b + 0x1c),
                    quiet_float(e, b + 0xc),
                    quiet_float(e, b + 0x10),
                    e.mem.u32(b + 0x18),
                );
                let shape = typed_call!(FAMILY,0x00de_49b0, crate::havok::vector_ops::support_101_the_setter_copies_the_vectors_and_the_parameters::the_parameter_constructor_builds_the_block_and_copies_the_vectors(e, Ptr::new(shape), Ptr::new(b + 0x40), Ptr::new(b + 0x30), Ptr::new(b + 0x20), words.0, words.1, words.2, words.3)).addr();
                e.mem.set_u32(out.addr(), shape);
            }
            6 => {
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x90)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x30)));
                read(e, this, b + 0x1c, 4, 1);
                let value = quiet_float(e, b + 0x1c);
                e.mem.set_f32(b + 0x1c, value);
                store_vec(e, b + 0x40, [value; 4]);
                let shape = allocate_object(e, 0xa0);
                let shape = typed_call!(FAMILY,0x00de_4f20, crate::havok::vector_ops::hkdisplayplane::builds_the_header_and_copies_the_vectors(e, Ptr::new(shape), Ptr::new(b + 0x90), Ptr::new(b + 0x30), Ptr::new(b + 0x20), Ptr::new(b + 0x40))).addr();
                e.mem.set_u32(out.addr(), shape);
            }
            7 => {
                typed_call!(FAMILY,0x00dd_ac80, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_transform(e, this, Ptr::new(transform)));
                read(e, this, b + 0x18, 4, 1);
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x30)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                read(e, this, b + 0xc, 4, 1);
                read(e, this, b + 0x10, 4, 1);
                let shape = allocate_object(e, 0x90);
                let radius = quiet_float(e, b + 0x18);
                let (first, second) = (e.mem.u32(b + 0xc), e.mem.u32(b + 0x10));
                let shape = typed_call!(FAMILY,0x00d2_2dc0, crate::havok::sdk::hkdisplaycapsule::hk_display_capsule_construct(e, Ptr::new(shape), Ptr::new(b + 0x30), Ptr::new(b + 0x20), radius, first, second)).addr();
                finish_with_transform(e, out, shape, transform);
            }
            8 => {
                typed_call!(FAMILY,0x00dd_ac80, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_transform(e, this, Ptr::new(transform)));
                read(e, this, b + 0xc, 4, 1);
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x30)));
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::<()>::new(b + 0x20)));
                read(e, this, b + 0x10, 4, 1);
                read(e, this, b + 0x18, 4, 1);
                let shape = allocate_object(e, 0x90);
                let radius = quiet_float(e, b + 0xc);
                let (first, second) = (e.mem.u32(b + 0x10), e.mem.u32(b + 0x18));
                let shape = typed_call!(FAMILY,0x00d5_8510, crate::havok::vector_ops::hkdisplaycylinder::hk_display_cylinder_constructor(e, Ptr::new(shape), Ptr::new(b + 0x30), Ptr::new(b + 0x20), radius, first as i32, second as i32)).addr();
                finish_with_transform(e, out, shape, transform);
            }
            _ => {}
        }
    });
}
