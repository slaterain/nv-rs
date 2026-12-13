use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SOURCE_OBJECT: u32 = 0x0126_8b08;
// Typed from 00cc0820
pub fn dispatch_class_name(e: &mut Engine, this: Ptr) {
    let source: u32 = e.global(SOURCE_OBJECT);
    let word = e.vcall(source, 0xc, &args![]).u32();
    let vtable = e.mem.u32(this.addr());
    let class = typed_call!(
        FAMILY,
        0x00d4_7f90,
        crate::havok::registry::object_return_constant_ov12(e)
    );
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    );
    let target = e.mem.u32(vtable.wrapping_add(0x18));
    e.call(target, &args![this, name, word]);
}
