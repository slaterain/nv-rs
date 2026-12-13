use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FREE: u32 = 0x0040_1030;
const HEIGHT_FIELD_VTABLE: u32 = 0x010c_fb34;
// Typed from 00d496d0
pub fn destructor_frees_the_samples_only_when_owned(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    let owned = e.mem.u8(object + 0x70);
    e.mem.set_u32(object, HEIGHT_FIELD_VTABLE);
    if owned != 0 {
        let samples = e.mem.u32(object + 0x60);
        e.call(FREE, &args![samples]);
    }
    typed_call!(
        FAMILY,
        0x00d2_4660,
        crate::havok::fields::object_reset_word_ov4(e, this)
    );
}
