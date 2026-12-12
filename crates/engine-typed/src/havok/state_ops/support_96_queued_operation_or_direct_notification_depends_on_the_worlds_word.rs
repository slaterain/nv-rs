use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn queue_or_notify(e: &mut Engine, this: u32, request: u32, flag: u8) {
    let world = e.mem.u32(request);
    let word = e.mem.u32(request + 4);
    if e.mem.u32(world + 0x94) != 0 {
        queue_operation(e, world, this.wrapping_sub(0x40), word, flag);
    } else {
        typed_call!(FAMILY,0x00d8_7c20, crate::havok::sdk::support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise::picks_slot_8_for_a_set_flag_and_slot_4_otherwise(e, Ptr::new(this.wrapping_sub(0x40)), word, flag); words this.wrapping_sub(0x40),word,flag);
    }
}
fn queue_operation(e: &mut Engine, world: u32, viewer: u32, second_word: u32, flag: u8) {
    e.with_stack(0x10, |e, record| {
        let record = record.addr();
        e.mem.set_u8(record, 0x23);
        e.mem.set_u32(record + 4, viewer);
        e.mem.set_u32(record + 8, second_word);
        e.mem.set_u8(record + 0xc, flag);
        typed_call!(
            FAMILY,
            0x00c9_1160,
            crate::havok::hkpworld_c::enqueue_operation(e, Ptr::new(world), Ptr::new(record))
        );
    });
}
// Typed from 00d87f60
pub fn queued_operation_or_direct_notification_depends_on_the_worlds_word(
    e: &mut Engine,
    this: Ptr,
    request: u32,
) {
    queue_or_notify(e, this.addr(), request, 0);
}
