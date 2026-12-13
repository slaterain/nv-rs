use super::layouts::BhkSerializable;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NI_COPY_MEMBERS: u32 = 0x00a5_d450;
const VSLOT_POST_INIT: u32 = 0xa4;
const VSLOT_SET_CINFO: u32 = 0xb0;
fn create_cinfo(e: &mut Engine, this: u32) -> (u32, u32) {
    e.with_stack(4, |e, created| {
        let cinfo = e.vcall(this, VSLOT_CREATE_CINFO, &args![created]).u32();
        (cinfo, e.mem.u32(created.addr()))
    })
}
const VSLOT_CREATE_CINFO: u32 = 0xb4;
const NI_LOAD_BINARY: u32 = 0x00a5_d610;
const VSLOT_LOAD_CINFO: u32 = 0xac;
const NI_STREAM_OBJECT: u32 = 0x00a8_9af0;
const VSLOT_GET_WORLD: u32 = 0x94;
const VSLOT_REMOVE: u32 = 0xa0;
const MEMORY_FREE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const REF_OBJECT_DESTRUCTOR: u32 = 0x00c8_7d20;
const SCOPE_WORD: u32 = 0x2b4;
const SERIALIZABLE_VTABLE: u32 = 0x0102_023c;
// Typed from 00c87600
pub fn bhk_serializable_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    e.call(NI_COPY_MEMBERS, &args![this, clone, process]);
    let (cinfo, _) = create_cinfo(e, this.addr());
    e.vcall(clone.addr(), VSLOT_SET_CINFO, &args![cinfo]);
    e.vcall(this.addr(), VSLOT_POST_INIT, &args![1u32]);
}

// Typed from 00c87650
pub fn bhk_serializable_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_LOAD_BINARY, &args![this, stream]);
    e.vcall(this.addr(), VSLOT_LOAD_CINFO, &args![stream]);
}

// Typed from 00c87670
pub fn bhk_serializable_link_object(e: &mut Engine, this: Ptr<BhkSerializable>, stream: Ptr) {
    e.call(NI_STREAM_OBJECT, &args![this, stream]);
    let cinfo = e.get(this, BhkSerializable::pInfo).addr();
    if cinfo != 0 {
        e.vcall(this.addr(), VSLOT_SET_CINFO, &args![cinfo]);
    }
}

// Typed from 00c876d0
pub fn bhk_serializable_post_init(e: &mut Engine, this: Ptr, _unused_1: u32) {
    e.vcall(this.addr(), VSLOT_POST_INIT, &args![1u32]);
}

// Typed from 00c87760
pub fn bhk_serializable_seth_k_object(e: &mut Engine, this: Ptr<BhkSerializable>, hk: u32) {
    let current = if this.addr() != 0 {
        e.get(this, BhkSerializable::phkObject).addr()
    } else {
        0
    };
    if hk == current {
        return;
    }
    if current != 0 {
        let world = e.vcall(this.addr(), VSLOT_GET_WORLD, &args![]).u32();
        if world != 0 && e.mem.u32(world + 0x350) != 0 {
            e.vcall(this.addr(), VSLOT_REMOVE, &args![]);
        }
    }
    typed_call!(
        FAMILY,
        0x00c8_7c50,
        crate::havok::sdk::bhkrefobject::bhk_ref_object_set_hk_object(e, this.cast(), hk)
    );
}

// Typed from 00c877b0
pub fn bhk_serializable_destructor(e: &mut Engine, this: Ptr<BhkSerializable>) {
    e.mem.set_u32(this.addr(), SERIALIZABLE_VTABLE);
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    let cinfo = e.get(this, BhkSerializable::pInfo).addr();
    e.call(MEMORY_FREE, &args![MEMORY_MANAGER, cinfo]);
    e.set(this, BhkSerializable::pInfo, Ptr::new(0));
    e.mem.set_u32(thread + SCOPE_WORD, saved);
    e.call(REF_OBJECT_DESTRUCTOR, &args![this]);
}
