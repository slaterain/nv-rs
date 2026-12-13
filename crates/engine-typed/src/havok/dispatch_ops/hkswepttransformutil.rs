use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn load_lanes(e: &Engine, address: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn set_centres_of_mass(e: &mut Engine, state: u32, transform: u32, translation: Lanes) {
    let time = x87_quiet_bits(e.mem.u32(state + 0x4c));
    let local = load_lanes(e, state + 0x80);
    let rotated = rotated_by_columns(e, transform, local);
    let centre = lanes_add(rotated, translation);
    store_lanes(e, state + 0x40, centre);
    store_lanes(e, state + 0x50, centre);
    e.mem.set_u32(state + 0x4c, time);
    e.mem.set_f32(state + 0x5c, 0.0);
}
fn splat(value: f32) -> Lanes {
    [value; 4]
}
fn store_lanes(e: &mut Engine, address: u32, value: Lanes) {
    for (lane, word) in value.iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *word,
        );
    }
}
type Lanes = [f32; 4];
fn lanes_add(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn rotated_by_columns(e: &Engine, transform: u32, v: Lanes) -> Lanes {
    rotate(
        v,
        load_lanes(e, transform),
        load_lanes(e, transform + 0x10),
        load_lanes(e, transform + 0x20),
    )
}
fn rotate(v: Lanes, c0: Lanes, c1: Lanes, c2: Lanes) -> Lanes {
    let mixed = lanes_add(lanes_mul(splat(v[1]), c1), lanes_mul(splat(v[0]), c0));
    lanes_add(mixed, lanes_mul(splat(v[2]), c2))
}
fn lanes_mul(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
// Typed from 00cf1480
pub fn hk_swept_transform_util_set_time_information(
    e: &mut Engine,
    first: f32,
    second: f32,
    target: Ptr,
) {
    e.mem.set_f32(target.addr() + 0x4c, x87_quiet(first));
    e.mem.set_f32(target.addr() + 0x5c, x87_quiet(second));
}

// Typed from 00cf1f80
pub fn hk_swept_transform_util_warp_to(
    e: &mut Engine,
    position: Ptr,
    rotation: Ptr,
    motion_state: Ptr,
) {
    let state = motion_state.addr();
    store_lanes(e, state + 0x90, splat(0.0));
    let quaternion = load_lanes(e, rotation.addr());
    store_lanes(e, state + 0x60, quaternion);
    let quaternion = load_lanes(e, rotation.addr());
    store_lanes(e, state + 0x70, quaternion);
    typed_call!(
        FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(e, motion_state, rotation)
    );
    let position_lanes = load_lanes(e, position.addr());
    store_lanes(e, state + 0x30, position_lanes);
    let position_lanes = load_lanes(e, position.addr());
    set_centres_of_mass(e, state, state, position_lanes);
}
