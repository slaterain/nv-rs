use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AABB_PHANTOM_VTABLE: u32 = 0x010c_c004;
const BASE_DESTRUCTOR: u32 = 0x00d0_8130;
fn release_overlapping_array(e: &mut Engine, this: Ptr) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity_word = e.mem.u32(this.addr() + 0xd8);
    e.mem.set_u32(this.addr() + 0xd4, 0);
    if (capacity_word as i32) >= 0 {
        let data = e.mem.u32(this.addr() + 0xd0);
        let bytes = (capacity_word & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(this.addr() + 0xd0, 0);
    e.mem.set_u32(this.addr() + 0xd8, 0x8000_0000);
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00cf2bf0
pub fn hkp_aabb_phantom_destruct(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.set_u32(this.addr(), AABB_PHANTOM_VTABLE);
    release_overlapping_array(e, this);
    e.call(BASE_DESTRUCTOR, &args![this]).u32()
}

// Typed from 00cf2cb0
pub fn hkp_aabb_phantom_construct(e: &mut Engine, this: Ptr, aabb: Ptr, user_data: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cd_2ce0,
        crate::havok::sdk::hkpworldobject::hkp_world_object_construct(
            e,
            this,
            Ptr::new(0u32),
            2u32
        )
    );
    let base = this.addr();
    for array in [0x8cu32, 0x98] {
        e.mem.set_u32(base + array, 0);
        e.mem.set_u32(base + array + 4, 0);
        e.mem.set_u32(base + array + 8, 0x8000_0000);
    }
    let collidable = base + 0x10;
    e.mem.set_u8(
        collidable + 0x10,
        (base.to_le_bytes()[0]).wrapping_sub(collidable.to_le_bytes()[0]),
    );
    e.mem.set_u32(base, AABB_PHANTOM_VTABLE);
    e.mem.set_u32(base + 0xd0, 0);
    e.mem.set_u32(base + 0xd4, 0);
    e.mem.set_u32(base + 0xd8, 0x8000_0000);
    e.mem.set_u8(base + 0xdc, 0);
    copy_vec(e, aabb.addr(), base + 0xb0);
    copy_vec(e, aabb.addr() + 0x10, base + 0xc0);
    e.mem.set_u32(base + 0x2c, user_data);
    this
}
