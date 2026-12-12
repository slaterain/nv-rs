use engine_core::prelude::*;
const ORIENTATION_TYPE: u32 = 0x20;
const PATH: u32 = 0x18;
// Typed from 00dee840
pub fn point_to_path_is_valid(e: &mut Engine, this: Ptr, valid: u32) -> u32 {
    let data = this.addr();
    let ok = e.mem.u32(data + PATH) != 0 && e.mem.u8(data + ORIENTATION_TYPE) != 0;
    e.mem.set_u8(valid, u8::from(ok));
    valid
}
