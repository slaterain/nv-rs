//! Havok type information, construction and cleanup. Numbered variants preserve
//! distinct registry entries where the class is unknown.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dffb60
pub fn delete_from_offset_48_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00df_fb00, &args![this.addr().wrapping_sub(0x30), flags])
        .u32()
}

// Typed from 00dffb70
pub fn delete_from_offset_20_ov4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00df_fb00, &args![this.addr().wrapping_sub(0x14), flags])
        .u32()
}

// Typed from 00dffb80
pub fn finish_using_constructor_ov20(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00e4_6f20, &args![object.addr(), finishing]);
    }
}

// Typed from 00dffba0
pub fn call_destructor_without_free_return_word_ov36(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dffbb0
pub fn read_vtable_from_96_byte_object_ov8(e: &mut Engine) -> u32 {
    e.with_stack(0x60, |e, buffer| {
        e.call(0x00e4_6f20, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dffbe0
/// No name in the engine map: when `object` is not null, writes the vtable word `010cc2fc`, runs
/// `00cb0a70` (an `hkStringPtr` function, `this` = `object + 0x14`, one stack word `extra`) and
/// writes the vtable word `010d09f4`. The function takes two stack words and pops none (`RET`),
/// and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_and_fields_ov11(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![object.addr() + 0x14, extra]);
        e.mem.set_u32(object.addr(), 0x010d_09f4);
    }
}

// Typed from 00dffc10
pub fn call_destructor_without_free_return_word_ov37(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dffc20
/// No name in the engine map (class unconfirmed): in a 0x40-byte frame stores the vtable word 0x010c_c2fc at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x14 (argument 0) and
/// returns the constant 0x010d_09f4 (the stored word is not read back). Nothing is destroyed.
pub fn read_vtable_from_64_byte_object_ov6(e: &mut Engine) -> u32 {
    e.with_stack(0x40, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        0x010d_09f4
    })
}

// Typed from 00dffc60
pub fn call_destructor_without_free_return_word_ov38(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dffc80
pub fn restore_vtable_ov17(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_7c24);
    }
}

// Typed from 00dffc90
/// No name in the engine map: takes no arguments and returns the constant 0x010e_7c24.
pub fn static_vtable_ov51(_e: &mut Engine) -> u32 {
    0x010e_7c24
}

// Typed from 00dffd80
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpVelocityConstraintMotor` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_velocity_constraint_motor_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dffda0
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x010c_c0d8 at `+0`; the flag (second word) is not read.
pub fn hkp_velocity_constraint_motor_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_c0d8);
    }
}

// Typed from 00dffdb0
/// No name in the engine map: takes no arguments and returns the constant 0x010c_c0d8.
pub fn static_vtable_ov52(_e: &mut Engine) -> u32 {
    0x010c_c0d8
}

// Typed from 00dffdc0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpThinBoxMotion` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_thin_box_motion_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dffde0
///
/// What it does:
pub fn hkp_thin_box_motion_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let base = object.addr();
    e.mem.set_u32(base, 0x010c_59f4);
    if flag != 0 {
        // FLD1; FSTP: the float 1.0 (exact), then its bits shifted right 16, arithmetic.
        e.mem.set_u16(base + 0x11e, 0x3f80);
    }
    e.mem.set_u32(base, 0x010c_6e34);
}

// Typed from 00dffe10
/// No name in the engine map: takes no arguments and returns the constant 0x010c_6e34.
pub fn static_vtable_ov53(_e: &mut Engine) -> u32 {
    0x010c_6e34
}

// Typed from 00dffe20
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpSpringDamperConstraintMotor` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_spring_damper_constraint_motor_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dffe40
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x010d_3838 at `+0`; the flag (second word) is not read.
pub fn hkp_spring_damper_constraint_motor_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010d_3838);
    }
}

// Typed from 00dffe50
/// No name in the engine map: takes no arguments and returns the constant 0x010d_3838.
pub fn static_vtable_ov54(_e: &mut Engine) -> u32 {
    0x010d_3838
}

// Typed from 00dffe60
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpSphereMotion` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_sphere_motion_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dffe80
/// `hkTypeInfo::m_finishLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpSphereMotion` (reached only through that record). A cdecl function of two words: the loaded object and the finish flag the registry passes.
///
/// What it does:
pub fn hkp_sphere_motion_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let base = object.addr();
    e.mem.set_u32(base, 0x010c_59f4);
    if flag != 0 {
        // FLD1; FSTP: the float 1.0 (exact), then its bits shifted right 16, arithmetic.
        e.mem.set_u16(base + 0x11e, 0x3f80);
    }
    e.mem.set_u32(base, 0x010c_6d54);
}

// Typed from 00dffeb0
/// No name in the engine map: takes no arguments and returns the constant 0x010c_6d54.
pub fn static_vtable_ov55(_e: &mut Engine) -> u32 {
    0x010c_6d54
}

// Typed from 00dffec0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpPositionConstraintMotor` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_position_constraint_motor_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dffee0
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x010c_b798 at `+0`; the flag (second word) is not read.
pub fn hkp_position_constraint_motor_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_b798);
    }
}

// Typed from 00dffef0
/// No name in the engine map: takes no arguments and returns the constant 0x010c_b798.
pub fn static_vtable_ov56(_e: &mut Engine) -> u32 {
    0x010c_b798
}

// Typed from 00dfff00
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpPointToPathConstraintData` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_point_to_path_constraint_data_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfff20
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x010d_a004 at `+0`; when the flag is not zero it runs `00d21ce0` on `object + 0xc` with the word at `object + 0x14` (thiscall, the callee pops the word).
pub fn hkp_point_to_path_constraint_data_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), 0x010d_a004);
    if flag != 0 {
        let member = object.addr() + 0xc;
        let word = e.mem.u32(member + 8);
        e.call(0x00d2_1ce0, &args![member, word]);
    }
}

// Typed from 00dfff50
/// No name in the engine map: takes no arguments and returns the constant 0x010d_a004.
pub fn static_vtable_ov57(_e: &mut Engine) -> u32 {
    0x010d_a004
}

// Typed from 00dfff60
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpMalleableConstraintData` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_malleable_constraint_data_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfff80
///
/// What it does:
/// when `object` is not null, calls `00cdf760` on it (thiscall, `this` = `object`, one word = the flag, the callee pops it).
pub fn hkp_malleable_constraint_data_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00cd_f760, &args![object, flag]);
    }
}

// Typed from 00dfffa0
pub fn read_vtable_from_32_byte_object_ov4(e: &mut Engine) -> u32 {
    e.with_stack(0x20, |e, buffer| {
        e.call(0x00cd_f760, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfffc0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpLinearParametricCurve` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_linear_parametric_curve_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfffe0
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x010e_80b4 at `+0`; the flag (second word) is not read.
pub fn hkp_linear_parametric_curve_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_80b4);
    }
}

// Typed from 00dffff0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_80b4.
pub fn static_vtable_ov58(_e: &mut Engine) -> u32 {
    0x010e_80b4
}

// Typed from 00e00e70
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc5f59). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov39(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e00e90
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc5f4f). Cdecl
/// `(object, flag)`: does nothing for a null `object`. Otherwise it writes the object's
/// constructor chain: vtable word `0x010305a8` (RTTI `hkpShape`) at `+0` and, when `flag` is not 0,
/// `0` at `+0xc`; `0x010c6fd0` (RTTI `hkpSingleShapeContainer`) at `+0x14`; vtable word
/// `0x010d0e5c` (RTTI `hkpConvexTranslateShape`) at `+0`; and the word `0xb` at `+0xc`.
pub fn restore_vtable_and_fields_ov10(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let me = object.addr();
    e.mem.set_u32(me, 0x0103_05a8);
    if flag != 0 {
        e.mem.set_u32(me.wrapping_add(0xc), 0);
    }
    e.mem.set_u32(me.wrapping_add(0x14), 0x010c_6fd0);
    e.mem.set_u32(me, 0x010d_0e5c);
    e.mem.set_u32(me.wrapping_add(0xc), 0xb);
}

// Typed from 00e00ed0
/// No name in the engine map: takes no arguments and returns the constant 0x010d_0e5c.
pub fn static_vtable_ov59(_e: &mut Engine) -> u32 {
    0x010d_0e5c
}

// Typed from 00e00ee0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc5fc9). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov40(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e00f00
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc5fbf). Cdecl
/// `(object, flag)`: does nothing for a null `object`. Otherwise it writes the object's
/// constructor chain: vtable word `0x010305a8` (RTTI `hkpShape`) at `+0` and, when `flag` is not 0,
/// `0` at `+0xc`; `0x010c6fd0` (RTTI `hkpSingleShapeContainer`) at `+0x14`; vtable word
/// `0x010d102c` (RTTI `hkpConvexTransformShape`) at `+0`; and the word `0xc` at `+0xc`.
pub fn restore_vtable_and_fields_ov11(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let me = object.addr();
    e.mem.set_u32(me, 0x0103_05a8);
    if flag != 0 {
        e.mem.set_u32(me.wrapping_add(0xc), 0);
    }
    e.mem.set_u32(me.wrapping_add(0x14), 0x010c_6fd0);
    e.mem.set_u32(me, 0x010d_102c);
    e.mem.set_u32(me.wrapping_add(0xc), 0xc);
}

// Typed from 00e00f40
/// No name in the engine map: takes no arguments and returns the constant 0x010d_102c.
pub fn static_vtable_ov60(_e: &mut Engine) -> u32 {
    0x010d_102c
}

// Typed from 00e00f50
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6039). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov41(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e00f70
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc602f). Cdecl `(object, flag)`: does nothing
/// for a null `object`; otherwise calls `00e00fb0` (thiscall on `object` with `flag` as its one stack word).
pub fn finish_using_constructor_ov21(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00e0_0fb0,
            construct_with_vtables_ov7(e, object, flag)
        );
    }
}

// Typed from 00e00f90
pub fn read_vtable_from_48_byte_object_ov5(e: &mut Engine) -> u32 {
    e.with_stack(0x30, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00e0_0fb0,
            construct_with_vtables_ov7(e, buffer, 0u32)
        );
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00e00fb0
/// No name in the engine map: a constructor chain that the compiler collapsed (`this` in `ECX`,
/// one stack word `mode`). The vtable word at `+0` takes three values in turn (`010305a8`,
/// `010cc364`, `010e8e94`) and the word at `+0x10` three (`010c6fb0`, `010cc344`, `010e8e74`);
/// when `mode` is not zero the stages also write `+0xc` (0, 7, 7) and the byte at `+0x15` (3,
/// once). Returns `this` (`EAX`). The class is unconfirmed.
pub fn construct_with_vtables_ov7(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0x0103_05a8);
    if mode != 0 {
        e.mem.set_u32(base + 0xc, 0);
    }
    e.mem.set_u32(base + 0x10, 0x010c_6fb0);
    e.mem.set_u32(base, 0x010c_c364);
    e.mem.set_u32(base + 0x10, 0x010c_c344);
    if mode != 0 {
        e.mem.set_u32(base + 0xc, 7);
        e.mem.set_u8(base + 0x15, 3);
    }
    e.mem.set_u32(base, 0x010e_8e94);
    e.mem.set_u32(base + 0x10, 0x010e_8e74);
    if mode != 0 {
        e.mem.set_u32(base + 0xc, 7);
    }
    this
}

// Typed from 00e01050
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc60a9). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov42(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e01070
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc609f). Cdecl
/// `(object, flag)`: does nothing for a null `object`. Otherwise it writes the object's
/// constructor chain: vtable word `0x010305a8` (RTTI `hkpShape`) at `+0` and, when `flag` is not 0,
/// `0` at `+0xc`; `0x010c6fb0` (RTTI `hkpShapeContainer`) at `+0x14`; vtable word `0x010d10c4`
/// (RTTI `hkpConvexListShape`) at `+0`; `0x010d10a4` (the same class's second vtable) at `+0x14`;
/// and the word `0x16` at `+0xc`.
pub fn restore_vtable_and_fields_ov12(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let me = object.addr();
    e.mem.set_u32(me, 0x0103_05a8);
    if flag != 0 {
        e.mem.set_u32(me.wrapping_add(0xc), 0);
    }
    e.mem.set_u32(me.wrapping_add(0x14), 0x010c_6fb0);
    e.mem.set_u32(me, 0x010d_10c4);
    e.mem.set_u32(me.wrapping_add(0x14), 0x010d_10a4);
    e.mem.set_u32(me.wrapping_add(0xc), 0x16);
}

// Typed from 00e010b0
/// No name in the engine map: takes no arguments and returns the constant 0x010d_10c4.
pub fn static_vtable_ov61(_e: &mut Engine) -> u32 {
    0x010d_10c4
}

// Typed from 00e010c0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6129). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov43(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e010e0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc611f). Cdecl
/// `(object, flag)`: does nothing for a null `object`. Otherwise it writes the object's
/// constructor chain: vtable word `0x010305a8` (RTTI `hkpShape`) at `+0` and, when `flag` is not 0,
/// `0` at `+0xc`; then `0x19` at `+0xc` and the vtable word `0x010ce31c` (RTTI
/// `hkpSampledHeightFieldShape`) at `+0`; when `flag` is not 0, `0xd` at `+0xc`; the vtable word
/// `0x010e901c` (RTTI `hkpCompressedSampledHeightFieldShape`) at `+0`; and when `flag` is not 0
/// the byte `1` at `+0x1d`.
pub fn restore_vtable_and_fields_ov13(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let me = object.addr();
    e.mem.set_u32(me, 0x0103_05a8);
    if flag != 0 {
        e.mem.set_u32(me.wrapping_add(0xc), 0);
    }
    e.mem.set_u32(me.wrapping_add(0xc), 0x19);
    e.mem.set_u32(me, 0x010c_e31c);
    if flag != 0 {
        e.mem.set_u32(me.wrapping_add(0xc), 0xd);
    }
    e.mem.set_u32(me, 0x010e_901c);
    if flag != 0 {
        e.mem.set_u8(me.wrapping_add(0x1d), 1);
    }
}

// Typed from 00e01130
/// No name in the engine map: takes no arguments and returns the constant 0x010e_901c.
pub fn static_vtable_ov62(_e: &mut Engine) -> u32 {
    0x010e_901c
}

// Typed from 00e011f0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc6199.
pub fn call_destructor_without_free_ov17(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e01210
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null, runs `00e01250` on it (`this` in `ECX`, `extra` pushed and popped by the
/// callee); returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc618f.
pub fn finish_using_constructor_ov22(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00e0_1250,
            construct_with_vtables_ov8(e, object, extra)
        );
    }
}

// Typed from 00e01230
/// No name in the engine map (class unconfirmed): builds a temporary object in a 0x40-byte frame with
/// the constructor at `00e01250` (`this` = the frame, one argument 0) and returns the word at the
/// start of the object, the vtable pointer the constructor stored there. The temporary is not
/// destroyed.
pub fn read_vtable_from_64_byte_object_ov7(e: &mut Engine) -> u32 {
    e.with_stack(0x40, |e, record| {
        typed_call!(
            FAMILY,
            0x00e0_1250,
            construct_with_vtables_ov8(e, record, 0u32)
        );
        e.mem.u32(record.addr())
    })
}

// Typed from 00e01250
/// No name in the engine map: a constructor chain that the compiler collapsed (`this` in `ECX`,
/// one stack word `mode`). It writes the words at `+8`, `+0xc`, `+0x10` and `+0x14` with the
/// base-class values (`010c3b80`, `010c3b98`, `010c3bac`, `010c3b8c`), then the vtable word at
/// `+0` (`010e90e8`) and the four words again with the final values (`010e90dc`, `010e90c8`,
/// `010e90bc`, `010e90b0`); when `mode` is not zero it sets `+0x20` to 3. Returns `this`
/// (`EAX`). The class is unconfirmed.
pub fn construct_with_vtables_ov8(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 0x8, 0x010c_3b80);
    e.mem.set_u32(base + 0xc, 0x010c_3b98);
    e.mem.set_u32(base + 0x10, 0x010c_3bac);
    e.mem.set_u32(base + 0x14, 0x010c_3b8c);
    e.mem.set_u32(base, 0x010e_90e8);
    e.mem.set_u32(base + 0x8, 0x010e_90dc);
    e.mem.set_u32(base + 0xc, 0x010e_90c8);
    e.mem.set_u32(base + 0x10, 0x010e_90bc);
    e.mem.set_u32(base + 0x14, 0x010e_90b0);
    if mode != 0 {
        e.mem.set_u32(base + 0x20, 3);
    }
    this
}

// Typed from 00e012b0
pub fn delete_from_offset_8_ov4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    // The destructor reads the low byte, but the thunk forwards the entire stack word.
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY, 0x00e0_12f0, destroy_and_free_if_owned_ov4(e, base, flags.to_le_bytes()[0]); words base, flags)
    .addr()
}

// Typed from 00e012c0
pub fn delete_from_offset_12_ov3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    // The destructor reads the low byte, but the thunk forwards the entire stack word.
    let base = Ptr::new(this.addr().wrapping_sub(0xc));
    typed_call!(FAMILY, 0x00e0_12f0, destroy_and_free_if_owned_ov4(e, base, flags.to_le_bytes()[0]); words base, flags)
    .addr()
}

// Typed from 00e012d0
pub fn delete_from_offset_16_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    // The destructor reads the low byte, but the thunk forwards the entire stack word.
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY, 0x00e0_12f0, destroy_and_free_if_owned_ov4(e, base, flags.to_le_bytes()[0]); words base, flags)
    .addr()
}

// Typed from 00e012e0
pub fn delete_from_offset_20_ov5(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    // The destructor reads the low byte, but the thunk forwards the entire stack word.
    let base = Ptr::new(this.addr().wrapping_sub(0x14));
    typed_call!(FAMILY, 0x00e0_12f0, destroy_and_free_if_owned_ov4(e, base, flags.to_le_bytes()[0]); words base, flags)
    .addr()
}

// Typed from 00e012f0
/// Deleting destructor: runs the base destructor (`0x00e4_9f40`) on `this` and, when bit 0 of
/// `flags` is set, returns the block to the memory router's allocator (slot `8`) with the
/// 16-bit size kept at `this + 4`. Returns `this`. The class is unconfirmed.
pub fn destroy_and_free_if_owned_ov4(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e4_9f40, &args![this]);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00e01320
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc6219.
pub fn call_destructor_without_free_ov18(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e01340
/// No name in the engine map: two stack words `object` and `mode` (cdecl, nothing popped); a
/// constructor chain the compiler collapsed. When `object` is not null it writes the vtable word
/// `010305a8` at its start, the word 0 at `+0xc` when `mode` is not zero, then the vtable word
/// `010ce25c`, and `0x5` at `+0xc` whatever `mode` is; returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc620f.
pub fn restore_vtable_and_fields_ov14(e: &mut Engine, object: Ptr, mode: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x0103_05a8);
        if mode != 0 {
            e.mem.set_u32(base + 0xc, 0);
        }
        e.mem.set_u32(base, 0x010c_e25c);
        e.mem.set_u32(base + 0xc, 0x5);
    }
}

// Typed from 00e01370
/// No name in the engine map: takes no arguments and returns the constant 0x010c_e25c.
pub fn static_vtable_ov63(_e: &mut Engine) -> u32 {
    0x010c_e25c
}

// Typed from 00e01380
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc6289.
pub fn call_destructor_without_free_ov19(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e013a0
/// No name in the engine map: two stack words `object` and `mode` (cdecl, nothing popped); a
/// constructor chain the compiler collapsed. When `object` is not null it writes the vtable word
/// `010305a8` at its start, the word 0 at `+0xc` when `mode` is not zero, then the vtable word
/// `010c6ff8`, the word `010c6fd0` at `+0x14`, and `0x1b` at `+0xc` whatever `mode` is; returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc627f.
pub fn restore_vtable_and_fields_ov15(e: &mut Engine, object: Ptr, mode: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x0103_05a8);
        if mode != 0 {
            e.mem.set_u32(base + 0xc, 0);
        }
        e.mem.set_u32(base, 0x010c_6ff8);
        e.mem.set_u32(base + 0x14, 0x010c_6fd0);
        e.mem.set_u32(base + 0xc, 0x1b);
    }
}

// Typed from 00e013e0
/// No name in the engine map: takes no arguments and returns the constant 0x010c_6ff8.
pub fn static_vtable_ov64(_e: &mut Engine) -> u32 {
    0x010c_6ff8
}

// Typed from 00e013f0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc62f9.
pub fn call_destructor_without_free_ov20(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e01410
/// No name in the engine map: two stack words `object` and `mode` (cdecl, nothing popped); a
/// constructor chain the compiler collapsed. When `object` is not null it writes the vtable word
/// `010305a8` at its start, the word 0 at `+0xc` when `mode` is not zero, then the vtable word
/// `010c70b4`, and `0x4` at `+0xc` whatever `mode` is; returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc62ef.
pub fn restore_vtable_and_fields_ov16(e: &mut Engine, object: Ptr, mode: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x0103_05a8);
        if mode != 0 {
            e.mem.set_u32(base + 0xc, 0);
        }
        e.mem.set_u32(base, 0x010c_70b4);
        e.mem.set_u32(base + 0xc, 0x4);
    }
}

// Typed from 00e01440
/// No name in the engine map: takes no arguments and returns the constant 0x010c_70b4.
pub fn static_vtable_ov65(_e: &mut Engine) -> u32 {
    0x010c_70b4
}

// Typed from 00e01450
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc6369.
pub fn call_destructor_without_free_ov21(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e01470
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null it writes the vtable word `010e929c` at its start and runs `00cb0a70` (an
/// `hkStringPtr` function) on the member at `object + 0x2c` with `extra`; returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc635f.
pub fn finish_using_constructor_ov23(e: &mut Engine, object: Ptr, extra: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x010e_929c);
        e.call(0x00cb_0a70, &args![base + 0x2c, extra]);
    }
}

// Typed from 00e01490
/// No name in the engine map (class unconfirmed): in a 0x30-byte frame stores the vtable word 0x010e_929c at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x2c (argument 0) and
/// returns the word at the start of the frame. Nothing is destroyed.
pub fn read_vtable_from_48_byte_object_ov6(e: &mut Engine) -> u32 {
    e.with_stack(0x30, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010e_929c);
        e.call(0x00cb_0a70, &args![base + 0x2c, 0u32]);
        e.mem.u32(base)
    })
}

// Typed from 00e01510
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc63d9). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov44(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e01530
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc63cf). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_9300` (RTTI `hkxVertexVectorDataChannel`) at `+0`.
pub fn cleanup_loaded_object_ov16(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_9300);
    }
}

// Typed from 00e01540
/// No name in the engine map: takes no arguments and returns the constant 0x010e_9300.
pub fn static_vtable_ov66(_e: &mut Engine) -> u32 {
    0x010e_9300
}

// Typed from 00e01550
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6449). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov45(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e01570
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc643f). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_9358` (RTTI `hkxVertexSelectionChannel`) at `+0`.
pub fn cleanup_loaded_object_ov17(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_9358);
    }
}

// Typed from 00e01580
/// No name in the engine map: takes no arguments and returns the constant 0x010e_9358.
pub fn static_vtable_ov67(_e: &mut Engine) -> u32 {
    0x010e_9358
}

// Typed from 00e01590
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc64b9). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov46(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e015b0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc64af). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_93ac` (RTTI `hkxVertexIntDataChannel`) at `+0`.
pub fn cleanup_loaded_object_ov18(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_93ac);
    }
}

// Typed from 00e015c0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_93ac.
pub fn static_vtable_ov68(_e: &mut Engine) -> u32 {
    0x010e_93ac
}

// Typed from 00e015d0
/// No name in the engine map: a deleting destructor (`this` in `ECX`, one stack word `flags`)
/// of an object with an `hkArray`-shaped triple of 4-byte elements at `+8` (data, size,
/// capacity and flags): it releases the array's storage (size cleared, data returned through
/// the allocator's slot `0x10` unless the capacity word is negative, data cleared, capacity
/// word `0x80000000`), writes the vtable word `0102e388` and, when bit 0 of `flags` is set,
/// returns the block to the memory router's allocator (slot `8`) with the 16-bit size kept at
/// `+4`. Returns `this`. The class is unconfirmed.
pub fn destroy_and_free_if_owned_ov5(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let base = this.addr();
    super::type_info_105::release_array(e, base + 8, 4);
    e.mem.set_u32(base, 0x0102_e388);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(base + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00e01640
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6549). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov47(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e01660
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc653f). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_943c` (RTTI `hkxVertexFloatDataChannel`) at `+0`.
pub fn cleanup_loaded_object_ov19(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_943c);
    }
}

// Typed from 00e01670
/// No name in the engine map: takes no arguments and returns the constant 0x010e_943c.
pub fn static_vtable_ov69(_e: &mut Engine) -> u32 {
    0x010e_943c
}

// Typed from 00e01680
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc65b9). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov48(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e016a0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc65af). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_9494` (RTTI `hkxTriangleSelectionChannel`) at `+0`.
pub fn cleanup_loaded_object_ov20(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_9494);
    }
}

// Typed from 00e016b0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_9494.
pub fn static_vtable_ov70(_e: &mut Engine) -> u32 {
    0x010e_9494
}

// Typed from 00e016c0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6629). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov49(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e016e0
/// No name in the engine map: when `object` is not null, writes the vtable word `010e9544` and
/// runs `00cb0a70` (an `hkStringPtr` function, one stack word `extra`) on `object + 0x18` and
/// then on `object + 0x1c`. The function takes two stack words and pops none (`RET`), and
/// returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_ov24(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_9544);
        e.call(0x00cb_0a70, &args![object.addr() + 0x18, extra]);
        e.call(0x00cb_0a70, &args![object.addr() + 0x1c, extra]);
    }
}

// Typed from 00e01710
/// No name in the engine map (class unconfirmed): in a 0x2c-byte frame stores the vtable word 0x010e_9544 at
/// +0xC, runs the constructor at `00cb0a70` (argument 0) on the members at frame+0x24, 0x28 in that
/// order and returns the vtable word. Nothing is destroyed.
pub fn read_vtable_from_44_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x2c, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + 0xc, 0x010e_9544);
        e.call(0x00cb_0a70, &args![base + 0x24, 0u32]);
        e.call(0x00cb_0a70, &args![base + 0x28, 0u32]);
        e.mem.u32(base + 0xc)
    })
}

// Typed from 00e017d0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns what it returns (`EAX`). Ghidra made no function here; the address is an immediate operand at 00fc6699.
pub fn call_destructor_without_free_return_word_ov50(e: &mut Engine, object: u32) -> u32 {
    super::type_info_105::cleanup_slot(e, object)
}

// Typed from 00e017f0
/// No name in the engine map: when `object` is not null, writes the vtable word `010e95b4` and
/// runs `00cb0a70` (an `hkStringPtr` function, one stack word `extra`) on `object + 8`, then on
/// `object + 0xc` and on `object + 0x10`. The function takes two stack words and pops none
/// (`RET`), and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_ov25(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_95b4);
        e.call(0x00cb_0a70, &args![object.addr() + 0x8, extra]);
        e.call(0x00cb_0a70, &args![object.addr() + 0xc, extra]);
        e.call(0x00cb_0a70, &args![object.addr() + 0x10, extra]);
    }
}

// Typed from 00e01830
/// No name in the engine map (class unconfirmed): in a 0x2c-byte frame stores the vtable word 0x010e_95b4 at
/// +0xC, runs the constructor at `00cb0a70` (argument 0) on the members at frame+0x14, 0x18, 0x1c in that
/// order and returns the vtable word. Nothing is destroyed.
pub fn read_vtable_from_44_byte_object_ov2(e: &mut Engine) -> u32 {
    e.with_stack(0x2c, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + 0xc, 0x010e_95b4);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        e.call(0x00cb_0a70, &args![base + 0x18, 0u32]);
        e.call(0x00cb_0a70, &args![base + 0x1c, 0u32]);
        e.mem.u32(base + 0xc)
    })
}

// Typed from 00e018c0
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc6709` stores its address there.
pub fn call_destructor_without_free_return_word_ov51(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e018e0
/// Unnamed in the engine map (cdecl, two words `(object, _unused_1)`): with a non-null `object`
/// stores the vtable word 0x010e_9614 in its first word. `EAX` is `object` on every path, which is what it
/// answers. It is the finish function of a type-info record (word `+4`;
/// `hkTypeInfoRegistry::finishLoadedObject` calls it with `(object, extra)`): the start-up
/// initializer at `00fc66ff` stores its address there.
pub fn restore_vtable_ov18(e: &mut Engine, object: Ptr, _unused_1: u32) -> u32 {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_9614);
    }
    object.addr()
}

// Typed from 00e018f0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_9614.
pub fn static_vtable_ov71(_e: &mut Engine) -> u32 {
    0x010e_9614
}
