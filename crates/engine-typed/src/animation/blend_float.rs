//! The float blend: `NiBlendFloatInterpolator::Update` (the face morphs', materials' and alphas'
//! blended floats each frame) with its single-value store and its weighted blend of several, the
//! class's `GetRTTI`, and `NiBlendInterpolator::GetHighestWeightedIndex`.
//!
//! Fields as the code reads them (Xbox PDB): `NiBlendInterpolator`'s last time (+8), flags (+0xc,
//! bit 0 manager controlled), array size (+0xd), interpolator count (+0xe), single index (+0xf),
//! items (+0x14, 0x18 bytes each: the interpolator +0, the normalized weight +8, the update time
//! +0x14), single interpolator (+0x18) and single time (+0x20); `NiBlendFloatInterpolator`'s value
//! (+0x30).

use super::FAMILY;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

const LAST_TIME: u32 = 0x8;
const FLAGS: u32 = 0xc;
const MANAGER_CONTROLLED: u8 = 1;
const ARRAY_SIZE: u32 = 0xd;
const INTERP_COUNT: u32 = 0xe;
const SINGLE_INDEX: u32 = 0xf;
const INTERP_ARRAY: u32 = 0x14;
const SINGLE_INTERPOLATOR: u32 = 0x18;
const SINGLE_TIME: u32 = 0x20;
const FLOAT_VALUE: u32 = 0x30;
const ITEM_SIZE: u32 = 0x18;
const ITEM_NORMALIZED_WEIGHT: u32 = 0x8;
const ITEM_UPDATE_TIME: u32 = 0x14;
/// The invalid time (`0109696c`, `-FLT_MAX`) and `NiInterpolator::INVALID_FLOAT` (`0109a918`,
/// `-FLT_MAX`), the value without one.
const INVALID_TIME: f32 = f32::MIN;
const INVALID_FLOAT: u32 = 0xff7f_ffff;
/// The class's `NiRTTI` record.
const RTTI: u32 = 0x011f_3e58;
/// `NiBlendInterpolator::ComputeNormalizedWeights` (`00a37260`): kNVSE hooks it, so by address.
const COMPUTE_NORMALIZED_WEIGHTS: u32 = 0x00a3_7260;
/// An interpolator's float `Update` (slot +0x9c, `(time, object, &value)`, a byte).
const SLOT_FLOAT_UPDATE: u32 = 0x9c;

// Typed from 00a40810
/// `NiBlendFloatInterpolator::Update` (`thiscall(this, time, object, &value)`, `RET 0xc`): with one
/// interpolator [`store_single_value`], with more the weights normalized (by address) then
/// [`blend_values`], with none false; the last time becomes `time` (stored quiet).
pub fn update(e: &mut Engine, this: Ptr, time: f32, object: Ptr, out: Ptr) -> bool {
    let at = this.addr();
    let count = e.mem.u8(at.wrapping_add(INTERP_COUNT));
    let time_bits = x87_quiet_bits(time.to_bits());
    let time = f32::from_bits(time_bits);
    let result = if count == 1 {
        typed_call!(
            FAMILY,
            0x00a4_0640,
            store_single_value(e, this, time, object, out)
        )
    } else if count > 0 {
        e.call(COMPUTE_NORMALIZED_WEIGHTS, &args![at]);
        typed_call!(
            FAMILY,
            0x00a4_06c0,
            blend_values(e, this, time, object, out)
        )
    } else {
        false
    };
    e.mem.set_u32(at.wrapping_add(LAST_TIME), time_bits);
    result
}

// Typed from 00a40640
/// `NiBlendFloatInterpolator::StoreSingleValue` (`thiscall(this, time, object, &value)`): the
/// single interpolator's float at `time` (the single time when manager controlled). At the invalid
/// time false, nothing written. Otherwise its float `Update` (slot +0x9c) writes the value; when it
/// gives one, `*out` is that value and the answer true, else the value and `*out` become the
/// invalid float and the answer false.
pub fn store_single_value(e: &mut Engine, this: Ptr, time: f32, object: Ptr, out: Ptr) -> bool {
    let at = this.addr();
    let mut time_bits = time.to_bits();
    if e.mem.u8(at.wrapping_add(FLAGS)) & MANAGER_CONTROLLED != 0 {
        time_bits = e.mem.u32(at.wrapping_add(SINGLE_TIME));
    }
    if f32::from_bits(time_bits) == INVALID_TIME {
        return false;
    }
    let single = e.mem.u32(at.wrapping_add(SINGLE_INTERPOLATOR));
    let value = at.wrapping_add(FLOAT_VALUE);
    let gave = e
        .vcall(
            single,
            SLOT_FLOAT_UPDATE,
            &args![x87_quiet_bits(time_bits), object, value],
        )
        .bool();
    if gave {
        let v = x87_quiet_bits(e.mem.u32(value));
        e.mem.set_u32(out.addr(), v);
        return true;
    }
    e.mem.set_u32(value, INVALID_FLOAT);
    e.mem.set_u32(out.addr(), INVALID_FLOAT);
    false
}

// Typed from 00a406c0
/// `NiBlendFloatInterpolator::BlendValues` (`thiscall(this, time, object, &value)`): the weighted
/// sum of the items' floats over the weight total (starting at 1). Each item with an interpolator
/// and a normalized weight above 0 gives its float at `time` (its update time when manager
/// controlled) through its float `Update`; its weight times the float is added to the value. At the
/// invalid time, or without a float, its weight comes off the total instead. The value is divided
/// by the total; with at least one float it is `*out` and the answer true, else the value and
/// `*out` are the invalid float and the answer false. At the running thread's precision, each float
/// store rounded as the exe's.
pub fn blend_values(e: &mut Engine, this: Ptr, time: f32, object: Ptr, out: Ptr) -> bool {
    if float_precision() {
        blend_values_in::<f32>(e, this, time, object, out)
    } else {
        blend_values_in::<f64>(e, this, time, object, out)
    }
}

fn blend_values_in<R: Real>(e: &mut Engine, this: Ptr, time: f32, object: Ptr, out: Ptr) -> bool {
    let at = |offset: u32| this.addr().wrapping_add(offset);
    e.mem.set_u32(at(FLOAT_VALUE), 0);
    let mut valid = false;
    let mut total = R::ONE.store();
    e.with_stack(4, |e, value| {
        let mut index = 0u32;
        while index < u32::from(e.mem.u8(at(ARRAY_SIZE))) {
            let offset = index * ITEM_SIZE;
            index += 1;
            let item = e.mem.u32(at(INTERP_ARRAY)).wrapping_add(offset);
            let interpolator = e.mem.u32(item);
            if interpolator == 0 {
                continue;
            }
            let weight = e.mem.u32(item.wrapping_add(ITEM_NORMALIZED_WEIGHT));
            // Above 0 (a NaN is not): the exe's second test of the weight against 0 then never holds.
            if f32::from_bits(weight).partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
                continue;
            }
            let mut time_bits = x87_quiet_bits(time.to_bits());
            if e.mem.u8(at(FLAGS)) & MANAGER_CONTROLLED != 0 {
                time_bits = x87_quiet_bits(e.mem.u32(item.wrapping_add(ITEM_UPDATE_TIME)));
            }
            if f32::from_bits(time_bits) == INVALID_TIME {
                total = (R::load(total) - R::load(weight)).store();
                continue;
            }
            let gave = e
                .vcall(
                    interpolator,
                    SLOT_FLOAT_UPDATE,
                    &args![time_bits, object, value],
                )
                .bool();
            // The item again through the array pointer, read again.
            let item = e.mem.u32(at(INTERP_ARRAY)).wrapping_add(offset);
            let weight = R::load(e.mem.u32(item.wrapping_add(ITEM_NORMALIZED_WEIGHT)));
            if gave {
                valid = true;
                let sum =
                    weight * R::load(e.mem.u32(value.addr())) + R::load(e.mem.u32(at(FLOAT_VALUE)));
                e.mem.set_u32(at(FLOAT_VALUE), sum.store());
            } else {
                total = (R::load(total) - weight).store();
            }
        }
    });
    let quotient = x87_quiet_bits((R::load(e.mem.u32(at(FLOAT_VALUE))) / R::load(total)).store());
    e.mem.set_u32(at(FLOAT_VALUE), quotient);
    if !valid {
        e.mem.set_u32(out.addr(), INVALID_FLOAT);
        e.mem.set_u32(at(FLOAT_VALUE), INVALID_FLOAT);
        return false;
    }
    e.mem.set_u32(out.addr(), quotient);
    true
}

// Typed from 00a405e0
/// `NiBlendFloatInterpolator::GetRTTI`: the class's `NiRTTI` record.
pub fn rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(RTTI)
}

// Typed from 00a368f0
/// `NiBlendInterpolator::GetHighestWeightedIndex` (`thiscall(this)`, a byte): with one interpolator
/// the single index; otherwise the first item whose normalized weight is the highest above 0 (0xff
/// when none is).
pub fn highest_weighted_index(e: &mut Engine, this: Ptr) -> u8 {
    let at = this.addr();
    if e.mem.u8(at.wrapping_add(INTERP_COUNT)) == 1 {
        return e.mem.u8(at.wrapping_add(SINGLE_INDEX));
    }
    let size = e.mem.u8(at.wrapping_add(ARRAY_SIZE));
    let items = e.mem.u32(at.wrapping_add(INTERP_ARRAY));
    let mut highest = 0.0f32;
    let mut index = 0xffu8;
    for i in 0..size {
        let weight = f32::from_bits(
            e.mem
                .u32(items.wrapping_add(u32::from(i) * ITEM_SIZE + ITEM_NORMALIZED_WEIGHT)),
        );
        if highest < weight {
            highest = weight;
            index = i;
        }
    }
    index
}
