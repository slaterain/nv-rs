use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COLLECTION_COUNT: u32 = 0x0126_86d0;
const COLLECTION_VTABLE: u32 = 0x010c_44e4;
const CLASS_RTTI: u32 = 0x0126_86d4;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const SCOPE_WORD: u32 = 0x2b4;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
// Typed from 00cd2de0
pub fn bhk_shape_collection_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), COLLECTION_VTABLE);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(COLLECTION_COUNT);
    e.mem.set_u32(COLLECTION_COUNT, count.wrapping_sub(1));
    typed_call!(
        FAMILY,
        0x00c8_4c50,
        crate::havok::object_ops::bhkshape::bhk_shape_destructor(e, this)
    );
}

// Typed from 00cd2fd0
pub fn bhk_shape_collection_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    typed_call!(
        FAMILY,
        0x00c8_51c0,
        crate::havok::object_ops::bhkshape::bhk_shape_get_viewer_strings(e, this, strings)
    );
    let name = e.mem.u32(CLASS_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
    let array = strings.addr();
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![array, size, slot]);
    });
    e.mem.set_u32(thread + SCOPE_WORD, saved);
}
