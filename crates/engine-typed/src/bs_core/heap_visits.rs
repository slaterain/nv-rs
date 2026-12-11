//! `BSCore/run_00aa43a0` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `MemoryManager` helpers: walks over every heap (both arrays, through
//! `00aa46a0`) calling one vtable slot, a global counter changed with
//! interlocked operations, and a global flag byte. The `MemoryManager`
//! counts are read at their PC offsets (+0x02 and +0x04, `u16`; see
//! `run_00aa45a0.rs`).

use engine_core::prelude::*;

/// The `MemoryManager` singleton.
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `MemoryManager` heap by index over both arrays (`this`, index).
const HEAP_BY_INDEX: u32 = 0x00aa_46a0;
/// Walks the memory pools calling `00aa7300` on each.
const CHECK_ALL_POOLS: u32 = 0x00aa_7370;
/// A global counter (`u32`), changed with `InterlockedIncrement`/`Decrement`.
const COUNTER: u32 = 0x011f_6234;
/// A global flag byte.
const FLAG: u32 = 0x011f_6230;
/// Import slot of `InterlockedIncrement`.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
/// Import slot of `InterlockedDecrement`.
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// Sum of the `MemoryManager`'s two heap counts (+0x04 and +0x02, `u16`).
fn heap_total(e: &Engine, manager: u32) -> i32 {
    let second = e.mem.u16(manager.wrapping_add(0x04)) as i32;
    let first = e.mem.u16(manager.wrapping_add(0x02)) as i32;
    first + second
}

// Typed from 00aa43a0
/// Runs `00aa7370` (over the memory pools), then calls vtable slot +0x14
/// (Xbox `IMemoryHeap::CheckHeapIntegrity`, unconfirmed on the PC) of every
/// heap of this manager. The stack word is never read. The heap pointer is
/// not checked for null.
pub fn fn_00aa43a0(e: &mut Engine, this: Ptr, _unused_1: u32) {
    e.call(CHECK_ALL_POOLS, &[]);
    let total = heap_total(e, this.addr());
    let mut index: i32 = 0;
    while index < total {
        let heap = e.call(HEAP_BY_INDEX, &args![this, index]).u32();
        e.vcall(heap, 0x14, &[]);
        index += 1;
    }
}

// Typed from 00aa4400
/// Calls vtable slot +0x2c of every heap of the `MemoryManager` singleton.
pub fn fn_00aa4400(e: &mut Engine) {
    let total = heap_total(e, MEMORY_MANAGER);
    let mut index: i32 = 0;
    while index < total {
        let heap = e.call(HEAP_BY_INDEX, &args![MEMORY_MANAGER, index]).u32();
        e.vcall(heap, 0x2c, &[]);
        index += 1;
    }
}

// Typed from 00aa4460
/// `InterlockedIncrement` of the counter at `011f6234`.
pub fn fn_00aa4460(e: &mut Engine) {
    e.call(INTERLOCKED_INCREMENT, &args![COUNTER]);
}

// Typed from 00aa4470
/// `InterlockedDecrement` of the counter at `011f6234`.
pub fn fn_00aa4470(e: &mut Engine) {
    e.call(INTERLOCKED_DECREMENT, &args![COUNTER]);
}

// Typed from 00aa4480
/// Stores the flag byte at `011f6230` (cdecl, one word).
pub fn fn_00aa4480(e: &mut Engine, value: u8) {
    e.set_global(FLAG, value);
}

// Typed from 00aa4490
/// True while the counter at `011f6234` is non-zero (unsigned test).
pub fn fn_00aa4490(e: &mut Engine) -> bool {
    e.global::<u32>(COUNTER) > 0
}

// Typed from 00aa44b0
/// The flag byte at `011f6230`.
pub fn fn_00aa44b0(e: &mut Engine) -> u8 {
    e.global(FLAG)
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_43a0, fn_00aa43a0(Ptr, u32)),
        entry!(0x00aa_4400, fn_00aa4400()),
        entry!(0x00aa_4460, fn_00aa4460()),
        entry!(0x00aa_4470, fn_00aa4470()),
        entry!(0x00aa_4480, fn_00aa4480(u8)),
        entry!(0x00aa_4490, fn_00aa4490()-> bool),
        entry!(0x00aa_44b0, fn_00aa44b0()-> u8),
    ]
}
