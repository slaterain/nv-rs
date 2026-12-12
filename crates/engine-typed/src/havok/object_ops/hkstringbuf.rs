use super::layouts::HkStringBuf;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn store_empty(e: &mut Engine, this: Ptr<HkStringBuf>) {
    let allocator = temp_allocator(e);
    let current = capacity(e, this);
    if current < 1 {
        let doubled = current.wrapping_add(current);
        let count = if doubled > 1 { doubled } else { 1 };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), this.cast(), count, 1i32)
        );
    }
    let data = e.get(this, HkStringBuf::m_data);
    e.set(this, HkStringBuf::m_size, 1);
    e.mem.set_u8(data.addr(), 0);
}
fn capacity(e: &Engine, this: Ptr<HkStringBuf>) -> i32 {
    (e.get(this, HkStringBuf::m_capacityAndFlags) & CAPACITY_MASK) as i32
}
fn temp_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0xc)
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00d61cc0
pub fn reserves_one_byte_only_for_a_zero_capacity(e: &mut Engine, this: Ptr<HkStringBuf>) {
    store_empty(e, this);
}
