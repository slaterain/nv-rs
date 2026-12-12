use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d367b0
pub fn prepares_the_object(e: &mut Engine, object: Ptr) {
    typed_call!(FAMILY,0x00da_6fd0, crate::havok::dispatch_ops::support_98_the_function_table_is_filled::the_function_table_is_filled(e, object.addr()));
    e.mem.set_u32(object.addr() + 0x2c, 0x00d3_65d0);
}
