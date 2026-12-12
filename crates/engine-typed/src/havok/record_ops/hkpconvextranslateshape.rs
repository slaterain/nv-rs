use super::layouts::HkpConvexTranslateShape;
use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const SLOT_CALC_SIZE_FOR_SPU: u32 = 0x18;
const SLOT_NUM_COLLISION_SPHERES: u32 = 0x2c;
const CHILD_LABEL: u32 = 0x010c_6fec;
const TRANSLATE_SHAPE_CLASS: u32 = 0x0126_8940;
const CONTAINER: u32 = 0x14;
const SLOT_MAXIMUM_PROJECTION: u32 = 0x0c;
fn translation(e: &Engine, this: Ptr<HkpConvexTranslateShape>) -> Vec4 {
    load_vec(e, this.addr() + TRANSLATION)
}
const TRANSLATION: u32 = 0x20;

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

const SLOT_SUPPORTING_VERTEX: u32 = 0x38;
fn add_translation(e: &mut Engine, this: Ptr<HkpConvexTranslateShape>, address: u32) {
    let moved = zip_with(translation(e, this), load_vec(e, address), |p, q| p + q);
    store_vec(e, address, moved);
}

const SLOT_CONVERT_VERTEX_IDS: u32 = 0x3c;
const SLOT_CENTRE: u32 = 0x44;
const SLOT_FIRST_VERTEX: u32 = 0x34;
const SLOT_COLLISION_SPHERES: u32 = 0x30;
const SLOT_AABB: u32 = 0x1c;
const PROFILE_BEGIN_CAST_RAY: u32 = 0x010d_1074;
const SLOT_CAST_RAY: u32 = 0x20;
fn moved_ray(e: &mut Engine, this: Ptr<HkpConvexTranslateShape>, input: u32, local: u32) {
    for word in 0..12 {
        let value = e.mem.u32(input + 4 * word);
        e.mem.set_u32(local + 4 * word, value);
    }
    let t = translation(e, this);
    for point in [0, 0x10] {
        let moved = zip_with(load_vec(e, input + point), t, |p, q| p - q);
        store_vec(e, local + point, moved);
    }
}
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;

const PROFILE_END: u32 = 0x010c_41f8;

fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const SLOT_CAST_RAY_WITH_COLLECTOR: u32 = 0x24;
// Typed from 00dd5e10
pub fn hkp_convex_translate_shape_calc_size_for_spu(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    first: u32,
    limit: i32,
) -> i32 {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    let room = limit.wrapping_sub(0x30);
    let size = e
        .vcall(child, SLOT_CALC_SIZE_FOR_SPU, &args![first, room])
        .i32();
    if !(0..=room).contains(&size) {
        return -1;
    }
    if child == this.addr() + 0x30 {
        e.mem.set_u32(this.addr() + 0x1c, 0);
        size.wrapping_add(0x30)
    } else {
        e.mem.set_u32(this.addr() + 0x1c, size as u32);
        0x30
    }
}

// Typed from 00dd5e60
pub fn hkp_convex_translate_shape_get_num_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
) -> u32 {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    e.vcall(child, SLOT_NUM_COLLISION_SPHERES, &args![]).u32()
}

// Typed from 00dd5e70
pub fn hkp_convex_translate_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    collector: u32,
    _unused_1: u32,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    e.vcall(collector, 0xc, &args![CHILD_LABEL, child, 0u32]);
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            this.cast(),
            Ptr::new(collector),
            Ptr::new(TRANSLATE_SHAPE_CLASS)
        )
    );
}

// Typed from 00dd5ea0
pub fn hkp_convex_translate_shape_get_container(
    _e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
) -> u32 {
    this.addr() + CONTAINER
}

// Typed from 00dd5eb0
pub fn hkp_convex_translate_shape_get_maximum_projection(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    direction: Ptr,
) -> f32 {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    let projection = x87_quiet(
        e.vcall(child, SLOT_MAXIMUM_PROJECTION, &args![direction])
            .f32(),
    );
    let offset = sum3(zip_with(
        translation(e, this),
        load_vec(e, direction.addr()),
        |p, q| p * q,
    ));
    x87_quiet(crate::native::to_float(offset as f64 + projection as f64))
}

// Typed from 00dd5f10
pub fn hkp_convex_translate_shape_get_supporting_vertex_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    direction: Ptr,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    e.vcall(child, SLOT_SUPPORTING_VERTEX, &args![direction, out]);
    add_translation(e, this, out.addr());
}

// Typed from 00dd5f50
pub fn hkp_convex_translate_shape_convert_vertex_ids_to_vertices_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    ids: Ptr,
    count: i32,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    e.vcall(child, SLOT_CONVERT_VERTEX_IDS, &args![ids, count, out]);
    for index in 0..u32::try_from(count).unwrap_or_default() {
        add_translation(e, this, out.addr() + 0x10 * index);
    }
}

// Typed from 00dd5fa0
pub fn hkp_convex_translate_shape_get_centre_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    e.vcall(child, SLOT_CENTRE, &args![out]);
    add_translation(e, this, out.addr());
}

// Typed from 00dd5fd0
pub fn hkp_convex_translate_shape_get_first_vertex(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    e.vcall(child, SLOT_FIRST_VERTEX, &args![out]);
    add_translation(e, this, out.addr());
}

// Typed from 00dd6000
pub fn hkp_convex_translate_shape_get_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    out: Ptr,
) -> Ptr {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    let spheres = e.vcall(child, SLOT_COLLISION_SPHERES, &args![out]).u32();
    let count = e.vcall(child, SLOT_NUM_COLLISION_SPHERES, &args![]).i32();
    let moved = translation(e, this);
    for index in 0..u32::try_from(count).unwrap_or_default() {
        let sphere = load_vec(e, spheres + 0x10 * index);
        store_vec(
            e,
            out.addr() + 0x10 * index,
            zip_with(sphere, moved, |p, q| p + q),
        );
    }
    out
}

// Typed from 00dd6060
pub fn hkp_convex_translate_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    e.vcall(
        child,
        SLOT_AABB,
        &args![transform, x87_quiet(tolerance), out],
    );
    let t = translation(e, this);
    let columns: [Vec4; 3] = std::array::from_fn(|index| {
        load_vec(
            e,
            transform.addr() + 0x10 * u32::try_from(index).expect("index fits in a game word"),
        )
    });
    let world: Vec4 = std::array::from_fn(|lane| {
        (t[1] * columns[1][lane] + t[0] * columns[0][lane]) + t[2] * columns[2][lane]
    });
    for corner in 0..2 {
        let address = out.addr() + 0x10 * corner;
        let moved = zip_with(load_vec(e, address), world, |p, q| p + q);
        store_vec(e, address, moved);
    }
}

// Typed from 00dd60e0
pub fn hkp_convex_translate_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, PROFILE_BEGIN_CAST_RAY);
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    let out = output.addr();
    e.with_stack(0x30, |e, local| {
        moved_ray(e, this, input.addr(), local.addr());
        let depth = e.mem.u32(out + OUT_SHAPE_KEY_INDEX);
        e.mem
            .set_u32(out + OUT_SHAPE_KEY_INDEX, depth.wrapping_add(1));
        e.vcall(child, SLOT_CAST_RAY, &args![result, local, output]);
        let depth = e.mem.u32(out + OUT_SHAPE_KEY_INDEX).wrapping_sub(1);
        e.mem.set_u32(out + OUT_SHAPE_KEY_INDEX, depth);
        if e.mem.u8(result.addr()) != 0 {
            e.mem.set_u32(
                out.wrapping_add(depth.wrapping_mul(4))
                    .wrapping_add(OUT_SHAPE_KEYS),
                0,
            );
        }
    });
    profile_record(e, PROFILE_END);
    result
}

// Typed from 00dd61b0
pub fn hkp_convex_translate_shape_cast_ray_with_collector_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    input: Ptr,
    cd_body: Ptr,
    collector: Ptr,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    let t = translation(e, this);
    // Local copy of the ray (0x30), the translation transform (0x40), the
    // product (0x40) and the child's body (0x10).
    e.with_stack(0xc0, |e, block| {
        let base = block.addr();
        let (local_input, local_transform, local_world, child_body) =
            (base, base + 0x30, base + 0x70, base + 0xb0);
        moved_ray(e, this, input.addr(), local_input);
        let identity: [Vec4; 3] = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ];
        for (index, column) in identity.into_iter().enumerate() {
            store_vec(
                e,
                local_transform + 0x10 * u32::try_from(index).expect("index fits in a game word"),
                column,
            );
        }
        store_vec(e, local_transform + 0x30, t);
        let motion = e.mem.u32(cd_body.addr() + 8);
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(local_world),
                Ptr::new(motion),
                Ptr::new(local_transform)
            )
        );
        e.mem.set_u32(child_body, child);
        e.mem.set_u32(child_body + 4, 0);
        e.mem.set_u32(child_body + 8, local_world);
        e.mem.set_u32(child_body + 0xc, cd_body.addr());
        e.vcall(
            child,
            SLOT_CAST_RAY_WITH_COLLECTOR,
            &args![local_input, child_body, collector],
        );
    });
}
