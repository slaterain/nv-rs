use engine_core::prelude::*;
fn load_lanes(e: &Engine, address: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn set_centres_of_mass_sse(e: &mut Engine, state: u32, transform: u32, translation: Lanes) {
    use engine_core::sse::{addps, mulps};
    let time = x87_quiet_bits(e.mem.u32(state + 0x4c));
    let v = load_lanes(e, state + 0x80);
    let c0 = load_lanes(e, transform);
    let c1 = load_lanes(e, transform + 0x10);
    let c2 = load_lanes(e, transform + 0x20);
    let mixed = addps(mulps(splat(v[1]), c1), mulps(splat(v[0]), c0));
    let rotated = addps(mixed, mulps(splat(v[2]), c2));
    let centre = addps(rotated, translation);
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
// Typed from 00cf20d0
pub fn hk_swept_transform_util_warp_to_position(e: &mut Engine, position: Ptr, motion_state: Ptr) {
    let state = motion_state.addr();
    store_lanes(e, state + 0x90, splat(0.0));
    let position_lanes = load_lanes(e, position.addr());
    store_lanes(e, state + 0x30, position_lanes);
    let position_lanes = load_lanes(e, position.addr());
    set_centres_of_mass_sse(e, state, state, position_lanes);
    let rotation = load_lanes(e, state + 0x70);
    store_lanes(e, state + 0x60, rotation);
}
