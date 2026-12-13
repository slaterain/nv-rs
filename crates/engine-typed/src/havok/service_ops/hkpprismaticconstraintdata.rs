use super::store_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const DEFAULT_LOWER_LIMIT: u32 = 0x0104_e148;
const DEFAULT_UPPER_LIMIT: u32 = 0x0104_da48;
const MOTOR: u32 = 0xac;
const PRISMATIC_VTABLE: u32 = 0x010d_0b3c;

// Typed from 00d4fe80
pub fn prismatic_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let data = this.addr();
    e.mem.set_u16(data + 6, 1);
    e.mem.set_u32(data + 8, 0);
    e.mem.set_u32(data, PRISMATIC_VTABLE);
    typed_call!(FAMILY,0x00d4_ff60, crate::havok::dispatch_ops::hkpprismaticconstraintdata::atoms_initialiser_sets_the_type_words_and_flags(e, Ptr::<()>::new(data + 0x10)))
        .cast::<()>();
    for offset in [0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90] {
        store_vec(e, data + offset, [0.0; 4]);
    }
    for offset in [0x20, 0x34, 0x48, 0x60, 0x74, 0x88] {
        e.mem.set_f32(data + offset, 1.0);
    }
    e.mem.set_u8(data + 0xc6, 0);
    let lower = x87_quiet_bits(e.mem.u32(DEFAULT_LOWER_LIMIT));
    e.mem.set_u32(data + 0xc8, lower);
    e.mem.set_u8(data + 0xb3, 0);
    let upper = x87_quiet_bits(e.mem.u32(DEFAULT_UPPER_LIMIT));
    e.mem.set_u32(data + 0xcc, upper);
    e.mem.set_f32(data + 0xb4, 0.0);
    e.mem.set_u8(data + 0xa2, 0);
    e.mem.set_f32(data + 0xa8, 0.0);
    e.mem.set_u32(data + MOTOR, 0);
    e.mem.set_u8(data + 0xa3, 0);
    e.mem.set_u8(data + 0xba, 0);
    e.mem.set_u16(data + 0xa4, 0x40);
    e.mem.set_u16(data + 0xa6, 0x44);
    e.mem.set_u8(data + 0xbb, 3);
    e.mem.set_u8(data + 0xbe, 1);
    e.mem.set_u8(data + 0xc2, 2);
    this
}
