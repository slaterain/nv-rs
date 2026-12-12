use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const QUATERNION_SET: u32 = 0x00cb_26e0;
// Typed from 00c9ea40
pub fn world_object_style_constructors_fill_the_phantom(
    e: &mut Engine,
    this: Ptr,
    argument: u32,
    rotation: Ptr,
) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY,0x00c9_ea90, crate::havok::dispatch_ops::hkpshapephantom::world_object_style_constructors_fill_the_phantom(e, this, argument)).cast::<()>();
    e.mem.set_u32(base, 0x010c_7254);
    e.with_stack(0x10, |e, quaternion| {
        e.call(QUATERNION_SET, &args![quaternion, rotation]);
        typed_call!(FAMILY,0x00cf_2410, crate::havok::sdk::support_90_the_record_takes_the_vector_the_unit_float_and_a_zero_vector::the_record_takes_the_vector_the_unit_float_and_a_zero_vector(e, Ptr::new(base + 0xb0), Ptr::new(rotation.addr() + 0x30), quaternion));
    });
    e.mem.set_u32(base + 0x18, base + 0xb0);
    this
}
