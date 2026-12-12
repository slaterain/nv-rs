use super::{load_vec, splat, store_vec};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
const HALF: u32 = 0x0101_6248;
const HALF_VECTOR: u32 = 0x010c_71d0;
const ONE: u32 = 0x0101_2068;
const THREE: u32 = 0x0101_7718;
const THREE_VECTOR: u32 = 0x010c_71c0;
const ZERO: u32 = 0x0101_1d78;
fn sum_of_squares(row: Vec4) -> f32 {
    let squares = mulps(row, row);
    let pairs = addps(shufps(squares, squares, 0x4e), squares);
    addps(shufps(pairs, pairs, 0xb1), pairs)[0]
}
fn addps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}

fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

fn subps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
// Typed from 00ce4e20
pub fn a_count_of_zero_changes_nothing(e: &mut Engine, blocks: Ptr, scales: Ptr, count: u32) {
    let one = e.mem.f32(ONE);
    let mut block = blocks.addr();
    for index in 0..count {
        let scale = e.mem.f32(scales.addr() + 4 * index);
        let inverse = splat(one / scale);
        let first = load_vec(e, block);
        store_vec(e, block, mulps(inverse, first));
        let third = load_vec(e, block + 0x20);
        store_vec(e, block + 0x20, mulps(inverse, third));
        block += 0x30;
    }
    let mut block = blocks.addr();
    for _ in 0..count >> 2 {
        let rows: [Vec4; 4] = [
            load_vec(e, block + 0x10),
            load_vec(e, block + 0x40),
            load_vec(e, block + 0x70),
            load_vec(e, block + 0xa0),
        ];
        let sums: Vec4 = std::array::from_fn(|lane| x87_quiet(sum_of_squares(rows[lane])));
        let estimates: Vec4 = std::array::from_fn(|lane| rsqrt_estimate(sums[lane]));
        let three = load_vec(e, THREE_VECTOR);
        let half = load_vec(e, HALF_VECTOR);
        let refined = subps(three, mulps(mulps(estimates, sums), estimates));
        let factors = mulps(refined, mulps(estimates, half));
        for (lane, offset) in [0x10u32, 0x40, 0x70, 0xa0].into_iter().enumerate() {
            let row = load_vec(e, block + offset);
            store_vec(e, block + offset, mulps(splat(factors[lane]), row));
        }
        block += 0xc0;
    }
    let three = e.mem.f32(THREE);
    let half = e.mem.f32(HALF);
    let zero = e.mem.f32(ZERO);
    block += 0x10;
    for _ in 0..count & 3 {
        let row = load_vec(e, block);
        let length_squared = sum_of_squares(row);
        let estimate = rsqrt_estimate(length_squared);
        let refined = (half * estimate) * (three - ((length_squared * estimate) * estimate));
        let factor = if length_squared == zero { 0.0 } else { refined };
        store_vec(e, block, mulps(splat(factor), row));
        block += 0x30;
    }
}
