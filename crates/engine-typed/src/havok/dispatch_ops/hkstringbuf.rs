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
fn store_text(e: &mut Engine, this: Ptr<HkStringBuf>, text: Ptr, length: i32) {
    let wanted = length.wrapping_add(1);
    let allocator = temp_allocator(e);
    reserve_for(e, allocator, this, wanted);
    let data = e.get(this, HkStringBuf::m_data);
    e.set(this, HkStringBuf::m_size, wanted);
    e.mem.set_u8(data.addr().wrapping_add(length as u32), 0);
    let data = e.get(this, HkStringBuf::m_data);
    e.call(MEM_CPY, &args![data, text, length]);
}
const MEM_CPY: u32 = 0x00cb_1260;
pub(crate) fn capacity(e: &Engine, this: Ptr<HkStringBuf>) -> i32 {
    (e.get(this, HkStringBuf::m_capacityAndFlags) & CAPACITY_MASK) as i32
}
pub(crate) fn reserve_for(e: &mut Engine, allocator: u32, this: Ptr<HkStringBuf>, wanted: i32) {
    let current = capacity(e, this);
    if current < wanted {
        let doubled = current.wrapping_add(current);
        let count = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), this.cast(), count, 1i32)
        );
    }
}
pub(crate) fn temp_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0xc)
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00d61c10
pub fn hk_string_buf_operator_assign(
    e: &mut Engine,
    this: Ptr<HkStringBuf>,
    text: Ptr,
) -> Ptr<HkStringBuf> {
    if text.is_null() {
        store_empty(e, this);
        return this;
    }
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, text)
    );
    store_text(e, this, text, length);
    this
}

// Typed from 00d62630
pub fn inserts_with_nothing_removed(
    e: &mut Engine,
    this: Ptr<HkStringBuf>,
    allocator: u32,
    index: i32,
    text: Ptr,
    length: i32,
) {
    typed_call!(FAMILY,0x00d6_25a0, crate::havok::object_ops::support_94_replaces_a_range_within_the_capacity::replaces_a_range_within_the_capacity(e, this.cast(), allocator, index, 0u32 as i32, text.addr(), length));
}
