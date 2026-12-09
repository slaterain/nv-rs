//! `NiPoint3::UnitizeVectors` and the Xenon fast square root it uses: a table of mantissa
//! roots indexed by the top mantissa bits, with the exponent halved.

use super::layout::NiPoint3;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::{entry, AbiFn, Engine};

/// `011f4aa8`: the pointer to the square-root mantissa table (256 words, indexed by the top
/// eight mantissa bits with the exponent's low bit folded in) that the fast square root ORs
/// under its halved exponent.
const SQRT_TABLE_POINTER: u32 = 0x011f_4aa8;

/// The signed word `value` as the unsigned one the exe compares it as.
fn word(value: i32) -> u32 {
    u32::from_ne_bytes(value.to_ne_bytes())
}

/// One point of [`unitize_vectors`], in precision `R`: the squared length `y*y + x*x + z*z`
/// (in that operand order) stored as a `float`; a scale of 0.0 when its bits are 0 (only
/// +0.0: -0.0 takes the other branch), else `1 / r` stored as a `float`, where `r` is the
/// table's fast square root of the squared length (exponent `(e - 127) / 2 + 127` computed
/// in 16-bit arithmetic as the exe does, mantissa from the table entry of the top mantissa
/// bits, with bit 23 set for an odd exponent); then each component multiplied by the scale.
fn unitize<R: Real>(e: &mut Engine, point: u32) {
    let y = R::load(e.mem.u32(point.wrapping_add(4)));
    let x = R::load(e.mem.u32(point));
    let z = R::load(e.mem.u32(point.wrapping_add(8)));
    let xx = x * x;
    let yy = y * y;
    let sum = yy + xx;
    let zz = z * z;
    let length_squared = (sum + zz).store();
    let scale = if length_squared == 0 {
        R::ZERO.store()
    } else {
        let [low, high, _, _] = (length_squared >> 23).wrapping_sub(0x7f).to_ne_bytes();
        let exponent = u16::from_ne_bytes([low, high]);
        let mut mantissa = length_squared & 0x7f_ffff;
        if exponent & 1 != 0 {
            mantissa |= 0x80_0000;
        }
        let table = e.mem.u32(SQRT_TABLE_POINTER);
        let halved = i32::from(i16::from_ne_bytes(exponent.to_ne_bytes()) >> 1);
        let root_bits = (word(halved).wrapping_add(0x7f) << 23)
            | e.mem
                .u32(table.wrapping_add((mantissa >> 16).wrapping_mul(4)));
        let root = R::load(root_bits);
        (R::ONE / root).store()
    };
    let x = R::load(e.mem.u32(point));
    let s = R::load(scale);
    e.mem.set_u32(point, (x * s).store());
    let y = R::load(e.mem.u32(point.wrapping_add(4)));
    e.mem.set_u32(point.wrapping_add(4), (y * s).store());
    let z = R::load(e.mem.u32(point.wrapping_add(8)));
    e.mem.set_u32(point.wrapping_add(8), (s * z).store());
}

// Typed from 00a7e960
/// `NiPoint3::UnitizeVectors` (Xbox PDB, `cdecl`): normalizes `count` points (three floats
/// each) starting at `points`, `stride` bytes apart, with the table square root (each point
/// as [`unitize`]; a zero-length point becomes zero). The exe unrolls four points per pass
/// while `count >= 4` (signed), then does the rest one by one (`count - 4 * passes`,
/// compared unsigned, so a negative count runs on as a huge unsigned one); every point gets
/// the same arithmetic.
pub fn unitize_vectors(e: &mut Engine, points: Ptr<NiPoint3>, count: i32, stride: u32) {
    if float_precision() {
        unitize_vectors_in::<f32>(e, points.addr(), count, stride);
    } else {
        unitize_vectors_in::<f64>(e, points.addr(), count, stride);
    }
}

fn unitize_vectors_in<R: Real>(e: &mut Engine, start: u32, count: i32, stride: u32) {
    let mut point = start;
    let mut done = 0u32;
    if count >= 4 {
        let passes = word(count).wrapping_sub(4).wrapping_shr(2).wrapping_add(1);
        done = passes.wrapping_mul(4);
        for _ in 0..passes {
            for _ in 0..4 {
                unitize::<R>(e, point);
                point = point.wrapping_add(stride);
            }
        }
    }
    let count = word(count);
    if done < count {
        for _ in 0..count - done {
            unitize::<R>(e, point);
            point = point.wrapping_add(stride);
        }
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00a7_e960,
        unitize_vectors(Ptr<NiPoint3>, i32, u32)
    )]
}
