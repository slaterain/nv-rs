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
                typed_call!(
                    FAMILY,
                    0x00c9_d190,
                    finish_sphere_motion(e, Ptr::new(motion), other)
                );
            }
            3 => {
                typed_call!(
                    FAMILY,
                    0x00c9_d1c0,
                    finish_box_motion(e, Ptr::new(motion), other)
                );
            }
            4 => {
                typed_call!(
                    FAMILY,
                    0x00c9_d100,
                    finish_keyframed_motion(e, Ptr::new(motion), other)
                );
            }
            5 => {
                typed_call!(
                    FAMILY,
                    0x00c9_d130,
                    finish_fixed_motion(e, Ptr::new(motion), other)
                );
            }
            6 => {
                typed_call!(
                    FAMILY,
                    0x00c9_d1f0,
                    finish_thin_box_motion(e, Ptr::new(motion), other)
                );
            }
            7 => {
                typed_call!(
                    FAMILY,
                    0x00c9_d220,
                    finish_character_motion(e, Ptr::new(motion), other)
                );
            }
            _ => {}
        }
    }
    this
}

fn finish_motion(e: &mut Engine, motion: Ptr, flag: u32, vtable: u32) {
    e.mem.set_u32(motion.addr(), MOTION_VTABLE);
    if flag != 0 {
        e.mem.set_u16(motion.addr().wrapping_add(0x11e), 0x3f80);
    }
    e.mem.set_u32(motion.addr(), vtable);
}
// Typed from 00c9d100
pub fn finish_keyframed_motion(e: &mut Engine, motion: Ptr, flag: u32) {
    finish_motion(e, motion, flag, 0x010c_6bec);
}
// Typed from 00c9d130
pub fn finish_fixed_motion(e: &mut Engine, motion: Ptr, flag: u32) {
    finish_motion(e, motion, flag, 0x010c_6cdc);
}
// Typed from 00c9d190
pub fn finish_sphere_motion(e: &mut Engine, motion: Ptr, flag: u32) {
    finish_motion(e, motion, flag, 0x010c_6d54);
}
// Typed from 00c9d1c0
pub fn finish_box_motion(e: &mut Engine, motion: Ptr, flag: u32) {
    finish_motion(e, motion, flag, 0x010c_6dc4);
}
// Typed from 00c9d1f0
pub fn finish_thin_box_motion(e: &mut Engine, motion: Ptr, flag: u32) {
    finish_motion(e, motion, flag, 0x010c_6e34);
}
// Typed from 00c9d220
pub fn finish_character_motion(e: &mut Engine, motion: Ptr, flag: u32) {
    finish_motion(e, motion, flag, 0x010c_6ea4);
}
