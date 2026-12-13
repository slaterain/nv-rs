use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const INERTIA_PROCESS_ID: u32 = 0x0126_8ffc;
const TOI_COUNT_PROCESS_ID: u32 = 0x0126_9000;
fn entity_removed(e: &mut Engine, this: Ptr, entity: u32) {
    let at = this.addr();
    let listener = if at != 0x30 { at } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_c670,
        crate::havok::sdk::hkpentity::listener_remove_writes_before_the_data_when_absent(
            e,
            Ptr::new(entity),
            listener
        )
    );
    typed_call!(
        FAMILY,
        0x00cb_1fb0,
        crate::havok::group_ops::hkmap::remove_by_key_answers_whether_the_key_was_there(
            e,
            Ptr::new(at.wrapping_add(4)),
            entity
        )
    );
}
// Typed from 00d678e0
pub fn and_answer_the_registered_process_ids(e: &mut Engine) -> u32 {
    e.global(INERTIA_PROCESS_ID)
}

// Typed from 00d67960
pub fn and_answer_the_registered_process_ids_ov2(e: &mut Engine) -> u32 {
    e.global(TOI_COUNT_PROCESS_ID)
}

// Typed from 00d67b90
pub fn and_take_the_entity_out_of_the_listener_and_the(e: &mut Engine, this: Ptr, entity: u32) {
    entity_removed(e, this, entity);
}

// Typed from 00d67bc0
pub fn and_take_the_entity_out_of_the_listener_and_the_ov2(e: &mut Engine, this: Ptr, entity: u32) {
    entity_removed(e, this, entity);
}
