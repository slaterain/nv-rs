use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::fistp;
fn quantise(e: &Engine, vector: u32, lane: u32, source: u32, origin_lane: Option<u32>) -> i32 {
    let value = x87_load32(e.mem.u32(vector.wrapping_add(4 * lane)));
    let shifted = match origin_lane {
        Some(origin) => rounded(value - x87_m32(e.mem.u32(source.wrapping_add(0x10 + 4 * origin)))),
        None => value,
    };
    let scaled = rounded(shifted * x87_m32(e.mem.u32(source.wrapping_add(0x1c))));
    fistp(x87_load32(store_float(scaled)))
}
// Typed from 00e64f00
pub fn axes_are_quantised_relative_to_the_origin_and_the_radius_is_scaled(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    point: u32,
    value: u32,
) {
    let this = this.addr();
    let code = e.mem.u32(source.wrapping_add(0x20));
    e.mem.set_u32(this, value);
    for axis in 0..3u32 {
        let quantised = quantise(e, point, axis, source, Some(axis)).wrapping_sub(1);
        e.mem.set_i32(this.wrapping_add(0x10 + 4 * axis), quantised);
    }
    let radius = quantise(e, point, 3, source, None).wrapping_add(2);
    e.mem.set_i32(this.wrapping_add(0x1c), radius);
    e.with_stack(0x28, |e, block| {
        let block = block.addr();
        let high = |e: &Engine, offset: u32| i32::from(e.mem.i16(this.wrapping_add(offset)));
        let words = [
            high(e, 0x12),
            high(e, 0x16),
            high(e, 0x1a),
            (radius >> 16).wrapping_add(1),
            0,
            0,
            0,
            0,
            0x10,
            0,
        ];
        for (index, word) in words.iter().enumerate() {
            e.mem.set_i32(block.wrapping_add(4 * u32::try_from(index).expect("index fits in a game word")), *word);
        }
        typed_call!(FAMILY,0x00e6_4870, crate::havok::scene_ops::hkpmoppspherevirtualmachine::hkp_mopp_sphere_virtual_machine_query_sphere_on_tree(e, Ptr::new(this), Ptr::new(block), Ptr::new(code)));
    });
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
