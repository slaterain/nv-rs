//! `NiPSysVortexFieldModifier`'s functions: its RTTI, creation function, clone, stream load, the
//! vortex direction it turns particles around, the two update steps without attenuation, `Update`
//! itself and the viewer strings.
//!
//! **Floats.** Over [`Real`] at the running thread's precision (ADR-0014): the exe keeps products
//! and sums in x87 registers between float stores, in its own operand order.

// NaN-aware as the exe: a negated comparison takes its branch when the operands are unordered too.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::shared::{field_in_system_space, push_viewer_string};
use super::FAMILY;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysFieldModifier`'s fields as the PC code reads them: the target (+0x10), the field object
/// (+0x18), the magnitude (+0x1c), the attenuation (+0x20), the use-max-distance flag (+0x24) and
/// the maximum distance (+0x28); this class's direction (+0x30, three words).
const FIELD_OBJECT: u32 = 0x18;
const MAGNITUDE: u32 = 0x1c;
const ATTENUATION: u32 = 0x20;
const USE_MAX_DISTANCE: u32 = 0x24;
const MAX_DISTANCE: u32 = 0x28;
const DIRECTION: u32 = 0x30;
/// `NiPSysData`: vertices (+0x20), active count (u16 +0x50) and particle infos (+0x70, 0x1c each,
/// the last update at +0x14).
const DATA_VERTICES: u32 = 0x20;
const DATA_ACTIVE: u32 = 0x50;
const DATA_INFO: u32 = 0x70;
const INFO_SIZE: u32 = 0x1c;
const INFO_LAST_UPDATE: u32 = 0x14;
/// The class's vtable, its `NiRTTI` record and `NiPoint3::ZERO` (`011f426c`).
const VTABLE: u32 = 0x010b_e604;
const RTTI: u32 = 0x0120_2688;
const POINT_ZERO: u32 = 0x011f_426c;
/// The Ni allocation (`00aa13e0`), the field modifier's constructor (`00c31ff0`), member copy
/// (`00c32020`), `LoadBinary` (`00c32120`) and `GetViewerStrings` (`00c322b0`), and
/// `NiColor::LoadBinary` (`00a59be0`).
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const FIELD_CONSTRUCTOR: u32 = 0x00c3_1ff0;
const FIELD_COPY_MEMBERS: u32 = 0x00c3_2020;
const FIELD_LOAD_BINARY: u32 = 0x00c3_2120;
const FIELD_GET_VIEWER_STRINGS: u32 = 0x00c3_22b0;
const COLOR_LOAD_BINARY: u32 = 0x00a5_9be0;
/// `NiPoint3::UnitCross` (`0053d1a0`), the point equality (`004390c0`), `NiTransform::Invert`
/// (`004b4880`), the transform product (`0062c250`), the matrix-times-point (`004b4500`),
/// `NiPoint3::Unitize` (`004a0c10`), `NiPoint3::Length` (`00457990`), `NiPoint3::operator*=`
/// (`00439180`) and `NiPoint3::operator+=` (`0063c8a0`).
const POINT_UNIT_CROSS: u32 = 0x0053_d1a0;
const POINT_EQUALS: u32 = 0x0043_90c0;
const MATRIX_TIMES_POINT: u32 = 0x004b_4500;
const POINT_UNITIZE: u32 = 0x004a_0c10;
const POINT_LENGTH: u32 = 0x0045_7990;
const POINT_SCALE: u32 = 0x0043_9180;
const POINT_ADD: u32 = 0x0063_c8a0;
/// The square-root helper (`00ec6040`) and `_CIpow` (`00ec9b00`).
const SQRT: u32 = 0x00ec_6040;
const CI_POW: u32 = 0x00ec_9b00;
/// `NiGetViewerString` (`00a7d330`), `NiPoint3::GetViewerString` (`00a59af0`) and "Direction".
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const DIRECTION_NAME: u32 = 0x0104_4b44;

// Typed from 00c26810
/// `NiPSysVortexFieldModifier::GetRTTI`: the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c26790
/// The `NiPSysVortexFieldModifier` creation function: 0x3c bytes from the Ni allocator (null when
/// it fails), the field constructor, the vortex vtable and the direction `NiPoint3::ZERO`.
pub fn factory(e: &mut Engine) -> Ptr {
    let block = e.call(NI_ALLOCATE, &args![0x3cu32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    e.call(FIELD_CONSTRUCTOR, &args![block]);
    e.mem.set_u32(block, VTABLE);
    for i in 0..3 {
        let value = e.global::<u32>(POINT_ZERO + 4 * i);
        e.mem.set_u32(block + DIRECTION + 4 * i, value);
    }
    Ptr::new(block)
}

// Typed from 00c267d0
/// `NiPSysVortexFieldModifier::LoadBinary`: the field-modifier part, then the direction
/// (`NiColor::LoadBinary`, three floats).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(FIELD_LOAD_BINARY, &args![this, stream]);
    e.call(COLOR_LOAD_BINARY, &args![this.addr() + DIRECTION, stream]);
}

// Typed from 00c26820
/// `NiPSysVortexFieldModifier::VortexDirection` (`RET 0x10`, `this` never read): `point`'s offset
/// from `center` with its component along `axis` removed; when that is `NiPoint3::ZERO` it is the
/// result, otherwise the result is `axis.UnitCross(offset)`. Answers `result`.
pub fn vortex_direction(
    e: &mut Engine,
    _this: Ptr,
    result: Ptr,
    center: Ptr,
    axis: Ptr,
    point: Ptr,
) -> Ptr {
    if float_precision() {
        vortex_direction_in::<f32>(e, result, center, axis, point);
    } else {
        vortex_direction_in::<f64>(e, result, center, axis, point);
    }
    result
}

/// [`vortex_direction`] in `R`.
fn vortex_direction_in<R: Real>(e: &mut Engine, result: Ptr, center: Ptr, axis: Ptr, point: Ptr) {
    let (p, c, n) = (point.addr(), center.addr(), axis.addr());
    let d = [0u32, 4, 8].map(|k| (R::load(e.mem.u32(p + k)) - R::load(e.mem.u32(c + k))).store());
    let dot = R::load(e.mem.u32(n)) * R::load(d[0])
        + R::load(d[1]) * R::load(e.mem.u32(n + 4))
        + R::load(d[2]) * R::load(e.mem.u32(n + 8));
    let dot = dot.store();
    let along = [0u32, 4, 8].map(|k| (R::load(e.mem.u32(n + k)) * R::load(dot)).store());
    e.with_stack(12, |e, offset| {
        let o = offset.addr();
        for k in 0..3 {
            let value = R::load(d[k as usize]) - R::load(along[k as usize]);
            e.mem.set_u32(o + 4 * k, value.store());
        }
        let zero = |e: &Engine, i: u32| e.global::<u32>(POINT_ZERO + 4 * i);
        let is_zero = (0..3).all(|i| R::load(e.mem.u32(o + 4 * i)) == R::load(zero(e, i)));
        if is_zero {
            for i in 0..3 {
                let value = e.mem.u32(o + 4 * i);
                e.mem.set_u32(result.addr() + 4 * i, value);
            }
        } else {
            e.call(POINT_UNIT_CROSS, &args![axis, result, offset]);
        }
    });
}

// Typed from 00c26940
/// `NiPSysVortexFieldModifier::CreateClone`: 0x3c bytes from the Ni allocator, constructed (the
/// field constructor, the vtable, the direction `NiPoint3::ZERO`; null when the allocation fails,
/// then used anyway as the exe does), the field members copied and the direction copied (by
/// word). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = e.call(NI_ALLOCATE, &args![0x3cu32]).u32();
    if block != 0 {
        e.call(FIELD_CONSTRUCTOR, &args![block]);
        e.mem.set_u32(block, VTABLE);
        for i in 0..3 {
            let value = e.global::<u32>(POINT_ZERO + 4 * i);
            e.mem.set_u32(block + DIRECTION + 4 * i, value);
        }
    }
    e.call(FIELD_COPY_MEMBERS, &args![this, block, process]);
    for i in 0..3 {
        let value = e.mem.u32(this.addr() + DIRECTION + 4 * i);
        e.mem.set_u32(block.wrapping_add(DIRECTION + 4 * i), value);
    }
    Ptr::new(block)
}

/// The vortex push on one particle in `R`: the direction from the field's centre about its axis,
/// times `magnitude * dt`, the three products stored, then added to the velocity. `swap_y` is the
/// operand order of the y sum.
fn push_particle<R: Real>(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    [result, center, axis, point, scale]: [u32; 5],
    dt: u32,
    info: u32,
    swap_y: bool,
) {
    typed_call!(
        FAMILY,
        0x00c2_6820,
        vortex_direction(
            e,
            this,
            Ptr::new(frame + result),
            Ptr::new(frame + center),
            Ptr::new(frame + axis),
            Ptr::new(frame + point)
        )
    );
    let k = (R::load(e.mem.u32(this.addr() + MAGNITUDE)) * R::load(dt)).store();
    e.mem.set_u32(frame + scale, k);
    let r = frame + result;
    let k = R::load(k);
    for (slot, value) in [
        (r, R::load(e.mem.u32(r))),
        (r + 4, R::load(e.mem.u32(r + 4))),
    ] {
        e.mem.set_u32(slot, (value * k).store());
    }
    e.mem
        .set_u32(r + 8, (k * R::load(e.mem.u32(r + 8))).store());
    let x = R::load(e.mem.u32(info)) + R::load(e.mem.u32(r));
    e.mem.set_u32(info, x.store());
    let y = if swap_y {
        R::load(e.mem.u32(r + 4)) + R::load(e.mem.u32(info + 4))
    } else {
        R::load(e.mem.u32(info + 4)) + R::load(e.mem.u32(r + 4))
    };
    e.mem.set_u32(info + 4, y.store());
    let z = R::load(e.mem.u32(info + 8)) + R::load(e.mem.u32(r + 8));
    e.mem.set_u32(info + 8, z.store());
}

// Typed from 00c269b0
/// The vortex update with a maximum distance (`thiscall`, `RET 8`: the time, the particle data):
/// the field's transform in the system's space, the direction turned by its rotation and
/// unitized. Each particle whose `time - lastUpdate` is not 0 and whose distance from the field's
/// centre is not 0 and not above `maxDistance * maxDistance` (the exe compares the distance with
/// the squared maximum; a NaN fails) gets the vortex push added to its velocity.
pub fn update_with_max_distance(e: &mut Engine, this: Ptr, time: u32, data: Ptr) {
    if float_precision() {
        update_with_max_distance_in::<f32>(e, this, time, data);
    } else {
        update_with_max_distance_in::<f64>(e, this, time, data);
    }
}

/// [`update_with_max_distance`] in `R`.
fn update_with_max_distance_in<R: Real>(e: &mut Engine, this: Ptr, time: u32, data: Ptr) {
    e.with_stack(0xf4, |e, frame| {
        let f = frame.addr();
        let t = this.addr();
        field_in_system_space(e, t, f + 0x8c, f + 0x4c, f + 0xc0);
        let (x, y, z) = (t + DIRECTION, t + DIRECTION + 4, t + DIRECTION + 8);
        // Row 0: dir.y * m[1] + dir.x * m[0] + dir.z * m[2].
        let first = R::load(e.mem.u32(y)) * R::load(e.mem.u32(f + 0x50))
            + R::load(e.mem.u32(x)) * R::load(e.mem.u32(f + 0x4c));
        for k in 0..3 {
            let value = e.mem.u32(f + 0x70 + 4 * k);
            e.mem.set_u32(f + 0x80 + 4 * k, value);
        }
        let first = first + R::load(e.mem.u32(z)) * R::load(e.mem.u32(f + 0x54));
        e.mem.set_u32(f + 0x40, first.store());
        // Row 1: dir.x * m[4] + dir.y * m[5] + dir.z * m[6].
        let second = R::load(e.mem.u32(x)) * R::load(e.mem.u32(f + 0x58))
            + R::load(e.mem.u32(y)) * R::load(e.mem.u32(f + 0x5c));
        let second = second + R::load(e.mem.u32(z)) * R::load(e.mem.u32(f + 0x60));
        e.mem.set_u32(f + 0x44, second.store());
        // Row 2: dir.x * m[8] + dir.y * m[9] + dir.z * m[10].
        let third = R::load(e.mem.u32(x)) * R::load(e.mem.u32(f + 0x64))
            + R::load(e.mem.u32(y)) * R::load(e.mem.u32(f + 0x68));
        let third = third + R::load(e.mem.u32(z)) * R::load(e.mem.u32(f + 0x6c));
        e.mem.set_u32(f + 0x48, third.store());
        e.call(POINT_UNITIZE, &args![f + 0x40]);
        let max = R::load(e.mem.u32(t + MAX_DISTANCE));
        e.mem.set_u32(f + 0x3c, (max * max).store());
        let d = data.addr();
        let mut index = 0u16;
        while index < e.mem.u16(d + DATA_ACTIVE) {
            let i = u32::from(index);
            let info = e.mem.u32(d + DATA_INFO).wrapping_add(i * INFO_SIZE);
            let dt = (R::load(time) - R::load(e.mem.u32(info + INFO_LAST_UPDATE))).store();
            e.mem.set_u32(f + 0x20, dt);
            if R::ZERO != R::load(dt) {
                let vertex = e.mem.u32(d + DATA_VERTICES).wrapping_add(i * 12);
                for k in 0..3 {
                    let value = e.mem.u32(vertex + 4 * k);
                    e.mem.set_u32(f + 0x24 + 4 * k, value);
                }
                for k in 0..3 {
                    let v =
                        R::load(e.mem.u32(f + 0x24 + 4 * k)) - R::load(e.mem.u32(f + 0x70 + 4 * k));
                    e.mem.set_u32(f + 0x30 + 4 * k, v.store());
                }
                let (dz, dx, dy) = (
                    R::load(e.mem.u32(f + 0x38)),
                    R::load(e.mem.u32(f + 0x30)),
                    R::load(e.mem.u32(f + 0x34)),
                );
                let planar = dy * dy + dx * dx;
                let squared = planar + dz * dz;
                e.mem.set_u32(f + 0x10, squared.store());
                let root = e
                    .call(SQRT, &args![R::load(e.mem.u32(f + 0x10)).wide()])
                    .f64();
                e.mem
                    .set_u32(f + 0x10, super::data::quiet(R::narrow(root).store()));
                let distance = R::load(e.mem.u32(f + 0x10));
                if distance != R::ZERO && R::load(e.mem.u32(f + 0x3c)) >= distance {
                    push_particle::<R>(e, this, f, [0x14, 0x80, 0x40, 0x24, 0x10], dt, info, false);
                }
            }
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00c26c00
/// The vortex update without attenuation or a maximum distance (`thiscall`, `RET 8`: the time,
/// the particle data): as [`update_with_max_distance`] without the distance, every particle whose
/// `time - lastUpdate` is not 0 gets the vortex push. The direction's second row and the y
/// velocity sum take their operands in the exe's (different) order.
pub fn update_no_attenuation(e: &mut Engine, this: Ptr, time: u32, data: Ptr) {
    if float_precision() {
        update_no_attenuation_in::<f32>(e, this, time, data);
    } else {
        update_no_attenuation_in::<f64>(e, this, time, data);
    }
}

/// [`update_no_attenuation`] in `R`.
fn update_no_attenuation_in<R: Real>(e: &mut Engine, this: Ptr, time: u32, data: Ptr) {
    e.with_stack(0xe0, |e, frame| {
        let f = frame.addr();
        let t = this.addr();
        field_in_system_space(e, t, f + 0x78, f + 0x44, f + 0xac);
        let (x, y, z) = (t + DIRECTION, t + DIRECTION + 4, t + DIRECTION + 8);
        let first = R::load(e.mem.u32(y)) * R::load(e.mem.u32(f + 0x48))
            + R::load(e.mem.u32(x)) * R::load(e.mem.u32(f + 0x44));
        for k in 0..3 {
            let value = e.mem.u32(f + 0x68 + 4 * k);
            e.mem.set_u32(f + 0x38 + 4 * k, value);
        }
        let first = first + R::load(e.mem.u32(z)) * R::load(e.mem.u32(f + 0x4c));
        e.mem.set_u32(f + 0x20, first.store());
        // The second row's operands in this function's order: dir.y then dir.x.
        let second = R::load(e.mem.u32(y)) * R::load(e.mem.u32(f + 0x54))
            + R::load(e.mem.u32(x)) * R::load(e.mem.u32(f + 0x50));
        let second = second + R::load(e.mem.u32(z)) * R::load(e.mem.u32(f + 0x58));
        e.mem.set_u32(f + 0x24, second.store());
        let third = R::load(e.mem.u32(x)) * R::load(e.mem.u32(f + 0x5c))
            + R::load(e.mem.u32(y)) * R::load(e.mem.u32(f + 0x60));
        let third = third + R::load(e.mem.u32(z)) * R::load(e.mem.u32(f + 0x64));
        e.mem.set_u32(f + 0x28, third.store());
        e.call(POINT_UNITIZE, &args![f + 0x20]);
        let d = data.addr();
        let mut index = 0u16;
        while index < e.mem.u16(d + DATA_ACTIVE) {
            let i = u32::from(index);
            let info = e.mem.u32(d + DATA_INFO).wrapping_add(i * INFO_SIZE);
            let dt = (R::load(time) - R::load(e.mem.u32(info + INFO_LAST_UPDATE))).store();
            e.mem.set_u32(f + 0x10, dt);
            if R::ZERO != R::load(dt) {
                let vertex = e.mem.u32(d + DATA_VERTICES).wrapping_add(i * 12);
                for k in 0..3 {
                    let value = e.mem.u32(vertex + 4 * k);
                    e.mem.set_u32(f + 0x2c + 4 * k, value);
                }
                push_particle::<R>(e, this, f, [0x14, 0x38, 0x20, 0x2c, 0x10], dt, info, true);
            }
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00c26de0
/// `NiPSysVortexFieldModifier::Update`: nothing when the magnitude is 0, the data has no active
/// particles, the direction is `NiPoint3::ZERO` or there is no field object. Without attenuation
/// it hands over to [`update_with_max_distance`] (with a maximum distance) or
/// [`update_no_attenuation`]. Otherwise: the field's transform in the system's space, the
/// direction turned by its rotation and unitized; each particle whose `time - lastUpdate` is not 0
/// and whose distance is not 0 and, with a maximum distance, not above it (a NaN fails), gets
/// `VortexDirection` scaled by `dt * magnitude / distance^attenuation` (`_CIpow`) through
/// `NiPoint3::operator*=` and added to its velocity.
pub fn update(e: &mut Engine, this: Ptr, time: u32, data: Ptr) {
    let t = this.addr();
    let d = data.addr();
    if f32::from_bits(e.mem.u32(t + MAGNITUDE)) == 0.0 || e.mem.u16(d + DATA_ACTIVE) == 0 {
        return;
    }
    if e.call(POINT_EQUALS, &args![t + DIRECTION, POINT_ZERO]).u8() != 0 {
        return;
    }
    if e.mem.u32(t + FIELD_OBJECT) == 0 {
        return;
    }
    if engine_core::x87::control_word() & 0x0300 == 0 {
        update_attenuation::<f32>(e, this, time, data);
    } else {
        update_attenuation::<f64>(e, this, time, data);
    }
}

/// [`update`]'s body in `R`: the zero tests above are exact at either precision, so this runs after
/// them.
fn update_attenuation<R: Real>(e: &mut Engine, this: Ptr, time: u32, data: Ptr) {
    let t = this.addr();
    let d = data.addr();
    if R::ZERO == R::load(e.mem.u32(t + ATTENUATION)) {
        let time = super::data::quiet(time);
        if e.mem.u8(t + USE_MAX_DISTANCE) != 0 {
            typed_call!(
                FAMILY,
                0x00c2_69b0,
                update_with_max_distance(e, this, time, data)
            );
        } else {
            typed_call!(
                FAMILY,
                0x00c2_6c00,
                update_no_attenuation(e, this, time, data)
            );
        }
        return;
    }
    e.with_stack(0x100, |e, frame| {
        let f = frame.addr();
        field_in_system_space(e, t, f + 0x98, f + 0x64, f + 0xcc);
        for k in 0..3 {
            let value = e.mem.u32(f + 0x88 + 4 * k);
            e.mem.set_u32(f + 0x40 + 4 * k, value);
        }
        e.call(
            MATRIX_TIMES_POINT,
            &args![f + 0x64, f + 0x58, t + DIRECTION],
        );
        e.call(POINT_UNITIZE, &args![f + 0x58]);
        let mut index = 0u16;
        while index < e.mem.u16(d + DATA_ACTIVE) {
            let i = u32::from(index);
            let info = e.mem.u32(d + DATA_INFO).wrapping_add(i * INFO_SIZE);
            e.mem.set_u32(f + 0x30, info);
            let dt = (R::load(time) - R::load(e.mem.u32(info + INFO_LAST_UPDATE))).store();
            e.mem.set_u32(f + 0x18, dt);
            if R::ZERO != R::load(dt) {
                let vertex = e.mem.u32(d + DATA_VERTICES).wrapping_add(i * 12);
                for k in 0..3 {
                    let value = e.mem.u32(vertex + 4 * k);
                    e.mem.set_u32(f + 0x24 + 4 * k, value);
                }
                for k in 0..3 {
                    let v =
                        R::load(e.mem.u32(f + 0x24 + 4 * k)) - R::load(e.mem.u32(f + 0x88 + 4 * k));
                    e.mem.set_u32(f + 0x34 + 4 * k, v.store());
                }
                let length = e.call(POINT_LENGTH, &args![f + 0x34]).f64();
                e.mem
                    .set_u32(f + 0x10, super::data::quiet(R::narrow(length).store()));
                let distance = R::load(e.mem.u32(f + 0x10));
                let within = distance != R::ZERO
                    && (e.mem.u8(t + USE_MAX_DISTANCE) == 0
                        || R::load(e.mem.u32(t + MAX_DISTANCE)) >= distance);
                if within {
                    typed_call!(
                        FAMILY,
                        0x00c2_6820,
                        vortex_direction(
                            e,
                            this,
                            Ptr::new(f + 0x4c),
                            Ptr::new(f + 0x40),
                            Ptr::new(f + 0x58),
                            Ptr::new(f + 0x24)
                        )
                    );
                    let attenuation = e.mem.u32(t + ATTENUATION);
                    let push = R::load(e.mem.u32(f + 0x18)) * R::load(e.mem.u32(t + MAGNITUDE));
                    let scale = if R::ZERO == R::load(attenuation) {
                        push.store()
                    } else {
                        e.mem.set_u64(f + 0x18, push.wide().to_bits());
                        let power = e
                            .call(
                                CI_POW,
                                &args![
                                    R::load(e.mem.u32(f + 0x10)).wide(),
                                    R::load(attenuation).wide()
                                ],
                            )
                            .f64();
                        e.mem.set_u32(f + 0x10, R::narrow(power).store());
                        let numerator = R::narrow(f64::from_bits(e.mem.u64(f + 0x18)));
                        let scaled = numerator / R::load(e.mem.u32(f + 0x10));
                        e.mem.set_u32(f + 0x10, scaled.store());
                        e.mem.u32(f + 0x10)
                    };
                    e.call(POINT_SCALE, &args![f + 0x4c, scale]);
                    e.call(POINT_ADD, &args![info, f + 0x4c]);
                }
            }
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00c27060
/// `NiPSysVortexFieldModifier::GetViewerStrings`: the field-modifier strings, then the class name
/// and the direction (`NiPoint3::GetViewerString` with "Direction").
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(FIELD_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let text = e
        .call(
            POINT_GET_VIEWER_STRING,
            &args![this.addr() + DIRECTION, DIRECTION_NAME],
        )
        .u32();
    push_viewer_string(e, strings, text);
}
