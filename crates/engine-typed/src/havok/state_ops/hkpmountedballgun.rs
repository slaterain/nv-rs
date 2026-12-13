use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MOUNTED_BALL_GUN_NAME: u32 = 0x010e_c028;
const MOUNTED_BALL_GUN_VTABLE: u32 = 0x010e_c004;
const MUZZLE_VECTOR: u32 = 0x60;
const STRING_ASSIGN: u32 = 0x00cb_0c10;
const VECTOR_FIRST_CONSTANT: u32 = 0x0101_1d78;
const VECTOR_SECOND_CONSTANT: u32 = 0x0101_6410;
// Typed from 00e45150
pub fn hkp_mounted_ball_gun_hkp_mounted_ball_gun(
    e: &mut Engine,
    this: Ptr,
    max_bullets: u32,
) -> Ptr {
    let gun = this.addr();
    typed_call!(
        FAMILY,
        0x00e4_6f90,
        crate::havok::object_ops::hkpballgun::hkp_ball_gun_construct(e, this, max_bullets)
    );
    e.mem.set_u32(gun, MOUNTED_BALL_GUN_VTABLE);
    e.mem.set_u8(gun + 8, 4);
    e.call(STRING_ASSIGN, &args![gun + 0xc, MOUNTED_BALL_GUN_NAME]);
    let zero = e.mem.u32(VECTOR_FIRST_CONSTANT);
    let hundred = e.mem.u32(VECTOR_SECOND_CONSTANT);
    e.mem.set_u32(gun + MUZZLE_VECTOR, zero);
    e.mem.set_u32(gun + MUZZLE_VECTOR + 4, hundred);
    e.mem.set_u32(gun + MUZZLE_VECTOR + 8, zero);
    e.mem.set_u32(gun + MUZZLE_VECTOR + 12, zero);
    this
}
