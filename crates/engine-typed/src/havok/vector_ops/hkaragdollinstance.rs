use super::{load_bits, load_vec, shufps, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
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
fn element(base: u32, index: i32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(0x30))
}
fn parent_of(e: &Engine, this: u32, bone: i32) -> i32 {
    let parents = e.mem.u32(e.mem.u32(this + 0x2c) + 0xc);
    i32::from(
        e.mem
            .u16(parents.wrapping_add((bone as u32).wrapping_mul(2))) as i16,
    )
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
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}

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

const ZERO_VELOCITY: u32 = 0x0126_7e30;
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

fn compose_on_parent(e: &mut Engine, parent: u32, rest: u32, out: u32) {
    let moved = rotate_and_move(
        e,
        load_vec(e, parent + 0x10),
        load_vec(e, rest),
        load_vec(e, parent),
    );
    store_vec(e, out, moved);
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(out + 0x10),
            Ptr::new(parent + 0x10),
            Ptr::new(rest + 0x10)
        )
    );
    let scale = mul4(load_vec(e, rest + 0x20), load_vec(e, parent + 0x20));
    store_vec(e, out + 0x20, scale);
}
fn store_root_frame(e: &mut Engine, frame: u32) {
    let identity = load_vec(e, IDENTITY_QUATERNION);
    store_vec(e, frame, [0.0; 4]);
    let fill = e.mem.f32(SCALE_FILL);
    store_vec(e, frame + 0x10, identity);
    store_vec(e, frame + 0x20, splat(fill));
}
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const SCALE_FILL: u32 = 0x0101_2068;
const MOTION_APPROX_TRANSFORM_AT: u32 = 0x00c8_6490;
const CLONE_CONSTRAINT: u32 = 0x00cf_3fa0;
fn begin_stack_array(e: &mut Engine, array: u32, count: i32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let cursor = e.mem.u32(router);
    let rounded = (count as u32).wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, cursor.wrapping_add(rounded));
    e.mem.set_u32(array, cursor);
    e.mem.set_u32(array + 8, count as u32 | NOT_OWNED);
    e.mem.set_u32(array + 0xc, cursor);
    let allocator = router_allocator(e);
    let held = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if held < count {
        let wanted = held.wrapping_add(held).max(count);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                4u32 as i32
            )
        );
    }
    e.mem.set_u32(array + 4, count as u32);
}
fn end_stack_array(e: &mut Engine, array: u32, forget: bool) {
    let started = e.mem.u32(array + 0xc);
    if started == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, started);
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity as i32 >= 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    if forget {
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
    }
}
fn release_clones(e: &mut Engine, array: u32, count: i32) {
    let mut k = 0i32;
    while k < count {
        let object = e.mem.u32(e.mem.u32(array).wrapping_add(4 * k as u32));
        e.call(REMOVE_REFERENCE, &args![object]);
        k += 1;
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00ce1680
pub fn hka_ragdoll_instance_add_to_world(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    update_filters: u8,
) -> u32 {
    let (this, world) = (this.addr(), world.addr());
    let first = e.mem.u32(e.mem.u32(this + 8));
    if first != 0 && e.mem.u32(first + 8) != 0 {
        return 1;
    }
    let bodies = e.mem.u32(this + 8);
    let count = e.mem.u32(this + 0xc);
    typed_call!(
        FAMILY,
        0x00c9_4bd0,
        crate::havok::hkpworld_l::add_entity_batch(e, Ptr::new(world), bodies, count as i32, 1)
    );
    let mut k = 0u32;
    while (k as i32) < e.mem.i32(this + 0x18) {
        let constraint = e.mem.u32(e.mem.u32(this + 0x14).wrapping_add(4 * k));
        typed_call!(
            FAMILY,
            0x00c9_7d30,
            crate::havok::hkpworld_h::add_constraint(e, Ptr::new(world), constraint)
        );
        k += 1;
    }
    if update_filters != 0 {
        let count = e.mem.i32(this + 0xc);
        let mut k = 0i32;
        while k < count {
            let body = e.mem.u32(e.mem.u32(this + 8).wrapping_add(4 * k as u32));
            typed_call!(
                FAMILY,
                0x00c9_46e0,
                crate::havok::hkpworld_k::update_collision_filter_on_entity(
                    e,
                    Ptr::new(world),
                    body,
                    1u32 as i32,
                    0u32
                )
            );
            k += 1;
        }
    }
    0
}

// Typed from 00ce1760
pub fn the_pose_takes_bodies_where_there_are_and_composes_the_rest_from_the_parent(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    root: Ptr,
    rest: Ptr,
) {
    let (this, out, root) = (this.addr(), out.addr(), root.addr());
    let mut rest = rest.addr();
    if rest == 0 {
        rest = e.mem.u32(e.mem.u32(this + 0x2c) + 0x24);
    }
    let mut bone = 0i32;
    while bone < bone_count(e, this) {
        let target = element(out, bone);
        let entity = bone_entity(e, this, bone);
        if entity != 0 {
            typed_call!(
                FAMILY,
                0x00ce_5070,
                crate::havok::world::qs_from_transform(
                    e,
                    Ptr::new(target),
                    Ptr::new(entity + 0xf0)
                )
            );
            let skeleton = e.mem.u32(this + 0x2c);
            let reference = e.mem.u32(skeleton + 0x24);
            typed_call!(
                FAMILY,
                0x00cd_d600,
                crate::havok::vector_ops::hkaskeletonutils::multiplies_the_scales_up_the_parents(
                    e,
                    Ptr::new(skeleton),
                    reference,
                    bone,
                    target + 0x20
                )
            );
        } else {
            let parent = parent_of(e, this, bone);
            let source = if parent > -1 {
                element(out, parent)
            } else {
                root
            };
            let reference = element(rest, bone);
            let rotation = load_vec(e, source + 0x10);
            let scale = load_vec(e, source + 0x20);
            let moved = rotate_and_move(e, rotation, load_vec(e, reference), load_vec(e, source));
            e.with_stack(0x10, |e, copy| {
                store_vec(e, copy.addr(), rotation);
                store_vec(e, target, moved);
                typed_call!(
                    FAMILY,
                    0x00c6_6320,
                    crate::havok::maths::quaternion_set_mul(
                        e,
                        Ptr::new(target + 0x10),
                        Ptr::new(copy.addr()),
                        Ptr::new(reference + 0x10)
                    )
                );
            });
            let scaled = mul4(load_vec(e, reference + 0x20), scale);
            store_vec(e, target + 0x20, scaled);
        }
        bone += 1;
    }
}

// Typed from 00ce1ad0
pub fn placing_the_bodies_sets_their_transform_and_stops_the_ones_that_move(
    e: &mut Engine,
    this: Ptr,
    pose: Ptr,
    transform: Ptr,
) {
    let (this, pose, transform) = (this.addr(), pose.addr(), transform.addr());
    let count = bone_count(e, this);
    e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        for bone in 0..count.max(0) {
            let entity = bone_entity(e, this, bone);
            if entity == 0 {
                continue;
            }
            place_in_world(e, frame, transform, element(pose, bone));
            typed_call!(
                FAMILY,
                0x00ca_8860,
                crate::havok::world::body_set_position_and_rotation(
                    e,
                    Ptr::new(entity),
                    Ptr::new(frame),
                    Ptr::new(frame + 0x10)
                )
            );
            let linear = load_vec(e, entity + 0x1b0);
            drive_velocity(e, entity, ZERO_VELOCITY, linear, 0x40);
            let angular = load_vec(e, entity + 0x1c0);
            drive_velocity(e, entity, ZERO_VELOCITY, angular, 0x44);
        }
    });
}

// Typed from 00ce2000
pub fn a_bone_pose_comes_from_its_body_or_from_the_parent_by_recursion(
    e: &mut Engine,
    this: Ptr,
    bone: i32,
    out: Ptr,
) {
    let (this, out) = (this.addr(), out.addr());
    let entity = bone_entity(e, this, bone);
    if entity != 0 {
        typed_call!(
            FAMILY,
            0x00ce_5070,
            crate::havok::world::qs_from_transform(e, Ptr::new(out), Ptr::new(entity + 0xf0))
        );
        let skeleton = e.mem.u32(this + 0x2c);
        let reference = e.mem.u32(skeleton + 0x24);
        typed_call!(
            FAMILY,
            0x00cd_d600,
            crate::havok::vector_ops::hkaskeletonutils::multiplies_the_scales_up_the_parents(
                e,
                Ptr::new(skeleton),
                reference,
                bone,
                out + 0x20
            )
        );
        return;
    }
    let parent = parent_of(e, this, bone);
    e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        if parent >= 0 {
            typed_call!(FAMILY,0x00ce_2000, crate::havok::vector_ops::hkaragdollinstance::a_bone_pose_comes_from_its_body_or_from_the_parent_by_recursion(e, Ptr::new(this), parent, Ptr::new(frame)));
        } else {
            store_root_frame(e, frame);
        }
        let reference = element(e.mem.u32(e.mem.u32(this + 0x2c) + 0x24), bone);
        compose_on_parent(e, frame, reference, out);
    });
}

// Typed from 00ce2150
pub fn a_bone_pose_at_a_time_asks_the_motion_for_the_transform_then(
    e: &mut Engine,
    this: Ptr,
    bone: i32,
    time: f32,
    out: Ptr,
) {
    let (this, out) = (this.addr(), out.addr());
    let time = x87_quiet(time);
    let entity = bone_entity(e, this, bone);
    if entity != 0 {
        e.with_stack(0x40, |e, transform| {
            e.call(
                MOTION_APPROX_TRANSFORM_AT,
                &args![entity + 0xe0, time, transform.addr()],
            );
            typed_call!(
                FAMILY,
                0x00ce_5070,
                crate::havok::world::qs_from_transform(
                    e,
                    Ptr::new(out),
                    Ptr::new(transform.addr())
                )
            );
        });
        let skeleton = e.mem.u32(this + 0x2c);
        let reference = e.mem.u32(skeleton + 0x24);
        typed_call!(
            FAMILY,
            0x00cd_d600,
            crate::havok::vector_ops::hkaskeletonutils::multiplies_the_scales_up_the_parents(
                e,
                Ptr::new(skeleton),
                reference,
                bone,
                out + 0x20
            )
        );
        return;
    }
    let parent = parent_of(e, this, bone);
    e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        if parent >= 0 {
            typed_call!(FAMILY,0x00ce_2150, crate::havok::vector_ops::hkaragdollinstance::a_bone_pose_at_a_time_asks_the_motion_for_the_transform_then(e, Ptr::new(this), parent, time, Ptr::new(frame)));
        } else {
            store_root_frame(e, frame);
        }
        let reference = element(e.mem.u32(e.mem.u32(this + 0x2c) + 0x24), bone);
        compose_on_parent(e, frame, reference, out);
    });
}

// Typed from 00ce2430
pub fn the_pose_at_a_time_asks_for_every_bone(e: &mut Engine, this: Ptr, time: f32, out: Ptr) {
    let count = bone_count(e, this.addr());
    for bone in 0..count.max(0) {
        typed_call!(FAMILY,0x00ce_2150, crate::havok::vector_ops::hkaragdollinstance::a_bone_pose_at_a_time_asks_the_motion_for_the_transform_then(e, this, bone, x87_quiet(time), Ptr::new(element(out.addr(), bone))));
    }
}

// Typed from 00ce26f0
pub fn the_pose_takes_the_current_time_of_the_world_the_first_body_is_in(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    let first = e.mem.u32(e.mem.u32(this.addr() + 8));
    let world = if first != 0 { e.mem.u32(first + 8) } else { 0 };
    if world == 0 {
        typed_call!(FAMILY,0x00ce_18d0, crate::havok::sdk::hkaragdollinstance::the_current_pose_is_the_pose_over_the_root_transform(e, this, out));
        return;
    }
    let time = typed_call!(
        FAMILY,
        0x00c9_1020,
        crate::havok::hkpworld_a::current_time(e, Ptr::new(world))
    );
    typed_call!(
        FAMILY,
        0x00ce_2430,
        crate::havok::vector_ops::hkaragdollinstance::the_pose_at_a_time_asks_for_every_bone(
            e, this, time, out
        )
    );
}

// Typed from 00ce2730
pub fn hka_ragdoll_instance_clone(e: &mut Engine, this: Ptr, world: Ptr) -> Ptr {
    let (this, world) = (this.addr(), world.addr());
    let bodies = e.mem.u32(this + 0xc) as i32;
    let constraints = e.mem.u32(this + 0x18) as i32;
    e.with_stack(0x20, |e, frame| {
        let (first, second) = (frame.addr(), frame.addr() + 0x10);
        begin_stack_array(e, first, bodies);
        begin_stack_array(e, second, constraints);
        let mut k = 0i32;
        while k < bodies {
            let body = e.mem.u32(e.mem.u32(this + 8).wrapping_add(4 * k as u32));
            let slot = e.mem.u32(first).wrapping_add(4 * k as u32);
            let clone = e.vcall(body, 0x18, &args![]).u32();
            e.mem.set_u32(slot, clone);
            k += 1;
        }
        let mut k = 0i32;
        while k < constraints {
            let clones = e.mem.u32(first);
            let next = e.mem.u32(clones.wrapping_add(4 * k as u32 + 4));
            let parent = parent_of(e, this, k + 1);
            let parent_clone = e
                .mem
                .u32(clones.wrapping_add((parent as u32).wrapping_mul(4)));
            let original = e.mem.u32(e.mem.u32(this + 0x14).wrapping_add(4 * k as u32));
            let slot = e.mem.u32(second).wrapping_add(4 * k as u32);
            let clone = e
                .call(
                    CLONE_CONSTRAINT,
                    &args![original, next, parent_clone, world],
                )
                .u32();
            e.mem.set_u32(slot, clone);
            k += 1;
        }
        let allocator = router_allocator(e);
        let block = e.vcall(allocator, 4, &args![0x30u32]).u32();
        e.mem.set_u16(block + 4, 0x30);
        let skeleton = e.mem.u32(this + 0x2c);
        let instance = typed_call!(
            FAMILY,
            0x00ce_2510,
            crate::havok::sdk::hkaragdollinstance::hka_ragdoll_instance_constructor(
                e,
                Ptr::new(block),
                Ptr::new(first),
                Ptr::new(second),
                Ptr::new(skeleton),
                Ptr::new(this + 0x20)
            )
        )
        .addr();
        release_clones(e, first, bodies);
        release_clones(e, second, constraints);
        end_stack_array(e, second, true);
        end_stack_array(e, first, false);
        Ptr::new(instance)
    })
}
