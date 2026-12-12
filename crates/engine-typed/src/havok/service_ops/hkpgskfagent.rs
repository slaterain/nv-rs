use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONVEX_SHAPE_TYPE: u32 = 0x12;
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
// Typed from 00dacca0
pub fn registers_the_entry_for_the_convex_shape_types(e: &mut Engine, dispatcher: Ptr) {
    e.with_stack(0x14, |e, entry| {
        e.mem.set_u8(entry.addr() + 0x10, 0);
        e.mem.set_u8(entry.addr() + 0x11, 0);
        typed_call!(
            FAMILY,
            0x00da_cc70,
            crate::havok::dispatch_ops::hkpgskfagent::fills_the_function_table_entry(e, entry)
        );
        e.call(
            REGISTER_AGENT,
            &args![dispatcher, entry, CONVEX_SHAPE_TYPE, CONVEX_SHAPE_TYPE],
        );
    });
}
