//! Havok type information, construction and cleanup. Numbered variants preserve
//! distinct registry entries where the class is unknown.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e00930
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpRemoveTerminalsMoppModifier` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_remove_terminals_mopp_modifier_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00950
///
/// What it does:
/// when `object` is not null, stores 0x010e_8894 at `+8`, the vtable address 0x010e_88b4 at `+0`, then 0x010e_88a4 at `+8`; the flag (second word) is not read.
pub fn hkp_remove_terminals_mopp_modifier_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        let base = object.addr();
        e.mem.set_u32(base + 8, 0x010e_8894);
        e.mem.set_u32(base, 0x010e_88b4);
        e.mem.set_u32(base + 8, 0x010e_88a4);
    }
}

// Typed from 00e00970
/// No name in the engine map: takes no arguments and returns the constant 0x010e_88b4.
pub fn static_vtable_ov46(_e: &mut Engine) -> u32 {
    0x010e_88b4
}

// Typed from 00e009c0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpPlaneShape` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_plane_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e009e0
/// `hkTypeInfo::m_finishLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpPlaneShape` (reached only through that record). A cdecl function of two words: the loaded object and the finish flag the registry passes.
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x0103_05a8 at `+0`, then (only with a non-zero flag) 0 at `+0xc`, then the vtable address 0x010d_0e18 at `+0` and 0x1c at `+0xc`.
pub fn hkp_plane_shape_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let base = object.addr();
    e.mem.set_u32(base, 0x0103_05a8);
    if flag != 0 {
        e.mem.set_u32(base + 0xc, 0);
    }
    e.mem.set_u32(base, 0x010d_0e18);
    e.mem.set_u32(base + 0xc, 0x1c);
}

// Typed from 00e00a10
/// No name in the engine map: takes no arguments and returns the constant 0x010d_0e18.
pub fn static_vtable_ov47(_e: &mut Engine) -> u32 {
    0x010d_0e18
}

// Typed from 00e00a20
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpNullCollisionFilter` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_null_collision_filter_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00a40
///
/// What it does:
/// when `object` is not null, runs `00e00a80` on it (thiscall, `this` = `object`, one word = the flag, the callee pops it); the callee is in this file.
pub fn hkp_null_collision_filter_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00e0_0a80,
            construct_with_vtables_ov5(e, object, flag)
        );
    }
}

// Typed from 00e00a60
pub fn read_vtable_from_48_byte_object_ov4(e: &mut Engine) -> u32 {
    e.with_stack(0x30, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00e0_0a80,
            construct_with_vtables_ov5(e, buffer, 0u32)
        );
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00e00a80
/// No name in the engine map: a constructor chain that the compiler collapsed (`this` in `ECX`,
/// one stack word `mode`). It writes the words at `+8`, `+0xc`, `+0x10` and `+0x14` with the
/// base-class values (`010c3b80`, `010c3b98`, `010c3bac`, `010c3b8c`), then the vtable word at
/// `+0` (`010c646c`) and the four words again with the final values (`010c6460`, `010c644c`,
/// `010c6440`, `010c6434`); when `mode` is not zero it sets `+0x20` to 1. Returns `this`
/// (`EAX`). The class is unconfirmed.
pub fn construct_with_vtables_ov5(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 0x8, 0x010c_3b80);
    e.mem.set_u32(base + 0xc, 0x010c_3b98);
    e.mem.set_u32(base + 0x10, 0x010c_3bac);
    e.mem.set_u32(base + 0x14, 0x010c_3b8c);
    e.mem.set_u32(base, 0x010c_646c);
    e.mem.set_u32(base + 0x8, 0x010c_6460);
    e.mem.set_u32(base + 0xc, 0x010c_644c);
    e.mem.set_u32(base + 0x10, 0x010c_6440);
    e.mem.set_u32(base + 0x14, 0x010c_6434);
    if mode != 0 {
        e.mem.set_u32(base + 0x20, 1);
    }
    this
}

// Typed from 00e00ae0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpMultiSphereShape` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_multi_sphere_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00b00
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x0103_05a8 at `+0`, then (only with a non-zero flag) 0 at `+0xc`, then the vtable address 0x010c_e4bc at `+0` and 0x15 at `+0xc`.
pub fn hkp_multi_sphere_shape_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let base = object.addr();
    e.mem.set_u32(base, 0x0103_05a8);
    if flag != 0 {
        e.mem.set_u32(base + 0xc, 0);
    }
    e.mem.set_u32(base, 0x010c_e4bc);
    e.mem.set_u32(base + 0xc, 0x15);
}

// Typed from 00e00b30
/// No name in the engine map: takes no arguments and returns the constant 0x010c_e4bc.
pub fn static_vtable_ov48(_e: &mut Engine) -> u32 {
    0x010c_e4bc
}

// Typed from 00e00b40
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpGroupFilter` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_group_filter_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00b60
/// `hkTypeInfo::m_finishLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpGroupFilter` (reached only through that record). A cdecl function of two words: the loaded object and the finish flag the registry passes.
///
/// What it does:
/// when `object` is not null, runs `00e00ba0` on it (thiscall, `this` = `object`, one word = the flag, the callee pops it); the callee is in this file.
pub fn hkp_group_filter_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00e0_0ba0,
            construct_with_vtables_ov6(e, object, flag)
        );
    }
}

// Typed from 00e00b80
pub fn read_vtable_from_256_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x100, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00e0_0ba0,
            construct_with_vtables_ov6(e, buffer, 0u32)
        );
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00e00ba0
/// No name in the engine map: a constructor chain that the compiler collapsed (`this` in `ECX`,
/// one stack word `mode`). It writes the words at `+8`, `+0xc`, `+0x10` and `+0x14` with the
/// base-class values (`010c3b80`, `010c3b98`, `010c3bac`, `010c3b8c`), then the vtable word at
/// `+0` (`010e8a6c`) and the four words again with the final values (`010e8a60`, `010e8a4c`,
/// `010e8a40`, `010e8a34`); when `mode` is not zero it sets `+0x20` to 2. Returns `this`
/// (`EAX`). The class is unconfirmed.
pub fn construct_with_vtables_ov6(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 0x8, 0x010c_3b80);
    e.mem.set_u32(base + 0xc, 0x010c_3b98);
    e.mem.set_u32(base + 0x10, 0x010c_3bac);
    e.mem.set_u32(base + 0x14, 0x010c_3b8c);
    e.mem.set_u32(base, 0x010e_8a6c);
    e.mem.set_u32(base + 0x8, 0x010e_8a60);
    e.mem.set_u32(base + 0xc, 0x010e_8a4c);
    e.mem.set_u32(base + 0x10, 0x010e_8a40);
    e.mem.set_u32(base + 0x14, 0x010e_8a34);
    if mode != 0 {
        e.mem.set_u32(base + 0x20, 2);
    }
    this
}

// Typed from 00e00c00
pub fn delete_from_offset_16(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    // The destructor reads the low byte, but the thunk forwards the entire stack word.
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY, 0x00e0_0c40, destroy_and_free_if_owned_ov3(e, base, flags.to_le_bytes()[0]); words base, flags)
    .addr()
}

// Typed from 00e00c10
pub fn delete_from_offset_20_ov3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    // The destructor reads the low byte, but the thunk forwards the entire stack word.
    let base = Ptr::new(this.addr().wrapping_sub(0x14));
    typed_call!(FAMILY, 0x00e0_0c40, destroy_and_free_if_owned_ov3(e, base, flags.to_le_bytes()[0]); words base, flags)
    .addr()
}

// Typed from 00e00c20
pub fn delete_from_offset_8_ov3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    // The destructor reads the low byte, but the thunk forwards the entire stack word.
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY, 0x00e0_0c40, destroy_and_free_if_owned_ov3(e, base, flags.to_le_bytes()[0]); words base, flags)
    .addr()
}

// Typed from 00e00c30
pub fn delete_from_offset_12_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    // The destructor reads the low byte, but the thunk forwards the entire stack word.
    let base = Ptr::new(this.addr().wrapping_sub(0xc));
    typed_call!(FAMILY, 0x00e0_0c40, destroy_and_free_if_owned_ov3(e, base, flags.to_le_bytes()[0]); words base, flags)
    .addr()
}

// Typed from 00e00c40
/// Deleting destructor: runs the base destructor (`0x00e4_8a80`) on `this` and, when bit 0 of
/// `flags` is set, returns the block to the memory router's allocator (slot `8`) with the
/// 16-bit size kept at `this + 4`. Returns `this`. The class is unconfirmed.
pub fn destroy_and_free_if_owned_ov3(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e4_8a80, &args![this]);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00e00c70
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpFastMeshShape` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_fast_mesh_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00c90
/// No name in the engine map: when `object` is not null, runs `00dcd380` on it with the stack
/// word `mode` (the callee pops it), writes the vtable words `010e8ab0` at `+0` and `010e8a90`
/// at `+0x10`, and when `mode` is not zero sets `+0xc` to `0x17`. The function takes two stack
/// words and pops none (`RET`), and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_and_fields_ov10(e: &mut Engine, object: Ptr, mode: u32) {
    if !object.is_null() {
        let base = object.addr();
        e.call(0x00dc_d380, &args![object, mode]);
        e.mem.set_u32(base, 0x010e_8ab0);
        e.mem.set_u32(base + 0x10, 0x010e_8a90);
        if mode != 0 {
            e.mem.set_u32(base + 0xc, 0x17);
        }
    }
}

// Typed from 00e00cd0
/// No name in the engine map (class unconfirmed): builds a temporary object in a 0x60-byte frame with
/// the constructor at `00dcd380` (`this` = the frame, one argument 0), does not destroy it and returns
/// the constant 0x010e_8ab0 (the word the constructor stored is not read back).
pub fn read_vtable_from_96_byte_object_ov6(e: &mut Engine) -> u32 {
    e.with_stack(0x60, |e, record| {
        e.call(0x00dc_d380, &args![record, 0u32]);
    });
    0x010e_8ab0
}

// Typed from 00e00cf0
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpDefaultConvexListFilter` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_default_convex_list_filter_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00d10
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x010c_63cc at `+0`; the flag (second word) is not read.
pub fn hkp_default_convex_list_filter_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_63cc);
    }
}

// Typed from 00e00d20
/// No name in the engine map: takes no arguments and returns the constant 0x010c_63cc.
pub fn static_vtable_ov49(_e: &mut Engine) -> u32 {
    0x010c_63cc
}

// Typed from 00e00d30
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpCylinderShape` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_cylinder_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00d50
///
/// What it does:
/// when `object` is not null, calls `00d57b20` on it (thiscall, `this` = `object`, one word = the flag, the callee pops it).
pub fn hkp_cylinder_shape_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00d5_7b20, &args![object, flag]);
    }
}

// Typed from 00e00d70
pub fn read_vtable_from_96_byte_object_ov7(e: &mut Engine) -> u32 {
    e.with_stack(0x60, |e, buffer| {
        e.call(0x00d5_7b20, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00e00d90
/// `hkTypeInfo::m_cleanupLoadedObjectFunction` (Xbox PDB) of the type info record for `hkpConvexVerticesConnectivity` (reached only through that record). A cdecl function of one word: the loaded object.
///
/// What it does:
/// calls the object's virtual function at vtable offset 0 with one word, 0 (no null check).
pub fn hkp_convex_vertices_connectivity_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00db0
///
/// What it does:
/// when `object` is not null, stores the vtable address 0x010e_8d8c at `+0`; the flag (second word) is not read.
pub fn hkp_convex_vertices_connectivity_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_8d8c);
    }
}

// Typed from 00e00dc0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_8d8c.
pub fn static_vtable_ov50(_e: &mut Engine) -> u32 {
    0x010e_8d8c
}
