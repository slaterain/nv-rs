use engine_core::prelude::*;

// Typed from 00e3df50
pub fn constructor_writes_the_vtable_word(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00e3df60
pub fn hkx_vertex_description_get_element_decl(
    e: &mut Engine,
    this: Ptr,
    usage: u16,
    index: i32,
) -> u32 {
    let size = e.mem.i32(this.addr() + 4);
    let mut found = 0;
    let mut position = 0;
    if size > 0 {
        let data = e.mem.u32(this.addr());
        let mut word = data.wrapping_add(6);
        loop {
            if e.mem.u16(word) == usage {
                if found == index {
                    return data.wrapping_add(position * 0xc);
                }
                found += 1;
            }
            position += 1;
            word = word.wrapping_add(0xc);
            if position as i32 >= size {
                break;
            }
        }
    }
    0
}

// Typed from 00e3e220
pub fn clear_zeroes_the_sizes_counts_and_strides(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for offset in [
        0x4, 0x10, 0x1c, 0x28, 0x34, 0x3c, 0x40, 0x44, 0x48, 0x4c, 0x50,
    ] {
        e.mem.set_u32(base + offset, 0);
    }
}
