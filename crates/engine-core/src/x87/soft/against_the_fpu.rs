//! The software instructions against this PC's FPU, on random and special operands under every
//! rounding mode and precision: bit for bit where the module says exact; the transcendentals'
//! stored doubles within one unit in the last place (counted, the count printed). Each also raises
//! the precision flag exactly when the FPU does.

use super::super::{
    hw, set_control_word, x87_fsqrt64, x87_precision_flag, x87_set_precision_flag,
    DEFAULT_CONTROL_WORD,
};
use super::*;

/// `f`'s answer and whether it raised the precision flag (cleared first).
fn flagged<R>(f: impl FnOnce() -> R) -> (R, bool) {
    x87_set_precision_flag(false);
    let answer = f();
    (answer, x87_precision_flag())
}

/// The control words: each rounding mode at 24, 53 and 64 bits, exceptions masked.
fn words() -> Vec<u16> {
    let mut out = Vec::new();
    for pc in [0x0000u16, 0x0200, 0x0300] {
        for rc in [ROUND_NEAREST, ROUND_DOWN, ROUND_UP, ROUNDING_CONTROL] {
            out.push(0x007f | pc | rc);
        }
    }
    out
}

fn under<R>(word: u16, f: impl FnOnce() -> R) -> R {
    set_control_word(word);
    let r = f();
    set_control_word(DEFAULT_CONTROL_WORD);
    r
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// Register values of every class: doubles and floats loaded, extended values with random
/// significands near 1 and across the range, extended denormals, zeros, infinities, quiet and
/// signalling NaNs of both signs, the indefinite, and values beyond the double range.
fn operands(n: usize, seed: u64) -> Vec<X87Ext> {
    let mut rng = Rng(seed);
    let specials = [
        X87Ext::from_parts(0, 0),
        X87Ext::from_parts(0x8000, 0),
        infinity(false),
        infinity(true),
        indefinite(),
        X87Ext::from_parts(0x7fff, INTEGER_BIT | QUIET_BIT | 0x1234),
        X87Ext::from_parts(0xffff, INTEGER_BIT | 0x55),
        X87Ext::from_parts(0x7fff, INTEGER_BIT | 0x99),
        X87Ext::from_parts(0x0000, 0x0000_0001_0000_0000),
        X87Ext::from_parts(0x8000, 0x7fff_ffff_ffff_ffff),
        X87Ext::from_parts(0x3fff, INTEGER_BIT),
        X87Ext::from_parts(0xbfff, u64::MAX),
        X87Ext::from_parts(0x7ffe, u64::MAX),
        X87Ext::from_parts(0x0001, INTEGER_BIT),
        // The encodings the FPU does not support (an invalid operand) or reads its own way: an
        // unnormal, a pseudo-NaN, a pseudo-infinity, and a pseudo-denormal (exponent 0 with the
        // integer bit set, read as exponent 1).
        X87Ext::from_parts(0x3fff, 0x4000_0000_0000_0000),
        X87Ext::from_parts(0x7fff, 0x4000_0000_0000_0001),
        X87Ext::from_parts(0xffff, 0),
        X87Ext::from_parts(0x0000, INTEGER_BIT | 0x1234),
    ];
    (0..n)
        .map(|i| match i % 6 {
            0 => specials[(rng.next() % specials.len() as u64) as usize],
            1 => load64(f64::from_bits(rng.next())),
            2 => load32(rng.next() as u32),
            3 => {
                let sign = (rng.next() & 1) as u16 * 0x8000;
                let e = 0x3fff - 40 + (rng.next() % 80) as u16;
                X87Ext::from_parts(sign | e, rng.next() | INTEGER_BIT)
            }
            4 => {
                let sign = (rng.next() & 1) as u16 * 0x8000;
                let e = 1 + (rng.next() % 0x7ffd) as u16;
                X87Ext::from_parts(sign | e, rng.next() | INTEGER_BIT)
            }
            _ => {
                // Short significands: exact cases, ties and integers.
                let sign = (rng.next() & 1) as u16 * 0x8000;
                let e = 0x3fff + (rng.next() % 70) as u16;
                let cut = rng.next() % 64;
                let sig = (rng.next() & !((1u64 << cut) - 1)) | INTEGER_BIT;
                X87Ext::from_parts(sign | e, sig)
            }
        })
        .collect()
}

/// The software instruction `ours` and the FPU's `fpu` give the same answer and the same precision
/// flag.
fn same<R: PartialEq + std::fmt::Debug>(
    name: &str,
    word: u16,
    args: &[X87Ext],
    ours: impl FnOnce() -> R,
    fpu: impl FnOnce() -> R,
) {
    assert_eq!(flagged(ours), flagged(fpu), "{name} {word:#06x} {args:x?}");
}

#[test]
fn the_exact_instructions_are_the_fpus() {
    let values = operands(1500, 0x2545_f491_4f6c_dd1d);
    let mut compared = 0u64;
    for word in words() {
        for (i, &a) in values.iter().enumerate() {
            for &b in &values[(i * 7) % 1400..][..12] {
                let args = [a, b];
                under(word, || {
                    same("FADD", word, &args, || fadd(a, b), || hw::fadd(a, b));
                    same("FSUB", word, &args, || fsub(a, b), || hw::fsub(a, b));
                    same("FMUL", word, &args, || fmul(a, b), || hw::fmul(a, b));
                    same("FDIV", word, &args, || fdiv(a, b), || hw::fdiv(a, b));
                    assert_eq!(fcom(a, b), hw::fcom(a, b) & 0x4500, "FCOM {args:x?}");
                });
                compared += 5;
            }
            under(word, || {
                same("FSQRT", word, &[a], || fsqrt(a), || hw::fsqrt(a));
                same("FRNDINT", word, &[a], || frndint(a), || hw::frndint(a));
                same(
                    "FST qword",
                    word,
                    &[a],
                    || store64(a).to_bits(),
                    || hw::store64(a).to_bits(),
                );
                same("FST dword", word, &[a], || store32(a), || hw::store32(a));
                same(
                    "FISTP",
                    word,
                    &[a],
                    || fistp64(a, word),
                    || hw::fistp64(a, word),
                );
            });
        }
    }
    assert!(compared > 500_000, "{compared}");
}

/// The square root of a register held as a double (`x87_fsqrt64`) raises the precision flag as
/// `FSQRT` does: random doubles, the squares of small integers scaled into the normal and the
/// denormal range, and a denormal whose root's square misses it by less than a denormal's unit.
#[test]
fn the_double_square_root_flags_as_the_fpu() {
    let mut rng = Rng(0x2c1b_3c6d_5f4e_7a89);
    let mut values = vec![f64::from_bits(0x0004_0000_0200_0000), 0.0, 4.0, 2.0];
    for k in 1..400u64 {
        let square = (k * k) as f64;
        values.extend([square, square * 2f64.powi(-1074), square * 2f64.powi(-1060)]);
        values.push(square * 2f64.powi(-1000) + 2f64.powi(-1074));
    }
    for _ in 0..4000 {
        let bits = rng.next();
        values.extend([f64::from_bits(bits >> 1), f64::from_bits(bits >> 12)]);
    }
    for word in words() {
        under(word, || {
            for &v in &values {
                let (_, ours) = flagged(|| x87_fsqrt64(v));
                let x = load64(v);
                let (_, fpu) = flagged(|| hw::fsqrt(x));
                assert_eq!(ours, fpu, "FSQRT {word:#06x} {:#018x}", v.to_bits());
            }
        });
    }
}

#[test]
fn scaling_constants_and_remainders_are_the_fpus() {
    let values = operands(1200, 0x9e37_79b9_7f4a_7c15);
    let mut scales: Vec<X87Ext> = [
        -70000.0, -100.5, -3.9, -1.0, -0.0, 0.0, 0.5, 2.0, 63.7, 16000.0, 70000.0,
    ]
    .iter()
    .map(|&v| load64(v))
    .collect();
    scales.extend([infinity(false), infinity(true), indefinite()]);
    for word in words() {
        under(word, || {
            for c in [
                X87Constant::Pi,
                X87Constant::Log2E,
                X87Constant::Log2Ten,
                X87Constant::Log10Two,
                X87Constant::LnTwo,
            ] {
                same(
                    "FLD constant",
                    word,
                    &[],
                    || fld_constant(c),
                    || hw::fld_constant(c),
                );
            }
            for (i, &a) in values.iter().enumerate() {
                for &s in &scales {
                    same(
                        "FSCALE",
                        word,
                        &[a, s],
                        || fscale(a, s),
                        || hw::fscale(a, s),
                    );
                }
                for &b in &values[(i * 5) % 1100..][..8] {
                    assert_eq!(
                        fprem(a, b),
                        hw::fprem(a, b),
                        "FPREM {word:#06x} {a:x?} {b:x?}"
                    );
                    assert_eq!(
                        fprem1(a, b),
                        hw::fprem1(a, b),
                        "FPREM1 {word:#06x} {a:x?} {b:x?}"
                    );
                }
            }
        });
    }
}

/// Units in the last place between two doubles of the same sign (both finite).
fn ulps(a: f64, b: f64) -> u64 {
    (a.to_bits() as i64)
        .wrapping_sub(b.to_bits() as i64)
        .unsigned_abs()
}

/// Whether `x` is reduced by the FPU's pi/2 in FSIN, FCOS, FSINCOS and FPTAN (finite, |x| at or
/// above pi/4, below 2^63): only there may a result near a zero of the function be off by more
/// than a unit, as far as the reduction itself is.
fn reduced(x: X87Ext) -> bool {
    match unpack(x).kind {
        Kind::Finite { e, sig } => {
            (e > BIAS - 1 || (e == BIAS - 1 && sig >= 0xc90f_daa2_2168_c234)) && e - BIAS < 63
        }
        _ => false,
    }
}

#[test]
fn the_transcendentals_store_the_fpus_double_within_one_unit() {
    let values = operands(6000, 0x5851_f42d_4c95_7f2d);
    let mut stats = (0u64, 0u64, 0u64);
    // `wide`: an operand reduced by pi/2 ([`reduced`]), where a result near a zero of the function
    // may differ by up to 2^-60 of the operand instead of one unit.
    let mut check = |name: &str,
                     args: &[X87Ext],
                     (ours, our_flag): (X87Ext, bool),
                     (fpu, fpu_flag): (X87Ext, bool),
                     wide: bool| {
        assert_eq!(our_flag, fpu_flag, "{name} {args:x?}: the precision flag");
        let (o, f) = (ours.store64(), fpu.store64());
        stats.0 += 1;
        if o.to_bits() == f.to_bits() {
            return;
        }
        let close = o.is_finite()
            && f.is_finite()
            && (o == 0.0) == (f == 0.0)
            && o.is_sign_negative() == f.is_sign_negative()
            && ulps(o, f) <= 1;
        let near_zero = wide
            && o.is_finite()
            && f.is_finite()
            && (o - f).abs() <= 2f64.powi(-60) * nearest64(args[0]).abs().max(1.0);
        assert!(
            close || near_zero,
            "{name} {args:x?}: {o:e} ({:#x}) against the FPU's {f:e} ({:#x})",
            o.to_bits(),
            f.to_bits()
        );
        if close {
            stats.1 += 1;
        } else {
            stats.2 += 1;
        }
    };
    for (i, &a) in values.iter().enumerate() {
        let in_range = !matches!(unpack(a).kind, Kind::Finite { e, .. } if e - BIAS >= 63);
        let wide = reduced(a);
        check(
            "FSIN",
            &[a],
            flagged(|| fsin(a)),
            flagged(|| hw::fsin(a)),
            wide,
        );
        check(
            "FCOS",
            &[a],
            flagged(|| fcos(a)),
            flagged(|| hw::fcos(a)),
            wide,
        );
        // FSINCOS: the FPU's pair, and the same bits as FSIN and FCOS one by one.
        let ((sine, cosine), flag) = flagged(|| fsincos(a));
        let ((fpu_sine, fpu_cosine), fpu_flag) = flagged(|| hw::fsincos(a));
        check(
            "FSINCOS sine",
            &[a],
            (sine, flag),
            (fpu_sine, fpu_flag),
            wide,
        );
        check(
            "FSINCOS cosine",
            &[a],
            (cosine, flag),
            (fpu_cosine, fpu_flag),
            wide,
        );
        if in_range {
            assert_eq!((sine, cosine), (fsin(a), fcos(a)), "FSINCOS {a:x?}");
            check(
                "FPTAN",
                &[a],
                flagged(|| fptan(a)),
                flagged(|| hw::fptan(a)),
                wide,
            );
        }
        let b = values[(i * 13) % values.len()];
        check(
            "FPATAN",
            &[a, b],
            flagged(|| fpatan(a, b)),
            flagged(|| hw::fpatan(a, b)),
            false,
        );
        check(
            "FYL2X",
            &[b, a],
            flagged(|| fyl2x(b, a)),
            flagged(|| hw::fyl2x(b, a)),
            false,
        );
        // F2XM1 on its whole range |x| <= 1, FYL2XP1 on |x| < 1 - sqrt(2)/2.
        let v = nearest64(a);
        if v.is_finite() {
            let within = load64(v % 1.0);
            check(
                "F2XM1",
                &[within],
                flagged(|| f2xm1(within)),
                flagged(|| hw::f2xm1(within)),
                false,
            );
            let small = load64((v % 1.0).clamp(-0.29, 0.29));
            check(
                "FYL2XP1",
                &[b, small],
                flagged(|| fyl2xp1(b, small)),
                flagged(|| hw::fyl2xp1(b, small)),
                false,
            );
        }
    }
    // F2XM1's edges.
    for v in [
        -1.0,
        1.0,
        -0.0,
        0.0,
        0.5,
        -0.5,
        1e-300,
        -1e-300,
        0.999_999_999_999_999_9,
    ] {
        let x = load64(v);
        check(
            "F2XM1",
            &[x],
            flagged(|| f2xm1(x)),
            flagged(|| hw::f2xm1(x)),
            false,
        );
    }
    eprintln!(
        "transcendentals: {} compared, {} one unit apart, {} near a zero of FSIN/FCOS/FPTAN within \
         2^-60 of the operand",
        stats.0, stats.1, stats.2
    );
}
