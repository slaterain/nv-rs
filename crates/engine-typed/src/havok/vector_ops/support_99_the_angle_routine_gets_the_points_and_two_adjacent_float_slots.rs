use engine_core::prelude::*;
const ANGLE: u32 = 0x00dd_d7e0;
const OFFSET: u32 = 0x0101_ff40;
const STEP: u32 = 0x010c_d5a8;
fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
}
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}
fn x87_to_float(value: f64) -> f32 {
    if value.is_nan() {
        let bits = value.to_bits();
        let sign = u32::from(bits.to_be_bytes()[0] & 0x80) << 24;
        f32::from_bits(
            sign | 0x7f80_0000
                | 0x0040_0000
                | (u32::from_le_bytes((bits >> 29).to_le_bytes()[..4].try_into().unwrap())
                    & 0x007f_ffff),
        )
    } else {
        crate::native::to_float(value)
    }
}
// Typed from 00dddc40
pub fn the_angle_routine_gets_the_points_and_two_adjacent_float_slots(
    e: &mut Engine,
    points: u32,
) -> u32 {
    // The exe's frame (`SUB ESP,0x8`): the two out words at +0 and +0x4 (00dddc47).
    let angle = e.with_stack(8, |e, scratch| {
        let scratch = scratch.addr();
        e.call(ANGLE, &args![points, scratch, scratch + 4]).f64()
    });
    let angle = x87_load32(x87_to_float(angle).to_bits());
    let step = e.mem.f64(STEP);
    let offset = e.mem.f64(OFFSET);
    let mut index = 0u32;
    let value = loop {
        let product = rounded(f64::from(index) * step);
        let value = x87_load32(store_float(rounded(product - offset)));
        // `FCOM` then `TEST AH, 1`: the loop goes on while the value is below the angle or
        // unordered with it.
        if compare_flags(value, angle) & 1 == 0 {
            break value;
        }
        index += 1;
        if index >= 0x1f {
            return index;
        }
    };
    // `FLDZ`, `FCOMP`, `TEST AH, 5`, `JP`: only a positive angle goes on to the next check.
    if test_parity_even(compare_flags(0.0, angle), 5) {
        return index;
    }
    // `FUCOMPP`, `TEST AH, 0x44`, `JNP`: equal values answer the index itself.
    if !test_parity_even(compare_flags(value, angle), 0x44) {
        return index;
    }
    index - 1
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
