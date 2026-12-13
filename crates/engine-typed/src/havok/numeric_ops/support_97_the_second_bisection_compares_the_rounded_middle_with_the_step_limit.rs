use engine_core::prelude::*;
use engine_core::x87::fistp;
const FIRST_ADDEND: u32 = 0x0126_7e30;
const HALF: u32 = 0x0101_1588;
const LOWER_START: u32 = 0x0101_7b78;
const OFFSET: u32 = 0x0103_5718;
const ONE: u32 = 0x0101_2068;
const UPPER_START: u32 = 0x0105_0cb0;
fn middle(e: &Engine, hi: u32, lo: u32) -> u32 {
    let sum = rounded(x87_load32(hi) + x87_m32(lo));
    store_float(rounded(sum * e.mem.f64(HALF)))
}
fn return_value(bits: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(bits))
}
fn addps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a + b))
}
type Vec4 = [f32; 4];
fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}
fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}
// Typed from 00d974f0
pub fn the_second_bisection_compares_the_rounded_middle_with_the_step_limit(e: &mut Engine) -> f32 {
    let mut lo = x87_quiet_bits(e.mem.u32(LOWER_START));
    let mut hi = x87_quiet_bits(e.mem.u32(UPPER_START));
    let one = f32::from_bits(e.mem.u32(ONE));
    // `LEA ECX,[EAX - 0xc]` runs once, before the loop (00d9751e): the limit stays 0x17 - 0xc.
    let limit = 0x17u32.wrapping_sub(0xc);
    for _ in 0..0x17u32 {
        let first = load_vec(e, FIRST_ADDEND);
        let mid = middle(e, hi, lo);
        let lanes = [f32::from_bits(mid); 4];
        let moved = addps(lanes, first);
        let scaled = mulps(moved, [one; 4]);
        // FLD / FSTP / FLD / FISTP of each lane: the stored integers are never read again but
        // lane 0.
        let integers: Vec<u32> = scaled
            .iter()
            .map(|lane| u32::from_ne_bytes(fistp(f64::from(x87_quiet(*lane))).to_ne_bytes()))
            .collect();
        let quiet = x87_quiet_bits(mid);
        if integers[0] < limit {
            lo = quiet;
        } else {
            hi = quiet;
        }
    }
    let sum = rounded(x87_load32(hi) + x87_m32(lo));
    let product = rounded(sum * e.mem.f64(HALF));
    return_value(store_float(rounded(product - e.mem.f64(OFFSET))))
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
