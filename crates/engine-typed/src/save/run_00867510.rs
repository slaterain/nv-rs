//! `fallout_misc/run_00867510.rs`: a run of small functions between the application memory
//! and the calendar units: the constructor and copy of a 0x48-byte record of floats and
//! integers, the sixteen virtual slot calls of a cached-values owner, and three `Calendar`
//! methods (constructor, global clearing and lookup with the hour folded into days passed).
//!
//! **Floats.** The record's floats are moved as x87 would store them (signalling NaNs quieted);
//! the calendar lookup computes in `f64` and rounds to `f32` where the exe stores a float.

use super::calendar::{self, Calendar};
use super::FAMILY;
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `-1.0f` (a `float` in the exe's constant data).
const MINUS_ONE: u32 = 0x0101_2054;
/// `24.0` (`double`).
const HOURS_PER_DAY: u32 = 0x0103_56d8;
/// `TESGlobal` value getter and setter.
const TES_GLOBAL_GET_VALUE: u32 = 0x0052_6ac0;
const TES_GLOBAL_SET_VALUE: u32 = 0x0046_dce0;
/// The form lookup by form number.
const FORM_LOOKUP: u32 = 0x0048_39c0;
/// The form numbers of the six calendar globals (year, month, day, hour, days passed, time
/// scale).
const CALENDAR_GLOBAL_FORMS: [u32; 6] = [0x35, 0x36, 0x37, 0x38, 0x39, 0x3a];
/// The virtual slots `008676d0` calls, in order.
const CACHED_VALUE_SLOTS: [u32; 16] = [
    0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x40,
];

layout! {
    /// The 0x48-byte record `00867510` initializes.
    pub struct Block48: 0x48 {
        0x00 float_00: f32,
        0x04 float_04: f32,
        0x08 float_08: f32,
        0x0C float_0c: f32,
        0x10 float_10: f32,
        0x14 float_14: f32,
        0x1C float_1c: f32,
        0x20 float_20: f32,
        0x24 float_24: f32,
        0x28 float_28: f32,
        0x2C float_2c: f32,
        0x30 word_30: u32,
        0x34 word_34: u32,
        0x38 float_38: f32,
        0x3C float_3c: f32,
        0x40 byte_40: u8,
        0x44 word_44: u32,
    }
}

// Typed from 00867510
/// The record's constructor: eleven floats to -1.0, the two words at +0x30/+0x34 to -1, the
/// floats at +0x38/+0x3c to 0, the byte at +0x40 and the word at +0x44 to 0. Answers `this`.
pub fn fn_00867510(e: &mut Engine, this: Ptr<Block48>) -> Ptr<Block48> {
    let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
    for offset in [
        0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x2c,
    ] {
        e.mem.set_u32(this.addr().wrapping_add(offset), minus_one);
    }
    e.set(this, Block48::word_30, 0xffff_ffff);
    e.set(this, Block48::word_34, 0xffff_ffff);
    e.set(this, Block48::byte_40, 0);
    e.set(this, Block48::float_38, 0.0);
    e.set(this, Block48::float_3c, 0.0);
    e.set(this, Block48::word_44, 0);
    this
}

// Typed from 008675e0
/// Copies the record `source` into `this` (nothing for null): floats through the x87 (a
/// signalling NaN stored quiet), the integer fields as they are.
pub fn fn_008675e0(e: &mut Engine, this: Ptr<Block48>, source: Ptr<Block48>) {
    if source.is_null() {
        return;
    }
    for offset in [
        0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x2c,
    ] {
        let bits = x87_quiet_bits(e.mem.u32(source.addr().wrapping_add(offset)));
        e.mem.set_u32(this.addr().wrapping_add(offset), bits);
    }
    let word = e.get(source, Block48::word_30);
    e.set(this, Block48::word_30, word);
    let word = e.get(source, Block48::word_34);
    e.set(this, Block48::word_34, word);
    for offset in [0x38, 0x3c] {
        let bits = x87_quiet_bits(e.mem.u32(source.addr().wrapping_add(offset)));
        e.mem.set_u32(this.addr().wrapping_add(offset), bits);
    }
    let byte = e.get(source, Block48::byte_40);
    e.set(this, Block48::byte_40, byte);
    let word = e.get(source, Block48::word_44);
    e.set(this, Block48::word_44, word);
}

// Typed from 008676d0
/// Calls the sixteen virtual slots listed in `CACHED_VALUE_SLOTS` in turn, ignoring the
/// results.
pub fn fn_008676d0(e: &mut Engine, this: Ptr) {
    for slot in CACHED_VALUE_SLOTS {
        e.vcall(this.addr(), slot, &[]);
    }
}

// Typed from 008677d0
/// The `Calendar` constructor: zeroes the six global pointers and `iMidnightsPassed`, marks the
/// days-passed global stale and clears the pointers again. Answers `this`.
pub fn fn_008677d0(e: &mut Engine, this: Ptr<Calendar>) -> Ptr<Calendar> {
    e.set(this, Calendar::pGameYear, Ptr::new(0));
    e.set(this, Calendar::pGameMonth, Ptr::new(0));
    e.set(this, Calendar::pGameDay, Ptr::new(0));
    e.set(this, Calendar::pGameHour, Ptr::new(0));
    e.set(this, Calendar::pGameDaysPassed, Ptr::new(0));
    e.set(this, Calendar::pTimeScale, Ptr::new(0));
    e.set(this, Calendar::iMidnightsPassed, 0);
    typed_call!(FAMILY, 0x0086_7a20, calendar::fn_00867a20(e, this));
    typed_call!(FAMILY, 0x0086_7840, fn_00867840(e, this));
    this
}

// Typed from 00867840
/// Sets the six `TESGlobal` pointers of the `Calendar` to null.
pub fn fn_00867840(e: &mut Engine, this: Ptr<Calendar>) {
    e.set(this, Calendar::pGameYear, Ptr::new(0));
    e.set(this, Calendar::pGameMonth, Ptr::new(0));
    e.set(this, Calendar::pGameDay, Ptr::new(0));
    e.set(this, Calendar::pGameHour, Ptr::new(0));
    e.set(this, Calendar::pGameDaysPassed, Ptr::new(0));
    e.set(this, Calendar::pTimeScale, Ptr::new(0));
}

// Typed from 00867890
/// A `Calendar` method: looks the six globals up, then adds the hour global divided by 24 to
/// the days-passed global, clears `iMidnightsPassed` and marks the days-passed global stale.
pub fn fn_00867890(e: &mut Engine, this: Ptr<Calendar>) {
    let year = e.call(FORM_LOOKUP, &args![CALENDAR_GLOBAL_FORMS[0]]).ptr();
    e.set(this, Calendar::pGameYear, year);
    let month = e.call(FORM_LOOKUP, &args![CALENDAR_GLOBAL_FORMS[1]]).ptr();
    e.set(this, Calendar::pGameMonth, month);
    let day = e.call(FORM_LOOKUP, &args![CALENDAR_GLOBAL_FORMS[2]]).ptr();
    e.set(this, Calendar::pGameDay, day);
    let hour = e.call(FORM_LOOKUP, &args![CALENDAR_GLOBAL_FORMS[3]]).ptr();
    e.set(this, Calendar::pGameHour, hour);
    let days_passed = e.call(FORM_LOOKUP, &args![CALENDAR_GLOBAL_FORMS[4]]).ptr();
    e.set(this, Calendar::pGameDaysPassed, days_passed);
    let time_scale = e.call(FORM_LOOKUP, &args![CALENDAR_GLOBAL_FORMS[5]]).ptr();
    e.set(this, Calendar::pTimeScale, time_scale);

    let hour_value = e.call(TES_GLOBAL_GET_VALUE, &args![hour]).f32();
    let days_value = e.call(TES_GLOBAL_GET_VALUE, &args![days_passed]).f32();
    let hours_per_day: f64 = e.global(HOURS_PER_DAY);
    #[allow(clippy::cast_possible_truncation)] // The days stored as the x87 stores them.
    let total_days = (f64::from(hour_value) / hours_per_day + f64::from(days_value)) as f32;
    e.call(TES_GLOBAL_SET_VALUE, &args![days_passed, total_days]);
    e.set(this, Calendar::iMidnightsPassed, 0);
    typed_call!(FAMILY, 0x0086_7a20, calendar::fn_00867a20(e, this));
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0086_7510, fn_00867510(Ptr<Block48>) -> Ptr<Block48>),
        entry!(0x0086_75e0, fn_008675e0(Ptr<Block48>, Ptr<Block48>)),
        entry!(0x0086_76d0, fn_008676d0(Ptr)),
        entry!(0x0086_77d0, fn_008677d0(Ptr<Calendar>) -> Ptr<Calendar>),
        entry!(0x0086_7840, fn_00867840(Ptr<Calendar>)),
        entry!(0x0086_7890, fn_00867890(Ptr<Calendar>)),
    ]
}
