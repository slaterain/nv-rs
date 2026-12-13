use engine_core::prelude::*;
const STATIC_UNPACK_40: (u32, u32) = (0x0126_efac, 0x0126_efa8);
const STEPS_2047_DOUBLE: u32 = 0x010e_c948;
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
const STATIC_UNPACK_48: (u32, u32) = (0x0126_efb4, 0x0126_efb0);
const STEPS_16383_DOUBLE: u32 = 0x010e_c950;
// Typed from 00e52c30
pub fn pack_40_and_its_unpacker_round_trip(e: &mut Engine, packed: Ptr, out: Ptr) {
    ensure_scale(e, STATIC_UNPACK_40, STEPS_2047_DOUBLE, true);
    let base = packed.addr();
    let b: [u16; 5] = [0, 1, 2, 3, 4].map(|offset| u16::from(e.mem.u8(base + offset)));
    let v0 = ((b[1] & 0xf) << 8) | b[0];
    let v1 = (b[2] << 4) | (b[1] >> 4);
    let v2 = ((b[4] & 0xf) << 8) | b[3];
    let largest = usize::from((b[4] >> 4) & 3);
    for lane in 0..4 {
        e.mem.set_u32(out.addr() + 4 * lane, 0);
    }
    let scale = x87_load32(e.mem.u32(STATIC_UNPACK_40.1));
    let steps = [v0, v1, v2].map(|field| i32::from(field as i16) - 0x7ff);
    let values = [
        store_float(rounded(f64::from(steps[0]) * scale)),
        store_float(rounded(f64::from(steps[1]) * scale)),
        store_float(rounded(scale * f64::from(steps[2]))),
    ];
    place_components(e, out, largest, values);
    let negative = e.mem.u8(base + 4) & 0x40 != 0;
    complete_quaternion(e, out, largest, negative);
}

// Typed from 00e52d90
pub fn pack_48_and_its_unpacker_round_trip(e: &mut Engine, packed: Ptr, out: Ptr) {
    ensure_scale(e, STATIC_UNPACK_48, STEPS_16383_DOUBLE, true);
    let base = packed.addr();
    let (w0, w1, w2) = (e.mem.u16(base), e.mem.u16(base + 2), e.mem.u16(base + 4));
    let largest = ((u32::from(w1) & 0x8000 | u32::from(w0 >> 1)) >> 14) as usize;
    for lane in 0..4 {
        e.mem.set_u32(out.addr() + 4 * lane, 0);
    }
    let scale = x87_load32(e.mem.u32(STATIC_UNPACK_48.1));
    let steps = [w0, w1, w2].map(|word| i32::from((word & 0x7fff) as i16) - 0x3fff);
    let values = [
        store_float(rounded(f64::from(steps[0]) * scale)),
        store_float(rounded(f64::from(steps[1]) * scale)),
        store_float(rounded(scale * f64::from(steps[2]))),
    ];
    place_components(e, out, largest, values);
    let lanes: [f32; 4] = [0, 4, 8, 12].map(|offset| e.mem.f32(out.addr() + offset));
    let squares = lanes.map(|value| value * value);
    let sum = (squares[3] + squares[1]) + (squares[2] + squares[0]);
    let remainder = float_round_trip(rounded(1.0 - x87_load32(sum.to_bits())));
    let root = store_float(e.call(X87_SQRT, &args![remainder]).f64());
    let negative = e.mem.u16(base + 4) & 0x8000 != 0;
    let stored = if negative {
        (-f32::from_bits(root)).to_bits()
    } else {
        root
    };
    e.mem.set_u32(
        out.addr() + 4 * u32::try_from(largest).expect("index fits in a game word"),
        stored,
    );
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
