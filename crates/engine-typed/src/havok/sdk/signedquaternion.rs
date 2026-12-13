use engine_core::prelude::*;
const STATIC_24: (u32, u32) = (0x0126_efa4, 0x0126_efa0);
const STEPS_63_DOUBLE: u32 = 0x010e_c930;
fn complete_quaternion(e: &mut Engine, out: Ptr, largest: usize, negative: bool) {
    let out_address = out.addr();
    let mut accumulator = 1.0;
    for lane in 0..4 {
        let value = x87_load32(e.mem.u32(out_address + 4 * lane));
        accumulator = rounded(accumulator - rounded(value * value));
    }
    let remainder = float_round_trip(accumulator);
    let root = store_float(e.call(X87_SQRT, &args![remainder]).f64());
    let stored = if negative {
        (-f32::from_bits(root)).to_bits()
    } else {
        root
    };
    e.mem.set_u32(
        out_address + 4 * u32::try_from(largest).expect("index fits in a game word"),
        stored,
    );
}
fn ensure_scale(e: &mut Engine, statics: (u32, u32), step_address: u32, reciprocal: bool) {
    let (guard, scale) = statics;
    if e.mem.u8(guard) & 1 != 0 {
        return;
    }
    let argument = e.mem.f64(SCALE_ROOT_ARGUMENT);
    let word = e.mem.u32(guard);
    e.mem.set_u32(guard, word | 1);
    let root = float_round_trip(e.call(X87_SQRT, &args![argument]).f64());
    let product = rounded(root * e.mem.f64(step_address));
    let value = if reciprocal {
        rounded(1.0 / product)
    } else {
        product
    };
    e.mem.set_u32(scale, store_float(value));
}
fn place_components(e: &mut Engine, out: Ptr, largest: usize, values: [u32; 3]) {
    let out = out.addr();
    let mut lane = usize::from(largest == 0);
    e.mem.set_u32(
        out + 4 * u32::try_from(lane).expect("index fits in a game word"),
        values[0],
    );
    lane += 1;
    lane += usize::from(lane == largest);
    e.mem.set_u32(
        out + 4 * u32::try_from(lane).expect("index fits in a game word"),
        values[1],
    );
    lane += 1;
    lane += usize::from(lane == largest);
    e.mem.set_u32(
        out + 4 * u32::try_from(lane).expect("index fits in a game word"),
        values[2],
    );
}
const SCALE_ROOT_ARGUMENT: u32 = 0x0101_1590;
const X87_SQRT: u32 = 0x00ec_6040;
fn float_round_trip(value: f64) -> f64 {
    x87_load32(store_float(value))
}
// Typed from 00e52920
pub fn unpack_24_decodes_seven_bit_fields_around_the_largest(
    e: &mut Engine,
    packed: Ptr,
    out: Ptr,
) {
    ensure_scale(e, STATIC_24, STEPS_63_DOUBLE, true);
    let base = packed.addr();
    let (b0, b1, b2) = (e.mem.u8(base), e.mem.u8(base + 1), e.mem.u8(base + 2));
    let largest = ((u32::from(b1) & 0x80 | u32::from(b0 >> 1)) >> 6) as usize;
    for lane in 0..4 {
        e.mem.set_u32(out.addr() + 4 * lane, 0);
    }
    let scale = x87_load32(e.mem.u32(STATIC_24.1));
    let steps = [
        i32::from(b0 & 0x7f) - 0x3f,
        i32::from(b1 & 0x7f) - 0x3f,
        i32::from(b2 & 0x7f) - 0x3f,
    ];
    let values = [
        store_float(rounded(f64::from(steps[0]) * scale)),
        store_float(rounded(f64::from(steps[1]) * scale)),
        store_float(rounded(scale * f64::from(steps[2]))),
    ];
    place_components(e, out, largest, values);
    let negative = e.mem.u8(base + 2) & 0x80 != 0;
    complete_quaternion(e, out, largest, negative);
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
