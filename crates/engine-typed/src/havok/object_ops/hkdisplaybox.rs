use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EXTENT_SCALE: u32 = 0x0101_a6b0;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    assert_aligned(from);
    assert_aligned(to);
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
fn scaled_component(bits: u32, scale: f64) -> u32 {
    crate::native::to_float(f64::from(x87_quiet(f32::from_bits(bits))) * scale).to_bits()
}
fn assert_aligned(address: u32) {
    assert_eq!(
        address & 0xf,
        0,
        "MOVAPS address {address:#010x} is not 16-byte aligned"
    );
}
// Typed from 00de2050
pub fn hk_display_box_get_wireframe_geometry(
    e: &mut Engine,
    this: Ptr,
    array: Ptr,
    allocator: u32,
) {
    let display = this.addr();
    let array = array.addr();
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < 0x18 {
        let wanted = capacity.wrapping_add(capacity).max(0x18);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                0x10u32 as i32
            )
        );
    }
    e.mem.set_u32(array + 4, 0x18);
    // The exe's frame: a working vector, then the eight transformed corners, 16-byte aligned.
    e.with_stack(0xb0, |e, frame| {
        let vector = (frame.addr() + 15) & !15;
        let corners = vector + 0x10;
        for corner in 0..8u32 {
            for word in 0..4 {
                let value = e.mem.u32(display + 0x60 + 4 * word);
                e.mem.set_u32(vector + 4 * word, value);
            }
            let scale: f64 = e.global(EXTENT_SCALE);
            for axis in 0..3 {
                if corner & (1 << axis) != 0 {
                    let bits = e.mem.u32(vector + 4 * axis);
                    e.mem
                        .set_u32(vector + 4 * axis, scaled_component(bits, scale));
                }
            }
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(corners + 0x10 * corner),
                    Ptr::new(display + 0x10),
                    Ptr::new(vector)
                )
            );
        }
        let mut element = 0u32;
        for first in 0..8u32 {
            let mut bit = 1u32;
            while bit < 8 {
                let second = bit ^ first;
                if first < second {
                    let data = e.mem.u32(array);
                    copy_vector(e, corners + 0x10 * first, data + 0x10 * element);
                    let data = e.mem.u32(array);
                    copy_vector(e, corners + 0x10 * second, data + 0x10 * (element + 1));
                    element += 2;
                }
                bit *= 2;
            }
        }
    });
}
