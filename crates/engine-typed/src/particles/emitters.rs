//! The emission of new particles: `NiPSysEmitter::EmitParticles` sets up each particle the emitter
//! controller asks for (life span, speed and direction from the emitter's variations, colour, radius,
//! size, texture index), has the emitter place it (`ComputeInitialPositionAndVelocity`: a volume
//! emitter in its object's space through the box, sphere or cylinder shape, or a mesh emitter, see
//! [`super::mesh_emitter`]) and lets every modifier of the system initialise it
//! (`InitializeNewParticle`; the rotation modifier's axis, angle and speed).
//!
//! **Floats.** Over [`Real`] at the thread's precision (ADR-0014): the exe keeps products and sums in
//! x87 registers between float stores; a double constant the exe multiplies by (π) is applied to the
//! widened value and rounded once ([`mul_double`]). The random numbers are `rand()` (the C runtime's,
//! typed) divided by 32767.0 and stored as floats. Angles become indices into the two 512-entry
//! sine and cosine tables through `_ftol2` (typed).

// NaN-aware as the exe: a negated comparison takes its branch when the operands are unordered too.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::data::{low16, quiet};
use super::{NiPSysData, FAMILY};
use crate::native::{float_precision, Real};
use crate::{crt, dispatch, havok, slot_target};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysEmitter` (Xbox PDB) fields, floats as their bits: the target system (`NiPSysModifier`'s,
/// +0x10), the speed and its variation (+0x18, +0x1c), the declination and its variation (+0x20,
/// +0x24), the planar angle and its variation (+0x28, +0x2c), the initial colour (+0x30, four
/// words), the initial radius and its variation (+0x40, +0x44), the life span and its variation
/// (+0x48, +0x4c) and the scale (+0x50).
const TARGET: u32 = 0x10;
const SPEED: u32 = 0x18;
const SPEED_VAR: u32 = 0x1c;
const DECLINATION: u32 = 0x20;
const DECLINATION_VAR: u32 = 0x24;
const PLANAR_ANGLE: u32 = 0x28;
const PLANAR_ANGLE_VAR: u32 = 0x2c;
const INITIAL_COLOR: u32 = 0x30;
const INITIAL_RADIUS: u32 = 0x40;
const RADIUS_VAR: u32 = 0x44;
const LIFE_SPAN: u32 = 0x48;
const LIFE_SPAN_VAR: u32 = 0x4c;
const SCALE: u32 = 0x50;
/// A system's model data (+0xb8), modifier list (+0xc8, each item: the next at +0, the modifier at
/// +8) and world transform (+0x68, 0x34 bytes).
const SYSTEM_DATA: u32 = 0xb8;
const MODIFIER_LIST: u32 = 0xc8;
const WORLD_TRANSFORM: u32 = 0x68;
const TRANSFORM_SIZE: u32 = 0x34;
/// A particle's info: 0x1c bytes, the velocity, the age (+0x0c), the life span (+0x10), the last
/// update (+0x14), the generation (+0x18, 16 bits).
const INFO_SIZE: u32 = 0x1c;
const INFO_AGE: u32 = 0x0c;
const INFO_LIFE_SPAN: u32 = 0x10;
const INFO_LAST_UPDATE: u32 = 0x14;
const INFO_GENERATION: u32 = 0x18;
/// The slots: the data's `AddParticle` (+0xa8), an emitter's `ComputeInitialPositionAndVelocity`
/// (+0xa8), a volume emitter's `ComputeVolumeInitialPositionAndVelocity` (+0xb0), a modifier's
/// `Initialize` (+0x90).
const SLOT_ADD_PARTICLE: u32 = 0xa8;
const SLOT_POSITION_VELOCITY: u32 = 0xa8;
const SLOT_VOLUME_POSITION: u32 = 0xb0;
const SLOT_INITIALIZE: u32 = 0x90;
/// `NiPSysData::INVALID_PARTICLE` (the `u16` at `010be248`).
const INVALID_PARTICLE: u32 = 0x010b_e248;
/// The doubles 32767.0 (`RAND_MAX`, `01029790`), 0.5 (`01011588`), 1.0 (`01012070`), 512.0 (the
/// tables' size, `01028338`) and π (`0101ff40`); the float 0.5 (`01016248`).
const RAND_MAX: u32 = 0x0102_9790;
const HALF: u32 = 0x0101_1588;
const ONE: u32 = 0x0101_2070;
const TABLE_SIZE: u32 = 0x0102_8338;
const PI: u32 = 0x0101_ff40;
const HALF_FLOAT: u32 = 0x0101_6248;
/// Each class's float 2π: the emitter's (`011aeae8`), the rotation modifier's (`011aea98`), the
/// sphere's (`011aea4c`) and the cylinder's (`011aea24`).
const EMITTER_TWO_PI: u32 = 0x011a_eae8;
const ROTATION_TWO_PI: u32 = 0x011a_ea98;
const SPHERE_TWO_PI: u32 = 0x011a_ea4c;
const CYLINDER_TWO_PI: u32 = 0x011a_ea24;
/// The two 512-entry float tables read by angle index (the sine and cosine tables, by their use).
const TABLE_A: u32 = 0x011f_52e0;
const TABLE_B: u32 = 0x011f_4ae0;
/// `NiTransform * NiPoint3` (`00524c40`, `thiscall` on the transform: result, point; answers the
/// result).
const TRANSFORM_POINT: u32 = 0x0052_4c40;
/// The volume emitter's object (+0x54); the box's width, height and depth (+0x58, +0x5c, +0x60); the
/// sphere's radius (+0x58); the cylinder's radius and height (+0x58, +0x5c).
const VOLUME_OBJECT: u32 = 0x54;
const BOX_WIDTH: u32 = 0x58;
const BOX_HEIGHT: u32 = 0x5c;
const BOX_DEPTH: u32 = 0x60;
const SPHERE_RADIUS: u32 = 0x58;
const CYLINDER_RADIUS: u32 = 0x58;
const CYLINDER_HEIGHT: u32 = 0x5c;
/// The rotation modifier's fields: the initial speed and its variation (+0x18, +0x1c), the initial
/// angle and its variation (+0x20, +0x24), the initial axis (+0x28, three floats), the random axis
/// and random speed sign switches (+0x34, +0x35).
const ROT_SPEED: u32 = 0x18;
const ROT_SPEED_VAR: u32 = 0x1c;
const ROT_ANGLE: u32 = 0x20;
const ROT_ANGLE_VAR: u32 = 0x24;
const ROT_AXIS: u32 = 0x28;
const ROT_RANDOM_AXIS: u32 = 0x34;
const ROT_RANDOM_SIGN: u32 = 0x35;

/// The word at `at`.
#[inline(always)]
fn word(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

/// `FLD dword` of the float at `at`.
#[inline(always)]
fn ld<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

/// A double global the exe uses as an `FLD qword` or memory operand, at precision `R` (each one this
/// module reads is exact as a float).
fn double<R: Real>(e: &Engine, at: u32) -> R {
    R::narrow(e.global::<f64>(at))
}

/// `value * constant` for a double `constant` the exe multiplies a register by: the product rounded
/// once at the thread's precision.
pub(super) fn mul_double<R: Real>(value: R, constant: f64) -> R {
    R::narrow(value.wide() * constant)
}

/// `rand()` (the C runtime's, typed).
pub(super) fn rand(e: &mut Engine) -> i32 {
    typed_call!(crt::FAMILY, 0x00ec_adb8, crt::math::rand(e))
}

/// `rand() / 32767.0` stored as a float (`FILD`, `FDIV qword`, `FSTP dword`).
pub(super) fn random_unit<R: Real>(e: &mut Engine) -> u32 {
    let r = R::narrow(f64::from(rand(e)));
    (r / double::<R>(e, RAND_MAX)).store()
}

/// `2 * rand() / 32767.0 - 1.0` stored as a float.
fn random_signed<R: Real>(e: &mut Engine) -> u32 {
    let r = R::narrow(f64::from(rand(e)));
    ((r + r) / double::<R>(e, RAND_MAX) - double::<R>(e, ONE)).store()
}

/// `_ftol2` (typed) of a register value: the truncated integer's low word.
pub(super) fn ftol<R: Real>(e: &mut Engine, value: R) -> u32 {
    let integer = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, value.wide())
    );
    u32::from_le_bytes([0, 1, 2, 3].map(|k| integer.to_le_bytes()[k]))
}

/// The table index of a register angle: `_ftol2(angle) & 0x1ff`.
fn table_index<R: Real>(e: &mut Engine, angle: R) -> u32 {
    ftol(e, angle) & 0x1ff
}

/// A table entry's bits.
fn entry(e: &Engine, table: u32, index: u32) -> u32 {
    e.global::<u32>(table.wrapping_add(4 * index))
}

// Typed from 00c220c0
/// `NiPSysEmitter::EmitParticles` (`thiscall`, `RET 0xc`: the time, the count word, the ages). For
/// each particle: its life span `(rand()/32767 - 0.5) * m_fLifeSpanVar + m_fLifeSpan`; one whose life
/// span is below its age is skipped; otherwise a particle is added to the target's data (at
/// `INVALID_PARTICLE` the emission ends) with the speed, declination and planar angle drawn from
/// their variations, the direction from the two tables at the angles' indices, the velocity, age, life
/// span and generation 0; the emitter places it (slot +0xa8); the colour, radius, size and texture
/// index go where the data has those arrays; its last update is `time - age`; then
/// `InitializeNewParticle`.
pub fn emit_particles(e: &mut Engine, this: Ptr, time: f32, count: u32, ages: Ptr) {
    if float_precision() {
        emit_particles_in::<f32>(e, this, time.to_bits(), count, ages);
    } else {
        emit_particles_in::<f64>(e, this, time.to_bits(), count, ages);
    }
}

fn emit_particles_in<R: Real>(e: &mut Engine, this: Ptr, time: u32, count: u32, ages: Ptr) {
    let at = this.addr();
    let target = word(e, at.wrapping_add(TARGET));
    let data = word(e, target.wrapping_add(SYSTEM_DATA));
    let d = Ptr::<NiPSysData>::new(data);
    let vertices = e.get(d, NiPSysData::m_pkVertex);
    let colors = e.get(d, NiPSysData::m_pkColor);
    let radii = e.get(d, NiPSysData::m_pfRadii);
    let sizes = e.get(d, NiPSysData::m_pfSizes);
    let texture_indices = e.get(d, NiPSysData::m_pucTextureIndices);
    let sub_textures = e.get(d, NiPSysData::m_ucSubTextureOffsetCount);
    let field = |e: &Engine, offset: u32| ld::<R>(e, at.wrapping_add(offset));
    let count = low16(count);
    let mut i: u16 = 0;
    while i < count {
        let age = quiet(word(e, ages.addr().wrapping_add(4 * u32::from(i))));
        let unit = random_unit::<R>(e);
        let half = double::<R>(e, HALF);
        let life_span =
            ((R::load(unit) - half) * field(e, LIFE_SPAN_VAR) + field(e, LIFE_SPAN)).store();
        if R::load(life_span) < R::load(age) {
            i = i.wrapping_add(1);
            continue;
        }
        let index = if slot_target(e, data, SLOT_ADD_PARTICLE) == 0x00c2_4ea0 {
            typed_call!(FAMILY, 0x00c2_4ea0, super::data::add_particle(e, d))
        } else {
            low16(e.vcall(data, SLOT_ADD_PARTICLE, &args![]).u32())
        };
        if index == e.global::<u16>(INVALID_PARTICLE) {
            return;
        }
        let k = u32::from(index);
        let info = e
            .get(d, NiPSysData::m_pkParticleInfo)
            .wrapping_add(k * INFO_SIZE);

        let unit = random_unit::<R>(e);
        let half = double::<R>(e, HALF);
        let speed = ((R::load(unit) - half) * field(e, SPEED_VAR) + field(e, SPEED)).store();
        let r = random_signed::<R>(e);
        let declination = (field(e, DECLINATION_VAR) * R::load(r) + field(e, DECLINATION)).store();
        let r = random_signed::<R>(e);
        let planar = (field(e, PLANAR_ANGLE_VAR) * R::load(r) + field(e, PLANAR_ANGLE)).store();
        // `FLD 512.0; FDIV 2π`: the scale stays in a register for both indices.
        let scale = double::<R>(e, TABLE_SIZE) / R::load(e.global::<u32>(EMITTER_TWO_PI));
        let declination_index = table_index(e, R::load(declination) * scale);
        let a_declination = quiet(entry(e, TABLE_A, declination_index));
        let planar_index = table_index(e, scale * R::load(planar));
        let b_planar = R::load(entry(e, TABLE_B, planar_index));
        let x_direction = (b_planar * R::load(a_declination)).store();
        let y_direction =
            (R::load(a_declination) * R::load(entry(e, TABLE_A, planar_index))).store();
        let z_direction = quiet(entry(e, TABLE_B, declination_index));
        let speed = R::load(speed);
        e.mem.set_u32(info, (R::load(x_direction) * speed).store());
        e.mem
            .set_u32(info.wrapping_add(4), (R::load(y_direction) * speed).store());
        e.mem
            .set_u32(info.wrapping_add(8), (speed * R::load(z_direction)).store());
        e.mem.set_u32(info.wrapping_add(INFO_AGE), age);
        e.mem.set_u16(info.wrapping_add(INFO_GENERATION), 0);
        e.mem
            .set_u32(info.wrapping_add(INFO_LIFE_SPAN), quiet(life_span));

        let position = vertices.wrapping_add(k * 0xc);
        place(e, at, position, info);
        if colors != 0 {
            let color = colors.wrapping_add(k << 4);
            for w in 0..4 {
                let value = word(e, at.wrapping_add(INITIAL_COLOR + 4 * w));
                e.mem.set_u32(color.wrapping_add(4 * w), value);
            }
        }
        if radii != 0 {
            let r = random_signed::<R>(e);
            let radius = ((field(e, RADIUS_VAR) * R::load(r) + field(e, INITIAL_RADIUS))
                * field(e, SCALE))
            .store();
            e.mem.set_u32(radii.wrapping_add(4 * k), radius);
        }
        if sizes != 0 {
            e.mem.set_u32(sizes.wrapping_add(4 * k), 1.0f32.to_bits());
        }
        if texture_indices != 0 {
            // `CDQ; IDIV`: a zero count is the exe's division fault.
            let r = rand(e);
            let index = r % i32::from(sub_textures);
            e.mem
                .set_u8(texture_indices.wrapping_add(k), index.to_le_bytes()[0]);
        }
        let age_now = word(e, info.wrapping_add(INFO_AGE));
        let last_update = (R::load(time) - R::load(age_now)).store();
        e.mem
            .set_u32(info.wrapping_add(INFO_LAST_UPDATE), last_update);
        typed_call!(
            FAMILY,
            0x00c1_aee0,
            initialize_new_particle(e, Ptr::new(target), k)
        );
        i = i.wrapping_add(1);
    }
}

/// The emitter's `ComputeInitialPositionAndVelocity` (slot +0xa8: the position, the info): the
/// volume and mesh emitters' directly when the slot holds them.
fn place(e: &mut Engine, emitter: u32, position: u32, info: u32) {
    let (this, p, v) = (Ptr::new(emitter), Ptr::new(position), Ptr::new(info));
    match slot_target(e, emitter, SLOT_POSITION_VELOCITY) {
        0x00c3_1cf0 => typed_call!(FAMILY, 0x00c3_1cf0, volume_position_velocity(e, this, p, v)),
        0x00c1_f5f0 => typed_call!(
            FAMILY,
            0x00c1_f5f0,
            super::mesh_emitter::position_velocity(e, this, p, v)
        ),
        _ => {
            e.vcall(emitter, SLOT_POSITION_VELOCITY, &args![position, info]);
        }
    }
}

// Typed from 00c1aee0
/// `NiParticleSystem::InitializeNewParticle` (`thiscall`, the particle index word): each modifier of
/// the list runs its `Initialize` (slot +0x90) with the system's data and the index; the empty body
/// most modifiers have there (`00d070a0`) and the rotation modifier's are direct calls.
pub fn initialize_new_particle(e: &mut Engine, this: Ptr, index: u32) {
    let system = this.addr();
    let mut item = word(e, system.wrapping_add(MODIFIER_LIST));
    let data = word(e, system.wrapping_add(SYSTEM_DATA));
    while item != 0 {
        let modifier = word(e, item.wrapping_add(8));
        // `MOV ESI,[ESI]`: the next item is read before the call.
        item = word(e, item);
        match slot_target(e, modifier, SLOT_INITIALIZE) {
            0x00d0_70a0 => typed_call!(
                havok::FAMILY,
                0x00d0_70a0,
                havok::shapes::nothing(e, Ptr::new(modifier), data, index)
            ),
            0x00c2_07a0 => typed_call!(
                FAMILY,
                0x00c2_07a0,
                rotation_initialize(e, Ptr::new(modifier), Ptr::new(data), index)
            ),
            _ => {
                e.vcall(modifier, SLOT_INITIALIZE, &args![data, index]);
            }
        }
    }
}

// Typed from 00c207a0
/// `NiPSysRotationModifier::Initialize` (`thiscall`, `RET 8`: the data and the particle index's word,
/// its low half used). With rotation axes the particle's axis is the initial axis, or with a random
/// initial axis a random unit vector (`z` the table entry at a random angle in `[0, π]`, the radius
/// `sqrt(1 - z²)`, `x` and `y` the radius times the tables' entries at a random angle in `[0, 2π]`).
/// With rotation angles the angle is the initial angle plus its variation times a random number in
/// `[-1, 1]`, and the rotation speed likewise, negated with a random speed sign when another
/// `rand()/32767` is not above 0.5 (stored without checking the speed array).
pub fn rotation_initialize(e: &mut Engine, this: Ptr, data: Ptr<NiPSysData>, index: u32) {
    if float_precision() {
        rotation_initialize_in::<f32>(e, this, data, index);
    } else {
        rotation_initialize_in::<f64>(e, this, data, index);
    }
}

fn rotation_initialize_in<R: Real>(e: &mut Engine, this: Ptr, data: Ptr<NiPSysData>, index: u32) {
    let at = this.addr();
    let k = u32::from(low16(index));
    let axes = e.get(data, NiPSysData::m_pkRotationAxes);
    if axes != 0 {
        let axis = axes.wrapping_add(k * 0xc);
        if e.mem.u8(at.wrapping_add(ROT_RANDOM_AXIS)) == 0 {
            for w in 0..3 {
                let value = word(e, at.wrapping_add(ROT_AXIS + 4 * w));
                e.mem.set_u32(axis.wrapping_add(4 * w), value);
            }
        } else {
            let unit = random_unit::<R>(e);
            let theta = mul_double(R::load(unit), e.global::<f64>(PI)).store();
            let two_pi = R::load(e.global::<u32>(ROTATION_TWO_PI));
            let scale = double::<R>(e, TABLE_SIZE) / two_pi;
            let index = table_index(e, scale * R::load(theta));
            let z = quiet(entry(e, TABLE_B, index));
            let zz = R::load(z);
            let w = (R::ONE - zz * zz).store();
            let root = typed_call!(
                crt::FAMILY,
                0x00ec_6040,
                crt::math::ci_sqrt(e, R::load(w).wide())
            );
            let radius = quiet(R::narrow(root).store());
            let unit = random_unit::<R>(e);
            let phi = (two_pi * R::load(unit)).store();
            let scale = double::<R>(e, TABLE_SIZE) / two_pi;
            let index = table_index(e, scale * R::load(phi));
            let b = quiet(entry(e, TABLE_B, index));
            let a = R::load(entry(e, TABLE_A, index));
            let r = R::load(radius);
            e.mem.set_u32(axis, (a * r).store());
            e.mem
                .set_u32(axis.wrapping_add(4), (r * R::load(b)).store());
            e.mem.set_u32(axis.wrapping_add(8), z);
        }
    }
    if e.get(data, NiPSysData::m_pfRotationAngles) == 0 {
        return;
    }
    let field = |e: &Engine, offset: u32| ld::<R>(e, at.wrapping_add(offset));
    let r = random_signed::<R>(e);
    let angle = (field(e, ROT_ANGLE_VAR) * R::load(r) + field(e, ROT_ANGLE)).store();
    let angles = e.get(data, NiPSysData::m_pfRotationAngles);
    e.mem.set_u32(angles.wrapping_add(4 * k), angle);
    let r = random_signed::<R>(e);
    let mut speed = (field(e, ROT_SPEED_VAR) * R::load(r) + field(e, ROT_SPEED)).store();
    if e.mem.u8(at.wrapping_add(ROT_RANDOM_SIGN)) != 0 {
        let unit = R::load(random_unit::<R>(e));
        // `FCOMP` with the float 0.5, `TEST AH,0x41; JZ`: negated unless above 0.5.
        if !(unit > R::load(e.global::<u32>(HALF_FLOAT))) {
            speed = (-R::load(speed)).store();
        }
    }
    let speeds = e.get(data, NiPSysData::m_pfRotationSpeeds);
    e.mem.set_u32(speeds.wrapping_add(4 * k), speed);
}

// Typed from 00c31cf0
/// `NiPSysVolumeEmitter::ComputeInitialPositionAndVelocity` (`thiscall`, `RET 8`: the position, the
/// particle info). The transform from the emitter object's space into the system's is the inverse of
/// the system's world transform times the object's (both copied to the frame first), or the identity
/// without an object; it goes with both arguments to the shape's
/// `ComputeVolumeInitialPositionAndVelocity` (slot +0xb0), the box's, sphere's and cylinder's directly.
/// The frame keeps the exe's layout: the result at +0, the object's transform at +0x34, the inverse at
/// +0x68, the system's at +0x9c.
pub fn volume_position_velocity(e: &mut Engine, this: Ptr, position: Ptr, info: Ptr) {
    let at = this.addr();
    e.with_stack(0xd0, |e, frame| {
        let result = frame.addr();
        let object = word(e, at.wrapping_add(VOLUME_OBJECT));
        if object == 0 {
            typed_call!(
                dispatch::FAMILY,
                0x00a8_6bf0,
                dispatch::math::make_identity(e, Ptr::new(result))
            );
        } else {
            let (object_world, inverse, system_world) =
                (result + 0x34, result + 0x68, result + 0x9c);
            let bytes = e
                .mem
                .bytes(object.wrapping_add(WORLD_TRANSFORM), TRANSFORM_SIZE);
            e.mem.write(object_world, &bytes);
            let system = word(e, at.wrapping_add(TARGET));
            let bytes = e
                .mem
                .bytes(system.wrapping_add(WORLD_TRANSFORM), TRANSFORM_SIZE);
            e.mem.write(system_world, &bytes);
            typed_call!(
                dispatch::FAMILY,
                0x004b_4880,
                dispatch::math::invert_non_uniform(e, Ptr::new(system_world), Ptr::new(inverse))
            );
            typed_call!(
                dispatch::FAMILY,
                0x0062_c250,
                dispatch::math::compose(
                    e,
                    Ptr::new(inverse),
                    Ptr::new(result),
                    Ptr::new(object_world)
                )
            );
        }
        let (transform, v) = (Ptr::new(result), info);
        match slot_target(e, at, SLOT_VOLUME_POSITION) {
            0x00c2_01d0 => typed_call!(
                FAMILY,
                0x00c2_01d0,
                box_position_velocity(e, this, transform, position, v)
            ),
            0x00c1_fe20 => typed_call!(
                FAMILY,
                0x00c1_fe20,
                sphere_position_velocity(e, this, transform, position, v)
            ),
            0x00c1_fa50 => typed_call!(
                FAMILY,
                0x00c1_fa50,
                cylinder_position_velocity(e, this, transform, position, v)
            ),
            _ => {
                e.vcall(at, SLOT_VOLUME_POSITION, &args![result, position, info]);
            }
        }
    });
}

/// `position` put through `transform` (`00524c40` into a 12-byte frame local, then copied back);
/// the box emitter has stored the position in that local first (`fill`).
fn transform_position(e: &mut Engine, transform: Ptr, position: Ptr, fill: bool) {
    e.with_stack(0xc, |e, local| {
        if fill {
            let bytes = e.mem.bytes(position.addr(), 12);
            e.mem.write(local.addr(), &bytes);
        }
        let moved = e
            .call(TRANSFORM_POINT, &args![transform, local, position])
            .u32();
        let bytes = e.mem.bytes(moved, 12);
        e.mem.write(position.addr(), &bytes);
    });
}

/// The velocity turned by the transform's rotation (rows at +0, +0xc, +0x18): each row
/// `(m1 * v1 + m0 * v0) + m2 * v2` in registers, every row computed before any is stored.
fn turn_velocity<R: Real>(e: &mut Engine, transform: Ptr, velocity: Ptr) {
    let (m, v) = (transform.addr(), velocity.addr());
    let rows = [0u32, 0xc, 0x18].map(|row| {
        let middle = ld::<R>(e, m + row + 4) * ld::<R>(e, v.wrapping_add(4));
        let left = ld::<R>(e, m + row) * ld::<R>(e, v);
        let right = ld::<R>(e, m + row + 8) * ld::<R>(e, v.wrapping_add(8));
        (middle + left + right).store()
    });
    for (w, value) in (0u32..).zip(rows) {
        e.mem.set_u32(v.wrapping_add(4 * w), value);
    }
}

// Typed from 00c201d0
/// `NiPSysBoxEmitter::ComputeVolumeInitialPositionAndVelocity` (`thiscall`, `RET 0xc`: the
/// transform, the position, the velocity): three `rand()` fractions `r1`, `r2`, `r3` (in that order)
/// make the position `((r3 - 0.5) * width, (r2 - 0.5) * height, (r1 - 0.5) * depth)`, put through
/// the transform; the velocity is turned by its rotation.
pub fn box_position_velocity(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    position: Ptr,
    velocity: Ptr,
) {
    if float_precision() {
        box_in::<f32>(e, this, transform, position, velocity);
    } else {
        box_in::<f64>(e, this, transform, position, velocity);
    }
}

fn box_in<R: Real>(e: &mut Engine, this: Ptr, transform: Ptr, position: Ptr, velocity: Ptr) {
    let at = this.addr();
    let first = random_unit::<R>(e);
    let second = random_unit::<R>(e);
    let third = random_unit::<R>(e);
    let half = double::<R>(e, HALF);
    let x = ((R::load(third) - half) * ld::<R>(e, at + BOX_WIDTH)).store();
    let y = ((R::load(second) - half) * ld::<R>(e, at + BOX_HEIGHT)).store();
    let z = ((R::load(first) - half) * ld::<R>(e, at + BOX_DEPTH)).store();
    let p = position.addr();
    e.mem.set_u32(p, x);
    e.mem.set_u32(p.wrapping_add(4), y);
    e.mem.set_u32(p.wrapping_add(8), z);
    transform_position(e, transform, position, true);
    turn_velocity::<R>(e, transform, velocity);
}

// Typed from 00c1fe20
/// `NiPSysSphereEmitter::ComputeVolumeInitialPositionAndVelocity` (`thiscall`, `RET 0xc`): a random
/// point in the sphere: the radius times `rand()/32767`, two angles `2π * rand()/32767` turned into
/// table indices; the position `(B[i1] * r * A[i2], r * A[i2] * A[i1], r * B[i2])` put through the
/// transform; the velocity turned by its rotation.
pub fn sphere_position_velocity(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    position: Ptr,
    velocity: Ptr,
) {
    if float_precision() {
        sphere_in::<f32>(e, this, transform, position, velocity);
    } else {
        sphere_in::<f64>(e, this, transform, position, velocity);
    }
}

fn sphere_in<R: Real>(e: &mut Engine, this: Ptr, transform: Ptr, position: Ptr, velocity: Ptr) {
    let unit = random_unit::<R>(e);
    let radius = (ld::<R>(e, this.addr() + SPHERE_RADIUS) * R::load(unit)).store();
    let two_pi = R::load(e.global::<u32>(SPHERE_TWO_PI));
    let unit = random_unit::<R>(e);
    let first_angle = (two_pi * R::load(unit)).store();
    let second_unit = random_unit::<R>(e);
    // `FLD 2π; FLD ST0; FDIVR 512.0`: the scale stays on the stack.
    let scale = double::<R>(e, TABLE_SIZE) / two_pi;
    let first = table_index(e, R::load(first_angle) * scale);
    let a_first = quiet(entry(e, TABLE_A, first));
    let second_angle = (two_pi * R::load(second_unit)).store();
    let second = table_index(e, scale * R::load(second_angle));
    let a_second = quiet(entry(e, TABLE_A, second));
    let b_second = quiet(entry(e, TABLE_B, second));
    let r = R::load(radius);
    let ring = R::load(a_second) * r;
    let b_first = R::load(entry(e, TABLE_B, first));
    let p = position.addr();
    e.mem.set_u32(p, (b_first * ring).store());
    e.mem
        .set_u32(p.wrapping_add(4), (ring * R::load(a_first)).store());
    e.mem
        .set_u32(p.wrapping_add(8), (r * R::load(b_second)).store());
    transform_position(e, transform, position, false);
    turn_velocity::<R>(e, transform, velocity);
}

// Typed from 00c1fa50
/// `NiPSysCylinderEmitter::ComputeVolumeInitialPositionAndVelocity` (`thiscall`, `RET 0xc`): a point
/// in the cylinder: the distance `radius * rand()/32767`, the angle `2π * rand()/32767` as a table
/// index, `x` the distance times the `B` entry, `y` times the `A` entry, `z` `(rand()/32767 - 0.5) *
/// height`; the point put through the transform; the velocity turned by its rotation.
pub fn cylinder_position_velocity(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    position: Ptr,
    velocity: Ptr,
) {
    if float_precision() {
        cylinder_in::<f32>(e, this, transform, position, velocity);
    } else {
        cylinder_in::<f64>(e, this, transform, position, velocity);
    }
}

fn cylinder_in<R: Real>(e: &mut Engine, this: Ptr, transform: Ptr, position: Ptr, velocity: Ptr) {
    let at = this.addr();
    let unit = random_unit::<R>(e);
    let distance = (ld::<R>(e, at + CYLINDER_RADIUS) * R::load(unit)).store();
    let unit = random_unit::<R>(e);
    let two_pi = R::load(e.global::<u32>(CYLINDER_TWO_PI));
    let angle = (two_pi * R::load(unit)).store();
    let scale = double::<R>(e, TABLE_SIZE) / two_pi;
    let index = table_index(e, scale * R::load(angle));
    let a = quiet(entry(e, TABLE_A, index));
    let b = R::load(entry(e, TABLE_B, index));
    let distance = R::load(distance);
    let p = position.addr();
    e.mem.set_u32(p, (b * distance).store());
    e.mem
        .set_u32(p.wrapping_add(4), (distance * R::load(a)).store());
    let unit = random_unit::<R>(e);
    let half = double::<R>(e, HALF);
    let z = ((R::load(unit) - half) * ld::<R>(e, at + CYLINDER_HEIGHT)).store();
    e.mem.set_u32(p.wrapping_add(8), z);
    transform_position(e, transform, position, false);
    turn_velocity::<R>(e, transform, velocity);
}
