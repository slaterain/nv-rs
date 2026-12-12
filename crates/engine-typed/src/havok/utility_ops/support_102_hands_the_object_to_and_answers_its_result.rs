use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dfb980
pub fn hands_the_object_to_and_answers_its_result(e: &mut Engine, object: Ptr) -> u32 {
    e.call(0x00ce_5370, &args![object]).u32()
}

// Typed from 00dfbb50
pub fn stores_the_vtable_and_runs_only_when_flagged(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), 0x010d_e90c);
    if flag != 0 {
        typed_call!(FAMILY,0x00e3_5050, crate::havok::link_ops::hkadeltacompressedanimation::the_animation_data_is_byte_swapped_in_place(e, object));
    }
}
