use engine_core::prelude::*;
const LIST_ADD: u32 = 0x0063_1540;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00c9a460
pub fn bhk_entity_listener_add_entity(e: &mut Engine, this: Ptr, entity: u32) {
    let (word, saved) = enter_scope(e);
    if entity != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![entity + 4]);
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), entity);
            e.call(LIST_ADD, &args![this.addr() + 0xc, cell]);
        });
        release_ni_object(e, entity);
    }
    e.mem.set_u32(word, saved);
}
