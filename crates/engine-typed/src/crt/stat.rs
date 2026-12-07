//! The runtime pieces of the translation's `units/crt/stat.rs` (batch core-013): `_stat64i32` and
//! what it calls (`__getdrive`, `__dtoxmode`, `_IsRootUNCName`), the multibyte helpers
//! (`_mbspbrk`, `_mbctolower`, `_mbsrchr`, `_mbsdec`, `_mbstok` and their `_l` bodies,
//! `_ismbbtype_l`, `_ismbblead` and `__ismbblead_l`), the locale's case routines `__tolower_l` and
//! `__stricmp_l`, `___crtLCMapStringA`, and `__strlwr_s_l` with `_strlwr_s` (LIBCMT/MSVC 2008).
//!
//! The `_LocaleUpdate` object stays the stack block the exe fills (`00ec660e`, this family's), at
//! the frame offset the translation gives it, and its inlined destructor clears bit 1 of the
//! thread's `_ownlocale` when the constructor set it ([`super::locale::release`]). The `/GS` cookie
//! checks of `_stat64i32` and `__getdrive` are left out, as in the translations. `free`
//! (`00ecd291`) and `_mbsicmp`, `strpbrk`, `strrchr`, `__calloc_crt`, `__fullpath_helper`,
//! `__loctotime64_t`, `__crtLCMapStringA_stat` and the kernel's functions are called by address.
//! No floats.

use super::{low_byte, low_half, runtime, signed, string, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// KERNEL32 import slots: `FindFirstFileA`, `FindClose`, `GetDriveTypeA`,
/// `FileTimeToLocalFileTime`, `FileTimeToSystemTime`, `GetCurrentDirectoryA`, `GetLastError`.
const FIND_FIRST_FILE_A: u32 = 0x00fd_f070;
const FIND_CLOSE: u32 = 0x00fd_f064;
const GET_DRIVE_TYPE_A: u32 = 0x00fd_f0e8;
const FILE_TIME_TO_LOCAL_FILE_TIME: u32 = 0x00fd_f09c;
const FILE_TIME_TO_SYSTEM_TIME: u32 = 0x00fd_f098;
const GET_CURRENT_DIRECTORY_A: u32 = 0x00fd_f0c0;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
/// `strpbrk` (`00ecbf20`), `strrchr` (`00ec6e30`), `_mbsicmp` (`00ec858a`), `__calloc_crt`
/// (`00ed0d24`), `free` (`00ecd291`, overridable), `__fullpath_helper` (`00ec91dc`),
/// `__loctotime64_t` (`00ed7242`) and `__crtLCMapStringA_stat` (`00ed04de`; its locale object in
/// `ECX`, the first word here), cdecl.
const STRPBRK: u32 = 0x00ec_bf20;
const STRRCHR: u32 = 0x00ec_6e30;
const MBSICMP: u32 = 0x00ec_858a;
const CALLOC_CRT: u32 = 0x00ed_0d24;
const FREE: u32 = 0x00ec_d291;
const FULLPATH_HELPER: u32 = 0x00ec_91dc;
const LOCTOTIME64: u32 = 0x00ed_7242;
const CRT_LC_MAP_STRING_A_STAT: u32 = 0x00ed_04de;
/// `"?*"`, `"./\"` and the four extensions `__dtoxmode` marks executable (`.exe`, `.cmd`, `.bat`,
/// `.com`), in `.rdata`.
const TEXT_WILDCARDS: u32 = 0x010f_1fe8;
const TEXT_PATH_MARKS: u32 = 0x010f_1fe4;
const TEXT_EXE: u32 = 0x010f_3428;
const TEXT_CMD: u32 = 0x010f_3420;
const TEXT_BAT: u32 = 0x010f_3418;
const TEXT_COM: u32 = 0x010f_3410;
/// The multibyte info's `ismbcodepage` (+8), locale name (+0xC), code page (+4), `mbctype` (+0x1D)
/// and `mbcasemap` (+0x11D).
const MBC_IS_MULTIBYTE: u32 = 8;
const MBC_NAME: u32 = 0xc;
const MBC_CODE_PAGE: u32 = 4;
const MBC_TYPE: u32 = 0x1d;
const MBC_CASE_MAP: u32 = 0x11d;
/// The locale info's code page (+4), `LC_CTYPE` handle (+0x14), `mb_cur_max` (+0xAC), ctype table
/// (+0xC8) and lower-case map (+0xCC).
const INFO_CODE_PAGE: u32 = 4;
const INFO_LC_CTYPE: u32 = 0x14;
const INFO_MB_CUR_MAX: u32 = 0xac;
const INFO_CTYPE: u32 = 0xc8;
const INFO_LOWER_MAP: u32 = 0xcc;
/// `ENOENT`, `ENOMEM` and `EILSEQ`.
const ENOENT: u32 = 2;
const ENOMEM: u32 = 0xc;
const EILSEQ: u32 = 0x2a;

/// `_LocaleUpdate` of `locale` into the object at `update`.
pub(super) fn locale_update(e: &mut Engine, update: u32, locale: u32) {
    let _: u32 = typed_call!(
        FAMILY,
        0x00ec_660e,
        super::thread_data::locale_update(e, update, locale)
    );
}

/// `_LocaleUpdate`'s inlined destructor.
pub(super) fn release(e: &Engine, update: u32) {
    super::locale::release(e, update);
}

/// The locale object's multibyte info (+4).
fn mbcinfo(e: &Engine, update: u32) -> u32 {
    e.mem.u32(update.wrapping_add(4))
}

/// Whether `byte` is a lead byte of the multibyte info: bit 2 of its `mbctype` entry.
fn lead_byte(e: &Engine, mbcinfo: u32, byte: u8) -> bool {
    e.mem
        .u8(mbcinfo.wrapping_add(MBC_TYPE).wrapping_add(u32::from(byte)))
        & 4
        != 0
}

/// `errno` set to `code`.
fn set_errno(e: &mut Engine, code: u32) {
    super::stdio::set_errno(e, code);
}

/// `errno` set to `EINVAL` and the invalid-parameter report with five zeros.
fn refuse(e: &mut Engine) {
    super::stdio::refuse(e);
}

/// `_doserrno` set to `code`.
fn set_doserrno(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85f6, runtime::doserrno(e));
    e.mem.set_u32(slot.addr(), code);
}

// Typed from 00ed76fc
/// `_mbspbrk`, cdecl: string, control: `_mbspbrk_l` with no locale.
pub fn mbspbrk(e: &mut Engine, string: Ptr, control: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00ed_762f, mbspbrk_l(e, string, control, 0u32))
}

// Typed from 00ed762f
/// `_mbspbrk_l`, cdecl: string, control, locale. With the locale taken (`_LocaleUpdate`): a
/// single-byte code page (`ismbcodepage` clear) is `strpbrk`. Otherwise a null string or control is
/// refused (`EINVAL`, the invalid-parameter report, null). Else the first character of the string
/// found in the control, two-byte characters (lead bytes) compared as pairs; a lead byte at the
/// very end of the control matches any character, as the exe's scan stops there. Answers that
/// character, or null.
pub fn mbspbrk_l(e: &mut Engine, string: Ptr, control: Ptr, locale: u32) -> Ptr {
    e.with_stack(0x10, |e, frame| {
        let update = frame.addr();
        locale_update(e, update, locale);
        let mbc = mbcinfo(e, update);
        if e.mem.u32(mbc.wrapping_add(MBC_IS_MULTIBYTE)) == 0 {
            let found = e.call(STRPBRK, &args![string, control]).u32();
            release(e, update);
            return Ptr::new(found);
        }
        let mut at = string.addr();
        if at == 0 || control.addr() == 0 {
            refuse(e);
            release(e, update);
            return Ptr::new(0);
        }
        if e.mem.u8(at) != 0 {
            loop {
                let mut c = control.addr();
                while e.mem.u8(c) != 0 {
                    let byte = e.mem.u8(c);
                    if lead_byte(e, mbc, byte) {
                        if byte == e.mem.u8(at)
                            && e.mem.u8(c.wrapping_add(1)) == e.mem.u8(at.wrapping_add(1))
                        {
                            break;
                        }
                        let next = c.wrapping_add(1);
                        if e.mem.u8(next) == 0 {
                            break;
                        }
                        c = next;
                    } else if byte == e.mem.u8(at) {
                        break;
                    }
                    c = c.wrapping_add(1);
                }
                if e.mem.u8(c) != 0 {
                    break;
                }
                if lead_byte(e, mbc, e.mem.u8(at)) {
                    at = at.wrapping_add(1);
                    if e.mem.u8(at) == 0 {
                        break;
                    }
                }
                at = at.wrapping_add(1);
                if e.mem.u8(at) == 0 {
                    break;
                }
            }
        }
        let found = if e.mem.u8(at) != 0 { at } else { 0 };
        release(e, update);
        Ptr::new(found)
    })
}

// Typed from 00ed761c
/// `_mbctolower`, cdecl: the character: `_mbctolower_l` with no locale.
pub fn mbctolower(e: &mut Engine, c: u32) -> u32 {
    typed_call!(FAMILY, 0x00ed_7576, mbctolower_l(e, c, 0u32))
}

// Typed from 00ed7576
/// `_mbctolower_l`, cdecl: character, locale. With the locale taken (`_LocaleUpdate`): a single
/// byte that is upper case (`mbctype` bit 4) becomes its `mbcasemap` entry, others stay. A
/// two-byte character whose high byte is not a lead byte stays; otherwise it goes through
/// `___crtLCMapStringA(update, its locale name, LCMAP_LOWERCASE, the two bytes, 2, out, 2, its code
/// page, 1)`, the character staying when that answers 0, else the two bytes out (high first).
pub fn mbctolower_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    e.with_stack(0x18, |e, frame| {
        let update = frame.addr();
        let source = update + 0x14;
        let out = update + 0x10;
        locale_update(e, update, locale);
        let mbc = mbcinfo(e, update);
        let result = if c <= 0xff {
            let entry = mbc.wrapping_add(c);
            if e.mem.u8(entry.wrapping_add(MBC_TYPE)) & 0x10 != 0 {
                u32::from(e.mem.u8(entry.wrapping_add(MBC_CASE_MAP)))
            } else {
                c
            }
        } else {
            let high = low_byte(c >> 8);
            e.mem.set_u8(source, high);
            e.mem.set_u8(source + 1, low_byte(c));
            if lead_byte(e, mbc, high) {
                let name = e.mem.u32(mbc.wrapping_add(MBC_NAME));
                let code_page = e.mem.u32(mbc.wrapping_add(MBC_CODE_PAGE));
                let mapped: u32 = typed_call!(
                    FAMILY,
                    0x00ed_0883,
                    crt_lc_map_string_a(e, update, name, 0x100, source, 2, out, 2, code_page, 1)
                );
                if mapped == 0 {
                    c
                } else {
                    (u32::from(e.mem.u8(out)) << 8).wrapping_add(u32::from(e.mem.u8(out + 1)))
                }
            } else {
                c
            }
        };
        release(e, update);
        result
    })
}

// Typed from 00ed5c21
/// `_ismbbtype_l`, cdecl: locale, character, ctype mask, mbctype mask. With the locale taken
/// (`_LocaleUpdate`): 1 when the character's low byte has a bit of the mbctype mask in the
/// multibyte table, or, with a nonzero ctype mask, a bit of it in the locale's ctype table;
/// otherwise 0.
pub fn ismbbtype_l(e: &mut Engine, locale: u32, c: u32, ctype_mask: u32, mbctype_mask: u32) -> u32 {
    e.with_stack(0x10, |e, frame| {
        let update = frame.addr();
        locale_update(e, update, locale);
        let byte = c & 0xff;
        let mbc = mbcinfo(e, update);
        let kind = e.mem.u8(mbc.wrapping_add(MBC_TYPE).wrapping_add(byte));
        let result = if kind & low_byte(mbctype_mask) != 0 {
            1
        } else {
            let ctype = if ctype_mask == 0 {
                0
            } else {
                let info = e.mem.u32(update);
                let table = e.mem.u32(info.wrapping_add(INFO_CTYPE));
                u32::from(e.mem.u16(table.wrapping_add(byte * 2))) & ctype_mask
            };
            u32::from(ctype != 0)
        };
        release(e, update);
        result
    })
}

// Typed from 00ed5c8d
/// `_ismbblead`, cdecl: the character: `_ismbbtype_l(NULL, character, 0, _MLEAD (4))`.
pub fn ismbblead(e: &mut Engine, c: u32) -> u32 {
    typed_call!(FAMILY, 0x00ed_5c21, ismbbtype_l(e, 0u32, c, 0u32, 4u32))
}

// Typed from 00ed5c74
/// `__ismbblead_l`, cdecl: character, locale: `_ismbbtype_l(locale, character, 0, _MLEAD (4))`.
pub fn ismbblead_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    typed_call!(FAMILY, 0x00ed_5c21, ismbbtype_l(e, locale, c, 0u32, 4u32))
}

// Typed from 00ed5ca5
/// `__mbsdec_l`, cdecl: start, position, locale: the character before `position`. A null start or
/// position is refused (`EINVAL`, the invalid-parameter report, null); a position not after the
/// start answers null (neither takes the locale). With the locale taken: on a single-byte code page
/// `position - 1`; otherwise it counts back over the lead bytes before `position - 1` (down to the
/// start) and answers `position - 1`, or `position - 2` when an odd number of bytes lay between.
pub fn mbsdec_l(e: &mut Engine, start: Ptr, position: Ptr, locale: u32) -> Ptr {
    let (start, position) = (start.addr(), position.addr());
    if start == 0 || position == 0 {
        refuse(e);
        return Ptr::new(0);
    }
    if start >= position {
        return Ptr::new(0);
    }
    e.with_stack(0x10, |e, frame| {
        let update = frame.addr();
        locale_update(e, update, locale);
        let mbc = mbcinfo(e, update);
        let before = position - 1;
        let result = if e.mem.u32(mbc.wrapping_add(MBC_IS_MULTIBYTE)) == 0 {
            before
        } else {
            let mut at = before;
            loop {
                at = at.wrapping_sub(1);
                if start > at || !lead_byte(e, mbc, e.mem.u8(at)) {
                    break;
                }
            }
            before - (position.wrapping_sub(at) & 1)
        };
        release(e, update);
        Ptr::new(result)
    })
}

// Typed from 00ed5d3e
/// `_mbsdec`, cdecl: start, position: `__mbsdec_l` with no locale.
pub fn mbsdec(e: &mut Engine, start: Ptr, position: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00ed_5ca5, mbsdec_l(e, start, position, 0u32))
}

// Typed from 00ec8fb7
/// `__strlwr_s_l`, cdecl: string, size, locale: with the locale taken (`_LocaleUpdate`),
/// `_strlwr_s_l_stat(string, size, the update)`'s answer.
pub fn strlwr_s_l(e: &mut Engine, string: Ptr, size: u32, locale: u32) -> u32 {
    e.with_stack(0x10, |e, frame| {
        let update = frame.addr();
        locale_update(e, update, locale);
        let result: i32 = typed_call!(
            FAMILY,
            0x00ec_8e34,
            super::string_b::strlwr_s_l_stat(e, string, size, update)
        );
        release(e, update);
        unsigned(result)
    })
}

// Typed from 00ec8feb
/// `_strlwr_s`, cdecl: string, size: `__strlwr_s_l` with no locale.
pub fn strlwr_s(e: &mut Engine, string: Ptr, size: u32) -> u32 {
    typed_call!(FAMILY, 0x00ec_8fb7, strlwr_s_l(e, string, size, 0u32))
}

// Typed from 00ee248c
/// `_mbsrchr`, cdecl: string, character: `_mbsrchr_l` with no locale.
pub fn mbsrchr(e: &mut Engine, string: Ptr, c: u32) -> Ptr {
    typed_call!(FAMILY, 0x00ee_23d0, mbsrchr_l(e, string, c, 0u32))
}

// Typed from 00ee23d0
/// `_mbsrchr_l`, cdecl: string, character, locale. With the locale taken (`_LocaleUpdate`): a null
/// string is refused (`EINVAL`, the invalid-parameter report, null); a single-byte code page is
/// `strrchr`. Otherwise the last place the character is, two-byte characters read as one (the lead
/// byte's place answered); the terminating zero counts, and a lead byte just before it leaves the
/// place of that zero when nothing was found before.
pub fn mbsrchr_l(e: &mut Engine, string: Ptr, c: u32, locale: u32) -> Ptr {
    e.with_stack(0x14, |e, frame| {
        let update = frame.addr();
        locale_update(e, update, locale);
        let mut at = string.addr();
        if at == 0 {
            refuse(e);
            release(e, update);
            return Ptr::new(0);
        }
        let mbc = mbcinfo(e, update);
        if e.mem.u32(mbc.wrapping_add(MBC_IS_MULTIBYTE)) == 0 {
            let found = e.call(STRRCHR, &args![at, c]).u32();
            release(e, update);
            return Ptr::new(found);
        }
        let mut found = 0u32;
        loop {
            let mut byte = e.mem.u8(at);
            let mut character = u32::from(byte);
            if lead_byte(e, mbc, byte) {
                at = at.wrapping_add(1);
                byte = e.mem.u8(at);
                if byte == 0 {
                    if found == 0 {
                        found = at;
                    }
                } else {
                    character = (character << 8) | u32::from(byte);
                    if c == character {
                        found = at.wrapping_sub(1);
                    }
                }
            } else if c == character {
                found = at;
            }
            at = at.wrapping_add(1);
            if byte == 0 {
                break;
            }
        }
        release(e, update);
        Ptr::new(found)
    })
}

// Typed from 00ed7185
/// `__dtoxmode`, cdecl: attributes (their low byte), path: the `st_mode` of a file with those
/// attributes. A root (`\` or `/` alone, after any drive), a directory (0x10) or an empty name is
/// `_S_IFDIR | _S_IEXEC` (0x4040), else `_S_IFREG` (0x8000); `_S_IREAD` (0x100) always,
/// `_S_IWRITE` (0x80) unless read-only (bit 0); `_S_IEXEC` (0x40) for a path whose last `.` starts
/// `.exe`, `.cmd`, `.bat` or `.com` (`_mbsrchr`, `_mbsicmp`, stopping at the first that matches).
/// The owner bits are copied to the group and other bits.
pub fn dtoxmode(e: &mut Engine, attributes: u32, path: Ptr) -> u32 {
    let attributes = low_byte(attributes);
    let path = path.addr();
    let name = if e.mem.u8(path.wrapping_add(1)) == b':' {
        path.wrapping_add(2)
    } else {
        path
    };
    let first = e.mem.u8(name);
    let root = (first == b'\\' || first == b'/') && e.mem.u8(name.wrapping_add(1)) == 0;
    let mut mode = if root || attributes & 0x10 != 0 || first == 0 {
        0x4040
    } else {
        0x8000
    };
    mode |= (!(u32::from(attributes) << 7) & 0x80) | 0x100;
    let dot: Ptr = typed_call!(FAMILY, 0x00ee_248c, mbsrchr(e, Ptr::new(path), 0x2eu32));
    if dot.addr() != 0 {
        let executable = [TEXT_EXE, TEXT_CMD, TEXT_BAT, TEXT_COM]
            .into_iter()
            .any(|text| e.call(MBSICMP, &args![dot, text]).u32() == 0);
        if executable {
            mode |= 0x40;
        }
    }
    mode |= (mode >> 3) & 0x38;
    ((mode >> 6) & 7) | mode
}

/// A path separator, `\` or `/`.
fn separator(byte: u8) -> bool {
    byte == b'\\' || byte == b'/'
}

/// The place of the first separator or zero from `at` on.
fn to_separator(e: &Engine, mut at: u32) -> u32 {
    while !separator(e.mem.u8(at)) {
        at = at.wrapping_add(1);
        if e.mem.u8(at) == 0 {
            break;
        }
    }
    at
}

// Typed from 00ec9162
/// `_IsRootUNCName`; its path comes in `ESI` (the one word here): 1 when the path is two
/// separators, a server name, a separator and a share name, with at most one separator after the
/// share. Fewer than 5 characters (`strlen`), not two leading separators, a third one, no server or
/// no share answer 0.
pub fn is_root_unc_name(e: &mut Engine, path: Ptr) -> u32 {
    let path = path.addr();
    if typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, path)) < 5 {
        return 0;
    }
    if !separator(e.mem.u8(path))
        || !separator(e.mem.u8(path.wrapping_add(1)))
        || separator(e.mem.u8(path.wrapping_add(2)))
    {
        return 0;
    }
    let server = path.wrapping_add(3);
    if e.mem.u8(server) == 0 {
        return 0;
    }
    let mut at = to_separator(e, server);
    if e.mem.u8(at) == 0 {
        return 0;
    }
    at = at.wrapping_add(1);
    if e.mem.u8(at) == 0 {
        return 0;
    }
    let at = to_separator(e, at);
    u32::from(e.mem.u8(at) == 0 || e.mem.u8(at.wrapping_add(1)) == 0)
}

// Typed from 00ed74ad
/// `__getdrive`, cdecl, no arguments: the current drive (1 for A:). `GetCurrentDirectoryA(0x105,
/// buffer)`; a longer directory is read again into `__calloc_crt(length + 1, 1)` (`ENOMEM` and none
/// when that fails). No directory gives `errno` `ENOMEM` and 0; a directory without a drive letter
/// 0; else `toupper` of the letter less 0x40. An allocated buffer is freed.
pub fn getdrive(e: &mut Engine) -> u32 {
    e.with_stack(0x110, |e, frame| {
        let mut buffer = frame.addr();
        let mut allocated = false;
        let mut length = e
            .call(GET_CURRENT_DIRECTORY_A, &args![0x105u32, buffer])
            .u32();
        if signed(length) > 0x104 {
            let size = length.wrapping_add(1);
            let block = e.call(CALLOC_CRT, &args![size, 1u32]).u32();
            if block == 0 {
                set_errno(e, ENOMEM);
                length = 0;
            } else {
                buffer = block;
                allocated = true;
                if length != 0 {
                    length = e.call(GET_CURRENT_DIRECTORY_A, &args![size, buffer]).u32();
                }
            }
        }
        let mut drive = 0u32;
        if length == 0 {
            set_errno(e, ENOMEM);
        } else if e.mem.u8(buffer.wrapping_add(1)) == b':' {
            let letter = u32::from(e.mem.u8(buffer));
            drive = typed_call!(FAMILY, 0x00ec_a7f4, string::toupper(e, letter)).wrapping_sub(0x40);
        }
        if allocated {
            e.call(FREE, &args![buffer]);
        }
        drive
    })
}

/// `__loctotime64_t(year, month, day, hour, minute, second, -1)` of the `SYSTEMTIME` at `system`.
fn system_time_to_time64(e: &mut Engine, system: u32) -> u64 {
    let word = |e: &Engine, offset: u32| u32::from(e.mem.u16(system + offset));
    let (year, month, day) = (word(e, 0), word(e, 2), word(e, 6));
    let (hour, minute, second) = (word(e, 8), word(e, 0xa), word(e, 0xc));
    e.call(
        LOCTOTIME64,
        &args![year, month, day, hour, minute, second, 0xffff_ffffu32],
    )
    .u64()
}

/// A 64-bit time stored at `at`.
fn set_time(e: &Engine, at: u32, time: u64) {
    let (low, high) = super::words(time);
    e.mem.set_u32(at, low);
    e.mem.set_u32(at.wrapping_add(4), high);
}

/// The 64-bit time at `from` copied to `to`.
fn copy_time(e: &Engine, to: u32, from: u32) {
    let low = e.mem.u32(from);
    let high = e.mem.u32(from.wrapping_add(4));
    e.mem.set_u32(to, low);
    e.mem.set_u32(to.wrapping_add(4), high);
}

/// `_stat64i32`'s `ENOENT`: `errno` and `_doserrno` 2, -1.
fn not_found(e: &mut Engine) -> i32 {
    set_errno(e, ENOENT);
    set_doserrno(e, ENOENT);
    -1
}

/// The `FILETIME` at `time` as a time: 0 for a zero one (`Some(None)`), `None` when a conversion
/// failed (`FileTimeToLocalFileTime` into `local`, `FileTimeToSystemTime` into `system`,
/// `__loctotime64_t`).
fn convert_time(e: &mut Engine, time: u32, local: u32, system: u32) -> Option<Option<u64>> {
    if e.mem.u32(time) == 0 && e.mem.u32(time.wrapping_add(4)) == 0 {
        return Some(None);
    }
    if e.call(FILE_TIME_TO_LOCAL_FILE_TIME, &args![time, local])
        .u32()
        == 0
    {
        return None;
    }
    if e.call(FILE_TIME_TO_SYSTEM_TIME, &args![local, system])
        .u32()
        == 0
    {
        return None;
    }
    Some(Some(system_time_to_time64(e, system)))
}

// Typed from 00ec923c
/// `_stat64i32`, cdecl: path, out `struct _stat64i32`: 0, or -1 with `errno` set. A null path or
/// out gives `_doserrno` 0, `EINVAL` and the invalid-parameter report. A path with `?` or `*`, or a
/// drive letter alone, is `ENOENT` (`_doserrno` 2 too). The drive is the letter's (`_mbctolower` of
/// the signed letter, less 0x60) or the current one (`__getdrive`). `FindFirstFileA` describes the
/// file; when it finds nothing, a path with `.`, `/` or `\` that is a root (its full path from
/// `__fullpath_helper` 3 characters long or a root UNC name, and `GetDriveTypeA` above 1) is a
/// directory dated 1980-01-01 00:00 local (the helper's block freed either way); anything else is
/// `ENOENT`. A found file's last-write time (0 when none) is `st_mtime`, through
/// `FileTimeToLocalFileTime`, `FileTimeToSystemTime` and `__loctotime64_t(.., -1)`; the access and
/// creation times the same, or `st_mtime` when not kept; a failed conversion maps `GetLastError`
/// (`_dosmaperr`), closes the search and answers -1. Then the search is closed, `st_mode` is
/// `__dtoxmode(attributes, path)`, `st_nlink` 1, `st_size` the low size word, `st_ino`, `st_uid`
/// and `st_gid` 0, and `st_dev` and `st_rdev` the drive less 1.
pub fn stat64i32(e: &mut Engine, path: Ptr, out: Ptr) -> i32 {
    let (path, out) = (path.addr(), out.addr());
    if path == 0 || out == 0 {
        set_doserrno(e, 0);
        refuse(e);
        return -1;
    }
    let wild: Ptr = typed_call!(
        FAMILY,
        0x00ed_76fc,
        mbspbrk(e, Ptr::new(path), Ptr::new(TEXT_WILDCARDS))
    );
    if wild.addr() != 0 {
        return not_found(e);
    }
    let drive = if e.mem.u8(path.wrapping_add(1)) == b':' {
        let letter = e.mem.u8(path);
        if letter != 0 && e.mem.u8(path.wrapping_add(2)) == 0 {
            return not_found(e);
        }
        let letter = unsigned(i32::from(i8::from_ne_bytes([letter])));
        typed_call!(FAMILY, 0x00ed_761c, mbctolower(e, letter)).wrapping_sub(0x60)
    } else {
        typed_call!(FAMILY, 0x00ed_74ad, getdrive(e))
    };
    e.with_stack(0x268, |e, frame| {
        let local = frame.addr() + 4;
        let system = frame.addr() + 0xc;
        let handle_slot = frame.addr() + 0x1c;
        let data = frame.addr() + 0x20;
        let full = frame.addr() + 0x160;
        let handle = e.call(FIND_FIRST_FILE_A, &args![path, data]).u32();
        e.mem.set_u32(handle_slot, handle);
        if handle == 0xffff_ffff {
            e.mem.set_u32(handle_slot, 0);
            let marks: Ptr = typed_call!(
                FAMILY,
                0x00ed_76fc,
                mbspbrk(e, Ptr::new(path), Ptr::new(TEXT_PATH_MARKS))
            );
            if marks.addr() == 0 {
                return not_found(e);
            }
            let name = e
                .call(FULLPATH_HELPER, &args![full, path, 0x104u32, handle_slot])
                .u32();
            let root = name != 0
                && (typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, name)) == 3
                    || typed_call!(FAMILY, 0x00ec_9162, is_root_unc_name(e, Ptr::new(name))) != 0)
                && e.call(GET_DRIVE_TYPE_A, &args![name]).u32() > 1;
            let block = e.mem.u32(handle_slot);
            if block != 0 {
                e.call(FREE, &args![block]);
            }
            if !root {
                return not_found(e);
            }
            e.mem.set_u32(data, 0x10);
            e.mem.set_u32(data + 0x1c, 0);
            e.mem.set_u32(data + 0x20, 0);
            e.mem.set_u8(data + 0x2c, 0);
            let time = e
                .call(
                    LOCTOTIME64,
                    &args![0x7bcu32, 1u32, 1u32, 0u32, 0u32, 0u32, 0xffff_ffffu32],
                )
                .u64();
            set_time(e, out.wrapping_add(0x20), time);
            set_time(e, out.wrapping_add(0x18), time);
            set_time(e, out.wrapping_add(0x28), time);
        } else {
            for (field, offset) in [(0x20u32, 0x14u32), (0x18, 0xc), (0x28, 4)] {
                match convert_time(e, data + offset, local, system) {
                    None => {
                        let error = e.call(GET_LAST_ERROR, &args![]).u32();
                        typed_call!(FAMILY, 0x00ec_8609, super::crt_c::dosmaperr(e, error));
                        let handle = e.mem.u32(handle_slot);
                        e.call(FIND_CLOSE, &args![handle]);
                        return -1;
                    }
                    Some(Some(time)) => set_time(e, out.wrapping_add(field), time),
                    Some(None) if field == 0x20 => set_time(e, out.wrapping_add(field), 0),
                    Some(None) => copy_time(e, out.wrapping_add(field), out.wrapping_add(0x20)),
                }
            }
            let handle = e.mem.u32(handle_slot);
            e.call(FIND_CLOSE, &args![handle]);
        }
        let attributes = e.mem.u32(data);
        let mode: u32 = typed_call!(FAMILY, 0x00ed_7185, dtoxmode(e, attributes, Ptr::new(path)));
        e.mem.set_u16(out.wrapping_add(6), low_half(mode));
        e.mem.set_u16(out.wrapping_add(8), 1);
        let size = e.mem.u32(data + 0x20);
        e.mem.set_u32(out.wrapping_add(0x14), size);
        e.mem.set_u16(out.wrapping_add(4), 0);
        e.mem.set_u16(out.wrapping_add(0xc), 0);
        e.mem.set_u16(out.wrapping_add(0xa), 0);
        let device = drive.wrapping_sub(1);
        e.mem.set_u32(out, device);
        e.mem.set_u32(out.wrapping_add(0x10), device);
        0
    })
}

/// The bytes `__tolower_l` maps through `___crtLCMapStringA` (into `out`, at most 3): 0 keeps the
/// character, 1 answers the first byte out, more the first two (high first).
pub(super) fn mapped_bytes(e: &Engine, written: u32, out: u32) -> Option<u32> {
    match written {
        0 => None,
        1 => Some(u32::from(e.mem.u8(out))),
        _ => Some((u32::from(e.mem.u8(out)) << 8) | u32::from(e.mem.u8(out + 1))),
    }
}

// Typed from 00ec6695
/// `__tolower_l`, cdecl: character, locale. With the locale taken (`_LocaleUpdate`): a character
/// below 0x100 that is upper case (`_UPPER`: through `__isctype_l` when `mb_cur_max` is above 1,
/// else the ctype table) becomes its entry in the lower-case map; other characters below 0x100
/// stay. A larger one is two bytes (high, low) when `mb_cur_max` is above 1 and its high byte (`SAR
/// 8`) is a lead byte (`__isleadbyte_l`); otherwise `errno` becomes `EILSEQ` and only its low byte
/// is mapped. The bytes go through `___crtLCMapStringA(update, LC_CTYPE handle, LCMAP_LOWERCASE,
/// bytes, count, out, 3, code page, 1)`: 0 keeps the character, 1 answers the first byte out, more
/// the first two (high first).
pub fn tolower_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    e.with_stack(0x18, |e, frame| {
        let update = frame.addr();
        let out = update + 0x10;
        let source = update + 0x14;
        locale_update(e, update, locale);
        let info = e.mem.u32(update);
        let multibyte = signed(e.mem.u32(info.wrapping_add(INFO_MB_CUR_MAX))) > 1;
        let mapped = if c < 0x100 {
            let upper = if multibyte {
                typed_call!(
                    FAMILY,
                    0x00ed_41e7,
                    super::locale::isctype_l(e, signed(c), 1u32, update)
                )
            } else {
                let table = e.mem.u32(info.wrapping_add(INFO_CTYPE));
                u32::from(e.mem.u16(table.wrapping_add(c.wrapping_mul(2)))) & 1
            };
            if upper != 0 {
                let info = e.mem.u32(update);
                let map = e.mem.u32(info.wrapping_add(INFO_LOWER_MAP));
                Some(u32::from(e.mem.u8(map.wrapping_add(c))))
            } else {
                None
            }
        } else {
            let high = unsigned(signed(c) >> 8);
            let lead = multibyte
                && typed_call!(
                    FAMILY,
                    0x00ed_419c,
                    super::locale::isleadbyte_l(e, high & 0xff, update)
                ) != 0;
            let count = if lead {
                e.mem.write(source, &[low_byte(high), low_byte(c), 0]);
                2u32
            } else {
                set_errno(e, EILSEQ);
                e.mem.write(source, &[low_byte(c), 0]);
                1
            };
            let info = e.mem.u32(update);
            let lcid = e.mem.u32(info.wrapping_add(INFO_LC_CTYPE));
            let code_page = e.mem.u32(info.wrapping_add(INFO_CODE_PAGE));
            let written: u32 = typed_call!(
                FAMILY,
                0x00ed_0883,
                crt_lc_map_string_a(e, update, lcid, 0x100, source, count, out, 3, code_page, 1)
            );
            mapped_bytes(e, written, out)
        };
        release(e, update);
        mapped.unwrap_or(c)
    })
}

// Typed from 00ec680f
/// `__stricmp_l`, cdecl: first, second, locale. With the locale taken (`_LocaleUpdate`): a null
/// string is refused (`EINVAL`, the invalid-parameter report, `0x7fffffff`). A locale with no
/// `LC_CTYPE` handle (the C locale) compares with `___ascii_stricmp`; otherwise both strings go
/// through `__tolower_l` (with the update object as the locale) a byte at a time until the first
/// string's character is 0 or they differ, answering the difference.
pub fn stricmp_l(e: &mut Engine, first: Ptr, second: Ptr, locale: u32) -> i32 {
    e.with_stack(0x10, |e, frame| {
        let update = frame.addr();
        locale_update(e, update, locale);
        if first.addr() == 0 || second.addr() == 0 {
            refuse(e);
            release(e, update);
            return 0x7fff_ffff;
        }
        let info = e.mem.u32(update);
        let result = if e.mem.u32(info.wrapping_add(INFO_LC_CTYPE)) == 0 {
            typed_call!(FAMILY, 0x00ec_67d6, string::ascii_stricmp(e, first, second))
        } else {
            let (mut a, mut b) = (first.addr(), second.addr());
            loop {
                let x = u32::from(e.mem.u8(a));
                let x: u32 = typed_call!(FAMILY, 0x00ec_6695, tolower_l(e, x, update));
                a = a.wrapping_add(1);
                let y = u32::from(e.mem.u8(b));
                let y: u32 = typed_call!(FAMILY, 0x00ec_6695, tolower_l(e, y, update));
                b = b.wrapping_add(1);
                if x == 0 || x != y {
                    break signed(x.wrapping_sub(y));
                }
            }
        };
        release(e, update);
        result
    })
}

// Typed from 00ed0883
/// `___crtLCMapStringA`, cdecl, nine words: takes the locale (`_LocaleUpdate`) and hands the update
/// object (in `ECX`) and the eight other words to `__crtLCMapStringA_stat`, answering its result.
#[allow(clippy::too_many_arguments)]
pub fn crt_lc_map_string_a(
    e: &mut Engine,
    locale: u32,
    lcid: u32,
    flags: u32,
    source: u32,
    source_count: u32,
    dest: u32,
    dest_count: u32,
    code_page: u32,
    error: u32,
) -> u32 {
    e.with_stack(0x10, |e, frame| {
        let update = frame.addr();
        locale_update(e, update, locale);
        let result = e
            .call(
                CRT_LC_MAP_STRING_A_STAT,
                &args![
                    update,
                    lcid,
                    flags,
                    source,
                    source_count,
                    dest,
                    dest_count,
                    code_page,
                    error
                ],
            )
            .u32();
        release(e, update);
        result
    })
}

// Typed from 00ece23e
/// `_mbstok`, cdecl: string, delimiters: `_mbstok_l` with no locale.
pub fn mbstok(e: &mut Engine, string: Ptr, delimiters: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00ec_e21d, mbstok_l(e, string, delimiters, 0u32))
}

// Typed from 00ece21d
/// `_mbstok_l`, cdecl: string, delimiters, locale: `_mbstok_s_l` with the thread's token position
/// (`_getptd()` + 0x20, `_mtoken`).
pub fn mbstok_l(e: &mut Engine, string: Ptr, delimiters: Ptr, locale: u32) -> Ptr {
    let ptd = typed_call!(FAMILY, 0x00ed_11de, super::threads::getptd(e));
    let context = Ptr::new(ptd.wrapping_add(0x20));
    typed_call!(
        FAMILY,
        0x00ed_fa19,
        mbstok_s_l(e, string, delimiters, context, locale)
    )
}

/// `__ismbblead_l` of `byte` with the update object as the locale.
fn is_lead(e: &mut Engine, byte: u8, update: u32) -> bool {
    typed_call!(FAMILY, 0x00ed_5c74, ismbblead_l(e, u32::from(byte), update)) != 0
}

/// `_mbstok_s_l`'s delimiter scan for the character at `at`: where it stopped (on the delimiter
/// that matched, or on the terminating zero), whether a lead byte at the end of the delimiters
/// stopped it, and whether a pair matched.
fn mbstok_scan(e: &mut Engine, delimiters: u32, at: u32, update: u32) -> (u32, bool, bool) {
    let mut d = delimiters;
    while e.mem.u8(d) != 0 {
        let byte = e.mem.u8(d);
        if is_lead(e, byte, update) {
            let next = d.wrapping_add(1);
            let second = e.mem.u8(next);
            if second == 0 {
                return (next, true, false);
            }
            if e.mem.u8(d) == e.mem.u8(at) && second == e.mem.u8(at.wrapping_add(1)) {
                return (d, false, true);
            }
            d = next;
        } else if e.mem.u8(d) == e.mem.u8(at) {
            return (d, false, false);
        }
        d = d.wrapping_add(1);
    }
    (d, false, false)
}

// Typed from 00edfa19
/// `_mbstok_s_l`, cdecl: string, delimiters, context, locale. A null context or delimiters, or a
/// null string with a null `*context`, is refused (`EINVAL`, the invalid-parameter report, null).
/// With the locale taken (`_LocaleUpdate`): a single-byte code page is `strtok_s`. Otherwise, from
/// the string (or `*context`), leading delimiters are skipped (pairs compared whole; a lead byte at
/// the end of the delimiters, or one ending the string, sets `errno` `EILSEQ` and ends the skip);
/// the token runs to the next delimiter, which is overwritten with zeros (both bytes of a pair) and
/// stepped over, or to the end of the string (a lead byte before the end is zeroed). `*context`
/// gets where the scan stopped; the answer is the token's start, or null when it is empty.
pub fn mbstok_s_l(e: &mut Engine, string: Ptr, delimiters: Ptr, context: Ptr, locale: u32) -> Ptr {
    let (mut at, delimiters, context) = (string.addr(), delimiters.addr(), context.addr());
    if context == 0 || delimiters == 0 || (at == 0 && e.mem.u32(context) == 0) {
        refuse(e);
        return Ptr::new(0);
    }
    e.with_stack(0x10, |e, frame| {
        let update = frame.addr();
        locale_update(e, update, locale);
        let mbc = mbcinfo(e, update);
        if e.mem.u32(mbc.wrapping_add(MBC_IS_MULTIBYTE)) == 0 {
            let token: Ptr = typed_call!(
                FAMILY,
                0x00ec_c5f8,
                super::stdio_b::strtok_s(e, string, Ptr::new(delimiters), Ptr::new(context))
            );
            release(e, update);
            return token;
        }
        if at == 0 {
            at = e.mem.u32(context);
        }
        while e.mem.u8(at) != 0 {
            let (d, lead_at_end, _) = mbstok_scan(e, delimiters, at, update);
            if lead_at_end {
                set_errno(e, EILSEQ);
            }
            if e.mem.u8(d) == 0 {
                break;
            }
            if is_lead(e, e.mem.u8(at), update) {
                at = at.wrapping_add(1);
                if e.mem.u8(at) == 0 {
                    set_errno(e, EILSEQ);
                    break;
                }
            }
            at = at.wrapping_add(1);
        }
        let start = at;
        while e.mem.u8(at) != 0 {
            let (d, _, pair) = mbstok_scan(e, delimiters, at, update);
            if e.mem.u8(d) != 0 {
                e.mem.set_u8(at, 0);
                at = at.wrapping_add(1);
                if pair {
                    e.mem.set_u8(at, 0);
                    at = at.wrapping_add(1);
                }
                break;
            }
            if is_lead(e, e.mem.u8(at), update) {
                let next = at.wrapping_add(1);
                if e.mem.u8(next) == 0 {
                    e.mem.set_u8(at, 0);
                    break;
                }
                at = next;
            }
            at = at.wrapping_add(1);
        }
        e.mem.set_u32(context, at);
        let token = if start == at { 0 } else { start };
        release(e, update);
        Ptr::new(token)
    })
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_6695, tolower_l(u32, u32) -> u32),
        entry!(0x00ec_680f, stricmp_l(Ptr, Ptr, u32) -> i32),
        entry!(0x00ec_8fb7, strlwr_s_l(Ptr, u32, u32) -> u32),
        entry!(0x00ec_8feb, strlwr_s(Ptr, u32) -> u32),
        entry!(0x00ec_9162, is_root_unc_name(Ptr) -> u32),
        entry!(0x00ec_923c, stat64i32(Ptr, Ptr) -> i32),
        entry!(0x00ec_e21d, mbstok_l(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00ec_e23e, mbstok(Ptr, Ptr) -> Ptr),
        entry!(
            0x00ed_0883,
            crt_lc_map_string_a(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ed_5c21, ismbbtype_l(u32, u32, u32, u32) -> u32),
        entry!(0x00ed_5c74, ismbblead_l(u32, u32) -> u32),
        entry!(0x00ed_5c8d, ismbblead(u32) -> u32),
        entry!(0x00ed_5ca5, mbsdec_l(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00ed_5d3e, mbsdec(Ptr, Ptr) -> Ptr),
        entry!(0x00ed_7185, dtoxmode(u32, Ptr) -> u32),
        entry!(0x00ed_74ad, getdrive() -> u32),
        entry!(0x00ed_7576, mbctolower_l(u32, u32) -> u32),
        entry!(0x00ed_761c, mbctolower(u32) -> u32),
        entry!(0x00ed_762f, mbspbrk_l(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00ed_76fc, mbspbrk(Ptr, Ptr) -> Ptr),
        entry!(0x00ed_fa19, mbstok_s_l(Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(0x00ee_23d0, mbsrchr_l(Ptr, u32, u32) -> Ptr),
        entry!(0x00ee_248c, mbsrchr(Ptr, u32) -> Ptr),
    ]
}
