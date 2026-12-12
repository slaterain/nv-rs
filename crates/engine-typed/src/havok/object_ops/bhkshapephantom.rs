use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const SHAPE_PHANTOM_COUNT: u32 = 0x0126_8208;
const SHAPE_PHANTOM_VTABLE: u32 = 0x0103_06b4;
// Typed from 00c9eb30
pub fn bhk_shape_phantom_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SHAPE_PHANTOM_VTABLE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(SHAPE_PHANTOM_COUNT);
    e.mem.set_u32(SHAPE_PHANTOM_COUNT, count.wrapping_sub(1));
    typed_call!(
        FAMILY,
        0x00c9_f3b0,
        crate::havok::object_ops::bhkphantom::bhk_phantom_destruct(e, this.cast())
    );
}
