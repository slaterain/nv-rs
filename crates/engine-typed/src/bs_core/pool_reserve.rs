//! `BSCore/run_00aa6590` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::memorypool::MemoryPool;
use engine_core::prelude::*;

/// Import slot of `VirtualAlloc`, and its flags.
const VIRTUAL_ALLOC: u32 = 0x00fd_f114;
const MEM_RESERVE: u32 = 0x2000;
const PAGE_READWRITE: u32 = 4;

// Typed from 00aa65b0
/// Reserves the pool's range (`thiscall`): until `pHeap` is set, tries
/// `VirtualAlloc(n << 24, iPoolSize, MEM_RESERVE, PAGE_READWRITE)` at the
/// 16 MiB boundaries n = 1, 2, ... 0xff, and stops after the last.
pub fn fn_00aa65b0(e: &mut Engine, this: Ptr<MemoryPool>) {
    let mut slot: u32 = 1;
    while e.get(this, MemoryPool::pHeap) == 0 {
        let size = e.get(this, MemoryPool::iPoolSize);
        let heap = e
            .call(
                VIRTUAL_ALLOC,
                &args![slot << 24, size, MEM_RESERVE, PAGE_READWRITE],
            )
            .u32();
        e.set(this, MemoryPool::pHeap, heap);
        if slot >= 0xff {
            break;
        }
        slot += 1;
    }
}

/// Import slot of KERNEL32 `ExitThread` (stdcall, one word; it does not return).
const EXIT_THREAD: u32 = 0x00fd_f148;

// Typed from 00aa6590
/// Unnamed in the engine map: a thread's stop step (`thiscall`, two stack words, `RET 8`;
/// `this` and the second word are not read): `ExitThread(exit_code)`. The exe's code after
/// the call only returns.
pub fn fn_00aa6590(e: &mut Engine, _this: Ptr, exit_code: u32, _unused_2: u32) {
    e.call(EXIT_THREAD, &args![exit_code]);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_6590, fn_00aa6590(Ptr, u32, u32)),
        entry!(0x00aa_65b0, fn_00aa65b0(Ptr<MemoryPool>)),
    ]
}
