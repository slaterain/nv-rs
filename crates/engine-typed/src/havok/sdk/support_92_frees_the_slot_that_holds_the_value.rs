use engine_core::prelude::*;

// Typed from 00d39030
pub fn frees_the_slot_that_holds_the_value(
    e: &mut Engine,
    _unused_0: u32,
    record: u32,
    value: u32,
) -> u32 {
    let wanted = u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]);
    for index in 0..3u32 {
        let at = record.wrapping_add(index * 2);
        if e.mem.u16(at) == wanted {
            e.mem.set_u16(at, 0xffff);
            return index;
        }
    }
    3
}

// Typed from 00d39060
pub fn fills_the_first_free_slot(e: &mut Engine, _unused_0: u32, record: u32, value: u32) -> u32 {
    for index in 0..3u32 {
        let at = record.wrapping_add(index * 2);
        if e.mem.u16(at) == 0xffff {
            e.mem.set_u16(
                at,
                u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
            );
            return index;
        }
    }
    3
}
