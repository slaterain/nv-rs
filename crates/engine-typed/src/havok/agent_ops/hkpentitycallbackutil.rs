use super::layouts::HkpEntityCallbacks;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_REMOVED: u32 = 0x010c_c9e8;
fn drain_callbacks(
    e: &mut Engine,
    entity: Ptr<HkpEntityCallbacks>,
    slot: u32,
    pending: impl Fn(&Engine) -> bool,
    first: impl Fn(&Engine) -> u32,
) {
    while pending(e) {
        profile_record(e, LABEL_REMOVED);
        let object = first(e);
        e.vcall(object, slot, &args![entity]);
        profile_record(e, LABEL_END);
    }
}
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
// Typed from 00cffab0
pub fn hkp_entity_callback_util_fire_entity_removed(
    e: &mut Engine,
    entity: Ptr<HkpEntityCallbacks>,
) {
    fire_listeners(e, entity, LABEL_REMOVED, 0x8);
    let element = |e: &Engine, data: Ptr| e.mem.u32(data.addr());
    drain_callbacks(
        e,
        entity,
        0x10,
        |e| e.get(entity, HkpEntityCallbacks::m_constraintsMasterSize) != 0,
        |e| element(e, e.get(entity, HkpEntityCallbacks::m_constraintsMaster)),
    );
    typed_call!(
        FAMILY,
        0x00c9_c860,
        crate::havok::service_ops::hkpentity::hkp_entity_sort_constraints_slaves_deterministically(
            e,
            entity.cast()
        )
    );
    drain_callbacks(
        e,
        entity,
        0x10,
        |e| e.get(entity, HkpEntityCallbacks::m_constraintsSlaveSize) != 0,
        |e| element(e, e.get(entity, HkpEntityCallbacks::m_constraintsSlave)),
    );
    drain_callbacks(
        e,
        entity,
        0x18,
        |e| e.get(entity, HkpEntityCallbacks::m_actionsSize) != 0,
        |e| element(e, e.get(entity, HkpEntityCallbacks::m_actions)),
    );
}
