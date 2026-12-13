use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00cf2410
pub fn the_record_takes_the_vector_the_unit_float_and_a_zero_vector(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
) {
    let t = this.addr();
    typed_call!(FAMILY,0x00cf_2280, crate::havok::sdk::support_90_masks_the_first_vector_and_copies_the_second::masks_the_first_vector_and_copies_the_second(e, Ptr::new(t + 0x40), first, second));
    typed_call!(
        FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(e, this, second)
    );
    let vector = [0, 4, 8, 12].map(|o| e.mem.u32(first.addr() + o));
    e.mem.set_f32(t + 0xa0, 1.0);
    for (i, word) in vector.into_iter().enumerate() {
        e.mem.set_u32(
            t + 0x30 + 4 * u32::try_from(i).expect("index fits in a game word"),
            word,
        );
    }
    for i in 0..4 {
        e.mem.set_u32(t + 0x90 + 4 * i, 0);
    }
}
