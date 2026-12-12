use engine_core::prelude::*;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
// Typed from 00e3f370
pub fn the_clear_destroys_value_then_name_of_each_variable(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let count = e.mem.i32(base + 0xc);
    let mut variable = e.mem.u32(base + 8);
    let mut left = count;
    while left > 0 {
        e.call(STRING_PTR_DESTRUCT, &args![variable.wrapping_add(4)]);
        e.call(STRING_PTR_DESTRUCT, &args![variable]);
        variable = variable.wrapping_add(8);
        left -= 1;
    }
    e.mem.set_u32(base + 0xc, 0);
}
