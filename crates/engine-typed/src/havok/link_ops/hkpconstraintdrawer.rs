use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARROW_FACTOR: u32 = 0x0101_8a90;
const ORANGE_GREEN: u32 = 0x0101_6248;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
// Typed from 00de4530
pub fn draw_body_frames(e: &mut Engine, this: Ptr, first_word: u32, second_word: u32) {
    let at = this.addr();
    let one = 0x3f80_0000u32;
    let yellow = typed_call!(
        FAMILY,
        0x00ca_bb30,
        crate::havok::service_ops::hkcolor::hk_color_rgb_from_floats(
            e,
            f32::from_bits(one),
            f32::from_bits(one),
            f32::from_bits(0u32),
            f32::from_bits(one)
        )
    );
    let orange_green = x87_quiet_bits(e.mem.u32(ORANGE_GREEN));
    let orange = typed_call!(
        FAMILY,
        0x00ca_bb30,
        crate::havok::service_ops::hkcolor::hk_color_rgb_from_floats(
            e,
            f32::from_bits(one),
            f32::from_bits(orange_green),
            f32::from_bits(0u32),
            f32::from_bits(one)
        )
    );
    let magenta = typed_call!(
        FAMILY,
        0x00ca_bb30,
        crate::havok::service_ops::hkcolor::hk_color_rgb_from_floats(
            e,
            f32::from_bits(one),
            f32::from_bits(0u32),
            f32::from_bits(one),
            f32::from_bits(one)
        )
    );
    e.with_stack(0x60, |e, locals| {
        // The frame vectors in the order the code stores them: 0x60, 0x70, 0x80, 0x90, 0xa0,
        // 0xb0 of the drawer become locals 0, 1, 2, 3, 4, 5.
        let local = |index: u32| locals.addr() + 0x10 * index;
        for index in 0..6 {
            copy_vector(e, at + 0x60 + 0x10 * index, local(index));
        }
        let arrows = [
            (0x20, 0, 1, 0xffff_0000),
            (0x20, 1, 2, 0xff00_8000),
            (0x20, 2, 0, 0xff00_00ff),
            (0x30, 3, 4, yellow),
            (0x30, 4, 5, orange),
            (0x30, 5, 3, magenta),
        ];
        for (transform, from, to, colour) in arrows {
            let product =
                rounded(x87_load32(e.mem.u32(at + 0x1c)) * x87_load32(e.mem.u32(at + 0xc)));
            let stored = store_float(product);
            let fifth: f64 = e.global(ARROW_FACTOR);
            let scale = x87_quiet_bits(store_float(rounded(x87_load32(stored) * fifth)));
            typed_call!(
                FAMILY,
                0x00e1_0d50,
                crate::havok::link_ops::hkpprimitivedrawer::hkp_primitive_drawer_display_arrow(
                    e,
                    Ptr::new(at + 0xc0),
                    Ptr::new(at + transform),
                    Ptr::new(local(from)),
                    Ptr::new(local(to)),
                    colour,
                    f32::from_bits(scale),
                    first_word,
                    second_word
                )
            );
        }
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
