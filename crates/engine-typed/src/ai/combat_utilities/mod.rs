//! `CombatUtilities` (Xbox PDB source unit): distances, weapon reach,
//! line-of-sight and ballistic arc checks, firing locations, target projection, optimal ranges,
//! cover positions, attack sectors and debug LOS geometry (`009a64d0`..`009a9f20`, 55 functions).
//!
//! Runs on both the main thread (24-bit x87 precision) and the AI threads (53-bit x87 precision),
//! so floating-point arithmetic uses `engine_core::x87` helpers matching the executable's x87
//! instructions and status-word comparisons.

use engine_core::abi::Arg;
use engine_core::x87::{control_word, x87_store32};
use engine_core::{AbiFn, Engine, Ptr};

pub mod facing;
pub mod los;
pub mod projection;
pub mod sectors;

/// An `NiPoint3` passed by value on the x86 stack: three words copied with integer moves so bits
/// (including signalling NaNs) are preserved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointArg(pub [u32; 3]);

impl PointArg {
    /// Reads three words from guest memory at `address`.
    #[inline]
    pub fn load(e: &Engine, address: u32) -> Self {
        PointArg([
            e.mem.u32(address),
            e.mem.u32(address.wrapping_add(4)),
            e.mem.u32(address.wrapping_add(8)),
        ])
    }

    /// Writes three words to guest memory at `address`.
    #[inline]
    pub fn store(self, e: &mut Engine, address: u32) {
        e.mem.set_u32(address, self.0[0]);
        e.mem.set_u32(address.wrapping_add(4), self.0[1]);
        e.mem.set_u32(address.wrapping_add(8), self.0[2]);
    }

    /// Constructs a point from three floats.
    #[inline]
    pub fn from_floats(x: f32, y: f32, z: f32) -> Self {
        PointArg([x.to_bits(), y.to_bits(), z.to_bits()])
    }
}

impl Arg for PointArg {
    const WORDS: usize = 3;

    fn take(words: &[u32], i: &mut usize) -> Self {
        let x = u32::take(words, i);
        let y = u32::take(words, i);
        let z = u32::take(words, i);
        PointArg([x, y, z])
    }

    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }
}

/// High byte of the x87 status word (`FNSTSW AX`, then `AH`) after `FCOM st0, operand`:
/// C0 (`0x01`) when `st0 < operand`, C3 (`0x40`) when equal, `0x00` when greater,
/// C0 | C2 | C3 (`0x45`) when unordered.
#[inline]
pub(super) fn fcom(st0: f64, operand: f64) -> u8 {
    if st0.is_nan() || operand.is_nan() {
        0x45
    } else if st0 < operand {
        0x01
    } else if st0 == operand {
        0x40
    } else {
        0x00
    }
}

/// Parity flag after `TEST AH, mask` (even number of 1-bits), tested by `JP` / `JNP`.
#[inline]
pub(super) fn parity_even(status: u8, mask: u8) -> bool {
    (status & mask).count_ones() % 2 == 0
}

/// Copies three words (an `NiPoint3`) with interleaved load/store moves, matching the exe's
/// pointer-to-pointer copies (`mov edx, [eax]; mov [ecx], edx; ...`) even when buffers overlap.
#[inline]
pub(super) fn copy_point(e: &mut Engine, from: u32, to: u32) {
    for i in 0..3u32 {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// `FSTP dword` under the guest x87 control word's rounding mode (`00` nearest-even, `01` toward
/// `-inf`, `10` toward `+inf`, `11` toward `0`), handling normal, subnormal and overflow boundaries.
#[inline]
pub(super) fn store_f32_cw(value: f64) -> u32 {
    const ROUNDING_CONTROL: u16 = 0x0c00;
    const ROUND_NEAREST: u16 = 0x0000;
    const ROUND_DOWN: u16 = 0x0400;
    const ROUND_UP: u16 = 0x0800;
    const F32_MAX_POS: u32 = 0x7f7f_ffff;
    const F32_MAX_NEG: u32 = 0xff7f_ffff;
    const F32_MIN_SUBNORMAL_POS: u32 = 0x0000_0001;
    const F32_MIN_SUBNORMAL_NEG: u32 = 0x8000_0001;

    let mode = control_word() & ROUNDING_CONTROL;
    let nearest_bits = x87_store32(value);
    if mode == ROUND_NEAREST || !value.is_finite() || value == 0.0 {
        return nearest_bits;
    }
    let nearest = f32::from_bits(nearest_bits);
    if nearest.is_infinite() {
        return match (value > 0.0, mode) {
            (true, ROUND_UP) | (false, ROUND_DOWN) => nearest_bits,
            (true, _) => F32_MAX_POS,
            (false, _) => F32_MAX_NEG,
        };
    }
    let widened = f64::from(nearest);
    if widened == value {
        return nearest_bits;
    }
    if widened < value {
        let step_up = mode == ROUND_UP || (mode == ROUNDING_CONTROL && value < 0.0);
        if !step_up {
            nearest_bits
        } else if nearest == 0.0 {
            F32_MIN_SUBNORMAL_POS
        } else if nearest > 0.0 {
            nearest_bits + 1
        } else {
            nearest_bits - 1
        }
    } else {
        let step_down = mode == ROUND_DOWN || (mode == ROUNDING_CONTROL && value > 0.0);
        if !step_down {
            nearest_bits
        } else if nearest == 0.0 {
            F32_MIN_SUBNORMAL_NEG
        } else if nearest < 0.0 {
            nearest_bits + 1
        } else {
            nearest_bits - 1
        }
    }
}

/// `TESObjectREFR::IsActor` (vtable slot `+0x100`).
#[inline]
pub(super) fn is_actor(e: &mut Engine, reference: Ptr) -> bool {
    e.vcall(reference.addr(), 0x100, &[]).bool()
}

/// All native functions of `CombatUtilities`, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = Vec::with_capacity(55);
    all.extend(facing::funcs());
    all.extend(los::funcs());
    all.extend(projection::funcs());
    all.extend(sectors::funcs());
    all
}
