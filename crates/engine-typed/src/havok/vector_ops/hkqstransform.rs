use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        f32::from_bits(
            e.mem
                .u32(address + 4 * u32::try_from(lane).expect("index fits in a game word")),
        )
    })
}
fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.into_iter().enumerate() {
        e.mem.set_u32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            part.to_bits(),
        );
    }
}
// Typed from 00ce50b0
pub fn writes_the_rotation_and_the_translation(e: &mut Engine, this: Ptr, transform: Ptr) {
    typed_call!(
        FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(e, transform, Ptr::new(this.addr() + 0x10))
    );
    let translation = load_vec(e, this.addr());
    store_vec(e, transform.addr() + 0x30, translation);
}

// Typed from 00ce50e0
pub fn checks_the_ten_used_lanes_for_finite_values(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    for index in 0..12u32 {
        if index == 3 || index == 11 {
            continue;
        }
        let bits = x87_quiet_bits(e.mem.u32(this.addr() + 4 * index));
        if bits & 0x7f80_0000 == 0x7f80_0000 {
            e.mem.set_u8(out.addr(), 0);
            return out;
        }
    }
    e.mem.set_u8(out.addr(), 1);
    out
}
