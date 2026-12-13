use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE_SETTINGS: u32 = 0x010d_7ba8;
// Typed from 00dd51a0
pub fn the_settings_constructor_sets_the_vtable_and_runs_its_two_initializers(
    e: &mut Engine,
    this: Ptr,
    settings: Ptr,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me, VTABLE_SETTINGS);
    typed_call!(FAMILY,0x00dd_5150, crate::havok::sdk::support_98_the_unit_defaults_and_the_word_copy::the_unit_defaults_and_the_word_copy(e, me + 8, 0u32));
    typed_call!(FAMILY,0x00dd_5170, crate::havok::state_ops::support_98_the_unit_defaults_and_the_word_copy::the_unit_defaults_and_the_word_copy(e, this.addr(), settings.addr()));
    this
}
