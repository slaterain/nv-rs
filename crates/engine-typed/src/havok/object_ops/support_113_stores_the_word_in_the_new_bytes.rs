use engine_core::prelude::*;

// Typed from 00e31ad0
pub fn stores_the_word_in_the_new_bytes(e: &mut Engine, value: u16, array: Ptr) {
    e.call(0x00e3_1800, &args![2u32, array]);
    let size = e.mem.u32(array.addr() + 4);
    let data = e.mem.u32(array.addr());
    e.mem
        .set_u16(size.wrapping_add(data).wrapping_sub(2), value);
}

// Typed from 00e31b00
pub fn stores_the_float_in_the_new_bytes(e: &mut Engine, value: f32, array: Ptr) {
    e.call(0x00e3_1800, &args![4u32, array]);
    let bits = x87_quiet_bits(value.to_bits());
    let size = e.mem.u32(array.addr() + 4);
    let data = e.mem.u32(array.addr());
    e.mem.set_u32(size.wrapping_add(data).wrapping_sub(4), bits);
}
