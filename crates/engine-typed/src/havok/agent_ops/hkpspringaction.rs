use super::{load_vec, mul, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn length_of(delta: Vec4) -> f32 {
    sum3(mul(delta, delta)).sqrt()
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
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

const ACTION_SIZE: u32 = 0x60;
const MINIMUM_LENGTH: u32 = 0x0101_7d00;
const POINT_VELOCITY: u32 = 0x00ca_0c40;

// Typed from 00d4d410
pub fn hkp_spring_action_set_positions_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: Ptr,
    pivot_b: Ptr,
) {
    let base = this.addr();
    let entity_b = e.mem.u32(base + 0x1c);
    let entity_a = e.mem.u32(base + 0x18);
    copy_vec(e, pivot_a.addr(), base + 0x30);
    copy_vec(e, pivot_b.addr(), base + 0x40);
    let length = e.with_stack(0x20, |e, frame| {
        let frame = frame.addr();
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(frame),
                Ptr::new(entity_a + 0xf0),
                pivot_a
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(frame + 0x10),
                Ptr::new(entity_b + 0xf0),
                pivot_b
            )
        );
        length_of(sub(load_vec(e, frame), load_vec(e, frame + 0x10)))
    });
    e.mem.set_f32(base + 0x50, x87_quiet(length));
}

// Typed from 00d4d4a0
pub fn hkp_spring_action_clone(e: &mut Engine, this: Ptr, entities: u32, phantoms: u32) -> Ptr {
    if e.mem.u32(entities + 4) != 2 || e.mem.u32(phantoms + 4) != 0 {
        return Ptr::new(0);
    }
    let base = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![ACTION_SIZE]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([ACTION_SIZE.to_le_bytes()[0], ACTION_SIZE.to_le_bytes()[1]]),
    );
    let array = e.mem.u32(entities);
    let (entity_a, entity_b) = (e.mem.u32(array), e.mem.u32(array + 4));
    let user_data = e.mem.u32(base + 0x10);
    let copy = typed_call!(
        FAMILY,
        0x00d4_d340,
        crate::havok::scene_ops::hkpspringaction::hkp_spring_action_construct(
            e,
            Ptr::new(block),
            entity_a,
            entity_b,
            user_data
        )
    );
    copy_vec(e, base + 0x30, block + 0x30);
    copy_vec(e, base + 0x40, block + 0x40);
    for offset in [0x50, 0x54, 0x58] {
        let value = x87_quiet_bits(e.mem.u32(base + offset));
        e.mem.set_u32(block + offset, value);
    }
    let on_compression = e.mem.u8(base + 0x5c);
    e.mem.set_u8(block + 0x5c, on_compression);
    let on_extension = e.mem.u8(base + 0x5d);
    e.mem.set_u8(block + 0x5d, on_extension);
    copy
}

// Typed from 00d4d530
pub fn hkp_spring_action_apply_action(e: &mut Engine, this: Ptr, step_info: Ptr) {
    let base = this.addr();
    let entity_b = e.mem.u32(base + 0x1c);
    let entity_a = e.mem.u32(base + 0x18);
    e.with_stack(0x40, |e, frame| {
        let (world_a, world_b) = (frame.addr(), frame.addr() + 0x10);
        let (velocity_a, velocity_b) = (frame.addr() + 0x20, frame.addr() + 0x30);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(world_a),
                Ptr::new(entity_a + 0xf0),
                Ptr::new(base + 0x30)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(world_b),
                Ptr::new(entity_b + 0xf0),
                Ptr::new(base + 0x40)
            )
        );
        let delta = sub(load_vec(e, world_b), load_vec(e, world_a));
        let length = x87_quiet(length_of(delta));
        if length < x87_quiet(e.mem.f32(MINIMUM_LENGTH)) {
            return;
        }
        let rest = x87_quiet(e.mem.f32(base + 0x50));
        let inverse = crate::native::to_float(1.0 / f64::from(length));
        let direction = mul([inverse; 4], delta);
        if e.mem.u8(base + 0x5c) == 0 && rest > length {
            return;
        }
        if e.mem.u8(base + 0x5d) == 0 && rest < length {
            return;
        }
        e.call(POINT_VELOCITY, &args![entity_a, world_a, velocity_a]);
        e.call(POINT_VELOCITY, &args![entity_b, world_b, velocity_b]);
        let relative = sub(load_vec(e, velocity_b), load_vec(e, velocity_a));
        let along = sum3(mul(relative, direction));
        let strength = x87_quiet(e.mem.f32(base + 0x54));
        let damping = x87_quiet(e.mem.f32(base + 0x58));
        let magnitude = crate::native::to_float(
            (f64::from(length) - f64::from(rest)) * f64::from(strength)
                + f64::from(damping) * f64::from(along),
        );
        let force = base + 0x20;
        for (entity, point, scale) in [
            (entity_b, world_b, -magnitude),
            (entity_a, world_a, magnitude),
        ] {
            store_vec(e, force, mul([scale; 4], direction));
            let step = x87_quiet(e.mem.f32(step_info.addr() + 8));
            typed_call!(
                FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, Ptr::new(entity))
            );
            e.vcall(entity + 0xe0, 0x58, &args![step, force, point]);
        }
    });
}
