//! A particle shader property's methods the linker placed in `run_00ba6cf0.cpp`: the geometry
//! setter and the birth-time shift `ResetAlphaTimer` calls.
//!
//! Floats: the shift does the exe's operations in its order over [`Real`] (the family is
//! [`Threads::Both`](engine_core::typed::Threads)), so each rounds as the running thread's x87 does.

use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The particle count (`00ba52d0`, `cdecl`, no arguments: the word at `012003ec`).
const PARTICLE_COUNT: u32 = 0x00ba_52d0;
/// The `double` `FLT_MAX` (`010231b0`) that marks an unused particle's `fXPos`.
const UNUSED_MARK: u32 = 0x0102_31b0;
/// `ParticleShader::ParticleData`: `fXPos` +0, `fBirthTime` +0xc; 0x30 bytes each.
const PARTICLE_SIZE: u32 = 0x30;
const BIRTH_TIME: u32 = 0xc;
/// `ParticleShaderProperty`: `pInstanceData` +0x60, `fTimer` +0x104.
const INSTANCE_DATA: u32 = 0x60;
const TIMER: u32 = 0x104;

// Typed from 00ba6ce0
/// `thiscall(property, geometry)`: stores the geometry at +0x12c and answers true.
pub fn set_geometry(e: &mut Engine, this: Ptr, geometry: u32) -> bool {
    e.mem.set_u32(this.addr() + 0x12c, geometry);
    true
}

/// `fBirthTime += delta` for the particle at `particle` unless its `fXPos` equals the unused mark
/// (an ordered equal; a NaN counts as not equal); `delta_first` says whether the exe adds as
/// `FLD delta; FADD [birth]` (else `FLD [birth]; FADD ST0,ST2`).
fn shift_birth_time<R: Real>(
    e: &mut Engine,
    particle: u32,
    delta: R,
    mark: f64,
    delta_first: bool,
) {
    let x = f64::from(f32::from_bits(e.mem.u32(particle)));
    if x == mark {
        return;
    }
    let birth = e.mem.u32(particle.wrapping_add(BIRTH_TIME));
    let sum = if delta_first {
        delta + R::load(birth)
    } else {
        R::load(birth) + delta
    };
    e.mem
        .set_u32(particle.wrapping_add(BIRTH_TIME), sum.store());
}

fn shift_body<R: Real>(e: &mut Engine, this: Ptr, time_bits: u32) {
    let base = this.addr();
    let delta = R::load(time_bits) - R::load(e.mem.u32(base + TIMER));
    let delta = R::load(delta.store());
    let count = e.call(PARTICLE_COUNT, &args![]).i32();
    let mark = e.mem.f64(UNUSED_MARK);
    let mut done = 0i32;
    if count >= 4 {
        let groups = ((count as u32).wrapping_sub(4) >> 2).wrapping_add(1);
        done = groups.wrapping_mul(4) as i32;
        let mut offset = 0u32;
        for _ in 0..groups {
            for particle in 0..4u32 {
                let data = e.mem.u32(base + INSTANCE_DATA);
                let at = data
                    .wrapping_add(offset)
                    .wrapping_add(particle * PARTICLE_SIZE);
                shift_birth_time::<R>(e, at, delta, mark, true);
            }
            offset = offset.wrapping_add(4 * PARTICLE_SIZE);
        }
    }
    if done < count {
        let mut offset = (done as u32).wrapping_mul(PARTICLE_SIZE);
        for _ in 0..count.wrapping_sub(done) {
            let data = e.mem.u32(base + INSTANCE_DATA);
            shift_birth_time::<R>(e, data.wrapping_add(offset), delta, mark, false);
            offset = offset.wrapping_add(PARTICLE_SIZE);
        }
    }
    e.mem
        .set_u32(base + TIMER, engine_core::x87::x87_quiet_bits(time_bits));
}

// Typed from 00ba6cf0
/// `thiscall(property, time)`: moves every used particle's birth time by `delta = time - fTimer`
/// (stored as a float), four at a time while at least four are left, then one at a time; then
/// `fTimer` becomes `time`.
pub fn shift_birth_times(e: &mut Engine, this: Ptr, time: f32) {
    if crate::native::float_precision() {
        shift_body::<f32>(e, this, time.to_bits());
    } else {
        shift_body::<f64>(e, this, time.to_bits());
    }
}
