use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REGISTER_AGENT: u32 = 0x00cf_bd60;
// Typed from 00d331a0
pub fn register_convex_list_agent(e: &mut Engine, dispatcher: Ptr) {
    e.with_stack(0x50, |e, table| {
        let table_addr = table.addr();
        for offset in 0..3 {
            e.mem.set_u8(table_addr + 0x30 + offset, 0);
        }
        for offset in [0x18, 0x1c, 0x20, 0x24, 0x28] {
            e.mem.set_u32(table_addr + offset, 0);
        }
        typed_call!(
            FAMILY,
            0x00d3_3140,
            crate::havok::dispatch_ops::hkpconvexlistagent3::fill_agent_table(e, table)
        );
        e.call(REGISTER_AGENT, &args![dispatcher, table, 0x12u32, 0x16u32]);
        e.call(REGISTER_AGENT, &args![dispatcher, table, 0x16u32, 0x16u32]);
    });
}
