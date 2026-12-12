use super::layouts::HkpConvexTransformShape;
use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const SLOT_NUM_COLLISION_SPHERES: u32 = 0x2c;
const CHILD_LABEL: u32 = 0x010c_6fec;
const TRANSFORM_SHAPE_CLASS: u32 = 0x0126_8940;
const CONTAINER: u32 = 0x14;
const TRANSFORM: u32 = 0x20;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const SLOT_AABB: u32 = 0x1c;
struct Placement {
    columns: [Vec4; 3],
    translation: Vec4,
}
const SLOT_MAXIMUM_PROJECTION: u32 = 0x0c;

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

const PROFILE_BEGIN_CAST_RAY: u32 = 0x010d_1074;
const SLOT_CAST_RAY: u32 = 0x20;
fn local_ray(e: &mut Engine, placement: &Placement, input: u32, local: u32) {
    for word in 0..12 {
        let value = e.mem.u32(input + 4 * word);
        e.mem.set_u32(local + 4 * word, value);
    }
    for point in [0, 0x10] {
        let moved = placement.point_in(load_vec(e, input + point));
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
const PROFILE_BEGIN_CAST_RAY_WITH_COLLECTOR: u32 = 0x010d_1084;
const SLOT_CAST_RAY_WITH_COLLECTOR: u32 = 0x24;
const SLOT_SUPPORTING_VERTEX: u32 = 0x38;
fn keep_w(moved: Vec4, original: Vec4) -> Vec4 {
    [moved[0], moved[1], moved[2], original[3]]
}
const SLOT_CONVERT_VERTEX_IDS: u32 = 0x3c;
const SLOT_CENTRE: u32 = 0x44;
const SLOT_FIRST_VERTEX: u32 = 0x34;
const SLOT_COLLISION_SPHERES: u32 = 0x30;
const SLOT_CALC_SIZE_FOR_SPU: u32 = 0x18;
// Typed from 00d5d720
pub fn hkp_convex_transform_shape_get_num_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
) -> u32 {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    e.vcall(child, SLOT_NUM_COLLISION_SPHERES, &args![]).u32()
}

// Typed from 00d5d730
pub fn hkp_convex_transform_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    collector: u32,
    _unused_1: u32,
) {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    e.vcall(collector, 0xc, &args![CHILD_LABEL, child, 0u32]);
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            this.cast(),
            Ptr::new(collector),
            Ptr::new(TRANSFORM_SHAPE_CLASS)
        )
    );
}

// Typed from 00d5d760
pub fn hkp_convex_transform_shape_get_container(
    _e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
) -> u32 {
    this.addr() + CONTAINER
}

// Typed from 00d5d770
pub fn transform_setter_copies_four_vectors_bit_for_bit(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    transform: u32,
) {
    for index in 0..4 {
        copy_vec(
            e,
            transform + 0x10 * index,
            this.addr() + TRANSFORM + 0x10 * index,
        );
    }
}

// Typed from 00d5d800
pub fn hkp_convex_transform_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    e.with_stack(0x40, |e, combined| {
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(e, combined, transform, Ptr::new(this.addr() + TRANSFORM))
        );
        e.vcall(
            child,
            SLOT_AABB,
            &args![combined, x87_quiet(tolerance), out],
        );
    });
}

// Typed from 00d5d840
pub fn hkp_convex_transform_shape_get_maximum_projection(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    direction: Ptr,
) -> f32 {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let placement = Placement::load(e, this);
    let direction_value = load_vec(e, direction.addr());
    let local = placement.rotate_in(direction_value);
    let projection = e.with_stack(0x10, |e, scratch| {
        store_vec(e, scratch.addr(), local);
        e.vcall(child, SLOT_MAXIMUM_PROJECTION, &args![scratch])
            .f32()
    });
    let scaled = local.map(|lane| projection * lane);
    let placed = placement.to_world(scaled);
    x87_quiet(sum3(zip_with(placed, direction_value, |p, q| p * q)))
}

// Typed from 00d5d940
pub fn hkp_convex_transform_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, PROFILE_BEGIN_CAST_RAY);
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let placement = Placement::load(e, this);
    let out = output.addr();
    e.with_stack(0x40, |e, block| {
        let (local, temporary) = (block.addr(), block.addr() + 0x30);
        local_ray(e, &placement, input.addr(), local);
        let depth = e.mem.u32(out + OUT_SHAPE_KEY_INDEX);
        e.mem
            .set_u32(out + OUT_SHAPE_KEY_INDEX, depth.wrapping_add(1));
        e.vcall(child, SLOT_CAST_RAY, &args![result, local, output]);
        let depth = e.mem.u32(out + OUT_SHAPE_KEY_INDEX).wrapping_sub(1);
        e.mem.set_u32(out + OUT_SHAPE_KEY_INDEX, depth);
        if e.mem.u8(result.addr()) != 0 {
            copy_vec(e, out, temporary);
            typed_call!(
                FAMILY,
                0x00c7_f700,
                crate::havok::maths::set_rotated_dir(
                    e,
                    output,
                    Ptr::new(this.addr() + TRANSFORM),
                    Ptr::new(temporary)
                )
            );
            let depth = e.mem.u32(out + OUT_SHAPE_KEY_INDEX);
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

// Typed from 00d5dae0
pub fn hkp_convex_transform_shape_cast_ray_with_collector_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    input: Ptr,
    cd_body: Ptr,
    collector: Ptr,
) {
    profile_record(e, PROFILE_BEGIN_CAST_RAY_WITH_COLLECTOR);
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let placement = Placement::load(e, this);
    // The ray copy (0x30), the product transform (0x40) and the child's
    // body (0x10).
    e.with_stack(0x80, |e, block| {
        let base = block.addr();
        let (local_input, local_world, child_body) = (base, base + 0x30, base + 0x70);
        local_ray(e, &placement, input.addr(), local_input);
        let motion = e.mem.u32(cd_body.addr() + 8);
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(local_world),
                Ptr::new(motion),
                Ptr::new(this.addr() + TRANSFORM)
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
    profile_record(e, PROFILE_END);
}

// Typed from 00d5dc70
pub fn hkp_convex_transform_shape_get_supporting_vertex_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    direction: Ptr,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let placement = Placement::load(e, this);
    let local = placement.rotate_in(load_vec(e, direction.addr()));
    let vertex = e.with_stack(0x20, |e, scratch| {
        store_vec(e, scratch.addr(), local);
        e.vcall(
            child,
            SLOT_SUPPORTING_VERTEX,
            &args![scratch, scratch.addr() + 0x10],
        );
        load_vec(e, scratch.addr() + 0x10)
    });
    store_vec(e, out.addr(), keep_w(placement.to_world(vertex), vertex));
}

// Typed from 00d5dd40
pub fn hkp_convex_transform_shape_convert_vertex_ids_to_vertices_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    ids: Ptr,
    count: i32,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    e.vcall(child, SLOT_CONVERT_VERTEX_IDS, &args![ids, count, out]);
    let placement = Placement::load(e, this);
    let mut index = count.wrapping_sub(1);
    loop {
        let address = out.addr().wrapping_add((index as u32) << 4);
        let vertex = load_vec(e, address);
        store_vec(e, address, keep_w(placement.to_world(vertex), vertex));
        index = index.wrapping_sub(1);
        if index < 0 {
            break;
        }
    }
}

// Typed from 00d5de40
pub fn hkp_convex_transform_shape_get_centre_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    e.vcall(child, SLOT_CENTRE, &args![out]);
    let placement = Placement::load(e, this);
    let centre = load_vec(e, out.addr());
    store_vec(e, out.addr(), placement.to_world(centre));
}

// Typed from 00d5dea0
pub fn hkp_convex_transform_shape_get_first_vertex(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let vertex = e.with_stack(0x10, |e, scratch| {
        e.vcall(child, SLOT_FIRST_VERTEX, &args![scratch]);
        load_vec(e, scratch.addr())
    });
    let placement = Placement::load(e, this);
    store_vec(e, out.addr(), placement.to_world(vertex));
}

// Typed from 00d5df10
pub fn hkp_convex_transform_shape_get_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    out: Ptr,
) -> Ptr {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let spheres = e.vcall(child, SLOT_COLLISION_SPHERES, &args![out]).u32();
    let count = e.vcall(child, SLOT_NUM_COLLISION_SPHERES, &args![]).i32();
    let placement = Placement::load(e, this);
    let mut index = count.wrapping_sub(1);
    loop {
        let offset = (index as u32) << 4;
        let sphere = load_vec(e, spheres.wrapping_add(offset));
        store_vec(
            e,
            out.addr().wrapping_add(offset),
            keep_w(placement.to_world(sphere), sphere),
        );
        index = index.wrapping_sub(1);
        if index < 0 {
            break;
        }
    }
    out
}

// Typed from 00d5e020
pub fn hkp_convex_transform_shape_calc_size_for_spu(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    first: u32,
    limit: i32,
) -> i32 {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let room = limit.wrapping_sub(0x60);
    let size = e
        .vcall(child, SLOT_CALC_SIZE_FOR_SPU, &args![first, room])
        .i32();
    if !(0..=room).contains(&size) {
        return -1;
    }
    if child == this.addr() + 0x60 {
        e.mem.set_u32(this.addr() + 0x1c, 0);
        size.wrapping_add(0x60)
    } else {
        e.mem.set_u32(this.addr() + 0x1c, size as u32);
        0x60
    }
}

impl Placement {
    fn load(e: &Engine, this: Ptr<HkpConvexTransformShape>) -> Self {
        let base = this.addr() + TRANSFORM;
        Placement {
            columns: std::array::from_fn(|index| {
                load_vec(
                    e,
                    base + 0x10 * u32::try_from(index).expect("index fits in a game word"),
                )
            }),
            translation: load_vec(e, base + 0x30),
        }
    }

    /// `(v.y * c1 + v.x * c0) + (v.z * c2 + t)`, all four lanes.
    fn to_world(&self, v: Vec4) -> Vec4 {
        std::array::from_fn(|lane| {
            (v[1] * self.columns[1][lane] + v[0] * self.columns[0][lane])
                + (v[2] * self.columns[2][lane] + self.translation[lane])
        })
    }

    /// The inverse rotation of `v` (including the padding lane).
    fn rotate_in(&self, v: Vec4) -> Vec4 {
        {
            // The transpose shuffles leave the final two lanes of column 2 in the padding lane.
            let [a, b, c] = self.columns;
            let x = [a[0], b[0], c[0], c[1]];
            let y = [a[1], b[1], c[1], c[3]];
            let z = [a[2], b[2], c[2], c[3]];
            std::array::from_fn(|i| (v[1] * y[i] + v[0] * x[i]) + v[2] * z[i])
        }
    }

    /// A point in the child's space: the inverse rotation of `p - t`.
    fn point_in(&self, p: Vec4) -> Vec4 {
        self.rotate_in(zip_with(p, self.translation, |a, b| a - b))
    }
}
