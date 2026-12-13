use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Lanes = [f32; 4];
const XYZ_MASK: u32 = 0x010c_bfc0;
fn lanes_add(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn lanes_sub(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn load_lanes(e: &Engine, address: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_lanes(e: &mut Engine, address: u32, value: Lanes) {
    for (lane, word) in value.iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *word,
        );
    }
}
const QUATERNION_SET: u32 = 0x00cb_26e0;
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
// Typed from 00cf14a0
pub fn hk_swept_transform_util_set_centre_of_rotation_local(
    e: &mut Engine,
    centre: Ptr,
    motion_state: Ptr,
) {
    let state = motion_state.addr();
    let new_centre = load_lanes(e, centre.addr());
    let old_centre = load_lanes(e, state + 0x80);
    let delta = lanes_sub(new_centre, old_centre);
    e.with_stack(0x20, |e, vectors| {
        let delta_address = vectors.addr();
        let rotated_address = vectors.addr() + 0x10;
        store_lanes(e, delta_address, delta);
        store_lanes(e, state + 0x80, new_centre);
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(rotated_address),
                motion_state,
                Ptr::new(delta_address)
            )
        );
        let rotated = load_lanes(e, rotated_address);
        let masked: Lanes = std::array::from_fn(|lane| {
            f32::from_bits(
                e.mem
                    .u32(XYZ_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"))
                    & rotated[lane].to_bits(),
            )
        });
        let first = lanes_add(load_lanes(e, state + 0x40), masked);
        store_lanes(e, state + 0x40, first);
        let second = lanes_add(load_lanes(e, state + 0x50), masked);
        store_lanes(e, state + 0x50, second);
    });
}

// Typed from 00cf2020
pub fn hk_swept_transform_util_warp_to_ov2(e: &mut Engine, transform: Ptr, motion_state: Ptr) {
    let state = motion_state.addr();
    let source = transform.addr();
    store_lanes(e, state + 0x90, splat(0.0));
    let quaternion = e.with_stack(0x10, |e, quaternion| {
        e.call(QUATERNION_SET, &args![quaternion, transform]);
        load_lanes(e, quaternion.addr())
    });
    for column in 0..4u32 {
        let lanes = load_lanes(e, source + 0x10 * column);
        store_lanes(e, state + 0x10 * column, lanes);
    }
    store_lanes(e, state + 0x60, quaternion);
    store_lanes(e, state + 0x70, quaternion);
    let translation = load_lanes(e, source + 0x30);
    set_centres_of_mass(e, state, source, translation);
}
