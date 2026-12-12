use super::{splat, zip_with};
use engine_core::prelude::*;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.iter().enumerate() {
        e.mem.set_f32(
            address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *part,
        );
    }
}

// Typed from 00d892f0
pub fn body_integration_follows_the_damping_byte(
    e: &mut Engine,
    body: Ptr,
    damping: Ptr,
    gravity: Ptr,
    input: Ptr,
    damp: u8,
) {
    let body = body.addr();
    let step = splat(e.mem.f32(body + 8));
    let scaled_gravity = mul(step, load_vec(e, gravity.addr()));
    let a = sub(load_vec(e, body + 0x10), load_vec(e, body + 0x40));
    let b = sub(load_vec(e, body + 0x20), load_vec(e, body + 0x50));
    let factor = splat(e.mem.f32(input.addr() + 0x30));
    let position = add_lanes(mul(factor, a), load_vec(e, body + 0x40));
    store_vec(e, body + 0x40, position);
    let factor = splat(e.mem.f32(input.addr() + 0x30));
    let rotation = add_lanes(mul(factor, b), load_vec(e, body + 0x50));
    store_vec(e, body + 0x50, rotation);
    if damp == 0 {
        let angular = add_lanes(load_vec(e, body + 0x50), b);
        let linear = add_lanes(add_lanes(a, load_vec(e, body + 0x40)), scaled_gravity);
        store_vec(e, body + 0x20, angular);
        store_vec(e, body + 0x10, linear);
    } else {
        let damping = damping.addr();
        let scaled = mul(load_vec(e, body + 0x40), load_vec(e, damping));
        store_vec(e, body + 0x40, scaled);
        let scaled = mul(load_vec(e, damping), load_vec(e, body + 0x50));
        store_vec(e, body + 0x50, scaled);
        store_vec(e, body + 0x20, b);
        store_vec(e, body + 0x10, a);
    }
}
