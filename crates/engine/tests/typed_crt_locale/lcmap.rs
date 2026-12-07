//! `__crtLCMapStringA_stat` (`engine_typed::crt::lcmap`) against its translation: the wide path
//! (`LCMapStringW`, a sort key or a case map) and the ANSI path (`LCMapStringA`, directly or
//! through the locale's ANSI code page).
//!
//! On the parent's world, with `LCMapStringW` and `LCMapStringA` standing in ([`lc_map_stand_ins`]):
//! a case map toggles letters' case, a sort key is each unit's two bytes and a zero; a call fails
//! when its bit in [`LCW_FAILS`] or [`LCA_FAILS`] says so.

use super::*;
use engine_typed::crt::lcmap;

/// Which `LCMapString` works (0 not known, 1 the wide one, 2 the ANSI one).
pub(super) const LC_MAP_MODE: u32 = 0x0126_fdf8;
/// The calls of `LCMapStringW` (the probe not counted) and of `LCMapStringA` that fail (bit n: call
/// n), and their counters.
pub(super) const LCW_FAILS: u32 = CFG + 0x200;
pub(super) const LCA_FAILS: u32 = CFG + 0x204;
const LCW_CALLS: u32 = CFG + 0x208;
const LCA_CALLS: u32 = CFG + 0x20c;

/// The counter at `at`, then counted.
pub(super) fn count(e: &Engine, at: u32) -> u32 {
    let n = e.mem.u32(at);
    e.mem.set_u32(at, n + 1);
    n
}

fn wcslen(e: &Engine, at: u32) -> u32 {
    let mut n = 0;
    while e.mem.u16(at + 2 * n) != 0 {
        n += 1;
    }
    n
}

/// A letter's case toggled by `flags` (`LCMAP_UPPERCASE` 0x200, `LCMAP_LOWERCASE` 0x100).
fn map_case(c: u16, flags: u32) -> u16 {
    let b = c as u8;
    if c < 0x80 && flags & 0x200 != 0 && b.is_ascii_lowercase() {
        c - 0x20
    } else if c < 0x80 && flags & 0x100 != 0 && b.is_ascii_uppercase() {
        c + 0x20
    } else {
        c
    }
}

/// `LCMapStringW(lcid, flags, text, count, out, size)`.
fn lc_map_string_w(e: &mut Engine, a: &[u32]) -> Ret {
    let (lcid, flags, text, n, out, size) = (a[0], a[1], a[2], a[3], a[4], a[5]);
    if text == EMPTY_WIDE_STRING {
        return ret(u32::from(config(e) & PROBE_OK != 0));
    }
    let call = count(e, LCW_CALLS);
    if e.mem.u32(LCW_FAILS) >> call.min(31) & 1 != 0 {
        return ret(0);
    }
    let n = if n == u32::MAX {
        wcslen(e, text) + 1
    } else {
        n
    };
    if flags & 0x400 != 0 {
        let need = 2 * n + 1;
        if out == 0 {
            return ret(need);
        }
        if size < need {
            return ret(0);
        }
        for i in 0..n {
            let c = e.mem.u16(text + 2 * i);
            e.mem.set_u8(out + 2 * i, (c >> 8) as u8 ^ lcid as u8);
            e.mem.set_u8(out + 2 * i + 1, c as u8);
        }
        e.mem.set_u8(out + 2 * n, 0);
        return ret(need);
    }
    if out == 0 {
        return ret(n);
    }
    if size < n {
        return ret(0);
    }
    for i in 0..n {
        let c = e.mem.u16(text + 2 * i);
        e.mem.set_u16(out + 2 * i, map_case(c, flags));
    }
    ret(n)
}

/// `LCMapStringA(lcid, flags, text, count, out, size)`.
fn lc_map_string_a(e: &mut Engine, a: &[u32]) -> Ret {
    let (lcid, flags, text, n, out, size) = (a[0], a[1], a[2], a[3], a[4], a[5]);
    let call = count(e, LCA_CALLS);
    if e.mem.u32(LCA_FAILS) >> call.min(31) & 1 != 0 {
        return ret(0);
    }
    let n = if n == u32::MAX {
        strlen(e, text) + 1
    } else {
        n
    };
    if out == 0 {
        return ret(n + (lcid & 1));
    }
    if size < n {
        return ret(0);
    }
    for i in 0..n {
        let c = u16::from(e.mem.u8(text + i));
        e.mem.set_u8(out + i, map_case(c, flags) as u8);
    }
    ret(n)
}

/// `LCMapStringW` and `LCMapStringA` at their slots.
pub(super) fn lc_map_stand_ins(e: &mut Engine) {
    e.register(0x00fd_f1d4, lc_map_string_w);
    e.register(0x00fd_f1ac, lc_map_string_a);
}

/// The targets: room for all, too little, none.
const TARGETS: &[(u32, u32)] = &[(OUT + 0x400, 0x40), (OUT + 0x400, 4), (0, 0)];

/// The text a length reads: the long one for the lengths past a stack block.
fn text_for(length: u32) -> u32 {
    if LONG_LENGTHS.contains(&length) || length == 0x1fc {
        PAGE + 0x100
    } else {
        PAGE + 0x20
    }
}

/// The wide path: lengths short, to the terminator, none, at and past the stack block's end and
/// negative; a sort key and a case map into room, too little or none; each call failing.
#[test]
fn lcmap_wide() {
    Diff::new(entry!(
        0x00ed_04de,
        lcmap::crt_lc_map_string_a_stat(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .max_cases(700)
    .inputs(&[
        Input::Of(&[3, u32::MAX, 0, 0x1fc, 0x1fd, 0x8000_0001]),
        Input::Of(&[0x200, 0x400, 0x100]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 932]),
        Input::Of(&[
            1,
            PROBE_OK,
            1 | MB_FAIL0,
            1 | MB_FAIL1,
            1 | MALLOC_FAIL,
            1 | WC_FAIL0,
        ]),
        Input::Of(&[0, 1, 2, 4]),
        Input::Of(&[1, 0]),
    ])
    .setup(|e, case| {
        world(e, case.word(4), 0);
        lc_map_stand_ins(e);
        e.mem.set_u32(LC_MAP_MODE, case.word(4) & 1);
        e.mem.set_u32(LCW_FAILS, case.word(5));
        let (target, size) = TARGETS[case.word(2) as usize];
        let length = case.word(0);
        vec![
            LOCALE2,
            0x411,
            case.word(1),
            text_for(length),
            length,
            target,
            size,
            case.word(3),
            case.word(6),
        ]
    })
    .run()
    .assert_same();
}

/// The ANSI path and the mode probe: known, found by the probe's error, left unknown, an unknown
/// mode; the locale's code page or another (converted there and back), each step failing.
#[test]
fn lcmap_ansi() {
    Diff::new(entry!(
        0x00ed_04de,
        lcmap::crt_lc_map_string_a_stat(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .by_address()
    .max_cases(700)
    .inputs(&[
        Input::Of(&[2, 0, 3]),
        Input::Of(&[0, NOT_IMPLEMENTED]),
        Input::Of(&[LOCALE, LOCALE2]),
        Input::Of(&[0, 0x409, 0x411, 0x405]),
        Input::Of(&[0, 1252, 932]),
        Input::Of(&[3, u32::MAX, 0x1fd]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[
            0,
            GLI_FAIL,
            MB_FAIL0,
            WC_FAIL1,
            MALLOC_FAIL,
            CALLOC_FAIL,
            CP_FAIL0,
        ]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e, case.word(1) | case.word(7), 0);
        lc_map_stand_ins(e);
        e.register(0x00ec_7b08, |_, _| ret(0));
        e.mem.set_u32(LC_MAP_MODE, case.word(0));
        e.mem.set_u32(LCA_FAILS, case.word(8));
        let (target, size) = TARGETS[case.word(6) as usize];
        let length = case.word(5);
        vec![
            case.word(2),
            case.word(3),
            0x200,
            text_for(length),
            length,
            target,
            size,
            case.word(4),
            0,
        ]
    })
    .run()
    .assert_same();
}
