//! The C runtime's local-time conversion and time-zone state (batch core-013): `__loctotime64_t`
//! (which `_stat64i32` uses for the file times), `__tzset` and `__tzset_nolock` (the `TZ` variable
//! or `GetTimeZoneInformation`), `_isindst` and its `_nolock` body, `cvtdate`, the `_get_`/`_set_`
//! accessors and the address getters of `_timezone`, `_daylight`, `_dstbias` and `_tzname`, and
//! below them `___lc_codepage_func` and `_getenv_helper_nolock`.
//!
//! The words stay in guest memory where the exe has them. The SEH frames of `__tzset`,
//! `__tzset_nolock` and `_isindst` are left out as in the translations: their `__finally` blocks
//! (the unlocks) run in line. `_isindst_nolock` takes its `tm` in `EDI` and `cvtdate` its month
//! in `EAX` and hour in `ECX`; here those are their first argument words, as in the translations.
//! No floats.

use super::{math, runtime, signed, string, thread_data, threads, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `_invoke_watson` (`00ec7b08`, five zero words).
const INVOKE_WATSON: u32 = 0x00ec_7b08;
/// The CRT's time-zone words: `_timezone`, `_daylight`, `_dstbias` and `_tzname` (two pointers).
const TIMEZONE: u32 = 0x011c_2b80;
const DAYLIGHT: u32 = 0x011c_2b84;
const DSTBIAS: u32 = 0x011c_2b88;
const TZNAME: u32 = 0x011c_2c10;
/// `cvtdate`'s results: the start of daylight time (year, day of the year, milliseconds into it)
/// and its end.
const DST_START_YEAR: u32 = 0x011c_2b64;
const DST_START_DAY: u32 = 0x011c_2b68;
const DST_START_MS: u32 = 0x011c_2b6c;
const DST_END_YEAR: u32 = 0x011c_2b70;
const DST_END_DAY: u32 = 0x011c_2b74;
const DST_END_MS: u32 = 0x011c_2b78;
/// The day tables, by the month from 1 (`base + 4 * month`): the day of the year before each month
/// starts, from -1, and the same for a leap year.
const DAYS: u32 = 0x011c_2c48;
const LEAP_DAYS: u32 = 0x011c_2c14;
/// `__tzset`'s once word, whether the zone came from Windows, the copy of the last `TZ` value and
/// the `TIME_ZONE_INFORMATION`.
const TZSET_DONE: u32 = 0x0127_08d4;
const TZ_FROM_WINDOWS: u32 = 0x0127_08cc;
const LAST_TZ: u32 = 0x0127_08d0;
const TZ_INFO: u32 = 0x0127_0820;
/// `"TZ"`.
const TEXT_TZ: u32 = 0x0110_0850;
/// KERNEL32 import slots: `GetTimeZoneInformation` and `WideCharToMultiByte`.
const GET_TIME_ZONE_INFORMATION: u32 = 0x00fd_f228;
const WIDE_CHAR_TO_MULTI_BYTE: u32 = 0x00fd_f170;
/// `free` and `__malloc_crt` (overridable: by address), `__mbtow_environ` and the environment's
/// name compare.
const FREE: u32 = 0x00ec_d291;
const MALLOC_CRT: u32 = 0x00ed_0cdf;
const MBTOW_ENVIRON: u32 = 0x00ee_63c3;
const ENV_NAME_COMPARE: u32 = 0x00ee_63a9;
/// `__ptlocinfo` and `__globallocalestatus`.
const PTLOCINFO: u32 = 0x011c_23f8;
const GLOBAL_LOCALE_STATUS: u32 = 0x011c_2310;
/// `_environ`, `_wenviron` and `__env_initialized`.
const ENVIRON: u32 = 0x0126_fdc8;
const WENVIRON: u32 = 0x0126_fdd0;
const ENV_INITIALIZED: u32 = 0x0127_1a84;
/// `EINVAL`.
const EINVAL: u32 = 0x16;
/// Milliseconds in a day.
const DAY_MS: i32 = 0x0526_5c00;

/// `_invoke_watson(0, 0, 0, 0, 0)`, which a failing `_get_` accessor leads to.
fn watson(e: &mut Engine) {
    e.call(INVOKE_WATSON, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
}

/// `*_errno() = code`.
fn set_errno(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), code);
}

/// `__allmul` of a signed 64-bit value and a positive word.
fn allmul(e: &mut Engine, value: i64, by: u32) -> i64 {
    let product: u64 = typed_call!(
        FAMILY,
        0x00ec_c300,
        math::allmul(e, u64::from_ne_bytes(value.to_ne_bytes()), u64::from(by))
    );
    i64::from_ne_bytes(product.to_ne_bytes())
}

/// The leap-year test the exe repeats in line: `year % 4 == 0 && year % 100 != 0`, or
/// `(year + 1900) % 400 == 0` (years since 1900, signed remainders).
fn leap(year: i32) -> bool {
    (year.wrapping_rem(4) == 0 && year.wrapping_rem(100) != 0)
        || year.wrapping_add(0x76c).wrapping_rem(400) == 0
}

/// A day table's word for `month`.
fn table(e: &Engine, base: u32, month: u32) -> i32 {
    signed(e.mem.u32(base.wrapping_add(month.wrapping_mul(4))))
}

/// The leap days before `year` (years since 1900) that the day counts add: `(year + 299) / 400 -
/// (year - 1) / 100 + (year - 1) / 4`, signed and truncating.
fn leap_days(year: i32) -> i32 {
    let previous = year.wrapping_sub(1);
    (year.wrapping_add(0x12b) / 400)
        .wrapping_sub(previous / 100)
        .wrapping_add(previous / 4)
}

// Typed from 00ed7242
/// `__loctotime64_t`, cdecl: (year, month, day, hour, minute, second, dst flag): the local time as
/// seconds since 1970 UTC. A year outside 1970..3000, a month outside 1..12, an hour above 23, a
/// minute or second above 59, a day below 1, or a day past the month's (29 February of a leap year
/// allowed) sets `errno` to `EINVAL` and gives -1. The days (365 a year by `__allmul` and the leap
/// days, then the day of the year, one more past February in a leap year), then hours, minutes and
/// seconds through `__allmul`; after `__tzset` the `_timezone` is added, and the `_dstbias` when the
/// flag is 1, or when it is -1 with `_daylight` set and `_isindst` true of the time. A failing `_get_`
/// accessor calls `_invoke_watson`.
#[allow(clippy::too_many_arguments)]
pub fn loctotime64(
    e: &mut Engine,
    year: i32,
    month: i32,
    day: i32,
    hour: u32,
    minute: u32,
    second: u32,
    dst: i32,
) -> u64 {
    let y = year.wrapping_sub(0x76c);
    if !(0x46..=0x44c).contains(&y)
        || unsigned(month.wrapping_sub(1)) > 0xb
        || hour > 0x17
        || minute > 0x3b
        || second > 0x3b
        || day < 1
    {
        set_errno(e, EINVAL);
        return u64::MAX;
    }
    let month_word = unsigned(month);
    let before = table(e, DAYS, month_word);
    let after = table(e, DAYS, month_word.wrapping_add(1));
    if after.wrapping_sub(before) < day && (!leap(y) || month != 2 || day > 0x1d) {
        set_errno(e, EINVAL);
        return u64::MAX;
    }
    let mut yday = before.wrapping_add(day);
    if leap(y) && month > 2 {
        yday = yday.wrapping_add(1);
    }
    let leap_days = leap_days(y).wrapping_sub(0x11);
    let years = allmul(e, i64::from(y) - 0x46, 0x16d);
    let mut total = i64::from(leap_days).wrapping_add(years);
    total = total.wrapping_add(i64::from(yday));
    total = allmul(e, total, 0x18).wrapping_add(i64::from(signed(hour)));
    total = allmul(e, total, 0x3c).wrapping_add(i64::from(signed(minute)));
    total = allmul(e, total, 0x3c).wrapping_add(i64::from(signed(second)));
    typed_call!(FAMILY, 0x00ee_2beb, tzset(e));
    // The frame below EBP-0x34: the `tm` (seconds, minutes, hours, day, month, year, weekday, day
    // of the year), `_dstbias` (+0x28), `_daylight` (+0x2c), `_timezone` (+0x30).
    e.with_stack(0x34, |e, frame| {
        let tm = frame.addr();
        let dstbias = tm + 0x28;
        let daylight = tm + 0x2c;
        let timezone = tm + 0x30;
        for slot in [daylight, dstbias, timezone] {
            e.mem.set_u32(slot, 0);
        }
        if typed_call!(FAMILY, 0x00ee_2c7b, get_daylight(e, Ptr::new(daylight))) != 0 {
            watson(e);
        }
        if typed_call!(FAMILY, 0x00ee_2cb4, get_dstbias(e, Ptr::new(dstbias))) != 0 {
            watson(e);
        }
        if typed_call!(FAMILY, 0x00ee_2ced, get_timezone(e, Ptr::new(timezone))) != 0 {
            watson(e);
        }
        total = total.wrapping_add(i64::from(signed(e.mem.u32(timezone))));
        e.mem.set_u32(tm + 0x1c, unsigned(yday));
        e.mem.set_u32(tm + 0x10, unsigned(month.wrapping_sub(1)));
        e.mem.set_u32(tm + 8, hour);
        e.mem.set_u32(tm + 4, minute);
        e.mem.set_u32(tm + 0x14, unsigned(y));
        e.mem.set_u32(tm, second);
        let add_bias = dst == 1
            || (dst == -1
                && e.mem.u32(daylight) != 0
                && typed_call!(FAMILY, 0x00ee_2c3a, isindst(e, Ptr::new(tm))) != 0);
        if add_bias {
            total = total.wrapping_add(i64::from(signed(e.mem.u32(dstbias))));
        }
        u64::from_ne_bytes(total.to_ne_bytes())
    })
}

// Typed from 00ee2beb
/// `__tzset`, cdecl: once (`012708d4`), under lock 6, `__tzset_nolock`.
pub fn tzset(e: &mut Engine) {
    if e.mem.u32(TZSET_DONE) != 0 {
        return;
    }
    typed_call!(FAMILY, 0x00ed_df39, threads::lock(e, 6u32));
    if e.mem.u32(TZSET_DONE) == 0 {
        typed_call!(FAMILY, 0x00ee_24d6, tzset_nolock(e));
        let done = e.mem.u32(TZSET_DONE).wrapping_add(1);
        e.mem.set_u32(TZSET_DONE, done);
    }
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 6u32));
}

/// One of the `_get_` accessors: a null out sets `errno` to `EINVAL`, reports the invalid
/// parameter and answers `EINVAL`; else the word goes out and 0.
fn get_word(e: &mut Engine, out: Ptr, word: u32) -> u32 {
    if out.addr() == 0 {
        set_errno(e, EINVAL);
        typed_call!(
            FAMILY,
            0x00ec_7c30,
            runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
        );
        return EINVAL;
    }
    let value = e.mem.u32(word);
    e.mem.set_u32(out.addr(), value);
    0
}

// Typed from 00ee2c7b
/// `_get_daylight`, cdecl: `_daylight` to `out`.
pub fn get_daylight(e: &mut Engine, out: Ptr) -> u32 {
    get_word(e, out, DAYLIGHT)
}

// Typed from 00ee2cb4
/// `_get_dstbias`, cdecl: `_dstbias` to `out`.
pub fn get_dstbias(e: &mut Engine, out: Ptr) -> u32 {
    get_word(e, out, DSTBIAS)
}

// Typed from 00ee2ced
/// `_get_timezone`, cdecl: `_timezone` to `out`.
pub fn get_timezone(e: &mut Engine, out: Ptr) -> u32 {
    get_word(e, out, TIMEZONE)
}

// Typed from 00ee2d32
/// `__timezone`: the address of `_timezone`.
pub fn timezone_address(_e: &mut Engine) -> u32 {
    TIMEZONE
}

// Typed from 00ee2d26
/// `__daylight`: the address of `_daylight`.
pub fn daylight_address(_e: &mut Engine) -> u32 {
    DAYLIGHT
}

// Typed from 00ee2d2c
/// `__dstbias`: the address of `_dstbias`.
pub fn dstbias_address(_e: &mut Engine) -> u32 {
    DSTBIAS
}

// Typed from 00ee2d38
/// `__tzname`: the address of `_tzname`.
pub fn tzname_address(_e: &mut Engine) -> u32 {
    TZNAME
}

// Typed from 00ee24c5
/// Stores `value` through `__timezone`.
pub fn set_timezone(e: &mut Engine, value: u32) {
    let at = typed_call!(FAMILY, 0x00ee_2d32, timezone_address(e));
    e.mem.set_u32(at, value);
}

// Typed from 00ee24a3
/// Stores `value` through `__daylight`.
pub fn set_daylight(e: &mut Engine, value: u32) {
    let at = typed_call!(FAMILY, 0x00ee_2d26, daylight_address(e));
    e.mem.set_u32(at, value);
}

// Typed from 00ee24b4
/// Stores `value` through `__dstbias`.
pub fn set_dstbias(e: &mut Engine, value: u32) {
    let at = typed_call!(FAMILY, 0x00ee_2d2c, dstbias_address(e));
    e.mem.set_u32(at, value);
}

// Typed from 00ed0c93
/// `___lc_codepage_func`: the thread's locale info (`_getptd` +0x6c, brought up to date by
/// `__updatetlocinfo` when it is not `__ptlocinfo` and the thread's `_ownlocale` has no bit of
/// `__globallocalestatus`) and its code page (+4).
pub fn lc_codepage_func(e: &mut Engine) -> u32 {
    let ptd = typed_call!(FAMILY, 0x00ed_11de, threads::getptd(e));
    let mut info = e.mem.u32(ptd.wrapping_add(0x6c));
    if info != e.mem.u32(PTLOCINFO)
        && e.mem.u32(ptd.wrapping_add(0x70)) & e.mem.u32(GLOBAL_LOCALE_STATUS) == 0
    {
        info = typed_call!(FAMILY, 0x00ec_f742, thread_data::update_tlocinfo(e));
    }
    e.mem.u32(info.wrapping_add(4))
}

// Typed from 00ee5f3d
/// `_getenv_helper_nolock`, cdecl: the name. Null before the environment is set up; without
/// `_environ` it is made from `_wenviron` (`__mbtow_environ`) when there is one, else null. A null
/// name is null. Else the value of the first entry longer than the name, with `=` after it, whose
/// head matches the name (`00ee63a9(entry, name, length)` answers 0), or null.
pub fn getenv_helper_nolock(e: &mut Engine, name: Ptr) -> u32 {
    if e.mem.u32(ENV_INITIALIZED) == 0 {
        return 0;
    }
    let mut entries = e.mem.u32(ENVIRON);
    if entries == 0 {
        if e.mem.u32(WENVIRON) == 0 {
            return 0;
        }
        if e.call(MBTOW_ENVIRON, &args![]).u32() != 0 {
            return 0;
        }
        entries = e.mem.u32(ENVIRON);
        if entries == 0 {
            return 0;
        }
    }
    let name = name.addr();
    if name == 0 {
        return 0;
    }
    let length = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, name));
    loop {
        let entry = e.mem.u32(entries);
        if entry == 0 {
            return 0;
        }
        if typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, entry)) > length
            && e.mem.u8(entry.wrapping_add(length)) == b'='
            && e.call(ENV_NAME_COMPARE, &args![entry, name, length]).u32() == 0
        {
            return entry.wrapping_add(length).wrapping_add(1);
        }
        entries = entries.wrapping_add(4);
    }
}

/// A time-zone name from the `TIME_ZONE_INFORMATION` (UTF-16 at `wide`) into its `_tzname` buffer
/// `out` (`WideCharToMultiByte(code page, 0, wide, -1, out, 0x3f, 0, &used)`): its byte 0x3f
/// cleared when it converted without a default character, else the buffer emptied.
fn tz_name(e: &mut Engine, code_page: u32, wide: u32, out: u32, used: u32) {
    let converted = e
        .call(
            WIDE_CHAR_TO_MULTI_BYTE,
            &args![
                code_page,
                0u32,
                wide,
                0xffff_ffffu32,
                out,
                0x3fu32,
                0u32,
                used
            ],
        )
        .u32();
    if converted != 0 && e.mem.u32(used) == 0 {
        e.mem.set_u8(out.wrapping_add(0x3f), 0);
    } else {
        e.mem.set_u8(out, 0);
    }
}

/// `at` moved past the digits there (and `+` signs, for the hours: `plus`).
fn digits_end(e: &Engine, mut at: u32, plus: bool) -> u32 {
    loop {
        let c = e.mem.u8(at);
        if (plus && c == b'+') || c.is_ascii_digit() {
            at = at.wrapping_add(1);
        } else {
            return at;
        }
    }
}

/// `atol`'s body on the text at `at`, as a signed word.
fn atol(e: &mut Engine, at: u32) -> i32 {
    typed_call!(FAMILY, 0x00ec_a6bd, super::str2::atol_body(e, Ptr::new(at)))
}

/// `strncpy_s(to, 0x40, from, 3)`, `_invoke_watson` when it fails.
fn copy_name(e: &mut Engine, to: u32, from: u32) {
    if typed_call!(
        FAMILY,
        0x00ec_8d5f,
        string::strncpy_s(e, to, 0x40u32, from, 3u32)
    ) != 0
    {
        watson(e);
    }
}

// Typed from 00ee24d6
/// `__tzset_nolock`, cdecl. Under lock 7: the current `_timezone`, `_daylight` and `_dstbias`
/// (their `_get_` accessors; `_invoke_watson` on a failure) and the code page
/// (`___lc_codepage_func`); the Windows flag and both `cvtdate` years reset. Without a `TZ` value
/// (`_getenv_helper_nolock`) the copy of the last one is freed and `GetTimeZoneInformation` fills
/// `01270820`: unless it fails (-1) the flag is set, `_timezone` is the bias in seconds (plus the
/// standard bias with a standard date), `_daylight` and `_dstbias` (the daylight bias less the
/// standard, in seconds) are set with a daylight date and bias, and both `_tzname` names are
/// converted. A `TZ` value equal to the last copy changes nothing more; a new one is copied
/// (`__malloc_crt`, `strcpy_s`). The three values go back through their `_set_` helpers and the
/// lock is left. A new `TZ` value is then parsed: three name characters (`strncpy_s`), a signed
/// `hh[:mm[:ss]]` offset (`atol`) into `_timezone`, and the daylight name's first character
/// (sign-extended) as `_daylight` (its three characters into the second name, or that name
/// emptied).
pub fn tzset_nolock(e: &mut Engine) {
    // The frame below EBP-0x3c: the default-character flag (+0xc), the dstbias (+0x14), the
    // daylight (+0x18) and the timezone (+0x20).
    e.with_stack(0x24, |e, frame| {
        let base = frame.addr();
        let used = base + 0xc;
        let dstbias = base + 0x14;
        let daylight = base + 0x18;
        let timezone = base + 0x20;
        for slot in [timezone, daylight, dstbias] {
            e.mem.set_u32(slot, 0);
        }
        let mut done = false;
        typed_call!(FAMILY, 0x00ed_df39, threads::lock(e, 7u32));
        let names = typed_call!(FAMILY, 0x00ee_2d38, tzname_address(e));
        if typed_call!(FAMILY, 0x00ee_2ced, get_timezone(e, Ptr::new(timezone))) != 0 {
            watson(e);
        }
        if typed_call!(FAMILY, 0x00ee_2c7b, get_daylight(e, Ptr::new(daylight))) != 0 {
            watson(e);
        }
        if typed_call!(FAMILY, 0x00ee_2cb4, get_dstbias(e, Ptr::new(dstbias))) != 0 {
            watson(e);
        }
        let code_page = typed_call!(FAMILY, 0x00ed_0c93, lc_codepage_func(e));
        e.mem.set_u32(TZ_FROM_WINDOWS, 0);
        e.mem.set_u32(DST_END_YEAR, 0xffff_ffff);
        e.mem.set_u32(DST_START_YEAR, 0xffff_ffff);
        let value = typed_call!(
            FAMILY,
            0x00ee_5f3d,
            getenv_helper_nolock(e, Ptr::new(TEXT_TZ))
        );
        let from_windows = value == 0 || e.mem.u8(value) == 0;
        if from_windows {
            let last = e.mem.u32(LAST_TZ);
            if last != 0 {
                e.call(FREE, &args![last]);
                e.mem.set_u32(LAST_TZ, 0);
            }
            if e.call(GET_TIME_ZONE_INFORMATION, &args![TZ_INFO]).u32() != 0xffff_ffff {
                e.mem.set_u32(TZ_FROM_WINDOWS, 1);
                let standard_bias = signed(e.mem.u32(TZ_INFO + 0x54));
                let mut zone = signed(e.mem.u32(TZ_INFO)).wrapping_mul(0x3c);
                if e.mem.u16(TZ_INFO + 0x46) != 0 {
                    zone = zone.wrapping_add(standard_bias.wrapping_mul(0x3c));
                }
                e.mem.set_u32(timezone, unsigned(zone));
                let daylight_bias = signed(e.mem.u32(TZ_INFO + 0xa8));
                if e.mem.u16(TZ_INFO + 0x9a) != 0 && daylight_bias != 0 {
                    e.mem.set_u32(daylight, 1);
                    let bias = daylight_bias.wrapping_sub(standard_bias).wrapping_mul(0x3c);
                    e.mem.set_u32(dstbias, unsigned(bias));
                } else {
                    e.mem.set_u32(daylight, 0);
                    e.mem.set_u32(dstbias, 0);
                }
                let standard = e.mem.u32(names);
                tz_name(e, code_page, TZ_INFO + 4, standard, used);
                let daylight_name = e.mem.u32(names.wrapping_add(4));
                tz_name(e, code_page, TZ_INFO + 0x58, daylight_name, used);
            }
            done = true;
        } else {
            let last = e.mem.u32(LAST_TZ);
            let same =
                last != 0 && typed_call!(FAMILY, 0x00ec_6da0, string::strcmp(e, value, last)) == 0;
            if same {
                done = true;
            } else {
                if last != 0 {
                    e.call(FREE, &args![last]);
                }
                let size =
                    typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, value)).wrapping_add(1);
                let copy = e.call(MALLOC_CRT, &args![size]).u32();
                e.mem.set_u32(LAST_TZ, copy);
                if copy == 0 {
                    done = true;
                } else {
                    let size =
                        typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, value)).wrapping_add(1);
                    let copy = e.mem.u32(LAST_TZ);
                    let copied: i32 = typed_call!(
                        FAMILY,
                        0x00ec_65a6,
                        super::string_b::strcpy_s(e, Ptr::new(copy), size, Ptr::new(value))
                    );
                    if copied != 0 {
                        watson(e);
                    }
                }
            }
        }
        let zone = e.mem.u32(timezone);
        typed_call!(FAMILY, 0x00ee_24c5, set_timezone(e, zone));
        let flag = e.mem.u32(daylight);
        typed_call!(FAMILY, 0x00ee_24a3, set_daylight(e, flag));
        let bias = e.mem.u32(dstbias);
        typed_call!(FAMILY, 0x00ee_24b4, set_dstbias(e, bias));
        typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 7u32));
        if done {
            return;
        }
        let standard = e.mem.u32(names);
        copy_name(e, standard, value);
        let mut at = value.wrapping_add(3);
        let negative = e.mem.u8(at) == b'-';
        if negative {
            at = at.wrapping_add(1);
        }
        let mut zone = atol(e, at).wrapping_mul(0xe10);
        at = digits_end(e, at, true);
        if e.mem.u8(at) == b':' {
            at = at.wrapping_add(1);
            zone = zone.wrapping_add(atol(e, at).wrapping_mul(0x3c));
            at = digits_end(e, at, false);
            if e.mem.u8(at) == b':' {
                at = at.wrapping_add(1);
                zone = zone.wrapping_add(atol(e, at));
                at = digits_end(e, at, false);
            }
        }
        if negative {
            zone = zone.wrapping_neg();
        }
        let flag = i32::from(i8::from_ne_bytes([e.mem.u8(at)]));
        let daylight_name = e.mem.u32(names.wrapping_add(4));
        if flag != 0 {
            copy_name(e, daylight_name, at);
        } else {
            e.mem.set_u8(daylight_name, 0);
        }
        let zone_at = typed_call!(FAMILY, 0x00ee_2d32, timezone_address(e));
        e.mem.set_u32(zone_at, unsigned(zone));
        let flag_at = typed_call!(FAMILY, 0x00ee_2d26, daylight_address(e));
        e.mem.set_u32(flag_at, unsigned(flag));
    });
}

// Typed from 00ee2c3a
/// `_isindst`, cdecl: the `tm`: `_isindst_nolock` under lock 6.
pub fn isindst(e: &mut Engine, tm: Ptr) -> u32 {
    typed_call!(FAMILY, 0x00ed_df39, threads::lock(e, 6u32));
    let result = typed_call!(FAMILY, 0x00ee_2a13, isindst_nolock(e, tm));
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 6u32));
    result
}

/// `cvtdate` for one end of daylight time from a `SYSTEMTIME` of the `TIME_ZONE_INFORMATION` at
/// `date` (`trans` 1 the start, 0 the end): a zero `wYear` is the "week `wDay` of `wDayOfWeek`"
/// form, any other the absolute `wDay`.
fn convert_zone_date(e: &mut Engine, trans: u32, year: u32, date: u32) {
    let word = |e: &Engine, offset: u32| u32::from(e.mem.u16(date + offset));
    let (month, hour) = (word(e, 2), word(e, 8));
    let (minute, second, ms) = (word(e, 0xa), word(e, 0xc), word(e, 0xe));
    let (form, week, day_of_week, day) = if word(e, 0) == 0 {
        (1u32, word(e, 6), word(e, 4), 0u32)
    } else {
        (0, 0, 0, word(e, 6))
    };
    typed_call!(
        FAMILY,
        0x00ee_281c,
        cvtdate(
            e,
            month,
            hour,
            trans,
            form,
            year,
            week,
            day_of_week,
            day,
            minute,
            second,
            ms
        )
    );
}

/// `cvtdate` under the US rules at 2:00, for the start (`trans` 1) or the end.
fn us_rule(e: &mut Engine, month: u32, trans: u32, year: u32, week: u32) {
    typed_call!(
        FAMILY,
        0x00ee_281c,
        cvtdate(e, month, 2u32, trans, 1u32, year, week, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

// Typed from 00ee2a13
/// `_isindst_nolock`, the `tm` in `EDI` (the first word here). False without `_daylight`
/// (`_get_daylight`; `_invoke_watson` on a failure). Unless the start and end were worked out for
/// the `tm`'s year, `cvtdate` works them out: from Windows' daylight and standard dates when the
/// zone came from there, else the US rules (from 2007: the second Sunday of March to the first
/// Sunday of November; before: the first Sunday of April to the last Sunday of October; at 2:00).
/// Then the day of the year (+0x1c) against the start and end days (either order: daylight time
/// across the new year), and on a start or end day the time of day in milliseconds against theirs.
pub fn isindst_nolock(e: &mut Engine, tm: Ptr) -> u32 {
    let tm = tm.addr();
    let flag = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        if typed_call!(FAMILY, 0x00ee_2c7b, get_daylight(e, slot)) != 0 {
            watson(e);
        }
        e.mem.u32(slot.addr())
    });
    if flag == 0 {
        return 0;
    }
    let year = e.mem.u32(tm + 0x14);
    if year != e.mem.u32(DST_START_YEAR) || year != e.mem.u32(DST_END_YEAR) {
        if e.mem.u32(TZ_FROM_WINDOWS) != 0 {
            convert_zone_date(e, 1, year, TZ_INFO + 0x98);
            let year = e.mem.u32(tm + 0x14);
            convert_zone_date(e, 0, year, TZ_INFO + 0x44);
        } else {
            let (start_month, start_week, end_month, end_week) = if signed(year) < 0x6b {
                (4, 1, 0xa, 5)
            } else {
                (3, 2, 0xb, 1)
            };
            us_rule(e, start_month, 1, year, start_week);
            let year = e.mem.u32(tm + 0x14);
            us_rule(e, end_month, 0, year, end_week);
        }
    }
    let start = signed(e.mem.u32(DST_START_DAY));
    let end = signed(e.mem.u32(DST_END_DAY));
    let day = signed(e.mem.u32(tm + 0x1c));
    if start < end {
        if day < start || day > end {
            return 0;
        }
        if day > start && day < end {
            return 1;
        }
    } else {
        if day < end || day > start {
            return 1;
        }
        if day > end && day < start {
            return 0;
        }
    }
    let hour = e.mem.u32(tm + 8);
    let minute = e.mem.u32(tm + 4);
    let second = e.mem.u32(tm);
    let ms = signed(
        hour.wrapping_mul(0x3c)
            .wrapping_add(minute)
            .wrapping_mul(0x3c)
            .wrapping_add(second)
            .wrapping_mul(0x3e8),
    );
    if day == start {
        u32::from(ms >= signed(e.mem.u32(DST_START_MS)))
    } else {
        u32::from(ms < signed(e.mem.u32(DST_END_MS)))
    }
}

// Typed from 00ee281c
/// `cvtdate`, the month in `EAX` and the hour in `ECX` (the first two words here), then (start 1 /
/// end 0, form, year since 1900, week, day of week, day, minute, second, milliseconds). Form 1 is
/// "week `week` (5: the last) of the day of week in the month", from the weekday of the month's
/// first day (365 days a year and the leap days, 1 January 1900 a Monday); form 0 the absolute day.
/// The day of the year and the time of day in milliseconds go to the start (with the year) or, with
/// `_dstbias` added (`_get_dstbias`, `_invoke_watson` on a failure) and carried across midnight, to
/// the end.
#[allow(clippy::too_many_arguments)]
pub fn cvtdate(
    e: &mut Engine,
    month: u32,
    hour: u32,
    trans: u32,
    form: u32,
    year: u32,
    week: u32,
    day_of_week: u32,
    day: u32,
    minute: u32,
    second: u32,
    ms: u32,
) {
    let y = signed(year);
    let first = |e: &Engine, offset: u32| {
        let base = if leap(y) { LEAP_DAYS } else { DAYS };
        table(e, base.wrapping_add(offset), month)
    };
    let mut yday: i32;
    if form == 1 {
        yday = first(e, 0).wrapping_add(1);
        let quarter = y.wrapping_sub(1) / 4;
        let days = y
            .wrapping_mul(0x16d)
            .wrapping_add(quarter.wrapping_add(yday).wrapping_add(leap_days_upto(y)))
            .wrapping_sub(0x63db);
        let weekday = days.wrapping_rem(7);
        let offset = signed(week)
            .wrapping_mul(7)
            .wrapping_sub(weekday)
            .wrapping_add(signed(day_of_week));
        yday = if weekday > signed(day_of_week) {
            yday.wrapping_add(offset)
        } else {
            yday.wrapping_add(offset).wrapping_sub(7)
        };
        if week == 5 && yday > first(e, 4) {
            yday = yday.wrapping_sub(7);
        }
    } else {
        yday = first(e, 0).wrapping_add(signed(day));
    }
    let time = hour
        .wrapping_mul(0x3c)
        .wrapping_add(minute)
        .wrapping_mul(0x3c)
        .wrapping_add(second)
        .wrapping_mul(0x3e8)
        .wrapping_add(ms);
    if trans == 1 {
        e.mem.set_u32(DST_START_DAY, unsigned(yday));
        e.mem.set_u32(DST_START_MS, time);
        e.mem.set_u32(DST_START_YEAR, year);
        return;
    }
    e.mem.set_u32(DST_END_DAY, unsigned(yday));
    e.mem.set_u32(DST_END_MS, time);
    let bias = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        if typed_call!(FAMILY, 0x00ee_2cb4, get_dstbias(e, slot)) != 0 {
            watson(e);
        }
        e.mem.u32(slot.addr())
    });
    let end = signed(e.mem.u32(DST_END_MS)).wrapping_add(signed(bias).wrapping_mul(0x3e8));
    e.mem.set_u32(DST_END_MS, unsigned(end));
    if end < 0 {
        e.mem
            .set_u32(DST_END_MS, unsigned(end.wrapping_add(DAY_MS)));
        let d = e.mem.u32(DST_END_DAY).wrapping_sub(1);
        e.mem.set_u32(DST_END_DAY, d);
    } else if end >= DAY_MS {
        e.mem
            .set_u32(DST_END_MS, unsigned(end.wrapping_sub(DAY_MS)));
        let d = e.mem.u32(DST_END_DAY).wrapping_add(1);
        e.mem.set_u32(DST_END_DAY, d);
    }
    e.mem.set_u32(DST_END_YEAR, year);
}

/// `cvtdate`'s leap-day count: `(year + 299) / 400 - (year - 1) / 100`, signed and truncating
/// (its `(year - 1) / 4` is added beside it).
fn leap_days_upto(year: i32) -> i32 {
    (year.wrapping_add(0x12b) / 400).wrapping_sub(year.wrapping_sub(1) / 100)
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_7242, loctotime64(i32, i32, i32, u32, u32, u32, i32) -> u64),
        entry!(0x00ee_2beb, tzset()),
        entry!(0x00ee_24d6, tzset_nolock()),
        entry!(0x00ee_2c3a, isindst(Ptr) -> u32),
        entry!(0x00ee_2a13, isindst_nolock(Ptr) -> u32),
        entry!(
            0x00ee_281c,
            cvtdate(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00ee_2c7b, get_daylight(Ptr) -> u32),
        entry!(0x00ee_2cb4, get_dstbias(Ptr) -> u32),
        entry!(0x00ee_2ced, get_timezone(Ptr) -> u32),
        entry!(0x00ee_2d32, timezone_address() -> u32),
        entry!(0x00ee_2d26, daylight_address() -> u32),
        entry!(0x00ee_2d2c, dstbias_address() -> u32),
        entry!(0x00ee_2d38, tzname_address() -> u32),
        entry!(0x00ee_24c5, set_timezone(u32)),
        entry!(0x00ee_24a3, set_daylight(u32)),
        entry!(0x00ee_24b4, set_dstbias(u32)),
        entry!(0x00ed_0c93, lc_codepage_func() -> u32),
        entry!(0x00ee_5f3d, getenv_helper_nolock(Ptr) -> u32),
    ]
}
