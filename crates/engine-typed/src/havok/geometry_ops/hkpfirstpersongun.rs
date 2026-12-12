use super::{load_vec, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EPSILON: u32 = 0x0104_da4c;
const TIME_FACTOR: u32 = 0x0101_1598;

type Vec4 = [f32; 4];

const COLLECTOR_VTABLE: u32 = 0x010c_476c;
const FRAME: u32 = 0x138;
const FRAME_COLLECTOR: u32 = 0x68;
const FRAME_COLLIDABLE: u32 = 0xe8;
const FRAME_HIT_COUNT: u32 = 0x98;
const FRAME_INPUT: u32 = 0x48;
const FRAME_TRANSFORM: u32 = 0x08;
const LARGE_DISTANCE: u32 = 0x0104_da48;
const NO_HIT_NORMAL: u32 = 0x0126_7e30;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SPHERE_CONSTRUCTOR: u32 = 0x00cd_8160;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
// Typed from 00e463d0
pub fn hkp_first_person_gun_calc_velocity_to_target(
    e: &mut Engine,
    start: Ptr,
    target: Ptr,
    gravity: Ptr,
    speed: f32,
    out: Ptr,
) {
    let epsilon: f32 = e.global(EPSILON);
    let delta = zip_with(
        load_vec(e, target.addr()),
        load_vec(e, start.addr()),
        |p, q| p - q,
    );
    let length = sum3(zip_with(delta, delta, |p, q| p * q)).sqrt();
    if length.partial_cmp(&epsilon) != Some(std::cmp::Ordering::Greater) {
        store_vec(e, out.addr(), delta);
        return;
    }
    let time = crate::native::to_float(f64::from(length) / f64::from(speed));
    let factor: f64 = e.global(TIME_FACTOR);
    let scale = crate::native::to_float(f64::from(time) * factor);
    let gravity = load_vec(e, gravity.addr());
    let mut correction = gravity.map(|lane| scale * lane);
    let correction_length = sum3(zip_with(correction, correction, |p, q| p * q)).sqrt();
    if correction_length.partial_cmp(&speed) == Some(std::cmp::Ordering::Greater) {
        let shrink = crate::native::to_float(f64::from(speed) / f64::from(correction_length));
        correction = correction.map(|lane| shrink * lane);
    }
    let direction_scale = crate::native::to_float(f64::from(speed) / f64::from(length));
    let velocity = zip_with(
        delta.map(|lane| direction_scale * lane),
        correction,
        |p, q| p + q,
    );
    store_vec(e, out.addr(), velocity);
}

// Typed from 00e464e0
pub fn hkp_first_person_gun_sweep_sphere(
    e: &mut Engine,
    world: Ptr,
    from: Ptr,
    radius: f32,
    to: Ptr,
    hit: Ptr,
) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let sphere = e.vcall(allocator, 4, &args![0x20u32]).u32();
    e.mem.set_u16(sphere + 4, 0x20);
    e.call(SPHERE_CONSTRUCTOR, &args![sphere, x87_quiet(radius)]);
    e.with_stack(FRAME, |e, frame| {
        let frame = frame.addr();
        let transform = frame + FRAME_TRANSFORM;
        for (column, value) in [(0, 0), (1, 1), (2, 2)] {
            store_vec(e, transform + 0x10 * column, [0.0; 4]);
            e.mem.set_f32(transform + 0x10 * column + 4 * value, 1.0);
        }
        copy_vec(e, from.addr(), transform + 0x30);
        let collidable = frame + FRAME_COLLIDABLE;
        typed_call!(
            FAMILY,
            0x00cd_2d80,
            crate::havok::group_ops::hkpmousespringaction::hkp_collidable_hkp_collidable(
                e,
                Ptr::new(collidable),
                sphere,
                transform,
                0u32
            )
        );
        let large = x87_quiet_bits(e.mem.u32(LARGE_DISTANCE));
        e.mem.set_u32(frame + 0x94, large);
        let epsilon = x87_quiet_bits(e.mem.u32(EPSILON));
        e.mem.set_u32(frame + FRAME_INPUT + 0x10, epsilon);
        e.mem.set_u32(frame + FRAME_INPUT + 0x14, epsilon);
        e.mem.set_u32(frame + FRAME_COLLECTOR + 4, large);
        let input = frame + FRAME_INPUT;
        copy_vec(e, to.addr(), input);
        let collector = frame + FRAME_COLLECTOR;
        e.mem.set_u32(collector, COLLECTOR_VTABLE);
        e.mem.set_u32(frame + FRAME_HIT_COUNT, 0);
        typed_call!(
            FAMILY,
            0x00c9_2430,
            crate::havok::hkpworld_g::linear_cast(e, world, collidable, input, collector, 0u32)
        );
        e.call(REMOVE_REFERENCE, &args![sphere]);
        if e.mem.u32(frame + FRAME_HIT_COUNT) != 0 {
            let out = hit.addr();
            copy_vec(e, frame + 0x78, out);
            copy_vec(e, frame + 0x88, out + 0x10);
            let body = e.mem.u32(frame + 0xc0);
            let key = e.mem.u32(frame + 0xc4);
            let owner = if e.mem.u8(body + 0x18) == 1 {
                let offset = i32::from(e.mem.u8(body + 0x10) as i8);
                body.wrapping_add(offset as u32)
            } else {
                0
            };
            e.mem.set_u32(out + 0x24, owner);
            e.mem.set_u32(out + 0x20, key);
            return 0;
        }
        let out = hit.addr();
        e.mem.set_u32(out + 0x24, 0);
        copy_vec(e, to.addr(), out);
        let constant = load_vec(e, NO_HIT_NORMAL);
        let previous = load_vec(e, out + 0x10);
        let normal = shufps(constant, unpckhps(constant, previous), 0xc4);
        store_vec(e, out + 0x10, normal);
        e.mem.set_u32(out + 0x20, 0xffff_ffff);
        1
    })
}
