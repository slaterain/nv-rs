use engine_core::prelude::*;
const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
// Typed from 00deef40
pub fn pulley_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    e.call(
        GET_CONSTRAINT_INFO_UTIL,
        &args![this.addr() + 0x10, 0x70u32, info],
    );
}
