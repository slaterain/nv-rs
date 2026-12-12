use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TOLERANCE: u32 = 0x0101_7d00;
const VELOCITY_VECTOR: u32 = 0x0126_7e30;
fn velocity_vector(e: &Engine) -> [f32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .f32(VELOCITY_VECTOR + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn within_tolerance(e: &Engine, a: [f32; 4], b_at: u32, tolerance: f32) -> bool {
    (0..4u32).all(|lane| {
        let b = e.mem.f32(b_at + 4 * lane);
        let difference = a[lane as usize] - b;
        let magnitude = f32::from_bits(difference.to_bits() & e.mem.u32(ABSOLUTE_MASK + 4 * lane));
        magnitude <= tolerance
    })
}
const ABSOLUTE_MASK: u32 = 0x0101_7d10;
// Typed from 00ce1560
pub fn a_count_of_zero_moves_nothing(e: &mut Engine, this: Ptr, transforms: Ptr) {
    let base = this.addr();
    let owner = e.mem.u32(base + 0x2c);
    let count = e.mem.i32(owner + 0x1c);
    let mut cursor = transforms.addr();
    let mut index = 0u32;
    if count > 0 {
        loop {
            let slot = e.mem.i32(e.mem.u32(base + 0x20).wrapping_add(index * 4));
            if slot >= 0 {
                let body = e.mem.u32(e.mem.u32(base + 8).wrapping_add(slot as u32 * 4));
                if body != 0 {
                    typed_call!(
                        FAMILY,
                        0x00ca_8860,
                        crate::havok::world::body_set_position_and_rotation(
                            e,
                            Ptr::new(body),
                            Ptr::new(cursor),
                            Ptr::new(cursor + 0x10)
                        )
                    );
                    let tolerance = e.mem.f32(TOLERANCE);
                    let mut global = velocity_vector(e);
                    if !within_tolerance(e, global, body + 0x1b0, tolerance) {
                        typed_call!(
                            FAMILY,
                            0x00c9_c1d0,
                            crate::havok::bodies::activate(e, Ptr::new(body))
                        );
                        e.vcall(body + 0xe0, 0x40, &args![VELOCITY_VECTOR]);
                        global = velocity_vector(e);
                    }
                    if !within_tolerance(e, global, body + 0x1c0, tolerance) {
                        typed_call!(
                            FAMILY,
                            0x00c9_c1d0,
                            crate::havok::bodies::activate(e, Ptr::new(body))
                        );
                        e.vcall(body + 0xe0, 0x44, &args![VELOCITY_VECTOR]);
                    }
                }
            }
            index += 1;
            cursor = cursor.wrapping_add(0x30);
            if index as i32 >= count {
                break;
            }
        }
    }
}
