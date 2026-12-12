use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MATERIAL_MASK: u32 = 0x1f;
const SHARE_CONSTANTS: [u32; 3] = [0x011a_9490, 0x011a_9494, 0x011a_9498];
// Typed from 00c84cc0
pub fn bhk_shape_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c8_7670,
        crate::havok::object_ops::bhkserializable::bhk_serializable_link_object(
            e,
            this.cast(),
            stream
        )
    );
}

// Typed from 00c84df0
pub fn bhk_shape_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    typed_call!(
        FAMILY,
        0x00c8_7600,
        crate::havok::object_ops::bhkserializable::bhk_serializable_copy_members(
            e, this, clone, process
        )
    );
    let material = e.mem.u32(this.addr() + 0x10) & MATERIAL_MASK;
    e.mem.set_u32(clone.addr() + 0x10, material);
}

// Typed from 00c84ec0
pub fn bhk_shape_can_share(e: &mut Engine, _this: Ptr, other: Ptr) -> bool {
    let mut offset = 0x10;
    for constant in SHARE_CONSTANTS {
        if e.mem.f32(other.addr() + offset) != e.mem.f32(constant) {
            return false;
        }
        offset += 4;
    }
    true
}
