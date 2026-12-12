use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const VTABLE: u32 = 0x010c_b864;
// Typed from 00ce29e0
pub fn the_destructor_destroys_the_data_between_the_two_vtables(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    typed_call!(FAMILY,0x00ce_5370, crate::havok::sdk::support_90_initialiser_writes_the_defaults::destructor_frees_owned_arrays_and_releases_the_pointers(e, Ptr::new(this.addr() + 0x10)));
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}
