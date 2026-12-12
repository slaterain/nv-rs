use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PART_CALL: u32 = 0x00d9_e280;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00d0ae30
pub fn multiple_inheritance_method_adjusts_its_pointers(e: &mut Engine, this: Ptr, object: u32) {
    let base = this.addr();
    e.call(PART_CALL, &args![base.wrapping_add(8), object]);
    let owner = base.wrapping_sub(0xc);
    let first = if owner != 0 { base.wrapping_sub(4) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_1750,
        crate::havok::hkpworld_a::null_constraint_listener(e, Ptr::new(object), first)
    );
    let second = if owner != 0 { base } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_1a70,
        crate::havok::hkpworld_b::remove_world_deletion_listener(e, Ptr::new(object), second)
    );
    e.call(REMOVE_REFERENCE, &args![owner]);
}
