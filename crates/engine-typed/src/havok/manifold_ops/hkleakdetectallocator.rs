use engine_core::prelude::*;

// Typed from 00d5f2b0
pub fn hk_leak_detect_allocator_buf_free(e: &mut Engine, this: Ptr, block: u32, size: u32) {
    e.call(0x00d5_f150, &args![this, 1, block, size]);
}
