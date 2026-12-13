use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MATERIAL_MASK: u32 = 0x1f;
const VSLOT_POST_INIT: u32 = 0xa4;
fn create_cinfo(e: &mut Engine, this: u32) -> (u32, u32) {
    e.with_stack(4, |e, created| {
        let cinfo = e.vcall(this, VSLOT_CREATE_CINFO, &args![created]).u32();
        (cinfo, e.mem.u32(created.addr()))
    })
}
const VSLOT_CREATE_CINFO: u32 = 0xb4;
// Typed from 00c84d50
pub fn bhk_shape_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (cinfo, flag) = create_cinfo(e, this.addr());
    let material = e.mem.u32(this.addr() + 0x10) & MATERIAL_MASK;
    e.mem.set_u32(cinfo, material);
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        e.mem.set_u32(cinfo, material.swap_bytes());
    }
    typed_call!(
        FAMILY,
        0x00c8_7850,
        crate::havok::state_ops::bhkserializable::bhk_serializable_save_binary(e, this, stream)
    );
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        let word = e.mem.u32(cinfo);
        e.mem.set_u32(cinfo, word.swap_bytes());
    }
    e.vcall(this.addr(), VSLOT_POST_INIT, &args![flag]);
}
