//! `JG/functions/fn_utility.cpp` (JohnnyGuitar NVSE 5.28), the commands about JohnnyGuitar's and
//! the game's internals: the debugger break (`AsmBreak`), a form's or a reference's extra data's
//! address in game memory (`RefAddr`, `RefAddrxData`), the default heap's initial size
//! (`GetDefaultHeapSize`) and whether one of JohnnyGuitar's patches is on (`GetJohnnyPatch`).

use crate::commands::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::commands::{console_print, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_JOHNNY_PATCH, get_johnny_patch, None),
    (ASM_BREAK, asm_break, None),
    (REF_ADDR, ref_addr, None),
    (GET_DEFAULT_HEAP_SIZE, get_default_heap_size, None),
    (REF_ADDR_X_DATA, ref_addr_x_data, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_JOHNNY_PATCH: u32 = 0x3115;
pub(crate) const ASM_BREAK: u32 = 0x3123;
pub(crate) const REF_ADDR: u32 = 0x3124;
pub(crate) const GET_DEFAULT_HEAP_SIZE: u32 = 0x3141;
pub(crate) const REF_ADDR_X_DATA: u32 = 0x31f3;

// From JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp: Cmd_AsmBreak_Execute,
// without its `int 3`.
/// Nothing: 5.28 breaks into an attached debugger (`int 3`), which ends the game when none is
/// attached. The result is left alone.
fn asm_break(_: &mut Engine, _: &[u32]) -> Ret {
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_RefAddr_Execute.
/// The calling reference's address in game memory printed to the console (`0x%08X`, in and out
/// of console mode); without one, the form read's address (nothing for no form or a failed
/// read). The result is left alone.
fn ref_addr(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if a.this_obj != 0 {
        console_print(e, "0x%08X", &[a.this_obj]);
        return handled(true);
    }
    let read = Read::of(e, &a);
    let form = read.form(0);
    if read.ok && form != 0 {
        console_print(e, "0x%08X", &[form]);
    }
    handled(true)
}

/// `TESObjectREFR::extraDataList` (+0x44), `BaseExtraList::GetExtraData` (`00410220`,
/// `thiscall`: the type, a byte) and `EXTRA_DATA_TYPE::COUNT` (147, one past
/// `ExtraSpecialRenderFlags`).
const EXTRA_DATA_LIST: u32 = 0x44;
const GET_EXTRA_DATA: u32 = 0x0041_0220;
const EXTRA_DATA_TYPES: u32 = 147;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_RefAddrxData_Execute.
/// With a calling reference and the type read, the address of the reference's extra data of that
/// type printed to the console (`0x%08X`, in and out of console mode), or `Not found` for a type
/// of 147 or more or one the reference does not have. Nothing without a calling reference or
/// for a failed read. The result is left alone.
fn ref_addr_x_data(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if a.this_obj == 0 {
        return handled(true);
    }
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let kind = read.int(0, 0);
    if kind < EXTRA_DATA_TYPES {
        let list = a.this_obj + EXTRA_DATA_LIST;
        let data = e.call(GET_EXTRA_DATA, &args![list, kind]).u32();
        if data != 0 {
            console_print(e, "0x%08X", &[data]);
            return handled(true);
        }
    }
    console_print(e, "Not found", &[]);
    handled(true)
}

/// The default heap's initial size: the immediate 5.28 reads at `0x866E9F + 1`, the operand of
/// `MemoryManager::SpecifyMemoryLayout`'s (`00866E00`) `push` of the size it hands the "Default
/// Heap"'s constructor. nv-rs does not map the exe's code, so the value is the one the exe has
/// there, which the translation of `00866E00` passes too.
const DEFAULT_HEAP_INITIAL_SIZE: u32 = 0x0c80_0000;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_GetDefaultHeapSize_Execute.
/// The default heap's initial size in whole megabytes (200), echoed
/// ``DefaultHeapInitialAllocMB >> `%f`` (5.28's text, its backtick kept).
fn get_default_heap_size(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let megabytes = f64::from(DEFAULT_HEAP_INITIAL_SIZE / 1024 / 1024);
    a.set_result(e, megabytes);
    console_echo(e, "DefaultHeapInitialAllocMB >> `%f", &args![megabytes]);
    handled(true)
}

/// `GetJohnnyPatch`'s patch numbers: 1 is always on; 3 to 7 are the `JohnnyGuitar.ini` fixes
/// `bFixFleeing`, `bFixItemStackCount`, `bFixNPCShootingAngle`, `bNoMuzzleFlashCooldown` and
/// `bReset3rdPersonCamera`, and 8 is `bJIPFixes` with JIP loaded.
const ALWAYS_ON: u32 = 1;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_GetJohnnyPatch_Execute.
/// Whether patch number `n` is on: 1 always; 3 to 7 (the `JohnnyGuitar.ini` fixes) never, since
/// nv-rs does not make those fixes; 8 (`bJIPFixes`) never; any other number never. With the
/// number read, echoed `GetJohnnyPatch %d >> %d`; a failed read answers 0 with no echo.
fn get_johnny_patch(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let mut enabled = false;
    if read.ok {
        let patch = read.int(0, 0);
        enabled = patch == ALWAYS_ON;
        console_echo(
            e,
            "GetJohnnyPatch %d >> %d",
            &args![patch, u32::from(enabled)],
        );
    }
    a.set_result(e, f64::from(u8::from(enabled)));
    handled(true)
}

#[cfg(test)]
#[path = "internals_tests.rs"]
mod tests;
