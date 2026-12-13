use engine_core::prelude::*;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const MOTOR: u32 = 0xac;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
// Typed from 00d4f850
pub fn prismatic_set_motor(e: &mut Engine, this: Ptr, motor: Ptr) {
    let data = this.addr();
    if motor.addr() != 0 {
        e.call(ADD_REFERENCE, &args![motor]);
    }
    let old = e.mem.u32(data + MOTOR);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.mem.set_u32(data + MOTOR, motor.addr());
}

// Typed from 00d4f880
pub fn prismatic_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    e.call(
        GET_CONSTRAINT_INFO_UTIL,
        &args![this.addr() + 0x10, 0xc0u32, info],
    );
}
