use engine_core::prelude::*;
const OUT_OF_MEMORY_STATE: u32 = 0x0126_9200;
// Typed from 00d88040
pub fn hk_set_out_of_memory_state(e: &mut Engine, state: u32) {
    e.set_global(OUT_OF_MEMORY_STATE, state);
}
