use engine_core::prelude::*;
const PREPARE_ROWS: u32 = 0x00d6_f2b0;
// Typed from 00d50bd0
pub fn build_jacobian(e: &mut Engine, this: Ptr, info: Ptr, extra: u32) {
    let table = e.mem.u32(info.addr() + 0x64);
    e.call(PREPARE_ROWS, &args![info, extra, table, 8u32]);
    e.call(
        0x00d5_0640,
        &args![this, Ptr::<()>::new(this.addr() + 0x18), info, extra],
    );
}
