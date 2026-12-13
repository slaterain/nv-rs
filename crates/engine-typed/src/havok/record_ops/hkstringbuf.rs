use super::layouts::HkStringBuf;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STR_LEN: u32 = 0x00cb_10d0;
fn init_inplace(e: &mut Engine, this: Ptr<HkStringBuf>) {
    e.set(this, HkStringBuf::m_data, Ptr::new(this.addr() + 0xc));
    e.set(this, HkStringBuf::m_size, 0);
    e.set(this, HkStringBuf::m_capacityAndFlags, INPLACE_CAPACITY_WORD);
}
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
const INPLACE_CAPACITY_WORD: u32 = 0x8000_0080;
const MEM_CPY: u32 = 0x00cb_1260;
fn capacity(e: &Engine, this: Ptr<HkStringBuf>) -> i32 {
    (e.get(this, HkStringBuf::m_capacityAndFlags) & CAPACITY_MASK) as i32
}
fn reserve_for(e: &mut Engine, allocator: u32, this: Ptr<HkStringBuf>, wanted: i32) {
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
fn temp_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0xc)
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00d61a50
pub fn hk_string_buf_hk_string_buf(
    e: &mut Engine,
    this: Ptr<HkStringBuf>,
    text: Ptr,
) -> Ptr<HkStringBuf> {
    init_inplace(e, this);
    if text.is_null() {
        store_empty(e, this);
        return this;
    }
    let length = e.call(STR_LEN, &args![text]).i32();
    store_text(e, this, text, length);
    this
}

// Typed from 00d61b80
pub fn copy_constructor_allocates_a_block_for_a_large_buffer(
    e: &mut Engine,
    this: Ptr<HkStringBuf>,
    other: Ptr<HkStringBuf>,
) -> Ptr<HkStringBuf> {
    init_inplace(e, this);
    let allocator = temp_allocator(e);
    let word = e.get(this, HkStringBuf::m_capacityAndFlags);
    let other_size = e.get(other, HkStringBuf::m_size);
    if ((word & CAPACITY_MASK) as i32) < other_size {
        if (word as i32) >= 0 {
            // Unreachable in the exe: the capacity word was just set with bit 31.
            let data = e.get(this, HkStringBuf::m_data);
            e.vcall(allocator, 0x10, &args![data, word & CAPACITY_MASK]);
        }
        let granted = e.with_stack(4, |e, request| {
            e.mem.set_i32(request.addr(), other_size);
            let block = e.vcall(allocator, 0xc, &args![request]).ptr::<()>();
            e.set(this, HkStringBuf::m_data, block);
            e.mem.u32(request.addr())
        });
        e.set(this, HkStringBuf::m_capacityAndFlags, granted);
    }
    let count = e.get(other, HkStringBuf::m_size);
    let data = e.get(this, HkStringBuf::m_data);
    e.set(this, HkStringBuf::m_size, count);
    let source = e.get(other, HkStringBuf::m_data);
    if count > 0 {
        for index in 0..count as u32 {
            let byte = e.mem.u8(source.addr().wrapping_add(index));
            e.mem.set_u8(data.addr().wrapping_add(index), byte);
        }
    }
    this
}
