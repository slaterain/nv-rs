//! The smaller C runtime pieces of the translation's `units/crt/misc2.rs`: the error texts
//! (`_get_sys_err_msg`, `strerror`, `__sys_nerr`, `__sys_errlist`), `_commit`, `___get_sigabrt`,
//! `__statfp` and `__clrfp`, the null-locale wrapper `00ecdf2d`, and the `__finally` blocks that
//! give a lock or a handle back.
//!
//! A `__finally` block runs on its function's frame; the frame words it reads are its arguments,
//! as the translations take them. The exe's structured exception frames (`__SEH_prolog4`) are not
//! modelled, as in the translations: `_commit` runs its `__finally` block on the way out by
//! calling it. The x87 status word is not modelled either: `__statfp` and `__clrfp` answer 0, as
//! their translations do. No floats are computed here; `00ecdf2d` hands back the double its callee
//! leaves.

use super::{math, runtime, signed, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `_getptd_noexit` (`00ed1165`), `__calloc_crt` (`00ed0d24`, overridable), `strcpy_s`
/// (`00ec65a6`) and `__invoke_watson` (`00ec7b08`).
const GETPTD_NOEXIT: u32 = 0x00ed_1165;
const CALLOC_CRT: u32 = 0x00ed_0d24;
const STRCPY_S: u32 = 0x00ec_65a6;
const INVOKE_WATSON: u32 = 0x00ec_7b08;
/// `_unlock` (`00edde5f`), `___lock_fhandle` (`00ee2ebc`), `__get_osfhandle` (`00ee2e45`) and
/// `__unlock_fhandle` (`00ee2f5c`), cdecl, one word.
const UNLOCK: u32 = 0x00ed_de5f;
const LOCK_FHANDLE: u32 = 0x00ee_2ebc;
const GET_OSFHANDLE: u32 = 0x00ee_2e45;
const UNLOCK_FHANDLE: u32 = 0x00ee_2f5c;
/// The import slots of KERNEL32 `FlushFileBuffers` and `GetLastError`.
const FLUSH_FILE_BUFFERS: u32 = 0x00fd_f138;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
/// `00ecde0e`, cdecl: two words and a locale, a double in `ST0`.
const FN_00ECDE0E: u32 = 0x00ec_de0e;
/// The handle table (`__pioinfo`, 32 0x40-byte entries a block) and its length (`_nhandle`).
const PIOINFO: u32 = 0x0127_0960;
const NHANDLE: u32 = 0x0127_094c;
/// `strerror`'s fallback text (the "out of memory" message), `_sys_nerr`, `_sys_errlist` and the
/// encoded `SIGABRT` handler.
const STRERROR_FALLBACK: u32 = 0x010f_2060;
const SYS_NERR_WORD: u32 = 0x011c_2a78;
const SYS_ERRLIST_TABLE: u32 = 0x011c_29c8;
const SIGABRT_HANDLER: u32 = 0x0127_0718;
/// The size of the thread's `strerror` buffer (+0x24 of its CRT data block).
const STRERROR_BUFFER: u32 = 0x86;
/// `EBADF`.
const EBADF: u32 = 9;

// Typed from 00ecdb1a
/// `_get_sys_err_msg`, cdecl, an error number: its text from `_sys_errlist`; a number below 0 or
/// not below `_sys_nerr` (signed) takes `_sys_nerr`'s own entry (the "unknown error" one).
pub fn get_sys_err_msg(e: &mut Engine, number: u32) -> u32 {
    let mut index = number;
    let in_range = signed(number) >= 0 && {
        let count: u32 = typed_call!(FAMILY, 0x00ed_f2a2, sys_nerr(e));
        signed(number) < signed(e.mem.u32(count))
    };
    if !in_range {
        let count: u32 = typed_call!(FAMILY, 0x00ed_f2a2, sys_nerr(e));
        index = e.mem.u32(count);
    }
    let table: u32 = typed_call!(FAMILY, 0x00ed_f2a8, sys_errlist(e));
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00ecdb42
/// `strerror`, cdecl, an error number. Without the thread's data (`_getptd_noexit`), or when its
/// 0x86-byte buffer (+0x24, made with `__calloc_crt` on first use) cannot be had, the fallback
/// text. Otherwise the message is copied into the buffer (`strcpy_s`; a failure calls
/// `__invoke_watson`), which is answered.
pub fn strerror(e: &mut Engine, number: u32) -> u32 {
    let ptd = e.call(GETPTD_NOEXIT, &args![]).u32();
    if ptd == 0 {
        return STRERROR_FALLBACK;
    }
    let slot = ptd.wrapping_add(0x24);
    if e.mem.u32(slot) == 0 {
        let buffer = e.call(CALLOC_CRT, &args![STRERROR_BUFFER, 1u32]).u32();
        e.mem.set_u32(slot, buffer);
        if buffer == 0 {
            return STRERROR_FALLBACK;
        }
    }
    let buffer = e.mem.u32(slot);
    let message: u32 = typed_call!(FAMILY, 0x00ec_db1a, get_sys_err_msg(e, number));
    let refused = e
        .call(STRCPY_S, &args![buffer, STRERROR_BUFFER, message])
        .u32();
    if refused != 0 {
        e.call(INVOKE_WATSON, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
    }
    buffer
}

// Typed from 00ecdf2d
/// The null-locale form of `00ecde0e`, cdecl: its two words and a null locale; the double it
/// leaves in `ST0`.
pub fn fn_00ecdf2d(e: &mut Engine, a: u32, b: u32) -> f64 {
    e.call(FN_00ECDE0E, &args![a, b, 0u32]).f64()
}

// Typed from 00ed049c
/// A `__finally` block of `_setlocale`: `_unlock(0xc)`.
pub fn unlock_block_00ed049c(e: &mut Engine) {
    e.call(UNLOCK, &args![0xcu32]);
}

// Typed from 00ed04a8
/// A `__finally` block of `_setlocale`: `_unlock(0xc)`.
pub fn unlock_block_00ed04a8(e: &mut Engine) {
    e.call(UNLOCK, &args![0xcu32]);
}

// Typed from 00ed5a9a
/// `__statfp`: the x87 status word (`FSTSW`), sign-extended. The engine does not model it; 0 (no
/// exception flags, stack top 0), as the translation answers.
pub fn statfp(_e: &mut Engine) -> u32 {
    0
}

// Typed from 00ed5aaa
/// `__clrfp`: the x87 status word (`FNSTSW`), sign-extended, then its exception flags cleared
/// (`FNCLEX`). The engine does not model it; 0, as the translation answers.
pub fn clrfp(_e: &mut Engine) -> u32 {
    0
}

// Typed from 00edcfff
/// `__read`'s `__finally` block: `__unlock_fhandle` of its handle (`[EBP+8]`).
pub fn read_finally(e: &mut Engine, handle: u32) {
    e.call(UNLOCK_FHANDLE, &args![handle]);
}

// Typed from 00edd150
/// `__lseek`'s `__finally` block: `__unlock_fhandle` of its handle (`[EBP+8]`).
pub fn lseek_finally(e: &mut Engine, handle: u32) {
    e.call(UNLOCK_FHANDLE, &args![handle]);
}

// Typed from 00eddfc1
/// `___get_sigabrt`: the `SIGABRT` handler, decoded (`__decode_pointer`).
pub fn get_sigabrt(e: &mut Engine) -> u32 {
    let encoded = e.mem.u32(SIGABRT_HANDLER);
    typed_call!(
        FAMILY,
        0x00ed_0f92,
        super::crt_b::decode_pointer(e, encoded)
    )
}

// Typed from 00ede142
/// `_raise`'s `__finally` block: `_unlock(0)` when the frame's "locked" word (`EBP-0x1c`) is set.
pub fn raise_finally(e: &mut Engine, locked: u32) {
    if locked != 0 {
        e.call(UNLOCK, &args![0u32]);
    }
}

/// `errno` set to `EBADF`.
fn set_ebadf(e: &mut Engine) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), EBADF);
}

/// Whether a handle's `ioinfo` entry is open (`FOPEN`, bit 0 of its `osfile` byte, +4): the block
/// (`SAR` by 5) and the low five bits times 0x40 in it, unchecked.
fn handle_open(e: &Engine, handle: u32) -> bool {
    let block_slot = PIOINFO.wrapping_add(unsigned(signed(handle) >> 5).wrapping_mul(4));
    let entry = e.mem.u32(block_slot).wrapping_add((handle & 0x1f) << 6);
    e.mem.u8(entry.wrapping_add(4)) & 1 != 0
}

// Typed from 00edf1c1
/// `_commit`, cdecl, a handle. -2 sets `errno` to `EBADF` and answers -1; a handle outside
/// `0.._nhandle` or not open also reports the invalid parameter. With the handle locked
/// (`___lock_fhandle`) and still open, `FlushFileBuffers(_get_osfhandle(handle))`; its failure's
/// `GetLastError` goes to `_doserrno`, `errno` becomes `EBADF` and -1 is answered; success answers
/// 0. A handle closed meanwhile is `EBADF` too. The `__finally` block unlocks it.
pub fn commit(e: &mut Engine, handle: u32) -> u32 {
    if handle == 0xffff_fffe {
        set_ebadf(e);
        return 0xffff_ffff;
    }
    if signed(handle) < 0 || handle >= e.mem.u32(NHANDLE) || !handle_open(e, handle) {
        set_ebadf(e);
        typed_call!(
            FAMILY,
            0x00ec_7c30,
            runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
        );
        return 0xffff_ffff;
    }
    e.call(LOCK_FHANDLE, &args![handle]);
    let result = if handle_open(e, handle) {
        let os_handle = e.call(GET_OSFHANDLE, &args![handle]).u32();
        let error = if e.call(FLUSH_FILE_BUFFERS, &args![os_handle]).u32() == 0 {
            e.call(GET_LAST_ERROR, &args![]).u32()
        } else {
            0
        };
        if error == 0 {
            0
        } else {
            let dos: Ptr = typed_call!(FAMILY, 0x00ec_85f6, runtime::doserrno(e));
            e.mem.set_u32(dos.addr(), error);
            set_ebadf(e);
            0xffff_ffff
        }
    } else {
        set_ebadf(e);
        0xffff_ffff
    };
    typed_call!(FAMILY, 0x00ed_f298, commit_finally(e, handle));
    result
}

// Typed from 00edf298
/// `_commit`'s `__finally` block: `__unlock_fhandle` of its handle (`[EBP+8]`).
pub fn commit_finally(e: &mut Engine, handle: u32) {
    e.call(UNLOCK_FHANDLE, &args![handle]);
}

// Typed from 00edf2a2
/// `__sys_nerr`: the address of `_sys_nerr`.
pub fn sys_nerr(_e: &mut Engine) -> u32 {
    SYS_NERR_WORD
}

// Typed from 00edf2a8
/// `__sys_errlist`: the address of `_sys_errlist`.
pub fn sys_errlist(_e: &mut Engine) -> u32 {
    SYS_ERRLIST_TABLE
}

// Typed from 00edf496
/// A `__finally` block of `__fcloseall`: `_unlock(0x1)`.
pub fn unlock_block_00edf496(e: &mut Engine) {
    e.call(UNLOCK, &args![0x1u32]);
}

// Typed from 00ee2782
/// A `__finally` block of `__tzset_nolock`: `_unlock(0x7)`.
pub fn unlock_block_00ee2782(e: &mut Engine) {
    e.call(UNLOCK, &args![0x7u32]);
}

// Typed from 00ee2c31
/// A `__finally` block of `___tzset`: `_unlock(0x6)`.
pub fn unlock_block_00ee2c31(e: &mut Engine) {
    e.call(UNLOCK, &args![0x6u32]);
}

// Typed from 00ee2c72
/// A `__finally` block of `__isindst`: `_unlock(0x6)`.
pub fn unlock_block_00ee2c72(e: &mut Engine) {
    e.call(UNLOCK, &args![0x6u32]);
}

// Typed from 00ee2f53
/// A `__finally` block of `___lock_fhandle`: `_unlock(0xa)`.
pub fn unlock_block_00ee2f53(e: &mut Engine) {
    e.call(UNLOCK, &args![0xau32]);
}

// Typed from 00ee3056
/// A `__finally` block of `__alloc_osfhnd`: `_unlock(0xa)`.
pub fn unlock_block_00ee3056(e: &mut Engine) {
    e.call(UNLOCK, &args![0xau32]);
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_db1a, get_sys_err_msg(u32) -> u32),
        entry!(0x00ec_db42, strerror(u32) -> u32),
        entry!(0x00ec_df2d, fn_00ecdf2d(u32, u32) -> f64),
        entry!(0x00ed_049c, unlock_block_00ed049c()),
        entry!(0x00ed_04a8, unlock_block_00ed04a8()),
        entry!(0x00ed_5a9a, statfp() -> u32),
        entry!(0x00ed_5aaa, clrfp() -> u32),
        entry!(0x00ed_cfff, read_finally(u32)),
        entry!(0x00ed_d150, lseek_finally(u32)),
        entry!(0x00ed_dfc1, get_sigabrt() -> u32),
        entry!(0x00ed_e142, raise_finally(u32)),
        entry!(0x00ed_f1c1, commit(u32) -> u32),
        entry!(0x00ed_f298, commit_finally(u32)),
        entry!(0x00ed_f2a2, sys_nerr() -> u32),
        entry!(0x00ed_f2a8, sys_errlist() -> u32),
        entry!(0x00ed_f496, unlock_block_00edf496()),
        entry!(0x00ee_2782, unlock_block_00ee2782()),
        entry!(0x00ee_2c31, unlock_block_00ee2c31()),
        entry!(0x00ee_2c72, unlock_block_00ee2c72()),
        entry!(0x00ee_2f53, unlock_block_00ee2f53()),
        entry!(0x00ee_3056, unlock_block_00ee3056()),
    ]
}
