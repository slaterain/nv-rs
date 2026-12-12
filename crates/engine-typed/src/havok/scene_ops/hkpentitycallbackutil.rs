use super::layouts::HkpEntityCallbacks;
use engine_core::prelude::*;
const LABEL_ADDED: u32 = 0x010c_c9dc;
fn fire_listeners(e: &mut Engine, entity: Ptr<HkpEntityCallbacks>, label: u32, slot: u32) {
    let extended = e
        .get(entity, HkpEntityCallbacks::m_extendedListeners)
        .addr();
    if extended == 0 {
        return;
    }
    let mut index = i32::from(e.mem.u16(extended + 0xc)) - 1;
    while index >= 0 {
        let data = e.mem.u32(extended + 8);
        let listener = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        if listener != 0 {
            profile_record(e, label);
            e.vcall(listener, slot, &args![entity]);
            profile_record(e, LABEL_END);
        }
        index -= 1;
    }
}
const LABEL_END: u32 = 0x010c_41f8;
fn profile_record(e: &mut Engine, label: u32) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00cff9b0
pub fn cleanup_null_pointers(e: &mut Engine, array: Ptr) {
    let array = array.addr();
    let mut index = i32::from(e.mem.u16(array + 4)) - 1;
    while index >= 0 {
        let data = e.mem.u32(array);
        if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == 0 {
            let size = e.mem.u16(array + 4);
            e.mem.set_u16(array + 4, size.wrapping_add(0xffff));
            let mut at = index;
            if index < i32::from(e.mem.u16(array + 4)) {
                loop {
                    let data = e.mem.u32(array);
                    let place = data.wrapping_add((at as u32).wrapping_mul(4));
                    let next = e.mem.u32(place.wrapping_add(4));
                    e.mem.set_u32(place, next);
                    at += 1;
                    if at >= i32::from(e.mem.u16(array + 4)) {
                        break;
                    }
                }
            }
        }
        index -= 1;
    }
}

// Typed from 00cffa00
pub fn hkp_entity_callback_util_fire_entity_added(e: &mut Engine, entity: Ptr<HkpEntityCallbacks>) {
    fire_listeners(e, entity, LABEL_ADDED, 0x4);
}
