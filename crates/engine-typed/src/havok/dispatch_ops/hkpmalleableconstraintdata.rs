use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE: u32 = 0x010c_82a4;
const BASE_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00cdf760
pub fn the_destructor_bodies(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE);
    if flag != 0 {
        let word = e.mem.u32(me + 0x18);
        typed_call!(
            FAMILY,
            0x00d2_1ce0,
            crate::havok::dispatch_ops::hkpconstraintatom::hkp_bridge_constraint_atom_init(
                e,
                Ptr::new(me + 0x10),
                Ptr::new(word)
            )
        );
        typed_call!(
            FAMILY,
            0x00d2_1ce0,
            crate::havok::dispatch_ops::hkpconstraintatom::hkp_bridge_constraint_atom_init(
                e,
                Ptr::new(me + 0x10),
                this
            )
        );
    }
    this
}

// Typed from 00cdf7a0
pub fn the_destructor_bodies_ov2(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let wrapped = e.mem.u32(me + 0xc);
    e.mem.set_u32(me, VTABLE);
    e.call(REMOVE_REFERENCE, &args![wrapped]);
    e.mem.set_u32(me, BASE_VTABLE);
}
