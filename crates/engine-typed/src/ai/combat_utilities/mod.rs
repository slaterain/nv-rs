//! `CombatUtilities` (Xbox PDB source unit): distances, weapon reach,
//! line-of-sight and ballistic arc checks, firing locations, target projection, optimal ranges,
//! cover positions, attack sectors and debug LOS geometry (`009a64d0`..`009a9f20`, 55 functions).
//!
//! Runs on both the main thread (24-bit x87 precision) and the AI threads (53-bit x87 precision),
//! so floating-point arithmetic uses `engine_core::x87` helpers matching the executable's x87
//! instructions and status-word comparisons.

use engine_core::abi::Arg;
use engine_core::x87::X87Ext;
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

/// A 32-bit float memory operand of an x87 arithmetic instruction (`FMUL dword`, `FDIVR dword`,
/// etc.) as an `X87Ext` register value, keeping a signalling NaN unquieted (bit 62 clear) so
/// two-NaN tie-breaking and invalid-operation handling match the FPU.
#[inline]
pub(super) fn m32_ext(bits: u32) -> X87Ext {
    const EXP_MASK: u32 = 0x7f80_0000;
    const FRAC_MASK: u32 = 0x007f_ffff;
    const QUIET_BIT: u32 = 0x0040_0000;
    const SIGN_BIT: u32 = 0x8000_0000;
    if bits & EXP_MASK == EXP_MASK && bits & FRAC_MASK != 0 && bits & QUIET_BIT == 0 {
        let sign = if bits & SIGN_BIT != 0 { 0x8000u16 } else { 0 };
        let significand = (1u64 << 63) | (u64::from(bits & FRAC_MASK) << 40);
        X87Ext::from_parts(sign | 0x7fff, significand)
    } else {
        X87Ext::load32(bits)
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
