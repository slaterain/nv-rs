use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const OBJECT_COUNT: u32 = 0x0126_8274;
const VTABLE: u32 = 0x0103_0b0c;
// Typed from 00ca0540
pub fn bhk_sphere_rep_shape_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    typed_call!(
        FAMILY,
        0x00c8_4c50,
        crate::havok::object_ops::bhkshape::bhk_shape_destructor(e, this)
    );
}
