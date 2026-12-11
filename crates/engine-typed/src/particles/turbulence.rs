//! `NiPSysTurbulenceFieldModifier`'s functions: its deleting destructor and RTTI, equality, the two
//! update steps without attenuation (one on a field object, one without), `Update` itself, the
//! clone, the stream load and the viewer strings.
//!
//! **Floats.** Over [`Real`] at the running thread's precision (ADR-0014): the exe keeps products
//! and sums in x87 registers between float stores; the square roots go through the exe's helper
//! (`00ec6040`) as the translation does.

// NaN-aware as the exe: a negated comparison takes its branch when the operands are unordered too.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::shared::{field_in_system_space, push_viewer_string, stream_read};
use super::FAMILY;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysFieldModifier`'s fields as the PC code reads them: the target (+0x10), the field object
/// (+0x18), the magnitude (+0x1c), the attenuation (+0x20), the use-max-distance flag (+0x24), the
/// maximum distance (+0x28) and its square (+0x2c); this class's frequency (+0x30), its update
/// interval (+0x34) and the last update time (+0x38).
const FIELD_OBJECT: u32 = 0x18;
const MAGNITUDE: u32 = 0x1c;
const ATTENUATION: u32 = 0x20;
const USE_MAX_DISTANCE: u32 = 0x24;
const MAX_DISTANCE: u32 = 0x28;
const MAX_DISTANCE_SQUARED: u32 = 0x2c;
const FREQUENCY: u32 = 0x30;
const FREQUENCY_UPDATE_TIME: u32 = 0x34;
const LAST_UPDATE_TIME: u32 = 0x38;
/// `NiPSysData`: vertices (+0x20), active count (u16 +0x50) and particle infos (+0x70, 0x1c each,
/// the velocity first).
const DATA_VERTICES: u32 = 0x20;
const DATA_ACTIVE: u32 = 0x50;
const DATA_INFO: u32 = 0x70;
/// A particle's info size and the velocity's offset.
const INFO_SIZE: u32 = 0x1c;
/// The class's vtable and its `NiRTTI` record.
const VTABLE: u32 = 0x010b_e774;
const RTTI: u32 = 0x0120_2698;
/// The Ni allocation (`00aa13e0`), the field modifier's constructor (`00c31ff0`), member copy
/// (`00c32020`), `IsEqual` (`00c32060`), `LoadBinary` (`00c32120`) and `GetViewerStrings`
/// (`00c322b0`).
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const FIELD_CONSTRUCTOR: u32 = 0x00c3_1ff0;
const FIELD_COPY_MEMBERS: u32 = 0x00c3_2020;
const FIELD_IS_EQUAL: u32 = 0x00c3_2060;
const FIELD_LOAD_BINARY: u32 = 0x00c3_2120;
const FIELD_GET_VIEWER_STRINGS: u32 = 0x00c3_22b0;
/// `float` constants: -FLT_MAX and 10000.0; `double` constants: the lowest frequency, 32767.0 and
/// 1.0.
const NO_TIME_FLOAT: u32 = 0x0101_5f5c;
const LONG_UPDATE_TIME: u32 = 0x0102_2958;
const MIN_FREQUENCY: u32 = 0x0103_2980;
const RAND_MAX: u32 = 0x0102_9790;
const ONE_DOUBLE: u32 = 0x0101_2070;
/// `_rand` (`00ecadb8`) and the square-root helper (`00ec6040`).
const RAND: u32 = 0x00ec_adb8;
const SQRT: u32 = 0x00ec_6040;
/// `NiGetViewerString` (`00a7d330`) and its float overload (`00a7d550`), and "Frequency".
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const FREQUENCY_NAME: u32 = 0x010b_e818;

/// `2 * rand() / 32767.0 - 1.0` stored as a float, in `R`.
fn random_signed<R: Real>(e: &mut Engine) -> u32 {
    let r = R::narrow(f64::from(e.call(RAND, &args![]).i32()));
    let rand_max = R::narrow(e.global::<f64>(RAND_MAX));
    let one = R::narrow(e.global::<f64>(ONE_DOUBLE));
    ((r + r) / rand_max - one).store()
}

/// The update interval for a frequency in `R`: `1 / frequency` unless it is below the lowest
/// frequency (a NaN is not), then 10000.0.
fn update_time_for<R: Real>(e: &Engine, frequency: R) -> u32 {
    let lowest = R::narrow(e.global::<f64>(MIN_FREQUENCY));
    if frequency < lowest {
        super::data::quiet(e.global::<u32>(LONG_UPDATE_TIME))
    } else {
        (R::ONE / frequency).store()
    }
}

/// The random push on one particle's velocity in `R`: three signed random values times `scale`,
/// each added to the velocity. `swap_z` is the operand order of the z sum (`Update` loads the push
/// first).
fn push_randomly<R: Real>(e: &mut Engine, info: u32, scale: R, [x, y, z]: [u32; 3], swap_z: bool) {
    let pushes = [x, y, z].map(|r| (scale * R::load(r)).store());
    let vx = R::load(e.mem.u32(info)) + R::load(pushes[0]);
    e.mem.set_u32(info, vx.store());
    let vy = R::load(e.mem.u32(info + 4)) + R::load(pushes[1]);
    e.mem.set_u32(info + 4, vy.store());
    let vz = if swap_z {
        R::load(pushes[2]) + R::load(e.mem.u32(info + 8))
    } else {
        R::load(e.mem.u32(info + 8)) + R::load(pushes[2])
    };
    e.mem.set_u32(info + 8, vz.store());
}

/// A particle's offset from the field's centre (`translate`, three floats) stored at `offset`, and
/// its squared length in `R`: `(dy*dy + dx*dx) + dz*dz`, the exe's order.
fn squared_offset<R: Real>(e: &mut Engine, vertex: u32, translate: u32, offset: u32) -> R {
    for k in 0..3 {
        let v = R::load(e.mem.u32(vertex + 4 * k)) - R::load(e.mem.u32(translate + 4 * k));
        e.mem.set_u32(offset + 4 * k, v.store());
    }
    let ld = |e: &Engine, i: u32| R::load(e.mem.u32(offset + 4 * i));
    let (dx, dy, dz) = (ld(e, 0), ld(e, 1), ld(e, 2));
    dy * dy + dx * dx + dz * dz
}

// Typed from 00c26920
/// `NiPSysTurbulenceFieldModifier::_scalar_deleting_destructor_`: the destructor body, then, with
/// bit 0 of `flags`, the sized delete of 0x3c bytes. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00c3_1750, &args![this]);
    if flags & 1 != 0 {
        e.call(0x00aa_1460, &args![this, 0x3cu32]);
    }
    this
}

// Typed from 00c273c0
/// `NiPSysTurbulenceFieldModifier::GetRTTI`: the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c27390
/// `NiPSysTurbulenceFieldModifier::IsEqual`: the field-modifier comparison, then the frequencies
/// (NaN unequal).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(FIELD_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    e.mem.f32(other.addr() + FREQUENCY) == e.mem.f32(this.addr() + FREQUENCY)
}

// Typed from 00c273d0
/// The turbulence update without attenuation or a maximum distance (`thiscall`, `RET 8`: a word it
/// never reads, then the particle data): every active particle's velocity gets `magnitude` times
/// three signed random values.
pub fn update_no_field(e: &mut Engine, this: Ptr, _unused: u32, data: Ptr) {
    if float_precision() {
        update_no_field_in::<f32>(e, this, data);
    } else {
        update_no_field_in::<f64>(e, this, data);
    }
}

/// [`update_no_field`] in `R`.
fn update_no_field_in<R: Real>(e: &mut Engine, this: Ptr, data: Ptr) {
    let d = data.addr();
    let mut index = 0u16;
    while index < e.mem.u16(d + DATA_ACTIVE) {
        let info = e
            .mem
            .u32(d + DATA_INFO)
            .wrapping_add(u32::from(index) * INFO_SIZE);
        let x = random_signed::<R>(e);
        let y = random_signed::<R>(e);
        let z = random_signed::<R>(e);
        index = index.wrapping_add(1);
        let magnitude = R::load(e.mem.u32(this.addr() + MAGNITUDE));
        push_randomly::<R>(e, info, magnitude, [x, y, z], false);
    }
}

// Typed from 00c274c0
/// `NiPSysTurbulenceFieldModifier::UpateNoAttenuation` (`thiscall`, `RET 8`: a word it never
/// reads, then the particle data): the field's transform in the system's space; each particle
/// whose squared distance from the field's centre is not above `m_fMaxDistanceSqr` (a NaN fails)
/// gets the random push times `magnitude`.
pub fn upate_no_attenuation(e: &mut Engine, this: Ptr, _unused: u32, data: Ptr) {
    if float_precision() {
        upate_no_attenuation_in::<f32>(e, this, data);
    } else {
        upate_no_attenuation_in::<f64>(e, this, data);
    }
}

/// [`upate_no_attenuation`] in `R`.
fn upate_no_attenuation_in<R: Real>(e: &mut Engine, this: Ptr, data: Ptr) {
    e.with_stack(0xe0, |e, frame| {
        let f = frame.addr();
        field_in_system_space(e, this.addr(), f + 0x78, f + 0x44, f + 0xac);
        let d = data.addr();
        let mut index = 0u16;
        while index < e.mem.u16(d + DATA_ACTIVE) {
            let i = u32::from(index);
            let info = e.mem.u32(d + DATA_INFO).wrapping_add(i * INFO_SIZE);
            let vertex = e.mem.u32(d + DATA_VERTICES).wrapping_add(i * 12);
            for k in 0..3 {
                let value = e.mem.u32(vertex + 4 * k);
                e.mem.set_u32(f + 0x2c + 4 * k, value);
            }
            let squared = squared_offset::<R>(e, f + 0x2c, f + 0x68, f + 0x38);
            e.mem.set_u32(f + 0x10, squared.store());
            let squared = R::load(e.mem.u32(f + 0x10));
            let limit = R::load(e.mem.u32(this.addr() + MAX_DISTANCE_SQUARED));
            if limit >= squared {
                let x = random_signed::<R>(e);
                let y = random_signed::<R>(e);
                let z = random_signed::<R>(e);
                let magnitude = R::load(e.mem.u32(this.addr() + MAGNITUDE));
                push_randomly::<R>(e, info, magnitude, [x, y, z], false);
            }
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00c27670
/// `NiPSysTurbulenceFieldModifier::CreateClone`: 0x3c bytes from the Ni allocator, constructed
/// (the field constructor, frequency 0, the vtable, last update -FLT_MAX, update interval
/// 10000.0; null when the allocation fails, then used anyway as the exe does), the field members
/// copied, the frequency copied (quieted) and the interval set from it (`1 / frequency`, or
/// 10000.0 below 0.0001). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = e.call(NI_ALLOCATE, &args![0x3cu32]).u32();
    if block != 0 {
        e.call(FIELD_CONSTRUCTOR, &args![block]);
        e.mem.set_u32(block + FREQUENCY, 0.0f32.to_bits());
        e.mem.set_u32(block, VTABLE);
        let no_time = super::data::quiet(e.global::<u32>(NO_TIME_FLOAT));
        e.mem.set_u32(block + LAST_UPDATE_TIME, no_time);
        let long = super::data::quiet(e.global::<u32>(LONG_UPDATE_TIME));
        e.mem.set_u32(block + FREQUENCY_UPDATE_TIME, long);
    }
    e.call(FIELD_COPY_MEMBERS, &args![this, block, process]);
    let frequency = super::data::quiet(e.mem.u32(this.addr() + FREQUENCY));
    e.mem.set_u32(block.wrapping_add(FREQUENCY), frequency);
    let interval = if float_precision() {
        update_time_for::<f32>(e, f32::from_bits(frequency))
    } else {
        update_time_for::<f64>(e, f64::from(f32::from_bits(frequency)))
    };
    e.mem
        .set_u32(block.wrapping_add(FREQUENCY_UPDATE_TIME), interval);
    Ptr::new(block)
}

// Typed from 00c27700
/// `NiPSysTurbulenceFieldModifier::LoadBinary`: the field-modifier part, then the frequency (four
/// bytes; the count word is the argument slot) and the update interval from it.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(FIELD_LOAD_BINARY, &args![this, stream]);
    let field = this.addr() + FREQUENCY;
    e.with_stack(4, |e, slot| {
        stream_read(e, stream.addr(), field, 4, 4, slot.addr());
    });
    let frequency = e.mem.u32(field);
    let interval = if float_precision() {
        update_time_for::<f32>(e, f32::from_bits(frequency))
    } else {
        update_time_for::<f64>(e, f64::from(f32::from_bits(frequency)))
    };
    e.mem.set_u32(this.addr() + FREQUENCY_UPDATE_TIME, interval);
}

// Typed from 00c277b0
/// `NiPSysTurbulenceFieldModifier::Update`: runs only when the last update time is after `time`
/// (or unordered with it) or the interval since it has passed (`last + interval` not above
/// `time`); then the time becomes the last update time and nothing more happens for a zero
/// magnitude, no active particles or no field object. Without attenuation it hands over to
/// [`upate_no_attenuation`] (with a maximum distance) or [`update_no_field`]. Otherwise each
/// particle within the maximum distance (when used; distance through the square root, a NaN
/// fails) gets the random push times `magnitude / (1 + attenuation * distance)`.
pub fn update(e: &mut Engine, this: Ptr, time: u32, data: Ptr) {
    if float_precision() {
        update_in::<f32>(e, this, time, data);
    } else {
        update_in::<f64>(e, this, time, data);
    }
}

/// [`update`] in `R`.
fn update_in<R: Real>(e: &mut Engine, this: Ptr, time: u32, data: Ptr) {
    let t = this.addr();
    let d = data.addr();
    let now = R::load(time);
    let last = R::load(e.mem.u32(t + LAST_UPDATE_TIME));
    if last <= now {
        let due = R::load(e.mem.u32(t + FREQUENCY_UPDATE_TIME))
            + R::load(e.mem.u32(t + LAST_UPDATE_TIME));
        if due > now {
            return;
        }
    }
    e.mem.set_u32(t + LAST_UPDATE_TIME, now.store());
    if R::ZERO == R::load(e.mem.u32(t + MAGNITUDE)) {
        return;
    }
    if e.mem.u16(d + DATA_ACTIVE) == 0 || e.mem.u32(t + FIELD_OBJECT) == 0 {
        return;
    }
    if R::ZERO == R::load(e.mem.u32(t + ATTENUATION)) {
        let time = now.store();
        if e.mem.u8(t + USE_MAX_DISTANCE) != 0 {
            typed_call!(
                FAMILY,
                0x00c2_74c0,
                upate_no_attenuation(e, this, time, data)
            );
        } else {
            typed_call!(FAMILY, 0x00c2_73d0, update_no_field(e, this, time, data));
        }
        return;
    }
    e.with_stack(0xd8, |e, frame| {
        let f = frame.addr();
        field_in_system_space(e, t, f + 0x70, f + 0x3c, f + 0xa4);
        let mut index = 0u16;
        while index < e.mem.u16(d + DATA_ACTIVE) {
            let i = u32::from(index);
            let info = e.mem.u32(d + DATA_INFO).wrapping_add(i * INFO_SIZE);
            let vertex = e.mem.u32(d + DATA_VERTICES).wrapping_add(i * 12);
            for k in 0..3 {
                let value = e.mem.u32(vertex + 4 * k);
                e.mem.set_u32(f + 0x24 + 4 * k, value);
            }
            let squared = squared_offset::<R>(e, f + 0x24, f + 0x60, f + 0x30);
            e.mem.set_u32(f + 0x14, squared.store());
            let root = e
                .call(SQRT, &args![R::load(e.mem.u32(f + 0x14)).wide()])
                .f64();
            e.mem
                .set_u32(f + 0x14, super::data::quiet(R::narrow(root).store()));
            let distance = R::load(e.mem.u32(f + 0x14));
            let within = e.mem.u8(t + USE_MAX_DISTANCE) == 0
                || R::load(e.mem.u32(t + MAX_DISTANCE)) >= distance;
            if within {
                let x = random_signed::<R>(e);
                let y = random_signed::<R>(e);
                // The third value subtracts 1.0 (an `FLD1`) instead of the double at `01012070`.
                let r = R::narrow(f64::from(e.call(RAND, &args![]).i32()));
                let rand_max = R::narrow(e.global::<f64>(RAND_MAX));
                let z = ((r + r) / rand_max - R::ONE).store();
                let denominator =
                    R::ONE + R::load(e.mem.u32(t + ATTENUATION)) * R::load(e.mem.u32(f + 0x14));
                let scale = R::load(e.mem.u32(t + MAGNITUDE)) / denominator;
                let scale = scale.store();
                push_randomly::<R>(e, info, R::load(scale), [x, y, z], true);
            }
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00c27a30
/// `NiPSysTurbulenceFieldModifier::GetViewerStrings`: the field-modifier strings, the class name
/// and "Frequency" with the frequency (quieted).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(FIELD_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let frequency = super::data::quiet(e.mem.u32(this.addr() + FREQUENCY));
    let text = e
        .call(
            NI_GET_VIEWER_STRING_FLOAT,
            &args![FREQUENCY_NAME, frequency],
        )
        .u32();
    push_viewer_string(e, strings, text);
}
