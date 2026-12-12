use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x0102_e388;
const PATH: u32 = 0x18;
const POINT_TO_PATH_VTABLE: u32 = 0x010d_a004;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00dee7d0
pub fn point_to_path_destruct(e: &mut Engine, this: Ptr) {
    let data = this.addr();
    let path = e.mem.u32(data + PATH);
    e.mem.set_u32(data, POINT_TO_PATH_VTABLE);
    if path != 0 {
        e.call(REMOVE_REFERENCE, &args![path]);
    }
    e.mem.set_u32(data, BASE_VTABLE);
}
