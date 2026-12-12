use engine_core::prelude::*;

// Typed from 00cd9fe0
pub fn sets_every_word_to_one_and_flags_the_object(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let owner = e.mem.u32(base);
    let count = e.mem.i32(owner + 0x1c);
    let mut index = 0;
    if count > 0 {
        loop {
            let data = e.mem.u32(base + 0x1c);
            e.mem.set_u32(data.wrapping_add(index * 4), 1);
            index += 1;
            if index as i32 >= count {
                break;
            }
        }
    }
    e.mem.set_u8(base + 0x29, 0);
    e.mem.set_u8(base + 0x28, 1);
    base + 0x10
}
