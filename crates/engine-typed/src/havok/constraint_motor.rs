//! `hkpCallbackConstraintMotor`: the copy constructor of the 0x28-byte motor and its `clone`,
//! which allocates the copy from the memory router's allocator and builds it.

use super::agents;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The vtable the copy constructor leaves in the new motor, and the two base-class vtables it
/// stores on the way.
const MOTOR_VTABLE: u32 = 0x010e_83b4;
const BASE_VTABLE: u32 = 0x010c_b76c;
const MOTOR_BASE_VTABLE: u32 = 0x010c_b780;

// Typed from 00e483d0
/// `hkpCallbackConstraintMotor::clone` (engine map; fastcall, `this` the motor to copy):
/// allocates 0x28 bytes from the memory router's allocator (slot 4), stores the size 0x28 as a
/// `u16` at `+4` and builds the copy there with the copy constructor. Returns the new motor.
pub fn clone_motor(e: &mut Engine, this: Ptr) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x28u32]).u32();
    e.mem.set_u16(block + 4, 0x28);
    typed_call!(
        FAMILY,
        0x00e4_8400,
        copy_constructor(e, Ptr::new(block), this)
    )
}

// Typed from 00e48400
/// The copy constructor (no engine-map name; thiscall, `this` the new motor, one stack word,
/// the motor to copy). Stores the vtables `010cb76c`, `010cb780` and finally `010e83b4`, the
/// `u16` 1 at `+6`, the byte at `+8`, the floats at `+0xC` and `+0x10` (through the x87 stack,
/// so signalling NaNs are quieted) and the words `+0x14` to `+0x24`. Returns `this`.
pub fn copy_constructor(e: &mut Engine, this: Ptr, source: Ptr) -> u32 {
    let (this, source) = (this.addr(), source.addr());
    e.mem.set_u32(this, BASE_VTABLE);
    e.mem.set_u16(this + 6, 1);
    let flag = e.mem.u8(source + 8);
    e.mem.set_u32(this, MOTOR_BASE_VTABLE);
    e.mem.set_u8(this + 8, flag);
    let first = x87_quiet_bits(e.mem.u32(source + 0xc));
    e.mem.set_u32(this + 0xc, first);
    let second = x87_quiet_bits(e.mem.u32(source + 0x10));
    e.mem.set_u32(this, MOTOR_VTABLE);
    e.mem.set_u32(this + 0x10, second);
    for offset in [0x14, 0x18, 0x1c, 0x20, 0x24] {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(this + offset, word);
    }
    this
}
