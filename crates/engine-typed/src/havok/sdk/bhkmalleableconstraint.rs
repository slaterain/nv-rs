use engine_core::prelude::*;
const MAX_LINEAR_IMPULSE: u32 = 0x0104_da48;
const VTABLE_CINFO: u32 = 0x010c_8288;
// Typed from 00ca98e0
pub fn answers_the_float_global_quieted(e: &mut Engine) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(MAX_LINEAR_IMPULSE)))
}

// Typed from 00ca9a80
pub fn initialises_the_cinfo(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 4, 0);
    e.mem.set_u32(me + 8, 1);
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me, VTABLE_CINFO);
    this
}
