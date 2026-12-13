use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x010c_b76c;
const MOTOR_VTABLE: u32 = 0x010c_b780;
const SPRING_DAMPER_MOTOR_VTABLE: u32 = 0x010d_3838;
// Typed from 00d862a0
pub fn hkp_spring_damper_constraint_motor_clone(e: &mut Engine, this: Ptr) -> Ptr {
    let from = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let copy = e.vcall(allocator, 4, &args![0x1cu32]).u32();
    e.mem.set_u32(copy, BASE_VTABLE);
    e.mem.set_u16(copy + 4, 0x1c);
    e.mem.set_u16(copy + 6, 1);
    let flag = e.mem.u8(from + 8);
    e.mem.set_u32(copy, MOTOR_VTABLE);
    e.mem.set_u8(copy + 8, flag);
    let first = x87_quiet_bits(e.mem.u32(from + 0xc));
    e.mem.set_u32(copy + 0xc, first);
    let second = x87_quiet_bits(e.mem.u32(from + 0x10));
    e.mem.set_u32(copy, SPRING_DAMPER_MOTOR_VTABLE);
    e.mem.set_u32(copy + 0x10, second);
    for offset in [0x14, 0x18] {
        let bits = x87_quiet_bits(e.mem.u32(from + offset));
        e.mem.set_u32(copy + offset, bits);
    }
    Ptr::new(copy)
}
