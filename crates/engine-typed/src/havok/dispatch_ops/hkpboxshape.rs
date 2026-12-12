use super::layouts::HkpBoxShape;
use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x0102_e388;
// Typed from 00c9db80
pub fn base_vtable_store_changes_only_the_vtable(e: &mut Engine, this: Ptr<HkpBoxShape>) {
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}
