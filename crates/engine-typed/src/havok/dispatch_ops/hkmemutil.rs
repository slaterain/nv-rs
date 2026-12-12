use engine_core::prelude::*;
const MEMCPY: u32 = 0x00ec_44d0;
// Typed from 00d2caa0
pub fn hk_mem_util_mem_cpy(e: &mut Engine, destination: Ptr, source: Ptr, bytes: u32) -> u32 {
    e.call(MEMCPY, &args![destination, source, bytes]).u32()
}
