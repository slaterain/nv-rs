use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const APPLY_RECORD: u32 = 0x00cb_3da0;
// Typed from 00df25d0
pub fn the_flags_are_merged_into_the_object_behind_the_body(
    e: &mut Engine,
    a1: u32,
    body: Ptr,
    flags: u32,
) {
    typed_call!(FAMILY,0x00cb_3c80, crate::havok::sdk::hkpworldoperationutil::hkp_world_operation_util_add_constraint_to_critical_locked_island(e, Ptr::new(a1), body));
    let object = e.mem.u32(body.addr().wrapping_add(0x30));
    let at = object.wrapping_add(0x12);
    let merged = e.mem.u8(at) | flags.to_le_bytes()[0];
    e.mem.set_u8(at, merged);
}

// Typed from 00df25f0
pub fn the_records_run_until_one_of_another_type(e: &mut Engine, a1: u32, data: Ptr, size: u32) {
    let end = data.addr().wrapping_add(size);
    let mut record = data.addr();
    if record >= end {
        return;
    }
    loop {
        match e.mem.u8(record) {
            0 => {
                let flags = e.mem.u32(record.wrapping_add(8));
                let body = e.mem.u32(record.wrapping_add(4));
                typed_call!(FAMILY,0x00df_25d0, crate::havok::sdk::support_101_the_flags_are_merged_into_the_object_behind_the_body::the_flags_are_merged_into_the_object_behind_the_body(e, a1, Ptr::new(body), flags));
            }
            1 => {
                let body = e.mem.u32(record.wrapping_add(4));
                e.call(APPLY_RECORD, &args![a1, body]);
            }
            _ => return,
        }
        record = record.wrapping_add(0x10);
        if record >= end {
            return;
        }
    }
}
