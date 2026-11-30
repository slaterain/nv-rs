//! The point and float controllers of materials and their interpolators (the Xbox PDB's
//! `NiMaterialColorController`, `NiAlphaController`, `NiPoint3Interpolator` and
//! `NiBlendPoint3Interpolator` source units): a material's specular or emissive color and its alpha
//! moved by their animation each frame, the colors from position keys or a blend of several
//! interpolators. The controllers call their interpolator's update directly when its slot holds one
//! of this family's (or the float interpolators'), else through the vtable. Native maths at the
//! running thread's precision ([`Real`]) in the blend; the rest copies and compares.
//!
//! Fields as the code reads them (Xbox PDB): a time controller's flags byte (+8: bit 5 forces the
//! update), scaled time (+0x28), target (+0x2c) and interpolator (+0x34); the material color
//! controller's color selector (+0x38, bits 0-2: 2 specular, 3 emissive); a material's specular
//! (+0x1c), emissive (+0x28), alpha (+0x3c) and revision (+0x44); `NiPoint3Interpolator`'s last time
//! (+8), point (+0xc), data (+0x18: count +8, keys +0xc, type +0x10, key size +0x14) and last index
//! (+0x1c); `NiBlendPoint3Interpolator`'s flags (+0xc, bit 0 manager controlled), array size
//! (+0xd), interpolator count (+0xe), items (+0x14, 0x18 bytes each: interpolator, normalized
//! weight +8, update time +0x14), single interpolator (+0x18), single time (+0x20), point (+0x30)
//! and "has a value" byte (+0x3c).

use super::{blend_float, controllers, interp, FAMILY};
use crate::anim_keys::{self, pos_keys};
use crate::native::{float_precision, Real};
use crate::slot_target;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// A time controller's fields.
const FLAGS: u32 = 8;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
/// The material color controller's color selector.
const COLOR_SELECTOR: u32 = 0x38;
/// A material's fields.
const SPECULAR: u32 = 0x1c;
const EMISSIVE: u32 = 0x28;
const ALPHA: u32 = 0x3c;
const REVISION: u32 = 0x44;
/// The time a forced update takes (`01096324`, `-FLT_MAX`): read where it is.
const FORCED_TIME: u32 = 0x0109_6324;
/// The invalid point (`011a9424`, three floats the start-up writes) and the zero point a blend
/// starts from (`011f426c`): read where they are.
const NO_POINT: u32 = 0x011a_9424;
const BLEND_START: u32 = 0x011f_426c;
/// The "no value" time (`0109696c`, `-FLT_MAX`).
const NO_TIME: f32 = f32::MIN;
/// `NiBlendInterpolator::ComputeNormalizedWeights` (`00a37260`): kNVSE hooks it (`overridable.tsv`),
/// so by address.
const COMPUTE_NORMALIZED_WEIGHTS: u32 = 0x00a3_7260;
/// An interpolator's slots: the "update even at an unchanged time" test (+0xd4), its point update
/// (+0x94, `(time, target, &point)`) and its float update (+0x9c, `(time, target, &value)`).
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;
const SLOT_POINT3_UPDATE: u32 = 0x94;
const SLOT_FLOAT_UPDATE: u32 = 0x9c;

/// The word at `at`.
#[inline(always)]
fn word(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

/// Copies the three words of a point.
fn copy_point(e: &mut Engine, dest: u32, source: u32) {
    for lane in 0..3u32 {
        let value = word(e, source.wrapping_add(4 * lane));
        e.mem.set_u32(dest.wrapping_add(4 * lane), value);
    }
}

/// Whether the point at `point` is the invalid point, lane by lane (a NaN never equals).
fn is_no_point(e: &Engine, point: u32) -> bool {
    (0..3u32).all(|lane| {
        let value = f32::from_bits(word(e, point.wrapping_add(4 * lane)));
        value == f32::from_bits(word(e, NO_POINT.wrapping_add(4 * lane)))
    })
}

/// An interpolator's point update (slot +0x94): this family's point or blend point interpolator
/// directly when the slot holds it, any other through the vtable.
fn point3_slot(e: &mut Engine, interpolator: u32, time: u32, target: u32, out: u32) -> bool {
    let (this, out_ptr, t) = (Ptr::new(interpolator), Ptr::new(out), f32::from_bits(time));
    match slot_target(e, interpolator, SLOT_POINT3_UPDATE) {
        0x00a4_9870 => typed_call!(
            FAMILY,
            0x00a4_9870,
            point3_update(e, this, t, target, out_ptr)
        ),
        0x00a5_5e00 => typed_call!(
            FAMILY,
            0x00a5_5e00,
            blend_point3_update(e, this, t, target, out_ptr)
        ),
        _ => e
            .vcall(interpolator, SLOT_POINT3_UPDATE, &args![time, target, out])
            .bool(),
    }
}

/// An interpolator's float update (slot +0x9c): the float or blend float interpolator directly when
/// the slot holds it, any other through the vtable.
pub(crate) fn float_slot(
    e: &mut Engine,
    interpolator: u32,
    time: u32,
    target: u32,
    out: u32,
) -> bool {
    let (this, out_ptr, t) = (Ptr::new(interpolator), Ptr::new(out), f32::from_bits(time));
    match slot_target(e, interpolator, SLOT_FLOAT_UPDATE) {
        0x00a3_c6d0 => typed_call!(
            FAMILY,
            0x00a3_c6d0,
            interp::float_update(e, this, t, target, out_ptr)
        ),
        0x00a4_0810 => typed_call!(
            FAMILY,
            0x00a4_0810,
            blend_float::update(e, this, t, Ptr::new(target), out_ptr)
        ),
        _ => e
            .vcall(interpolator, SLOT_FLOAT_UPDATE, &args![time, target, out])
            .bool(),
    }
}

/// The start the material and alpha controllers share: a forced update takes the forced time as
/// its scaled time; otherwise, when `DontDoUpdate` skips the update's time, it goes on only with an
/// interpolator whose slot +0xd4 answers true. The interpolator to update, or `None` to stop.
pub(super) fn controller_start(e: &mut Engine, this: Ptr, update: Ptr) -> Option<u32> {
    let t = this.addr();
    if e.mem.u8(t.wrapping_add(FLAGS)) & 0x20 != 0 {
        let forced = x87_quiet_bits(word(e, FORCED_TIME));
        e.mem.set_u32(t.wrapping_add(SCALED_TIME), forced);
    } else {
        let time = f32::from_bits(x87_quiet_bits(word(e, update.addr())));
        if typed_call!(
            FAMILY,
            0x00a3_6250,
            controllers::dont_do_update(e, this, time)
        ) {
            let interpolator = word(e, t.wrapping_add(INTERPOLATOR));
            if interpolator == 0 || !e.vcall(interpolator, SLOT_ALWAYS_UPDATE, &[]).bool() {
                return None;
            }
        }
    }
    let interpolator = word(e, t.wrapping_add(INTERPOLATOR));
    (interpolator != 0).then_some(interpolator)
}

// Typed from 00a4b580
/// `NiMaterialColorController::Update` (Xbox PDB; `thiscall(this, update data)`, `RET 4`): the
/// shared start (forced time, `DontDoUpdate`, the interpolator's +0xd4), then the interpolator's
/// point update (slot +0x94) with the scaled time, the target and a local color; when it gives one,
/// each channel is clamped to 0..1 (a NaN and -0 kept) and, for the specular (2) or emissive (3)
/// color, the material's revision goes up and the color is stored. The other selectors store
/// nothing.
pub fn material_color_update(e: &mut Engine, this: Ptr, update: Ptr) {
    let t = this.addr();
    let Some(interpolator) = controller_start(e, this, update) else {
        return;
    };
    let color = e.with_stack(0xc, |e, out| {
        let time = x87_quiet_bits(word(e, t.wrapping_add(SCALED_TIME)));
        let target = word(e, t.wrapping_add(TARGET));
        let given = point3_slot(e, interpolator, time, target, out.addr());
        given.then(|| {
            [0u32, 4, 8].map(|lane| x87_quiet_bits(word(e, out.addr().wrapping_add(lane))))
        })
    });
    let Some(color) = color else {
        return;
    };
    let target = word(e, t.wrapping_add(TARGET));
    let at = match e.mem.u16(t.wrapping_add(COLOR_SELECTOR)) & 7 {
        2 => SPECULAR,
        3 => EMISSIVE,
        _ => return,
    };
    let revision = word(e, target.wrapping_add(REVISION)).wrapping_add(1);
    e.mem.set_u32(target.wrapping_add(REVISION), revision);
    for (lane, bits) in (0u32..).zip(color) {
        let clamped = f32::from_bits(bits).clamp(0.0, 1.0).to_bits();
        e.mem.set_u32(target.wrapping_add(at + 4 * lane), clamped);
    }
}

// Typed from 00a56a00
/// `NiAlphaController::Update` (Xbox PDB; `thiscall(this, update data)`, `RET 4`): the shared start,
/// then the interpolator's float update (slot +0x9c) with the scaled time, the target and the
/// argument's own stack word (holding the update data's address) as the value; when it gives one,
/// the material's revision goes up and its alpha takes the value (moved through the x87).
pub fn alpha_update(e: &mut Engine, this: Ptr, update: Ptr) {
    let t = this.addr();
    let Some(interpolator) = controller_start(e, this, update) else {
        return;
    };
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, update.addr());
        let time = x87_quiet_bits(word(e, t.wrapping_add(SCALED_TIME)));
        let target = word(e, t.wrapping_add(TARGET));
        if float_slot(e, interpolator, time, target, slot) {
            let target = word(e, t.wrapping_add(TARGET));
            let revision = word(e, target.wrapping_add(REVISION)).wrapping_add(1);
            e.mem.set_u32(target.wrapping_add(REVISION), revision);
            let value = x87_quiet_bits(word(e, slot));
            e.mem.set_u32(target.wrapping_add(ALPHA), value);
        }
    });
}

/// `NiPoint3Interpolator`'s fields.
const POINT_LAST_TIME: u32 = 8;
const POINT_VALUE: u32 = 0xc;
const POINT_DATA: u32 = 0x18;
const POINT_LAST_INDEX: u32 = 0x1c;

// Typed from 00a49870
/// `NiPoint3Interpolator::Update` (Xbox PDB; `thiscall(this, time, target, &point)`, `RET 0xc`; the
/// target is not read): at the last time the kept point is copied out and the answer is whether it
/// is a value (not the invalid point). Otherwise, with data holding keys, `NiPosKey::GenInterp`
/// (from the last index, which it updates) gives the kept point; then the invalid point answers
/// false, any other is copied out and the time (moved through the x87) kept.
pub fn point3_update(e: &mut Engine, this: Ptr, time: f32, _target: u32, out: Ptr) -> bool {
    let t = this.addr();
    let point = t.wrapping_add(POINT_VALUE);
    let time_bits = x87_quiet_bits(time.to_bits());
    if time == f32::from_bits(word(e, t.wrapping_add(POINT_LAST_TIME))) {
        copy_point(e, out.addr(), point);
        return !is_no_point(e, point);
    }
    let data = word(e, t.wrapping_add(POINT_DATA));
    if data != 0 {
        let count = word(e, data.wrapping_add(8));
        let size = e.mem.u8(data.wrapping_add(0x14));
        let key_type = word(e, data.wrapping_add(0x10));
        let keys = Ptr::new(word(e, data.wrapping_add(0xc)));
        if count != 0 {
            e.with_stack(0xc, |e, result| {
                let last = Ptr::new(t.wrapping_add(POINT_LAST_INDEX));
                let time = f32::from_bits(time_bits);
                let at = typed_call!(
                    anim_keys::FAMILY,
                    0x00a2_7490,
                    pos_keys::gen_interp(e, result, time, keys, key_type, count, last, size)
                );
                copy_point(e, point, at.addr());
            });
        }
    }
    if is_no_point(e, point) {
        return false;
    }
    copy_point(e, out.addr(), point);
    e.mem.set_u32(t.wrapping_add(POINT_LAST_TIME), time_bits);
    true
}

/// `NiBlendPoint3Interpolator`'s fields.
const BLEND_LAST_TIME: u32 = 8;
const BLEND_FLAGS: u32 = 0xc;
const ARRAY_SIZE: u32 = 0xd;
const INTERP_COUNT: u32 = 0xe;
const ITEMS: u32 = 0x14;
const SINGLE_INTERPOLATOR: u32 = 0x18;
const SINGLE_TIME: u32 = 0x20;
const BLEND_POINT: u32 = 0x30;
const HAS_VALUE: u32 = 0x3c;
/// An item's size and fields.
const ITEM_SIZE: u32 = 0x18;
const ITEM_WEIGHT: u32 = 8;
const ITEM_TIME: u32 = 0x14;
/// The manager-controlled flag.
const MANAGER_CONTROLLED: u8 = 1;

// Typed from 00a55b90
/// `NiBlendPoint3Interpolator::StoreSingleValue` (Xbox PDB; `thiscall(this, time, target,
/// &point)`): the time is the single time when manager controlled; the "no value" time answers false
/// at once. Otherwise the single interpolator's point update (slot +0x94) fills the blend's point,
/// which is copied out (true); when it gives nothing the point becomes the invalid point, copied out
/// (false).
pub fn blend_point3_store_single(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    target: u32,
    out: Ptr,
) -> bool {
    let t = this.addr();
    let mut time_bits = time.to_bits();
    if e.mem.u8(t.wrapping_add(BLEND_FLAGS)) & MANAGER_CONTROLLED != 0 {
        time_bits = word(e, t.wrapping_add(SINGLE_TIME));
    }
    if f32::from_bits(time_bits) == NO_TIME {
        return false;
    }
    let single = word(e, t.wrapping_add(SINGLE_INTERPOLATOR));
    let point = t.wrapping_add(BLEND_POINT);
    if point3_slot(e, single, x87_quiet_bits(time_bits), target, point) {
        copy_point(e, out.addr(), point);
        return true;
    }
    copy_point(e, point, NO_POINT);
    copy_point(e, out.addr(), point);
    false
}

/// The blend of several at precision `R` (see [`blend_point3_blend_values`]).
fn blend_point3<R: Real>(e: &mut Engine, this: Ptr, time: f32, target: u32, out: Ptr) -> bool {
    let t = this.addr();
    let at = |offset: u32| t.wrapping_add(offset);
    let ld = |e: &Engine, address: u32| R::load(word(e, address));
    let mut total = R::ONE;
    e.mem.set_u8(at(HAS_VALUE), 0);
    copy_point(e, at(BLEND_POINT), BLEND_START);
    let time_bits = x87_quiet_bits(time.to_bits());
    if e.mem.u8(at(ARRAY_SIZE)) != 0 {
        e.with_stack(0xc, |e, sample| {
            let s = sample.addr();
            let mut index = 0u8;
            loop {
                let offset = u32::from(index) * ITEM_SIZE;
                let item = word(e, at(ITEMS)).wrapping_add(offset);
                let interpolator = word(e, item);
                if interpolator != 0
                    && f32::from_bits(word(e, item.wrapping_add(ITEM_WEIGHT))) > 0.0
                {
                    let mut item_time = time_bits;
                    if e.mem.u8(at(BLEND_FLAGS)) & MANAGER_CONTROLLED != 0 {
                        item_time = x87_quiet_bits(word(e, item.wrapping_add(ITEM_TIME)));
                    }
                    let given = f32::from_bits(item_time) != NO_TIME
                        && point3_slot(e, interpolator, item_time, target, s);
                    let item = word(e, at(ITEMS)).wrapping_add(offset);
                    let weight = ld(e, item.wrapping_add(ITEM_WEIGHT));
                    if given {
                        let lane = |e: &Engine, i: u32| ld(e, s.wrapping_add(4 * i));
                        let parts = [0u32, 1, 2].map(|i| (lane(e, i) * weight).store());
                        for (i, part) in (0u32..).zip(parts) {
                            let field = at(BLEND_POINT + 4 * i);
                            let sum = ld(e, field) + R::load(part);
                            e.mem.set_u32(field, sum.store());
                        }
                        e.mem.set_u8(at(HAS_VALUE), 1);
                    } else {
                        total = R::load((total - weight).store());
                    }
                }
                index = index.wrapping_add(1);
                if index >= e.mem.u8(at(ARRAY_SIZE)) {
                    break;
                }
            }
        });
    }
    if e.mem.u8(at(HAS_VALUE)) == 0 {
        copy_point(e, at(BLEND_POINT), NO_POINT);
        copy_point(e, out.addr(), at(BLEND_POINT));
        return false;
    }
    let inverse = R::load((R::ONE / total).store());
    for i in 0..3u32 {
        let field = at(BLEND_POINT + 4 * i);
        let scaled = ld(e, field) * inverse;
        e.mem.set_u32(field, scaled.store());
    }
    copy_point(e, out.addr(), at(BLEND_POINT));
    true
}

// Typed from 00a55c30
/// `NiBlendPoint3Interpolator::BlendValues` (Xbox PDB; `thiscall(this, time, target, &point)`): the
/// blend's point starts at the zero point; each item with an interpolator and a weight above 0
/// (NaN not) whose time (its own when manager controlled) is not the "no value" time and whose
/// interpolator gives a point (slot +0x94, into a local) adds weight times that point, each product
/// and sum stored as a float; any other takes its weight off the total (1). With any point added,
/// the point is scaled by `1 / total` (stored) and copied out (true); without, it becomes the
/// invalid point, copied out (false). At the running thread's precision.
pub fn blend_point3_blend_values(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    target: u32,
    out: Ptr,
) -> bool {
    if float_precision() {
        blend_point3::<f32>(e, this, time, target, out)
    } else {
        blend_point3::<f64>(e, this, time, target, out)
    }
}

// Typed from 00a55e00
/// `NiBlendPoint3Interpolator::Update` (Xbox PDB; `thiscall(this, time, target, &point)`, `RET
/// 0xc`): with one interpolator [`blend_point3_store_single`], with more `ComputeNormalizedWeights`
/// (by address) then [`blend_point3_blend_values`], with none nothing (false); the time (moved
/// through the x87) becomes the last time in every case.
pub fn blend_point3_update(e: &mut Engine, this: Ptr, time: f32, target: u32, out: Ptr) -> bool {
    let t = this.addr();
    let count = e.mem.u8(t.wrapping_add(INTERP_COUNT));
    let time_bits = x87_quiet_bits(time.to_bits());
    let quiet = f32::from_bits(time_bits);
    let answer = if count == 1 {
        typed_call!(
            FAMILY,
            0x00a5_5b90,
            blend_point3_store_single(e, this, quiet, target, out)
        )
    } else if count > 0 {
        e.call(COMPUTE_NORMALIZED_WEIGHTS, &args![this]);
        typed_call!(
            FAMILY,
            0x00a5_5c30,
            blend_point3_blend_values(e, this, quiet, target, out)
        )
    } else {
        false
    };
    e.mem.set_u32(t.wrapping_add(BLEND_LAST_TIME), time_bits);
    answer
}
