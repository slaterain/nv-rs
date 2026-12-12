use engine_core::prelude::*;
const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
// Typed from 00cc5080
pub fn the_thunk_forwards_both_words(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(CINFO_GET_VIEWER_STRINGS, &args![this, strings]);
}
