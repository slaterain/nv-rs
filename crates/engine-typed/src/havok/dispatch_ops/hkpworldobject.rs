use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const WORLD_OBJECT_VTABLE: u32 = 0x010c_6f64;
// Typed from 00cd29f0
pub fn set_shape_answers_one_and_the_word_accessors_use_the_user_data_slot(
    e: &mut Engine,
    this: Ptr,
    value: u32,
) {
    e.mem.set_u32(this.addr() + 0x88, value);
}

// Typed from 00cd2c50
pub fn finish_constructor_resets_the_collidable_only_with_the_flag(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, WORLD_OBJECT_VTABLE);
    let part = me + 0x10;
    if flag != 0 {
        e.mem.set_u16(part + 0x40, 0);
        e.mem.set_u16(part + 0x42, 0);
        e.mem.set_u32(part + 0x44, 0);
        e.mem.set_u32(part + 0x48, 0);
        e.mem.set_u32(part + 0x20, 1);
        e.mem.set_u32(part + 0x30, 0);
        // `DL = BL - AL` where `AL` is the low byte of `part + 0x14`: the byte is -0x14.
        e.mem.set_u8(part + 0x19, 0xec);
    }
    e.mem.set_u32(part + 0x50, 0);
    e.mem.set_u32(part + 0x54, 0);
    e.mem.set_u32(part + 0x58, 0x8000_0000);
    e.mem.set_u32(me + 0x6c, 0xffff_fff1);
    e.mem.set_u16(me + 0x70, 0x8000);
    typed_call!(
        FAMILY,
        0x00cb_0a70,
        crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
            e,
            Ptr::new(me + 0x74),
            flag
        )
    );
    if flag != 0 {
        // `CL = AL - BL` with `AL` the low byte of `this` and `BL` that of `this + 0x10`: -0x10.
        e.mem.set_u8(part + 0x10, 0xf0);
    }
    this
}
