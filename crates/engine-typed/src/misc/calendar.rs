//! The game calendar (`Calendar`, Xbox PDB, 0x20 bytes on the PC build): six `TESGlobal`
//! pointers (year, month, day, hour, days passed, time scale), the midnights passed and one
//! PC-only stale flag. Every function reads or writes the globals through `TESGlobal`'s value
//! getter (`00526ac0`) and setter (`0046dce0`).

use crate::image;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, AbiFn, Engine};

image! {
    /// `Calendar` (Xbox PDB), 0x1C bytes on the Xbox; the PC build adds one byte at +0x1C.
    pub struct Calendar / CalendarImage: 0x20 {
        0x00 pGameYear: u32,
        0x04 pGameMonth: u32,
        0x08 pGameDay: u32,
        0x0c pGameHour: u32,
        0x10 pGameDaysPassed: u32,
        0x14 pTimeScale: u32,
        0x18 iMidnightsPassed: u32,
        0x1c bDaysPassedStale: u8,
    }
}

/// `TESGlobal` value getter (`float TESGlobal::fValue`, returned in ST0).
const TES_GLOBAL_GET_VALUE: u32 = 0x0052_6ac0;
/// `TESGlobal` value setter (`float` argument on the stack).
const TES_GLOBAL_SET_VALUE: u32 = 0x0046_dce0;
/// `_ftol2_sse` (`00ec62c0`): truncates the float in ST0 to an integer in EAX.
const FTOL: u32 = 0x00ec_62c0;
/// Number of days in month `n` (0 = January), 0 for `n >= 12` (`u16` result).
const DAYS_IN_MONTH: u32 = 0x004b_10d0;

/// The calendar's `float` default for the year when `pGameYear` is null.
const DEFAULT_YEAR: u32 = 0x0101_8fa8;
/// The default for the hour when `pGameHour` is null.
const DEFAULT_HOUR: u32 = 0x0101_8f7c;
/// `3600.0` (double): seconds per hour.
const SECONDS_PER_HOUR: u32 = 0x0101_2640;
/// `1.0` (double).
const ONE: u32 = 0x0101_2070;
/// `24.0` (double): hours per day.
const HOURS_PER_DAY: u32 = 0x0103_56d8;
/// `12.0` (double): months per year.
const MONTHS_PER_YEAR: u32 = 0x0103_5710;
/// `Calendar::Update`'s function-local `static float` holding the hour of the previous update,
/// and the guard bit (bit 0 of the word after it) that says it has been initialized.
const LAST_HOUR: u32 = 0x011d_e7e4;
const LAST_HOUR_INITIALIZED: u32 = 0x011d_e7e8;
/// `"%02d.%02d.%02d"`.
const DATE_FORMAT: u32 = 0x0108_2624;

/// `TESGlobal`'s value in ST0, as a float.
fn global_value(e: &mut Engine, global: Ptr) -> f32 {
    e.call(TES_GLOBAL_GET_VALUE, &args![global]).f32()
}

fn set_global_value(e: &mut Engine, global: Ptr, value: f32) {
    e.call(TES_GLOBAL_SET_VALUE, &args![global, value]);
}

/// `_ftol2_sse` on a float.
fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    e.call(FTOL, &args![value as f64]).i32()
}

/// The six global pointers of the calendar set to null (the translation of `00867840`'s work).
pub fn clear_globals(e: &mut Engine, this: Ptr<Calendar>) {
    for field in [
        Calendar::pGameYear,
        Calendar::pGameMonth,
        Calendar::pGameDay,
        Calendar::pGameHour,
        Calendar::pGameDaysPassed,
        Calendar::pTimeScale,
    ] {
        e.set(this, field, 0);
    }
}

// Typed from 00867950
/// `Calendar::GetTimeScale` (Xbox PDB): the value of the time-scale global.
pub fn calendar_get_time_scale(e: &mut Engine, this: Ptr<Calendar>) -> f32 {
    let time_scale = Ptr::new(e.get(this, Calendar::pTimeScale));
    global_value(e, time_scale)
}

// Typed from 00867970
/// `Calendar::GetDateString` (Xbox PDB): writes the date as `"%02d.%02d.%02d"`
/// (month.day.two-digit year) into the string at `result` and returns `result`.
pub fn calendar_get_date_string(e: &mut Engine, this: Ptr<Calendar>, result: Ptr) -> Ptr {
    let text = e.mem.alloc(8);
    e.call(0x0040_37b0, &args![text]);
    let year = fn_00867c60(e, this) as u32;
    let day = crate::crt::low_byte(e.call(0x0086_7d60, &args![this]).u32()) as i8;
    let month = calendar_get_month(e, this);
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
    e.set(this, Calendar::bDaysPassedStale, 1);
}

// Typed from 00867a40
/// Advances the calendar by `seconds` of real time: scales it by the time scale into game
/// hours, adds them to the hour global, and carries over into day, month, year and
/// `iMidnightsPassed` whenever the hour passes 24.
pub fn fn_00867a40(e: &mut Engine, this: Ptr<Calendar>, seconds: f32) {
    let time_scale_global = Ptr::new(e.get(this, Calendar::pTimeScale));
    let time_scale = global_value(e, time_scale_global);
    let seconds_per_hour: f64 = e.global(SECONDS_PER_HOUR);
    let elapsed_hours = to_float((time_scale as f64 * seconds as f64) / seconds_per_hour);

    let hour_global = Ptr::new(e.get(this, Calendar::pGameHour));
    let hour = global_value(e, hour_global);
    let mut new_hour = to_float(hour as f64 + elapsed_hours as f64);

    // `Calendar::Update`'s `static float` (initialized on the first call).
    if e.global::<u32>(LAST_HOUR_INITIALIZED) & 1 == 0 {
        let flags: u32 = e.global(LAST_HOUR_INITIALIZED);
        e.set_global(LAST_HOUR_INITIALIZED, flags | 1);
        e.set_global(LAST_HOUR, new_hour);
    }

    let one: f64 = e.global(ONE);
    let hours_per_day: f64 = e.global(HOURS_PER_DAY);
    let last_hour: f32 = e.global(LAST_HOUR);
    if e.get(this, Calendar::bDaysPassedStale) != 0 || last_hour as f64 + one < new_hour as f64 {
        let days_passed_global = Ptr::new(e.get(this, Calendar::pGameDaysPassed));
        let whole_days_value = global_value(e, days_passed_global);
        let whole_days = float_to_int(e, whole_days_value);
        let days_passed = to_float(whole_days as f64 + new_hour as f64 / hours_per_day);
        set_global_value(e, days_passed_global, days_passed);
        e.set(this, Calendar::bDaysPassedStale, 0);
    }

    if new_hour as f64 > hours_per_day {
        let day_global = Ptr::new(e.get(this, Calendar::pGameDay));
        let mut day = global_value(e, day_global);
        let month_global = Ptr::new(e.get(this, Calendar::pGameMonth));
        let mut month = global_value(e, month_global);
        let year_global = Ptr::new(e.get(this, Calendar::pGameYear));
        let mut year = global_value(e, year_global);

        let month_index = crate::crt::low_byte(float_to_int(e, month) as u32) as i8;
        let days_in_month = e.call(DAYS_IN_MONTH, &args![month_index as i32]).u16();

        while new_hour as f64 > hours_per_day {
            new_hour = to_float(new_hour as f64 - hours_per_day);
            day = to_float(day as f64 + one);
        }

        if day as f64 > f64::from(days_in_month) {
            day = to_float(day as f64 - f64::from(days_in_month));
            month = to_float(month as f64 + one);
            let months_per_year: f64 = e.global(MONTHS_PER_YEAR);
            if month as f64 >= months_per_year {
                month = to_float(month as f64 - months_per_year);
                year = to_float(year as f64 + one);
                set_global_value(e, year_global, year);
            }
            set_global_value(e, month_global, month);
        }
        set_global_value(e, day_global, day);

        let midnights = e.get(this, Calendar::iMidnightsPassed);
        e.set(this, Calendar::iMidnightsPassed, midnights.wrapping_add(1));
    }

    let days_passed_global = Ptr::new(e.get(this, Calendar::pGameDaysPassed));
    let days_passed = global_value(e, days_passed_global);
    let days_passed = to_float(days_passed as f64 + elapsed_hours as f64 / hours_per_day);
    set_global_value(e, days_passed_global, days_passed);

    e.set_global(LAST_HOUR, new_hour);
    let hour_global = Ptr::new(e.get(this, Calendar::pGameHour));
    set_global_value(e, hour_global, new_hour);
}

// Typed from 00867c60
/// The year: the year global truncated to an integer, 77 when there is no year global.
pub fn fn_00867c60(e: &mut Engine, this: Ptr<Calendar>) -> i32 {
    let year_global = e.get(this, Calendar::pGameYear);
    let year = if year_global == 0 {
        e.global::<f32>(DEFAULT_YEAR)
    } else {
        global_value(e, Ptr::new(year_global))
    };
    float_to_int(e, year)
}

// Typed from 00867ca0
/// The season of the current month: 0 for March to May, 1 for June to August, 2 for September
/// to November, 3 for December to February (0 for a month outside 0..12).
pub fn fn_00867ca0(e: &mut Engine, this: Ptr<Calendar>) -> i32 {
    let month = calendar_get_month(e, this);
    match month as u32 {
        0 | 1 | 11 => 3,
        2..=4 => 0,
        5..=7 => 1,
        8..=10 => 2,
        _ => 0,
    }
}

// Typed from 00867d20
/// `Calendar::GetMonth` (Xbox PDB): the month global truncated to a signed byte
/// (0 = January), 7 when there is no month global.
pub fn calendar_get_month(e: &mut Engine, this: Ptr<Calendar>) -> i32 {
    let month_global = e.get(this, Calendar::pGameMonth);
    if month_global == 0 {
        return 7;
    }
    let month = global_value(e, Ptr::new(month_global));
    i32::from(crate::crt::low_byte(float_to_int(e, month) as u32) as i8)
}

// Typed from 00867da0
/// `Calendar::GetHour` (Xbox PDB): the hour global, 12.0 when there is no hour global.
pub fn calendar_get_hour(e: &mut Engine, this: Ptr<Calendar>) -> f32 {
    let hour_global = e.get(this, Calendar::pGameHour);
    if hour_global == 0 {
        e.global::<f32>(DEFAULT_HOUR)
    } else {
        global_value(e, Ptr::new(hour_global))
    }
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0086_7950, calendar_get_time_scale(Ptr<Calendar>) -> f32),
        entry!(
            0x0086_7970,
            calendar_get_date_string(Ptr<Calendar>, Ptr) -> Ptr
        ),
        entry!(0x0086_7a20, fn_00867a20(Ptr<Calendar>)),
        entry!(0x0086_7a40, fn_00867a40(Ptr<Calendar>, f32)),
        entry!(0x0086_7c60, fn_00867c60(Ptr<Calendar>) -> i32),
        entry!(0x0086_7ca0, fn_00867ca0(Ptr<Calendar>) -> i32),
        entry!(0x0086_7d20, calendar_get_month(Ptr<Calendar>) -> i32),
        entry!(0x0086_7da0, calendar_get_hour(Ptr<Calendar>) -> f32),
    ]
}
