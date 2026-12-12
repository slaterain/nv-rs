use super::layouts::BhkRagdollPenetrationUtil;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HEAP_FREE: u32 = 0x00aa_4060;
const HEAP_SINGLETON: u32 = 0x011f_6238;
// Typed from 00ca2aa0
pub fn bhk_ragdoll_penetration_util_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BhkRagdollPenetrationUtil>,
    flags: u8,
) -> Ptr<BhkRagdollPenetrationUtil> {
    typed_call!(FAMILY,0x00ca_2140, crate::havok::link_ops::bhkragdollpenetrationutil::the_destructor_body_clears_and_ends_with_the_interface_vtable(e, this.cast()));
    if flags & 1 != 0 && !this.is_null() {
        let distance = u32::from(e.mem.u8(this.addr() - 1));
        e.call(HEAP_FREE, &args![HEAP_SINGLETON, this.addr() - distance]);
    }
    this
}
