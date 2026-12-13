use engine_core::prelude::*;
const OBJECT_VTABLE: u32 = 0x0102_f0ec;
// Typed from 00c90e00
pub fn flag_turns_a_zero_float_into_one(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, OBJECT_VTABLE);
    if flag != 0 {
        let value = x87_load32(e.mem.u32(base + 0x24));
        let zero: f64 = e.global(0x0101_2060);
        if value == zero {
            e.mem.set_u32(base + 0x24, 0x3f80_0000);
        }
    }
    this
}
