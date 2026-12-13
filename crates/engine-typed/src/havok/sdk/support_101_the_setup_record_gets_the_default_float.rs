use engine_core::prelude::*;
const SETUP_DEFAULT: u32 = 0x0101_7d00;
const CONVEX_RADIUS_BUILDER_VTABLE: u32 = 0x010d_8214;
// Typed from 00de3050
pub fn the_setup_record_gets_the_default_float(e: &mut Engine, this: Ptr) -> Ptr {
    let value = x87_quiet_bits(e.mem.u32(SETUP_DEFAULT));
    e.mem.set_u32(this.addr(), value);
    this
}

// Typed from 00de3060
pub fn the_builder_constructor_stores_the_vtable_and_the_setup_word(
    e: &mut Engine,
    this: Ptr,
    setup: Ptr,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me.wrapping_add(6), 1);
    e.mem.set_u32(me, CONVEX_RADIUS_BUILDER_VTABLE);
    let first = e.mem.u32(setup.addr());
    e.mem.set_u32(me.wrapping_add(8), first);
    e.mem.set_u32(me.wrapping_add(0xc), 0);
    this
}
