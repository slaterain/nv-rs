//! `Calendar` (`fallout_misc/calendar.rs`): the game date and time held in six `TESGlobal`
//! forms - reading them, the date string, the stale flag, the update that advances the clock
//! across midnights, months and years, and the year, season, month, day and hour getters.
//!
//! **Floats.** The translation computes in `f64` and rounds to `f32` wherever the exe stores a
//! float; this module does the same, so the results are exact against it.

use super::FAMILY;
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `TESGlobal` value getter.
const TES_GLOBAL_GET_VALUE: u32 = 0x0052_6ac0;
/// The default year and hour when the global is null.
const DEFAULT_YEAR: u32 = 0x0101_8fa8;
const DEFAULT_HOUR: u32 = 0x0101_8f7c;
/// `_ftol2_sse`: truncates ST0 to an integer.
const FTOL: u32 = 0x00ec_62c0;

/// `"%02d.%02d.%02d"`.
const DATE_FORMAT: u32 = 0x0108_2624;

layout! {
    /// `Calendar` (Xbox PDB), 0x20 bytes on the PC.
    pub struct Calendar: 0x20 {
        0x00 pGameYear: Ptr,
        0x04 pGameMonth: Ptr,
        0x08 pGameDay: Ptr,
        0x0C pGameHour: Ptr,
        0x10 pGameDaysPassed: Ptr,
        0x14 pTimeScale: Ptr,
        0x18 iMidnightsPassed: u32,
        0x1C bDaysPassedStale: bool,
    }
}

/// `TESGlobal`'s value, as a float.
fn global_value(e: &mut Engine, global: Ptr) -> f32 {
    e.call(TES_GLOBAL_GET_VALUE, &args![global]).f32()
}

/// `_ftol2_sse` on a float.
fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    e.call(FTOL, &args![f64::from(value)]).i32()
}

// Typed from 00867950
/// `Calendar::GetTimeScale` (Xbox PDB): the value of the time-scale global.
pub fn calendar_get_time_scale(e: &mut Engine, this: Ptr<Calendar>) -> f32 {
    let time_scale = e.get(this, Calendar::pTimeScale);
    global_value(e, time_scale)
}

// Typed from 00867970
/// `Calendar::GetDateString` (Xbox PDB): writes `"%02d.%02d.%02d"` (month.day.two-digit year)
/// into `result` and returns it.
pub fn calendar_get_date_string(e: &mut Engine, this: Ptr<Calendar>, result: Ptr) -> Ptr {
    let text = e.mem.alloc(8);
    e.call(0x0040_37b0, &args![text]);
    let year = typed_call!(FAMILY, 0x0086_7c60, fn_00867c60(e, this)) as u32;
    #[allow(clippy::cast_possible_truncation)] // The day's low byte, as the exe keeps it.
    let day = e.call(0x0086_7d60, &args![this]).u32() as i8;
    let month = typed_call!(FAMILY, 0x0086_7d20, calendar_get_month(e, this));
    e.call(
        0x0040_6f60,
        &args![text, DATE_FORMAT, month + 1, day as i32, year % 100],
    );
    e.call(0x0040_47f0, &args![result, text]);
    e.call(0x0040_37d0, &args![text]);
    e.mem.free(text);
    result
}

// Typed from 00867a20
/// Marks the days-passed global as needing a rewrite on the next update.
pub fn fn_00867a20(e: &mut Engine, this: Ptr<Calendar>) {
    e.set(this, Calendar::bDaysPassedStale, true);
}

// Typed from 00867c60
/// The year global truncated to an integer, 77 when there is no year global.
pub fn fn_00867c60(e: &mut Engine, this: Ptr<Calendar>) -> i32 {
    let year_global = e.get(this, Calendar::pGameYear);
    let year = if year_global.is_null() {
        e.global::<f32>(DEFAULT_YEAR)
    } else {
        global_value(e, year_global)
    };
    float_to_int(e, year)
}

// Typed from 00867ca0
/// The season of the current month: 0 for March to May, 1 for June to August, 2 for September
/// to November, 3 for December to February (0 outside 0..12).
pub fn fn_00867ca0(e: &mut Engine, this: Ptr<Calendar>) -> i32 {
    let month = typed_call!(FAMILY, 0x0086_7d20, calendar_get_month(e, this));
    match month as u32 {
        0 | 1 | 11 => 3,
        2..=4 => 0,
        5..=7 => 1,
        8..=10 => 2,
        _ => 0,
    }
}

// Typed from 00867d20
/// `Calendar::GetMonth` (Xbox PDB): the month global truncated to a signed byte, 7 when there
/// is no month global.
pub fn calendar_get_month(e: &mut Engine, this: Ptr<Calendar>) -> i32 {
    let month_global = e.get(this, Calendar::pGameMonth);
    if month_global.is_null() {
        return 7;
    }
    let month = global_value(e, month_global);
    #[allow(clippy::cast_possible_truncation)] // The month's low byte, signed.
    let month = float_to_int(e, month) as i8;
    i32::from(month)
}

// Typed from 00867da0
/// `Calendar::GetHour` (Xbox PDB): the hour global, 12.0 when there is no hour global.
pub fn calendar_get_hour(e: &mut Engine, this: Ptr<Calendar>) -> f32 {
    let hour_global = e.get(this, Calendar::pGameHour);
    if hour_global.is_null() {
        e.global::<f32>(DEFAULT_HOUR)
    } else {
        global_value(e, hour_global)
    }
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0086_7950, calendar_get_time_scale(Ptr<Calendar>) -> f32),
        entry!(
            0x0086_7970,
            calendar_get_date_string(Ptr<Calendar>, Ptr) -> Ptr
        ),
        entry!(0x0086_7a20, fn_00867a20(Ptr<Calendar>)),
        entry!(0x0086_7c60, fn_00867c60(Ptr<Calendar>) -> i32),
        entry!(0x0086_7ca0, fn_00867ca0(Ptr<Calendar>) -> i32),
        entry!(0x0086_7d20, calendar_get_month(Ptr<Calendar>) -> i32),
        entry!(0x0086_7da0, calendar_get_hour(Ptr<Calendar>) -> f32),
    ]
}
