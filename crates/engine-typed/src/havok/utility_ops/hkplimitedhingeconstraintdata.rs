use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const VTABLE: u32 = 0x010c_89e4;
// Typed from 00cb8b40
pub fn the_destructor_body_releases_the_motor_and_ends_as_the(e: &mut Engine, this: Ptr) {
    let motor = e.mem.u32(this.addr() + 0xb0);
    e.mem.set_u32(this.addr(), VTABLE);
    if motor != 0 {
        e.call(REMOVE_REFERENCE, &args![motor]);
    }
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}
