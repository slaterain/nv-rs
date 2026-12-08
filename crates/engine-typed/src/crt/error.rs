//! The C runtime's Windows-error mapping: `_doserrno`, `_get_errno_from_oserr` and `_dosmaperr`.

use super::FAMILY;
use engine_core::{args, typed_call, Engine, Ptr};

/// `__getptd_noexit` (`00ed1165`): the thread's CRT data block, or 0.
const GETPTD_NOEXIT: u32 = 0x00ed_1165;
/// `_doserrno`'s static fallback (`011c18c4`, used when the thread has no block) and the
/// `errtable` of (Windows error, `errno`) pairs (`011c1758`, 45 entries).
const DOSERRNO_FALLBACK: u32 = 0x011c_18c4;
const ERROR_TABLE: u32 = 0x011c_1758;

// Typed from 00ec85f6
/// `__doserrno`, cdecl: the address of the thread's `_doserrno` (+0xC of its CRT data block,
/// `__getptd_noexit`), or the static one at `011c18c4` when the thread has no block.
pub fn doserrno(e: &mut Engine) -> Ptr {
    let block = e.call(GETPTD_NOEXIT, &args![]).u32();
    if block == 0 {
        Ptr::new(DOSERRNO_FALLBACK)
    } else {
        Ptr::new(block.wrapping_add(0xc))
    }
}

// Typed from 00ec85a1
/// `_get_errno_from_oserr`, cdecl: the `errno` for a Windows error: the table at `011c1758`
/// (45 pairs); errors 0x13 to 0x24 give `EACCES` (0xD); errors 0xBC to 0xCA give `ENOEXEC` (8);
/// anything else `EINVAL` (0x16).
pub fn get_errno_from_oserr(e: &mut Engine, code: u32) -> u32 {
    for index in 0..0x2du32 {
        if code == e.mem.u32(ERROR_TABLE + 8 * index) {
            return e.mem.u32(ERROR_TABLE + 8 * index + 4);
        }
    }
    if code.wrapping_sub(0x13) <= 0x11 {
        return 0xd;
    }
    if code.wrapping_sub(0xbc) > 0xe {
        0x16
    } else {
        8
    }
}

// Typed from 00ec8609
/// `_dosmaperr`, cdecl: stores the Windows error in `_doserrno` and its `errno`
/// (`_get_errno_from_oserr`) in `errno`.
pub fn dosmaperr(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85f6, doserrno(e));
    e.mem.set_u32(slot.addr(), code);
    let mapped = typed_call!(FAMILY, 0x00ec_85a1, get_errno_from_oserr(e, code));
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
    e.mem.set_u32(slot.addr(), mapped);
}
