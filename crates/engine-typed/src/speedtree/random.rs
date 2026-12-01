//! The shuffled Park–Miller generator and the distribution classes that use it.

use crate::image;
use engine_core::prelude::*;
use engine_core::typed_call;

use super::FAMILY;
use crate::native::to_float;

/// `_ftol2_sse` (`00ec62c0`): truncates the float in ST0 to an integer in
/// EAX. The uniform form takes the value as an `f64` argument.
const FTOL: u32 = 0x00ec_62c0;
/// `operator new(size)` (`cdecl`).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `operator delete(pointer)` (`cdecl`).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `std::basic_string<char>::basic_string(const char*)` (`thiscall`).
const STRING_FROM_C_STRING: u32 = 0x0044_a4c0;
/// `std::runtime_error::runtime_error(const std::string&)` (`thiscall`; the
/// engine map has no name for the body, the call is read from the throw
/// sites).
const RUNTIME_ERROR_FROM_STRING: u32 = 0x0044_a310;
/// The exception constructor `PosGen::Build` uses (`thiscall`, one string
/// argument).
const BUILD_ERROR_FROM_STRING: u32 = 0x00b0_96a0;
/// `_CxxThrowException(object, throw_info)`.
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// `fabs` (`cdecl`, `double` argument and result in ST0).
const FABS: u32 = 0x00ec_6cde;
/// `exp` (`cdecl`, `double` argument and result in ST0).
const EXP: u32 = 0x00ec_ae30;

/// The shared generator state: the Park-Miller seed as a `double`
/// (`Random::seed` in the Xbox PDB).
const RANDOM_STATE: u32 = 0x011f_9120;
/// The 128-entry shuffle table of `float` (`Random::Buffer`, which the Xbox
/// PDB sizes at 512 bytes).
const RANDOM_TABLE: u32 = 0x011f_8f20;
/// `4.656613e-10` (`double`, 2^-31): scales the integer seed into 0..1.
const RAW_SCALE: u32 = 0x0102_29b8;
/// `128.0` (`double`): the table size, as a multiplier for the table index.
const TABLE_SIZE: u32 = 0x0102_e430;
/// `2147483648.0` (`double`): scales a seed in 0..1 to the integer state.
const SEED_SCALE: u32 = 0x010a_5990;
/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;
/// `0.5` (`double`).
const HALF: u32 = 0x0101_1588;
/// `2.0` (`double`).
const TWO: u32 = 0x0101_1590;
/// `8.0` (`double`): the cut-off of `Normal::Density`.
const DENSITY_CUTOFF: u32 = 0x0102_40b0;
/// `1/sqrt(2 pi)` (`double`).
const NORMAL_FACTOR: u32 = 0x010a_5a78;
/// `-1.0` (`float`): `SymGen::Next`'s sign for the upper half.
const MINUS_ONE: u32 = 0x0101_2054;
/// `0.01` (`float`): `PosGen::Build`'s step for the symmetric case.
const BUILD_STEP_SYMMETRIC: u32 = 0x0101_3ea4;
/// `0.02` (`float`): `PosGen::Build`'s step for the one-sided case.
const BUILD_STEP_ONE_SIDED: u32 = 0x0102_d934;
/// The `Random` vtable (RTTI `.?AVRandom@@`).
const RANDOM_VTABLE: u32 = 0x010a_58c8;
/// The `PosGen` vtable (RTTI `.?AVPosGen@@`).
const POS_GEN_VTABLE: u32 = 0x010a_59d4;
/// The `Normal` vtable (RTTI `.?AVNormal@@`).
const NORMAL_VTABLE: u32 = 0x010a_5a2c;
/// The `SymGen` vtable (RTTI `.?AVSymGen@@`).
const SYM_GEN_VTABLE: u32 = 0x010a_5a54;
/// `Normal::count` (Xbox PDB static): the number of live `Normal`s that
/// share the built tables.
const NORMAL_COUNT: u32 = 0x011f_912c;
/// `Normal::Nxi` (Xbox PDB static).
const NORMAL_XI: u32 = 0x011f_9128;
/// `Normal::Nsx` (Xbox PDB static).
const NORMAL_SX: u32 = 0x011f_8f18;
/// `Normal::Nsfx` (Xbox PDB static).
const NORMAL_SFX: u32 = 0x011f_8f1c;
/// `"Random number generator not initialised"`.
const MESSAGE_NOT_INITIALISED: u32 = 0x010a_5968;
/// `"Newran: illegal combination"`.
const MESSAGE_ILLEGAL_COMBINATION: u32 = 0x010a_5998;
/// `"Newran: seed out of range"`.
const MESSAGE_SEED_OUT_OF_RANGE: u32 = 0x010a_59b4;
/// `"Newran: area too large"`.
const MESSAGE_AREA_TOO_LARGE: u32 = 0x010a_5a10;
/// `"Newran: area too small"`.
const MESSAGE_AREA_TOO_SMALL: u32 = 0x010a_59f8;
/// The throw information of the `runtime_error` throws.
const RUNTIME_ERROR_THROW_INFO: u32 = 0x0117_39ec;
/// The throw information of `PosGen::Build`'s throws.
const BUILD_ERROR_THROW_INFO: u32 = 0x0117_105c;
/// The names `Random::Name` and its overrides return.
const NAME_RANDOM: u32 = 0x0105_c3b0;
const NAME_UNIFORM: u32 = 0x010a_5a80;
const NAME_NORMAL: u32 = 0x0101_c29c;
const NAME_POS_GEN: u32 = 0x010a_5a88;
const NAME_SYM_GEN: u32 = 0x010a_5a90;

image! {
    /// `PosGen` (Xbox PDB), 0x14 bytes; `SymGen` and `Normal` have the same
    /// layout.
    pub struct PosGen / PosGenImage: 0x14 {
        /// The vtable.
        0x00 vtable: u32,
        /// `xi` (Xbox PDB): the number of table segments, as a `float`.
        0x04 xi: f32,
        /// `sx` (Xbox PDB): `float*`, the segment boundaries.
        0x08 sx: Ptr = u32,
        /// `sfx` (Xbox PDB): `float*`, the density at the boundaries.
        0x0c sfx: Ptr = u32,
        /// `NotReady` (Xbox PDB): the tables are not built yet.
        0x10 NotReady: bool,
        0x11 padding: [u8; 3],
    }
}

/// `_ftol2_sse` on a value held in ST0.
fn truncate(e: &mut Engine, value: f64) -> Ret {
    e.call(FTOL, &args![value])
}

/// Builds and throws a C++ exception: a `std::string` from `message`, the
/// exception object from it (`make_exception`), then `_CxxThrowException`.
/// The compiler knows the throw does not return; neither does this.
fn throw_with_message(e: &mut Engine, message: u32, make_exception: u32, throw_info: u32) -> ! {
    e.with_stack(0x1c, |e, text| {
        e.call(STRING_FROM_C_STRING, &args![text, message]);
        e.with_stack(0x28, |e, exception| {
            e.call(make_exception, &args![exception, text]);
            e.call(CXX_THROW_EXCEPTION, &args![exception, throw_info]);
        });
    });
    unreachable!("__CxxThrowException does not return (00ec7894)")
}

/// `Random::Raw` (Xbox PDB): one step of the Park-Miller generator
/// (multiplier 16807, modulus 2^31 - 1 by Schrage's method: 127773 and
/// 2836). The state is the `double` at `011f9120`; the result is the new
/// state as a `float` scaled by 2^-31.
// Typed from 00b43310
pub fn random_raw(e: &mut Engine) -> f32 {
    let state: f64 = e.global(RANDOM_STATE);
    let value = truncate(e, state).i32();
    let quotient = value / 0x1f31d;
    let remainder = value % 0x1f31d;
    let mut next = remainder
        .wrapping_mul(0x41a7)
        .wrapping_sub(quotient.wrapping_mul(0xb14));
    if next <= 0 {
        next = next.wrapping_add(0x7fff_ffff);
    }
    e.set_global(RANDOM_STATE, next as f64);
    // `FLD double` then `FSTP float`: the new state rounded to a float.
    let state_as_float = to_float(f64::from(next));
    let scale: f64 = e.global(RAW_SCALE);
    to_float(f64::from(state_as_float) * scale)
}

/// `Random::Density` (Xbox PDB): the base class has no density, 0. The
/// argument (the point) is not read.
// Typed from 00b43390
pub fn random_density(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> f32 {
    0.0
}

/// `Random::Next` (Xbox PDB): one shuffled sample. A state of exactly 0
/// means the generator was never seeded: it throws
/// `"Random number generator not initialised"`. Otherwise one `Raw` picks a
/// table slot, the slot's value is the result and `Raw` refills the slot.
// Typed from 00b433a0
pub fn random_next(e: &mut Engine, _this: Ptr) -> f32 {
    let state: f64 = e.global(RANDOM_STATE);
    if 0.0 == state {
        throw_with_message(
            e,
            MESSAGE_NOT_INITIALISED,
            RUNTIME_ERROR_FROM_STRING,
            RUNTIME_ERROR_THROW_INFO,
        );
    }
    let raw = typed_call!(FAMILY, 0x00b4_3310, random_raw(e));
    let table_size: f64 = e.global(TABLE_SIZE);
    let index = truncate(e, f64::from(raw) * table_size).u32();
    // Two calls of the empty index check, as the exe makes them.
    typed_call!(FAMILY, 0x00b4_3480, fn_00b43480(e, index));
    typed_call!(FAMILY, 0x00b4_3480, fn_00b43480(e, index));
    let slot = RANDOM_TABLE.wrapping_add(index.wrapping_mul(4));
    let result = x87_quiet(e.mem.f32(slot));
    let refill = typed_call!(FAMILY, 0x00b4_3310, random_raw(e));
    e.mem.set_f32(slot, refill);
    result
}

/// An empty function (`cdecl`, one word) that `Random::Next` calls twice with
/// the table index: what is left of a bounds check in this build. Its name
/// is unknown.
// Typed from 00b43480
pub fn fn_00b43480(_e: &mut Engine, _unused_0: u32) {}

/// `Random::load` (Xbox PDB): always throws `"Newran: illegal combination"`
/// (the base class cannot be loaded).
// Typed from 00b43490
pub fn random_load(e: &mut Engine, _this: Ptr) {
    throw_with_message(
        e,
        MESSAGE_ILLEGAL_COMBINATION,
        RUNTIME_ERROR_FROM_STRING,
        RUNTIME_ERROR_THROW_INFO,
    )
}

/// `Random::Set` (Xbox PDB, `cdecl`): seeds the generator from a number in
/// the open interval (0, 1) or from NaN (anything else throws
/// `"Newran: seed out of range"`): the state is the seed times 2^31,
/// truncated, then the 128-entry table is filled with `Raw` samples.
// Typed from 00b43510
pub fn random_set(e: &mut Engine, seed: f64) {
    // `FLD1; FCOMP seed; TEST AH,0x41; JNP` throws when 1.0 <= seed, ordered (00b43542); then
    // `FLDZ; FCOMP seed; TEST AH,1; JNZ` continues when 0.0 < seed or unordered (00b4354e).
    if seed.is_nan() || (seed > 0.0 && seed < 1.0) {
        let scale: f64 = e.global(SEED_SCALE);
        let state = truncate(e, x87_mul(seed, scale)).i32();
        e.set_global(RANDOM_STATE, state as f64);
        for i in 0..0x80u32 {
            let sample = typed_call!(FAMILY, 0x00b4_3310, random_raw(e));
            e.mem.set_f32(RANDOM_TABLE + 4 * i, sample);
        }
        return;
    }
    throw_with_message(
        e,
        MESSAGE_SEED_OUT_OF_RANGE,
        RUNTIME_ERROR_FROM_STRING,
        RUNTIME_ERROR_THROW_INFO,
    )
}

/// `Random::SetLong` (Xbox PDB, `cdecl`): seeds the generator with an
/// integer state and fills the 128-entry table with `Raw` samples.
// Typed from 00b435f0
pub fn random_set_long(e: &mut Engine, seed: i32) {
    e.set_global(RANDOM_STATE, seed as f64);
    for i in 0..0x80u32 {
        let sample = typed_call!(FAMILY, 0x00b4_3310, random_raw(e));
        e.mem.set_f32(RANDOM_TABLE + 4 * i, sample);
    }
}

/// `PosGen::PosGen` (identified from the `PosGen` vtable it stores and the
/// Xbox PDB layout; the engine map has no name): the `Random` vtable, then
/// `PosGen`'s; not ready, `xi` 0, no tables. Returns `this`.
// Typed from 00b43630
pub fn fn_00b43630(e: &mut Engine, this: Ptr<PosGen>) -> Ptr<PosGen> {
    e.set(this, PosGen::vtable, RANDOM_VTABLE);
    e.set(this, PosGen::vtable, POS_GEN_VTABLE);
    e.set(this, PosGen::NotReady, true);
    e.set(this, PosGen::xi, 0.0);
    e.set(this, PosGen::sx, Ptr::NULL);
    e.set(this, PosGen::sfx, Ptr::NULL);
    this
}

/// `PosGen::Mean` (Xbox PDB): writes the pair (0.0, 4) to `result` (a
/// `float` and an integer) and returns it.
// Typed from 00b43680
pub fn pos_gen_mean(e: &mut Engine, _this: Ptr<PosGen>, result: Ptr) -> Ptr {
    e.mem.set_u32(result.addr() + 4, 4);
    e.mem.set_f32(result.addr(), 0.0);
    result
}

/// The `PosGen` destructor body (identified from the `PosGen` vtable it
/// stores; the engine map has no name): sets `PosGen`'s vtable, frees the
/// two tables when the object built them (`NotReady` clear), then sets the
/// `Random` vtable.
// Typed from 00b436b0
pub fn fn_00b436b0(e: &mut Engine, this: Ptr<PosGen>) {
    e.set(this, PosGen::vtable, POS_GEN_VTABLE);
    if !e.get(this, PosGen::NotReady) {
        let sx = e.get(this, PosGen::sx);
        e.call(OPERATOR_DELETE, &args![sx]);
        let sfx = e.get(this, PosGen::sfx);
        e.call(OPERATOR_DELETE, &args![sfx]);
    }
    e.set(this, PosGen::vtable, RANDOM_VTABLE);
}

/// `PosGen::Build` (Xbox PDB): builds the 60-entry tables of segment
/// boundaries `sx` and densities `sfx` (`float`, 0xf0 bytes each) by walking
/// right from 0 in steps of `step / density` (step 0.02, or 0.01 when
/// `symmetric`) until the density (the virtual `Density`, vtable +0xc) drops
/// to 0 or below. Throws `"Newran: area too large"` when 60 entries do not
/// reach that point and `"Newran: area too small"` when it comes before 50.
/// `xi` becomes the entry count (twice that when symmetric).
// Typed from 00b43710
pub fn pos_gen_build(e: &mut Engine, this: Ptr<PosGen>, symmetric: u8) {
    e.set(this, PosGen::NotReady, false);
    let xs = e.call(OPERATOR_NEW, &args![0xf0u32]).ptr::<()>();
    e.set(this, PosGen::sx, xs);
    let densities = e.call(OPERATOR_NEW, &args![0xf0u32]).ptr::<()>();
    e.set(this, PosGen::sfx, densities);
    let mut position = 0.0f32;
    let step = if symmetric != 0 {
        x87_quiet(e.global::<f32>(BUILD_STEP_SYMMETRIC))
    } else {
        x87_quiet(e.global::<f32>(BUILD_STEP_ONE_SIDED))
    };
    let mut count = 0i32;
    loop {
        if count >= 0x3c {
            throw_with_message(
                e,
                MESSAGE_AREA_TOO_LARGE,
                BUILD_ERROR_FROM_STRING,
                BUILD_ERROR_THROW_INFO,
            );
        }
        let sx = e.get(this, PosGen::sx);
        e.mem.set_f32(
            sx.addr().wrapping_add(4 * count as u32),
            x87_quiet(position),
        );
        let density = e.vcall(this.addr(), 0xc, &args![x87_quiet(position)]).f32();
        let sfx = e.get(this, PosGen::sfx);
        e.mem
            .set_f32(sfx.addr().wrapping_add(4 * count as u32), density);
        let zero: f64 = e.global(ZERO);
        // `FCOMP` then `TEST AH,0x41; JP`: leaves the loop when the density
        // is below or equal to 0; NaN stays in it.
        if density as f64 <= zero {
            break;
        }
        let delta = x87_div(f64::from(step), f64::from(density));
        position = f32::from_bits(x87_store32(x87_add(delta, f64::from(position))));
        count += 1;
    }
    if count < 0x32 {
        throw_with_message(
            e,
            MESSAGE_AREA_TOO_SMALL,
            BUILD_ERROR_FROM_STRING,
            BUILD_ERROR_THROW_INFO,
        );
    }
    let entries = if symmetric != 0 {
        let two: f64 = e.global(TWO);
        count as f64 * two
    } else {
        count as f64
    };
    e.set(this, PosGen::xi, to_float(entries));
}

/// `PosGen::Next` (Xbox PDB): builds the tables on first use, then
/// rejection-samples: a uniform sample picks a table segment, a second one a
/// candidate inside it, a third a height under the segment's left density;
/// the candidate is accepted when the next density is above that height, or
/// when the height does not reach the virtual `Density` at the candidate, a NaN included
/// (00b439c9 `TEST AH,1`, whose bit is set when unordered).
// Typed from 00b43910
pub fn pos_gen_next(e: &mut Engine, this: Ptr<PosGen>) -> f32 {
    if e.get(this, PosGen::NotReady) {
        typed_call!(FAMILY, 0x00b4_3710, pos_gen_build(e, this, 0));
    }
    loop {
        let selector = typed_call!(FAMILY, 0x00b4_33a0, random_next(e, this.cast()));
        let xi = e.get(this, PosGen::xi);
        let index = truncate(e, x87_mul(f64::from(selector), f64::from(xi))).u32();
        let offset = index.wrapping_mul(4);
        let sx = e.get(this, PosGen::sx).addr();
        let left = x87_quiet(e.mem.f32(sx.wrapping_add(offset)));
        let sx = e.get(this, PosGen::sx).addr();
        let right = e.mem.f32(sx.wrapping_add(offset).wrapping_add(4));
        let width = x87_sub(right as f64, left as f64);
        let across = typed_call!(FAMILY, 0x00b4_33a0, random_next(e, this.cast()));
        let candidate = f32::from_bits(x87_store32(x87_add(
            x87_mul(across as f64, width),
            left as f64,
        )));
        let sfx = e.get(this, PosGen::sfx).addr();
        let up = typed_call!(FAMILY, 0x00b4_33a0, random_next(e, this.cast()));
        let height = f32::from_bits(x87_store32(x87_mul(
            up as f64,
            e.mem.f32(sfx.wrapping_add(offset)) as f64,
        )));
        let sfx = e.get(this, PosGen::sfx).addr();
        let next_density = x87_quiet(e.mem.f32(sfx.wrapping_add(offset).wrapping_add(4)));
        // `FCOMPP` then `TEST AH,0x41; JP`: the density test only runs when
        // the next density is below or equal to the height; greater or NaN
        // accepts the candidate.
        if matches!(
            next_density.partial_cmp(&height),
            None | Some(std::cmp::Ordering::Greater)
        ) {
            return x87_quiet(candidate);
        }
        let density = e
            .vcall(this.addr(), 0xc, &args![x87_quiet(candidate)])
            .f64();
        if matches!(
            f64::from(height).partial_cmp(&density),
            None | Some(std::cmp::Ordering::Less)
        ) {
            return x87_quiet(candidate);
        }
    }
}

/// `SymGen::Next` (Xbox PDB): `PosGen::Next` on the symmetric tables. A
/// first uniform sample above 0.5 is reflected (`1 - u`) and gives the
/// result a sign of -1.0; the accepted candidate is multiplied by that sign. A NaN density
/// accepts as in `PosGen::Next` (00b43ac1).
// Typed from 00b439e0
pub fn sym_gen_next(e: &mut Engine, this: Ptr<PosGen>) -> f32 {
    if e.get(this, PosGen::NotReady) {
        typed_call!(FAMILY, 0x00b4_3710, pos_gen_build(e, this, 1));
    }
    loop {
        let mut sign = 1.0f32;
        let mut selector = typed_call!(FAMILY, 0x00b4_33a0, random_next(e, this.cast()));
        // `FCOMP` then `TEST AH,0x41; JNZ` skips the reflection for
        // below, equal and NaN.
        let half: f64 = e.global(HALF);
        if selector as f64 > half {
            sign = x87_quiet(e.global::<f32>(MINUS_ONE));
            selector = f32::from_bits(x87_store32(x87_sub(1.0, selector as f64)));
        }
        let xi = e.get(this, PosGen::xi);
        let index = truncate(e, x87_mul(f64::from(selector), f64::from(xi))).u32();
        let offset = index.wrapping_mul(4);
        let sx = e.get(this, PosGen::sx).addr();
        let left = x87_quiet(e.mem.f32(sx.wrapping_add(offset)));
        let sx = e.get(this, PosGen::sx).addr();
        let right = e.mem.f32(sx.wrapping_add(offset).wrapping_add(4));
        let width = x87_sub(right as f64, left as f64);
        let across = typed_call!(FAMILY, 0x00b4_33a0, random_next(e, this.cast()));
        let candidate = f32::from_bits(x87_store32(x87_add(
            x87_mul(across as f64, width),
            left as f64,
        )));
        let sfx = e.get(this, PosGen::sfx).addr();
        let up = typed_call!(FAMILY, 0x00b4_33a0, random_next(e, this.cast()));
        let height = f32::from_bits(x87_store32(x87_mul(
            up as f64,
            e.mem.f32(sfx.wrapping_add(offset)) as f64,
        )));
        let sfx = e.get(this, PosGen::sfx).addr();
        let next_density = x87_quiet(e.mem.f32(sfx.wrapping_add(offset).wrapping_add(4)));
        if matches!(
            next_density.partial_cmp(&height),
            None | Some(std::cmp::Ordering::Greater)
        ) {
            return to_float(f64::from(sign) * f64::from(candidate));
        }
        let density = e
            .vcall(this.addr(), 0xc, &args![x87_quiet(candidate)])
            .f64();
        if matches!(
            f64::from(height).partial_cmp(&density),
            None | Some(std::cmp::Ordering::Less)
        ) {
            return to_float(f64::from(sign) * f64::from(candidate));
        }
    }
}

/// `Normal::Normal` (identified from the `Normal` vtable it stores and the
/// Xbox PDB statics `Nxi`, `Nsx`, `Nsfx`, `count`; the engine map has no
/// name): the `PosGen` constructor, `SymGen`'s vtable, then `Normal`'s. The
/// first `Normal` builds the symmetric tables (`PosGen::Build(1)`) and
/// keeps them in the statics; every later one shares them and is marked
/// ready. `count` goes up by one. Returns `this`.
// Typed from 00b43ae0
pub fn fn_00b43ae0(e: &mut Engine, this: Ptr<PosGen>) -> Ptr<PosGen> {
    typed_call!(FAMILY, 0x00b4_3630, fn_00b43630(e, this));
    e.set(this, PosGen::vtable, SYM_GEN_VTABLE);
    e.set(this, PosGen::vtable, NORMAL_VTABLE);
    if e.global::<u32>(NORMAL_COUNT) != 0 {
        e.set(this, PosGen::NotReady, false);
        let xi = x87_quiet(e.global::<f32>(NORMAL_XI));
        e.set(this, PosGen::xi, xi);
        let sx: u32 = e.global(NORMAL_SX);
        e.set(this, PosGen::sx, Ptr::new(sx));
        let sfx: u32 = e.global(NORMAL_SFX);
        e.set(this, PosGen::sfx, Ptr::new(sfx));
    } else {
        let call_depth = e.call_stack.len();
        let frame_depth = e.stack_frames.len();
        let build = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            typed_call!(FAMILY, 0x00b4_3710, pos_gen_build(e, this, 1));
        }));
        if let Err(payload) = build {
            if payload.is::<engine_core::cxx_exception::Thrown>() {
                // The constructor's unwind action at 00f26c80 destroys the PosGen base.
                // Keep the stack top below the live exception object while running it.
                e.call_stack.truncate(call_depth);
                e.stack_frames.truncate(frame_depth);
                typed_call!(FAMILY, 0x00b4_3c50, fn_00b43c50(e, this));
            }
            std::panic::resume_unwind(payload);
        }
        let xi = x87_quiet(e.get(this, PosGen::xi));
        e.set_global(NORMAL_XI, xi);
        let sx = e.get(this, PosGen::sx).addr();
        e.set_global(NORMAL_SX, sx);
        let sfx = e.get(this, PosGen::sfx).addr();
        e.set_global(NORMAL_SFX, sfx);
    }
    let count = e.global::<u32>(NORMAL_COUNT);
    e.set_global(NORMAL_COUNT, count.wrapping_add(1));
    this
}

/// `Normal::Mean` (Xbox PDB): writes the pair (0.0, 0) to `result` and
/// returns it.
// Typed from 00b43bc0
pub fn normal_mean(e: &mut Engine, _this: Ptr<PosGen>, result: Ptr) -> Ptr {
    e.mem.set_u32(result.addr() + 4, 0);
    e.mem.set_f32(result.addr(), 0.0);
    result
}

/// `Normal::Variance` (Xbox PDB): writes the pair (1.0, 0) to `result` and
/// returns it.
// Typed from 00b43bf0
pub fn normal_variance(e: &mut Engine, _this: Ptr<PosGen>, result: Ptr) -> Ptr {
    e.mem.set_u32(result.addr() + 4, 0);
    e.mem.set_f32(result.addr(), 1.0);
    result
}

/// `Normal::scalar deleting destructor` (Xbox PDB): the `Normal` destructor
/// body, then `operator delete` when bit 0 of `flags` is set. Returns `this`.
// Typed from 00b43c20
pub fn normal_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<PosGen>,
    flags: u32,
) -> Ptr<PosGen> {
    typed_call!(FAMILY, 0x00b4_3ca0, fn_00b43ca0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

/// A destructor thunk (unnamed in the engine map): runs the `PosGen`
/// destructor body (`00b436b0`).
// Typed from 00b43c50
pub fn fn_00b43c50(e: &mut Engine, this: Ptr<PosGen>) {
    typed_call!(FAMILY, 0x00b4_36b0, fn_00b436b0(e, this));
}

/// `PosGen::scalar deleting destructor` (Xbox PDB): the `PosGen` destructor
/// body, then `operator delete` when bit 0 of `flags` is set. Returns
/// `this`.
// Typed from 00b43c70
pub fn pos_gen_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<PosGen>,
    flags: u32,
) -> Ptr<PosGen> {
    typed_call!(FAMILY, 0x00b4_36b0, fn_00b436b0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

/// The `Normal` destructor body (identified from the `Normal` vtable it
/// stores; the engine map has no name): sets `Normal`'s vtable and takes one
/// off `count`; while other `Normal`s remain the shared tables must not be
/// freed, so this one is marked not ready. Then the `PosGen` destructor body.
// Typed from 00b43ca0
pub fn fn_00b43ca0(e: &mut Engine, this: Ptr<PosGen>) {
    e.set(this, PosGen::vtable, NORMAL_VTABLE);
    let count = e.global::<u32>(NORMAL_COUNT).wrapping_sub(1);
    e.set_global(NORMAL_COUNT, count);
    if count != 0 {
        e.set(this, PosGen::NotReady, true);
    }
    typed_call!(FAMILY, 0x00b4_36b0, fn_00b436b0(e, this));
}

/// `Normal::Density` (Xbox PDB): the standard normal density at `x`,
/// `exp(-x*x/2) / sqrt(2 pi)`, 0 when `|x|` (as a `float`) is above 8.
// Typed from 00b43ce0
pub fn normal_density(e: &mut Engine, _this: Ptr<PosGen>, x: f32) -> f32 {
    let magnitude = to_float(e.call(FABS, &args![f64::from(x)]).f64());
    // `FCOMP` then `TEST AH,0x41; JNZ`: below, equal and NaN go on to the
    // exponential.
    let cutoff: f64 = e.global(DENSITY_CUTOFF);
    let density = if magnitude as f64 > cutoff {
        0.0
    } else {
        let two: f64 = e.global(TWO);
        let exponent = f32::from_bits(x87_store32(x87_div(
            x87_mul(f64::from(x), -f64::from(x)),
            two,
        )));
        let exponential = to_float(e.call(EXP, &args![f64::from(exponent)]).f64());
        let factor: f64 = e.global(NORMAL_FACTOR);
        x87_mul(f64::from(exponential), factor)
    };
    to_float(density)
}

/// `Random::Name` (Xbox PDB): the address of the class name string.
// Typed from 00b43d60
pub fn random_name(_e: &mut Engine, _this: Ptr) -> u32 {
    NAME_RANDOM
}

/// `Uniform::Name` (Xbox PDB): the address of the class name string.
// Typed from 00b43d70
pub fn uniform_name(_e: &mut Engine, _this: Ptr) -> u32 {
    NAME_UNIFORM
}

/// `Normal::Name` (Xbox PDB): the address of the class name string.
// Typed from 00b43d80
pub fn normal_name(_e: &mut Engine, _this: Ptr) -> u32 {
    NAME_NORMAL
}

/// `PosGen::Name` (Xbox PDB): the address of the class name string.
// Typed from 00b43d90
pub fn pos_gen_name(_e: &mut Engine, _this: Ptr) -> u32 {
    NAME_POS_GEN
}

/// `SymGen::Name` (Xbox PDB): the address of the class name string.
// Typed from 00b43da0
pub fn sym_gen_name(_e: &mut Engine, _this: Ptr) -> u32 {
    NAME_SYM_GEN
}
