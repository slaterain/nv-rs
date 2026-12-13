use engine_core::prelude::*;
const NOT_OWNED: u32 = 0x8000_0000;
const SETUP: u32 = 0x00cd_b150;
// Typed from 00cdb2f0
pub fn initialises_four_empty_arrays_and_runs_the_setup(
    e: &mut Engine,
    this: Ptr,
    arg_0: u32,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, arg_1);
    for array in [0x4, 0x10, 0x1c, 0x2c] {
        e.mem.set_u32(base + array, 0);
        e.mem.set_u32(base + array + 4, 0);
        e.mem.set_u32(base + array + 8, NOT_OWNED);
    }
    e.with_stack(12, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, arg_2);
        e.mem.set_u32(array + 4, arg_3);
        e.mem.set_u32(array + 8, arg_3 | NOT_OWNED);
        e.call(SETUP, &args![this, arg_0, arg_1, array]);
    });
    this
}
