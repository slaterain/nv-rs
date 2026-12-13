//! The NiMain texture codec of `gamebryo-039` against its translations: the explicit-alpha
//! and colour block decoders, and the nibble table's setup.

use super::*;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::geometry::nimain_texture as texture;

const DIVISOR: u32 = 0x0101_5a38;
const FACTOR: u32 = 0x0101_e568;
const TWO_TO_32: u32 = 0x0109_9378;

/// A codec object with its source pointer at +8 and its lookup filled: byte b maps to
/// (b + 1, 0x80 | b).
fn codec(e: &mut Engine, source: u32) -> u32 {
    let this = e.mem.alloc(0x210);
    for b in 0..256u32 {
        e.mem.set_u8(this + 0x10 + 2 * b, (b as u8).wrapping_add(1));
        e.mem.set_u8(this + 0x11 + 2 * b, 0x80 | b as u8);
    }
    e.mem.set_u32(this + 8, source);
    this
}

#[test]
fn explicit_alpha_block_expands_eight_bytes() {
    Diff::new(entry!(0x00a8_b4b0, texture::explicit_alpha_block(Ptr, u32)))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let source = e.mem.alloc(8);
            for i in 0..8u32 {
                e.mem
                    .set_u8(source + i, (c.word(0).rotate_left(3 * i)) as u8);
            }
            let this = codec(e, source);
            let out = e.mem.alloc(0x40);
            e.mem.write(out, &[0xa5; 0x40]);
            vec![this, out]
        })
        .run()
        .assert_same();
}

#[test]
fn colour_block_builds_the_palette_and_pixels() {
    Diff::new(entry!(0x00a8_bab0, texture::colour_block(Ptr, Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[
            Input::Of(&[0xf81f, 0x07e0, 0x1234, 0xffff]),
            Input::Of(&[0xf81f, 0x07e0, 0x1234, 0]),
            Input::Of(&[0b1110_0100, 0, 0xff, 0x55]),
        ])
        .setup(|e, c| {
            let this = e.mem.alloc(0x10);
            let data = e.mem.alloc(8);
            e.mem.set_u16(data, c.word(0) as u16);
            e.mem.set_u16(data + 2, c.word(1) as u16);
            for i in 0..4u32 {
                e.mem
                    .set_u8(data + 4 + i, (c.word(2).rotate_left(5 * i)) as u8);
            }
            e.mem.set_u32(this + 8, data);
            let out = e.mem.alloc(0x40);
            e.mem.write(out, &[0xa5; 0x40]);
            vec![this, out]
        })
        .run()
        .assert_same();
}

#[test]
fn nibble_table_scales_with_the_two_doubles() {
    Diff::new(entry!(0x00a8_bd20, texture::nibble_table(Ptr) -> Ptr))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::F64, Input::F64])
        .max_cases(64)
        .float_sweep(16)
        .setup(|e, c| {
            e.map(DIVISOR, 8);
            e.map(FACTOR, 8);
            e.map(TWO_TO_32, 4);
            e.mem.set_u64(DIVISOR, c.f64(0).to_bits());
            e.mem.set_u64(FACTOR, c.f64(1).to_bits());
            e.mem.set_u32(TWO_TO_32, 0x4f80_0000);
            let this = e.mem.alloc(0x210);
            e.mem.write(this, &[0xaa; 0x210]);
            vec![this]
        })
        .run()
        .assert_same();
}
