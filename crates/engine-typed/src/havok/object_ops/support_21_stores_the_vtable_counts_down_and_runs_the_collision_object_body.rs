use engine_core::prelude::*;
const COLLISION_OBJECT_DESTRUCTOR_BODY: u32 = 0x00c6_c290;
const OBJECT_COUNT: u32 = 0x0126_7e60;
const VTABLE: u32 = 0x010c_53dc;
// Typed from 00c81550
pub fn stores_the_vtable_counts_down_and_runs_the_collision_object_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    e.call(COLLISION_OBJECT_DESTRUCTOR_BODY, &args![this]);
}
