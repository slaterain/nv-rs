//! The multibyte code page and locale-information pieces of the translation's
//! `units/crt/locale3.rs` (batch core-009): `CPtoLCID`, `setSBCS`, `setSBUpLow`, `getSystemCP`,
//! `__setmbcp_nolock`, `__setmbcp`, `__getlocaleinfo`, `__crtGetLocaleInfoW`,
//! `__crtGetLocaleInfoA`, `__free_lc_time`, `__free_lconv_num`, `__free_lconv_mon` and
//! `__towlower_l`.
//!
//! `CPtoLCID`, `setSBCS`, `setSBUpLow` and `getSystemCP` take their argument in a register (`EAX`,
//! `EAX`, `ESI`, `ESI`): it is their first word, as the registry passes it. A `_LocaleUpdate` object
//! is a 0x10-byte stack block filled by its constructor (`00ec660e`), and its inlined destructor
//! clears bit 1 of the thread's `_ownlocale` when the constructor set it. `__setmbcp`'s SEH frame
//! is not kept: its `__finally` block (`00ed4145`) is called on the way out, as the exe runs it. The
//! `/GS` cookie checks are left out, as in the translations.

use super::{locale, low_byte, low_half, math, mem, move_up, string, thread_data, threads, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `free` (`00ecd291`), `_malloc_crt` (`00ed0cdf`) and `__calloc_crt` (`00ed0d24`: count, size),
/// which a heap replacer may override.
const FREE: u32 = 0x00ec_d291;
const MALLOC_CRT: u32 = 0x00ed_0cdf;
const CALLOC_CRT: u32 = 0x00ed_0d24;
/// `__invoke_watson` (`00ec7b08`, five words), `isdigit` (`00ec8860`), `___crtLCMapStringA`
/// (`00ed0883`, nine words), `__crtLCMapStringW` (`00ee4774`, eight words), the
/// `_LocaleUpdate`-taking `__crtGetLocaleInfoA` worker (`00ee1e2b`, six words), `_iswctype_l`
/// (`00ee2332`: character, mask, `_LocaleUpdate` object) and `__setmbcp`'s `__finally` block
/// (`00ed4145`), all cdecl.
const INVOKE_WATSON: u32 = 0x00ec_7b08;
const ISDIGIT: u32 = 0x00ec_8860;
const LC_MAP_STRING_A: u32 = 0x00ed_0883;
const LC_MAP_STRING_W: u32 = 0x00ee_4774;
const GET_LOCALE_INFO_A_WORKER: u32 = 0x00ee_1e2b;
const ISWCTYPE_L: u32 = 0x00ee_2332;
const SETMBCP_FINALLY: u32 = 0x00ed_4145;
/// Import slots: `GetCPInfo`, `IsValidCodePage`, `GetOEMCP`, `GetACP`, `GetLocaleInfoW`,
/// `GetLastError`, `InterlockedDecrement` and `InterlockedIncrement`.
const GET_CP_INFO: u32 = 0x00fd_f1d8;
const IS_VALID_CODE_PAGE: u32 = 0x00fd_f1f0;
const GET_OEMCP: u32 = 0x00fd_f1e8;
const GET_ACP: u32 = 0x00fd_f1e4;
const GET_LOCALE_INFO_W: u32 = 0x00fd_f22c;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
/// `fSystemSet`, the initial multibyte information, the code page table (`__rgcpinfo`, five
/// 0x30-byte entries: the code page, the six `mbulinfo` words from +4, the four range lists from
/// +0x10) with its four type bits (`__rgctypeflag`), the global multibyte information
/// (`__ptmbcinfo`), `__globallocalestatus`, and the global copies `__setmbcp` refreshes:
/// `__mbcodepage`, `__ismbcodepage`, `__mblcid`, `__mbulinfo`, `_mbctype` and `_mbcasemap`.
const SYSTEM_SET: u32 = 0x0127_0468;
const INITIAL_MBCINFO: u32 = 0x011c_1df0;
const CP_TABLE: u32 = 0x011c_2220;
const CP_TYPE_FLAGS: u32 = 0x011c_221c;
const GLOBAL_MBCINFO: u32 = 0x011c_2218;
const GLOBAL_LOCALE_STATUS: u32 = 0x011c_2310;
const MB_CODEPAGE: u32 = 0x0127_0478;
const IS_MB_CODEPAGE: u32 = 0x0127_047c;
const MB_LCID: u32 = 0x0127_0480;
const MB_ULINFO: u32 = 0x0127_046c;
const MB_CTYPE: u32 = 0x011c_2010;
const MB_CASEMAP: u32 = 0x011c_2118;
/// The four wide characters `__getlocaleinfo` reads an integer field into.
const INT_FIELD_BUFFER: u32 = 0x0127_045c;
/// The C locale's `lconv` fields the free routines keep: the numeric ones and the monetary ones.
const LCONV_NUM_DEFAULTS: u32 = 0x011c_19d4;
const LCONV_MON_DEFAULTS: u32 = 0x011c_19e0;

/// A `_LocaleUpdate` object for `locale` (a 0x10-byte stack block) while `f` runs, released after.
fn with_locale_update<R>(e: &mut Engine, locale: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_660e,
            thread_data::locale_update(e, update, locale)
        );
        let result = f(e, update);
        locale::release(e, update);
        result
    })
}

// Typed from 00ed3ab9
/// `CPtoLCID` (`EAX`: the code page): the locale of the four East Asian code pages (932 Japanese
/// 0x411, 936 Chinese 0x804, 949 Korean 0x412, 950 Taiwanese 0x404), else 0.
pub fn cp_to_lcid(_e: &mut Engine, code_page: u32) -> u32 {
    match code_page {
        932 => 0x411,
        936 => 0x804,
        949 => 0x412,
        950 => 0x404,
        _ => 0,
    }
}

// Typed from 00ed3ae8
/// `setSBCS` (`EAX`: the multibyte information): a single-byte code page. `mbctype` (+0x1C, 0x101
/// bytes) cleared, code page, multibyte flag and locale (+4, +8, +0xC) and the `mbulinfo` words
/// (+0x10 to +0x1B) zero, then `mbctype` and `mbcasemap` (+0x11D, 0x100 bytes) copied from the
/// initial multibyte information's.
pub fn set_sbcs(e: &mut Engine, info: u32) {
    let _: u32 = typed_call!(
        FAMILY,
        0x00ec_61c0,
        mem::memset(e, info.wrapping_add(0x1c), 0, 0x101u32)
    );
    for offset in [4u32, 8, 0xc, 0x10, 0x14, 0x18] {
        e.mem.set_u32(info.wrapping_add(offset), 0);
    }
    move_up(e, info.wrapping_add(0x1c), INITIAL_MBCINFO + 0x1c, 0x201);
}

/// `mbctype`'s byte at +0x1D + `byte` or'ed with `bits`.
fn mark(e: &Engine, info: u32, byte: u32, bits: u8) {
    let at = info.wrapping_add(0x1d).wrapping_add(byte);
    let old = e.mem.u8(at);
    e.mem.set_u8(at, old | bits);
}

// Typed from 00ed3b4c
/// `setSBUpLow` (`ESI`: the multibyte information): the upper/lower flags (0x10/0x20 in `mbctype`,
/// +0x1D) and the case map (+0x11D) of the 256 single bytes. With the code page's `CPINFO`
/// (`GetCPInfo`) the bytes 0 to 255, with a space for byte 0 and for every lead byte range, are
/// classified (`__crtGetStringTypeA`, `CT_CTYPE1`) and mapped (`___crtLCMapStringA`, lower and
/// upper): an upper byte maps to its lower form, a lower one to its upper form, others to 0.
/// Without it, only 'A' to 'Z' and 'a' to 'z' are.
pub fn set_sb_up_low(e: &mut Engine, info: u32) {
    let code_page = e.mem.u32(info.wrapping_add(4));
    let lcid = e.mem.u32(info.wrapping_add(0xc));
    // The frame from `EBP-0x518` up: the `CPINFO`, the types (+0x14), the upper (+0x214) and
    // lower (+0x314) maps and the bytes (+0x414).
    e.with_stack(0x518, |e, frame| {
        let frame = frame.addr();
        let cpinfo = frame;
        let types = frame + 0x14;
        let upper = frame + 0x214;
        let lower = frame + 0x314;
        let bytes = frame + 0x414;
        if e.call(GET_CP_INFO, &args![code_page, cpinfo]).u32() == 0 {
            case_ascii(e, info);
            return;
        }
        for i in 0..0x100u32 {
            e.mem.set_u8(bytes + i, low_byte(i));
        }
        e.mem.set_u8(bytes, 0x20);
        let mut pair = cpinfo + 6;
        loop {
            let low = e.mem.u8(pair);
            if low == 0 {
                break;
            }
            let high = e.mem.u8(pair + 1);
            if low <= high {
                let count = u32::from(high - low) + 1;
                let _: u32 = typed_call!(
                    FAMILY,
                    0x00ec_61c0,
                    mem::memset(e, bytes + u32::from(low), 0x20, count)
                );
            }
            pair += 2;
        }
        let _: u32 = typed_call!(
            FAMILY,
            0x00ee_13a3,
            locale::crt_get_string_type_a(
                e, 0u32, 1u32, bytes, 0x100u32, types, code_page, lcid, 0u32
            )
        );
        e.call(
            LC_MAP_STRING_A,
            &args![0u32, lcid, 0x100u32, bytes, 0x100u32, lower, 0x100u32, code_page, 0u32],
        );
        e.call(
            LC_MAP_STRING_A,
            &args![0u32, lcid, 0x200u32, bytes, 0x100u32, upper, 0x100u32, code_page, 0u32],
        );
        for i in 0..0x100u32 {
            let kind = e.mem.u16(types + i * 2);
            let map = info.wrapping_add(0x11d + i);
            if kind & 1 != 0 {
                mark(e, info, i, 0x10);
                let to = e.mem.u8(lower + i);
                e.mem.set_u8(map, to);
            } else if kind & 2 != 0 {
                mark(e, info, i, 0x20);
                let to = e.mem.u8(upper + i);
                e.mem.set_u8(map, to);
            } else {
                e.mem.set_u8(map, 0);
            }
        }
    });
}

/// `setSBUpLow` without a `CPINFO` (`00ed3c7b`..`00ed3cd1`): 'A' to 'Z' flagged upper and mapped
/// down, 'a' to 'z' flagged lower and mapped up, every other byte's map 0.
fn case_ascii(e: &Engine, info: u32) {
    for i in 0..0x100u32 {
        let map = info.wrapping_add(0x11d + i);
        if i.wrapping_sub(0x41) <= 0x19 {
            mark(e, info, i, 0x10);
            e.mem.set_u8(map, low_byte(i).wrapping_add(0x20));
        } else if i.wrapping_sub(0x61) <= 0x19 {
            mark(e, info, i, 0x20);
            e.mem.set_u8(map, low_byte(i).wrapping_sub(0x20));
        } else {
            e.mem.set_u8(map, 0);
        }
    }
}

// Typed from 00ed3d83
/// `getSystemCP` (`ESI`: the requested code page): `_MB_CP_OEM` (-2) answers `GetOEMCP()`,
/// `_MB_CP_ANSI` (-3) `GetACP()`, `_MB_CP_LOCALE` (-4) the thread locale's code page (+4), each
/// setting `fSystemSet` to 1; any other value is answered as it is, with `fSystemSet` 0.
pub fn get_system_cp(e: &mut Engine, code_page: u32) -> u32 {
    with_locale_update(e, 0, |e, update| {
        e.mem.set_u32(SYSTEM_SET, 0);
        match code_page {
            0xffff_fffe => {
                e.mem.set_u32(SYSTEM_SET, 1);
                e.call(GET_OEMCP, &args![]).u32()
            }
            0xffff_fffd => {
                e.mem.set_u32(SYSTEM_SET, 1);
                e.call(GET_ACP, &args![]).u32()
            }
            0xffff_fffc => {
                let info = e.mem.u32(update);
                e.mem.set_u32(SYSTEM_SET, 1);
                e.mem.u32(info.wrapping_add(4))
            }
            _ => code_page,
        }
    })
}

// Typed from 00ed3dff
/// `__setmbcp_nolock` (cdecl: code page, multibyte information): fills the information for the code
/// page `getSystemCP` gives. 0 sets a single-byte table (`setSBCS`). A code page of the built-in
/// table takes its four lead-byte range lists, each with its type bit, its `mbulinfo` words and its
/// locale (`CPtoLCID`). UTF-7/UTF-8 (65000/65001) and invalid code pages answer -1. Any other uses
/// `GetCPInfo` ([`set_from_cpinfo`]). The case tables then come from `setSBUpLow`. Answers 0 on
/// success.
pub fn setmbcp_nolock(e: &mut Engine, code_page: u32, info: u32) -> i32 {
    let code_page: u32 = typed_call!(FAMILY, 0x00ed_3d83, get_system_cp(e, code_page));
    if code_page == 0 {
        typed_call!(FAMILY, 0x00ed_3ae8, set_sbcs(e, info));
        return 0;
    }
    if let Some(index) = (0..5u32).find(|i| e.mem.u32(CP_TABLE + i * 0x30) == code_page) {
        let entry = index * 0x30;
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_61c0,
            mem::memset(e, info.wrapping_add(0x1c), 0, 0x101u32)
        );
        for list in 0..4u32 {
            let mut pair = CP_TABLE + 0x10 + entry + list * 8;
            while e.mem.u8(pair) != 0 && e.mem.u8(pair + 1) != 0 {
                let bits = e.mem.u8(CP_TYPE_FLAGS + list);
                let mut byte = u32::from(e.mem.u8(pair));
                while byte <= u32::from(e.mem.u8(pair + 1)) {
                    mark(e, info, byte, bits);
                    byte += 1;
                }
                pair += 2;
            }
        }
        e.mem.set_u32(info.wrapping_add(4), code_page);
        e.mem.set_u32(info.wrapping_add(8), 1);
        let lcid: u32 = typed_call!(FAMILY, 0x00ed_3ab9, cp_to_lcid(e, code_page));
        e.mem.set_u32(info.wrapping_add(0xc), lcid);
        for i in 0..6u32 {
            let word = e.mem.u16(CP_TABLE + 4 + entry + i * 2);
            e.mem.set_u16(info.wrapping_add(0x10 + i * 2), word);
        }
        typed_call!(FAMILY, 0x00ed_3b4c, set_sb_up_low(e, info));
        return 0;
    }
    if code_page == 65000 || code_page == 65001 {
        return -1;
    }
    if e.call(IS_VALID_CODE_PAGE, &args![code_page & 0xffff]).u32() == 0 {
        return -1;
    }
    set_from_cpinfo(e, code_page, info)
}

/// `__setmbcp_nolock` for a code page outside the table (`00ed3ec3`..`00ed3fd9`): its `CPINFO`
/// (`GetCPInfo`; failing, a system code page falls back to the single-byte table, others answer
/// -1). The type table is cleared and the code page set; a multibyte one (a `MaxCharSize` above 1)
/// gives its lead byte ranges bit 4 and bytes 1 to 254 bit 8, its locale (`CPtoLCID`) and the
/// multibyte flag. The `mbulinfo` words are cleared and the case tables made (`setSBUpLow`).
fn set_from_cpinfo(e: &mut Engine, code_page: u32, info: u32) -> i32 {
    e.with_stack(0x14, |e, cpinfo| {
        let cpinfo = cpinfo.addr();
        if e.call(GET_CP_INFO, &args![code_page, cpinfo]).u32() == 0 {
            if e.mem.u32(SYSTEM_SET) != 0 {
                typed_call!(FAMILY, 0x00ed_3ae8, set_sbcs(e, info));
                return 0;
            }
            return -1;
        }
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_61c0,
            mem::memset(e, info.wrapping_add(0x1c), 0, 0x101u32)
        );
        e.mem.set_u32(info.wrapping_add(4), code_page);
        e.mem.set_u32(info.wrapping_add(0xc), 0);
        if e.mem.u32(cpinfo) > 1 {
            if e.mem.u8(cpinfo + 6) != 0 {
                let mut pair = cpinfo + 6;
                loop {
                    let high = e.mem.u8(pair + 1);
                    if high == 0 {
                        break;
                    }
                    let low = u32::from(e.mem.u8(pair));
                    for byte in low..=u32::from(high) {
                        mark(e, info, byte, 4);
                    }
                    pair += 2;
                    if e.mem.u8(pair) == 0 {
                        break;
                    }
                }
            }
            for byte in 1..0xffu32 {
                mark(e, info, byte, 8);
            }
            let page = e.mem.u32(info.wrapping_add(4));
            let lcid: u32 = typed_call!(FAMILY, 0x00ed_3ab9, cp_to_lcid(e, page));
            e.mem.set_u32(info.wrapping_add(0xc), lcid);
            e.mem.set_u32(info.wrapping_add(8), 1);
        } else {
            e.mem.set_u32(info.wrapping_add(8), 0);
        }
        for offset in [0x10u32, 0x14, 0x18] {
            e.mem.set_u32(info.wrapping_add(offset), 0);
        }
        typed_call!(FAMILY, 0x00ed_3b4c, set_sb_up_low(e, info));
        0
    })
}

/// `errno` set to `code`.
fn set_errno(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), code);
}

// Typed from 00ed3fe4
/// `__setmbcp` (cdecl: the code page): when `getSystemCP` gives a code page other than the
/// thread's (`_getptd()` +0x68 after `__updatetmbcinfo`), a 0x220-byte copy of the thread's
/// information (reference count 0) is filled by `__setmbcp_nolock`. On success it replaces the
/// thread's (the old one freed when its count drops to 0, unless it is the initial one) and, unless
/// the thread has its own locale (+0x70 bit 1) or the global locale is per-thread
/// (`__globallocalestatus` bit 0), the global copies and `__ptmbcinfo` under lock 0xD, whose
/// `__finally` block gives it back. A failure with -1 frees the copy and sets `errno` to `EINVAL`.
/// Answers 0, -1 or the failure; 0 when the code page is the current one, -1 when the copy cannot
/// be allocated.
pub fn setmbcp(e: &mut Engine, code_page: u32) -> i32 {
    let ptd: u32 = typed_call!(FAMILY, 0x00ed_11de, threads::getptd(e));
    let _: u32 = typed_call!(FAMILY, 0x00ed_3cdf, locale::update_tmbcinfo(e));
    let current = e.mem.u32(ptd.wrapping_add(0x68));
    let code_page: u32 = typed_call!(FAMILY, 0x00ed_3d83, get_system_cp(e, code_page));
    if code_page == e.mem.u32(current.wrapping_add(4)) {
        return 0;
    }
    let info = e.call(MALLOC_CRT, &args![0x220u32]).u32();
    if info == 0 {
        return -1;
    }
    let source = e.mem.u32(ptd.wrapping_add(0x68));
    move_up(e, info, source, 0x220);
    e.mem.set_u32(info, 0);
    let result: i32 = typed_call!(FAMILY, 0x00ed_3dff, setmbcp_nolock(e, code_page, info));
    if result != 0 {
        if result == -1 {
            if info != INITIAL_MBCINFO {
                e.call(FREE, &args![info]);
            }
            set_errno(e, 0x16);
        }
        return result;
    }
    let old = e.mem.u32(ptd.wrapping_add(0x68));
    if e.call(INTERLOCKED_DECREMENT, &args![old]).u32() == 0 && old != INITIAL_MBCINFO {
        e.call(FREE, &args![old]);
    }
    e.mem.set_u32(ptd.wrapping_add(0x68), info);
    e.call(INTERLOCKED_INCREMENT, &args![info]);
    if e.mem.u32(ptd.wrapping_add(0x70)) & 2 != 0 || e.mem.u8(GLOBAL_LOCALE_STATUS) & 1 != 0 {
        return result;
    }
    typed_call!(FAMILY, 0x00ed_df39, threads::lock(e, 0xdu32));
    for (target, offset) in [(MB_CODEPAGE, 4u32), (IS_MB_CODEPAGE, 8), (MB_LCID, 0xc)] {
        let word = e.mem.u32(info + offset);
        e.mem.set_u32(target, word);
    }
    move_up(e, MB_ULINFO, info + 0x10, 10);
    move_up(e, MB_CTYPE, info + 0x1c, 0x101);
    move_up(e, MB_CASEMAP, info + 0x11d, 0x100);
    let global = e.mem.u32(GLOBAL_MBCINFO);
    if e.call(INTERLOCKED_DECREMENT, &args![global]).u32() == 0 {
        let global = e.mem.u32(GLOBAL_MBCINFO);
        if global != INITIAL_MBCINFO {
            e.call(FREE, &args![global]);
        }
    }
    e.mem.set_u32(GLOBAL_MBCINFO, info);
    e.call(INTERLOCKED_INCREMENT, &args![info]);
    e.call(SETMBCP_FINALLY, &args![]);
    result
}

// Typed from 00ed2af0
/// `__getlocaleinfo` (cdecl: locale object, type, locale id, field, out). Type 1 (a string): the
/// field through `__crtGetLocaleInfoA` ([`string_field`]). Type 0 (an integer): the field's four
/// wide characters (`__crtGetLocaleInfoW` into `0127045c`) read as decimal digits (`isdigit` of
/// each low byte) into the byte at `out`, stopping at the first non-digit. Answers 0, or -1 when a
/// step fails or for any other type.
pub fn getlocaleinfo(
    e: &mut Engine,
    locale: u32,
    kind: u32,
    lcid: u32,
    field: u32,
    out: u32,
) -> i32 {
    if kind == 1 {
        return string_field(e, locale, lcid, field, out);
    }
    if kind != 0 {
        return -1;
    }
    let read: u32 = typed_call!(
        FAMILY,
        0x00ee_1df7,
        crt_get_locale_info_w(e, locale, lcid, field, INT_FIELD_BUFFER, 4u32, 0u32)
    );
    if read == 0 {
        return -1;
    }
    e.mem.set_u8(out, 0);
    for i in 0..4u32 {
        let c = e.mem.u8(INT_FIELD_BUFFER + i * 2);
        if e.call(ISDIGIT, &args![u32::from(c)]).u32() == 0 {
            break;
        }
        let value = e
            .mem
            .u8(out)
            .wrapping_mul(10)
            .wrapping_add(c)
            .wrapping_sub(0x30);
        e.mem.set_u8(out, value);
    }
    0
}

/// `__getlocaleinfo`'s string field (`00ed2b0f`..`00ed2bc6`): read into a 0x80-byte local, or, when
/// that is too small (`GetLastError` 0x7A), into a `__calloc_crt` block of the size a second call
/// asks for; the text is copied to a new `__calloc_crt` block stored at `out` (`strncpy_s`,
/// `__invoke_watson` on failure) and the read block freed. -1 when a step fails, else 0.
fn string_field(e: &mut Engine, locale: u32, lcid: u32, field: u32, out: u32) -> i32 {
    e.with_stack(0x80, |e, local| {
        let local = local.addr();
        let mut buffer = local;
        let mut allocated = false;
        let mut size: u32 = typed_call!(
            FAMILY,
            0x00ee_1f6a,
            crt_get_locale_info_a(e, locale, lcid, field, local, 0x80u32, 0u32)
        );
        if size == 0 {
            if e.call(GET_LAST_ERROR, &args![]).u32() != 0x7a {
                return -1;
            }
            let needed: u32 = typed_call!(
                FAMILY,
                0x00ee_1f6a,
                crt_get_locale_info_a(e, locale, lcid, field, 0u32, 0u32, 0u32)
            );
            if needed == 0 {
                return -1;
            }
            buffer = e.call(CALLOC_CRT, &args![needed, 1u32]).u32();
            if buffer == 0 {
                return -1;
            }
            allocated = true;
            size = typed_call!(
                FAMILY,
                0x00ee_1f6a,
                crt_get_locale_info_a(e, locale, lcid, field, buffer, needed, 0u32)
            );
            if size == 0 {
                e.call(FREE, &args![buffer]);
                return -1;
            }
        }
        let copy = e.call(CALLOC_CRT, &args![size, 1u32]).u32();
        e.mem.set_u32(out, copy);
        if copy == 0 {
            if allocated {
                e.call(FREE, &args![buffer]);
            }
            return -1;
        }
        let failed: u32 = typed_call!(
            FAMILY,
            0x00ec_8d5f,
            string::strncpy_s(e, copy, size, buffer, size.wrapping_sub(1))
        );
        if failed != 0 {
            e.call(INVOKE_WATSON, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
        }
        if allocated {
            e.call(FREE, &args![buffer]);
        }
        0
    })
}

// Typed from 00ee1df7
/// `__crtGetLocaleInfoW` (cdecl: locale, locale id, field, buffer, size, and a sixth word its one
/// caller pushes that it does not read): `GetLocaleInfoW` with the four after the locale, inside a
/// `_LocaleUpdate` of the locale. Answers its result.
pub fn crt_get_locale_info_w(
    e: &mut Engine,
    locale: u32,
    lcid: u32,
    field: u32,
    buffer: u32,
    size: u32,
    _unread: u32,
) -> u32 {
    with_locale_update(e, locale, |e, _| {
        e.call(GET_LOCALE_INFO_W, &args![lcid, field, buffer, size])
            .u32()
    })
}

// Typed from 00ee1f6a
/// `__crtGetLocaleInfoA` (cdecl: locale, locale id, field, buffer, size, code page): the worker
/// `00ee1e2b` with the `_LocaleUpdate` object first. Answers its result.
pub fn crt_get_locale_info_a(
    e: &mut Engine,
    locale: u32,
    lcid: u32,
    field: u32,
    buffer: u32,
    size: u32,
    code_page: u32,
) -> u32 {
    with_locale_update(e, locale, |e, update| {
        e.call(
            GET_LOCALE_INFO_A_WORKER,
            &args![update, lcid, field, buffer, size, code_page],
        )
        .u32()
    })
}

/// The offsets of `__free_lc_time`'s 43 strings, in the order the exe frees them.
const LC_TIME_ORDER: [u32; 43] = [
    4, 8, 0xc, 0x10, 0x14, 0x18, 0, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x1c, 0x38, 0x3c, 0x40,
    0x44, 0x48, 0x4c, 0x50, 0x54, 0x58, 0x5c, 0x60, 0x64, 0x68, 0x6c, 0x70, 0x74, 0x78, 0x7c, 0x80,
    0x84, 0x88, 0x8c, 0x90, 0x94, 0x98, 0x9c, 0xa0, 0xa4, 0xa8,
];

// Typed from 00ee02c9
/// `__free_lc_time` (cdecl: an `__lc_time_data`, may be null): frees its 43 strings (+0 to +0xA8),
/// in the exe's order.
pub fn free_lc_time(e: &mut Engine, data: u32) {
    if data == 0 {
        return;
    }
    for offset in LC_TIME_ORDER {
        let text = e.mem.u32(data.wrapping_add(offset));
        e.call(FREE, &args![text]);
    }
}

/// Each of `count` words from `first` (+ 4 per word) of `lconv` that differs from the default at the
/// same position from `defaults` freed.
fn free_lconv_fields(e: &mut Engine, lconv: u32, first: u32, defaults: u32, count: u32) {
    if lconv == 0 {
        return;
    }
    for i in 0..count {
        let text = e.mem.u32(lconv.wrapping_add(first + i * 4));
        if text != e.mem.u32(defaults + i * 4) {
            e.call(FREE, &args![text]);
        }
    }
}

// Typed from 00ee04d7
/// `__free_lconv_num` (cdecl: an `lconv`, may be null): frees `decimal_point`, `thousands_sep` and
/// `grouping` (+0 to +8) where they are not the C locale's.
pub fn free_lconv_num(e: &mut Engine, lconv: u32) {
    free_lconv_fields(e, lconv, 0, LCONV_NUM_DEFAULTS, 3);
}

// Typed from 00ee06e6
/// `__free_lconv_mon` (cdecl: an `lconv`, may be null): frees the seven monetary strings (+0xC to
/// +0x24) where they are not the C locale's.
pub fn free_lconv_mon(e: &mut Engine, lconv: u32) {
    free_lconv_fields(e, lconv, 0xc, LCONV_MON_DEFAULTS, 7);
}

// Typed from 00edd3f0
/// `__towlower_l` (cdecl: wide character, locale): `WEOF` (0xFFFF) as it is. In the "C" locale (no
/// `LC_CTYPE` handle, locale information +0x14) 'A' to 'Z' are lowered. Below 0x100 an upper
/// character (`_iswctype_l` with `_UPPER`) maps through the locale's lower map (+0xCC); above,
/// `__crtLCMapStringW` (`LCMAP_LOWERCASE`) maps it when it can. Answers the 16-bit result.
pub fn towlower_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    let wide = low_half(c);
    if wide == 0xffff {
        return 0xffff;
    }
    // The `_LocaleUpdate` object, then the argument's copy (+0x10) and the lowered character
    // (+0x14).
    e.with_stack(0x18, |e, frame| {
        let update = frame.addr();
        let slot = update + 0x10;
        let lowered = update + 0x14;
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_660e,
            thread_data::locale_update(e, update, locale)
        );
        let info = e.mem.u32(update);
        let handle = e.mem.u32(info.wrapping_add(0x14));
        let result = if handle == 0 {
            if wide.wrapping_sub(0x41) <= 0x19 {
                u32::from(wide.wrapping_add(0x20))
            } else {
                u32::from(wide)
            }
        } else if wide < 0x100 {
            if e.call(ISWCTYPE_L, &args![c, 1u32, update]).u32() != 0 {
                let map = e.mem.u32(info.wrapping_add(0xcc));
                u32::from(e.mem.u8(map.wrapping_add(u32::from(wide))))
            } else {
                u32::from(wide)
            }
        } else {
            e.mem.set_u32(slot, c);
            let code_page = e.mem.u32(info.wrapping_add(4));
            let mapped = e
                .call(
                    LC_MAP_STRING_W,
                    &args![update, handle, 0x100u32, slot, 1u32, lowered, 1u32, code_page],
                )
                .u32();
            if mapped != 0 {
                u32::from(e.mem.u16(lowered))
            } else {
                u32::from(wide)
            }
        };
        locale::release(e, update);
        result
    })
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_3ab9, cp_to_lcid(u32) -> u32),
        entry!(0x00ed_3ae8, set_sbcs(u32)),
        entry!(0x00ed_3b4c, set_sb_up_low(u32)),
        entry!(0x00ed_3d83, get_system_cp(u32) -> u32),
        entry!(0x00ed_3dff, setmbcp_nolock(u32, u32) -> i32),
        entry!(0x00ed_3fe4, setmbcp(u32) -> i32),
        entry!(0x00ed_2af0, getlocaleinfo(u32, u32, u32, u32, u32) -> i32),
        entry!(
            0x00ee_1df7,
            crt_get_locale_info_w(u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00ee_1f6a,
            crt_get_locale_info_a(u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ee_02c9, free_lc_time(u32)),
        entry!(0x00ee_04d7, free_lconv_num(u32)),
        entry!(0x00ee_06e6, free_lconv_mon(u32)),
        entry!(0x00ed_d3f0, towlower_l(u32, u32) -> u32),
    ]
}
