//! `BSCore/run_00aa6120` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! Operations on an 8-byte read-write lock laid out like the Xbox PDB's
//! `BSReadWriteLock` (`uiLock` +0x00: reader count in the low 28 bits, bit
//! 31 the write flag; `uiWriterThread` +0x04: the writing thread's id).
//! These functions follow `BSReadWriteLock::LockForWrite` (`00aa6060`) in
//! the exe; their own names are not in the engine map, so they are
//! described by what they do. Win32 functions are called through their
//! import slots.

use engine_core::prelude::*;

/// Import slot of `GetCurrentThreadId`.
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
/// Import slot of `InterlockedCompareExchange` (destination, exchange, comparand).
const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
/// Import slot of `InterlockedDecrement`.
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// Import slot of `Sleep`.
const SLEEP: u32 = 0x00fd_f104;

/// Bit 31 of the lock word: held for writing.
const WRITE_FLAG: u32 = 0x8000_0000;
/// The reader-count bits the read path compares against.
const READER_MASK: u32 = 0x0fff_ffff;

/// The lock word (`uiLock`, +0x00).
fn lock_word(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr())
}

/// The writer thread id (`uiWriterThread`, +0x04).
fn writer(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(4))
}

fn set_writer(e: &mut Engine, this: Ptr, thread: u32) {
    e.mem.set_u32(this.addr().wrapping_add(4), thread);
}

fn current_thread_id(e: &mut Engine) -> u32 {
    e.call(GET_CURRENT_THREAD_ID, &[]).u32()
}

fn compare_exchange(e: &mut Engine, this: Ptr, exchange: u32, comparand: u32) -> u32 {
    e.call(
        INTERLOCKED_COMPARE_EXCHANGE,
        &args![this, exchange, comparand],
    )
    .u32()
}

// Typed from 00aa6120
/// Takes the lock for reading. The writing thread itself just increments
/// the word. Others add one reader with a compare-exchange against the
/// word's reader bits, retrying after `Sleep(0)` until it succeeds; false
/// when the write flag is found set after a failed exchange.
pub fn fn_00aa6120(e: &mut Engine, this: Ptr) -> bool {
    let thread = current_thread_id(e);
    if writer(e, this) == thread {
        let word = lock_word(e, this).wrapping_add(1);
        e.mem.set_u32(this.addr(), word);
        return true;
    }
    let mut readers = lock_word(e, this) & READER_MASK;
    loop {
        if compare_exchange(e, this, readers.wrapping_add(1), readers) == readers {
            return true;
        }
        if lock_word(e, this) & WRITE_FLAG != 0 {
            return false;
        }
        e.call(SLEEP, &args![0u32]);
        readers = lock_word(e, this) & READER_MASK;
    }
}

// Typed from 00aa61b0
/// Tries once to take the lock for writing. The writing thread itself just
/// increments the word; another thread succeeds only when the word is 0,
/// exchanging it for the write flag plus one and becoming the writer.
pub fn fn_00aa61b0(e: &mut Engine, this: Ptr) -> bool {
    let thread = current_thread_id(e);
    if writer(e, this) == thread {
        let word = lock_word(e, this).wrapping_add(1);
        e.mem.set_u32(this.addr(), word);
        return true;
    }
    let acquired = compare_exchange(e, this, WRITE_FLAG | 1, 0) == 0;
    if acquired {
        set_writer(e, this, thread);
    }
    acquired
}

// Typed from 00aa6220
/// Tries once to take the lock for writing while readers may hold it. The
/// writing thread itself just increments the word. Otherwise, when there
/// is no writer: sets the write flag on the current word (compare-exchange
/// with the value read first; the flagged value comes from a second read),
/// and if that worked, exchanges a bare write flag (no readers left) for
/// the write flag plus one and becomes the writer. False in every other
/// case.
pub fn fn_00aa6220(e: &mut Engine, this: Ptr) -> bool {
    let thread = current_thread_id(e);
    if writer(e, this) == thread {
        let word = lock_word(e, this).wrapping_add(1);
        e.mem.set_u32(this.addr(), word);
        return true;
    }
    let seen = lock_word(e, this);
    if writer(e, this) != 0 {
        return false;
    }
    let flagged = lock_word(e, this) | WRITE_FLAG;
    if compare_exchange(e, this, flagged, seen) != seen {
        return false;
    }
    if compare_exchange(e, this, WRITE_FLAG | 1, WRITE_FLAG) == WRITE_FLAG {
        set_writer(e, this, thread);
        true
    } else {
        false
    }
}

// Typed from 00aa62c0
/// Releases a read hold: `InterlockedDecrement` of the lock word.
pub fn fn_00aa62c0(e: &mut Engine, this: Ptr) {
    e.call(INTERLOCKED_DECREMENT, &args![this]);
}

// Typed from 00aa62e0
/// Releases a write hold: decrements the word (not interlocked); when only
/// the write flag is left, exchanges it for 0 (compare-exchange against
/// the word read again) and clears the writer.
pub fn fn_00aa62e0(e: &mut Engine, this: Ptr) {
    let word = lock_word(e, this).wrapping_sub(1);
    e.mem.set_u32(this.addr(), word);
    if lock_word(e, this) == WRITE_FLAG {
        let current = lock_word(e, this);
        compare_exchange(e, this, 0, current);
        set_writer(e, this, 0);
    }
}

// Typed from 00aa6330
/// True when the current thread is the lock's writer.
pub fn fn_00aa6330(e: &mut Engine, this: Ptr) -> bool {
    let thread = current_thread_id(e);
    thread == writer(e, this)
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_6120, fn_00aa6120(Ptr)-> bool),
        entry!(0x00aa_61b0, fn_00aa61b0(Ptr)-> bool),
        entry!(0x00aa_6220, fn_00aa6220(Ptr)-> bool),
        entry!(0x00aa_62c0, fn_00aa62c0(Ptr)),
        entry!(0x00aa_62e0, fn_00aa62e0(Ptr)),
        entry!(0x00aa_6330, fn_00aa6330(Ptr)-> bool),
    ]
}
