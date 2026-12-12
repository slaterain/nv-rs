use engine_core::prelude::*;
const MESH_PROBLEM_FLAG: u32 = 0x100;
// Typed from 00e114f0
pub fn check_problem_flag(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
    e.mem.set_u8(this.addr() + MESH_PROBLEM_FLAG, 1);
}

// Typed from 00e11500
pub fn check_problem_flag_ov2(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) {
    e.mem.set_u8(this.addr() + MESH_PROBLEM_FLAG, 1);
}

// Typed from 00e11510
pub fn check_problem_flag_ov3(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) {
    e.mem.set_u8(this.addr() + MESH_PROBLEM_FLAG, 1);
}

// Typed from 00e11520
pub fn check_problem_flag_ov4(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) {
    e.mem.set_u8(this.addr() + MESH_PROBLEM_FLAG, 1);
}
