use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CLASS_NAME_POINTER: u32 = 0x0126_8f90;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const SCOPE_WORD: u32 = 0x2b4;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
// Typed from 00d54ed0
pub fn bhk_height_field_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    typed_call!(
        FAMILY,
        0x00c8_51c0,
        crate::havok::object_ops::bhkshape::bhk_shape_get_viewer_strings(e, this, strings)
    );
    let class_name = e.global::<u32>(CLASS_NAME_POINTER);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    let capacity = u32::from(e.mem.u16(strings.addr() + 8));
    if size >= capacity {
        let step = u32::from(e.mem.u16(strings.addr() + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
    e.mem.set_u32(word, saved);
}
