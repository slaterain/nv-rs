use engine_core::prelude::*;
const ABSOLUTE_VALUE_MASK: u32 = 0x0101_7d10;
fn column_deviation(sum: f32) -> f32 {
    let difference = rounded(x87_load32(sum.to_bits()) - 1.0);
    let stored = store_float(difference);
    f32::from_bits(x87_quiet_bits(stored) & 0x7fff_ffff)
}
fn column_square_sum(e: &Engine, column: u32) -> f32 {
    let lanes = read_lanes(e, column);
    let squares = lanes.map(|lane| lane * lane);
    squares[2] + (squares[1] + squares[0])
}
fn read_lanes(e: &Engine, addr: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(addr + offset))
}
fn zip(a: [f32; 4], b: [f32; 4], op: fn(f32, f32) -> f32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| op(a[i], b[i]))
}
// Typed from 00cb2e70
pub fn hk_rotation_is_orthonormal(e: &mut Engine, this: Ptr, result: u32, epsilon: f32) -> u32 {
    let base = this.addr();
    let epsilon_stack = x87_load32(epsilon.to_bits());
    let first = column_deviation(column_square_sum(e, base));
    if epsilon_stack < f64::from(first) {
        e.mem.set_u8(result, 0);
        return result;
    }
    let second = column_deviation(column_square_sum(e, base + 0x10));
    if f64::from(second) > epsilon_stack {
        e.mem.set_u8(result, 0);
        return result;
    }
    let third = column_deviation(column_square_sum(e, base + 0x20));
    if f64::from(third) > epsilon_stack {
        e.mem.set_u8(result, 0);
        return result;
    }
    let c0 = read_lanes(e, base);
    let c1 = read_lanes(e, base + 0x10);
    let c2 = read_lanes(e, base + 0x20);
    // `SHUFPS` 0xd2 selects lanes (2, 0, 1, 3); 0xc9 selects (1, 2, 0, 3).
    let c0_d2 = [c0[2], c0[0], c0[1], c0[3]];
    let c0_c9 = [c0[1], c0[2], c0[0], c0[3]];
    let c1_c9 = [c1[1], c1[2], c1[0], c1[3]];
    let c1_d2 = [c1[2], c1[0], c1[1], c1[3]];
    let minuend = zip(c1_d2, c0_c9, |a, b| a * b);
    let subtrahend = zip(c1_c9, c0_d2, |a, b| a * b);
    let cross = zip(minuend, subtrahend, |a, b| a - b);
    let error = zip(cross, c2, |a, b| a - b);
    let mut mask = 0u32;
    for (lane, value) in error.iter().enumerate() {
        let bits = value.to_bits()
            & e.mem.u32(
                ABSOLUTE_VALUE_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"),
            );
        if f32::from_bits(bits) <= epsilon {
            mask |= 1 << lane;
        }
    }
    e.mem.set_u8(result, u8::from(mask & 7 == 7));
    result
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
