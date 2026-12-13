use super::enter_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LIST_REMOVE: u32 = 0x0063_1620;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00c9a520
pub fn bhk_entity_listener_remove_entity(e: &mut Engine, this: Ptr, entity: u32) {
    let (word, saved) = enter_scope(e);
    if entity != 0 && e.mem.u32(entity + 4) > 0 {
        e.call(INTERLOCKED_INCREMENT, &args![entity + 4]);
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), entity);
            e.call(LIST_REMOVE, &args![this.addr() + 0xc, cell]);
        });
        release_ni_object(e, entity);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c9a5e0
pub fn bhk_entity_listener_entity_removed_callback(e: &mut Engine, this: Ptr, event: u32) {
    let entity = e.vcall(this.addr(), 0x24, &args![event]).u32();
    typed_call!(
        FAMILY,
        0x00c9_a520,
        crate::havok::object_ops::bhkentitylistener::bhk_entity_listener_remove_entity(
            e, this, entity
        )
    );
}
