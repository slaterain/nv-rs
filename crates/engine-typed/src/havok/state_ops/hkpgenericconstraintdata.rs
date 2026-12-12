use engine_core::prelude::*;
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}
const BRIDGE_ATOM_INIT: u32 = 0x00d2_1ce0;
const VTABLE: u32 = 0x010d_0b9c;
// Typed from 00d50520
pub fn get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    let (this, info) = (this.addr(), info.addr());
    e.mem.set_u32(info + 0x10, this + 0xc);
    for word in 0..4 {
        e.mem.set_u32(info + 4 * word, 0);
    }
    e.mem.set_u32(info + 0x14, 0xc);
    copy_words(e, this + 0x18, info, 4);
}

// Typed from 00d50570
pub fn copies_vectors_into_the_slots_from_start(
    e: &mut Engine,
    this: Ptr,
    start: i32,
    count: i32,
    source: Ptr,
) {
    let end = start.wrapping_add(count);
    if start < end {
        let mut offset = (start as u32) << 4;
        let mut from = source.addr();
        for _ in 0..end.wrapping_sub(start) as u32 {
            let array = e.mem.u32(this.addr() + 0x28);
            copy_words(e, from, array.wrapping_add(offset), 4);
            offset = offset.wrapping_add(0x10);
            from = from.wrapping_add(0x10);
        }
    }
}

// Typed from 00d50c90
pub fn hkp_generic_constraint_data(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u16(t + 0xc, 1);
    for array in [0x28, 0x34, 0x40, 0x4c] {
        e.mem.set_u32(t + array, 0);
        e.mem.set_u32(t + array + 4, 0);
        e.mem.set_u32(t + array + 8, 0x8000_0000);
    }
    for word in [0x18, 0x1c, 0x20, 0x24] {
        e.mem.set_u32(t + word, 0);
    }
    e.mem.set_u32(t + 0x1c, 0x10);
    e.call(BRIDGE_ATOM_INIT, &args![t + 0xc, t]);
    this
}
