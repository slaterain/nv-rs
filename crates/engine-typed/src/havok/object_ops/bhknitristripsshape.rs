use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SIZED_DELETE: u32 = 0x00aa_1460;
// Typed from 00ca6650
pub fn bhk_ni_tri_strips_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00ca_6590,
        crate::havok::record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_destructor(
            e,
            this.cast()
        )
    );
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x14u32]);
    }
    this
}
