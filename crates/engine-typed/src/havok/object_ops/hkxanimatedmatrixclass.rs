use super::layouts::HkxAnimatedMatrix;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EMPTY_ARRAY_CAPACITY: u32 = 0x8000_0000;
// Typed from 00e02650
pub fn hkx_animated_matrix_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<HkxAnimatedMatrix>,
    flags: u8,
) -> Ptr<HkxAnimatedMatrix> {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity_word = e.get(this, HkxAnimatedMatrix::m_matrices_capacityAndFlags);
    e.set(this, HkxAnimatedMatrix::m_matrices_size, 0);
    if (capacity_word as i32) >= 0 {
        let data = e.get(this, HkxAnimatedMatrix::m_matrices_data);
        let bytes = (capacity_word & CAPACITY_MASK) << 6;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.set(this, HkxAnimatedMatrix::m_matrices_data, Ptr::NULL);
    e.set(
        this,
        HkxAnimatedMatrix::m_matrices_capacityAndFlags,
        EMPTY_ARRAY_CAPACITY,
    );
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.get(this, HkxAnimatedMatrix::m_memSizeAndFlags));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
