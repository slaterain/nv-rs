use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00d0b530
pub fn adjusts_the_pointers_and_removes_the_reference(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let base = this.addr();
    let owner = base.wrapping_sub(8);
    let target = e.mem.u32(base + 0xc);
    let first = if owner != 0 { base } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_1a70,
        crate::havok::hkpworld_b::remove_world_deletion_listener(e, Ptr::new(target), first)
    );
    let second = if owner != 0 { base.wrapping_add(8) } else { 0 };
    let target = e.mem.u32(base + 0xc);
    typed_call!(
        FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            Ptr::new(target),
            second
        )
    );
    e.call(REMOVE_REFERENCE, &args![owner]);
}
