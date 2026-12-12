use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn create_cinfo(e: &mut Engine, this: u32) -> (u32, u32) {
    e.with_stack(4, |e, created| {
        let cinfo = e.vcall(this, VSLOT_CREATE_CINFO, &args![created]).u32();
        (cinfo, e.mem.u32(created.addr()))
    })
}
const VSLOT_CREATE_CINFO: u32 = 0xb4;
const BASE_IS_EQUAL: u32 = 0x00ba_87d0;
const MATERIAL_MASK: u32 = 0x1f;
// Typed from 00c84d00
pub fn bhk_shape_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c8_7650,
        crate::havok::object_ops::bhkserializable::bhk_serializable_load_binary(e, this, stream)
    );
    let (cinfo, _) = create_cinfo(e, this.addr());
    let mut word = e.mem.u32(cinfo);
    if e.mem.u8(stream.addr() + 0x1e5) != 1 {
        word = word.swap_bytes();
    }
    if word as i32 >= 0x24 {
        word = 0;
    }
    e.mem.set_u32(this.addr() + 0x10, word);
    e.mem.set_u32(cinfo, 0);
}

// Typed from 00c84dc0
pub fn bhk_shape_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let equal = e.call(BASE_IS_EQUAL, &args![this, other]).bool();
    if !equal {
        return false;
    }
    let difference = e.mem.u32(other.addr() + 0x10) ^ e.mem.u32(this.addr() + 0x10);
    difference & MATERIAL_MASK == 0
}
