use super::layouts::{BhkPickData, BhkWorld};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HAVOK_WORLD_VTABLE: u32 = 0x010c_3bc4;
const ALLOCATOR_VTABLE: u32 = 0x010c_3af8;
// Typed from 00c66240
pub fn bhk_world_set_hk_object(e: &mut Engine, this: Ptr<BhkWorld>, hk_object: u32) {
    typed_call!(
        FAMILY,
        0x00c8_7c50,
        crate::havok::sdk::bhkrefobject::bhk_ref_object_set_hk_object(e, this.cast(), hk_object)
    );
}

// Typed from 00c66510
pub fn ahkp_world_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), HAVOK_WORLD_VTABLE);
    typed_call!(
        FAMILY,
        0x00c9_3e50,
        crate::havok::hkpworld_k::destructor(e, this)
    );
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let router_allocator = e.mem.u32(router + 0x10);
        let size = e.mem.u16(this.addr() + 4) as u32;
        e.vcall(router_allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00c66540
pub fn bhk_memory_allocator_delete(e: &mut Engine, this: Ptr, _unused_0: u32) -> Ptr {
    e.mem.set_u32(this.addr(), ALLOCATOR_VTABLE);
    typed_call!(
        FAMILY,
        0x00cb_f1a0,
        crate::havok::fields::object_reset_word(e, this)
    );
    this
}

// Typed from 00c66560
pub fn hk_memory_allocator_delete(e: &mut Engine, this: Ptr, _unused_0: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cb_f1a0,
        crate::havok::fields::object_reset_word(e, this)
    );
    this
}

// Typed from 00c66be0
pub fn bhk_world_scale_origin(e: &mut Engine, this: Ptr<BhkWorld>, input: Ptr) {
    e.call(0x0045_8620, &args![input, this.addr() + 0x60]);
}

// Typed from 00c66e70
pub fn bhk_world_kill_cinfo(e: &mut Engine, this: Ptr<BhkWorld>, destroy: u8) {
    let tls = e.tls();
    let saved_tls = e.mem.u32(tls + 0x2b4);
    e.mem.set_u32(tls + 0x2b4, 0x10);
    if destroy != 0 {
        let info = e.get(this, BhkWorld::pInfo);
        if !info.is_null() {
            let base = info.addr() - 0xf0;
            e.vcall(base, 0, &args![1u32]);
        }
        e.set(this, BhkWorld::pInfo, Ptr::NULL);
    }
    e.mem.set_u32(tls + 0x2b4, saved_tls);
}

// Typed from 00c66fb0
pub fn bhk_pick_data_get_ni_av_object(e: &mut Engine, this: Ptr<BhkPickData>) -> Ptr {
    let collidable = e.get(this, BhkPickData::rootCollidable);
    if collidable.is_null() {
        Ptr::NULL
    } else {
        Ptr::new(typed_call!(
            FAMILY,
            0x00c7_fa90,
            crate::havok::world::scene_object_of(e, collidable)
        ))
    }
}
