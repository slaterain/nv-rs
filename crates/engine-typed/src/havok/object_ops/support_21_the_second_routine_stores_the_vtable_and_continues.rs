use engine_core::prelude::*;
const BASE_DESTRUCT: u32 = 0x0062_d4b0;
const COLLECTOR_VTABLE: u32 = 0x0108_4e54;
// Typed from 00cb9900
pub fn the_second_routine_stores_the_vtable_and_continues(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, COLLECTOR_VTABLE);
    e.call(BASE_DESTRUCT, &args![this]);
}
