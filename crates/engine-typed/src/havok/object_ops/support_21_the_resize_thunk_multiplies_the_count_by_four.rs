use engine_core::prelude::*;
const MEMORY_MANAGER_RESIZE: u32 = 0x00aa_4150;
const MEMORY_MANAGER: u32 = 0x011f_6238;
// Typed from 00cb9cc0
pub fn the_resize_thunk_multiplies_the_count_by_four(
    e: &mut Engine,
    _this: u32,
    block: u32,
    count: u32,
) -> u32 {
    e.call(
        MEMORY_MANAGER_RESIZE,
        &args![MEMORY_MANAGER, block, count.wrapping_mul(4)],
    )
    .u32()
}
