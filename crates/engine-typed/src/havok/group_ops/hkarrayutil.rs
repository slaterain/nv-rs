use super::layouts::HkArrayBase;
use engine_core::prelude::*;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const DONT_DEALLOCATE_FLAG: u32 = 0x8000_0000;
const MEMCPY: u32 = 0x00ec_44d0;
// Typed from 00c909d0
pub fn hk_array_util_reduce(
    e: &mut Engine,
    allocator: Ptr,
    array: Ptr<HkArrayBase>,
    element_size: i32,
    buffer: Ptr,
    minimum_capacity: i32,
) {
    let size = e.get(array, HkArrayBase::m_size);
    let data = e.get(array, HkArrayBase::m_data);
    let capacity = e.get(array, HkArrayBase::m_capacityAndFlags);
    if !buffer.is_null() && size < minimum_capacity {
        e.call(
            MEMCPY,
            &args![buffer, data, size.wrapping_mul(element_size)],
        );
        let old_bytes = ((capacity & CAPACITY_MASK) as i32).wrapping_mul(element_size);
        e.vcall(allocator.addr(), 0x10, &args![data, old_bytes]);
        e.set(
            array,
            HkArrayBase::m_capacityAndFlags,
            minimum_capacity as u32 | DONT_DEALLOCATE_FLAG,
        );
        e.set(array, HkArrayBase::m_data, buffer);
    } else {
        e.with_stack(4, |e, request| {
            e.mem
                .set_i32(request.addr(), element_size.wrapping_mul(minimum_capacity));
            let old_bytes = (capacity as i32).wrapping_mul(element_size);
            let storage = e
                .vcall(allocator.addr(), 0x14, &args![data, old_bytes, request])
                .ptr::<()>();
            e.set(array, HkArrayBase::m_data, storage);
            let granted = e.mem.i32(request.addr());
            e.set(
                array,
                HkArrayBase::m_capacityAndFlags,
                (granted / element_size) as u32,
            );
        });
    }
}
