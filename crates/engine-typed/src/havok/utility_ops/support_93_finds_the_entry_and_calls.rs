use engine_core::prelude::*;

// Typed from 00d417b0
pub fn finds_the_entry_and_calls(e: &mut Engine, _unused_1: u32, object: u32, value: u32) -> u32 {
    let count = i32::from(e.mem.u8(object + 0xe));
    let base = object + 0xc;
    if count <= 0 {
        return 0;
    }
    let wanted = u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]);
    let mut index = 0u32;
    let mut slot = base + 6;
    loop {
        if e.mem.u16(slot) == wanted {
            return e.call(0x00da_e340, &args![base, index]).u32();
        }
        index += 1;
        slot += 8;
        if index as i32 >= count {
            return index;
        }
    }
}
