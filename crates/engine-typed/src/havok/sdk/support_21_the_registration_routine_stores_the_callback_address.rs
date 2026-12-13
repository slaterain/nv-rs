use engine_core::prelude::*;
const CALLBACK_WORD: u32 = 0x0126_8430;
// Typed from 00cbd960
pub fn the_registration_routine_stores_the_callback_address(e: &mut Engine) {
    e.set_global(CALLBACK_WORD, 0x00cb_d7a0u32);
}
