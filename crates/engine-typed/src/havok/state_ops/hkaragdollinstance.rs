use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
fn bone_count(e: &Engine, this: u32) -> i32 {
    e.mem.u32(e.mem.u32(this + 0x2c) + 0x1c) as i32
}
fn element(base: u32, index: i32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(0x30))
}
fn inverse_transform(e: &Engine, transform: u32) -> [Vec4; 3] {
    let rotation = load_vec(e, transform + 0x10);
    let translation = load_vec(e, transform);
    let half = rotate_half(e, rotation, translation);
    let negated = xor_bits(add4(half, half), load_bits(e, SIGN_BITS));
    let inverse_rotation = xor_bits(rotation, load_bits(e, SIGN_BITS_XYZ));
    let scale = load_vec(e, transform + 0x20);
    let ones = load_vec(e, ONE_LANES);
    let lanes = shufps(scale, unpckhps(scale, ones), 0xc4);
    let mask = load_bits(e, MASK_XYZ);
    let inverse_scale: Vec4 = std::array::from_fn(|lane| {
        f32::from_bits(refined_reciprocal(lanes[lane]).to_bits() & mask[lane])
    });
    [negated, inverse_rotation, inverse_scale]
}
const MASK_XYZ: u32 = 0x010c_4c10;
const ONE_LANES: u32 = 0x010c_7170;
const SIGN_BITS: u32 = 0x010c_44d0;
const SIGN_BITS_XYZ: u32 = 0x010c_4c00;
fn xor_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
}
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}

fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn refined_reciprocal(x: f32) -> f32 {
    let r = rcp_estimate(x);
    (r + r) - (r * x) * r
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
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
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn rotate_lanes_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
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

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
// Typed from 00ce18f0
pub fn hka_ragdoll_instance_get_pose_model_space(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    transform: Ptr,
) {
    let (out, transform) = (out.addr(), transform.addr());
    typed_call!(
        FAMILY,
        0x00ce_18d0,
        crate::havok::sdk::hkaragdollinstance::the_current_pose_is_the_pose_over_the_root_transform(
            e,
            this,
            Ptr::new(out)
        )
    );
    let count = bone_count(e, this.addr());
    let [negated, inverse_rotation, inverse_scale] = inverse_transform(e, transform);
    e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        store_vec(e, frame, negated);
        store_vec(e, frame + 0x10, inverse_rotation);
        store_vec(e, frame + 0x20, inverse_scale);
        for bone in 0..count.max(0) {
            let target = element(out, bone);
            let half = rotate_half(e, inverse_rotation, load_vec(e, target));
            store_vec(e, target, add4(add4(half, half), negated));
            typed_call!(
                FAMILY,
                0x00c6_6320,
                crate::havok::maths::quaternion_set_mul(
                    e,
                    Ptr::new(target + 0x10),
                    Ptr::new(frame + 0x10),
                    Ptr::new(target + 0x10)
                )
            );
            let scaled = mul4(load_vec(e, frame + 0x20), load_vec(e, target + 0x20));
            store_vec(e, target + 0x20, scaled);
        }
    });
}
