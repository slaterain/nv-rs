use engine_core::prelude::*;

// Typed from 00deef90
pub fn pulley_is_valid(e: &mut Engine, this: Ptr, valid: u32) -> u32 {
    let data = this.addr();
    let above_zero = |e: &Engine, offset: u32| 0.0 < f64::from(x87_quiet(e.mem.f32(data + offset)));
    let ok = above_zero(e, 0x70) && above_zero(e, 0x74);
    e.mem.set_u8(valid, u8::from(ok));
    valid
}
