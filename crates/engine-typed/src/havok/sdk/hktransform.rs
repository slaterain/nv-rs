use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TRANSFORM_SIZE: u32 = 0x40;
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
type Lanes = [f32; 4];
// Typed from 00cb23e0
pub fn hk_transform_set_mul_eq(e: &mut Engine, this: Ptr, other: Ptr) {
    e.with_stack(TRANSFORM_SIZE, |e, copy| {
        for column in 0..4u32 {
            let lanes = load_lanes(e, this.addr() + 0x10 * column);
            store_lanes(e, copy.addr() + 0x10 * column, lanes);
        }
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(e, this, copy, other)
        );
    });
}
