use super::layouts::{HkArrayBase, ListenerCache};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;
fn router_allocator(e: &mut Engine, field: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + field)
}
// Typed from 00dc03d0
pub fn writer_listener_cache_destructor(e: &mut Engine, this: Ptr<ListenerCache>) {
    let objects = this.at(ListenerCache::objects);
    let mut index = 0i32;
    while index < e.get(objects, HkArrayBase::m_size) {
        let data = e.get(objects, HkArrayBase::m_data).addr();
        let element = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        if element != 0 {
            typed_call!(
                FAMILY,
                0x00db_a7f0,
                crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(element))
            );
            let allocator = router_allocator(e, 0x10);
            e.vcall(allocator, 8, &args![element, 4u32]);
        }
        index += 1;
    }
    let allocator = router_allocator(e, 0xc);
    let capacity = e.get(objects, HkArrayBase::m_capacityAndFlags);
    e.set(objects, HkArrayBase::m_size, 0);
    if capacity as i32 >= 0 {
        let data = e.get(objects, HkArrayBase::m_data);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
        );
    }
    e.set(objects, HkArrayBase::m_data, Ptr::NULL);
    e.set(objects, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
    let allocator = router_allocator(e, 0x10);
    typed_call!(
        FAMILY,
        0x00db_e950,
        crate::havok::service_ops::hkbinarytagfilewriter::clear_and_free_returns_owned_slots_only(
            e,
            this.at(ListenerCache::handles).cast(),
            Ptr::new(allocator)
        )
    );
}
