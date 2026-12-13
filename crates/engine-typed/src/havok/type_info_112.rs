//! Havok type information, construction and cleanup. Numbered variants preserve
//! distinct registry entries where the class is unknown.
use engine_core::prelude::*;

// Typed from 00e019d0
pub fn call_destructor_without_free_return_word_ov52(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e019f0
pub fn restore_vtable_ov30(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_350c);
    }
}

// Typed from 00e01a00
/// No name in the engine map: takes no arguments and returns the constant 0x010e_350c.
pub fn static_vtable_ov86(_e: &mut Engine) -> u32 {
    0x010e_350c
}

// Typed from 00e01a10
pub fn call_destructor_without_free_return_word_ov53(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e01a30
pub fn restore_vtable_ov31(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_96c8);
    }
}

// Typed from 00e01a40
/// No name in the engine map: takes no arguments and returns the constant 0x010e_96c8.
pub fn static_vtable_ov87(_e: &mut Engine) -> u32 {
    0x010e_96c8
}

// Typed from 00e01af0
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc6859` stores its address there.
pub fn call_destructor_without_free_return_word_ov54(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e01b10
/// Unnamed in the engine map (cdecl, two words `(object, _unused_1)`): with a non-null `object`
/// stores the vtable word 0x010e_977c in its first word. `EAX` is `object` on every path, which is what it
/// answers. It is the finish function of a type-info record (word `+4`;
/// `hkTypeInfoRegistry::finishLoadedObject` calls it with `(object, extra)`): the start-up
/// initializer at `00fc684f` stores its address there.
pub fn restore_vtable_ov32(e: &mut Engine, object: Ptr, _unused_1: u32) -> u32 {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_977c);
    }
    object.addr()
}

// Typed from 00e01b20
/// No name in the engine map: takes no arguments and returns the constant 0x010e_977c.
pub fn static_vtable_ov88(_e: &mut Engine) -> u32 {
    0x010e_977c
}

// Typed from 00e01c10
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns what it returns (`EAX`). Ghidra made no function here; the address is an immediate operand at 00fc68d9.
pub fn call_destructor_without_free_return_word_ov55(e: &mut Engine, object: u32) -> u32 {
    super::type_info_105::cleanup_slot(e, object)
}

// Typed from 00e01c30
/// No name in the engine map: when `object` is not null, writes the vtable word `010e99d8` and
/// runs `00cb0a70` (an `hkStringPtr` function, one stack word `extra`) on `object + 8` and then
/// on `object + 0xc`. The function takes two stack words and pops none (`RET`), and returns
/// nothing. The class is unconfirmed.
pub fn finish_using_constructor_ov34(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_99d8);
        e.call(0x00cb_0a70, &args![object.addr() + 0x8, extra]);
        e.call(0x00cb_0a70, &args![object.addr() + 0xc, extra]);
    }
}

// Typed from 00e01c60
/// No name in the engine map (class unconfirmed): in a 0xbc-byte frame stores the vtable word 0x010e_99d8 at
/// +0xC, runs the constructor at `00cb0a70` (argument 0) on the members at frame+0x14, 0x18 in that
/// order and returns the vtable word. Nothing is destroyed.
pub fn read_vtable_from_188_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0xbc, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + 0xc, 0x010e_99d8);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        e.call(0x00cb_0a70, &args![base + 0x18, 0u32]);
        e.mem.u32(base + 0xc)
    })
}

// Typed from 00e01cd0
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc6949` stores its address there.
pub fn call_destructor_without_free_return_word_ov56(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e01cf0
/// Unnamed in the engine map (cdecl, two words `(object, extra)`): with a non-null `object`
/// stores the vtable word 0x010e_9a34 in its first word and runs the constructor at `00cb0a70` on the
/// member at `object + 0x20` with `extra` (`thiscall`, one stack word). Nothing is destroyed. It
/// is the finish function of a type-info record (word `+4`): the start-up initializer at `00fc693f`
/// stores its address there.
pub fn finish_using_constructor_ov35(e: &mut Engine, object: Ptr, extra: u32) {
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), 0x010e_9a34);
    e.call(0x00cb_0a70, &args![object.addr() + 0x20, extra]);
}

// Typed from 00e01d10
/// No name in the engine map (class unconfirmed): in a 0x30-byte frame stores the vtable word 0x010e_9a34 at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x20 (argument 0) and
/// returns the word at the start of the frame. Nothing is destroyed.
pub fn read_vtable_from_48_byte_object_ov8(e: &mut Engine) -> u32 {
    e.with_stack(0x30, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010e_9a34);
        e.call(0x00cb_0a70, &args![base + 0x20, 0u32]);
        e.mem.u32(base)
    })
}

// Typed from 00e01e00
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc69b9` stores its address there.
pub fn call_destructor_without_free_return_word_ov57(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e01e20
/// Unnamed in the engine map (cdecl, two words `(object, extra)`): with a non-null `object` runs
/// `00e4ad00` on it with `extra` (`thiscall`, one stack word); otherwise does nothing. It is the
/// finish function of a type-info record (word `+4`): the start-up initializer at `00fc6a1f` stores
/// its address there.
pub fn finish_using_constructor_ov36(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.call(0x00e4_ad00, &args![object, extra]);
    }
}

// Typed from 00e01e40
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc6a29` stores its address there.
pub fn call_destructor_without_free_return_word_ov58(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e01e50
pub fn read_vtable_from_32_byte_object_ov5(e: &mut Engine) -> u32 {
    e.with_stack(0x20, |e, buffer| {
        e.call(0x00e4_ad00, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00e01e80
/// No name in the engine map: when `object` is not null, writes the vtable word `010e9acc` and
/// runs `00cb0a70` (an `hkStringPtr` function, one stack word `extra`) on `object + 0x14` and
/// then on `object + 0x18`. The function takes two stack words and pops none (`RET`), and
/// returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_ov37(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_9acc);
        e.call(0x00cb_0a70, &args![object.addr() + 0x14, extra]);
        e.call(0x00cb_0a70, &args![object.addr() + 0x18, extra]);
    }
}

// Typed from 00e01eb0
/// No name in the engine map (class unconfirmed): in a 0x2c-byte frame stores the vtable word 0x010e_9acc at
/// +0xC, runs the constructor at `00cb0a70` (argument 0) on the members at frame+0x20, 0x24 in that
/// order and returns the vtable word. Nothing is destroyed.
pub fn read_vtable_from_44_byte_object_ov3(e: &mut Engine) -> u32 {
    e.with_stack(0x2c, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + 0xc, 0x010e_9acc);
        e.call(0x00cb_0a70, &args![base + 0x20, 0u32]);
        e.call(0x00cb_0a70, &args![base + 0x24, 0u32]);
        e.mem.u32(base + 0xc)
    })
}

// Typed from 00e01f30
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc6a99` stores its address there.
pub fn call_destructor_without_free_return_word_ov59(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e01f50
/// Unnamed in the engine map (cdecl, two words `(object, _unused_1)`): with a non-null `object`
/// stores the vtable word 0x010e_9b7c in its first word. `EAX` is `object` on every path, which is what it
/// answers. It is the finish function of a type-info record (word `+4`;
/// `hkTypeInfoRegistry::finishLoadedObject` calls it with `(object, extra)`): the start-up
/// initializer at `00fc6a8f` stores its address there.
pub fn restore_vtable_ov33(e: &mut Engine, object: Ptr, _unused_1: u32) -> u32 {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_9b7c);
    }
    object.addr()
}

// Typed from 00e01f60
/// No name in the engine map: takes no arguments and returns the constant 0x010e_9b7c.
pub fn static_vtable_ov89(_e: &mut Engine) -> u32 {
    0x010e_9b7c
}

// Typed from 00e020c0
pub fn finish_using_constructor_ov38(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00e4_ae80, &args![object.addr(), finishing]);
    }
}

// Typed from 00e020e0
pub fn call_destructor_without_free_return_word_ov60(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e020f0
pub fn read_vtable_from_32_byte_object_ov6(e: &mut Engine) -> u32 {
    e.with_stack(0x20, |e, buffer| {
        e.call(0x00e4_ae80, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00e02120
pub fn call_destructor_without_free_return_word_ov61(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e02140
/// No name in the engine map: when `object` is not null, writes the vtable word `010e9ccc` and
/// runs `00cb0a70` (an `hkStringPtr` function, one stack word `extra`) on `object + 8`, then on
/// `object + 0x10`, `object + 0x14` and `object + 0x18`. The function takes two stack words and
/// pops none (`RET`), and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_ov39(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_9ccc);
        e.call(0x00cb_0a70, &args![object.addr() + 0x8, extra]);
        e.call(0x00cb_0a70, &args![object.addr() + 0x10, extra]);
        e.call(0x00cb_0a70, &args![object.addr() + 0x14, extra]);
        e.call(0x00cb_0a70, &args![object.addr() + 0x18, extra]);
    }
}

// Typed from 00e02180
/// No name in the engine map (class unconfirmed): in a 0x3c-byte frame stores the vtable word 0x010e_9ccc at
/// +0xC, runs the constructor at `00cb0a70` (argument 0) on the members at frame+0x14, 0x1c, 0x20, 0x24 in that
/// order and returns the vtable word. Nothing is destroyed.
pub fn read_vtable_from_60_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x3c, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + 0xc, 0x010e_9ccc);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        e.call(0x00cb_0a70, &args![base + 0x1c, 0u32]);
        e.call(0x00cb_0a70, &args![base + 0x20, 0u32]);
        e.call(0x00cb_0a70, &args![base + 0x24, 0u32]);
        e.mem.u32(base + 0xc)
    })
}

// Typed from 00e02260
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc6c29` stores its address there.
pub fn call_destructor_without_free_return_word_ov62(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e02280
/// Unnamed in the engine map (cdecl, two words `(object, extra)`): with a non-null `object`
/// stores the vtable word 0x010e_9dec in its first word and runs the constructor at `00cb0a70` on the
/// member at `object + 8` with `extra` (`thiscall`, one stack word). Nothing is destroyed. It
/// is the finish function of a type-info record (word `+4`): the start-up initializer at `00fc6c1f`
/// stores its address there.
pub fn finish_using_constructor_ov40(e: &mut Engine, object: Ptr, extra: u32) {
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), 0x010e_9dec);
    e.call(0x00cb_0a70, &args![object.addr() + 8, extra]);
}

// Typed from 00e022a0
/// No name in the engine map (class unconfirmed): in a 0x20-byte frame stores the vtable word 0x010e_9dec at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x8 (argument 0) and
/// returns the word at the start of the frame. Nothing is destroyed.
pub fn read_vtable_from_32_byte_object_ov7(e: &mut Engine) -> u32 {
    e.with_stack(0x20, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010e_9dec);
        e.call(0x00cb_0a70, &args![base + 0x8, 0u32]);
        e.mem.u32(base)
    })
}

// Typed from 00e02340
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc6cb9` stores its address there.
pub fn call_destructor_without_free_return_word_ov63(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e02360
/// Unnamed in the engine map (cdecl, two words `(object, _unused_1)`): with a non-null `object`
/// stores the vtable word 0x010e_9e74 in its first word. `EAX` is `object` on every path, which is what it
/// answers. It is the finish function of a type-info record (word `+4`;
/// `hkTypeInfoRegistry::finishLoadedObject` calls it with `(object, extra)`): the start-up
/// initializer at `00fc6caf` stores its address there.
pub fn restore_vtable_ov34(e: &mut Engine, object: Ptr, _unused_1: u32) -> u32 {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_9e74);
    }
    object.addr()
}

// Typed from 00e02370
/// No name in the engine map: takes no arguments and returns the constant 0x010e_9e74.
pub fn static_vtable_ov90(_e: &mut Engine) -> u32 {
    0x010e_9e74
}

// Typed from 00e02380
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc6d49` stores its address there.
pub fn call_destructor_without_free_return_word_ov64(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e023a0
/// Unnamed in the engine map (cdecl, two words `(object, _unused_1)`): with a non-null `object`
/// stores the vtable word 0x010e_9f48 in its first word. `EAX` is `object` on every path, which is what it
/// answers. It is the finish function of a type-info record (word `+4`;
/// `hkTypeInfoRegistry::finishLoadedObject` calls it with `(object, extra)`): the start-up
/// initializer at `00fc6d3f` stores its address there.
pub fn restore_vtable_ov35(e: &mut Engine, object: Ptr, _unused_1: u32) -> u32 {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_9f48);
    }
    object.addr()
}

// Typed from 00e023b0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_9f48.
pub fn static_vtable_ov91(_e: &mut Engine) -> u32 {
    0x010e_9f48
}

// Typed from 00e02460
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6db9). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov65(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e02480
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6daf). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_9fa4` (RTTI `hkxEdgeSelectionChannel`) at `+0`.
pub fn cleanup_loaded_object_ov22(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_9fa4);
    }
}

// Typed from 00e02490
/// No name in the engine map: takes no arguments and returns the constant 0x010e_9fa4.
pub fn static_vtable_ov92(_e: &mut Engine) -> u32 {
    0x010e_9fa4
}

// Typed from 00e024a0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6e29). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov66(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e024c0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6e1f). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_a0a4` (RTTI `hkxCamera`) at `+0`.
pub fn cleanup_loaded_object_ov23(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_a0a4);
    }
}

// Typed from 00e024d0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_a0a4.
pub fn static_vtable_ov93(_e: &mut Engine) -> u32 {
    0x010e_a0a4
}

// Typed from 00e024e0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6e99). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov67(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e02500
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6e8f). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_310c` (RTTI `hkxAttributeHolder`) at `+0`.
pub fn cleanup_loaded_object_ov24(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_310c);
    }
}

// Typed from 00e02510
/// No name in the engine map: takes no arguments and returns the constant 0x010e_310c.
pub fn static_vtable_ov94(_e: &mut Engine) -> u32 {
    0x010e_310c
}

// Typed from 00e02520
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6f19). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov68(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e02540
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6f0f). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_a10c` (RTTI `hkxAnimatedVector`) at `+0`.
pub fn cleanup_loaded_object_ov25(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_a10c);
    }
}

// Typed from 00e02550
/// No name in the engine map: takes no arguments and returns the constant 0x010e_a10c.
pub fn static_vtable_ov95(_e: &mut Engine) -> u32 {
    0x010e_a10c
}

// Typed from 00e02560
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6f89). Cdecl `(object)`: calls the first
/// virtual slot of `object` (`[[object]]`, the destructor entry in the Xbox PDB's class listings)
/// with the one stack word 0 and answers that call's result.
pub fn call_destructor_without_free_return_word_ov69(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e02580
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: imm 00fc6f7f). Cdecl `(object)`: does nothing for a
/// null `object`; otherwise stores the vtable word `0x010e_a154` (RTTI `hkxAnimatedQuaternion`) at `+0`.
pub fn cleanup_loaded_object_ov26(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_a154);
    }
}

// Typed from 00e02590
/// No name in the engine map: takes no arguments and returns the constant 0x010e_a154.
pub fn static_vtable_ov96(_e: &mut Engine) -> u32 {
    0x010e_a154
}

// Typed from 00e02610
/// Unnamed in the engine map (cdecl, one word `object`): calls the object's virtual function at
/// vtable offset 0 (the destructor) with the one stack word 0 and answers what it answers. It is
/// the cleanup function of a type-info record (word `+8`; `hkTypeInfoRegistry::cleanupLoadedObject`
/// calls it with `(object)`): the start-up initializer at `00fc7009` stores its address there.
pub fn call_destructor_without_free_return_word_ov70(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e02630
/// Unnamed in the engine map (cdecl, two words `(object, _unused_1)`): with a non-null `object`
/// stores the vtable word 0x010e_a188 in its first word. `EAX` is `object` on every path, which is what it
/// answers. It is the finish function of a type-info record (word `+4`;
/// `hkTypeInfoRegistry::finishLoadedObject` calls it with `(object, extra)`): the start-up
/// initializer at `00fc6fff` stores its address there.
pub fn restore_vtable_ov36(e: &mut Engine, object: Ptr, _unused_1: u32) -> u32 {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_a188);
    }
    object.addr()
}

// Typed from 00e02640
/// No name in the engine map: takes no arguments and returns the constant 0x010e_a188.
pub fn static_vtable_ov97(_e: &mut Engine) -> u32 {
    0x010e_a188
}

// Typed from 00e026c0
pub fn call_destructor_without_free_return_word_ov71(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e026e0
pub fn restore_vtable_ov37(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_a1ac);
    }
}

// Typed from 00e026f0
/// No name in the engine map: takes no arguments and returns the constant 0x010e_a1ac.
pub fn static_vtable_ov98(_e: &mut Engine) -> u32 {
    0x010e_a1ac
}

// Typed from 00e02700
pub fn finish_using_constructor_ov41(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00e4_af80, &args![object.addr(), finishing]);
    }
}

// Typed from 00e02720
pub fn call_destructor_without_free_return_word_ov72(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e02730
/// No name in the engine map (class unconfirmed): builds a temporary object in a 0x20-byte frame with
/// the constructor at `00e4af80` (`this` = the frame, one argument 0) and returns the word at the
/// start of the object, the vtable pointer the constructor stored there. The temporary is not
/// destroyed.
pub fn read_vtable_from_32_byte_object_ov8(e: &mut Engine) -> u32 {
    e.with_stack(0x20, |e, record| {
        e.call(0x00e4_af80, &args![record, 0u32]);
        e.mem.u32(record.addr())
    })
}

// Typed from 00e02760
pub fn call_destructor_without_free_return_word_ov73(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00e02780
pub fn restore_vtable_and_fields_ov18(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u16(object.addr() + 6, 1);
        e.mem.set_u32(object.addr(), 0x010c_9314);
    }
}

// Typed from 00e027a0
/// No name in the engine map: takes no arguments and returns the constant 0x010c_9314.
pub fn static_vtable_ov99(_e: &mut Engine) -> u32 {
    0x010c_9314
}
