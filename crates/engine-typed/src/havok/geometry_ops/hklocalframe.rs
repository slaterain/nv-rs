use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00df65d0
pub fn hk_simple_localframe_get_nearby_frames(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    radius: f32,
    collector: Ptr,
) {
    let base = this.addr();
    let delta: [f32; 3] = std::array::from_fn(|lane| {
        e.mem
            .f32(position.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"))
            - e.mem
                .f32(base + 0x40 + 4 * u32::try_from(lane).expect("index fits in a game word"))
    });
    let squares = delta.map(|d| d * d);
    let inner = squares[1] + squares[0];
    let distance = (squares[2] + inner).sqrt();
    // `FLD` of the stored distance and of the radius, `FCOMP`: skip when radius < distance or
    // unordered.
    if radius >= distance {
        let bits = x87_quiet_bits(distance.to_bits());
        e.vcall(collector.addr(), 0xc, &args![this, bits]);
    }
    if e.mem.i32(base + 0x54) > 0 {
        e.with_stack(0x10, |e, local| {
            typed_call!(
                FAMILY,
                0x00c7_f690,
                crate::havok::sdk::hkvector4::set_transformed_inverse_pos(
                    e,
                    local,
                    Ptr::new(base + 0x10),
                    position
                )
            );
            let mut index = 0i32;
            if e.mem.i32(base + 0x54) > 0 {
                loop {
                    let children = e.mem.u32(base + 0x50);
                    let child = e
                        .mem
                        .u32(children.wrapping_add((index as u32).wrapping_mul(4)));
                    let bits = x87_quiet_bits(radius.to_bits());
                    e.vcall(child, 0x18, &args![local, bits, collector]);
                    index += 1;
                    if index >= e.mem.i32(base + 0x54) {
                        break;
                    }
                }
            }
        });
    }
}
