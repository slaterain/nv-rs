//! Havok type information, construction and cleanup. Numbered variants preserve
//! distinct registry entries where the class is unknown.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dff0b0
pub fn hkp_serialized_display_marker_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff0d0
pub fn hkp_serialized_display_marker_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_676c);
    }
}

// Typed from 00dff0e0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_676c.
pub fn static_vtable_ov13(_e: &mut Engine) -> u32 {
    0x010e_676c
}

// Typed from 00dff0f0
/// No name in the engine map: when `object` is not null, writes the vtable word `010cc2fc`, runs
/// `00cb0a70` (an `hkStringPtr` function, `this` = `object + 0x14`, one stack word `extra`) and
/// writes the vtable word `010e6834`. The function takes two stack words and pops none (`RET`),
/// and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_and_fields_ov2(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![object.addr() + 0x14, extra]);
        e.mem.set_u32(object.addr(), 0x010e_6834);
    }
}

// Typed from 00dff120
pub fn hkp_reorient_action_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff130
/// No name in the engine map (class unconfirmed): in a 0x50-byte frame stores the vtable word 0x010c_c2fc at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x14 (argument 0) and
/// returns the constant 0x010e_6834 (the stored word is not read back). Nothing is destroyed.
pub fn read_vtable_from_80_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x50, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        0x010e_6834
    })
}

// Typed from 00dff170
pub fn hkp_projectile_gun_finish_loaded_object(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00e4_5010, &args![object.addr(), finishing]);
    }
}

// Typed from 00dff190
pub fn hkp_projectile_gun_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff1a0
pub fn read_vtable_from_64_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x40, |e, buffer| {
        e.call(0x00e4_5010, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dff1d0
pub fn hkp_physics_system_with_contacts_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff1f0
/// No name in the engine map: when `object` is not null, writes the vtable word `010cce28`, runs
/// `00cb0a70` (an `hkStringPtr` function, `this` = `object + 0x38`, one stack word `extra`) and
/// writes the vtable word `010d07f4`. The function takes two stack words and pops none (`RET`),
/// and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_and_fields_ov3(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_ce28);
        e.call(0x00cb_0a70, &args![object.addr() + 0x38, extra]);
        e.mem.set_u32(object.addr(), 0x010d_07f4);
    }
}

// Typed from 00dff220
/// No name in the engine map (class unconfirmed): in a 0x50-byte frame stores the vtable word 0x010c_ce28 at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x38 (argument 0) and
/// returns the constant 0x010d_07f4 (the stored word is not read back). Nothing is destroyed.
pub fn read_vtable_from_80_byte_object_ov2(e: &mut Engine) -> u32 {
    e.with_stack(0x50, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010c_ce28);
        e.call(0x00cb_0a70, &args![base + 0x38, 0u32]);
        0x010d_07f4
    })
}

// Typed from 00dff250
pub fn hkp_mouse_spring_action_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff270
/// No name in the engine map: when `object` is not null, writes the vtable word `010cc2fc`, runs
/// `00cb0a70` (an `hkStringPtr` function, `this` = `object + 0x14`, one stack word `extra`),
/// writes the vtable word `010c8e94` and empties the `hkArray`-shaped triple at `+0x54` (data 0,
/// size 0, capacity and flags `0x80000000`). The function takes two stack words and pops none
/// (`RET`), and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_and_fields_ov4(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        let base = object.addr();
        e.mem.set_u32(base, 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![base + 0x14, extra]);
        e.mem.set_u32(base, 0x010c_8e94);
        e.mem.set_u32(base + 0x54, 0);
        e.mem.set_u32(base + 0x58, 0);
        e.mem.set_u32(base + 0x5c, 0x8000_0000);
    }
}

// Typed from 00dff2b0
/// No name in the engine map (class unconfirmed): in a 0x60-byte frame stores the vtable word 0x010c_c2fc at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x14 (argument 0) and
/// returns the constant 0x010c_8e94 (the stored word is not read back). Nothing is destroyed.
pub fn read_vtable_from_96_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x60, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        0x010c_8e94
    })
}

// Typed from 00dff2e0
pub fn hkp_mounted_ball_gun_finish_loaded_object(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00e4_5120, &args![object.addr(), finishing]);
    }
}

// Typed from 00dff300
pub fn hkp_mounted_ball_gun_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff310
pub fn read_vtable_from_112_byte_object_ov4(e: &mut Engine) -> u32 {
    e.with_stack(0x70, |e, buffer| {
        e.call(0x00e4_5120, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dff340
/// No name in the engine map: when `object` is not null, writes the vtable word `010cc2fc`, runs
/// `00cb0a70` (an `hkStringPtr` function, `this` = `object + 0x14`, one stack word `extra`) and
/// writes the vtable word `010d0944`. The function takes two stack words and pops none (`RET`),
/// and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_and_fields_ov5(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![object.addr() + 0x14, extra]);
        e.mem.set_u32(object.addr(), 0x010d_0944);
    }
}

// Typed from 00dff370
pub fn hkp_motor_action_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff380
/// No name in the engine map (class unconfirmed): in a 0x40-byte frame stores the vtable word 0x010c_c2fc at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x14 (argument 0) and
/// returns the constant 0x010d_0944 (the stored word is not read back). Nothing is destroyed.
pub fn read_vtable_from_64_byte_object_ov2(e: &mut Engine) -> u32 {
    e.with_stack(0x40, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        0x010d_0944
    })
}

// Typed from 00dff3c0
pub fn hkp_group_collision_filter_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff3e0
pub fn hkp_group_collision_filter_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    let me = object.addr();
    if me != 0 {
        e.mem.set_u32(me + 0x8, 0x010c_3b80);
        e.mem.set_u32(me + 0xc, 0x010c_3b98);
        e.mem.set_u32(me + 0x10, 0x010c_3bac);
        e.mem.set_u32(me + 0x14, 0x010c_3b8c);
        e.mem.set_u32(me, 0x010e_6dec);
        e.mem.set_u32(me + 0x8, 0x010e_6de0);
        e.mem.set_u32(me + 0xc, 0x010e_6dcc);
        e.mem.set_u32(me + 0x10, 0x010e_6dc0);
        e.mem.set_u32(me + 0x14, 0x010e_6db4);
    }
}

// Typed from 00dff430
/// No name in the engine map: takes no arguments and returns the constant 0x010e_6dec.
pub fn static_vtable_ov14(_e: &mut Engine) -> u32 {
    0x010e_6dec
}

// Typed from 00dff440
pub fn delete_from_offset_8_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    // The destructor reads the low byte, but the thunk forwards the entire stack word.
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY, 0x00df_f470, destroy_and_free_if_owned_ov2(e, base, flags.to_le_bytes()[0]); words base, flags)
    .addr()
}

// Typed from 00dff450
pub fn delete_from_offset_12(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    // The destructor reads the low byte, but the thunk forwards the entire stack word.
    let base = Ptr::new(this.addr().wrapping_sub(0xc));
    typed_call!(FAMILY, 0x00df_f470, destroy_and_free_if_owned_ov2(e, base, flags.to_le_bytes()[0]); words base, flags)
    .addr()
}

// Typed from 00dff460
/// Thunk: moves `this` back by `0x14` (`SUB ECX,0x14`) and continues in the body at `00dff470`
/// (the same stack word `flags`); the caller gets its `EAX`, the moved `this`. The class is
/// unconfirmed.
pub fn delete_from_offset_20(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00df_f470,
        destroy_and_free_if_owned_ov2(e, Ptr::new(this.addr().wrapping_sub(0x14)), flags)
    )
}

// Typed from 00dff470
/// Entry point inside `00dff460` (other thunks, `bhkWorld`'s and `run_00cbfba0`'s among them,
/// jump here after moving `this` back; entered with `this` in `ECX` already moved, one stack
/// word `flags`, `RET 4`): the scalar deleting destructor's body. The vtable words at `+0x14`,
/// `+0x10`, `+0xc`, `+8` and `+0` become `010c3b8c`, `010c3bac`, `010c3b98`, `010c3b80` and
/// `0102e388`, and when bit 0 of `flags` is set the block is returned to the memory router's
/// allocator (slot `8`) with the 16-bit size kept at `+4`. Returns `this` (`EAX`). The class is
/// unconfirmed.
pub fn destroy_and_free_if_owned_ov2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(0x14), 0x010c_3b8c);
    e.mem.set_u32(base.wrapping_add(0x10), 0x010c_3bac);
    e.mem.set_u32(base.wrapping_add(0xc), 0x010c_3b98);
    e.mem.set_u32(base.wrapping_add(0x8), 0x010c_3b80);
    e.mem.set_u32(base, 0x0102_e388);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
        let size = u32::from(e.mem.u16(base.wrapping_add(4)));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![base, size]);
    }
    this
}

// Typed from 00dff4c0
pub fn hkp_gravity_gun_finish_loaded_object(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00e4_6300, &args![object.addr(), finishing]);
    }
}

// Typed from 00dff4e0
pub fn hkp_gravity_gun_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff4f0
pub fn read_vtable_from_96_byte_object_ov2(e: &mut Engine) -> u32 {
    e.with_stack(0x60, |e, buffer| {
        e.call(0x00e4_6300, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dff520
pub fn hkp_first_person_gun_finish_loaded_object(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00e4_66a0, &args![object.addr(), finishing]);
    }
}

// Typed from 00dff540
pub fn hkp_first_person_gun_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff550
pub fn read_vtable_from_32_byte_object_ov2(e: &mut Engine) -> u32 {
    e.with_stack(0x20, |e, buffer| {
        e.call(0x00e4_66a0, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dff580
pub fn hkp_display_binding_data_rigid_body_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff5a0
pub fn hkp_display_binding_data_physics_system_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff5c0
pub fn hkp_display_binding_data_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dff5e0
pub fn hkp_display_binding_data_rigid_body_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_75cc);
    }
}

// Typed from 00dff5f0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_75cc.
pub fn static_vtable_ov15(_e: &mut Engine) -> u32 {
    0x010e_75cc
}

// Typed from 00dff600
pub fn hkp_display_binding_data_physics_system_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_75dc);
    }
}

// Typed from 00dff610
/// No name in the engine map: takes no arguments and returns the constant 0x010e_75dc.
pub fn static_vtable_ov16(_e: &mut Engine) -> u32 {
    0x010e_75dc
}

// Typed from 00dff620
pub fn hkp_display_binding_data_finish_loaded_object(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_75ec);
    }
}

// Typed from 00dff630
/// No name in the engine map: takes no arguments and returns the constant 0x010e_75ec.
pub fn static_vtable_ov17(_e: &mut Engine) -> u32 {
    0x010e_75ec
}
