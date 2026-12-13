use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE: u32 = 0x010c_c164;
// Typed from 00cf45d0
pub fn runs_the_base_constructor_then_stores_the_vtable(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY,0x00d8_6220, crate::havok::sdk::support_96_constructor_fills_the_record_and_quiets_the_float_constants::constructor_fills_the_record_and_quiets_the_float_constants(e, Ptr::new(this)));
    e.mem.set_u32(this, VTABLE);
    this
}
