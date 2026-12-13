use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn send_object_request(
    e: &mut Engine,
    object: Ptr,
    skip_check: u8,
    kind: u32,
    flag: u8,
    word_c: u32,
    word_10: u32,
) -> Option<u32> {
    if object.is_null() {
        return None;
    }
    if skip_check == 0 && !object_is_registered(e, object) {
        return None;
    }
    Some(e.with_stack(0x1c, |e, request| {
        let base = request.addr();
        e.mem.set_u32(base, 0);
        e.mem.set_u8(base + 4, flag);
        e.mem.set_u32(base + 8, kind);
        e.mem.set_u32(base + 0xc, word_c);
        e.mem.set_u32(base + 0x10, word_10);
        let callback = e.mem.u32(REQUEST_CALLBACK_TABLE + kind * 4);
        if callback != 0 {
            typed_call!(FAMILY,0x00c6_8900, crate::havok::patching_ops::bhkworld::scene_visit_marks_flags_calls_back_and_recurses_into_children(e, object, request, callback));
        }
        e.mem.u32(base + 0xc)
    }))
}
const REQUEST_CALLBACK_TABLE: u32 = 0x011a_fe88;
fn object_is_registered(e: &mut Engine, object: Ptr) -> bool {
    let record = e.call(OBJECT_RECORD, &args![object]).u32();
    record != 0 && e.mem.u32(record + 0xc) & 2 != 0
}
const OBJECT_RECORD: u32 = 0x00c4_3490;
// Typed from 00c6a040
pub fn request_kind_3_byte(
    e: &mut Engine,
    object: Ptr,
    value: u8,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 3, flag, value as u32, 0).is_some()
}

// Typed from 00c6a0b0
pub fn request_kind_14_byte(
    e: &mut Engine,
    object: Ptr,
    value: u8,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 0xe, flag, value as u32, 0).is_some()
}

// Typed from 00c6a120
pub fn request_kind_15_float(
    e: &mut Engine,
    object: Ptr,
    value: f32,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 0xf, flag, value.to_bits(), 0).is_some()
}

// Typed from 00c6a190
pub fn request_kind_16_float(
    e: &mut Engine,
    object: Ptr,
    value: f32,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 0x10, flag, value.to_bits(), 0).is_some()
}

// Typed from 00c6a3d0
pub fn request_kind_7_word(
    e: &mut Engine,
    object: Ptr,
    value: u32,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 7, flag, value, 0).is_some()
}

// Typed from 00c6a440
pub fn request_kind_8_flag(e: &mut Engine, object: Ptr, flag: u8, skip_check: u8) -> bool {
    send_object_request(e, object, skip_check, 8, flag, 0, 0).is_some_and(|word| word != 0)
}

// Typed from 00c6a4c0
pub fn request_kind_9_pair(
    e: &mut Engine,
    object: Ptr,
    first: u32,
    second: u32,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 9, flag, second, first).is_some()
}
