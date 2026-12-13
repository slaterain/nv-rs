use engine_core::prelude::*;
use engine_core::x87::{x87_load32, x87_m32, x87_quiet_bits};

// Typed from 00e59340
pub fn invert_two_by_two(e: &mut Engine, ok: u32, matrix: u32, inverse: u32, epsilon: f32) {
    let word = |e: &Engine, index: u32| e.mem.u32(matrix.wrapping_add(4 * index));
    let first = rounded(x87_load32(word(e, 0)) * x87_m32(word(e, 3)));
    let second = rounded(x87_load32(word(e, 2)) * x87_m32(word(e, 1)));
    let determinant_bits = store_float(rounded(first - second));
    let determinant = x87_load32(determinant_bits);
    let determinant_squared = rounded(determinant * determinant);
    let epsilon_value = x87_load32(epsilon.to_bits());
    let epsilon_squared = rounded(epsilon_value * epsilon_value);
    // FCOMPP of the two squares, `TEST AH, 0x41`: invertible unless `epsilon^2 > det^2`.
    if epsilon_squared > determinant_squared {
        e.mem.set_u8(ok, 0);
        return;
    }
    let reciprocal_bits = store_float(rounded(1.0 / determinant));
    let reciprocal = x87_load32(reciprocal_bits);
    let negated_second = -x87_load32(word(e, 1));
    let third = store_float(rounded(negated_second * reciprocal));
    let negated_third = -x87_load32(word(e, 2));
    let second_word = store_float(rounded(negated_third * reciprocal));
    let fourth = store_float(rounded(x87_load32(word(e, 0)) * reciprocal));
    let first_word = store_float(rounded(reciprocal * x87_m32(word(e, 3))));
    e.mem.set_u32(inverse, first_word);
    e.mem
        .set_u32(inverse.wrapping_add(8), x87_quiet_bits(third));
    e.mem
        .set_u32(inverse.wrapping_add(4), x87_quiet_bits(second_word));
    e.mem
        .set_u32(inverse.wrapping_add(0xc), x87_quiet_bits(fourth));
    e.mem.set_u8(ok, 1);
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
