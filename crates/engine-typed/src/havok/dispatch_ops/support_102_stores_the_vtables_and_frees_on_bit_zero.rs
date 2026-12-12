use engine_core::prelude::*;
const FREE: u32 = 0x0040_1030;
const PRIMARY_VTABLE: u32 = 0x010c_3bb8;
const TERTIARY_VTABLE: u32 = 0x010c_cf8c;
const SECONDARY_VTABLE: u32 = 0x010c_cfac;
// Typed from 00df6dd0
pub fn stores_the_vtables_and_frees_on_bit_zero(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = this.addr();
    e.mem.set_u32(base + 8, TERTIARY_VTABLE);
    e.mem.set_u32(base + 4, SECONDARY_VTABLE);
    e.mem.set_u32(base, PRIMARY_VTABLE);
    if flags & 1 != 0 {
        e.call(FREE, &args![base]);
    }
    base
}
