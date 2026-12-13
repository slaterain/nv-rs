use engine_core::prelude::*;
const GENERIC_SAVE_BINARY: u32 = 0x00d5_0010;
// Typed from 00cc7cf0
pub fn hk_fixed_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    e.call(GENERIC_SAVE_BINARY, &args![this, stream]).u32()
}
