//! The runtime pieces of the translation's `units/crt/misc8.rs` (batch core-012): `__init_ctype`,
//! the process entry point `_WinMainCRTStartup`, the `__except` filters of `__tmainCRTStartup` and
//! `__BuildCatchObject`, the rethrow filter (`ExFilterRethrow`'s shape), the `__finally` block of
//! `__FrameUnwindToState`, `std::bad_exception`'s copy constructor and `__XcptFilter` (LIBCMT of
//! MSVC 2008).
//!
//! `__init_ctype`'s stack cookie check is left out, as in its translation. The heap's
//! `_malloc_crt`, `_calloc_crt` and `free` (overridable), `__crtLCMapStringA`, `__getlocaleinfo`,
//! `std::exception`'s copy constructor, `__tmainCRTStartup` (translated: its seam), the imports and
//! the signal handlers are called by address.
//!
//! No floats.

use super::{low_byte, signed, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `__getlocaleinfo` (`00ed2af0`, cdecl: locale object, kind, LCID, LCTYPE, destination),
/// `_malloc_crt` (`00ed0cdf`, one word), `_calloc_crt` (`00ed0d24`: count, size), `free`
/// (`00ecd291`) and `__crtLCMapStringA` (`00ed0883`, nine words), cdecl.
const GETLOCALEINFO: u32 = 0x00ed_2af0;
const MALLOC_CRT: u32 = 0x00ed_0cdf;
const CALLOC_CRT: u32 = 0x00ed_0d24;
const FREE: u32 = 0x00ec_d291;
const LC_MAP_STRING_A: u32 = 0x00ed_0883;
/// `__tmainCRTStartup` (`00ecc35d`, no arguments).
const TMAIN_CRT_STARTUP: u32 = 0x00ec_c35d;
/// The `GetCPInfo` (`00fdf1d8`, stdcall: code page, `CPINFO`) and `InterlockedDecrement`
/// (`00fdf1c4`) import slots.
const GET_CP_INFO: u32 = 0x00fd_f1d8;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The C locale's tables `__init_ctype` restores: `_pctype` (`010f22d0`, `__newctype + 0x100`),
/// `_pclmap` (`010f2758`) and `_pcumap` (`010f28d8`).
const C_PCTYPE: u32 = 0x010f_22d0;
const C_PCLMAP: u32 = 0x010f_2758;
const C_PCUMAP: u32 = 0x010f_28d8;
/// `std::exception`'s copy constructor (`00ec7944`, thiscall, `RET 4`), the vtable of
/// `std::bad_exception` (`010f20a8`) and the MSVC C++ exception code.
const EXCEPTION_COPY: u32 = 0x00ec_7944;
const BAD_EXCEPTION_VTABLE: u32 = 0x010f_20a8;
const CXX_EXCEPTION: u32 = 0xe06d_7363;
/// `_XcptActTabCount` (`011c289c`), `_First_FPE_Indx` (`011c2890`) and `_Num_FPE` (`011c2894`).
const XCPT_ACT_TAB_COUNT: u32 = 0x011c_289c;
const FIRST_FPE_INDEX: u32 = 0x011c_2890;
const FPE_COUNT: u32 = 0x011c_2894;

/// The walk over a `CPINFO`'s lead-byte ranges (pairs from `LeadByte`, `cpinfo + 6`, ended by a
/// zero end byte): `each(low, end byte's address)` for every pair, as `__init_ctype`'s two loops
/// read them (the end byte read again after each step).
fn lead_ranges(e: &mut Engine, cpinfo: u32, mut each: impl FnMut(&mut Engine, u32, u32)) {
    let mut at = cpinfo.wrapping_add(7);
    while e.mem.u8(at) != 0 {
        let low = u32::from(e.mem.u8(at.wrapping_sub(1)));
        each(e, low, at);
        at = at.wrapping_add(2);
        if e.mem.u8(at.wrapping_sub(1)) == 0 {
            break;
        }
    }
}

/// The C locale's tables back: the old tables' count (+0xc0) released and the C tables stored.
fn c_ctype(e: &mut Engine, info: u32) {
    let count_at = info.wrapping_add(0xc0);
    let count = e.mem.u32(count_at);
    if count != 0 {
        e.call(INTERLOCKED_DECREMENT, &args![count]);
    }
    e.mem.set_u32(count_at, 0);
    e.mem.set_u32(info.wrapping_add(0xc4), 0);
    e.mem.set_u32(info.wrapping_add(0xc8), C_PCTYPE);
    e.mem.set_u32(info.wrapping_add(0xcc), C_PCLMAP);
    e.mem.set_u32(info.wrapping_add(0xd0), C_PCUMAP);
    e.mem.set_u32(info.wrapping_add(0xac), 1);
}

/// The blocks `__init_ctype` makes: the count word, the class table, the two case maps and the
/// byte buffer.
struct Tables {
    count: u32,
    ctype: u32,
    lower: u32,
    upper: u32,
    buffer: u32,
}

/// `__init_ctype`'s building of new tables into `tables`, on its frame (`local`: the locale object,
/// then the `CPINFO`); `false` at the first failure.
fn build_ctype(e: &mut Engine, info: u32, local: u32, tables: &mut Tables) -> bool {
    let cpinfo = local.wrapping_add(8);
    let codepage_at = info.wrapping_add(4);
    if e.mem.u32(codepage_at) == 0 {
        let lcid = u32::from(e.mem.u16(info.wrapping_add(0x30)));
        if e.call(
            GETLOCALEINFO,
            &args![local, 0u32, lcid, 0x1004u32, codepage_at],
        )
        .u32()
            != 0
        {
            return false;
        }
    }
    tables.count = e.call(MALLOC_CRT, &args![4u32]).u32();
    tables.ctype = e.call(CALLOC_CRT, &args![0x180u32, 2u32]).u32();
    tables.lower = e.call(CALLOC_CRT, &args![0x180u32, 1u32]).u32();
    tables.upper = e.call(CALLOC_CRT, &args![0x180u32, 1u32]).u32();
    tables.buffer = e.call(CALLOC_CRT, &args![0x101u32, 1u32]).u32();
    let Tables {
        count,
        ctype,
        lower,
        upper,
        buffer,
    } = *tables;
    if count == 0 || ctype == 0 || buffer == 0 || lower == 0 || upper == 0 {
        return false;
    }
    e.mem.set_u32(count, 0);
    for i in 0..0x100u32 {
        e.mem.set_u8(buffer.wrapping_add(i), low_byte(i));
    }
    let codepage = e.mem.u32(codepage_at);
    if e.call(GET_CP_INFO, &args![codepage, cpinfo]).u32() == 0 {
        return false;
    }
    if e.mem.u32(cpinfo) > 5 {
        return false;
    }
    let max = u32::from(e.mem.u16(cpinfo));
    let lead_bytes = signed(max) > 1 && e.mem.u8(cpinfo.wrapping_add(6)) != 0;
    if lead_bytes {
        lead_ranges(e, cpinfo, |e, low, end_at| {
            let mut j = low;
            while signed(j) <= i32::from(e.mem.u8(end_at)) {
                e.mem.set_u8(buffer.wrapping_add(j), 0x20);
                j = j.wrapping_add(1);
            }
        });
    }
    let classes = ctype.wrapping_add(0x100);
    let codepage = e.mem.u32(codepage_at);
    let typed: u32 = typed_call!(
        FAMILY,
        0x00ee_13a3,
        super::locale::crt_get_string_type_a(
            e, 0u32, 1u32, buffer, 0x100u32, classes, codepage, 0u32, 0u32
        )
    );
    if typed == 0 {
        return false;
    }
    for (map, kind) in [(lower, 0x100u32), (upper, 0x200)] {
        let handle = e.mem.u32(info.wrapping_add(0x14));
        let codepage = e.mem.u32(codepage_at);
        if e.call(
            LC_MAP_STRING_A,
            &args![
                0u32,
                handle,
                kind,
                buffer.wrapping_add(1),
                0xffu32,
                map.wrapping_add(0x81),
                0xffu32,
                codepage,
                0u32
            ],
        )
        .u32()
            == 0
        {
            return false;
        }
    }
    let ctype_base = ctype.wrapping_add(0xfe);
    e.mem.set_u16(ctype_base, 0);
    e.mem.set_u8(lower.wrapping_add(0x7f), 0);
    e.mem.set_u8(upper.wrapping_add(0x7f), 0);
    e.mem.set_u8(lower.wrapping_add(0x80), 0);
    e.mem.set_u8(upper.wrapping_add(0x80), 0);
    if lead_bytes {
        lead_ranges(e, cpinfo, |e, low, end_at| {
            if signed(low) > i32::from(e.mem.u8(end_at)) {
                return;
            }
            let mut j = low;
            let mut slot = ctype.wrapping_add(low.wrapping_mul(2)).wrapping_add(0x100);
            loop {
                j = j.wrapping_add(1);
                e.mem.set_u16(slot, 0x8000);
                slot = slot.wrapping_add(2);
                if signed(j) > i32::from(e.mem.u8(end_at)) {
                    break;
                }
            }
        });
    }
    copy(e, ctype, ctype.wrapping_add(0x200), 0xfe);
    copy(e, lower, lower.wrapping_add(0x100), 0x7f);
    copy(e, upper, upper.wrapping_add(0x100), 0x7f);
    let old = e.mem.u32(info.wrapping_add(0xc0));
    if old != 0 && e.call(INTERLOCKED_DECREMENT, &args![old]).u32() == 0 {
        let block = e.mem.u32(info.wrapping_add(0xc4)).wrapping_sub(0xfe);
        e.call(FREE, &args![block]);
        let block = e.mem.u32(info.wrapping_add(0xcc)).wrapping_sub(0x80);
        e.call(FREE, &args![block]);
        let block = e.mem.u32(info.wrapping_add(0xd0)).wrapping_sub(0x80);
        e.call(FREE, &args![block]);
        let block = e.mem.u32(info.wrapping_add(0xc0));
        e.call(FREE, &args![block]);
    }
    e.mem.set_u32(count, 1);
    e.mem.set_u32(info.wrapping_add(0xc0), count);
    e.mem.set_u32(info.wrapping_add(0xc8), classes);
    e.mem.set_u32(info.wrapping_add(0xc4), ctype_base);
    e.mem
        .set_u32(info.wrapping_add(0xcc), lower.wrapping_add(0x80));
    e.mem
        .set_u32(info.wrapping_add(0xd0), upper.wrapping_add(0x80));
    e.mem.set_u32(info.wrapping_add(0xac), max);
    true
}

/// `memcpy` of `count` bytes from `source` to `destination`.
fn copy(e: &mut Engine, destination: u32, source: u32, count: u32) {
    let _: u32 = typed_call!(
        FAMILY,
        0x00ec_44d0,
        super::mem::memcpy(e, destination, source, count)
    );
}

// Typed from 00ed08f1
/// `__init_ctype`, cdecl: the locale information. For the C locale (no `LC_CTYPE` handle, +0x14)
/// the old tables' count (+0xc0) is released and the C tables restored (`mb_cur_max` 1).
/// Otherwise the code page (+4) is read when unknown (`LOCALE_IDEFAULTANSICODEPAGE` as a number,
/// `LCID` at +0x30), a count word, a 0x180-entry class table and the two 0x180-byte case maps are
/// made with a 0x101-byte buffer of the bytes 0..=0xff; `GetCPInfo` must succeed with
/// `MaxCharSize` at most 5. Lead-byte ranges become spaces in the buffer; the classes come from
/// `__crtGetStringTypeA` and the maps from `__crtLCMapStringA` (lower, upper); the slots below the
/// tables are cleared, the lead bytes get `_LEADBYTE` (0x8000) and the negative halves are copied
/// from the top. The old tables are released (`InterlockedDecrement`; at 0 they and their count are
/// freed) and the new ones stored (+0xc0 count, +0xc4/+0xc8 classes, +0xcc lower, +0xd0 upper,
/// +0xac `mb_cur_max`). Any failure frees what was made and answers 1; success answers 0; the
/// buffer is freed either way.
pub fn init_ctype(e: &mut Engine, info: u32) -> u32 {
    if e.mem.u32(info.wrapping_add(0x14)) == 0 {
        c_ctype(e, info);
        return 0;
    }
    e.with_stack(0x1c, |e, frame| {
        let local = frame.addr();
        e.mem.set_u32(local, info);
        e.mem.set_u32(local.wrapping_add(4), 0);
        let mut tables = Tables {
            count: 0,
            ctype: 0,
            lower: 0,
            upper: 0,
            buffer: 0,
        };
        let built = build_ctype(e, info, local, &mut tables);
        if !built {
            for block in [tables.count, tables.ctype, tables.lower, tables.upper] {
                e.call(FREE, &args![block]);
            }
        }
        e.call(FREE, &args![tables.buffer]);
        u32::from(!built)
    })
}

// Typed from 00ecc4c2
/// The `__except` filter of `__tmainCRTStartup`: `EXCEPTION_EXECUTE_HANDLER` (1).
pub fn tmain_crt_startup_filter(_e: &mut Engine) -> u32 {
    1
}

// Typed from 00ecc4db
/// `_WinMainCRTStartup`, the process entry point, no arguments: `__security_init_cookie`, then a
/// tail jump to `__tmainCRTStartup` (by address), whose answer is this one's.
pub fn win_main_crt_startup(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00ed_db9a, super::misc9::security_init_cookie(e));
    e.call(TMAIN_CRT_STARTUP, &args![]).u32()
}

/// The thread's data (`_getptd`).
fn getptd(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00ed_11de, super::threads::getptd(e))
}

// Typed from 00ece490
/// The `__finally` block of `__FrameUnwindToState`, no arguments: the thread's `_ProcessingThrow`
/// count (`_getptd() + 0x90`) is counted down when it is above 0 (signed).
pub fn frame_unwind_to_state_finally(e: &mut Engine) {
    let ptd = getptd(e);
    if signed(e.mem.u32(ptd.wrapping_add(0x90))) > 0 {
        let at = getptd(e).wrapping_add(0x90);
        let n = e.mem.u32(at).wrapping_sub(1);
        e.mem.set_u32(at, n);
    }
}

// Typed from 00ece4ab
/// The filter `CallCatchBlock`'s `__except` runs (`ExFilterRethrow`'s shape; the
/// `EXCEPTION_POINTERS` in `EAX`, the first word here): a C++ exception (0xe06d7363, three
/// parameters, magic 0x19930520, 0x19930521 or 0x19930522) with no throw information (+0x1c: a
/// rethrow) sets the thread's `_cxxReThrow` (`_getptd() + 0x20c`) and answers 1; anything else 0.
pub fn ex_filter_rethrow(e: &mut Engine, pointers: u32) -> u32 {
    let record = e.mem.u32(pointers);
    if e.mem.u32(record) != CXX_EXCEPTION || e.mem.u32(record.wrapping_add(0x10)) != 3 {
        return 0;
    }
    let magic = e.mem.u32(record.wrapping_add(0x14));
    if !(0x1993_0520..=0x1993_0522).contains(&magic) {
        return 0;
    }
    if e.mem.u32(record.wrapping_add(0x1c)) != 0 {
        return 0;
    }
    let ptd = getptd(e);
    e.mem.set_u32(ptd.wrapping_add(0x20c), 1);
    1
}

// Typed from 00ece9e5
/// The `__except` filter of `__BuildCatchObject`: `EXCEPTION_EXECUTE_HANDLER` (1).
pub fn build_catch_object_filter(_e: &mut Engine) -> u32 {
    1
}

// Typed from 00ecee9b
/// `std::bad_exception`'s copy constructor (thiscall, one word): `std::exception`'s copy
/// constructor, then the `bad_exception` vtable. Answers `this`.
pub fn bad_exception_copy(e: &mut Engine, this: u32, other: u32) -> u32 {
    e.call(EXCEPTION_COPY, &args![this, other]);
    e.mem.set_u32(this, BAD_EXCEPTION_VTABLE);
    this
}

/// The floating-point exception codes `__XcptFilter` turns into `_FPE_*` codes for `SIGFPE`.
const FPE_CODES: [(u32, u32); 7] = [
    (0xc000_008e, 0x83),
    (0xc000_0090, 0x81),
    (0xc000_0091, 0x84),
    (0xc000_0093, 0x85),
    (0xc000_008d, 0x82),
    (0xc000_008f, 0x86),
    (0xc000_0092, 0x8a),
];

/// The entry of the thread's action table for `code`: the first entry whose code matches, the
/// first entry's code read before the bound is tested; `None` without one.
fn action_entry(e: &Engine, table: u32, code: u32) -> Option<u32> {
    let end = e
        .mem
        .u32(XCPT_ACT_TAB_COUNT)
        .wrapping_mul(0xc)
        .wrapping_add(table);
    let mut entry = table;
    while e.mem.u32(entry) != code {
        entry = entry.wrapping_add(0xc);
        if entry >= end {
            break;
        }
    }
    (entry < end && e.mem.u32(entry) == code).then_some(entry)
}

// Typed from 00edd4f5
/// `__XcptFilter`, cdecl: exception code, exception pointers. 0 without thread data
/// (`_getptd_noexit`). The thread's action table (+0x5c, 12-byte entries: code, signal, action;
/// `_XcptActTabCount` of them) is searched for the code; no entry or a default action (0) answers 0
/// (`EXCEPTION_CONTINUE_SEARCH`), `SIG_DIE` (5) is reset and answers 1, `SIG_IGN` (1) answers -1.
/// Otherwise, with the pointers in the thread's `_tpxcptinfoptrs` (+0x60) for the handler's time:
/// for `SIGFPE` (8) every floating-point entry's action is reset, the thread's `_tfpecode` (+0x64)
/// set from the code (kept for others) and the handler called with (8, that code), the old code
/// then put back; for any other signal the entry's action is reset and the handler called with the
/// signal. Answers -1 (`EXCEPTION_CONTINUE_EXECUTION`).
pub fn xcpt_filter(e: &mut Engine, code: u32, pointers: u32) -> i32 {
    let ptd: u32 = typed_call!(FAMILY, 0x00ed_1165, super::threads::getptd_noexit(e));
    if ptd == 0 {
        return 0;
    }
    let Some(entry) = action_entry(e, e.mem.u32(ptd.wrapping_add(0x5c)), code) else {
        return 0;
    };
    let handler = e.mem.u32(entry.wrapping_add(8));
    match handler {
        0 => return 0,
        5 => {
            e.mem.set_u32(entry.wrapping_add(8), 0);
            return 1;
        }
        1 => return -1,
        _ => {}
    }
    let old_pointers = e.mem.u32(ptd.wrapping_add(0x60));
    e.mem.set_u32(ptd.wrapping_add(0x60), pointers);
    let signal = e.mem.u32(entry.wrapping_add(4));
    if signal == 8 {
        let mut index = e.mem.u32(FIRST_FPE_INDEX);
        let mut slot = index.wrapping_mul(0xc);
        while signed(index)
            < signed(
                e.mem
                    .u32(FPE_COUNT)
                    .wrapping_add(e.mem.u32(FIRST_FPE_INDEX)),
            )
        {
            let table = e.mem.u32(ptd.wrapping_add(0x5c));
            e.mem.set_u32(slot.wrapping_add(table).wrapping_add(8), 0);
            index = index.wrapping_add(1);
            slot = slot.wrapping_add(0xc);
        }
        let exception = e.mem.u32(entry);
        let old_code = e.mem.u32(ptd.wrapping_add(0x64));
        if let Some((_, fpe)) = FPE_CODES.iter().find(|(c, _)| *c == exception) {
            e.mem.set_u32(ptd.wrapping_add(0x64), *fpe);
        }
        let fpe = e.mem.u32(ptd.wrapping_add(0x64));
        e.call(handler, &args![8u32, fpe]);
        e.mem.set_u32(ptd.wrapping_add(0x64), old_code);
    } else {
        e.mem.set_u32(entry.wrapping_add(8), 0);
        e.call(handler, &args![signal]);
    }
    e.mem.set_u32(ptd.wrapping_add(0x60), old_pointers);
    -1
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_08f1, init_ctype(u32) -> u32),
        entry!(0x00ec_c4c2, tmain_crt_startup_filter() -> u32),
        entry!(0x00ec_c4db, win_main_crt_startup() -> u32),
        entry!(0x00ec_e490, frame_unwind_to_state_finally()),
        entry!(0x00ec_e4ab, ex_filter_rethrow(u32) -> u32),
        entry!(0x00ec_e9e5, build_catch_object_filter() -> u32),
        entry!(0x00ec_ee9b, bad_exception_copy(u32, u32) -> u32),
        entry!(0x00ed_d4f5, xcpt_filter(u32, u32) -> i32),
    ]
}
