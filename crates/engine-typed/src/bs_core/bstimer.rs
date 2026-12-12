//! `BSCore/bstimer` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

/// `Sleep` (KERNEL32 import slot).
const SLEEP_IMPORT: u32 = 0x00fd_f104;
/// `0.0` (`double`), the value `fClamp` is compared with.
const ZERO: u32 = 0x0101_2060;
/// `0.001` (`double`): milliseconds to seconds.
const MILLISECONDS_TO_SECONDS: u32 = 0x0101_6978;
/// `BSTimer::fGlobalTimeMultiplier` (Xbox PDB static `float`).
const GLOBAL_TIME_MULTIPLIER: u32 = 0x011a_c3a0;

crate::image! {
    /// `BSTimer` (Xbox PDB), 0x20 bytes.
    pub struct BSTimer / BSTimerImage: 0x20 {
0x00 cDisableCounter: u8,
0x1 reserved_1: [u8; 3],
0x04 fClamp: f32,
0x08 fClampRemainder: f32,
0x0C fDelta: f32,
0x10 fDeltaUnmodified: f32,
0x14 iLastTime: u32,
0x18 iFirstTime: u32,
0x1c reserved_1c: [u8; 1],
0x1D bZeroDelta: bool,
0x1e reserved_1e: [u8; 2],
}
}

/// `FISTP qword` with the control word set to truncate (`OR 0xC00`): the
/// integer indefinite `i64::MIN` for NaN and values out of range.
fn whole_ticks(value: f32) -> u32 {
    let bytes = engine_core::x87::fistp_chop64(f64::from(value)).to_le_bytes();
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}
// Typed from 00aa4ee0
/// `BSTimer` step (the engine map gives no name; the body is the timer's
/// per-frame update, `now` being the current millisecond tick): computes
/// `fDelta` from the time since `iLastTime`.
///
/// Disabled timer: `fDelta` is 0. With `fClamp` 0 (real time) the elapsed
/// milliseconds (1 and `bZeroDelta` set when none passed, otherwise at most
/// 166) are lifted to at least 10 by sleeping the difference. With a
/// non-zero `fClamp` the clamp is added to the remainder, whole milliseconds
/// move `iLastTime` and the fraction stays in `fClampRemainder`. The step in
/// seconds goes to `fDeltaUnmodified`, and `fDelta` is that times
/// `fGlobalTimeMultiplier`.
pub fn fn_00aa4ee0(e: &mut Engine, this: Ptr<BSTimer>, now: u32) {
    if e.get(this, BSTimer::cDisableCounter) != 0 {
        e.set(this, BSTimer::fDelta, 0.0);
        return;
    }
    let milliseconds_to_seconds: f64 = e.global(MILLISECONDS_TO_SECONDS);
    let mut time = now.wrapping_sub(e.get(this, BSTimer::iFirstTime));
    let clamp = e.get(this, BSTimer::fClamp);
    let zero: f64 = e.global(ZERO);
    if f64::from(clamp) == zero {
        let mut elapsed = time.wrapping_sub(e.get(this, BSTimer::iLastTime));
        if elapsed == 0 {
            e.set(this, BSTimer::bZeroDelta, true);
            elapsed = 1;
        } else {
            e.set(this, BSTimer::bZeroDelta, false);
            if elapsed > 0xa6 {
                elapsed = 0xa6;
            }
        }
        if elapsed < 10 {
            e.call(SLEEP_IMPORT, &args![10 - elapsed]);
            elapsed = 10;
        }
        let seconds = rounded(f64::from(elapsed) * milliseconds_to_seconds);
        e.set(this, BSTimer::fDelta, f32::from_bits(store_float(seconds)));
    } else {
        let remainder = e.get(this, BSTimer::fClampRemainder);
        let sum = rounded(x87_load32(remainder.to_bits()) + x87_m32(clamp.to_bits()));
        e.set(
            this,
            BSTimer::fClampRemainder,
            f32::from_bits(store_float(sum)),
        );
        let remainder = e.get(this, BSTimer::fClampRemainder);
        // `FISTP qword` truncating; `FILD` of the low word alone (the high
        // word is stored as 0), then `FSUBR`.
        let whole = whole_ticks(remainder);
        let rest =
            rounded(x87_m32(e.get(this, BSTimer::fClampRemainder).to_bits()) - f64::from(whole));
        e.set(
            this,
            BSTimer::fClampRemainder,
            f32::from_bits(store_float(rest)),
        );
        time = e.get(this, BSTimer::iLastTime).wrapping_add(whole);
        let seconds = rounded(x87_load32(clamp.to_bits()) * milliseconds_to_seconds);
        e.set(this, BSTimer::fDelta, f32::from_bits(store_float(seconds)));
    }
    e.set(this, BSTimer::iLastTime, time);
    let delta = e.get(this, BSTimer::fDelta);
    e.set(
        this,
        BSTimer::fDeltaUnmodified,
        f32::from_bits(x87_quiet_bits(delta.to_bits())),
    );
    let multiplier: u32 = e.global(GLOBAL_TIME_MULTIPLIER);
    let scaled = rounded(x87_load32(delta.to_bits()) * x87_m32(multiplier));
    e.set(this, BSTimer::fDelta, f32::from_bits(store_float(scaled)));
}

// Typed from 00aa50a0
/// `BSTimer::Disable` (engine map; `ECX` only): counts the disable counter up (a byte,
/// wrapping); when it was zero, `iLastTime` and `iFirstTime` become `GetTickCount()` minus
/// themselves (saving the times relative to now, which `Enable` turns back).
pub fn bs_timer_disable(e: &mut Engine, this: Ptr<BSTimer>) {
    let counter = e.get(this, BSTimer::cDisableCounter);
    e.set(this, BSTimer::cDisableCounter, counter.wrapping_add(1));
    if counter != 0 {
        return;
    }
    let now = e.call(GET_TICK_COUNT_IMPORT, &args![]).u32();
    let last = now.wrapping_sub(e.get(this, BSTimer::iLastTime));
    e.set(this, BSTimer::iLastTime, last);
    let first = now.wrapping_sub(e.get(this, BSTimer::iFirstTime));
    e.set(this, BSTimer::iFirstTime, first);
}

/// The float `SetGlobalTimeMultiplier` always stores the new value in and `00aa4e40` moves
/// `fGlobalTimeMultiplier` towards (`011ac3a4`; by its use the Xbox PDB static
/// `fGlobalTimeMultiplierTarget`, the address not confirmed by a name), and the float rate
/// of that move (`011ac3ac`).
const GLOBAL_TIME_MULTIPLIER_TARGET: u32 = 0x011a_c3a4;
const GLOBAL_TIME_MULTIPLIER_RATE: u32 = 0x011a_c3ac;
/// `GetTickCount` (KERNEL32 import slot).
const GET_TICK_COUNT_IMPORT: u32 = 0x00fd_f060;
/// `bUseGlobalTimeMultiplierTarget` (Xbox PDB, `+0x1c`; not in the layout above).
const USE_TARGET: u32 = 0x1c;

// Typed from 00aa4db0
/// `BSTimer::SetGlobalTimeMultiplier` (Xbox PDB; `thiscall`, `RET 8`: the float `value`
/// as its bits and a byte `immediate`): the target (`011ac3a4`) becomes `value`. With
/// `bUseGlobalTimeMultiplierTarget` set, `fGlobalTimeMultiplier` follows only when
/// `immediate` is set. Without it, when the multiplier differs from `value` (`FUCOMPP`,
/// unordered counts as different) `fDelta` is divided by the old multiplier, the
/// multiplier becomes `value` and `fDelta` is multiplied by it. Every copy goes through the
/// x87 stack.
pub fn bs_timer_set_global_time_multiplier(
    e: &mut Engine,
    this: Ptr<BSTimer>,
    value: u32,
    immediate: u32,
) {
    e.mem
        .set_u32(GLOBAL_TIME_MULTIPLIER_TARGET, x87_quiet_bits(value));
    if e.mem.u8(this.addr() + USE_TARGET) != 0 {
        if immediate & 0xff != 0 {
            let target = x87_quiet_bits(e.mem.u32(GLOBAL_TIME_MULTIPLIER_TARGET));
            e.mem.set_u32(GLOBAL_TIME_MULTIPLIER, target);
        }
        return;
    }
    let multiplier = x87_load32(e.mem.u32(GLOBAL_TIME_MULTIPLIER));
    if multiplier == x87_load32(value) {
        return;
    }
    let delta = x87_load32(e.get(this, BSTimer::fDelta).to_bits());
    let divided = rounded(delta / x87_m32(e.mem.u32(GLOBAL_TIME_MULTIPLIER)));
    e.set(this, BSTimer::fDelta, f32::from_bits(store_float(divided)));
    e.mem.set_u32(GLOBAL_TIME_MULTIPLIER, x87_quiet_bits(value));
    let delta = x87_load32(e.get(this, BSTimer::fDelta).to_bits());
    let product = rounded(delta * x87_m32(e.mem.u32(GLOBAL_TIME_MULTIPLIER)));
    e.set(this, BSTimer::fDelta, f32::from_bits(store_float(product)));
}

// Typed from 00aa4e40
/// Unnamed in the engine map (unit `bstimer`; no argument): moves
/// `fGlobalTimeMultiplier` towards the target at `011ac3a4` by the rate at `011ac3ac`: below
/// the target it is multiplied by `rate + 1` and capped at the target; above it (ordered)
/// by `1 - rate` and raised back to the target when it falls below. Equal or unordered:
/// unchanged.
pub fn fn_00aa4e40(e: &mut Engine) {
    let target = |e: &Engine| x87_load32(e.mem.u32(GLOBAL_TIME_MULTIPLIER_TARGET));
    let multiplier = |e: &Engine| x87_load32(e.mem.u32(GLOBAL_TIME_MULTIPLIER));
    let rate = x87_load32(e.mem.u32(GLOBAL_TIME_MULTIPLIER_RATE));
    // FLD mult; FLD target; FCOMPP; TEST AH,0x41; JNZ: falls through when target > mult.
    if target(e) > multiplier(e) {
        let factor = rounded(rate + 1.0);
        let grown = rounded(factor * x87_m32(e.mem.u32(GLOBAL_TIME_MULTIPLIER)));
        e.mem.set_u32(GLOBAL_TIME_MULTIPLIER, store_float(grown));
        // TEST AH,5; JP: capped when target < mult.
        if target(e) < multiplier(e) {
            let capped = x87_quiet_bits(e.mem.u32(GLOBAL_TIME_MULTIPLIER_TARGET));
            e.mem.set_u32(GLOBAL_TIME_MULTIPLIER, capped);
        }
        return;
    }
    // TEST AH,5; JP: only target < mult goes on.
    if target(e).partial_cmp(&multiplier(e)) != Some(std::cmp::Ordering::Less) {
        return;
    }
    // FLD rate; FLD1; FSUBRP (DE E1): 1 - rate.
    let factor = rounded(1.0 - rate);
    let shrunk = rounded(factor * x87_m32(e.mem.u32(GLOBAL_TIME_MULTIPLIER)));
    e.mem.set_u32(GLOBAL_TIME_MULTIPLIER, store_float(shrunk));
    // TEST AH,0x41; JNZ: raised to the target when target > mult.
    if target(e) > multiplier(e) {
        let raised = x87_quiet_bits(e.mem.u32(GLOBAL_TIME_MULTIPLIER_TARGET));
        e.mem.set_u32(GLOBAL_TIME_MULTIPLIER, raised);
    }
}

// Typed from 00aa5040
/// `BSTimer::Enable` (Xbox PDB; `ECX` only): with a non-zero disable counter, counts it
/// down; when it reaches zero, `iLastTime` and `iFirstTime` become `GetTickCount()` minus
/// themselves (turning the times saved by `Disable` back into tick values).
pub fn bs_timer_enable(e: &mut Engine, this: Ptr<BSTimer>) {
    let counter = e.get(this, BSTimer::cDisableCounter);
    if counter == 0 {
        return;
    }
    e.set(this, BSTimer::cDisableCounter, counter.wrapping_sub(1));
    if e.get(this, BSTimer::cDisableCounter) != 0 {
        return;
    }
    let now = e.call(GET_TICK_COUNT_IMPORT, &args![]).u32();
    let last = now.wrapping_sub(e.get(this, BSTimer::iLastTime));
    e.set(this, BSTimer::iLastTime, last);
    let first = now.wrapping_sub(e.get(this, BSTimer::iFirstTime));
    e.set(this, BSTimer::iFirstTime, first);
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_50a0, bs_timer_disable(Ptr<BSTimer>)),
        entry!(0x00aa_4ee0, fn_00aa4ee0(Ptr<BSTimer>, u32)),
        entry!(
            0x00aa_4db0,
            bs_timer_set_global_time_multiplier(Ptr<BSTimer>, u32, u32)
        ),
        entry!(0x00aa_4e40, fn_00aa4e40()),
        entry!(0x00aa_5040, bs_timer_enable(Ptr<BSTimer>)),
    ]
}
