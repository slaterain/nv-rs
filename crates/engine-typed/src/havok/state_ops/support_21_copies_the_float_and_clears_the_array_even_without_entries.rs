use engine_core::prelude::*;
const ARRAY_REMOVE_ALL: u32 = 0x00ca_4b20;
const ARRAY_SET_AT: u32 = 0x00ca_49a0;
const ARRAY_SET_SIZE: u32 = 0x00ca_47f0;
const COPY_VECTOR_IN: u32 = 0x004b_4db0;
// Typed from 00ca4d20
pub fn copies_the_float_and_clears_the_array_even_without_entries(
    e: &mut Engine,
    this: u32,
    out: u32,
) {
    let array = out + 8;
    let length = x87_quiet_bits(e.mem.u32(this + 0x90));
    e.mem.set_u32(out + 4, length);
    e.call(ARRAY_REMOVE_ALL, &args![array]);
    e.call(COPY_VECTOR_IN, &args![out + 0x20, this + 0x80]);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this + 0xa0) {
        let entry = e.mem.u32(this + 0x98).wrapping_add(index.wrapping_mul(8));
        let size = e.mem.u32(array + 0xc);
        if size >= e.mem.u32(array + 8) {
            let step = e.mem.u32(array + 0x14);
            e.call(ARRAY_SET_SIZE, &args![array, step.wrapping_add(size)]);
        }
        e.call(ARRAY_SET_AT, &args![array, size, entry]);
        index += 1;
    }
}
