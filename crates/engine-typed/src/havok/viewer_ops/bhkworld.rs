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
// Typed from 00c69ee0
pub fn bhk_world_remove_objects(e: &mut Engine, object: Ptr, flag: u8, skip_check: u8) -> u8 {
    match send_object_request(e, object, skip_check, 1, flag, 0, 0) {
        Some(_) => skip_check,
        None => 0,
    }
}

// Typed from 00c69f50
pub fn bhk_world_update_position(e: &mut Engine, object: Ptr, flag: u8, skip_check: u8) -> bool {
    send_object_request(e, object, skip_check, 2, flag, 0, 0).is_some()
}

// Typed from 00c69fc0
pub fn bhk_world_adjust_force_add_count(
    e: &mut Engine,
    object: Ptr,
    value: u8,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 0xd, flag, (value != 0) as u32, 0).is_some()
}

// Typed from 00c6a200
pub fn bhk_world_set_disabled(
    e: &mut Engine,
    object: Ptr,
    value: u8,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 0x11, flag, value as u32, 0).is_some()
}

// Typed from 00c6a270
pub fn bhk_world_activate(
    e: &mut Engine,
    object: Ptr,
    value: u8,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 0xc, flag, value as u32, 0).is_some()
}

// Typed from 00c6a2e0
pub fn bhk_world_kill_havok(e: &mut Engine, object: Ptr, flag: u8, skip_check: u8) -> bool {
    send_object_request(e, object, skip_check, 4, flag, 0, 0).is_some()
}

// Typed from 00c6a350
pub fn bhk_world_set_motion(
    e: &mut Engine,
    object: Ptr,
    motion: u32,
    flag: u8,
    skip_check: u8,
    extra: u8,
) -> bool {
    send_object_request(e, object, skip_check, 5, flag, motion, extra as u32).is_some()
}
