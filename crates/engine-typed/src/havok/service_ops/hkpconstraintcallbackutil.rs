use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_DELETED: u32 = 0x010d_3824;
fn fire_listeners(e: &mut Engine, instance: Ptr, label: u32, slot: u32) {
    let array = instance.addr() + 0x20;
    let mut index = i32::from(e.mem.u16(array + 4)) - 1;
    while index >= 0 {
        let data = e.mem.u32(array);
        if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) != 0 {
            profile_record(e, label);
            let data = e.mem.u32(array);
            let listener = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            e.vcall(listener, slot, &args![instance]);
            profile_record(e, LABEL_END);
        }
        index -= 1;
    }
    typed_call!(
        FAMILY,
        0x00d8_5d40,
        crate::havok::dispatch_ops::hkpconstraintcallbackutil::cleanup_null_pointers_ov2(
            e,
            Ptr::new(array)
        )
    );
}
const LABEL_END: u32 = 0x010c_41f8;
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d85ef0
pub fn hkp_constraint_callback_util_fire_constraint_deleted(e: &mut Engine, instance: Ptr) {
    fire_listeners(e, instance, LABEL_DELETED, 0xc);
}
