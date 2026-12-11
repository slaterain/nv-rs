//! Havok type information, construction and cleanup. Numbered variants preserve
//! distinct registry entries where the class is unknown.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e000a0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc53d9.
pub fn call_destructor_without_free(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e000c0
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null, runs `00d50c00` on it (`this` in `ECX`, `extra` pushed and popped by the
/// callee); returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc53cf.
pub fn finish_using_constructor_ov15(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.call(0x00d5_0c00, &args![object, extra]);
    }
}

// Typed from 00e000e0
pub fn read_vtable_from_96_byte_object_ov5(e: &mut Engine) -> u32 {
    e.with_stack(0x60, |e, buffer| {
        e.call(0x00d5_0c00, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00e00100
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5449.
pub fn call_destructor_without_free_ov2(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00120
/// No name in the engine map: two stack words `object` and `mode` (cdecl, nothing popped). When
/// `object` is not null it writes the vtable word `010c59f4` at its start; when `mode` is not zero it
/// then stores the high 16 bits of the float 1.0 (`FLD1`, `FSTP` into the stack slot of the first
/// argument, `SAR 16`), `0x3f80`, in the 16-bit word at `+0x11e`; and it ends with the vtable word
/// `010c6cdc`. Returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc543f.
pub fn restore_vtable_and_fields_ov4(e: &mut Engine, object: Ptr, mode: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x010c_59f4);
        if mode != 0 {
            e.mem.set_u16(base + 0x11e, 0x3f80);
        }
        e.mem.set_u32(base, 0x010c_6cdc);
    }
}

// Typed from 00e00150
/// No name in the engine map: takes no arguments and returns the constant 0x010c_6cdc.
pub fn static_vtable_ov37(_e: &mut Engine) -> u32 {
    0x010c_6cdc
}

// Typed from 00e00160
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc54b9.
pub fn call_destructor_without_free_ov3(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00180
/// No name in the engine map: when `object` is not null, writes the vtable word `010e81a4` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc54af.
pub fn restore_vtable_ov14(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_81a4);
    }
}

// Typed from 00e00190
/// No name in the engine map: takes no arguments and returns the constant 0x010e_81a4.
pub fn static_vtable_ov38(_e: &mut Engine) -> u32 {
    0x010e_81a4
}

// Typed from 00e001a0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5529.
pub fn call_destructor_without_free_ov4(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e001c0
/// No name in the engine map: when `object` is not null, writes the vtable word `010cc2fc`, runs
/// `00cb0a70` (an `hkStringPtr` function, `this` = `object + 0x14`, one stack word `extra`) and
/// writes the vtable word `010d79c4`. The function takes two stack words and pops none (`RET`),
/// and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_and_fields_ov8(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![object.addr() + 0x14, extra]);
        e.mem.set_u32(object.addr(), 0x010d_79c4);
    }
}

// Typed from 00e001f0
/// No name in the engine map (class unconfirmed): in a 0x20-byte frame stores the vtable word 0x010c_c2fc at
/// its start, runs the constructor at `00cb0a70` on the member at frame+0x14 (argument 0) and
/// returns the constant 0x010d_79c4 (the stored word is not read back). Nothing is destroyed.
pub fn read_vtable_from_32_byte_object_ov3(e: &mut Engine) -> u32 {
    e.with_stack(0x20, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010c_c2fc);
        e.call(0x00cb_0a70, &args![base + 0x14, 0u32]);
        0x010d_79c4
    })
}

// Typed from 00e00220
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5599.
pub fn call_destructor_without_free_ov5(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00240
/// No name in the engine map: when `object` is not null, writes the vtable word `010cc040`, the
/// 16-bit words `0x8000` at `+0x26` and 0 at `+0x24`, the word 0 at `+0x20`, runs `00cb0a70`
/// (an `hkStringPtr` function, `this` = `object + 0x28`, one stack word `extra`), writes
/// `0xfffffff0` at `+0x34` and the vtable word `010d79e8`. The function takes two stack words and
/// pops none (`RET`), and returns nothing. The class is unconfirmed.
pub fn finish_using_constructor_and_fields_ov9(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        let base = object.addr();
        e.mem.set_u32(base, 0x010c_c040);
        e.mem.set_u16(base + 0x26, 0x8000);
        e.mem.set_u32(base + 0x20, 0);
        e.mem.set_u16(base + 0x24, 0);
        e.call(0x00cb_0a70, &args![base + 0x28, extra]);
        e.mem.set_u32(base + 0x34, 0xffff_fff0);
        e.mem.set_u32(base, 0x010d_79e8);
    }
}

// Typed from 00e00290
/// No name in the engine map (class unconfirmed): in a 0x50-byte frame zeroes the `u16` at +0x24, stores
/// the vtable word 0x010c_c040 at the start, 0 at +0x20 and 0x8000 in the `u16` at +0x26, runs the
/// constructor at `00cb0a70` on the member at frame+0x28 (argument 0) and returns the constant 0x010d_79e8 (the stored word is not read back).
pub fn read_vtable_from_80_byte_object_ov3(e: &mut Engine) -> u32 {
    e.with_stack(0x50, |e, frame| {
        let base = frame.addr();
        e.mem.set_u16(base + 0x24, 0);
        e.mem.set_u32(base, 0x010c_c040);
        e.mem.set_u32(base + 0x20, 0);
        e.mem.set_u16(base + 0x26, 0x8000);
        e.call(0x00cb_0a70, &args![base + 0x28, 0u32]);
        0x010d_79e8
    })
}

// Typed from 00e002d0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5609.
pub fn call_destructor_without_free_ov6(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e002f0
/// No name in the engine map: two stack words `object` and `mode` (cdecl, nothing popped). When
/// `object` is not null it writes the vtable word `010c59f4` at its start; when `mode` is not zero it
/// then stores the high 16 bits of the float 1.0 (`FLD1`, `FSTP` into the stack slot of the first
/// argument, `SAR 16`), `0x3f80`, in the 16-bit word at `+0x11e`; and it ends with the vtable word
/// `010c6ea4`. Returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc55ff.
pub fn restore_vtable_and_fields_ov5(e: &mut Engine, object: Ptr, mode: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x010c_59f4);
        if mode != 0 {
            e.mem.set_u16(base + 0x11e, 0x3f80);
        }
        e.mem.set_u32(base, 0x010c_6ea4);
    }
}

// Typed from 00e00320
/// No name in the engine map: takes no arguments and returns the constant 0x010c_6ea4.
pub fn static_vtable_ov39(_e: &mut Engine) -> u32 {
    0x010c_6ea4
}

// Typed from 00e00330
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5699.
pub fn call_destructor_without_free_ov7(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00350
/// No name in the engine map: when `object` is not null, writes the vtable word `010e83b4` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc568f.
pub fn restore_vtable_ov15(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_83b4);
    }
}

// Typed from 00e00360
/// No name in the engine map: takes no arguments and returns the constant 0x010e_83b4.
pub fn static_vtable_ov40(_e: &mut Engine) -> u32 {
    0x010e_83b4
}

// Typed from 00e00370
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5719.
pub fn call_destructor_without_free_ov8(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00390
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null, runs `00e003d0` on it (`this` in `ECX`, `extra` pushed and popped by the
/// callee); returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc570f.
pub fn finish_using_constructor_ov16(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        typed_call!(FAMILY, 0x00e0_03d0, construct_with_arrays(e, object, extra));
    }
}

// Typed from 00e003b0
pub fn read_vtable_from_368_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x170, |e, buffer| {
        typed_call!(FAMILY, 0x00e0_03d0, construct_with_arrays(e, buffer, 0u32));
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00e003d0
/// No name in the engine map: a constructor (`this` in `ECX`, one stack word `extra` that the
/// callee pops). It runs `00cd2c50` on `this` with `extra`, then empties three `hkArray`-shaped
/// triples (data, size, capacity-and-flags = `0x80000000`) at `+0x8c`, `+0x98` and `+0x160`, with
/// the vtable word at `+0` set to `010d087c` after the second one. Returns `this` (`EAX`). The
/// class is unconfirmed (the same layout as `00dfc850`).
pub fn construct_with_arrays(e: &mut Engine, this: Ptr, extra: u32) -> Ptr {
    let base = this.addr();
    e.call(0x00cd_2c50, &args![this, extra]);
    e.mem.set_u32(base + 0x8c, 0);
    e.mem.set_u32(base + 0x90, 0);
    e.mem.set_u32(base + 0x94, 0x8000_0000);
    e.mem.set_u32(base + 0x98, 0);
    e.mem.set_u32(base + 0x9c, 0);
    e.mem.set_u32(base + 0xa0, 0x8000_0000);
    e.mem.set_u32(base, 0x010d_087c);
    e.mem.set_u32(base + 0x160, 0);
    e.mem.set_u32(base + 0x164, 0);
    e.mem.set_u32(base + 0x168, 0x8000_0000);
    this
}

// Typed from 00e00430
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5789.
pub fn call_destructor_without_free_ov9(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00450
/// No name in the engine map: two stack words `object` and `mode` (cdecl, nothing popped). When
/// `object` is not null it writes the vtable word `010c59f4` at its start; when `mode` is not zero it
/// then stores the high 16 bits of the float 1.0 (`FLD1`, `FSTP` into the stack slot of the first
/// argument, `SAR 16`), `0x3f80`, in the 16-bit word at `+0x11e`; and it ends with the vtable word
/// `010c6dc4`. Returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc577f.
pub fn restore_vtable_and_fields_ov6(e: &mut Engine, object: Ptr, mode: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x010c_59f4);
        if mode != 0 {
            e.mem.set_u16(base + 0x11e, 0x3f80);
        }
        e.mem.set_u32(base, 0x010c_6dc4);
    }
}

// Typed from 00e00480
/// No name in the engine map: takes no arguments and returns the constant 0x010c_6dc4.
pub fn static_vtable_ov41(_e: &mut Engine) -> u32 {
    0x010c_6dc4
}

// Typed from 00e00490
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5809.
pub fn call_destructor_without_free_ov10(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e004b0
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null, runs `00e004f0` on it (`this` in `ECX`, `extra` pushed and popped by the
/// callee); returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc57ff.
pub fn finish_using_constructor_ov17(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00e0_04f0,
            construct_with_arrays_ov2(e, object, extra)
        );
    }
}

// Typed from 00e004d0
pub fn read_vtable_from_224_byte_object_ov2(e: &mut Engine) -> u32 {
    e.with_stack(0xe0, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00e0_04f0,
            construct_with_arrays_ov2(e, buffer, 0u32)
        );
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00e004f0
/// No name in the engine map: a constructor (`this` in `ECX`, one stack word `extra` that the
/// callee pops). It runs `00cd2c50` on `this` with `extra`, then empties three `hkArray`-shaped
/// triples (data, size, capacity-and-flags = `0x80000000`) at `+0x8c`, `+0x98` and `+0xd0`, with
/// the vtable word at `+0` set to `010cc004` after the second one. Returns `this` (`EAX`). The
/// class is unconfirmed.
pub fn construct_with_arrays_ov2(e: &mut Engine, this: Ptr, extra: u32) -> Ptr {
    let base = this.addr();
    e.call(0x00cd_2c50, &args![this, extra]);
    e.mem.set_u32(base + 0x8c, 0);
    e.mem.set_u32(base + 0x90, 0);
    e.mem.set_u32(base + 0x94, 0x8000_0000);
    e.mem.set_u32(base + 0x98, 0);
    e.mem.set_u32(base + 0x9c, 0);
    e.mem.set_u32(base + 0xa0, 0x8000_0000);
    e.mem.set_u32(base, 0x010c_c004);
    e.mem.set_u32(base + 0xd0, 0);
    e.mem.set_u32(base + 0xd4, 0);
    e.mem.set_u32(base + 0xd8, 0x8000_0000);
    this
}

// Typed from 00e00550
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5899.
pub fn call_destructor_without_free_ov11(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00570
/// No name in the engine map: two stack words `object` and `mode` (cdecl, nothing popped); a
/// constructor chain the compiler collapsed. When `object` is not null it writes the vtable word
/// `010305a8` at its start, the word 0 at `+0xc` when `mode` is not zero, then the vtable word
/// `010c749c`, and `0x3` at `+0xc` whatever `mode` is; returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc588f.
pub fn restore_vtable_and_fields_ov7(e: &mut Engine, object: Ptr, mode: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x0103_05a8);
        if mode != 0 {
            e.mem.set_u32(base + 0xc, 0);
        }
        e.mem.set_u32(base, 0x010c_749c);
        e.mem.set_u32(base + 0xc, 0x3);
    }
}

// Typed from 00e005a0
/// No name in the engine map: takes no arguments and returns the constant 0x010c_749c.
pub fn static_vtable_ov42(_e: &mut Engine) -> u32 {
    0x010c_749c
}

// Typed from 00e005b0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5909.
pub fn call_destructor_without_free_ov12(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e005d0
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null, runs `00e00610` on it (`this` in `ECX`, `extra` pushed and popped by the
/// callee); returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc58ff.
pub fn finish_using_constructor_ov18(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00e0_0610,
            construct_with_vtables_ov3(e, object, extra)
        );
    }
}

// Typed from 00e005f0
pub fn read_vtable_from_64_byte_object_ov5(e: &mut Engine) -> u32 {
    e.with_stack(0x40, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00e0_0610,
            construct_with_vtables_ov3(e, buffer, 0u32)
        );
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00e00610
/// No name in the engine map: a constructor chain that the compiler collapsed (`this` in `ECX`,
/// one stack word `mode`). The vtable word at `+0` takes three values in turn (`010305a8`,
/// `010cc364`, `010ce390`) and the word at `+0x10` three (`010c6fb0`, `010cc344`, `010ce370`);
/// when `mode` is not zero the stages also write `+0xc` (0, 7, 7) and the byte at `+0x15` (3,
/// 2). Returns `this` (`EAX`). The class is unconfirmed.
pub fn construct_with_vtables_ov3(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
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
    e.mem.set_u32(base, 0x010c_e390);
    e.mem.set_u32(base + 0x10, 0x010c_e370);
    if mode != 0 {
        e.mem.set_u32(base + 0xc, 7);
        e.mem.set_u8(base + 0x15, 2);
    }
    this
}

// Typed from 00e00670
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5979.
pub fn call_destructor_without_free_ov13(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00690
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null, runs `00e006d0` on it (`this` in `ECX`, `extra` pushed and popped by the
/// callee); returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc596f.
pub fn finish_using_constructor_ov19(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00e0_06d0,
            construct_with_vtables_ov4(e, object, extra)
        );
    }
}

// Typed from 00e006b0
pub fn read_vtable_from_48_byte_object_ov3(e: &mut Engine) -> u32 {
    e.with_stack(0x30, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00e0_06d0,
            construct_with_vtables_ov4(e, buffer, 0u32)
        );
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00e006d0
/// No name in the engine map: a constructor chain that the compiler collapsed (`this` in `ECX`,
/// one stack word `mode`). The vtable word at `+0` takes three values in turn (`010305a8`,
/// `010ce3c8`, `010ce404`) and the word at `+0x14` is set to `010c6fd0` at the end; when `mode`
/// is not zero the stages also write `+0xc` (0, 8, 8) and the byte at `+0x10` (2, 1). Returns
/// `this` (`EAX`). The class is unconfirmed.
pub fn construct_with_vtables_ov4(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0x0103_05a8);
    if mode != 0 {
        e.mem.set_u32(base + 0xc, 0);
    }
    e.mem.set_u32(base, 0x010c_e3c8);
    if mode != 0 {
        e.mem.set_u32(base + 0xc, 8);
        e.mem.set_u8(base + 0x10, 2);
    }
    e.mem.set_u32(base, 0x010c_e404);
    e.mem.set_u32(base + 0x14, 0x010c_6fd0);
    if mode != 0 {
        e.mem.set_u32(base + 0xc, 8);
        e.mem.set_u8(base + 0x10, 1);
    }
    this
}

// Typed from 00e00720
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc59e9.
pub fn call_destructor_without_free_ov14(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00740
/// No name in the engine map: two stack words `object` and `mode` (cdecl, nothing popped); a
/// constructor chain the compiler collapsed. When `object` is not null it writes the vtable word
/// `010305a8` at its start, the word 0 at `+0xc` when `mode` is not zero, then the vtable word
/// `010cc41c`, the word `010c6fd0` at `+0x10`, and `0xf` at `+0xc` whatever `mode` is; returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc59df.
pub fn restore_vtable_and_fields_ov8(e: &mut Engine, object: Ptr, mode: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x0103_05a8);
        if mode != 0 {
            e.mem.set_u32(base + 0xc, 0);
        }
        e.mem.set_u32(base, 0x010c_c41c);
        e.mem.set_u32(base + 0x10, 0x010c_6fd0);
        e.mem.set_u32(base + 0xc, 0xf);
    }
}

// Typed from 00e00780
/// No name in the engine map: takes no arguments and returns the constant 0x010c_c41c.
pub fn static_vtable_ov43(_e: &mut Engine) -> u32 {
    0x010c_c41c
}

// Typed from 00e00790
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5a59.
pub fn call_destructor_without_free_ov15(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e007b0
/// No name in the engine map: two stack words `object` and `mode` (cdecl, nothing popped); a
/// constructor chain the compiler collapsed. When `object` is not null it writes the vtable word
/// `010305a8` at its start, the word 0 at `+0xc` when `mode` is not zero, then the vtable word
/// `010cb5ac`, and `0x1` at `+0xc` whatever `mode` is; returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5a4f.
pub fn restore_vtable_and_fields_ov9(e: &mut Engine, object: Ptr, mode: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x0103_05a8);
        if mode != 0 {
            e.mem.set_u32(base + 0xc, 0);
        }
        e.mem.set_u32(base, 0x010c_b5ac);
        e.mem.set_u32(base + 0xc, 0x1);
    }
}

// Typed from 00e007e0
/// No name in the engine map: takes no arguments and returns the constant 0x010c_b5ac.
pub fn static_vtable_ov44(_e: &mut Engine) -> u32 {
    0x010c_b5ac
}

// Typed from 00e007f0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc5ac9.
pub fn call_destructor_without_free_ov16(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00e00810
/// No name in the engine map: when `object` is not null, writes the vtable word `010e8824` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc5abf.
pub fn restore_vtable_ov16(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_8824);
    }
}

// Typed from 00e00820
/// No name in the engine map: takes no arguments and returns the constant 0x010e_8824.
pub fn static_vtable_ov45(_e: &mut Engine) -> u32 {
    0x010e_8824
}
