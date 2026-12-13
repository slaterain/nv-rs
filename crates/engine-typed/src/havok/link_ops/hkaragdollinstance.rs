use super::{load_bits, load_vec, shufps, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const QUATERNION_PRODUCT: u32 = 0x00c7_4ac0;
const SMALLEST_ROTATION: u32 = 0x0104_da4c;
fn bone_count(e: &Engine, this: u32) -> i32 {
    e.mem.u32(e.mem.u32(this + 0x2c) + 0x1c) as i32
}
fn bone_entity(e: &Engine, this: u32, bone: i32) -> u32 {
    let index = e.mem.i32(
        e.mem
            .u32(this + 0x20)
            .wrapping_add((bone as u32).wrapping_mul(4)),
    );
    if index < 0 {
        0
    } else {
        e.mem.u32(
            e.mem
                .u32(this + 8)
                .wrapping_add((index as u32).wrapping_mul(4)),
        )
    }
}
fn drive_velocity(e: &mut Engine, entity: u32, velocity: u32, current: Vec4, offset: u32) {
    if !within_tolerance(e, load_vec(e, velocity), current) {
        typed_call!(
            FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, Ptr::new(entity))
        );
        e.vcall(entity + 0xe0, offset, &args![velocity]);
    }
}
fn element(base: u32, index: i32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(0x30))
}
fn place_in_world(e: &mut Engine, frame: u32, transform: u32, pose: u32) {
    let moved = rotate_and_move(
        e,
        load_vec(e, transform + 0x10),
        load_vec(e, pose),
        load_vec(e, transform),
    );
    store_vec(e, frame, moved);
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(frame + 0x10),
            Ptr::new(transform + 0x10),
            Ptr::new(pose + 0x10)
        )
    );
    let scale = mul4(load_vec(e, transform + 0x20), load_vec(e, pose + 0x20));
    store_vec(e, frame + 0x20, scale);
    typed_call!(
        FAMILY,
        0x0056_11c0,
        crate::havok::maths::normalize(e, Ptr::new(frame + 0x10))
    );
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}

fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn rotate_and_move(e: &Engine, q: Vec4, v: Vec4, t: Vec4) -> Vec4 {
    let half = rotate_half(e, q, v);
    add4(add4(half, half), t)
}
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn rotate_half(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let dot = dot3(q, v);
    let cross = sub4(
        mul4(rotate_lanes_c9(q), rotate_lanes_d2(v)),
        mul4(rotate_lanes_d2(q), rotate_lanes_c9(v)),
    );
    let w = splat(q[3]);
    let scaled = mul4(cross, w);
    let half = mul4(add4(mul4(w, w), load_vec(e, NEG_HALF_LANES)), v);
    let along = mul4(splat(dot), q);
    add4(scaled, add4(half, along))
}
const NEG_HALF_LANES: u32 = 0x010c_71e0;
fn rotate_lanes_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}

fn rotate_lanes_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn splat(x: f32) -> Vec4 {
    [x; 4]
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

fn within_tolerance(e: &Engine, target: Vec4, value: Vec4) -> bool {
    let tolerance = e.mem.f32(TOLERANCE);
    let mask = load_bits(e, ABS_MASK);
    sub4(target, value)
        .iter()
        .zip(mask)
        .all(|(lane, mask)| f32::from_bits(lane.to_bits() & mask) <= tolerance)
}
const ABS_MASK: u32 = 0x0101_7d10;

const TOLERANCE: u32 = 0x0101_7d00;

const BASE_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const VTABLE: u32 = 0x010c_b830;
fn release_array(e: &mut Engine, this: u32, field: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(this + field + 8);
    e.mem.set_u32(this + field + 4, 0);
    if capacity & NOT_OWNED == 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
        let data = e.mem.u32(this + field);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(this + field, 0);
    e.mem.set_u32(this + field + 8, NOT_OWNED);
}
fn remove_references(e: &mut Engine, this: u32, field: u32) {
    let mut k = 0u32;
    while (k as i32) < e.mem.i32(this + field + 4) {
        let object = e.mem.u32(e.mem.u32(this + field).wrapping_add(4 * k));
        e.call(REMOVE_REFERENCE, &args![object]);
        k += 1;
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00ce1ca0
pub fn placing_the_bodies_between_two_poses_gives_them_the_velocities_that_lead_there(
    e: &mut Engine,
    this: Ptr,
    pose_a: Ptr,
    transform_a: Ptr,
    pose_b: Ptr,
    transform_b: Ptr,
    time_step: f32,
) {
    let (this, pose_a, transform_a) = (this.addr(), pose_a.addr(), transform_a.addr());
    let (pose_b, transform_b) = (pose_b.addr(), transform_b.addr());
    let count = bone_count(e, this);
    let inverse = crate::native::to_float(1.0f64 / f64::from(x87_quiet(time_step)));
    e.with_stack(0xa0, |e, frame| {
        let frame = frame.addr();
        let (angular_velocity, rotation_between) = (frame, frame + 0x10);
        let (world_b, linear_velocity, world_a) = (frame + 0x20, frame + 0x60, frame + 0x70);
        for bone in 0..count.max(0) {
            let entity = bone_entity(e, this, bone);
            if entity == 0 {
                continue;
            }
            place_in_world(e, world_a, transform_a, element(pose_a, bone));
            place_in_world(e, world_b, transform_b, element(pose_b, bone));
            typed_call!(
                FAMILY,
                0x00ca_8860,
                crate::havok::world::body_set_position_and_rotation(
                    e,
                    Ptr::new(entity),
                    Ptr::new(world_b),
                    Ptr::new(world_b + 0x10)
                )
            );
            let change = sub4(load_vec(e, world_b), load_vec(e, world_a));
            store_vec(e, linear_velocity, mul4(splat(inverse), change));
            let linear = load_vec(e, entity + 0x1b0);
            drive_velocity(e, entity, linear_velocity, linear, 0x40);
            e.call(
                QUATERNION_PRODUCT,
                &args![rotation_between, world_b + 0x10, world_a + 0x10],
            );
            typed_call!(
                FAMILY,
                0x0056_11c0,
                crate::havok::maths::normalize(e, Ptr::new(rotation_between))
            );
            let length = dot3(load_vec(e, rotation_between), load_vec(e, rotation_between)).sqrt();
            let velocity = if x87_quiet(e.mem.f32(SMALLEST_ROTATION)) < length {
                typed_call!(
                    FAMILY,
                    0x00c7_4c90,
                    crate::havok::keyframe::quaternion_axis(
                        e,
                        Ptr::new(rotation_between),
                        Ptr::new(angular_velocity)
                    )
                );
                let angle = f64::from(typed_call!(
                    FAMILY,
                    0x00c7_4c20,
                    crate::havok::maths::quaternion_angle(e, Ptr::new(rotation_between))
                ));
                let rate = crate::native::to_float(angle * f64::from(inverse));
                mul4(splat(rate), load_vec(e, angular_velocity))
            } else {
                [0.0; 4]
            };
            store_vec(e, angular_velocity, velocity);
            let angular = load_vec(e, entity + 0x1c0);
            drive_velocity(e, entity, angular_velocity, angular, 0x44);
        }
    });
}

// Typed from 00ce2600
pub fn the_destructor_gives_up_references_and_frees_what_it_owns(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.mem.set_u32(this, VTABLE);
    remove_references(e, this, 8);
    remove_references(e, this, 0x14);
    let skeleton = e.mem.u32(this + 0x2c);
    if skeleton != 0 {
        e.call(REMOVE_REFERENCE, &args![skeleton]);
    }
    e.mem.set_u32(this + 0x2c, 0);
    release_array(e, this, 0x20);
    release_array(e, this, 0x14);
    release_array(e, this, 8);
    e.mem.set_u32(this, BASE_VTABLE);
}
