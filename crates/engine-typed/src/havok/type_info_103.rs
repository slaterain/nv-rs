//! Havok type information, construction and cleanup. Numbered variants preserve
//! distinct registry entries where the class is unknown.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dfc570
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011babc8.
pub fn empty_callback_ov7(_e: &mut Engine) {}

// Typed from 00dfc580
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011babcc.
pub fn empty_callback_ov8(_e: &mut Engine) {}

// Typed from 00dfc5a0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bac08.
pub fn empty_callback_ov9(_e: &mut Engine) {}

// Typed from 00dfc5c0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bac4c.
pub fn empty_callback_ov10(_e: &mut Engine) {}

// Typed from 00dfc5e0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bac64.
pub fn empty_callback_ov11(_e: &mut Engine) {}

// Typed from 00dfc600
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc21e9.
pub fn call_destructor_without_free_ov22(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfc620
/// No name in the engine map: when `object` is not null, writes the vtable word `0102e368` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc21df.
pub fn restore_vtable_ov19(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x0102_e368);
    }
}

// Typed from 00dfc630
/// No name in the engine map: takes no arguments and returns the constant 0x0102_e368.
pub fn static_vtable_ov72(_e: &mut Engine) -> u32 {
    0x0102_e368
}

// Typed from 00dfc640
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bad14.
pub fn empty_callback_ov12(_e: &mut Engine) {}

// Typed from 00dfc650
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bad18.
pub fn empty_callback_ov13(_e: &mut Engine) {}

// Typed from 00dfc670
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bad68.
pub fn empty_callback_ov14(_e: &mut Engine) {}

// Typed from 00dfc690
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc22d9.
pub fn call_destructor_without_free_ov23(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfc6b0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bad64.
pub fn empty_callback_ov15(_e: &mut Engine) {}

// Typed from 00dfc6c0
/// No name in the engine map: when `object` is not null, writes the vtable word `010d0a64` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc22cf.
pub fn restore_vtable_ov20(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010d_0a64);
    }
}

// Typed from 00dfc6d0
/// No name in the engine map: takes no arguments and returns the constant 0x010d_0a64.
pub fn static_vtable_ov73(_e: &mut Engine) -> u32 {
    0x010d_0a64
}

// Typed from 00dfc6e0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011badac.
pub fn empty_callback_ov16(_e: &mut Engine) {}

// Typed from 00dfc700
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2379.
pub fn call_destructor_without_free_ov24(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfc720
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bada8.
pub fn empty_callback_ov17(_e: &mut Engine) {}

// Typed from 00dfc730
/// No name in the engine map: when `object` is not null, writes the vtable word `010d0aac` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc236f.
pub fn restore_vtable_ov21(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010d_0aac);
    }
}

// Typed from 00dfc740
/// No name in the engine map: takes no arguments and returns the constant 0x010d_0aac.
pub fn static_vtable_ov74(_e: &mut Engine) -> u32 {
    0x010d_0aac
}

// Typed from 00dfc750
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011badf8.
pub fn empty_callback_ov18(_e: &mut Engine) {}

// Typed from 00dfc770
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null, runs `00e3b060` on it (`this` in `ECX`, `extra` pushed and popped by the
/// callee); returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc240f.
pub fn finish_using_constructor_ov26(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.call(0x00e3_b060, &args![object, extra]);
    }
}

// Typed from 00dfc790
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2419.
pub fn call_destructor_without_free_ov25(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfc7a0
pub fn read_vtable_from_48_byte_object_ov7(e: &mut Engine) -> u32 {
    e.with_stack(0x30, |e, buffer| {
        e.call(0x00e3_b060, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfc7d0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bae70.
pub fn empty_callback_ov19(_e: &mut Engine) {}

// Typed from 00dfc7f0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc24c9.
pub fn call_destructor_without_free_ov26(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfc810
/// No name in the engine map: two stack words `object` and `extra` (cdecl, nothing popped). When
/// `object` is not null, runs `00dfc850` on it (`this` in `ECX`, `extra` pushed and popped by the
/// callee); returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc24bf.
pub fn finish_using_constructor_ov27(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00df_c850,
            construct_with_arrays_ov3(e, object, extra)
        );
    }
}

// Typed from 00dfc830
pub fn read_vtable_from_368_byte_object_ov2(e: &mut Engine) -> u32 {
    e.with_stack(0x170, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00df_c850,
            construct_with_arrays_ov3(e, buffer, 0u32)
        );
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfc850
/// No name in the engine map: a constructor (`this` in `ECX`, one stack word `extra` that the
/// callee pops). It runs `00cd2c50` on `this` with `extra`, then empties three `hkArray`-shaped
/// triples (data, size, capacity-and-flags = `0x80000000`, "not owned") at `+0x8c`, `+0x98` and
/// `+0x160`, with the vtable word at `+0` set to `010ce15c` after the second one. Returns `this`
/// (`EAX`). The class is unconfirmed; `00dfc830` builds one on the stack.
pub fn construct_with_arrays_ov3(e: &mut Engine, this: Ptr, extra: u32) -> Ptr {
    let base = this.addr();
    e.call(0x00cd_2c50, &args![this, extra]);
    e.mem.set_u32(base + 0x8c, 0);
    e.mem.set_u32(base + 0x90, 0);
    e.mem.set_u32(base + 0x94, 0x8000_0000);
    e.mem.set_u32(base + 0x98, 0);
    e.mem.set_u32(base + 0x9c, 0);
    e.mem.set_u32(base + 0xa0, 0x8000_0000);
    e.mem.set_u32(base, 0x010c_e15c);
    e.mem.set_u32(base + 0x160, 0);
    e.mem.set_u32(base + 0x164, 0);
    e.mem.set_u32(base + 0x168, 0x8000_0000);
    this
}

// Typed from 00dfc8b0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011baee8.
pub fn empty_callback_ov20(_e: &mut Engine) {}

// Typed from 00dfc8d0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2579.
pub fn call_destructor_without_free_ov27(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfc8f0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011baee4.
pub fn empty_callback_ov21(_e: &mut Engine) {}

// Typed from 00dfc900
/// No name in the engine map: when `object` is not null, writes the vtable word `010e11ec` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc256f.
pub fn restore_vtable_ov22(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_11ec);
    }
}

// Typed from 00dfc910
/// No name in the engine map: takes no arguments and returns the constant 0x010e_11ec.
pub fn static_vtable_ov75(_e: &mut Engine) -> u32 {
    0x010e_11ec
}

// Typed from 00dfc920
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011baf34.
pub fn empty_callback_ov22(_e: &mut Engine) {}

// Typed from 00dfc940
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2639.
pub fn call_destructor_without_free_ov28(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfc960
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011baf30.
pub fn empty_callback_ov23(_e: &mut Engine) {}

// Typed from 00dfc970
/// No name in the engine map: two stack words `object` and `mode` (cdecl, nothing popped). When
/// `object` is not null it writes the vtable word `010d0af4` at its start and, when `mode` is not
/// zero and the byte at `+0x9a` is not zero, calls `00d4f270` on it (`this` in `ECX`) with the
/// word the code builds by pushing `object` and overwriting the low byte with 1; returns nothing.
/// Ghidra made no function here; the address is an immediate operand at 00fc262f.
pub fn finish_using_constructor_ov28(e: &mut Engine, object: Ptr, mode: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x010d_0af4);
        if mode != 0 && e.mem.u8(base + 0x9a) != 0 {
            e.call(0x00d4_f270, &args![object, (base & 0xffff_ff00) | 1]);
        }
    }
}

// Typed from 00dfc9a0
/// No name in the engine map: takes no arguments and returns the constant 0x010d_0af4.
pub fn static_vtable_ov76(_e: &mut Engine) -> u32 {
    0x010d_0af4
}

// Typed from 00dfc9b0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011baf80.
pub fn empty_callback_ov24(_e: &mut Engine) {}

// Typed from 00dfc9d0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc26f9.
pub fn call_destructor_without_free_ov29(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfc9f0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011baf7c.
pub fn empty_callback_ov25(_e: &mut Engine) {}

// Typed from 00dfca00
/// No name in the engine map: two stack words `object` and `mode` (cdecl, nothing popped). When
/// `object` is not null it writes the vtable word `010cb71c` at its start and, when `mode` is not
/// zero and the byte at `+0x116` is not zero, calls `00cdea00` on it (`this` in `ECX`) with the
/// word the code builds by pushing `object` and overwriting the low byte with 1; returns nothing.
/// Ghidra made no function here; the address is an immediate operand at 00fc26ef.
pub fn finish_using_constructor_ov29(e: &mut Engine, object: Ptr, mode: u32) {
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, 0x010c_b71c);
        if mode != 0 && e.mem.u8(base + 0x116) != 0 {
            e.call(0x00cd_ea00, &args![object, (base & 0xffff_ff00) | 1]);
        }
    }
}

// Typed from 00dfca30
/// No name in the engine map: takes no arguments and returns the constant 0x010c_b71c.
pub fn static_vtable_ov77(_e: &mut Engine) -> u32 {
    0x010c_b71c
}

// Typed from 00dfca40
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bafc8.
pub fn empty_callback_ov26(_e: &mut Engine) {}

// Typed from 00dfca60
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc27a9.
pub fn call_destructor_without_free_ov30(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfca80
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bafc4.
pub fn empty_callback_ov27(_e: &mut Engine) {}

// Typed from 00dfca90
/// No name in the engine map: when `object` is not null, writes the vtable word `010da04c` at its
/// start. It takes a second stack word, `_unused_1`, that it never reads (cdecl, nothing popped);
/// `hkTypeInfoRegistry::finishLoadedObject` (`00d47900`) calls an entry's `+4` function with two words.
/// Ghidra made no function here; the address is an immediate operand at 00fc279f.
pub fn restore_vtable_ov23(e: &mut Engine, object: Ptr, _unused_1: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010d_a04c);
    }
}

// Typed from 00dfcaa0
/// No name in the engine map: takes no arguments and returns the constant 0x010d_a04c.
pub fn static_vtable_ov78(_e: &mut Engine) -> u32 {
    0x010d_a04c
}

// Typed from 00dfcab0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb010.
pub fn empty_callback_ov28(_e: &mut Engine) {}

// Typed from 00dfcad0
/// No name in the engine map: one stack word `object` (cdecl, nothing popped). Calls the virtual
/// function in slot 0 of `object`'s vtable on it (`this` in `ECX`) with the word 0, which the callee
/// pops, and returns nothing. Ghidra made no function here; the address is an immediate operand at 00fc2869.
pub fn call_destructor_without_free_ov31(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfcaf0
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. Ghidra made no function here; the address is stored in the data word at 011bb00c.
pub fn empty_callback_ov29(_e: &mut Engine) {}
