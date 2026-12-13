//! An `NiPixelFormat`'s setter and stream load and save (`gamebryo-039`), against their
//! translations: the static formats it copies from `.data`, and a stream whose read and write
//! functions are test doubles taking their answers from a queue.

use super::geometry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::geometry::pixel_format;

/// The read function of the stream's input and the write function of its output.
const READ: u32 = 0x0300_0000;
const WRITE: u32 = 0x0300_0010;
/// The static formats the setter copies from `.data` (0x011aa180 to 0x011aaac8).
const PRESETS: [u32; 17] = [
    0x011a_a180,
    0x011a_a1c8,
    0x011a_a210,
    0x011a_a258,
    0x011a_a2a0,
    0x011a_a2e8,
    0x011a_a330,
    0x011a_a3c0,
    0x011a_a408,
    0x011a_a450,
    0x011a_a498,
    0x011a_a4e0,
    0x011a_a528,
    0x011a_a8d0,
    0x011a_a9f0,
    0x011a_aa80,
    0x011a_aac8,
];

/// Maps the static formats and fills each with its own address moved by `seed`.
fn presets(e: &mut Engine, seed: u32) {
    e.map(0x011a_a000, 0x1000);
    for preset in PRESETS {
        for word in 0..0x11u32 {
            e.mem
                .set_u32(preset + 4 * word, preset.rotate_left(5) ^ seed ^ word);
        }
    }
}

/// The four mask sets the setter knows; the case picks one and may break it.
const MASK_SETS: [[u32; 4]; 5] = [
    [0xf800, 0x7e0, 0x1f, 0],
    [0xff, 0xff00, 0xff_0000, 0],
    [0x1f, 0x3e0, 0x7c00, 0x8000],
    [0xf00, 0xf0, 0xf, 0xf000],
    [0xff_0000, 0xff00, 0xff, 0xff00_0000],
];

/// `00a7c9f0`: every format and bits value the setter branches on, with each known mask set
/// (and a broken one), the bits masked to a byte.
#[test]
fn pixel_format_set_from_masks() {
    Diff::new(entry!(
        0x00a7_c9f0,
        pixel_format::set_from_masks(Ptr, u32, u8, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 8, 9, 7, 10]),
        Input::Of(&[0, 4, 8, 0x10, 0x18, 0x20, 0xff]),
        Input::Word,
    ])
    .max_cases(400)
    .setup(|e, c| {
        let seed = c.word(2);
        presets(e, seed);
        let this = e.mem.alloc(0x44);
        e.mem.write(this, &[0xaa; 0x44]);
        let masks = e.mem.alloc(0x10);
        let mut set = MASK_SETS[(seed as usize) % MASK_SETS.len()];
        if seed & 1 != 0 {
            set[0] ^= 1;
        }
        for (i, mask) in set.iter().enumerate() {
            e.mem.set_u32(masks + 4 * i as u32, *mask);
        }
        vec![this, c.word(0), c.word(1), masks]
    })
    .run()
    .assert_same();
}

/// A stream over an input (or output) block whose read (or write) function is a double.
fn stream(e: &mut Engine, input: bool, version: u32, values: Vec<u32>) -> u32 {
    let stream = e.mem.alloc(0x260);
    let block = e.mem.alloc(0x10);
    if input {
        e.mem.set_u32(stream + 0x24c, block);
        e.mem.set_u32(stream + 0xd8, version);
        e.mem.set_u32(block + 8, READ);
        let mut next = values.into_iter();
        e.register_double(READ, move |e, a| {
            let value = next.next().unwrap();
            e.mem.write(a[1], &value.to_le_bytes()[..a[2] as usize]);
            a[2].into_ret()
        });
    } else {
        e.mem.set_u32(stream + 0x250, block);
        e.mem.set_u32(block + 0xc, WRITE);
        e.register_double(WRITE, |_, a| a[2].into_ret());
    }
    stream
}

/// `00a7ced0`: the old path (versions before 0x0a030003, with and without the last word) and the
/// new one; the format words the stream hands out come from the case.
#[test]
fn pixel_format_load() {
    Diff::new(entry!(0x00a7_ced0, pixel_format::load(Ptr, Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[
            Input::Of(&[
                0x0a00_010a,
                0x0a00_010b,
                0x0a03_0002,
                0x0a03_0003,
                0x0a03_0004,
            ]),
            Input::Word,
        ])
        .max_cases(200)
        .setup(|e, c| {
            let seed = c.word(1);
            presets(e, seed);
            let values: Vec<u32> = (0..64u32)
                .map(|i| {
                    seed.wrapping_mul(0x9e37_79b9)
                        .wrapping_add(i.wrapping_mul(0x85eb_ca6b))
                })
                .collect();
            let stream = stream(e, true, c.word(0), values);
            let this = e.mem.alloc(0x44);
            e.mem.write(this, &[0xaa; 0x44]);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

/// `00a7d1a0`: every field written in order, with every byte pattern of the format block.
#[test]
fn pixel_format_save() {
    Diff::new(entry!(0x00a7_d1a0, pixel_format::save(Ptr, Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .max_cases(64)
        .setup(|e, c| {
            let this = e.mem.alloc(0x44);
            let seed = c.word(0);
            for word in 0..0x11u32 {
                e.mem
                    .set_u32(this + 4 * word, seed.rotate_left(word) ^ word);
            }
            let stream = stream(e, false, 0, vec![]);
            vec![this, stream]
        })
        .run()
        .assert_same();
}
