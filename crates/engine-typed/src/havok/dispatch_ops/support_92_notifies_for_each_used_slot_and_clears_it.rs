use engine_core::prelude::*;

// Typed from 00d390e0
pub fn notifies_for_each_used_slot_and_clears_it(
    e: &mut Engine,
    _unused_1: u32,
    record: u32,
    receiver: u32,
    argument: u32,
) -> u32 {
    for slot in 0..3u32 {
        let at = record.wrapping_add(slot * 2);
        let value = e.mem.u16(at);
        if value != 0xffff {
            e.vcall(receiver, 0x14, &args![u32::from(value), argument]);
            e.mem.set_u16(at, 0xffff);
        }
    }
    record.wrapping_add(0x20)
}
