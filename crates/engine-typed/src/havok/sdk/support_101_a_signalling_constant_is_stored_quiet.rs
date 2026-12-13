use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FIRST_CONSTANT: u32 = 0x0101_622c;
const SECOND_CONSTANT: u32 = 0x0101_6264;
const THIRD_CONSTANT: u32 = 0x0101_6248;
// Typed from 00de4470
pub fn a_signalling_constant_is_stored_quiet(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    typed_call!(
        FAMILY,
        0x00e1_0a00,
        crate::havok::records::clear_pointer(e, Ptr::new(me.wrapping_add(0xc0)))
    );
    let first = x87_quiet_bits(e.mem.u32(FIRST_CONSTANT));
    e.mem.set_u32(me.wrapping_add(8), first);
    e.mem.set_u32(me.wrapping_add(0x18), 0x18);
    let second = x87_quiet_bits(e.mem.u32(SECOND_CONSTANT));
    e.mem.set_u32(me.wrapping_add(4), second);
    e.mem.set_f32(me, 1.0);
    e.mem.set_f32(me.wrapping_add(0xc), 1.0);
    let third = x87_quiet_bits(e.mem.u32(THIRD_CONSTANT));
    e.mem.set_u32(me.wrapping_add(0x10), third);
    e.mem.set_u32(me.wrapping_add(0x14), first);
    e.mem.set_f32(me.wrapping_add(0x1c), 1.0);
    this
}
