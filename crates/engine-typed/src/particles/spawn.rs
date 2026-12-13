//! `NiPSysSpawnModifier`'s functions: its RTTI, creation function, clone, equality, load, save and
//! viewer strings, the two matrix sums the spawn turn uses, and the spawning itself (the count
//! rolled per particle, and one particle spawned from another, turned into the target's space).
//!
//! **Floats.** Over [`Real`] at the running thread's precision (ADR-0014): the exe keeps products
//! and sums in x87 registers between float stores; the square roots go through the exe's helper
//! (`00ec6040`) as the translation does.

#![allow(clippy::too_many_arguments)]

use super::shared::{push_viewer_string, stream_read, stream_write};
use super::FAMILY;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysSpawnModifier` (Xbox PDB) fields, floats as their bits: the spawn generations (+0x18),
/// the percentage spawned (+0x1c), the minimum and maximum counts to spawn (+0x20, +0x22), the
/// speed chaos (+0x24), the direction chaos (+0x28), the life span (+0x2c) and its variation
/// (+0x30).
const NUM_SPAWN_GENERATIONS: u32 = 0x18;
const PERCENTAGE_SPAWNED: u32 = 0x1c;
const MIN_NUM_TO_SPAWN: u32 = 0x20;
const MAX_NUM_TO_SPAWN: u32 = 0x22;
const SPAWN_SPEED_CHAOS: u32 = 0x24;
const SPAWN_DIR_CHAOS: u32 = 0x28;
const LIFE_SPAN: u32 = 0x2c;
const LIFE_SPAN_VAR: u32 = 0x30;
/// `NiPSysModifier`'s target (+0x10) and the modifier's `SpawnParticle` slot (+0xa8).
const MODIFIER_TARGET: u32 = 0x10;
const SLOT_SPAWN_PARTICLE: u32 = 0xa8;
/// A particle system's world transform (+0x68, 13 words) and model data (+0xb8).
const SYSTEM_WORLD: u32 = 0x68;
const SYSTEM_DATA: u32 = 0xb8;
/// A particle's info: 0x1c bytes, the velocity, the age (+0x0c), the life span (+0x10), the last
/// update (+0x14) and the generation (+0x18).
const INFO_SIZE: u32 = 0x1c;
/// The data's particle info array (+0x70).
const DATA_INFO: u32 = 0x70;
const INFO_GENERATION: u32 = 0x18;
/// The data's `AddParticle` slot (+0xa8) and the `u16` `INVALID_PARTICLE` (`010be248`).
const ADD_PARTICLE_SLOT: u32 = 0xa8;
const NO_PARTICLE: u32 = 0x010b_e248;
/// `InitializeNewParticle` (`00c1aee0`).
const INITIALIZE_NEW_PARTICLE: u32 = 0x00c1_aee0;
/// The class's vtable and its `NiRTTI` record.
const VTABLE: u32 = 0x010b_e124;
const RTTI: u32 = 0x0120_2550;
/// The Ni allocation (`00aa13e0`), the modifier's constructor (`00c31720`), member copy
/// (`00c31780`) and `LoadBinary` (`00c318b0`), `IsEqual` (`00c31830`), `SaveBinary`
/// (`00c31950`) and `GetViewerStrings` (`00c319e0`).
const NI_NEW: u32 = 0x00aa_13e0;
const MODIFIER_CONSTRUCTOR: u32 = 0x00c3_1720;
const MODIFIER_COPY_MEMBERS: u32 = 0x00c3_1780;
const MODIFIER_LOAD_BINARY: u32 = 0x00c3_18b0;
const MODIFIER_IS_EQUAL: u32 = 0x00c3_1830;
const MODIFIER_SAVE_BINARY: u32 = 0x00c3_1950;
const MODIFIER_GET_VIEWER_STRINGS: u32 = 0x00c3_19e0;
/// `_rand` (`00ecadb8`), `_ftol2` (`00ec62c0`), the square-root helper (`00ec6040`) and `_CIfmod`
/// (`00ec913a`).
const RAND: u32 = 0x00ec_adb8;
const FTOL: u32 = 0x00ec_62c0;
const SQRT: u32 = 0x00ec_6040;
const CI_FMOD: u32 = 0x00ec_913a;
/// `NiMatrix3::operator*(NiPoint3)` (`00524c40`), `NiMatrix3::operator*(float)` (`00a85520`),
/// `NiMatrix3::operator*(NiMatrix3)` (`0043f8d0`) and the matrix-from-three-points builder
/// (`00476980`).
const MATRIX_TIMES_POINT: u32 = 0x0052_4c40;
const MATRIX_TIMES_SCALAR: u32 = 0x00a8_5520;
const MATRIX_TIMES_MATRIX: u32 = 0x0043_f8d0;
const MATRIX_FROM_POINTS: u32 = 0x0047_6980;
/// `NiTransform::Invert` (`004b4880`).
const TRANSFORM_INVERT: u32 = 0x004b_4880;
/// `double` constants: 32767.0, 1.0, 0.5, 0.0, π, 512.0; `float` constants: 0.5, 2π,
/// 0.0001 and -1.0.
const RAND_MAX: u32 = 0x0102_9790;
const ONE_DOUBLE: u32 = 0x0101_2070;
const HALF_DOUBLE: u32 = 0x0101_1588;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const PI_DOUBLE: u32 = 0x0101_ff40;
const TABLE_SIZE: u32 = 0x0102_8338;
const HALF_FLOAT: u32 = 0x0101_6248;
const TWO_PI: u32 = 0x011a_eb34;
const EPSILON: u32 = 0x010c_09c0;
const MINUS_ONE: u32 = 0x0101_2054;
/// The two 512-entry float tables and the identity matrix (`011a9448`, nine floats).
const TABLE_A: u32 = 0x011f_52e0;
const TABLE_B: u32 = 0x011f_4ae0;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
/// `NiGetViewerString` (`00a7d330`) and its `unsigned short` (`00a7d490`) and `float`
/// (`00a7d550`) overloads.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_U16: u32 = 0x00a7_d490;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
/// The viewer-string names.
const NAME_GENERATIONS: u32 = 0x010b_e230;
const NAME_PERCENTAGE: u32 = 0x010b_e21c;
const NAME_MIN: u32 = 0x010b_e208;
const NAME_MAX: u32 = 0x010b_e1f4;
const NAME_SPEED_CHAOS: u32 = 0x010b_e1e0;
const NAME_DIR_CHAOS: u32 = 0x010b_e1d0;
const NAME_LIFE_SPAN: u32 = 0x010b_df44;
const NAME_LIFE_SPAN_VARIATION: u32 = 0x010b_df30;

// Typed from 00c23ce0
/// `NiPSysSpawnModifier::GetRTTI`: the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c23b20
/// The `NiPSysSpawnModifier` creation function: 0x34 bytes from the Ni allocator (null when it
/// fails), the modifier constructor, then the vtable, a percentage of 1, zero chaos and life span,
/// one generation and one to one particles.
pub fn factory(e: &mut Engine) -> Ptr {
    let block = e.call(NI_NEW, &args![0x34u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    let object = Ptr::new(block);
    e.call(MODIFIER_CONSTRUCTOR, &args![object]);
    e.mem.set_u32(block + PERCENTAGE_SPAWNED, 1.0f32.to_bits());
    e.mem.set_u32(block + SPAWN_SPEED_CHAOS, 0);
    e.mem.set_u32(block + SPAWN_DIR_CHAOS, 0);
    e.mem.set_u16(block + NUM_SPAWN_GENERATIONS, 1);
    e.mem.set_u32(block + LIFE_SPAN, 0);
    e.mem.set_u32(block, VTABLE);
    e.mem.set_u32(block + LIFE_SPAN_VAR, 0);
    e.mem.set_u16(block + MIN_NUM_TO_SPAWN, 1);
    e.mem.set_u16(block + MAX_NUM_TO_SPAWN, 1);
    object
}

// Typed from 00c23b70
/// `NiPSysSpawnModifier::IsEqual`: the modifier comparison, then the generations, the percentage
/// (float, NaN unequal), the minimum and maximum counts, both chaos values, the life span and its
/// variation.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(MODIFIER_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let float_equal =
        |e: &Engine, off: u32| e.mem.f32(other.addr() + off) == e.mem.f32(this.addr() + off);
    e.mem.u16(other.addr() + NUM_SPAWN_GENERATIONS)
        == e.mem.u16(this.addr() + NUM_SPAWN_GENERATIONS)
        && float_equal(e, PERCENTAGE_SPAWNED)
        && e.mem.u16(other.addr() + MIN_NUM_TO_SPAWN) == e.mem.u16(this.addr() + MIN_NUM_TO_SPAWN)
        && e.mem.u16(other.addr() + MAX_NUM_TO_SPAWN) == e.mem.u16(this.addr() + MAX_NUM_TO_SPAWN)
        && float_equal(e, SPAWN_SPEED_CHAOS)
        && float_equal(e, SPAWN_DIR_CHAOS)
        && float_equal(e, LIFE_SPAN)
        && float_equal(e, LIFE_SPAN_VAR)
}

// Typed from 00c23c00
/// `NiMatrix3` sum: copies the nine floats of `this` into `result`, then adds `other` element by
/// element in place (the first sum's operands in the exe's order, then the rest's). Answers
/// `result`.
pub fn matrix3_add(e: &mut Engine, this: Ptr, result: Ptr, other: Ptr) -> Ptr {
    for i in 0..9 {
        let value = e.mem.u32(this.addr() + 4 * i);
        e.mem.set_u32(result.addr() + 4 * i, value);
    }
    let (r, o) = (result.addr(), other.addr());
    if float_precision() {
        matrix3_add_in::<f32>(e, r, o);
    } else {
        matrix3_add_in::<f64>(e, r, o);
    }
    result
}

/// [`matrix3_add`] in `R`.
fn matrix3_add_in<R: Real>(e: &mut Engine, r: u32, o: u32) {
    let sum = R::load(e.mem.u32(r)) + R::load(e.mem.u32(o));
    e.mem.set_u32(r, sum.store());
    for i in 1..9 {
        let sum = R::load(e.mem.u32(o + 4 * i)) + R::load(e.mem.u32(r + 4 * i));
        e.mem.set_u32(r + 4 * i, sum.store());
    }
}

// Typed from 00c23c70
/// `NiMatrix3` difference: copies `this` into `result`, then subtracts `other` element by element
/// in place. Answers `result`.
pub fn matrix3_subtract(e: &mut Engine, this: Ptr, result: Ptr, other: Ptr) -> Ptr {
    for i in 0..9 {
        let value = e.mem.u32(this.addr() + 4 * i);
        e.mem.set_u32(result.addr() + 4 * i, value);
    }
    let (r, o) = (result.addr(), other.addr());
    if float_precision() {
        matrix3_subtract_in::<f32>(e, r, o);
    } else {
        matrix3_subtract_in::<f64>(e, r, o);
    }
    result
}

/// [`matrix3_subtract`] in `R`.
fn matrix3_subtract_in<R: Real>(e: &mut Engine, r: u32, o: u32) {
    for i in 0..9 {
        let difference = R::load(e.mem.u32(r + 4 * i)) - R::load(e.mem.u32(o + 4 * i));
        e.mem.set_u32(r + 4 * i, difference.store());
    }
}

// Typed from 00c23d10
/// `NiPSysSpawnModifier::CreateClone`: a 0x34-byte object from the Ni allocator (constructed to
/// the defaults, or null when it fails), the modifier member copy into it (which still runs for a
/// null clone), then every field (the floats quieted). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = e.call(NI_NEW, &args![0x34u32]).u32();
    if block != 0 {
        e.call(MODIFIER_CONSTRUCTOR, &args![block]);
        let zero = 0.0f32.to_bits();
        e.mem.set_u32(block + PERCENTAGE_SPAWNED, 1.0f32.to_bits());
        e.mem.set_u32(block + SPAWN_SPEED_CHAOS, zero);
        e.mem.set_u32(block + SPAWN_DIR_CHAOS, zero);
        e.mem.set_u32(block, VTABLE);
        e.mem.set_u32(block + LIFE_SPAN, zero);
        e.mem.set_u16(block + NUM_SPAWN_GENERATIONS, 1);
        e.mem.set_u32(block + LIFE_SPAN_VAR, zero);
        e.mem.set_u16(block + MIN_NUM_TO_SPAWN, 1);
        e.mem.set_u16(block + MAX_NUM_TO_SPAWN, 1);
    }
    e.call(MODIFIER_COPY_MEMBERS, &args![this, block, process]);
    let copy_float = |e: &mut Engine, field: u32| {
        let value = super::data::quiet(e.mem.u32(this.addr() + field));
        e.mem.set_u32(block.wrapping_add(field), value);
    };
    let generations = e.mem.u16(this.addr() + NUM_SPAWN_GENERATIONS);
    e.mem
        .set_u16(block.wrapping_add(NUM_SPAWN_GENERATIONS), generations);
    copy_float(e, PERCENTAGE_SPAWNED);
    let min = e.mem.u16(this.addr() + MIN_NUM_TO_SPAWN);
    e.mem.set_u16(block.wrapping_add(MIN_NUM_TO_SPAWN), min);
    let max = e.mem.u16(this.addr() + MAX_NUM_TO_SPAWN);
    e.mem.set_u16(block.wrapping_add(MAX_NUM_TO_SPAWN), max);
    for field in [SPAWN_SPEED_CHAOS, SPAWN_DIR_CHAOS, LIFE_SPAN, LIFE_SPAN_VAR] {
        copy_float(e, field);
    }
    Ptr::new(block)
}

// Typed from 00c247f0
/// `NiPSysSpawnModifier::LoadBinary`: the modifier's `LoadBinary`, then the generations (2 bytes),
/// percentage (4), minimum and maximum counts (2 each), speed and direction chaos, life span and
/// its variation (4 each). The component-size word is the stream argument's stack word.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let s = stream.addr();
    e.call(MODIFIER_LOAD_BINARY, &args![this, s]);
    e.with_stack(4, |e, slot| {
        for (off, size) in [
            (NUM_SPAWN_GENERATIONS, 2u32),
            (PERCENTAGE_SPAWNED, 4),
            (MIN_NUM_TO_SPAWN, 2),
            (MAX_NUM_TO_SPAWN, 2),
            (SPAWN_SPEED_CHAOS, 4),
            (SPAWN_DIR_CHAOS, 4),
            (LIFE_SPAN, 4),
            (LIFE_SPAN_VAR, 4),
        ] {
            stream_read(e, s, this.addr() + off, size, size, slot.addr());
        }
    });
}

// Typed from 00c24920
/// `NiPSysSpawnModifier::SaveBinary`: the modifier part, then the generations (2 bytes),
/// percentage (4), minimum and maximum counts (2 each), both chaos values, the life span and its
/// variation (4 each), through the stream's output; the count word is the argument slot.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(MODIFIER_SAVE_BINARY, &args![this, stream]);
    e.with_stack(4, |e, count| {
        for (off, size) in [
            (NUM_SPAWN_GENERATIONS, 2u32),
            (PERCENTAGE_SPAWNED, 4),
            (MIN_NUM_TO_SPAWN, 2),
            (MAX_NUM_TO_SPAWN, 2),
            (SPAWN_SPEED_CHAOS, 4),
            (SPAWN_DIR_CHAOS, 4),
            (LIFE_SPAN, 4),
            (LIFE_SPAN_VAR, 4),
        ] {
            stream_write(e, stream.addr(), this.addr() + off, size, count.addr());
        }
    });
}

// Typed from 00c24a50
/// `NiPSysSpawnModifier::GetViewerStrings`: the modifier strings, then the class name and every
/// field (counts zero-extended through the `unsigned short` overload, floats quieted), each
/// appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(MODIFIER_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let count = |e: &mut Engine, name: u32, off: u32| {
        let value = u32::from(e.mem.u16(this.addr() + off));
        e.call(NI_GET_VIEWER_STRING_U16, &args![name, value]).u32()
    };
    let float = |e: &mut Engine, name: u32, off: u32| {
        let value = super::data::quiet(e.mem.u32(this.addr() + off));
        e.call(NI_GET_VIEWER_STRING_FLOAT, &args![name, value])
            .u32()
    };
    let text = count(e, NAME_GENERATIONS, NUM_SPAWN_GENERATIONS);
    push_viewer_string(e, strings, text);
    let text = float(e, NAME_PERCENTAGE, PERCENTAGE_SPAWNED);
    push_viewer_string(e, strings, text);
    let text = count(e, NAME_MIN, MIN_NUM_TO_SPAWN);
    push_viewer_string(e, strings, text);
    let text = count(e, NAME_MAX, MAX_NUM_TO_SPAWN);
    push_viewer_string(e, strings, text);
    for (name, off) in [
        (NAME_SPEED_CHAOS, SPAWN_SPEED_CHAOS),
        (NAME_DIR_CHAOS, SPAWN_DIR_CHAOS),
        (NAME_LIFE_SPAN, LIFE_SPAN),
        (NAME_LIFE_SPAN_VARIATION, LIFE_SPAN_VAR),
    ] {
        let text = float(e, name, off);
        push_viewer_string(e, strings, text);
    }
}

/// The low 16 bits of a chopped integer (the exe's 16-bit count).
#[allow(clippy::cast_possible_truncation)]
fn low_u16(value: i32) -> u16 {
    value as u16
}

/// `rand() / 32767.0` stored as a float, in `R`.
fn random_unit<R: Real>(e: &mut Engine) -> u32 {
    let r = e.call(RAND, &args![]).i32();
    let rand_max = R::narrow(e.global::<f64>(RAND_MAX));
    (R::narrow(f64::from(r)) / rand_max).store()
}

// Typed from 00c23db0
/// `NiPSysSpawnModifier::SpawnParticles`: when particle `index`'s generation (its info's +0x18) is
/// below `m_usNumSpawnGenerations` and `m_fPercentageSpawned` is not below `rand()/32767` (a NaN
/// passes), it spawns `min + chop((max - min) * rand()/32767)` particles, one more when the
/// fraction is above 0.5, at least one (a 16-bit count of 0 becomes 1), each through the
/// `SpawnParticle` slot (+0xa8) with both floats quieted, the index word and the system.
pub fn spawn_particles(e: &mut Engine, this: Ptr, time: u32, age: u32, index: u32, system: Ptr) {
    if float_precision() {
        spawn_particles_in::<f32>(e, this, time, age, index, system);
    } else {
        spawn_particles_in::<f64>(e, this, time, age, index, system);
    }
}

/// [`spawn_particles`] in `R`.
fn spawn_particles_in<R: Real>(
    e: &mut Engine,
    this: Ptr,
    time: u32,
    age: u32,
    index: u32,
    system: Ptr,
) {
    let data = e.mem.u32(system.addr() + SYSTEM_DATA);
    let infos = e.mem.u32(data + DATA_INFO);
    let generation = e
        .mem
        .u16(infos.wrapping_add((index & 0xffff) * INFO_SIZE) + INFO_GENERATION);
    if generation >= e.mem.u16(this.addr() + NUM_SPAWN_GENERATIONS) {
        return;
    }
    let roll = random_unit::<R>(e);
    let percentage = R::load(e.mem.u32(this.addr() + PERCENTAGE_SPAWNED));
    if percentage < R::load(roll) {
        return;
    }
    let roll = random_unit::<R>(e);
    let min = u32::from(e.mem.u16(this.addr() + MIN_NUM_TO_SPAWN));
    let max = u32::from(e.mem.u16(this.addr() + MAX_NUM_TO_SPAWN));
    let range = max.wrapping_sub(min) as i32;
    let scaled = (R::narrow(f64::from(range)) * R::load(roll)).store();
    let scaled = R::load(scaled);
    let mut extra = u32::from(low_u16(engine_core::x87::fistp_chop(scaled.wide())));
    let fraction = e.call(CI_FMOD, &args![scaled.wide(), 1.0f64]).f64();
    let fraction = R::load(R::narrow(fraction).store());
    let half = R::load(e.global::<u32>(HALF_FLOAT));
    if fraction > half {
        extra += 1;
    }
    let mut count = min.wrapping_add(extra) & 0xffff;
    if count == 0 {
        count = 1;
    }
    let time = super::data::quiet(time);
    let age = super::data::quiet(age);
    for _ in 0..count {
        e.vcall(
            this.addr(),
            SLOT_SPAWN_PARTICLE,
            &args![time, age, index, system],
        );
    }
}

// Typed from 00c23ee0
/// `NiPSysSpawnModifier::SpawnParticle`: spawns one particle from particle `index` of `system`
/// into the modifier's target system.
///
/// - The old particle's position (vertex) and velocity are read; when `system` is not the target,
///   both are turned by `system`'s world rotation and then by the inverse of the target's world
///   transform (`NiTransform::Invert`; positions through `00524c40`, velocities inline).
/// - The target's data adds a particle (slot +0xa8); 0xffff ends it.
/// - The speed is `|v| * (1 + speedChaos * rand()/32767)`; a random direction is built from two
///   table-indexed angles (`dirChaos * rand()/32767 * π` and `2π * rand()/32767`), then turned by
///   the rotation taking the z axis to the old velocity, built from the skew matrix of the
///   velocity (Rodrigues' form) when the cross product's check value is outside ±0.0001, the flip
///   matrix when the velocity points straight down, the identity otherwise; the result times the
///   speed is the new velocity.
/// - Age `time - age`, life span `lifeSpan + (rand()/32767 - 0.5) * lifeSpanVar`, generation + 1,
///   last update `time - age`; position, colour, radius, size, rotation angle and speed and axis
///   copied where both systems have them; then `InitializeNewParticle`.
///
/// The locals live in a frame laid out as the exe's (offsets from the stack pointer after the
/// prologue), since the matrix helpers take their addresses.
pub fn spawn_particle(e: &mut Engine, this: Ptr, time: u32, age: u32, index: u32, system: Ptr) {
    if float_precision() {
        spawn_particle_in::<f32>(e, this, time, age, index, system);
    } else {
        spawn_particle_in::<f64>(e, this, time, age, index, system);
    }
}

/// [`spawn_particle`] in `R`.
fn spawn_particle_in<R: Real>(
    e: &mut Engine,
    this: Ptr,
    time: u32,
    age: u32,
    index: u32,
    system: Ptr,
) {
    let old = index & 0xffff;
    e.with_stack(0x1a4, |e, frame| {
        let f = frame.addr();
        let ld = |e: &Engine, off: u32| R::load(e.mem.u32(f + off));
        let m32 = |e: &Engine, off: u32| R::load(e.mem.u32(f + off));
        let put = |e: &mut Engine, off: u32, value: R| e.mem.set_u32(f + off, value.store());
        let copy = |e: &mut Engine, to: u32, from: u32, words: u32| {
            for i in 0..words {
                let value = e.mem.u32(from + 4 * i);
                e.mem.set_u32(to + 4 * i, value);
            }
        };
        let r = |e: &Engine, i: u32| R::load(e.mem.u32(f + 0xd0 + 4 * i));
        let data = e.mem.u32(system.addr() + SYSTEM_DATA);
        let old_colors = e.mem.u32(data + 0x28);
        let old_radii = e.mem.u32(data + 0x4c);
        let old_sizes = e.mem.u32(data + 0x54);
        let old_angles = e.mem.u32(data + 0x5c);
        let old_axes = e.mem.u32(data + 0x60);
        let old_speeds = e.mem.u32(data + 0x74);
        let old_vertices = e.mem.u32(data + 0x20);
        let old_info = e.mem.u32(data + 0x70).wrapping_add(old * INFO_SIZE);
        let old_vertex = old_vertices.wrapping_add(old * 12);
        copy(e, f + 0x3c, old_vertex, 3);
        let target = e.mem.u32(this.addr() + MODIFIER_TARGET);
        copy(e, f + 0x24, old_info, 3);
        if system.addr() != target {
            copy(e, f + 0xd0, system.addr() + SYSTEM_WORLD, 13);
            let turned = e
                .call(MATRIX_TIMES_POINT, &args![f + 0xd0, f + 0x4c, f + 0x3c])
                .u32();
            copy(e, f + 0x3c, turned, 3);
            let (v0, v1, v2) = (ld(e, 0x24), ld(e, 0x28), ld(e, 0x2c));
            copy(e, f + 0x128, target + SYSTEM_WORLD, 13);
            let x = r(e, 2) * v2 + (r(e, 0) * v0 + r(e, 1) * v1);
            put(e, 0x18, x);
            let y = (r(e, 4) * v1 + r(e, 3) * v0) + r(e, 5) * v2;
            put(e, 0x1c, y);
            let z = (v0 * r(e, 6) + v1 * r(e, 7)) + v2 * m32(e, 0xf0);
            put(e, 0x20, z);
            e.call(TRANSFORM_INVERT, &args![f + 0x128, f + 0xd0]);
            let turned = e
                .call(MATRIX_TIMES_POINT, &args![f + 0xd0, f + 0x4c, f + 0x3c])
                .u32();
            let (vx, vy, vz) = (ld(e, 0x18), ld(e, 0x1c), ld(e, 0x20));
            let x = r(e, 2) * vz + (r(e, 1) * vy + vx * m32(e, 0xd0));
            copy(e, f + 0x3c, turned, 3);
            put(e, 0x18, x);
            copy(e, f + 0x24, f + 0x18, 1);
            let y = (r(e, 3) * vx + r(e, 4) * vy) + r(e, 5) * vz;
            put(e, 0x1c, y);
            copy(e, f + 0x28, f + 0x1c, 1);
            let z = vz * r(e, 8) + (vy * r(e, 7) + vx * r(e, 6));
            put(e, 0x20, z);
            copy(e, f + 0x2c, f + 0x20, 1);
        }
        let target = e.mem.u32(this.addr() + MODIFIER_TARGET);
        let new_data = e.mem.u32(target + SYSTEM_DATA);
        let new_index = e.vcall(new_data, ADD_PARTICLE_SLOT, &args![]).u32() & 0xffff;
        if new_index == u32::from(e.global::<u16>(NO_PARTICLE)) {
            return;
        }
        put(e, 0x34, R::load(time) - R::load(age));
        let new_info = e
            .mem
            .u32(new_data + 0x70)
            .wrapping_add(new_index * INFO_SIZE);
        let new_vertices = e.mem.u32(new_data + 0x20);
        let new_colors = e.mem.u32(new_data + 0x28);
        let new_radii = e.mem.u32(new_data + 0x4c);
        let new_sizes = e.mem.u32(new_data + 0x54);
        let new_angles = e.mem.u32(new_data + 0x5c);
        let new_axes = e.mem.u32(new_data + 0x60);
        let new_speeds = e.mem.u32(new_data + 0x74);
        let (v0, v1, v2) = (ld(e, 0x24), ld(e, 0x28), ld(e, 0x2c));
        let planar = v1 * v1 + v0 * v0;
        e.mem.set_u64(f + 0x7c, planar.wide().to_bits());
        put(e, 0x30, planar + v2 * v2);
        let root = e.call(SQRT, &args![ld(e, 0x30).wide()]).f64();
        put(e, 0x30, R::narrow(root));
        let speed_roll = random_unit::<R>(e);
        let speed_chaos = R::load(e.mem.u32(this.addr() + SPAWN_SPEED_CHAOS));
        let chaos = (speed_chaos * R::load(speed_roll)).store();
        let one = R::narrow(e.global::<f64>(ONE_DOUBLE));
        put(
            e,
            0x90,
            (R::load(chaos) + one) * R::load(e.mem.u32(f + 0x30)),
        );
        let dir_roll = random_unit::<R>(e);
        let dir_chaos = R::load(e.mem.u32(this.addr() + SPAWN_DIR_CHAOS));
        let pi = R::narrow(e.global::<f64>(PI_DOUBLE));
        put(e, 0x48, (dir_chaos * R::load(dir_roll)) * pi);
        let turn_roll = random_unit::<R>(e);
        let two_pi = R::load(e.global::<u32>(TWO_PI));
        let table_size = R::narrow(e.global::<f64>(TABLE_SIZE));
        let scale = table_size / two_pi;
        let first = e.call(FTOL, &args![(ld(e, 0x48) * scale).wide()]).u32() & 0x1ff;
        let a_first = super::data::quiet(e.global::<u32>(TABLE_A + 4 * first));
        e.mem.set_u32(f + 0x14, a_first);
        put(e, 0x48, two_pi * R::load(turn_roll));
        let second = e.call(FTOL, &args![(scale * m32(e, 0x48)).wide()]).u32() & 0x1ff;
        let b_second = R::load(e.global::<u32>(TABLE_B + 4 * second));
        let a1 = ld(e, 0x14);
        put(e, 0x18, b_second * a1);
        put(e, 0x1c, a1 * R::load(e.global::<u32>(TABLE_A + 4 * second)));
        let b_first = super::data::quiet(e.global::<u32>(TABLE_B + 4 * first));
        e.mem.set_u32(f + 0x20, b_first);
        for i in 0..9 {
            let value = e.mem.u32(IDENTITY_MATRIX + 4 * i);
            e.mem.set_u32(f + 0x104 + 4 * i, value);
        }
        put(e, 0x14, -v0);
        let minus_x = ld(e, 0x14);
        put(e, 0x4c, minus_x);
        put(e, 0x50, -v1);
        for off in [0x58, 0x64, 0x5c, 0x68] {
            put(e, off, R::ZERO);
        }
        put(e, 0x70, v0);
        put(e, 0x74, v1);
        copy(e, f + 0x60, f + 0x4c, 1);
        copy(e, f + 0x6c, f + 0x50, 1);
        put(e, 0x78, R::ZERO);
        put(e, 0x50, minus_x);
        let (dx, dy, dz) = (ld(e, 0x18), ld(e, 0x1c), ld(e, 0x20));
        put(e, 0x24, dy * v2 - dz * v1);
        put(e, 0x28, dz * v0 - dx * v2);
        put(e, 0x2c, dx * v1 - v0 * dy);
        let zero = R::narrow(e.global::<f64>(ZERO_DOUBLE));
        let dot =
            (v1 * ld(e, 0x24) + ld(e, 0x28) * R::load(e.mem.u32(f + 0x50))) + ld(e, 0x2c) * zero;
        put(e, 0x14, dot);
        let dot = ld(e, 0x14);
        let epsilon = R::load(e.global::<u32>(EPSILON));
        let rotation = if epsilon < dot || -dot > epsilon {
            let len = ld(e, 0x30);
            put(e, 0x14, R::ONE / len);
            let inverse = e.mem.u32(f + 0x14);
            let planar = R::narrow(f64::from_bits(e.mem.u64(f + 0x7c)));
            put(e, 0x14, (ld(e, 0x30) - v2) / planar);
            let factor = e.mem.u32(f + 0x14);
            if epsilon < dot {
                let scaled = e
                    .call(MATRIX_TIMES_SCALAR, &args![f + 0x58, f + 0x180, factor])
                    .ptr::<()>();
                let sum = typed_call!(
                    FAMILY,
                    0x00c2_3c00,
                    matrix3_add(e, Ptr::new(f + 0x104), Ptr::new(f + 0x15c), scaled)
                );
                let product = e
                    .call(MATRIX_TIMES_MATRIX, &args![f + 0x58, f + 0x128, sum])
                    .u32();
                let scaled = e
                    .call(MATRIX_TIMES_SCALAR, &args![product, f + 0x58, inverse])
                    .ptr::<()>();
                typed_call!(
                    FAMILY,
                    0x00c2_3c00,
                    matrix3_add(e, Ptr::new(f + 0x104), Ptr::new(f + 0xd0), scaled)
                )
                .addr()
            } else {
                let scaled = e
                    .call(MATRIX_TIMES_SCALAR, &args![f + 0x58, f + 0x128, factor])
                    .ptr::<()>();
                let difference = typed_call!(
                    FAMILY,
                    0x00c2_3c70,
                    matrix3_subtract(e, Ptr::new(f + 0x104), Ptr::new(f + 0x15c), scaled)
                );
                let product = e
                    .call(MATRIX_TIMES_MATRIX, &args![f + 0x58, f + 0x180, difference])
                    .u32();
                let scaled = e
                    .call(MATRIX_TIMES_SCALAR, &args![product, f + 0xd0, inverse])
                    .ptr::<()>();
                typed_call!(
                    FAMILY,
                    0x00c2_3c70,
                    matrix3_subtract(e, Ptr::new(f + 0x104), Ptr::new(f + 0x58), scaled)
                )
                .addr()
            }
        } else if v2 < R::ZERO {
            let minus_one = super::data::quiet(e.global::<u32>(MINUS_ONE));
            e.mem.set_u32(f + 0x4c, 0);
            e.mem.set_u32(f + 0x50, 0);
            e.mem.set_u32(f + 0x54, minus_one);
            e.mem.set_u32(f + 0x28, minus_one);
            e.mem.set_u32(f + 0x7c, minus_one);
            for off in [0x24, 0x2c, 0x80, 0x84] {
                e.mem.set_u32(f + off, 0);
            }
            e.call(
                MATRIX_FROM_POINTS,
                &args![f + 0xd0, f + 0x7c, f + 0x24, f + 0x4c],
            )
            .u32()
        } else {
            0
        };
        if rotation != 0 {
            copy(e, f + 0x104, rotation, 9);
        }
        let speed = ld(e, 0x90);
        for i in 0..8 {
            put(e, 0x58 + 4 * i, ld(e, 0x104 + 4 * i) * speed);
        }
        put(e, 0x78, speed * m32(e, 0x124));
        let s = |e: &Engine, i: u32| ld(e, 0x58 + 4 * i);
        put(e, 0x18, s(e, 2) * dz + (s(e, 0) * dx + s(e, 1) * dy));
        copy(e, new_info, f + 0x18, 1);
        put(e, 0x1c, (s(e, 4) * dy + s(e, 3) * dx) + s(e, 5) * dz);
        copy(e, new_info + 4, f + 0x1c, 1);
        put(e, 0x20, dz * s(e, 8) + (dx * s(e, 6) + dy * s(e, 7)));
        copy(e, new_info + 8, f + 0x20, 1);
        let new_age = super::data::quiet(e.mem.u32(f + 0x34));
        e.mem.set_u32(new_info + 0xc, new_age);
        let life_roll = random_unit::<R>(e);
        e.mem.set_u32(f + 0x34, life_roll);
        let half = R::narrow(e.global::<f64>(HALF_DOUBLE));
        let life_span = (R::load(life_roll) - half)
            * R::load(e.mem.u32(this.addr() + LIFE_SPAN_VAR))
            + R::load(e.mem.u32(this.addr() + LIFE_SPAN));
        e.mem.set_u32(new_info + 0x10, life_span.store());
        let generation = e.mem.u16(old_info + 0x18).wrapping_add(1);
        e.mem.set_u16(new_info + 0x18, generation);
        let row = new_index * 12;
        copy(e, new_vertices.wrapping_add(row), f + 0x3c, 3);
        if old_colors != 0 && new_colors != 0 {
            copy(
                e,
                new_colors.wrapping_add(new_index << 4),
                old_colors.wrapping_add(old << 4),
                4,
            );
        }
        let copy_float = |e: &mut Engine, to: u32, from: u32| {
            let value = super::data::quiet(e.mem.u32(from.wrapping_add(old * 4)));
            e.mem.set_u32(to.wrapping_add(new_index * 4), value);
        };
        if old_radii != 0 && new_radii != 0 {
            copy_float(e, new_radii, old_radii);
        }
        if old_sizes != 0 && new_sizes != 0 {
            copy_float(e, new_sizes, old_sizes);
        }
        if old_angles != 0 && new_angles != 0 {
            copy_float(e, new_angles, old_angles);
            copy_float(e, new_speeds, old_speeds);
        }
        if old_axes != 0 && new_axes != 0 {
            copy(
                e,
                new_axes.wrapping_add(row),
                old_axes.wrapping_add(old * 12),
                3,
            );
        }
        let last_update = R::load(time) - R::load(e.mem.u32(new_info + 0xc));
        e.mem.set_u32(new_info + 0x14, last_update.store());
        let target = e.mem.u32(this.addr() + MODIFIER_TARGET);
        e.call(INITIALIZE_NEW_PARTICLE, &args![target, new_index]);
    });
}
