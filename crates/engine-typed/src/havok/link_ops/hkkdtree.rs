use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NOT_OWNED: u32 = 0x8000_0000;
// Typed from 00d97970
pub fn hk_kd_tree_hk_kd_tree(e: &mut Engine, this: Ptr, cinfo: Ptr) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at, 0);
    e.mem.set_u32(at + 4, 0);
    e.mem.set_u32(at + 8, NOT_OWNED);
    e.mem.set_u32(at + 0x1c, 0);
    e.mem.set_u32(at + 0x20, 0);
    e.mem.set_u32(at + 0x24, NOT_OWNED);
    typed_call!(
        FAMILY,
        0x00d9_78d0,
        crate::havok::service_ops::hkkdtree::hk_kd_tree_reset(e, this, cinfo)
    );
    this
}
