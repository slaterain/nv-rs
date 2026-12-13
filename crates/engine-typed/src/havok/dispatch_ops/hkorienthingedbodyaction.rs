use engine_core::prelude::*;
const ACTION_CONSTRUCT: u32 = 0x00d2_b260;
const CLASS_VTABLE: u32 = 0x010c_e504;
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_vec(e: &mut Engine, address: u32, lanes: Vec4) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
type Vec4 = [f32; 4];
// Typed from 00d2acf0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_orient_hinged_body_action_hk_orient_hinged_body_action(
    e: &mut Engine,
    this: u32,
    first: u32,
    target: u32,
    hinge: u32,
    gain: f32,
    damping: f32,
    last: u32,
) -> u32 {
    e.call(ACTION_CONSTRUCT, &args![this, first, last]);
    e.mem.set_f32(this + 0x50, x87_quiet(gain));
    e.mem.set_f32(this + 0x54, x87_quiet(damping));
    e.mem.set_u32(this, CLASS_VTABLE);
    e.mem.set_u8(this + 0x5c, 0);
    let target_lanes = load_vec(e, target);
    store_vec(e, this + 0x20, target_lanes);
    let hinge_lanes = load_vec(e, hinge);
    store_vec(e, this + 0x30, hinge_lanes);
    for lane in 0..4 {
        e.mem.set_u32(this + 0x40 + 4 * lane, 0);
    }
    this
}
