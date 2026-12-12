//! Havok type information, construction and cleanup. Numbered variants preserve
//! distinct registry entries where the class is unknown.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dfe080
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkGeometryTriangle` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_geometry_triangle_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe0b0
/// `hkTypeInfo::m_finishLoadedObjectFunction` (Xbox PDB) of the type info record for `hkGeometry` (reached only through that record). A cdecl function of two words: the loaded object and the finish flag the registry passes.
///
/// What it does:
/// an empty function (a lone `RET`) that reads neither word.
pub fn hk_geometry_finish_loaded_object(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfe0c0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkGeometry` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// tail-jumps to `00cce530` (no stack word) with `object` in `ECX`.
pub fn hk_geometry_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    e.call(0x00cc_e530, &args![object]);
}

// Typed from 00dfe0d0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkCustomAttributesAttribute` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_custom_attributes_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe0f0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkCustomAttributes` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_custom_attributes_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe110
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkContactPointMaterial` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_contact_point_material_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe130
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkContactPoint` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_contact_point_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe150
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkColor` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_color_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe170
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkClassMember` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_class_member_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe190
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkClassEnumItem` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_class_enum_item_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe1b0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkClassEnum` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_class_enum_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe1d0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkClass` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_class_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe200
/// `hkTypeInfo::m_finishLoadedObjectFunction` (Xbox PDB) of the type info record for `hkBitField` (reached only through that record). A cdecl function of two words: the loaded object and the finish flag the registry passes.
///
/// What it does:
/// an empty function (a lone `RET`) that reads neither word.
pub fn hk_bit_field_finish_loaded_object(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfe210
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkBitField` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
pub fn hk_bit_field_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    let base = object.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 8);
    e.mem.set_u32(base + 4, 0);
    if (capacity as i32) >= 0 {
        let buffer = e.mem.u32(base);
        let bytes = (capacity & 0x3fff_ffff) * 4;
        e.vcall(allocator, 0x10, &args![buffer, bytes]);
    }
    e.mem.set_u32(base + 8, 0x8000_0000);
    e.mem.set_u32(base, 0);
}

// Typed from 00dfe250
///
/// What it does:
/// when `object` is not null, calls `00ce25f0` on it (thiscall, `this` = `object`, one word = the flag, the callee pops it).
pub fn hka_ragdoll_instance_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00ce_25f0, &args![object, flag]);
    }
}

// Typed from 00dfe270
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkaRagdollInstance` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hka_ragdoll_instance_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfe280
pub fn read_vtable_from_48_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x30, |e, buffer| {
        e.call(0x00ce_25f0, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfe2b0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkaSkeletonMapper` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hka_skeleton_mapper_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfe2d0
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x010c_b864 at `+0` and runs `00ce5360` on `object + 0x10` with the flag (thiscall, the callee pops the word).
pub fn hka_skeleton_mapper_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_b864);
        e.call(0x00ce_5360, &args![object.addr() + 0x10, flag]);
    }
}

// Typed from 00dfe2f0
/// No name in the engine map (class unconfirmed): in a 0x80-byte frame stores the vtable word 0x010c_b864 at
/// its start, runs the constructor at `00ce5360` on the member at frame+0x10 (argument 0) and
/// returns the word at the start of the frame. Nothing is destroyed.
pub fn read_vtable_from_128_byte_object_ov2(e: &mut Engine) -> u32 {
    e.with_stack(0x80, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010c_b864);
        e.call(0x00ce_5360, &args![base + 0x10, 0u32]);
        e.mem.u32(base)
    })
}

// Typed from 00dfe320
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkaInterleavedUncompressedAnimation` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hka_interleaved_uncompressed_animation_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfe340
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x010e_5474 at `+0`; the flag (second word) is not read.
pub fn hka_interleaved_uncompressed_animation_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_5474);
    }
}

// Typed from 00dfe350
/// No name in the engine map: takes no arguments and returns the constant 0x010e_5474.
pub fn static_vtable_ov18(_e: &mut Engine) -> u32 {
    0x010e_5474
}

// Typed from 00dfe410
pub fn finish_using_constructor_ov10(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00e4_0ca0, &args![object.addr(), finishing]);
    }
}

// Typed from 00dfe430
pub fn call_destructor_without_free_return_word_ov12(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfe440
pub fn read_vtable_from_160_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0xa0, |e, buffer| {
        e.call(0x00e4_0ca0, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfe470
pub fn call_destructor_without_free_return_word_ov13(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfe490
pub fn restore_vtable_ov5(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_56d4);
    }
}

// Typed from 00dfe4a0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_56d4.
pub fn static_vtable_ov19(_e: &mut Engine) -> u32 {
    0x010e_56d4
}

// Typed from 00dfe4e0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns what it returns (`EAX`). Ghidra made no function here; the address is an immediate operand at 00fc3ef9.
pub fn call_destructor_without_free_return_word_ov14(e: &mut Engine, object: u32) -> u32 {
    super::type_info_105::cleanup_slot(e, object)
}

// Typed from 00dfe500
/// No name in the engine map: when `object` is not null, writes the vtable word `010e57a4` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc3eef.
pub fn restore_vtable_ov6(e: &mut Engine, object: u32, _unused_1: u32) {
    if object != 0 {
        e.mem.set_u32(object, 0x010e_57a4);
    }
}

// Typed from 00dfe510
/// No name in the engine map: takes no arguments and returns the constant 0x010e_57a4.
pub fn static_vtable_ov20(_e: &mut Engine) -> u32 {
    0x010e_57a4
}

// Typed from 00dfe590
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns what it returns (`EAX`). Ghidra made no function here; the address is an immediate operand at 00fc3f69.
pub fn call_destructor_without_free_return_word_ov15(e: &mut Engine, object: u32) -> u32 {
    super::type_info_105::cleanup_slot(e, object)
}

// Typed from 00dfe5b0
/// No name in the engine map: when `object` is not null, writes the vtable word `010e587c` and
/// runs `00cb0a70` (an `hkStringPtr` function, one stack word `extra`) on `object + 8` and then
/// on `object + 0x54`. The function takes two stack words and pops none (`RET`), and returns
/// nothing. The class is unconfirmed.
pub fn finish_using_constructor_ov11(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_587c);
        e.call(0x00cb_0a70, &args![object.addr() + 0x8, extra]);
        e.call(0x00cb_0a70, &args![object.addr() + 0x54, extra]);
    }
}

// Typed from 00dfe5e0
/// No name in the engine map (class unconfirmed): in a 0x6c-byte frame stores the vtable word 0x010e_587c at
/// +0xC, runs the constructor at `00cb0a70` (argument 0) on the members at frame+0x14, 0x60 in that
/// order and returns the vtable word. Nothing is destroyed.
pub fn read_vtable_from_108_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x6c, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + 0xc, 0x010e_587c);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        e.call(0x00cb_0a70, &args![base + 0x60, 0u32]);
        e.mem.u32(base + 0xc)
    })
}

// Typed from 00dfe670
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns what it returns (`EAX`). Ghidra made no function here; the address is an immediate operand at 00fc3fd9.
pub fn call_destructor_without_free_return_word_ov16(e: &mut Engine, object: u32) -> u32 {
    super::type_info_105::cleanup_slot(e, object)
}

// Typed from 00dfe690
/// No name in the engine map: when `object` is not null, writes the vtable word `010e58c8` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc3fcf.
pub fn restore_vtable_ov7(e: &mut Engine, object: u32, _unused_1: u32) {
    if object != 0 {
        e.mem.set_u32(object, 0x010e_58c8);
    }
}

// Typed from 00dfe6a0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_58c8.
pub fn static_vtable_ov21(_e: &mut Engine) -> u32 {
    0x010e_58c8
}

// Typed from 00dfe6e0
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc4049` stores its address there.
pub fn call_destructor_without_free_return_word_ov17(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfe700
/// Unnamed in the engine map (cdecl, two words `(object, _unused_1)`): with a non-null `object`
/// stores the vtable word 0x010e_59ac in its first word. `EAX` is `object` on every path, which is what it
/// answers. It is the finish function of a type-info record (word `+4`;
/// `hkTypeInfoRegistry::finishLoadedObject` calls it with `(object, extra)`): the start-up
/// initializer at `00fc403f` stores its address there.
pub fn restore_vtable_ov8(e: &mut Engine, object: Ptr, _unused_1: u32) -> u32 {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_59ac);
    }
    object.addr()
}

// Typed from 00dfe710
/// No name in the engine map: takes no arguments and returns the constant 0x010e_59ac.
pub fn static_vtable_ov22(_e: &mut Engine) -> u32 {
    0x010e_59ac
}

// Typed from 00dfe970
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc40d9` stores its address there.
pub fn call_destructor_without_free_return_word_ov18(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfe990
/// Unnamed in the engine map (cdecl, two words `(object, extra)`): with a non-null `object`
/// stores the vtable word 0x010e_5a58 in its first word and runs the constructor at `00cb0a70` on the
/// member at `object + 8` with `extra` (`thiscall`, one stack word). Nothing is destroyed. It
/// is the finish function of a type-info record (word `+4`): the start-up initializer at `00fc40cf`
/// stores its address there.
pub fn finish_using_constructor_ov12(e: &mut Engine, object: Ptr, extra: u32) {
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), 0x010e_5a58);
    e.call(0x00cb_0a70, &args![object.addr() + 8, extra]);
}

// Typed from 00dfe9b0
/// No name in the engine map (class unconfirmed): in a 0x30-byte frame stores the vtable word 0x010e_5a58 at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x8 (argument 0) and
/// returns the word at the start of the frame. Nothing is destroyed.
pub fn read_vtable_from_48_byte_object_ov2(e: &mut Engine) -> u32 {
    e.with_stack(0x30, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010e_5a58);
        e.call(0x00cb_0a70, &args![base + 0x8, 0u32]);
        e.mem.u32(base)
    })
}

// Typed from 00dfeaa0
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc4149` stores its address there.
pub fn call_destructor_without_free_return_word_ov19(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfeac0
/// Unnamed in the engine map (cdecl, two words `(object, extra)`): the finish function of a
/// type-info record (word `+4`; the start-up initializer at `00fc413f` stores its address there,
/// the cleanup function `00dfeaa0` follows at `+8`). Nothing happens for a null `object`.
/// Otherwise it sets the fields a chain of inlined constructors leaves, in the order they write
/// them: the vtable `010dec04`; with a non-zero `extra` the byte at `+9` is cleared; the vtable
/// `010e5ae4`; the words at `+0x1c` (`010c925c`), `+0x14` (`010debf4`) and `+0x1c` again
/// (`010debe4`); with `extra` the byte at `+9` is set to 1. Answers `object` (`EAX`).
pub fn restore_vtable_and_fields_ov2(e: &mut Engine, object: Ptr, extra: u32) -> u32 {
    let base = object.addr();
    if base == 0 {
        return 0;
    }
    e.mem.set_u32(base, 0x010d_ec04);
    if extra != 0 {
        e.mem.set_u8(base.wrapping_add(9), 0);
    }
    e.mem.set_u32(base, 0x010e_5ae4);
    e.mem.set_u32(base.wrapping_add(0x1c), 0x010c_925c);
    e.mem.set_u32(base.wrapping_add(0x14), 0x010d_ebf4);
    e.mem.set_u32(base.wrapping_add(0x1c), 0x010d_ebe4);
    if extra != 0 {
        e.mem.set_u8(base.wrapping_add(9), 1);
    }
    base
}

// Typed from 00dfeb00
/// No name in the engine map: takes no arguments and returns the constant 0x010e_5ae4.
pub fn static_vtable_ov23(_e: &mut Engine) -> u32 {
    0x010e_5ae4
}

// Typed from 00dfeb40
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc41b9` stores its address there.
pub fn call_destructor_without_free_return_word_ov20(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfeb60
/// Unnamed in the engine map (cdecl, two words `(object, _unused_1)`): with a non-null `object`
/// stores the vtable word 0x010e_5b68 in its first word. `EAX` is `object` on every path, which is what it
/// answers. It is the finish function of a type-info record (word `+4`;
/// `hkTypeInfoRegistry::finishLoadedObject` calls it with `(object, extra)`): the start-up
/// initializer at `00fc41af` stores its address there.
pub fn restore_vtable_ov9(e: &mut Engine, object: Ptr, _unused_1: u32) -> u32 {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_5b68);
    }
    object.addr()
}

// Typed from 00dfeb70
/// No name in the engine map: takes no arguments and returns the constant 0x010e_5b68.
pub fn static_vtable_ov24(_e: &mut Engine) -> u32 {
    0x010e_5b68
}

// Typed from 00dfebb0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc4229). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov21(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfebd0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc421f). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_5b4c` (RTTI `hkpVehicleManager`) at `+0`.
pub fn cleanup_loaded_object_ov10(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_5b4c);
    }
}

// Typed from 00dfebe0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_5b4c.
pub fn static_vtable_ov25(_e: &mut Engine) -> u32 {
    0x010e_5b4c
}

// Typed from 00dfebf0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc4299). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov22(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfec10
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc428f). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_5bfc` (RTTI `hkpVehicleLinearCastBatchingManager`) at `+0`.
pub fn cleanup_loaded_object_ov11(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_5bfc);
    }
}

// Typed from 00dfec20
/// No name in the engine map: takes no arguments and returns the constant 0x010e_5bfc.
pub fn static_vtable_ov26(_e: &mut Engine) -> u32 {
    0x010e_5bfc
}

// Typed from 00dfec30
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc4309). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov23(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfec50
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc4379). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov24(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfec70
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc42ff). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_5d94` (RTTI `hkpVehicleDriverInputAnalogStatus`) at `+0`.
pub fn cleanup_loaded_object_ov12(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_5d94);
    }
}

// Typed from 00dfec80
/// No name in the engine map: takes no arguments and returns the constant 0x010e_5d94.
pub fn static_vtable_ov27(_e: &mut Engine) -> u32 {
    0x010e_5d94
}

// Typed from 00dfec90
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc436f). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_5da8` (RTTI `hkpVehicleDefaultAnalogDriverInput`) at `+0`.
pub fn cleanup_loaded_object_ov13(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_5da8);
    }
}

// Typed from 00dfeca0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_5da8.
pub fn static_vtable_ov28(_e: &mut Engine) -> u32 {
    0x010e_5da8
}

// Typed from 00dfecb0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc43e9). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov25(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfecd0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc43df). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_5e9c` (RTTI `hkpVehicleDefaultVelocityDamper`) at `+0`.
pub fn cleanup_loaded_object_ov14(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_5e9c);
    }
}

// Typed from 00dfece0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_5e9c.
pub fn static_vtable_ov29(_e: &mut Engine) -> u32 {
    0x010e_5e9c
}

// Typed from 00dfecf0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc4459). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov26(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfed10
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc444f). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_5ff4` (RTTI `hkpVehicleDefaultTransmission`) at `+0`.
pub fn cleanup_loaded_object_ov15(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_5ff4);
    }
}

// Typed from 00dfed20
/// No name in the engine map: takes no arguments and returns the constant 0x010e_5ff4.
pub fn static_vtable_ov30(_e: &mut Engine) -> u32 {
    0x010e_5ff4
}

// Typed from 00dfede0
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc44c9` stores its address there.
pub fn call_destructor_without_free_return_word_ov27(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfee00
/// Unnamed in the engine map (cdecl, two words `(object, _unused_1)`): with a non-null `object`
/// stores the vtable word 0x010e_60c4 in its first word. `EAX` is `object` on every path, which is what it
/// answers. It is the finish function of a type-info record (word `+4`;
/// `hkTypeInfoRegistry::finishLoadedObject` calls it with `(object, extra)`): the start-up
/// initializer at `00fc44bf` stores its address there.
pub fn restore_vtable_ov10(e: &mut Engine, object: Ptr, _unused_1: u32) -> u32 {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_60c4);
    }
    object.addr()
}

// Typed from 00dfee10
/// No name in the engine map: takes no arguments and returns the constant 0x010e_60c4.
pub fn static_vtable_ov31(_e: &mut Engine) -> u32 {
    0x010e_60c4
}

// Typed from 00dfee80
pub fn call_destructor_without_free_return_word_ov28(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfeea0
pub fn restore_vtable_ov11(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_62a4);
    }
}

// Typed from 00dfeeb0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_62a4.
pub fn static_vtable_ov32(_e: &mut Engine) -> u32 {
    0x010e_62a4
}

// Typed from 00dfeec0
pub fn call_destructor_without_free_return_word_ov29(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfeee0
pub fn restore_vtable_ov12(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_6394);
    }
}

// Typed from 00dfeef0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_6394.
pub fn static_vtable_ov33(_e: &mut Engine) -> u32 {
    0x010e_6394
}

// Typed from 00dfef00
pub fn call_destructor_without_free_return_word_ov30(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfef20
pub fn restore_vtable_and_fields_ov3(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr() + 8, 0x010c_925c);
        e.mem.set_u32(object.addr(), 0x010d_ebf4);
        e.mem.set_u32(object.addr() + 8, 0x010d_ebe4);
    }
}

// Typed from 00dfef40
/// No name in the engine map: takes no arguments and returns the constant 0x010d_ebf4.
pub fn static_vtable_ov34(_e: &mut Engine) -> u32 {
    0x010d_ebf4
}

// Typed from 00dfef50
/// No name in the engine map: when `object` is not null, writes the vtable word `010cc2fc`, runs
/// `00cb0a70` (an `hkStringPtr` function, `this` = `object + 0x14`, one stack word `extra`) and
/// writes the vtable word `010d08f4`. The function takes two stack words and pops none (`RET`),
/// and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_and_fields_ov6(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![object.addr() + 0x14, extra]);
        e.mem.set_u32(object.addr(), 0x010d_08f4);
    }
}

// Typed from 00dfef80
pub fn call_destructor_without_free_return_word_ov31(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfef90
/// No name in the engine map (class unconfirmed): in a 0x60-byte frame stores the vtable word 0x010c_c2fc at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x14 (argument 0) and
/// returns the constant 0x010d_08f4 (the stored word is not read back). Nothing is destroyed.
pub fn read_vtable_from_96_byte_object_ov3(e: &mut Engine) -> u32 {
    e.with_stack(0x60, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        0x010d_08f4
    })
}

// Typed from 00dfefd0
pub fn call_destructor_without_free_return_word_ov32(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfeff0
pub fn restore_vtable_ov13(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_66fc);
    }
}

// Typed from 00dff000
/// No name in the engine map: takes no arguments and returns the constant 0x010e_66fc.
pub fn static_vtable_ov35(_e: &mut Engine) -> u32 {
    0x010e_66fc
}

// Typed from 00dff870
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns what it returns (`EAX`). Ghidra made no function here; the address is an immediate operand at 00fc4d89.
pub fn call_destructor_without_free_return_word_ov33(e: &mut Engine, object: u32) -> u32 {
    super::type_info_105::cleanup_slot(e, object)
}

// Typed from 00dff890
/// No name in the engine map: two stack words (cdecl, nothing popped): `object` and `extra`. When
/// `object` is not null, runs the function `00dff8d0` on it (`this` in `ECX`) with `extra` (which
/// the callee pops). Returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc4d7f.
pub fn finish_using_constructor_ov13(e: &mut Engine, object: u32, extra: u32) {
    if object != 0 {
        typed_call!(
            FAMILY,
            0x00df_f8d0,
            construct_with_vtables(e, Ptr::new(object), extra)
        );
    }
}

// Typed from 00dff8b0
pub fn read_vtable_from_64_byte_object_ov3(e: &mut Engine) -> u32 {
    e.with_stack(0x40, |e, buffer| {
        typed_call!(FAMILY, 0x00df_f8d0, construct_with_vtables(e, buffer, 0u32));
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dff8d0
/// No name in the engine map: a constructor chain that the compiler collapsed (`this` in `ECX`;
/// the one stack word is never read, `RET 4`). It writes the words at `+8`, `+0xc`, `+0x10`,
/// `+0x14` and `+0x30` with the base-class values (`010c3b80`, `010c3b98`, `010c3bac`,
/// `010c3b8c`, `0102f13c`), then the vtable word at `+0` (`010e7700`) and the five words again
/// with the final values (`010e76f4`, `010e76e0`, `010e76d4`, `010e76c8`, `010e76ac`). Returns
/// `this` (`EAX`). The class is unconfirmed.
pub fn construct_with_vtables(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 0x8, 0x010c_3b80);
    e.mem.set_u32(base + 0xc, 0x010c_3b98);
    e.mem.set_u32(base + 0x10, 0x010c_3bac);
    e.mem.set_u32(base + 0x14, 0x010c_3b8c);
    e.mem.set_u32(base + 0x30, 0x0102_f13c);
    e.mem.set_u32(base, 0x010e_7700);
    e.mem.set_u32(base + 0x8, 0x010e_76f4);
    e.mem.set_u32(base + 0xc, 0x010e_76e0);
    e.mem.set_u32(base + 0x10, 0x010e_76d4);
    e.mem.set_u32(base + 0x14, 0x010e_76c8);
    e.mem.set_u32(base + 0x30, 0x010e_76ac);
    this
}

// Typed from 00dff990
pub fn delete_from_offset_48(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00df_f930, &args![this.addr().wrapping_sub(0x30), flags])
        .u32()
}

// Typed from 00dff9a0
pub fn delete_from_offset_20_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00df_f930, &args![this.addr().wrapping_sub(0x14), flags])
        .u32()
}

// Typed from 00dff9b0
/// No name in the engine map: when `object` is not null, writes the vtable word `010cc2fc`, runs
/// `00cb0a70` (an `hkStringPtr` function, `this` = `object + 0x14`, one stack word `extra`) and
/// writes the vtable word `010d0994`. The function takes two stack words and pops none (`RET`),
/// and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_and_fields_ov7(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![object.addr() + 0x14, extra]);
        e.mem.set_u32(object.addr(), 0x010d_0994);
    }
}

// Typed from 00dff9e0
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc4df9` stores its address there.
pub fn call_destructor_without_free_return_word_ov34(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dff9f0
/// No name in the engine map (class unconfirmed): in a 0x60-byte frame stores the vtable word 0x010c_c2fc at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x14 (argument 0) and
/// returns the constant 0x010d_0994 (the stored word is not read back). Nothing is destroyed.
pub fn read_vtable_from_96_byte_object_ov4(e: &mut Engine) -> u32 {
    e.with_stack(0x60, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        0x010d_0994
    })
}

// Typed from 00dffa30
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc4e69` stores its address there.
pub fn call_destructor_without_free_return_word_ov35(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dffa50
/// Unnamed in the engine map (cdecl, two words `(object, extra)`): with a non-null `object` runs
/// `00dffa90` on it with `extra` (`thiscall`, one stack word); otherwise does nothing. It is the
/// finish function of a type-info record (word `+4`): the start-up initializer at `00fc4e5f` stores
/// its address there.
pub fn finish_using_constructor_ov14(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00df_fa90,
            construct_with_vtables_ov2(e, object, extra)
        );
    }
}

// Typed from 00dffa70
pub fn read_vtable_from_64_byte_object_ov4(e: &mut Engine) -> u32 {
    e.with_stack(0x40, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00df_fa90,
            construct_with_vtables_ov2(e, buffer, 0u32)
        );
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dffa90
/// No name in the engine map: a constructor chain that the compiler collapsed (`this` in `ECX`;
/// the one stack word is never read, `RET 4`). It writes the words at `+8`, `+0xc`, `+0x10`,
/// `+0x14` and `+0x30` with the base-class values (`010c3b80`, `010c3b98`, `010c3bac`,
/// `010c3b8c`, `010cb1e4`), then the vtable word at `+0` (`010e7874`) and the five words again
/// with the final values (`010e7868`, `010e7854`, `010e7848`, `010e783c`, `010e781c`). Returns
/// `this` (`EAX`). The class is unconfirmed.
pub fn construct_with_vtables_ov2(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 0x8, 0x010c_3b80);
    e.mem.set_u32(base + 0xc, 0x010c_3b98);
    e.mem.set_u32(base + 0x10, 0x010c_3bac);
    e.mem.set_u32(base + 0x14, 0x010c_3b8c);
    e.mem.set_u32(base + 0x30, 0x010c_b1e4);
    e.mem.set_u32(base, 0x010e_7874);
    e.mem.set_u32(base + 0x8, 0x010e_7868);
    e.mem.set_u32(base + 0xc, 0x010e_7854);
    e.mem.set_u32(base + 0x10, 0x010e_7848);
    e.mem.set_u32(base + 0x14, 0x010e_783c);
    e.mem.set_u32(base + 0x30, 0x010e_781c);
    this
}

// Typed from 00dffaf0
/// No name in the engine map: takes no arguments and returns the constant `0x0126_d658`, the
/// address of a data object.
pub fn static_vtable_ov36(_e: &mut Engine) -> u32 {
    0x0126_d658
}
