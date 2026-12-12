use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BINARY_DESTRUCT: u32 = 0x00c8_a720;
const COUNT_SPRING_ACTION: u32 = 0x0126_85ac;
const VTABLE_SPRING_ACTION: u32 = 0x010c_955c;
const COPY_VECTOR: u32 = 0x004b_4db0;
const DEFAULT_FLOATS: [u32; 2] = [0x0101_3974, 0x0101_e2bc];
// Typed from 00cc2ac0
pub fn bhk_spring_action_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_SPRING_ACTION);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(COUNT_SPRING_ACTION);
    e.mem.set_u32(COUNT_SPRING_ACTION, count.wrapping_sub(1));
    e.call(BINARY_DESTRUCT, &args![this]);
}

// Typed from 00cc2b60
pub fn copies_the_havok_floats_vectors_and_flags_when_there_is_an_action(
    e: &mut Engine,
    this: Ptr,
    info: u32,
) {
    typed_call!(FAMILY,0x00c8_a800, crate::havok::object_ops::support_21_copies_the_two_words_of_the_inner_object::copies_the_two_words_of_the_inner_object(e, this.addr(), info));
    if this.addr() == 0 {
        return;
    }
    let havok = e.mem.u32(this.addr() + 8);
    if havok == 0 {
        return;
    }
    for (from, to) in [(0x50, 0x30), (0x54, 0x34), (0x58, 0x38)] {
        let bits = x87_quiet_bits(e.mem.u32(havok + from));
        e.mem.set_u32(info + to, bits);
    }
    e.call(COPY_VECTOR, &args![info + 0x10, havok + 0x30]);
    e.call(COPY_VECTOR, &args![info + 0x20, havok + 0x40]);
    let first = e.mem.u8(havok + 0x5c);
    e.mem.set_u8(info + 0x3c, first);
    let second = e.mem.u8(havok + 0x5d);
    e.mem.set_u8(info + 0x3d, second);
}

// Typed from 00cc2f40
pub fn writes_the_default_cinfo(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    for offset in [0, 4, 8, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c] {
        e.mem.set_u32(me + offset, 0);
    }
    e.mem.set_f32(me + 0x30, 1.0);
    for (offset, global) in [(0x34, DEFAULT_FLOATS[0]), (0x38, DEFAULT_FLOATS[1])] {
        let bits = x87_quiet_bits(e.mem.u32(global));
        e.mem.set_u32(me + offset, bits);
    }
    e.mem.set_u8(me + 0x3c, 1);
    e.mem.set_u8(me + 0x3d, 1);
    this
}
