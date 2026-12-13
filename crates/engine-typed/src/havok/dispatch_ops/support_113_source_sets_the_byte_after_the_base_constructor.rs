use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e45120
pub fn source_sets_the_byte_after_the_base_constructor(
    e: &mut Engine,
    this: Ptr,
    source: u32,
) -> u32 {
    let this = this.addr();
    typed_call!(FAMILY,0x00e4_6f20, crate::havok::dispatch_ops::hkpballgun::flagged_constructor_makes_the_queue_only_when_the_flag_is_set(e, Ptr::new(this), source));
    e.mem.set_u32(this, 0x010e_c004);
    if source != 0 {
        e.mem.set_u8(this.wrapping_add(8), 4);
    }
    this
}
