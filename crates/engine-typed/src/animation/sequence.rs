//! The controller sequence's per-frame helpers: `NiControllerSequence::ComputeScaledTime` (a
//! sequence's time for the frame, looped into its range) and the step that hands each blend
//! interpolator the sequence's weight, ease and time (`SetInterpsWeightAndTime`).
//!
//! Fields as the code reads them (Xbox PDB): `NiControllerSequence`'s item count (+0xc), items
//! (+0x14, 0x10 bytes each: the blend interpolator +8 and its blend index +0xc), cycle type (+0x24),
//! frequency (+0x28), begin and end key times (+0x2c, +0x30), last time (+0x34), weighted last time
//! (+0x38) and last scaled time (+0x3c). A blend interpolator's flags (+0xc), interpolator count
//! (+0xe), single index (+0xf), items (+0x14, 0x18 bytes each: weight +4, ease spinner +0x10,
//! update time +0x14), single time (+0x20) and its three sums (+0x24, +0x28, +0x2c).

use crate::crt;
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::typed_call;
use engine_core::x87::x87_quiet_bits;
use engine_core::Engine;

const ITEM_COUNT: u32 = 0xc;
const ITEMS: u32 = 0x14;
const ITEM_SIZE: u32 = 0x10;
const ITEM_BLEND: u32 = 0x8;
const ITEM_BLEND_INDEX: u32 = 0xc;
const CYCLE_TYPE: u32 = 0x24;
const FREQUENCY: u32 = 0x28;
const BEGIN: u32 = 0x2c;
const END: u32 = 0x30;
const LAST_TIME: u32 = 0x34;
const WEIGHTED_LAST_TIME: u32 = 0x38;
const LAST_SCALED_TIME: u32 = 0x3c;
/// The blend interpolator's fields.
const BLEND_FLAGS: u32 = 0xc;
const BLEND_COUNT: u32 = 0xe;
const BLEND_SINGLE_INDEX: u32 = 0xf;
const BLEND_ITEMS: u32 = 0x14;
const BLEND_ITEM_SIZE: u32 = 0x18;
const BLEND_SINGLE_TIME: u32 = 0x20;
const BLEND_SUMS: u32 = 0x24;
/// `-FLT_MAX`: the unset last time (the `double` at `010241b0`) and the sums' invalid value (the
/// float at `01015f5c`, read where it is).
const UNSET: f32 = f32::MIN;
const INVALID_SUM: u32 = 0x0101_5f5c;

// Typed from 00a30970
/// `NiControllerSequence::ComputeScaledTime` (`thiscall(this, time, update)`, `RET 8`, the result
/// in ST0): the elapsed time (`time` minus the last time; `time` itself, with the weighted last time
/// taken as 0, when the last time is unset) times the frequency plus the weighted last time. A loop
/// (cycle type 0) wraps it into [begin, end]: a zero range gives begin, a range equal to the time
/// past begin gives end, otherwise `_CIfmod` of the time past begin by the range plus begin (the
/// range added back when that is below begin). Every cycle type then clamps it into [begin, end].
/// With `update`, the weighted last time, the last time and the last scaled time are stored. At the
/// running thread's precision, each float store rounded as the exe's.
pub fn compute_scaled_time(e: &mut Engine, this: Ptr, time: f32, update: bool) -> f32 {
    if float_precision() {
        compute_scaled_time_in::<f32>(e, this, time, update)
    } else {
        compute_scaled_time_in::<f64>(e, this, time, update)
    }
}

fn compute_scaled_time_in<R: Real>(e: &mut Engine, this: Ptr, time: f32, update: bool) -> f32 {
    let at = |offset: u32| this.addr().wrapping_add(offset);
    let ld = |e: &Engine, offset: u32| R::load(e.mem.u32(at(offset)));
    let mut weighted = x87_quiet_bits(e.mem.u32(at(WEIGHTED_LAST_TIME)));
    let time_bits = x87_quiet_bits(time.to_bits());
    let time_value = R::load(time_bits);
    let last = e.mem.u32(at(LAST_TIME));
    let elapsed = if f32::from_bits(last) == UNSET {
        weighted = 0;
        time_value
    } else {
        time_value - R::load(last)
    };
    let elapsed = R::load(elapsed.store());
    let scaled = R::load((ld(e, FREQUENCY) * elapsed + R::load(weighted)).store());
    let begin = ld(e, BEGIN);
    let mut candidate = scaled;
    if e.mem.u32(at(CYCLE_TYPE)) == 0 {
        let range = R::load((ld(e, END) - begin).store());
        if range == R::ZERO {
            candidate = begin;
        } else {
            let shifted = R::load((scaled - begin).store());
            candidate = if range == shifted {
                ld(e, END)
            } else {
                let remainder: f64 = typed_call!(
                    crt::FAMILY,
                    0x00ec_913a,
                    crt::math::ci_fmod(e, shifted.wide(), range.wide())
                );
                let remainder = R::load(to_float(remainder).to_bits());
                R::load((remainder + begin).store())
            };
            if ld(e, BEGIN) > candidate {
                candidate = R::load((range + candidate).store());
            }
        }
    }
    let result = if ld(e, END) < candidate {
        ld(e, END)
    } else if ld(e, BEGIN) > candidate {
        ld(e, BEGIN)
    } else {
        candidate
    };
    let stored = x87_quiet_bits(result.store());
    if update {
        e.mem
            .set_u32(at(WEIGHTED_LAST_TIME), x87_quiet_bits(scaled.store()));
        e.mem.set_u32(at(LAST_TIME), time_bits);
        e.mem.set_u32(at(LAST_SCALED_TIME), stored);
    }
    f32::from_bits(stored)
}

// Typed from 00a32290
/// `NiControllerSequence::SetInterpsWeightAndTime` (`thiscall(this, weight, ease, time)`, `RET
/// 0xc`): each item with a blend interpolator gets the three floats (stored quiet): with one
/// interpolator whose single index is the item's, the time as its single time; otherwise the time,
/// the weight and the ease into its item for that index (+0x14, +4, +0x10), its flags' bit 2 set
/// (the weights to compute again) and its three sums made invalid.
pub fn set_interps_weight_and_time(e: &mut Engine, this: Ptr, weight: f32, ease: f32, time: f32) {
    let at = this.addr();
    let weight = x87_quiet_bits(weight.to_bits());
    let ease = x87_quiet_bits(ease.to_bits());
    let time = x87_quiet_bits(time.to_bits());
    let mut index = 0u32;
    while index < e.mem.u32(at.wrapping_add(ITEM_COUNT)) {
        let item = e
            .mem
            .u32(at.wrapping_add(ITEMS))
            .wrapping_add(index.wrapping_mul(ITEM_SIZE));
        index += 1;
        let blend = e.mem.u32(item.wrapping_add(ITEM_BLEND));
        if blend == 0 {
            continue;
        }
        let blend_index = e.mem.u8(item.wrapping_add(ITEM_BLEND_INDEX));
        if e.mem.u8(blend.wrapping_add(BLEND_COUNT)) == 1
            && blend_index == e.mem.u8(blend.wrapping_add(BLEND_SINGLE_INDEX))
        {
            e.mem.set_u32(blend.wrapping_add(BLEND_SINGLE_TIME), time);
            continue;
        }
        let element = u32::from(blend_index).wrapping_mul(BLEND_ITEM_SIZE);
        let slot = |e: &Engine, field: u32| {
            e.mem
                .u32(blend.wrapping_add(BLEND_ITEMS))
                .wrapping_add(element)
                .wrapping_add(field)
        };
        let s = slot(e, 0x14);
        e.mem.set_u32(s, time);
        let s = slot(e, 4);
        e.mem.set_u32(s, weight);
        let s = slot(e, 0x10);
        e.mem.set_u32(s, ease);
        let flags = e.mem.u8(blend.wrapping_add(BLEND_FLAGS));
        e.mem.set_u8(blend.wrapping_add(BLEND_FLAGS), flags | 4);
        let invalid = x87_quiet_bits(e.mem.u32(INVALID_SUM));
        for k in 0..3u32 {
            e.mem
                .set_u32(blend.wrapping_add(BLEND_SUMS + 4 * k), invalid);
        }
    }
}
