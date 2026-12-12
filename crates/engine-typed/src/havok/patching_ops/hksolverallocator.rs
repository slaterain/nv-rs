use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const VTABLE: u32 = 0x010d_1110;
// Typed from 00d5e940
pub fn the_destructor_body_deletes_the_section_and_runs_the_base_part(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.call(DELETE_CRITICAL_SECTION, &args![base + 0x124]);
    typed_call!(
        FAMILY,
        0x00cb_f1a0,
        crate::havok::fields::object_reset_word(e, this)
    );
}
