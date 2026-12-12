use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00dee820
pub fn point_to_path_calc_pivot(e: &mut Engine, this: Ptr, transform: u32, output: u32) {
    typed_call!(
        FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            Ptr::new(output),
            Ptr::new(transform),
            Ptr::new(this.addr() + 0x60)
        )
    );
}
