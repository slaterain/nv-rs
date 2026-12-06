//! The smaller C runtime pieces of the translation's `units/crt/misc2.rs`: the null-locale wrappers
//! (`_mbsnbcpy`, `_wcstombs`, `_wcstombs_s`, `_mbsnbcmp`, `_mbsnbicmp` and the game's own copies
//! of the two compares), `std::exception`'s destructor, the flushing family (`_fflush_nolock`,
//! `flsall`, `fflush`, `_flushall`), `wcslen`, and the `__finally` blocks (unlocks) of `printf`,
//! `_fread_s`, `_ftell`, `_fseek`, `_getcwd`, `flsall` and `fflush`.
//!
//! The structured exception frames of `flsall` and `fflush` are not modelled, as in the
//! translations: each runs its `__finally` blocks on the way out by calling them. `free`
//! (`00ecd291`, overridable), `_commit`, `_lock`, `_unlock` and the locale-taking routines the
//! wrappers pass on to are called by address; the stream locks, `_flush`, `_fileno` and
//! `__iob_func` are this family's (`stdio.rs`, `crt_e.rs`, `crt_a.rs`).

use super::{crt_a, crt_e, signed, stdio, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `free` (`00ecd291`, overridable), `_lock` (`00eddf39`), `_unlock` (`00edde5f`) and `_commit`
/// (`00edf1c1`), cdecl, one word.
const FREE: u32 = 0x00ec_d291;
const LOCK: u32 = 0x00ed_df39;
const UNLOCK: u32 = 0x00ed_de5f;
const COMMIT: u32 = 0x00ed_f1c1;
/// The routines the null-locale wrappers pass on to, the locale last: `_mbsnbcpy_l`
/// (`00eca820`), `__wcstombs_l_helper` (`00ecaa70`), `__wcstombs_s_l` (`00ecaccc`),
/// `__mbsnbcmp_l` (`00ecb6df`) and `__mbsnbicmp_l` (`00ecb863`).
const MBSNBCPY_L: u32 = 0x00ec_a820;
const WCSTOMBS_L_HELPER: u32 = 0x00ec_aa70;
const WCSTOMBS_S_L: u32 = 0x00ec_accc;
const MBSNBCMP_L: u32 = 0x00ec_b6df;
const MBSNBICMP_L: u32 = 0x00ec_b863;
/// `std::exception`'s vtable (`010f1fa4`).
const EXCEPTION_VTABLE: u32 = 0x010f_1fa4;
/// `__piob`, the stream table (`01270a70`), and `_nstream`, its length (`01271a80`).
const PIOB: u32 = 0x0127_0a70;
const NSTREAM: u32 = 0x0127_1a80;
/// The stream's flags (`_flag`, +0xc): in use (`_IOREAD|_IOWRT|_IORW`), being written
/// (`_IOWRT`) and opened for commit (`_IOCOMMIT`).
const FLAGS: u32 = 0xc;
const IN_USE: u8 = 0x83;
const WRITING: u8 = 0x2;
const COMMIT_ON_FLUSH: u32 = 0x4000;
/// The stdout stream's place in `_iob` (`__iob_func()` + 0x20).
const STDOUT: u32 = 0x20;

// Typed from 0071cfd0
/// `_mbsnbcmp` (the game's own copy), cdecl: its three words passed to `_mbsnbcmp` (`00ecb849`).
pub fn game_mbsnbcmp(e: &mut Engine, a: u32, b: u32, count: u32) -> u32 {
    typed_call!(FAMILY, 0x00ec_b849, mbsnbcmp(e, a, b, count))
}

// Typed from 0071cff0
/// `_mbsnicmp` (the game's own copy), cdecl: its three words passed to `_mbsnbicmp` (`00ecba8e`).
pub fn game_mbsnicmp(e: &mut Engine, a: u32, b: u32, count: u32) -> u32 {
    typed_call!(FAMILY, 0x00ec_ba8e, mbsnbicmp(e, a, b, count))
}

// Typed from 00ec79a1
/// `std::exception::~exception`, thiscall: the vtable becomes `std::exception`'s and, when the
/// "owns its text" word (+0x8, read before the store) is set, the text (+0x4) is freed.
pub fn exception_destructor(e: &mut Engine, this: u32) {
    let owns = e.mem.u32(this.wrapping_add(8));
    e.mem.set_u32(this, EXCEPTION_VTABLE);
    if owns != 0 {
        let text = e.mem.u32(this.wrapping_add(4));
        e.call(FREE, &args![text]);
    }
}

// Typed from 00ec9de6
/// `printf`'s `__finally` block: `_unlock_file2(1, stdout)`.
pub fn printf_finally(e: &mut Engine) {
    let iob: Ptr = typed_call!(FAMILY, 0x00ec_df44, crt_a::iob_func(e));
    typed_call!(
        FAMILY,
        0x00ec_e0ca,
        stdio::unlock_file2(e, 1, Ptr::new(iob.addr().wrapping_add(STDOUT)))
    );
}

// Typed from 00eca903
/// `_mbsnbcpy`, cdecl: target, source, byte count; `_mbsnbcpy_l` with no locale.
pub fn mbsnbcpy(e: &mut Engine, target: u32, source: u32, count: u32) -> u32 {
    e.call(MBSNBCPY_L, &args![target, source, count, 0u32])
        .u32()
}

// Typed from 00ecacb2
/// `_wcstombs`, cdecl: target, wide text, count; `__wcstombs_l_helper` with no locale.
pub fn wcstombs(e: &mut Engine, target: u32, text: u32, count: u32) -> u32 {
    e.call(WCSTOMBS_L_HELPER, &args![target, text, count, 0u32])
        .u32()
}

// Typed from 00ecad86
/// `_wcstombs_s`, cdecl: count out, target, its size, wide text, count; `__wcstombs_s_l` with no
/// locale.
pub fn wcstombs_s(e: &mut Engine, out: u32, target: u32, size: u32, text: u32, count: u32) -> u32 {
    e.call(WCSTOMBS_S_L, &args![out, target, size, text, count, 0u32])
        .u32()
}

// Typed from 00ecb39e
/// `_fread_s`'s `__finally` block: `__unlock_file` of its stream (`[EBP+0x18]`).
pub fn fread_s_finally(e: &mut Engine, stream: u32) {
    typed_call!(FAMILY, 0x00ec_e08e, stdio::unlock_file(e, Ptr::new(stream)));
}

// Typed from 00ecb5c6
/// `_ftell`'s `__finally` block: `__unlock_file` of its stream (`[EBP+8]`).
pub fn ftell_finally(e: &mut Engine, stream: u32) {
    typed_call!(FAMILY, 0x00ec_e08e, stdio::unlock_file(e, Ptr::new(stream)));
}

// Typed from 00ecb6d5
/// `_fseek`'s `__finally` block: `__unlock_file` of its stream (`[EBP+8]`).
pub fn fseek_finally(e: &mut Engine, stream: u32) {
    typed_call!(FAMILY, 0x00ec_e08e, stdio::unlock_file(e, Ptr::new(stream)));
}

// Typed from 00ecb849
/// `_mbsnbcmp`, cdecl: two texts and a byte count; `__mbsnbcmp_l` with no locale.
pub fn mbsnbcmp(e: &mut Engine, a: u32, b: u32, count: u32) -> u32 {
    e.call(MBSNBCMP_L, &args![a, b, count, 0u32]).u32()
}

// Typed from 00ecba8e
/// `_mbsnbicmp`, cdecl: two texts and a byte count; `__mbsnbicmp_l` with no locale.
pub fn mbsnbicmp(e: &mut Engine, a: u32, b: u32, count: u32) -> u32 {
    e.call(MBSNBICMP_L, &args![a, b, count, 0u32]).u32()
}

// Typed from 00eccc1c
/// `_getcwd`'s `__finally` block: `_unlock(7)` (the environment lock).
pub fn getcwd_finally(e: &mut Engine) {
    e.call(UNLOCK, &args![7u32]);
}

// Typed from 00ecd94e
/// `_fflush_nolock`, cdecl, a stream. Null flushes every stream (`flsall(0)`). Otherwise `_flush`
/// failing answers -1; a stream opened for commit (0x4000) is committed (`_commit` of `_fileno`),
/// a failure answering -1; else 0.
pub fn fflush_nolock(e: &mut Engine, stream: u32) -> u32 {
    if stream == 0 {
        return typed_call!(FAMILY, 0x00ec_d996, flsall(e, 0u32));
    }
    let flushed: i32 = typed_call!(FAMILY, 0x00ec_d8e6, stdio::flush(e, Ptr::new(stream)));
    if flushed != 0 {
        return u32::MAX;
    }
    if e.mem.u32(stream.wrapping_add(FLAGS)) & COMMIT_ON_FLUSH != 0 {
        let handle: u32 = typed_call!(FAMILY, 0x00ed_806c, crt_e::fileno(e, Ptr::new(stream)));
        return if e.call(COMMIT, &args![handle]).u32() != 0 {
            u32::MAX
        } else {
            0
        };
    }
    0
}

// Typed from 00ecd996
/// `flsall`, cdecl, the mode: 1 flushes every stream in use and answers how many flushed (did not
/// answer -1); 0 flushes those being written and answers -1 when one failed, else 0; any other
/// mode flushes nothing and answers 0. Under `_lock(1)` each set slot of `__piob` (below
/// `_nstream`, signed) whose stream is in use is locked (`_lock_file2`), read again from the table
/// and checked again, flushed (`_fflush_nolock`) and unlocked (the inner `__finally` block).
pub fn flsall(e: &mut Engine, mode: u32) -> u32 {
    let mut flushed = 0u32;
    let mut failed = 0u32;
    e.call(LOCK, &args![1u32]);
    let mut index = 0u32;
    while signed(index) < signed(e.mem.u32(NSTREAM)) {
        let stream = slot_stream(e, index);
        if stream != 0 && e.mem.u8(stream.wrapping_add(FLAGS)) & IN_USE != 0 {
            typed_call!(
                FAMILY,
                0x00ec_e05c,
                stdio::lock_file2(e, signed(index), Ptr::new(stream))
            );
            let stream = slot_stream(e, index);
            let flags = e.mem.u8(stream.wrapping_add(FLAGS));
            if flags & IN_USE != 0 {
                if mode == 1 {
                    if typed_call!(FAMILY, 0x00ec_d94e, fflush_nolock(e, stream)) != u32::MAX {
                        flushed = flushed.wrapping_add(1);
                    }
                } else if mode == 0
                    && flags & WRITING != 0
                    && typed_call!(FAMILY, 0x00ec_d94e, fflush_nolock(e, stream)) == u32::MAX
                {
                    failed = u32::MAX;
                }
            }
            typed_call!(FAMILY, 0x00ec_da38, flsall_finally_stream(e, index));
        }
        index = index.wrapping_add(1);
    }
    typed_call!(FAMILY, 0x00ec_da67, flsall_finally(e));
    if mode == 1 {
        flushed
    } else {
        failed
    }
}

/// The stream in `__piob`'s slot `index`.
fn slot_stream(e: &Engine, index: u32) -> u32 {
    let table = e.mem.u32(PIOB);
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00ecda38
/// `flsall`'s inner `__finally` block: `_unlock_file2(index, __piob[index])`, the index being the
/// frame's loop word.
pub fn flsall_finally_stream(e: &mut Engine, index: u32) {
    let stream = slot_stream(e, index);
    typed_call!(
        FAMILY,
        0x00ec_e0ca,
        stdio::unlock_file2(e, signed(index), Ptr::new(stream))
    );
}

// Typed from 00ecda67
/// `flsall`'s outer `__finally` block: `_unlock(1)`.
pub fn flsall_finally(e: &mut Engine) {
    e.call(UNLOCK, &args![1u32]);
}

// Typed from 00ecda70
/// `fflush`, cdecl, a stream: null flushes every stream (`flsall(0)`); otherwise `_fflush_nolock`
/// with the stream locked (`_lock_file`, then the `__finally` block's `__unlock_file`).
pub fn fflush(e: &mut Engine, stream: u32) -> u32 {
    if stream == 0 {
        return typed_call!(FAMILY, 0x00ec_d996, flsall(e, 0u32));
    }
    typed_call!(FAMILY, 0x00ec_e01b, stdio::lock_file(e, Ptr::new(stream)));
    let result = typed_call!(FAMILY, 0x00ec_d94e, fflush_nolock(e, stream));
    typed_call!(FAMILY, 0x00ec_dab9, fflush_finally(e, stream));
    result
}

// Typed from 00ecdab9
/// `fflush`'s `__finally` block: `__unlock_file` of its stream (`[EBP+8]`).
pub fn fflush_finally(e: &mut Engine, stream: u32) {
    typed_call!(FAMILY, 0x00ec_e08e, stdio::unlock_file(e, Ptr::new(stream)));
}

// Typed from 00ecdac3
/// `_flushall`: `flsall(1)`, how many streams flushed.
pub fn flushall(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00ec_d996, flsall(e, 1u32))
}

// Typed from 00ecdb00
/// `wcslen`, cdecl: the number of 16-bit characters before the zero one.
pub fn wcslen(e: &mut Engine, text: u32) -> u32 {
    let mut length = 0u32;
    while e.mem.u16(text.wrapping_add(length.wrapping_mul(2))) != 0 {
        length = length.wrapping_add(1);
    }
    length
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0071_cfd0, game_mbsnbcmp(u32, u32, u32) -> u32),
        entry!(0x0071_cff0, game_mbsnicmp(u32, u32, u32) -> u32),
        entry!(0x00ec_79a1, exception_destructor(u32)),
        entry!(0x00ec_9de6, printf_finally()),
        entry!(0x00ec_a903, mbsnbcpy(u32, u32, u32) -> u32),
        entry!(0x00ec_acb2, wcstombs(u32, u32, u32) -> u32),
        entry!(
            0x00ec_ad86,
            wcstombs_s(u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ec_b39e, fread_s_finally(u32)),
        entry!(0x00ec_b5c6, ftell_finally(u32)),
        entry!(0x00ec_b6d5, fseek_finally(u32)),
        entry!(0x00ec_b849, mbsnbcmp(u32, u32, u32) -> u32),
        entry!(0x00ec_ba8e, mbsnbicmp(u32, u32, u32) -> u32),
        entry!(0x00ec_cc1c, getcwd_finally()),
        entry!(0x00ec_d94e, fflush_nolock(u32) -> u32),
        entry!(0x00ec_d996, flsall(u32) -> u32),
        entry!(0x00ec_da38, flsall_finally_stream(u32)),
        entry!(0x00ec_da67, flsall_finally()),
        entry!(0x00ec_da70, fflush(u32) -> u32),
        entry!(0x00ec_dab9, fflush_finally(u32)),
        entry!(0x00ec_dac3, flushall() -> u32),
        entry!(0x00ec_db00, wcslen(u32) -> u32),
    ]
}
