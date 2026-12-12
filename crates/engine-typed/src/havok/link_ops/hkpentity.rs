use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_MOTION: u32 = 0xe0;
const ENTITY_MOTION_TYPE: u32 = 0xe8;
const ENTITY_VTABLE: u32 = 0x010c_6f7c;
const MAX_SIZE_MOTION_VTABLE: u32 = 0x010c_6c64;
const MOTION_VTABLE: u32 = 0x010c_59f4;
// Typed from 00c9ce00
pub fn second_constructor_without_an_argument_keeps_the_max_size_vtable(
    e: &mut Engine,
    this: Ptr,
    other: u32,
) -> Ptr {
    let me = this.addr();
    typed_call!(FAMILY,0x00cd_2c50, crate::havok::dispatch_ops::hkpworldobject::finish_constructor_resets_the_collidable_only_with_the_flag(e, Ptr::new(me), other));
    e.mem.set_u32(me, ENTITY_VTABLE);
    e.mem.set_u16(me + 0xb0, 0);
    e.mem.set_u32(me + 0xac, 0);
    e.mem.set_u16(me + 0xb2, 0x8000);
    e.mem.set_u32(me + 0xbc, 0x8000_0000);
    e.mem.set_u32(me + 0xb4, 0);
    e.mem.set_u32(me + 0xb8, 0);
    e.mem.set_u32(me + 0xc8, 0x8000_0000);
    let motion = me.wrapping_add(ENTITY_MOTION);
    e.mem.set_u32(me + 0xc0, 0);
    e.mem.set_u32(me + 0xc4, 0);
    e.mem.set_u32(motion, MOTION_VTABLE);
    if other != 0 {
        e.mem.set_u16(motion.wrapping_add(0x11e), 0x3f80);
    }
    e.mem.set_u32(motion, MAX_SIZE_MOTION_VTABLE);
    e.mem.set_u16(me + 0x204, 0);
    e.mem.set_u16(me + 0x206, 0x8000);
    e.mem.set_u32(me + 0x200, 0);
    e.mem.set_u16(me + 0x20c, 0);
    e.mem.set_u32(me + 0x208, 0);
    e.mem.set_u16(me + 0x20e, 0x8000);
    if other != 0 && motion != 0 {
        match e.mem.u8(me + ENTITY_MOTION_TYPE) {
            2 => {
                e.call(0x00c9_d190, &args![motion, other]);
            }
            3 => {
                e.call(0x00c9_d1c0, &args![motion, other]);
            }
            4 => {
                e.call(0x00c9_d100, &args![motion, other]);
            }
            5 => {
                e.call(0x00c9_d130, &args![motion, other]);
            }
            6 => {
                e.call(0x00c9_d1f0, &args![motion, other]);
            }
            7 => {
                e.call(0x00c9_d220, &args![motion, other]);
            }
            _ => {}
        }
    }
    this
}
