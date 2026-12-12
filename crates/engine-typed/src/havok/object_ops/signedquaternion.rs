use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NIBBLE_STEP_DOUBLE: u32 = 0x010e_c958;
// Typed from 00e52880
pub fn unpack_16_scales_the_four_nibbles_and_normalizes(e: &mut Engine, packed: Ptr, out: Ptr) {
    let first = e.mem.u8(packed.addr());
    let second = e.mem.u8(packed.addr() + 1);
    let step = e.mem.f64(NIBBLE_STEP_DOUBLE);
    let steps = [
        i32::from(first & 0xf) - 7,
        i32::from(first >> 4) - 7,
        i32::from(second & 0xf) - 7,
        i32::from(second >> 4) - 7,
    ];
    let out_address = out.addr();
    for lane in 0..4 {
        e.mem.set_u32(out_address + 4 * lane, 0);
    }
    for (lane, step_count) in steps.iter().enumerate() {
        let value = rounded(f64::from(*step_count) * step);
        e.mem.set_u32(
            out_address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            store_float(value),
        );
    }
    typed_call!(FAMILY, 0x0056_11c0, crate::havok::maths::normalize(e, out));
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
