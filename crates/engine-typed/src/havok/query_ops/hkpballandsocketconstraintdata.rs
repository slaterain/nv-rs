use engine_core::prelude::*;
const UNLIMITED_IMPULSE: u32 = 0x0104_e138;
// Typed from 00d54230
pub fn hkp_ball_and_socket_constraint_data_get_runtime_info(
    e: &mut Engine,
    this: Ptr,
    flag: u8,
    info: Ptr,
) {
    let unlimited =
        flag == 0 && f64::from(e.mem.f32(this.addr() + 0x44)) == e.mem.f64(UNLIMITED_IMPULSE);
    let (size, count) = if unlimited { (0, 0) } else { (0x18, 3) };
    e.mem.set_u32(info.addr() + 4, count);
    e.mem.set_u32(info.addr(), size);
}
