//! SpeedTree’s shared generator and its uniform distribution.

use engine_core::prelude::*;
use engine_core::typed_call;

use super::{random, FAMILY};

/// `_ftol2_sse` (`00ec62c0`): the float in ST0 truncated to an integer. The
/// uniform form takes it as an `f64` argument.
const FTOL: u32 = 0x00ec_62c0;
/// `__time64(0)` (LIBCMT, `cdecl`; the code keeps the low word of the
/// 64-bit result).
const TIME64: u32 = 0x00ec_adda;
/// `operator delete(pointer)` (`cdecl`).
const OPERATOR_DELETE: u32 = 0x0040_1030;

/// Byte flag: the shared generator has been seeded.
const SEEDED: u32 = 0x011f_8eb8;
/// The shared generator object `CIdvRandom::GetUniform` draws from.
const SHARED_RANDOM: u32 = 0x011f_8ebc;
/// `2147483648.0f`: the upper end of the range `Reseed` draws its time
/// seed from.
const SEED_RANGE_END: u32 = 0x0107_dd24;
/// `0.5f`: `Random::Mean`.
const MEAN: u32 = 0x0101_6248;
/// `1/12 = 0.0833333f` (`3daaaaab`): `Random::Variance`.
const VARIANCE: u32 = 0x010a_58ec;
/// `0.0` (`double`): `Uniform::Density`'s lower bound.
const ZERO: u32 = 0x0101_2060;
/// `1.0` (`double`): `Uniform::Density`'s upper bound.
const ONE: u32 = 0x0101_2070;
/// The `Random` vtable (RTTI `.?AVRandom@@`).
const RANDOM_VTABLE: u32 = 0x010a_58c8;

/// `CIdvRandom::CIdvRandom` (Xbox PDB): seeds the shared generator from the
/// clock the first time any `CIdvRandom` is made. Returns `this`.
// Typed from 00b3f100
pub fn cidv_random_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    if e.global::<u8>(SEEDED) == 0 {
        typed_call!(FAMILY, 0x00b3_f160, cidv_random_reseed(e, this, -1));
    }
    this
}

/// `CIdvRandom::GetUniform` (Xbox PDB): a uniform `float` in `[from, to)`,
/// `Next() * (to - from) + from` from the shared generator. `this` is not
/// read.
// Typed from 00b3f130
pub fn cidv_random_get_uniform(e: &mut Engine, _this: Ptr, from: f32, to: f32) -> f32 {
    // The span is stored as a double. At 24-bit precision it can still exceed f32::MAX.
    let lower = f64::from(from);
    let span = x87_sub(f64::from(to), lower);
    let draw = typed_call!(
        FAMILY,
        0x00b4_33a0,
        random::random_next(e, Ptr::new(SHARED_RANDOM))
    );
    let offset = x87_mul(f64::from(draw), span);
    f32::from_bits(x87_store32(x87_add(offset, lower)))
}

/// `CIdvRandom::Reseed` (Xbox PDB): seed -1 seeds from the clock; any other
/// value (at least 1) is the integer seed. For -1, a random number in
/// `[0, 2^31)` from the generator already running (`12345` when it was never
/// seeded) and the clock's low word are divided, smaller by larger, into a
/// seed in (0, 1] for `Random::Set`. Marks the generator seeded.
// Typed from 00b3f160
pub fn cidv_random_reseed(e: &mut Engine, this: Ptr, seed: i32) {
    if seed == -1 {
        let mut previous = 0x3039;
        if e.global::<u8>(SEEDED) != 0 {
            let end = x87_quiet(e.global::<f32>(SEED_RANGE_END));
            let draw = typed_call!(
                FAMILY,
                0x00b3_f130,
                cidv_random_get_uniform(e, this, 0.0, end)
            );
            previous = e.call(FTOL, &args![draw as f64]).i32();
        }
        let now = e.call(TIME64, &args![0u32]).i32();
        let numerator = f64::from(now.min(previous));
        let denominator = f64::from(now.max(previous));
        // FILD and FIDIV use the exact integers, even at 24-bit precision.
        let ratio = x87_div(numerator, denominator);
        typed_call!(FAMILY, 0x00b4_3510, random::random_set(e, ratio));
    } else {
        let seed = if seed <= 1 { 1 } else { seed };
        typed_call!(FAMILY, 0x00b4_35f0, random::random_set_long(e, seed));
    }
    e.set_global(SEEDED, 1u8);
}

/// `Random::Mean` (Xbox PDB): writes the pair (0.5, 0) to `result` and
/// returns it.
// Typed from 00b3f210
pub fn random_mean(e: &mut Engine, _this: Ptr, result: Ptr) -> Ptr {
    e.mem.set_u32(result.addr() + 4, 0);
    let mean = x87_quiet(e.global::<f32>(MEAN));
    e.mem.set_f32(result.addr(), mean);
    result
}

/// `Random::Variance` (Xbox PDB): writes the pair (1/12, 0) to `result` and
/// returns it.
// Typed from 00b3f240
pub fn random_variance(e: &mut Engine, _this: Ptr, result: Ptr) -> Ptr {
    e.mem.set_u32(result.addr() + 4, 0);
    let variance = x87_quiet(e.global::<f32>(VARIANCE));
    e.mem.set_f32(result.addr(), variance);
    result
}

/// A virtual function that answers 1 (unnamed in the engine map; it sits in
/// the `Random` vtable region of this unit).
// Typed from 00b3f270
pub fn fn_00b3f270(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

/// `Uniform::Next` (Xbox PDB): `Random::Next`, whose result stays in ST0.
// Typed from 00b3f280
pub fn uniform_next(e: &mut Engine, this: Ptr) -> f64 {
    f64::from(typed_call!(
        FAMILY,
        0x00b4_33a0,
        random::random_next(e, this)
    ))
}

/// `Uniform::Density` (Xbox PDB): 1.0 on `[0, 1]`, 0.0 outside it. NaN is
/// not outside (both compares fail), so it answers 1.0.
// Typed from 00b3f2a0
pub fn uniform_density(e: &mut Engine, _this: Ptr, x: f32) -> f32 {
    let zero: f64 = e.global(ZERO);
    let one: f64 = e.global(ONE);
    if (x as f64) < zero || x as f64 > one {
        0.0
    } else {
        1.0
    }
}

/// `Random::scalar deleting destructor` (Xbox PDB): sets the `Random`
/// vtable, then `operator delete` when bit 0 of `flags` is set. Returns
/// `this`.
// Typed from 00b3f2e0
pub fn random_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), RANDOM_VTABLE);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
