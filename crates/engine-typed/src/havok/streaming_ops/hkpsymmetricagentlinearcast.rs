use engine_core::prelude::*;

// Typed from 00da7150
pub fn hkp_symmetric_agent_flip_body_collector_add_cd_body_pair(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
) {
    let this = this.addr();
    let target = e.mem.u32(this + 8);
    e.vcall(target, 4, &args![second, first]);
    let status = e.mem.u8(target + 4);
    e.mem.set_u8(this + 4, status);
}
