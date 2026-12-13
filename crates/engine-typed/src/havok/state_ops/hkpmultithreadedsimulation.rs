use engine_core::prelude::*;
const SIM_CONFIG: u32 = 0xb4;
// Typed from 00d021e0
pub fn get_multithread_config(e: &mut Engine, this: Ptr, out: u32) {
    let config = e.mem.u32(this.addr() + SIM_CONFIG);
    e.mem.set_u32(out, config);
}
