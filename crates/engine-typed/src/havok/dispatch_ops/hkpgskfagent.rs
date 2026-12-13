use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const GSKF_AGENT_VTABLE: u32 = 0x010d_5224;
const CREATE_AGENT_FUNCTION: u32 = 0x00da_cc00;
const STATIC_GET_CLOSEST_POINTS: u32 = 0x00da_c450;
const STATIC_GET_PENETRATIONS: u32 = 0x00da_c2b0;
const STATIC_LINEAR_CAST: u32 = 0x00da_f8e0;
// Typed from 00dacbd0
pub fn hkp_gskf_agent_construct(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00da_bf10,
        crate::havok::sdk::hkpgskbaseagent::hkp_gsk_base_agent_hkp_gsk_base_agent(
            e,
            this,
            Ptr::new(first),
            Ptr::new(second),
            third
        )
    );
    e.mem.set_u32(this.addr(), GSKF_AGENT_VTABLE);
    e.mem.set_u32(this.addr() + 0x30, 0);
    this
}

// Typed from 00dacc70
pub fn fills_the_function_table_entry(e: &mut Engine, entry: Ptr) {
    let entry = entry.addr();
    e.mem.set_u32(entry, CREATE_AGENT_FUNCTION);
    e.mem.set_u32(entry + 4, STATIC_GET_PENETRATIONS);
    e.mem.set_u32(entry + 8, STATIC_GET_CLOSEST_POINTS);
    e.mem.set_u32(entry + 0xc, STATIC_LINEAR_CAST);
    e.mem.set_u8(entry + 0x10, 0);
    e.mem.set_u8(entry + 0x11, 0);
}
