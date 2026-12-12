use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COUNT_MOTOR_ACTION: u32 = 0x0126_85b8;
const UNARY_DESTRUCT: u32 = 0x00c8_6720;
const VTABLE_MOTOR_ACTION: u32 = 0x010c_9634;
const COPY_VECTOR: u32 = 0x004b_4db0;
const DEFAULT_VECTOR: u32 = 0x0126_7e30;
const UNARY_COPY_CINFO: u32 = 0x00c8_67d0;
fn havok_action(e: &Engine, this: Ptr) -> u32 {
    if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    }
}
// Typed from 00cc3270
pub fn bhk_motor_action_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_MOTOR_ACTION);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(COUNT_MOTOR_ACTION);
    e.mem.set_u32(COUNT_MOTOR_ACTION, count.wrapping_sub(1));
    e.call(UNARY_DESTRUCT, &args![this]);
}

// Typed from 00cc3320
pub fn copies_the_vector_and_the_two_floats(e: &mut Engine, this: Ptr, info: u32) {
    e.call(UNARY_COPY_CINFO, &args![this, info]);
    e.mem.set_u8(info + 0x28, 1);
    let havok = havok_action(e, this);
    let vector = if havok != 0 {
        havok + 0x20
    } else {
        DEFAULT_VECTOR
    };
    e.call(COPY_VECTOR, &args![info + 0x10, vector]);
    let gain = if havok != 0 {
        x87_quiet_bits(e.mem.u32(havok + 0x34))
    } else {
        0
    };
    e.mem.set_u32(info + 0x24, gain);
    let spin = if havok != 0 {
        x87_quiet_bits(e.mem.u32(havok + 0x30))
    } else {
        0
    };
    e.mem.set_u32(info + 0x20, spin);
}
