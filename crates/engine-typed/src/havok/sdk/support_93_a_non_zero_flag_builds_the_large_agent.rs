use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const GSKF_AGENT_CONSTRUCT: u32 = 0x00da_cbd0;
const LARGE_AGENT_VTABLE: u32 = 0x010c_eb94;
// Typed from 00d41f50
pub fn a_non_zero_flag_builds_the_large_agent(
    e: &mut Engine,
    a: u32,
    b: u32,
    _unused_2: u32,
    flag: u32,
) -> Ptr {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    if flag != 0 {
        let block = e.vcall(allocator, 4, &args![0x80u32]).u32();
        e.mem.set_u16(block + 4, 0x80);
        e.call(GSKF_AGENT_CONSTRUCT, &args![block, a, b, flag]);
        e.mem.set_u32(block, LARGE_AGENT_VTABLE);
        return Ptr::new(block);
    }
    let block = e.vcall(allocator, 4, &args![0x30u32]).u32();
    e.mem.set_u16(block + 4, 0x30);
    typed_call!(
        FAMILY,
        0x00da_bf10,
        crate::havok::sdk::hkpgskbaseagent::hkp_gsk_base_agent_hkp_gsk_base_agent(
            e,
            Ptr::new(block),
            Ptr::new(a),
            Ptr::new(b),
            0u32
        )
    )
}

// Typed from 00d41fd0
pub fn registers_the_record(e: &mut Engine, queue: Ptr) {
    e.with_stack(0x14, |e, record| {
        let r = record.addr();
        e.mem.set_u32(r, 0x00d4_1f50);
        e.mem.set_u32(r + 4, 0x00da_c2b0);
        e.mem.set_u32(r + 8, 0x00da_c450);
        e.mem.set_u32(r + 0xc, 0x00da_f8e0);
        e.mem.set_u8(r + 0x10, 0);
        e.mem.set_u8(r + 0x11, 1);
        e.call(0x00cf_bbe0, &args![queue, record, 0x12u32, 0x12u32]);
    });
}
