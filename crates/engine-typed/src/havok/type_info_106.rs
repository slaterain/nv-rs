//! Havok type information, construction and cleanup. Numbered variants preserve
//! distinct registry entries where the class is unknown.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dfbbf0
pub fn finish_using_constructor_ov2(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00cb_0a70, &args![object.addr(), finishing]);
    }
}

// Typed from 00dfbc20
pub fn cleanup_loaded_object(e: &mut Engine, object: Ptr) -> u32 {
    e.call(0x00cb_0c00, &args![object.addr()]).u32()
}

// Typed from 00dfbc30
pub fn finish_using_constructor_ov3(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00cb_0a70, &args![object.addr() + 4, finishing]);
    }
}

// Typed from 00dfbc70
pub fn cleanup_loaded_object_ov2(e: &mut Engine, object: Ptr) -> u32 {
    e.call(0x00cb_0c00, &args![object.addr() + 4]).u32()
}

// Typed from 00dfbc80
pub fn finish_using_constructor_ov4(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00cb_0a70, &args![object.addr(), finishing]);
    }
}

// Typed from 00dfbca0
pub fn cleanup_loaded_object_ov3(e: &mut Engine, object: Ptr) -> u32 {
    e.call(0x00df_b5a0, &args![object.addr()]).u32()
}

// Typed from 00dfbcb0
/// Empty callback. Its original calling convention still determines the arguments.
pub fn empty_cleanup(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfbcd0
pub fn call_destructor_without_free_return_word(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfbcf0
pub fn restore_vtable_and_fields(e: &mut Engine, object: Ptr, finishing: u32) {
    let base = object.addr();
    if base == 0 {
        return;
    }
    e.mem.set_u32(base, 0x010d_ec04);
    if finishing != 0 {
        e.mem.set_u8(base + 9, 0);
    }
    e.mem.set_u32(base, 0x010d_ec3c);
    e.mem.set_u32(base + 0x24, 0x010c_925c);
    e.mem.set_u32(base + 0x1c, 0x010d_ebf4);
    e.mem.set_u32(base + 0x24, 0x010d_ebe4);
    if finishing != 0 {
        e.mem.set_u8(base + 9, 2);
    }
}

// Typed from 00dfbd30
/// No name in the engine map: takes no arguments and returns the constant 0x010d_ec3c.
pub fn static_vtable(_e: &mut Engine) -> u32 {
    0x010d_ec3c
}

// Typed from 00dfbd40
/// Deleting destructor: runs the base destructor (`0x00e3_60f0`) on `this` and, when bit 0 of
/// `flags` is set, returns the block to the memory router's allocator (slot `8`) with the
/// 16-bit size kept at `this + 4`. Returns `this`. The class is unconfirmed.
pub fn destroy_and_free_if_owned(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e3_60f0, &args![this]);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00dfbd70
/// Thunk: moves `this` back by `8` (`SUB ECX,0x8`) and jumps to the deleting destructor
/// `00dfbd40` (`RET 4`); the caller gets its `EAX`, `this - 8`. The class is unconfirmed.
pub fn delete_from_offset_8(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00df_bd40,
        destroy_and_free_if_owned(e, Ptr::new(this.addr().wrapping_sub(0x8)), flags)
    )
}

// Typed from 00dfbdb0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011ba504.
pub fn empty_callback(_e: &mut Engine) {}

// Typed from 00dfbdd0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns what it returns (`EAX`). Ghidra made no function here; the address is an immediate operand at 00fc1a69.
pub fn call_destructor_without_free_return_word_ov2(e: &mut Engine, object: u32) -> u32 {
    super::type_info_105::cleanup_slot(e, object)
}

// Typed from 00dfbdf0
/// No name in the engine map: when `object` is not null, writes the vtable word `010cc2fc`,
/// runs `00cb0a70` (an `hkStringPtr` function, `this` = `object + 0x14`, one stack word `extra`)
/// and writes the vtable word `010df34c`. The function takes two stack words and pops none
/// (`RET`), and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_and_fields(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![object.addr() + 0x14, extra]);
        e.mem.set_u32(object.addr(), 0x010d_f34c);
    }
}

// Typed from 00dfbe20
/// No name in the engine map (class unconfirmed): in a 0xe0-byte frame stores the vtable word 0x010c_c2fc at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x14 (argument 0) and
/// returns the constant 0x010d_f34c (the stored word is not read back). Nothing is destroyed.
pub fn read_vtable_from_224_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0xe0, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        0x010d_f34c
    })
}

// Typed from 00dfbe80
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpVehicleFrictionDescriptionAxisDescription` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hkp_vehicle_friction_description_axis_description_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfbea0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpVehicleFrictionDescription` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hkp_vehicle_friction_description_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfbec0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpVehicleFrictionStatusAxisStatus` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hkp_vehicle_friction_status_axis_status_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfbee0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpVehicleFrictionStatus` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hkp_vehicle_friction_status_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfbf00
///
/// What it does:
/// an empty function (a lone `RET`) that reads neither word.
pub fn hkp_vehicle_friction_status_finish_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00dfbf10
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpVehicleDefaultSuspensionWheelSpringSuspension` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hkp_vehicle_default_suspension_wheel_spring_suspension_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfbf30
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpVehicleDefaultSuspension` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_vehicle_default_suspension_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfbf50
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x010d_f89c at `+0`; the flag (second word) is not read.
pub fn hkp_vehicle_default_suspension_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010d_f89c);
    }
}

// Typed from 00dfbf60
/// No name in the engine map: takes no arguments and returns the constant 0x010d_f89c.
pub fn static_vtable_ov2(_e: &mut Engine) -> u32 {
    0x010d_f89c
}

// Typed from 00dfc020
/// Unnamed in the engine map: a bare `RET`; no instruction reads a stack word and the exe has no
/// reference to it, so it is declared without words. It sits before the cleanup function
/// `00dfc040` and the finish function `00dfc060` of the type-info record the initializer at
/// `00fc1c50` fills. It does nothing.
pub fn empty_callback_ov2(_e: &mut Engine) {}

// Typed from 00dfc040
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc1c69` stores its address there.
pub fn call_destructor_without_free_return_word_ov3(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfc060
/// Unnamed in the engine map (cdecl, two words `(object, _unused_1)`): with a non-null `object`
/// stores the vtable word 0x010d_f9f4 in its first word. `EAX` is `object` on every path, which is what it
/// answers. It is the finish function of a type-info record (word `+4`;
/// `hkTypeInfoRegistry::finishLoadedObject` calls it with `(object, extra)`): the start-up
/// initializer at `00fc1c5f` stores its address there.
pub fn restore_vtable(e: &mut Engine, object: Ptr, _unused_1: u32) -> u32 {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010d_f9f4);
    }
    object.addr()
}

// Typed from 00dfc070
/// No name in the engine map: takes no arguments and returns the constant 0x010d_f9f4.
pub fn static_vtable_ov3(_e: &mut Engine) -> u32 {
    0x010d_f9f4
}

// Typed from 00dfc0f0
/// Unnamed in the engine map: a bare `RET`; no instruction reads a stack word and the exe has no
/// reference to it, so it is declared without words. It sits before the cleanup function
/// `00dfc110` and the finish function `00dfc130` of a type-info record. It does nothing.
pub fn empty_callback_ov3(_e: &mut Engine) {}

// Typed from 00dfc110
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc1d19` stores its address there.
pub fn call_destructor_without_free_return_word_ov4(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfc130
/// Unnamed in the engine map (cdecl, two words `(object, _unused_1)`): with a non-null `object`
/// stores the vtable word 0x010d_ff44 in its first word. `EAX` is `object` on every path, which is what it
/// answers. It is the finish function of a type-info record (word `+4`;
/// `hkTypeInfoRegistry::finishLoadedObject` calls it with `(object, extra)`): the start-up
/// initializer at `00fc1d0f` stores its address there.
pub fn restore_vtable_ov2(e: &mut Engine, object: Ptr, _unused_1: u32) -> u32 {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010d_ff44);
    }
    object.addr()
}

// Typed from 00dfc140
/// No name in the engine map: takes no arguments and returns the constant 0x010d_ff44.
pub fn static_vtable_ov4(_e: &mut Engine) -> u32 {
    0x010d_ff44
}

// Typed from 00dfc210
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkp_tyremark_point_empty_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfc230
pub fn hkp_tyremarks_wheel_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfc250
pub fn hkp_tyremarks_info_cleanup(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfc270
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkp_tyremark_point_empty_cleanup_ov2(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfc280
pub fn hkp_tyremarks_wheel_finish_loaded_object(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_00cc);
    }
}

// Typed from 00dfc290
/// No name in the engine map: takes no arguments and returns the constant 0x010e_00cc.
pub fn static_vtable_ov5(_e: &mut Engine) -> u32 {
    0x010e_00cc
}

// Typed from 00dfc2a0
pub fn hkp_tyremarks_info_finish_loaded_object(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_00dc);
    }
}

// Typed from 00dfc2b0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_00dc.
pub fn static_vtable_ov6(_e: &mut Engine) -> u32 {
    0x010e_00dc
}

// Typed from 00dfc380
pub fn call_destructor_without_free_return_word_ov5(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfc3a0
pub fn cleanup_loaded_object_ov4(e: &mut Engine, object: Ptr) -> u32 {
    e.call(0x00e0_5c20, &args![object.addr()]).u32()
}

// Typed from 00dfc3b0
pub fn cleanup_loaded_object_ov5(e: &mut Engine, object: Ptr) -> u32 {
    e.call(0x00e0_5c20, &args![object.addr()]).u32()
}

// Typed from 00dfc3c0
/// Empty callback. Its original calling convention still determines the arguments.
pub fn empty_callback_ov4(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfc3d0
/// Empty callback. Its original calling convention still determines the arguments.
pub fn empty_callback_ov5(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfc3e0
pub fn finish_using_constructor_ov5(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010d_77d8);
        e.call(0x00d2_1de0, &args![object.addr() + 32, finishing]);
    }
}

// Typed from 00dfc400
/// No name in the engine map (class unconfirmed): in a 0x140-byte frame stores the vtable word 0x010d_77d8 at
/// its start, runs the constructor at `00d21de0` on the member at frame+0x20 (argument 0) and
/// returns the word at the start of the frame. Nothing is destroyed.
pub fn read_vtable_from_320_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x140, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010d_77d8);
        e.call(0x00d2_1de0, &args![base + 0x20, 0u32]);
        e.mem.u32(base)
    })
}

// Typed from 00dfc430
/// Empty callback. Its original calling convention still determines the arguments.
pub fn empty_cleanup_ov2(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfc450
pub fn call_destructor_without_free_return_word_ov6(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfc470
pub fn restore_vtable_ov3(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_04ac);
    }
}

// Typed from 00dfc480
/// No name in the engine map: takes no arguments and returns the constant 0x010e_04ac.
pub fn static_vtable_ov7(_e: &mut Engine) -> u32 {
    0x010e_04ac
}

// Typed from 00dfc4c0
/// Empty callback. Its original calling convention still determines the arguments.
pub fn empty_cleanup_ov3(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfc4e0
/// Empty callback. Its original calling convention still determines the arguments.
pub fn empty_cleanup_ov4(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfc500
pub fn call_destructor_without_free_return_word_ov7(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfc520
pub fn restore_vtable_ov4(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_0654);
    }
}

// Typed from 00dfc530
/// No name in the engine map: takes no arguments and returns the constant 0x010e_0654.
pub fn static_vtable_ov8(_e: &mut Engine) -> u32 {
    0x010e_0654
}

// Typed from 00dfd940
pub fn call_destructor_without_free_return_word_ov8(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfd960
/// Empty callback. Its original calling convention still determines the arguments.
pub fn empty_callback_ov6(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfd970
pub fn clear_reference(e: &mut Engine, object: Ptr) {
    let referenced = e.mem.u32(object.addr());
    if referenced != 0 {
        e.call(0x00c9_05b0, &args![referenced]);
    }
    e.mem.set_u32(object.addr(), 0);
}

// Typed from 00dfd990
pub fn finish_using_constructor_ov6(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_33dc);
        e.call(0x00cb_0a70, &args![object.addr() + 20, finishing]);
    }
}

// Typed from 00dfd9b0
/// No name in the engine map (class unconfirmed): in a 0x80-byte frame stores the vtable word 0x010e_33dc at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x14 (argument 0) and
/// returns the word at the start of the frame. Nothing is destroyed.
pub fn read_vtable_from_128_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x80, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010e_33dc);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        e.mem.u32(base)
    })
}

// Typed from 00dfda10
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011bbb50). Cdecl
/// `(object, flag)`. For a non-null `object`: runs the constructor `00cb0a70` (thiscall, `RET 4`)
/// with `flag` on the member at `+0`, then again on the member at `+4`.
pub fn finish_using_constructor_ov7(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    e.call(0x00cb_0a70, &args![object, flag]);
    e.call(0x00cb_0a70, &args![object.byte_add(4), flag]);
}

// Typed from 00dfda50
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc355f). Cdecl `(object, flag)`: does nothing
/// for a null `object`; otherwise calls `00e3f510` (thiscall on `object` with `flag` as its one stack word).
pub fn finish_using_constructor_ov8(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00e3_f510, &args![object, flag]);
    }
}

// Typed from 00dfda70
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc3569). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov9(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfda80
pub fn read_vtable_from_32_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x20, |e, buffer| {
        e.call(0x00e3_f510, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfdab0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011bbb54). Cdecl
/// `(object)`: runs `00cb0c00` (thiscall, no stack words) on the member at `+4`, then tail-jumps
/// to it again for the member at `+0`, so it answers the second call's result.
pub fn cleanup_loaded_object_ov6(e: &mut Engine, object: Ptr) -> u32 {
    e.call(0x00cb_0c00, &args![object.byte_add(4)]);
    e.call(0x00cb_0c00, &args![object]).u32()
}

// Typed from 00dfdad0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011bbc18). Cdecl
/// `(object, flag)`. For a non-null `object`: runs the constructor `00cb0a70` (thiscall, `RET 4`)
/// with `flag` on the member at `+4`.
pub fn finish_using_constructor_ov9(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    e.call(0x00cb_0a70, &args![object.byte_add(4), flag]);
}

// Typed from 00dfdb00
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc3609). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov10(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfdb20
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc3679). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov11(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfdb40
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011bbc1c). Cdecl
/// `(object)`: tail-jumps to `00cb0c00` (thiscall, no stack words) with `ECX = object + 4`, so it
/// answers that function's result.
pub fn cleanup_loaded_object_ov7(e: &mut Engine, object: Ptr) -> u32 {
    e.call(0x00cb_0c00, &args![object.byte_add(4)]).u32()
}

// Typed from 00dfdb50
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc366f). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_351c` (RTTI `hkxSparselyAnimatedEnum`) at `+0`.
pub fn cleanup_loaded_object_ov8(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_351c);
    }
}

// Typed from 00dfdb60
/// No name in the engine map: takes no arguments and returns the constant 0x010e_351c.
pub fn static_vtable_ov9(_e: &mut Engine) -> u32 {
    0x010e_351c
}

// Typed from 00dfdb70
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc35ff). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_352c` (RTTI `hkxEnum`) at `+0`.
pub fn cleanup_loaded_object_ov9(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_352c);
    }
}

// Typed from 00dfdb80
/// No name in the engine map: takes no arguments and returns the constant 0x010e_352c.
pub fn static_vtable_ov10(_e: &mut Engine) -> u32 {
    0x010e_352c
}

// Typed from 00dfdd30
///
/// What it does:
/// when `object` is not null, calls `00cb0a70` on it (thiscall, `this` = `object`, one word = the flag, the callee pops it).
pub fn hkx_attribute_group_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00cb_0a70, &args![object, flag]);
    }
}

// Typed from 00dfdd50
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkxAttributeGroup` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// tail-jumps to `00dfd840` (no stack word) with `object` in `ECX`.
pub fn hkx_attribute_group_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    e.call(0x00df_d840, &args![object]);
}

// Typed from 00dfdd60
/// `hkTypeInfo::m_finishLoadedObjectFunction` (Xbox PDB) of the type info record for `hkxAttribute` (reached only through that record). A cdecl function of two words: the loaded object and the finish flag the registry passes.
///
/// What it does:
/// when `object` is not null, calls `00e3f900` on it (thiscall, `this` = `object`, one word = the flag, the callee pops it).
pub fn hkx_attribute_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00e3_f900, &args![object, flag]);
    }
}

// Typed from 00dfdd90
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkxAttribute` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// reads the word at `object + 4`; when it is not null, runs `00c905b0` on it (no stack word); clears that word; then tail-jumps to `00cb0c00` on `object`. No null check on `object`.
pub fn hkx_attribute_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    let base = object.addr();
    let held = e.mem.u32(base + 4);
    if held != 0 {
        e.call(0x00c9_05b0, &args![held]);
    }
    e.mem.set_u32(base + 4, 0);
    e.call(0x00cb_0c00, &args![object]);
}

// Typed from 00dfddb0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkPackfileSectionHeader` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_packfile_section_header_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfddd0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkPackfileHeader` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_packfile_header_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfddf0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkTraceStreamTitle` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_trace_stream_title_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfde10
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkTraceStream` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hk_trace_stream_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfde30
/// `hkTypeInfo::m_finishLoadedObjectFunction` (Xbox PDB) of the type info record for `hkTraceStream` (reached only through that record). A cdecl function of two words: the loaded object and the finish flag the registry passes.
///
/// What it does:
/// when `object` is not null, stores 1 in the 16-bit word at `+6` and the vtable address 0x010d_3cc0 at `+0`; the flag (second word) is not read.
pub fn hk_trace_stream_finish_loaded_object(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u16(object.addr() + 6, 1);
        e.mem.set_u32(object.addr(), 0x010d_3cc0);
    }
}

// Typed from 00dfde50
/// No name in the engine map: takes no arguments and returns the constant 0x010d_3cc0.
pub fn static_vtable_ov11(_e: &mut Engine) -> u32 {
    0x010d_3cc0
}

// Typed from 00dfde60
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkSweptTransform` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_swept_transform_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfde80
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkSphere` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_sphere_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfdea0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkMotionState` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_motion_state_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfdec0
///
/// What it does:
/// when `object` is not null, calls `00e0bf30` on it (thiscall, `this` = `object`, one word = the flag, the callee pops it).
pub fn hk_monitor_stream_string_map_string_map_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    if !object.is_null() {
        e.call(0x00e0_bf30, &args![object, flag]);
    }
}

// Typed from 00dfdef0
///
/// What it does:
/// when `object` is not null, calls `00e0f700` on it (thiscall, `this` = `object`, one word = the flag, the callee pops it).
pub fn hk_monitor_stream_string_map_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00e0_f700, &args![object, flag]);
    }
}

// Typed from 00dfdf20
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkMonitorStreamFrameInfo` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_monitor_stream_frame_info_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfdf50
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkMonitorStreamColorTable` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hk_monitor_stream_color_table_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfdf70
///
/// What it does:
/// when `object` is not null, calls `00cb0a70` on it (thiscall, `this` = `object`, one word = the flag, the callee pops it).
pub fn hk_monitor_stream_color_table_color_pair_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    if !object.is_null() {
        e.call(0x00cb_0a70, &args![object, flag]);
    }
}

// Typed from 00dfdf90
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkMonitorStreamStringMapStringMap` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// tail-jumps to `00cb0c00` (no stack word) with `object + 8` in `ECX`.
pub fn hk_monitor_stream_string_map_string_map_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    e.call(0x00cb_0c00, &args![object.addr() + 8]);
}

// Typed from 00dfdfa0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkMonitorStreamColorTableColorPair` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// tail-jumps to `00cb0c00` (no stack word) with `object` in `ECX`.
pub fn hk_monitor_stream_color_table_color_pair_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    e.call(0x00cb_0c00, &args![object]);
}

// Typed from 00dfdfb0
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x010e_3e5c at `+0`; the flag (second word) is not read.
pub fn hk_monitor_stream_color_table_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_3e5c);
    }
}

// Typed from 00dfdfc0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_3e5c.
pub fn static_vtable_ov12(_e: &mut Engine) -> u32 {
    0x010e_3e5c
}

// Typed from 00dfdfd0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkMonitorStreamStringMap` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// tail-jumps to `00ddc870` (no stack word) with `object` in `ECX`.
pub fn hk_monitor_stream_string_map_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    e.call(0x00dd_c870, &args![object]);
}
