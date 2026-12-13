use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REGISTER_AGENT: u32 = 0x00cf_bd60;
// Typed from 00da7020
pub fn the_agent_is_registered_with_the_table_minus_one_and_nine(e: &mut Engine, dispatcher: u32) {
    e.with_stack(0x40, |e, table| {
        let table = table.addr();
        for offset in [0x30, 0x31, 0x32] {
            e.mem.set_u8(table + offset, 0);
        }
        for offset in [0x18, 0x1c, 0x20, 0x24, 0x28] {
            e.mem.set_u32(table + offset, 0);
        }
        typed_call!(FAMILY,0x00da_6fd0, crate::havok::dispatch_ops::support_98_the_function_table_is_filled::the_function_table_is_filled(e, table));
        e.call(REGISTER_AGENT, &args![dispatcher, table, u32::MAX, 9u32]);
    });
}
