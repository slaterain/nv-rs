use super::layouts::HkMapBase;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NOT_OWNED: u32 = 0x8000_0000;
// Typed from 00cb1e40
pub fn hk_map_base_clear_and_deallocate(e: &mut Engine, this: Ptr<HkMapBase>, allocator: Ptr) {
    typed_call!(
        FAMILY,
        0x00cb_1e00,
        crate::havok::dispatch_ops::hkmap::clear_keeps_only_the_not_owned_flag(e, this.cast())
    );
    if e.get(this, HkMapBase::m_numElems) & NOT_OWNED == 0 {
        let slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1) as u32;
        let storage = e.get(this, HkMapBase::m_elem);
        e.vcall(allocator.addr(), 8, &args![storage, slots << 4]);
    }
}
