//! The local time and the time zone (`engine_typed::crt::time`), each against its translation.
//!
//! Beyond the family's world: the day tables (from the month lengths), the `_tzname` buffers, the
//! thread's locale info (the global one, so `___lc_codepage_func` never brings it up to date) with
//! its ctype table for `atol` ([`super::text_arith::locales`]), the critical sections of locks 6 and
//! 7, an environment, and what stands in: `EnterCriticalSection` and `LeaveCriticalSection`,
//! `GetTimeZoneInformation` (five zones: none, the US rules as day-of-month dates, absolute dates
//! with names that need a default character, no dates but a standard bias, and a daylight date with
//! no daylight bias whose names fail to convert), `WideCharToMultiByte`,
//! `__malloc_crt`, `free`, `__mbtow_environ` and the environment's name compare, each logging its
//! words. `strcpy_s`, `atol` and `strtol` run as they are.

use super::text_arith::{locales, INFO};
use super::*;
use engine_typed::crt::time;

/// The time-zone words and `__tzset`'s state.
const TIMEZONE: u32 = 0x011c_2b80;
const DAYLIGHT: u32 = 0x011c_2b84;
const DSTBIAS: u32 = 0x011c_2b88;
const TZNAME: u32 = 0x011c_2c10;
const DST_START_YEAR: u32 = 0x011c_2b64;
const DST_START_DAY: u32 = 0x011c_2b68;
const DST_START_MS: u32 = 0x011c_2b6c;
const DST_END_YEAR: u32 = 0x011c_2b70;
const DST_END_DAY: u32 = 0x011c_2b74;
const DST_END_MS: u32 = 0x011c_2b78;
const DAYS: u32 = 0x011c_2c48;
const LEAP_DAYS: u32 = 0x011c_2c14;
const TZSET_DONE: u32 = 0x0127_08d4;
const TZ_FROM_WINDOWS: u32 = 0x0127_08cc;
const LAST_TZ: u32 = 0x0127_08d0;
const TZ_INFO: u32 = 0x0127_0820;
const TEXT_TZ: u32 = 0x0110_0850;
const ENVIRON: u32 = 0x0126_fdc8;
const WENVIRON: u32 = 0x0126_fdd0;
const ENV_INITIALIZED: u32 = 0x0127_1a84;
/// `__globallocalestatus`.
const GLOBAL_LOCALE_STATUS: u32 = 0x011c_2310;
/// The lock table's entries of locks 6, 7 and 0xC, and their sections.
const LOCK_6: u32 = 0x011c_28a8 + 6 * 8;
const LOCK_7: u32 = 0x011c_28a8 + 7 * 8;
const LOCK_C: u32 = 0x011c_28a8 + 0xc * 8;
const SECTIONS: u32 = OUT + 0x300;
/// The `_tzname` buffers.
const STANDARD_NAME: u32 = OUT + 0x100;
const DAYLIGHT_NAME: u32 = OUT + 0x180;
/// The environment's table and its strings.
const TABLE_AT: u32 = PAGE + 0x800;
const ENTRIES_AT: u32 = PAGE + 0x900;
/// What the stand-ins read: the scenario word.
const SCENARIO: u32 = OUT + 0x3f0;

/// A scenario: the environment (`% ENV_KINDS`), the Windows zone (`/ ENV_KINDS % ZONE_KINDS`) and
/// whether `__malloc_crt` fails (`/ (ENV_KINDS * ZONE_KINDS)`).
const ENV_KINDS: u32 = 12;
const ZONE_KINDS: u32 = 5;
const SCENARIO_COUNT: usize = (ENV_KINDS * ZONE_KINDS * 2) as usize;
static SCENARIOS: [u32; SCENARIO_COUNT] = indexes();

/// The environments: their entries (none for `_environ` null), and how the scenario reaches them.
fn environment(kind: u32) -> &'static [&'static [u8]] {
    match kind {
        0 => &[b"PATH=C:\\", b"TZX=bad", b"T=1"],
        1 => &[b"PATH=C:\\", b"TZ="],
        2 => &[b"tz=EST5EDT"],
        3 | 7 | 9 => &[b"PATH=x", b"TZ=PST+8:30:15PDT"],
        4 => &[b"TZ=CET-1"],
        5 => &[b"TZ=EST5EDT"],
        6 => &[b"TZ=EST5EDT"],
        8 => &[],
        10 => &[b"TZ=JST-9:05"],
        _ => &[b"TZ=UTC"],
    }
}

/// The environment of `kind`: 6 not set up yet, 7 and 9 made from `_wenviron` (9 failing), 8
/// neither; the last copy of `TZ` the same as the value (5), an old one (0 to 4), or none.
fn set_environment(e: &mut Engine, kind: u32) {
    e.map(0x0127_1000, 0x1000);
    let entries = environment(kind);
    let mut at = ENTRIES_AT;
    for (i, entry) in entries.iter().enumerate() {
        e.mem.write(at, entry);
        e.mem.set_u8(at + entry.len() as u32, 0);
        e.mem.set_u32(TABLE_AT + 4 * i as u32, at);
        at += 0x20;
    }
    e.mem.set_u32(TABLE_AT + 4 * entries.len() as u32, 0);
    e.mem.set_u32(ENV_INITIALIZED, u32::from(kind != 6));
    let from_wide = matches!(kind, 7..=9);
    e.mem.set_u32(ENVIRON, if from_wide { 0 } else { TABLE_AT });
    e.mem
        .set_u32(WENVIRON, if kind == 8 { 0 } else { OUT + 0x3c0 });
    let last = match kind {
        0..=4 => Some(&b"OLD1"[..]),
        5 => Some(&b"EST5EDT"[..]),
        _ => None,
    };
    let copy = last.map_or(0, |text| {
        let copy = e.mem.alloc(0x10);
        e.mem.write(copy, text);
        e.mem.set_u8(copy + text.len() as u32, 0);
        copy
    });
    e.mem.set_u32(LAST_TZ, copy);
    e.register(0x00ee_63c3, |e, _| {
        log(e, 0x63c3, 0);
        if e.mem.u32(SCENARIO) % ENV_KINDS == 9 {
            return ret(u32::MAX);
        }
        e.mem.set_u32(ENVIRON, TABLE_AT);
        ret(0)
    });
    e.register(0x00ee_63a9, |e, a| {
        log(e, 0x63a9, a[2]);
        let differ =
            (0..a[2]).any(|i| !e.mem.u8(a[0] + i).eq_ignore_ascii_case(&e.mem.u8(a[1] + i)));
        ret(u32::from(differ))
    });
}

/// A UTF-16 name.
fn wide_name(e: &Engine, at: u32, name: &str) {
    for (i, c) in name.chars().enumerate() {
        e.mem.set_u16(at + 2 * i as u32, c as u16);
    }
    e.mem.set_u16(at + 2 * name.chars().count() as u32, 0);
}

/// A `SYSTEMTIME`: year, month, day of week, day, hour, minute, second, milliseconds.
fn system_time(e: &Engine, at: u32, words: [u16; 8]) {
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u16(at + 2 * i as u32, *w);
    }
}

/// The `TIME_ZONE_INFORMATION` of zone `kind` (1 to 4), and what `GetTimeZoneInformation` answers;
/// zone 0 fails.
fn zone_info(e: &Engine, kind: u32) -> u32 {
    let (bias, standard_bias, daylight_bias, names) = match kind {
        0 => return u32::MAX,
        1 => (
            300,
            0,
            -60,
            ("Eastern Standard Time", "Eastern Daylight Time"),
        ),
        2 => (-60, 15, -60, ("Heure normale d’Europe", "Heure d’été")),
        3 => (-540, 30, 0, ("Tokyo Standard Time", "Tokyo Daylight Time")),
        _ => (120, -30, 0, ("Zone Standard Time", "Zone Daylight Time")),
    };
    e.mem.set_u32(TZ_INFO, bias as u32);
    wide_name(e, TZ_INFO + 4, names.0);
    e.mem.set_u32(TZ_INFO + 0x54, standard_bias as u32);
    wide_name(e, TZ_INFO + 0x58, names.1);
    e.mem.set_u32(TZ_INFO + 0xa8, daylight_bias as u32);
    let (standard, daylight) = match kind {
        1 => ([0, 11, 0, 1, 2, 0, 0, 0], [0, 3, 0, 2, 2, 0, 0, 0]),
        2 => (
            [2020, 10, 0, 25, 3, 0, 0, 0],
            [2020, 3, 0, 29, 2, 30, 15, 500],
        ),
        4 => ([0, 10, 0, 5, 2, 0, 0, 0], [0, 4, 0, 1, 2, 0, 0, 0]),
        _ => ([0; 8], [0; 8]),
    };
    system_time(e, TZ_INFO + 0x44, standard);
    system_time(e, TZ_INFO + 0x98, daylight);
    kind.min(3) - 1
}

/// The world of a time test: the family's, the tables, the locks, the thread's locale, the zone
/// words and the stand-ins, under `scenario`.
fn time_world(e: &mut Engine, scenario: u32) {
    world(e);
    locales(e, 3);
    e.mem.set_u32(INFO + 4, 1252);
    e.map(0x0110_0000, 0x1000);
    e.mem.write(TEXT_TZ, b"TZ\0");
    let lengths = [31u32, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for (base, extra) in [(DAYS, 0u32), (LEAP_DAYS, 1)] {
        let mut before = u32::MAX;
        for month in 1..=13u32 {
            e.mem.set_u32(base + 4 * month, before);
            if month <= 12 {
                let add = lengths[month as usize - 1] + if month == 2 { extra } else { 0 };
                before = before.wrapping_add(add);
            }
        }
    }
    e.mem.set_u32(TZNAME, STANDARD_NAME);
    e.mem.set_u32(TZNAME + 4, DAYLIGHT_NAME);
    e.mem.write(STANDARD_NAME, b"PST\0");
    e.mem.write(DAYLIGHT_NAME, b"PDT\0");
    e.mem.set_u32(TIMEZONE, 0x7080);
    e.mem.set_u32(DAYLIGHT, 1);
    e.mem.set_u32(DSTBIAS, (-3600i32) as u32);
    e.mem.set_u32(LOCK_6, SECTIONS);
    e.mem.set_u32(LOCK_7, SECTIONS + 0x18);
    e.register(0x00fd_f05c, |e, a| {
        log(e, 0xf05c, a[0]);
        ret(0)
    });
    e.register(0x00fd_f100, |e, a| {
        log(e, 0xf100, a[0]);
        ret(0)
    });
    e.mem.set_u32(SCENARIO, scenario);
    set_environment(e, scenario % ENV_KINDS);
    e.register(0x00fd_f228, |e, a| {
        log(e, 0xf228, a[0]);
        let kind = e.mem.u32(SCENARIO) / ENV_KINDS % ZONE_KINDS;
        ret(zone_info(e, kind))
    });
    e.register(0x00fd_f170, |e, a| {
        log(e, 0xf170, a[0]);
        let (wide, out, room, used) = (a[2], a[4], a[5], a[7]);
        e.mem.set_u32(used, 0);
        if e.mem.u32(SCENARIO) / ENV_KINDS % ZONE_KINDS == 4 {
            return ret(0);
        }
        let mut n = 0;
        loop {
            if n >= room {
                return ret(0);
            }
            let c = e.mem.u16(wide + 2 * n);
            if c > 0x7f {
                e.mem.set_u32(used, 1);
            }
            e.mem.set_u8(out + n, if c > 0x7f { b'?' } else { c as u8 });
            n += 1;
            if c == 0 {
                return ret(n);
            }
        }
    });
    e.register(0x00ed_0cdf, |e, a| {
        log(e, 0x0cdf, a[0]);
        if e.mem.u32(SCENARIO) / (ENV_KINDS * ZONE_KINDS) != 0 {
            return ret(0);
        }
        ret(e.mem.alloc(a[0]))
    });
    e.register(0x00ec_d291, |e, a| {
        log(e, 0xd291, a[0]);
        ret(0)
    });
}

// ---- __tzset, __tzset_nolock, __loctotime64_t ----

#[test]
fn time_tzset_nolock() {
    Diff::new(entry!(0x00ee_24d6, time::tzset_nolock()))
        .common()
        .inputs(&[Input::Of(&SCENARIOS)])
        .max_cases(SCENARIO_COUNT)
        .setup(|e, case| {
            time_world(e, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn time_tzset() {
    Diff::new(entry!(0x00ee_2beb, time::tzset()))
        .common()
        .inputs(&[Input::Of(&SCENARIOS), Input::Of(&[0, 1])])
        .max_cases(2 * SCENARIO_COUNT)
        .setup(|e, case| {
            time_world(e, case.word(0));
            e.mem.set_u32(TZSET_DONE, case.word(1));
            vec![]
        })
        .run()
        .assert_same();
}

/// Dates: (year, month, day, hour, minute, second), valid ones around the daylight changes and leap
/// days, and each kind of invalid one.
const DATES: &[[u32; 6]] = &[
    [2020, 7, 1, 12, 0, 0],
    [1970, 1, 1, 0, 0, 0],
    [2020, 3, 8, 1, 59, 59],
    [2020, 3, 8, 2, 0, 0],
    [2020, 11, 1, 0, 59, 59],
    [2020, 11, 1, 1, 0, 0],
    [2024, 2, 29, 23, 59, 59],
    [2000, 12, 31, 0, 0, 1],
    [2100, 3, 1, 0, 0, 0],
    [2006, 4, 2, 3, 0, 0],
    [3000, 12, 31, 23, 59, 59],
    [2023, 2, 29, 0, 0, 0],
    [1969, 12, 31, 0, 0, 0],
    [3001, 1, 1, 0, 0, 0],
    [2023, 0, 1, 0, 0, 0],
    [2023, 13, 1, 0, 0, 0],
    [2023, 4, 31, 0, 0, 0],
    [2023, 1, 0, 0, 0, 0],
    [2023, 1, 1, 24, 0, 0],
    [2023, 1, 1, 0, 60, 0],
    [2023, 1, 1, 0, 0, 60],
];
static DATE_INDEXES: [u32; 21] = indexes();

#[test]
fn time_loctotime64() {
    Diff::new(entry!(
        0x00ed_7242,
        time::loctotime64(i32, i32, i32, u32, u32, u32, i32) -> u64
    ))
    .common()
    .inputs(&[
        Input::Of(&DATE_INDEXES),
        Input::Of(&[u32::MAX, 0, 1, 2]),
        Input::Of(&[5, 2, 13, 25, 39, 51, 0, 4, 6, 63]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(400)
    .setup(|e, case| {
        time_world(e, case.word(2));
        e.mem.set_u32(TZSET_DONE, case.word(3));
        let date = DATES[case.word(0) as usize];
        let mut words = date.to_vec();
        words.push(case.word(1));
        words
    })
    .run()
    .assert_same();
}

// ---- _isindst, _isindst_nolock, cvtdate ----

/// `tm`s: (years since 1900, day of the year, hour, minute, second).
const TMS: &[[u32; 5]] = &[
    [120, 150, 12, 0, 0],
    [120, 66, 12, 0, 0],
    [120, 67, 1, 59, 59],
    [120, 67, 2, 0, 0],
    [120, 305, 0, 59, 59],
    [120, 305, 1, 0, 0],
    [120, 330, 0, 0, 0],
    [106, 100, 3, 0, 0],
    [106, 92, 1, 0, 0],
    [100, 59, 0, 0, 0],
    [0, 10, 0, 0, 0],
    [121, 72, 3, 0, 0],
    [120, 88, 2, 30, 15],
    [120, 298, 1, 59, 59],
];
static TM_INDEXES: [u32; 14] = indexes();

/// `_isindst`'s state: bit 0 `_daylight`; bits 1-2 where the dates come from (the US rules, the
/// Windows zone 1 or 2, or worked out already for the `tm`'s year with the start after the end);
/// bit 3 a `_dstbias` that carries the end across midnight; bits 4-5, with the US rules or zone 1,
/// only the start year (1) or only the end year (2) already the `tm`'s.
const INDST_STATES: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0x11, 0x13, 0x21, 0x23,
];

fn indst_world(e: &mut Engine, tm: [u32; 5], state: u32) -> u32 {
    time_world(e, 0);
    e.mem.set_u32(DAYLIGHT, state & 1);
    e.mem.set_u32(
        DSTBIAS,
        if state & 8 != 0 {
            7200
        } else {
            (-3600i32) as u32
        },
    );
    e.mem.set_u32(DST_START_YEAR, u32::MAX);
    e.mem.set_u32(DST_END_YEAR, u32::MAX);
    match state >> 1 & 3 {
        0 => {}
        1 | 2 => {
            e.mem.set_u32(TZ_FROM_WINDOWS, 1);
            zone_info(e, state >> 1 & 3);
        }
        _ => {
            e.mem.set_u32(DST_START_YEAR, tm[0]);
            e.mem.set_u32(DST_END_YEAR, tm[0]);
            e.mem.set_u32(DST_START_DAY, 298);
            e.mem.set_u32(DST_START_MS, 7_200_000);
            e.mem.set_u32(DST_END_DAY, 88);
            e.mem.set_u32(DST_END_MS, 9_015_000);
        }
    }
    match state >> 4 {
        1 => e.mem.set_u32(DST_START_YEAR, tm[0]),
        2 => e.mem.set_u32(DST_END_YEAR, tm[0]),
        _ => {}
    }
    let at = OUT + 0x200;
    for (offset, value) in [
        (0x14, tm[0]),
        (0x1c, tm[1]),
        (8, tm[2]),
        (4, tm[3]),
        (0, tm[4]),
    ] {
        e.mem.set_u32(at + offset, value);
    }
    at
}

#[test]
fn time_isindst_nolock() {
    Diff::new(entry!(0x00ee_2a13, time::isindst_nolock(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&TM_INDEXES), Input::Of(INDST_STATES)])
        .max_cases(TMS.len() * INDST_STATES.len())
        .setup(|e, case| {
            let tm = TMS[case.word(0) as usize];
            vec![indst_world(e, tm, case.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn time_isindst() {
    Diff::new(entry!(0x00ee_2c3a, time::isindst(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&TM_INDEXES), Input::Of(INDST_STATES)])
        .max_cases(TMS.len() * INDST_STATES.len())
        .setup(|e, case| {
            let tm = TMS[case.word(0) as usize];
            vec![indst_world(e, tm, case.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn time_cvtdate() {
    Diff::new(entry!(
        0x00ee_281c,
        time::cvtdate(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[3, 1, 2, 10, 11, 12]),
        Input::Of(&[0, 2, 23]),
        Input::Of(&[0, 1]),
        Input::Of(&[1, 0]),
        Input::Of(&[120, 100, 121, 0, 107, 106, 200, 1]),
        Input::Of(&[2, 1, 5, 3]),
        Input::Of(&[0, 6, 3]),
        Input::Of(&[1, 15, 31]),
        Input::Of(&[0, 59]),
        Input::Of(&[0, 59]),
        Input::Of(&[0, 999]),
        Input::Of(&[(-3600i32) as u32, 0, 7200, 3600]),
    ])
    .max_cases(500)
    .setup(|e, case| {
        time_world(e, 0);
        e.mem.set_u32(DSTBIAS, case.word(11));
        case.words()[..11].to_vec()
    })
    .run()
    .assert_same();
}

// ---- The accessors ----

#[test]
fn time_get_daylight() {
    Diff::new(entry!(0x00ee_2c7b, time::get_daylight(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&[OUT + 0x10, 0])])
        .setup(|e, case| {
            time_world(e, 0);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn time_get_dstbias() {
    Diff::new(entry!(0x00ee_2cb4, time::get_dstbias(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&[OUT + 0x10, 0])])
        .setup(|e, case| {
            time_world(e, 0);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn time_get_timezone() {
    Diff::new(entry!(0x00ee_2ced, time::get_timezone(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&[OUT + 0x10, 0])])
        .setup(|e, case| {
            time_world(e, 0);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn time_timezone_address() {
    Diff::new(entry!(0x00ee_2d32, time::timezone_address() -> u32))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            time_world(e, 0);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn time_daylight_address() {
    Diff::new(entry!(0x00ee_2d26, time::daylight_address() -> u32))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            time_world(e, 0);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn time_dstbias_address() {
    Diff::new(entry!(0x00ee_2d2c, time::dstbias_address() -> u32))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            time_world(e, 0);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn time_tzname_address() {
    Diff::new(entry!(0x00ee_2d38, time::tzname_address() -> u32))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            time_world(e, 0);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn time_set_timezone() {
    Diff::new(entry!(0x00ee_24c5, time::set_timezone(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            time_world(e, 0);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn time_set_daylight() {
    Diff::new(entry!(0x00ee_24a3, time::set_daylight(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            time_world(e, 0);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn time_set_dstbias() {
    Diff::new(entry!(0x00ee_24b4, time::set_dstbias(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            time_world(e, 0);
            case.words()
        })
        .run()
        .assert_same();
}

// ---- ___lc_codepage_func, _getenv_helper_nolock ----

/// The thread's locale info the global one; another, owned by the thread (its `_ownlocale` bits
/// meet `__globallocalestatus`) or not (status 0), when `__updatetlocinfo`, a CRT native that runs
/// as it is, puts the global info in its place under lock 0xC (the old info keeps a count, so
/// nothing is freed; `InterlockedIncrement` and `InterlockedDecrement` log).
#[test]
fn time_lc_codepage_func() {
    Diff::new(entry!(0x00ed_0c93, time::lc_codepage_func() -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            time_world(e, 0);
            if case.word(0) != 0 {
                e.mem.set_u32(PTD + 0x6c, OUT + 0x380);
                e.mem.set_u32(OUT + 0x380, 2);
                e.mem.set_u32(OUT + 0x384, 932);
                e.mem
                    .set_u32(GLOBAL_LOCALE_STATUS, if case.word(0) == 1 { 4 } else { 0 });
                e.mem.set_u32(LOCK_C, SECTIONS + 0x30);
                interlocked_counts(e);
            }
            vec![]
        })
        .run()
        .assert_same();
}

/// Names: `TZ`, the same in lower case, one no entry has, a prefix of a longer name, an empty one,
/// none.
const NAMES: &[&[u8]] = &[b"TZ", b"tz", b"HOME", b"TZX", b"", b"PATH"];

#[test]
fn time_getenv_helper_nolock() {
    Diff::new(entry!(0x00ee_5f3d, time::getenv_helper_nolock(Ptr) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 1, 2, 3, 5, 6, 7, 8, 9]),
        ])
        .max_cases(7 * 9)
        .setup(|e, case| {
            time_world(e, case.word(1));
            let name = match NAMES.get(case.word(0) as usize) {
                Some(text) => {
                    let at = OUT + 0x3a0;
                    e.mem.write(at, text);
                    e.mem.set_u8(at + text.len() as u32, 0);
                    at
                }
                None => 0,
            };
            vec![name]
        })
        .run()
        .assert_same();
}
