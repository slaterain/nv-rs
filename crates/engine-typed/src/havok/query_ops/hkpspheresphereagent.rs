use engine_core::prelude::*;

// Typed from 00d3f660
pub fn hkp_sphere_sphere_agent_cleanup(e: &mut Engine, this: Ptr, param: u32) {
    let id = e.mem.u16(this.addr() + 0xc);
    if id != 0xffff {
        let manager = e.mem.u32(this.addr() + 8);
        e.vcall(manager, 0x14, &args![u32::from(id), param]);
        e.mem.set_u16(this.addr() + 0xc, 0xffff);
    }
    e.vcall(this.addr(), 0, &args![1u32]);
}
