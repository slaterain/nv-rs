use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x0102_e388;
// Typed from 00cf6f90
pub fn initialiser_fills_the_pointer_table_and_the_tables(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let inner = base.wrapping_add(0x100);
    e.mem.set_u16(inner + 6, 1);
    e.mem.set_u32(inner + 8, 0x010c_63bc);
    e.mem.set_u32(inner, 0x010c_c4e0);
    e.mem.set_u32(inner + 8, 0x010c_c4d0);
    let target = if inner != 0 {
        base.wrapping_add(0x108)
    } else {
        0
    };
    for word in 0..64 {
        e.mem.set_u32(base + 4 * word, target);
    }
    this
}

// Typed from 00cf7060
pub fn initialiser_fills_the_pointer_table_and_the_tables_ov2(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + 0x108, 0x010c_63bc);
    e.mem.set_u32(this.addr() + 0x100, BASE_VTABLE);
}
