use super::layouts::HkpCharacterProxy;
use engine_core::prelude::*;
fn listener_at(e: &Engine, this: Ptr<HkpCharacterProxy>, index: i32) -> u32 {
    let data = e.get(this, HkpCharacterProxy::m_listeners).addr();
    e.mem.u32(data.wrapping_add(4 * index as u32))
}
// Typed from 00cad440
pub fn notify_listeners_at_slot_4(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    first: Ptr,
    second: Ptr,
) {
    let mut index = e
        .get(this, HkpCharacterProxy::m_listenersSize)
        .wrapping_sub(1);
    while index >= 0 {
        let listener = listener_at(e, this, index);
        e.vcall(listener, 4, &args![this, first, second]);
        index -= 1;
    }
}

// Typed from 00cad480
pub fn notify_listeners_at_slot_8(e: &mut Engine, this: Ptr<HkpCharacterProxy>, argument: Ptr) {
    let mut index = e
        .get(this, HkpCharacterProxy::m_listenersSize)
        .wrapping_sub(1);
    while index >= 0 {
        let listener = listener_at(e, this, index);
        e.vcall(listener, 8, &args![this, argument]);
        index -= 1;
    }
}

// Typed from 00cad4c0
pub fn notify_listeners_at_slot_12(e: &mut Engine, this: Ptr<HkpCharacterProxy>, argument: Ptr) {
    let mut index = e
        .get(this, HkpCharacterProxy::m_listenersSize)
        .wrapping_sub(1);
    while index >= 0 {
        let listener = listener_at(e, this, index);
        e.vcall(listener, 0xc, &args![this, argument]);
        index -= 1;
    }
}
