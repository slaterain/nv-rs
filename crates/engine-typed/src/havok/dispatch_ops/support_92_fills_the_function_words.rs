use engine_core::prelude::*;

// Typed from 00d3fce0
pub fn fills_the_function_words(e: &mut Engine, record: Ptr) {
    let r = record.addr();
    e.mem.set_u32(r, 0x00d3_f620);
    e.mem.set_u32(r + 4, 0x00d3_f6a0);
    e.mem.set_u32(r + 8, 0x00d3_fb20);
    e.mem.set_u32(r + 0xc, 0x00da_f8e0);
}

// Typed from 00d3fe10
pub fn notifies_and_clears(
    e: &mut Engine,
    owner: u32,
    object: Ptr,
    receiver: u32,
    argument: u32,
) -> u32 {
    let base = object.addr();
    if e.mem.u8(base + 0x21) != 0 {
        let mut index = 0i32;
        let mut slot = base + 2;
        loop {
            let value = e.mem.u16(slot);
            if value != 0xffff {
                e.vcall(receiver, 0x14, &args![u32::from(value), argument]);
            }
            let count = i32::from(e.mem.u8(base + 0x21));
            index += 1;
            slot += 4;
            if index >= count {
                break;
            }
        }
    }
    e.mem.set_u8(base + 0x21, 0);
    e.mem.set_u8(owner + 2, 0);
    base + 0x40
}
