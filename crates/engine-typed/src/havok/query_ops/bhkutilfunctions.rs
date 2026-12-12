use engine_core::prelude::*;
const POOL_REALLOCATE: u32 = 0x00aa_4150;
const POOL_OBJECT: u32 = 0x011f_6238;
// Typed from 00c7fc40
pub fn bs_simple_array_av_level_reallocate(
    e: &mut Engine,
    _this: Ptr,
    block: u32,
    count: u32,
) -> u32 {
    e.call(
        POOL_REALLOCATE,
        &args![POOL_OBJECT, block, count.wrapping_mul(8)],
    )
    .u32()
}
