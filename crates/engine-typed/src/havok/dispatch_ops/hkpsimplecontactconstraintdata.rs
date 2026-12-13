use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d92820
pub fn hkp_simple_contact_constraint_data_get_simple_constraint_contact_mgr(
    _e: &mut Engine,
    this: Ptr,
) -> Ptr {
    Ptr::new(this.addr().wrapping_sub(0x14))
}

// Typed from 00d93140
pub fn hkp_dynamics_cp_id_mgr_new_id(e: &mut Engine, this: Ptr, value: u8) -> i32 {
    let base = this.addr();
    let mut index = e.mem.i32(base + 4).wrapping_sub(1);
    if index >= 0 {
        let table = e.mem.u32(base);
        loop {
            let slot = table.wrapping_add(index as u32);
            if e.mem.u8(slot) == 0xff {
                e.mem.set_u8(slot, value);
                return index;
            }
            index = index.wrapping_sub(1);
            if index < 0 {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(base + 8) & 0x3fff_ffff;
    if e.mem.u32(base + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), this, 1u32 as i32)
        );
    }
    let slot = e.mem.u32(base).wrapping_add(e.mem.u32(base + 4));
    e.mem.set_u8(slot, value);
    let size = e.mem.u32(base + 4).wrapping_add(1);
    e.mem.set_u32(base + 4, size);
    size.wrapping_sub(1) as i32
}
