use engine_core::prelude::*;
const SIM_CONFIG: u32 = 0xb4;
// Typed from 00d021f0
pub fn set_multithread_config(e: &mut Engine, this: Ptr, config: u32, _unused: u32) {
    let value = e.mem.u32(config);
    e.mem.set_u32(this.addr() + SIM_CONFIG, value);
}
