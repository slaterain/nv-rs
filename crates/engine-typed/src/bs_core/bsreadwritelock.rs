//! `BSCore/bsreadwritelock` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

/// Import slots: `GetCurrentThreadId` (`00fdf1d0`),
/// `InterlockedCompareExchange` (`00fdf1bc`: destination, exchange,
/// comparand; the old value) and `Sleep` (`00fdf104`).
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
const SLEEP: u32 = 0x00fd_f104;
/// `BSReadWriteLock` (as the code uses it): the lock word at +0 (bit 31 the
/// writer flag, the low 28 bits the reader count) and the writing thread's
/// id at +4.
const LOCK_WORD: u32 = 0x00;
const WRITER_THREAD: u32 = 0x04;

// Typed from 00aa6060
/// `BSReadWriteLock::LockForWrite` (engine map): the thread that already
/// writes only counts the lock word up. Otherwise it sets the writer flag
/// on the lock word with its reader count masked to 28 bits
/// (`InterlockedCompareExchange`, `Sleep(0)` and a fresh read between
/// tries), then waits until the word is exactly `0x80000000` (no readers
/// left) and makes it `0x80000001`, and records its thread id.
pub fn bs_read_write_lock_lock_for_write(e: &mut Engine, this: Ptr) {
    let lock = this.addr() + LOCK_WORD;
    let thread = e.call(GET_CURRENT_THREAD_ID, &args![]).u32();
    if e.mem.u32(this.addr() + WRITER_THREAD) == thread {
        let count = e.mem.u32(lock).wrapping_add(1);
        e.mem.set_u32(lock, count);
        return;
    }
    let mut expected = e.mem.u32(lock) & 0x0fff_ffff;
    let mut desired = e.mem.u32(lock) | 0x8000_0000;
    loop {
        let old = e
            .call(
                INTERLOCKED_COMPARE_EXCHANGE,
                &args![lock, desired, expected],
            )
            .u32();
        if old == expected {
            break;
        }
        e.call(SLEEP, &args![0u32]);
        expected = e.mem.u32(lock) & 0x0fff_ffff;
        desired = e.mem.u32(lock) | 0x8000_0000;
    }
    loop {
        let old = e
            .call(
                INTERLOCKED_COMPARE_EXCHANGE,
                &args![lock, 0x8000_0001u32, 0x8000_0000u32],
            )
            .u32();
        if old == 0x8000_0000 {
            break;
        }
        e.call(SLEEP, &args![0u32]);
    }
    e.mem.set_u32(this.addr() + WRITER_THREAD, thread);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00aa_6060, bs_read_write_lock_lock_for_write(Ptr))]
}
