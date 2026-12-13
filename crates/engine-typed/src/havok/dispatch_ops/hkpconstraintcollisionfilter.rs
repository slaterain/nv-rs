use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d87bf0
pub fn the_base_destructor_sets_the_vtables_then_runs_the_next_one(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.mem.set_u32(at, 0x010d_3d18);
    e.mem.set_u32(at + 8, 0x010d_3d0c);
    e.mem.set_u32(at + 0xc, 0x010d_3cf8);
    e.mem.set_u32(at + 0x10, 0x010d_3cec);
    e.mem.set_u32(at + 0x14, 0x010d_3ce0);
    e.mem.set_u32(at + 0x40, 0x010c_b1e4);
    typed_call!(FAMILY,0x00de_f160, crate::havok::dispatch_ops::hkppaircollisionfilter::a_null_object_is_neither_referenced_nor_released(e, this));
}
