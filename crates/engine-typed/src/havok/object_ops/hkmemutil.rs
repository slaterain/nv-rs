use engine_core::prelude::*;
const MEMSET: u32 = 0x00ec_61c0;
// Typed from 00d2cab0
pub fn hk_mem_util_mem_set(e: &mut Engine, destination: Ptr, value: i32, bytes: u32) -> u32 {
    e.call(MEMSET, &args![destination, value, bytes]).u32()
}
