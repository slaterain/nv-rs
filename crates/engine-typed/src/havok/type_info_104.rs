//! Havok type information, construction and cleanup. Numbered variants preserve
//! distinct registry entries where the class is unknown.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dfcb00
/// No name in the engine map: when `object` is not null, writes the vtable word `010d0b3c` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc285f.
pub fn restore_vtable_ov24(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010d_0b3c);
    }
}

// Typed from 00dfcb10
/// No name in the engine map: takes no arguments and returns the constant 0x010d_0b3c.
pub fn static_vtable_ov79(_e: &mut Engine) -> u32 {
    0x010d_0b3c
}

// Typed from 00dfcb20
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb058.
pub fn empty_callback_ov30(_e: &mut Engine) {}

// Typed from 00dfcb40
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null, runs `00e3b960` on it (`this` in `ECX`, `extra` pushed and popped by the
/// callee); returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc290f.
pub fn finish_using_constructor_ov30(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.call(0x00e3_b960, &args![object, extra]);
    }
}

// Typed from 00dfcb60
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2919.
pub fn call_destructor_without_free_ov32(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfcb70
pub fn read_vtable_from_64_byte_object_ov8(e: &mut Engine) -> u32 {
    e.with_stack(0x40, |e, buffer| {
        e.call(0x00e3_b960, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfcba0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb0c8.
pub fn empty_callback_ov31(_e: &mut Engine) {}

// Typed from 00dfcbc0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc29c9.
pub fn call_destructor_without_free_ov33(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfcbe0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb0c4.
pub fn empty_callback_ov32(_e: &mut Engine) {}

// Typed from 00dfcbf0
/// No name in the engine map: when `object` is not null, writes the vtable word `010d37e4` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc29bf.
pub fn restore_vtable_ov25(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010d_37e4);
    }
}

// Typed from 00dfcc00
/// No name in the engine map: takes no arguments and returns the constant 0x010d_37e4.
pub fn static_vtable_ov80(_e: &mut Engine) -> u32 {
    0x010d_37e4
}

// Typed from 00dfcc10
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb118.
pub fn empty_callback_ov33(_e: &mut Engine) {}

// Typed from 00dfcc30
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2a89.
pub fn call_destructor_without_free_ov34(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfcc50
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb114.
pub fn empty_callback_ov34(_e: &mut Engine) {}

// Typed from 00dfcc60
/// No name in the engine map: when `object` is not null, writes the vtable word `010c89e4` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc2a7f.
pub fn restore_vtable_ov26(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_89e4);
    }
}

// Typed from 00dfcc70
/// No name in the engine map: takes no arguments and returns the constant 0x010c_89e4.
pub fn static_vtable_ov81(_e: &mut Engine) -> u32 {
    0x010c_89e4
}

// Typed from 00dfcc80
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb168.
pub fn empty_callback_ov35(_e: &mut Engine) {}

// Typed from 00dfcca0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2b49.
pub fn call_destructor_without_free_ov35(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfccc0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb164.
pub fn empty_callback_ov36(_e: &mut Engine) {}

// Typed from 00dfccd0
/// No name in the engine map: when `object` is not null, writes the vtable word `010d0be4` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc2b3f.
pub fn restore_vtable_ov27(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010d_0be4);
    }
}

// Typed from 00dfcce0
/// No name in the engine map: takes no arguments and returns the constant 0x010d_0be4.
pub fn static_vtable_ov82(_e: &mut Engine) -> u32 {
    0x010d_0be4
}

// Typed from 00dfccf0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb1ac.
pub fn empty_callback_ov37(_e: &mut Engine) {}

// Typed from 00dfcd10
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2c09.
pub fn call_destructor_without_free_ov36(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfcd30
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb1a8.
pub fn empty_callback_ov38(_e: &mut Engine) {}

// Typed from 00dfcd40
/// No name in the engine map: when `object` is not null, writes the vtable word `010c91ec` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc2bff.
pub fn restore_vtable_ov28(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010c_91ec);
    }
}

// Typed from 00dfcd50
/// No name in the engine map: takes no arguments and returns the constant 0x010c_91ec.
pub fn static_vtable_ov83(_e: &mut Engine) -> u32 {
    0x010c_91ec
}

// Typed from 00dfcd60
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb1f0.
pub fn empty_callback_ov39(_e: &mut Engine) {}

// Typed from 00dfcd80
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null, runs `00dd0420` on it (`this` in `ECX`, `extra` pushed and popped by the
/// callee); returns nothing. Ghidra made no function here; the address is stored in the data word at 011bb204.
pub fn finish_using_constructor_ov31(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.call(0x00dd_0420, &args![object, extra]);
    }
}

// Typed from 00dfcdb0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Loads it into `ECX` and
/// jumps to `00d51620` (a plain `RET`, no stack words), which empties the four `hkArray`-shaped
/// triples at `+0x10`, `+0x1c`, `+0x28` and `+0x34`; returns nothing. Ghidra made no function here; the address is stored in the data word at 011bb208.
pub fn cleanup_loaded_object_ov21(e: &mut Engine, object: Ptr) {
    e.call(0x00d5_1620, &args![object]);
}

// Typed from 00dfcdc0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb28c.
pub fn empty_callback_ov40(_e: &mut Engine) {}

// Typed from 00dfcde0
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null, runs `00d53df0` on it (`this` in `ECX`, `extra` pushed and popped by the
/// callee); returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2cff.
pub fn finish_using_constructor_ov32(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.call(0x00d5_3df0, &args![object, extra]);
    }
}

// Typed from 00dfce00
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2d09.
pub fn call_destructor_without_free_ov37(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfce10
pub fn read_vtable_from_64_byte_object_ov9(e: &mut Engine) -> u32 {
    e.with_stack(0x40, |e, buffer| {
        e.call(0x00d5_3df0, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfce40
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb2d8.
pub fn empty_callback_ov41(_e: &mut Engine) {}

// Typed from 00dfce60
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2da9.
pub fn call_destructor_without_free_ov38(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfce80
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb2d4.
pub fn empty_callback_ov42(_e: &mut Engine) {}

// Typed from 00dfce90
/// No name in the engine map: when `object` is not null, writes the vtable word `010d0cd4` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc2d9f.
pub fn restore_vtable_ov29(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010d_0cd4);
    }
}

// Typed from 00dfcea0
/// No name in the engine map: takes no arguments and returns the constant 0x010d_0cd4.
pub fn static_vtable_ov84(_e: &mut Engine) -> u32 {
    0x010d_0cd4
}

// Typed from 00dfceb0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb324.
pub fn empty_callback_ov43(_e: &mut Engine) {}

// Typed from 00dfced0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb320.
pub fn empty_callback_ov44(_e: &mut Engine) {}

// Typed from 00dfcee0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb388.
pub fn empty_callback_ov45(_e: &mut Engine) {}

// Typed from 00dfcf00
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2e99.
pub fn call_destructor_without_free_ov39(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfcf20
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null, runs `00dfcf60` on it (`this` in `ECX`, `extra` pushed and popped by the
/// callee); returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2e8f.
pub fn finish_using_constructor_ov33(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00df_cf60,
            construct_with_vtables_ov9(e, object, extra)
        );
    }
}

// Typed from 00dfcf40
pub fn read_vtable_from_80_byte_object_ov4(e: &mut Engine) -> u32 {
    e.with_stack(0x50, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00df_cf60,
            construct_with_vtables_ov9(e, buffer, 0u32)
        );
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfcf60
/// No name in the engine map: a constructor chain that the compiler collapsed (`this` in `ECX`,
/// one stack word `mode`). The vtable word at `+0` takes three values in turn (`010305a8`,
/// `010cc364`, `010e2144`) and the word at `+0x10` three (`010c6fb0`, `010cc344`, `010e2124`);
/// when `mode` is not zero the stages also write `+0xc` (0, 7, `0x17`) and the byte at `+0x15`
/// (3, 4). Returns `this` (`EAX`). The class is unconfirmed.
pub fn construct_with_vtables_ov9(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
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
    e.mem.set_u32(base, 0x010e_2144);
    e.mem.set_u32(base + 0x10, 0x010e_2124);
    if mode != 0 {
        e.mem.set_u32(base + 0xc, 0x17);
        e.mem.set_u8(base + 0x15, 4);
    }
    this
}

// Typed from 00dfcfc0
/// Thunk: moves `this` back by `0x10` (`SUB ECX,0x10`) and jumps to the deleting destructor
/// `00dfd080` (`RET 4`); the caller gets its `EAX`, `this - 0x10`. The class is unconfirmed.
pub fn delete_from_offset_16_ov3(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00df_d080,
        destroy_and_free_if_owned_ov6(e, Ptr::new(this.addr().wrapping_sub(0x10)), flags)
    )
}

// Typed from 00dfcfd0
/// No name in the engine map: a destructor (`this` in `ECX`) that releases three `hkArray`-shaped
/// triples in turn, the one at `+0x30` (byte elements), then those at `+0x24` and `+0x18`
/// (16-byte elements), and sets the vtable word at `+0x10` to `010c6fb0` and the one at `+0` to
/// `0102e388`. The class is unconfirmed; `00dfd080` is its deleting form.
pub fn release_3_arrays_ov2(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    super::type_info_105::release_array(e, base + 0x30, 1);
    super::type_info_105::release_array(e, base + 0x24, 16);
    super::type_info_105::release_array(e, base + 0x18, 16);
    e.mem.set_u32(base + 0x10, 0x010c_6fb0);
    e.mem.set_u32(base, 0x0102_e388);
}

// Typed from 00dfd080
/// Deleting destructor: runs the base destructor (`0x00df_cfd0`) on `this` and, when bit 0 of
/// `flags` is set, returns the block to the memory router's allocator (slot `8`) with the
/// 16-bit size kept at `this + 4`. Returns `this`. The class is unconfirmed.
pub fn destroy_and_free_if_owned_ov6(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY, 0x00df_cfd0, release_3_arrays_ov2(e, this));
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00dfd0b0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb464.
pub fn empty_callback_ov46(_e: &mut Engine) {}

// Typed from 00dfd0d0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2f39.
pub fn call_destructor_without_free_ov40(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfd0f0
/// No name in the engine map: two stack words `object` and `mode` (cdecl, nothing popped); a
/// constructor chain the compiler collapsed. When `object` is not null it writes the vtable word
/// `010305a8` at its start, the word 0 at `+0xc` when `mode` is not zero, then the vtable word
/// `010e222c`, and `0x18` at `+0xc` whatever `mode` is; returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2f2f.
pub fn restore_vtable_and_fields_ov17(e: &mut Engine, object: Ptr, mode: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x0103_05a8);
        if mode != 0 {
            e.mem.set_u32(base + 0xc, 0);
        }
        e.mem.set_u32(base, 0x010e_222c);
        e.mem.set_u32(base + 0xc, 0x18);
    }
}

// Typed from 00dfd120
/// No name in the engine map: takes no arguments and returns the constant 0x010e_222c.
pub fn static_vtable_ov85(_e: &mut Engine) -> u32 {
    0x010e_222c
}
