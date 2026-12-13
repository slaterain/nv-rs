use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MOTION_STATE: u32 = 0x10;
const MOTION_VTABLE: u32 = 0x010c_59f4;
fn truncate_to_i32(value: f32) -> i32 {
    let truncated = f64::from(value).trunc();
    if value.is_nan() || !(-2147483648.0..2147483648.0).contains(&truncated) {
        i32::MIN
    } else {
        engine_core::x87::fistp_chop(truncated)
    }
}
// Typed from 00c86530
pub fn construct(e: &mut Engine, this: Ptr, first: Ptr, second: u32, use_class: u8) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base, MOTION_VTABLE);
    for offset in (0..0x20).step_by(4) {
        e.mem.set_u32(base + 0xd0 + offset, 0);
    }
    typed_call!(FAMILY,0x00cf_2410, crate::havok::sdk::support_90_the_record_takes_the_vector_the_unit_float_and_a_zero_vector::the_record_takes_the_vector_the_unit_float_and_a_zero_vector(e, Ptr::new(base + MOTION_STATE), first, Ptr::new(second)));
    e.mem.set_f32(base + 0xb4, 0.0);
    e.mem.set_f32(base + 0xb8, 0.0);
    e.mem.set_u8(base + 8, 0);
    if use_class == 0 {
        e.mem.set_u8(base + 9, 0xff);
    } else {
        let truncated = truncate_to_i32(e.mem.f32(first.addr()));
        e.mem.set_u8(base + 9, truncated.to_le_bytes()[0] & 0xf);
    }
    e.mem.set_u16(base + 0xa, 0);
    e.mem.set_u16(base + 0xc, 0);
    for offset in (0..0x20).step_by(4) {
        e.mem.set_u32(base + 0xf0 + offset, 0);
    }
    e.mem.set_u32(base + 0x110, 0);
    e.mem.set_u32(base + 0x114, 0);
    e.mem.set_u16(base + 0x11e, 0x3f80);
    this
}
