use engine_core::prelude::*;
const CLOSE_HANDLE_WRAPPER: u32 = 0x00d8_7920;
// Typed from 00d87a70
pub fn hk_thread_dtor(e: &mut Engine, this: Ptr) {
    e.call(CLOSE_HANDLE_WRAPPER, &args![this]);
}
