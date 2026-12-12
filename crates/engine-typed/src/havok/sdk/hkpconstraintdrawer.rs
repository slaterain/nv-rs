use engine_core::prelude::*;
const DRAW_POINT_PAIR: u32 = 0x00e1_0bf0;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
// Typed from 00de44c0
pub fn draw_pivots(e: &mut Engine, this: Ptr, first_word: u32, second_word: u32) {
    let at = this.addr();
    for (from, to, colour) in [(0x40, 0x60, 0xffff_0000u32), (0x50, 0x90, 0xffff_ffffu32)] {
        let product = rounded(x87_load32(e.mem.u32(at + 0x1c)) * x87_load32(e.mem.u32(at + 8)));
        let scale = x87_quiet_bits(store_float(product));
        e.call(
            DRAW_POINT_PAIR,
            &args![
                at + 0xc0,
                at + from,
                at + to,
                scale,
                colour,
                first_word,
                second_word
            ],
        );
    }
}

// Typed from 00de47d0
pub fn set_scale(e: &mut Engine, this: Ptr, scale: u32) {
    e.mem.set_u32(this.addr() + 0x1c, x87_quiet_bits(scale));
}

// Typed from 00de47e0
pub fn update_common_parameters(
    e: &mut Engine,
    this: Ptr,
    constraint: Ptr,
    first_out: Ptr,
    second_out: Ptr,
) {
    let at = this.addr();
    let second_body = e.mem.u32(constraint.addr() + 0x18);
    let first_body = e.mem.u32(constraint.addr() + 0x14);
    for index in 0..4 {
        copy_vector(
            e,
            second_body + 0xf0 + 0x10 * index,
            first_out.addr() + 0x10 * index,
        );
    }
    for index in 0..4 {
        copy_vector(
            e,
            first_body + 0xf0 + 0x10 * index,
            second_out.addr() + 0x10 * index,
        );
    }
    for index in 0..3 {
        copy_vector(e, first_out.addr() + 0x10 * index, at + 0x90 + 0x10 * index);
    }
    for index in 0..3 {
        copy_vector(
            e,
            second_out.addr() + 0x10 * index,
            at + 0x60 + 0x10 * index,
        );
    }
    copy_vector(e, first_out.addr() + 0x30, at + 0x30);
    copy_vector(e, second_out.addr() + 0x30, at + 0x20);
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
