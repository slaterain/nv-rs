//! `NiPoint3::UnitizeVectors` against its translation: the unrolled passes and the tail, the
//! table square root, and zero-length points.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{layout::NiPoint3, point3_xenon, NIMAIN};

const SQRT_TABLE_POINTER: u32 = 0x011f_4aa8;

/// Twelve points' worth of words: a mix of ordinary lengths, a zero point, denormals and NaNs.
const POINTS: &[u32] = &[
    0x4040_0000,
    0x4080_0000,
    0x0000_0000, // (3, 4, 0)
    0x0000_0000,
    0x0000_0000,
    0x0000_0000, // zero
    0x3f80_0000,
    0x4000_0000,
    0x4000_0000, // (1, 2, 2)
    0x0000_0000,
    0x0000_0000,
    0x40a0_0000, // (0, 0, 5)
    0x4000_0000,
    0x0000_0000,
    0x0000_0000, // (2, 0, 0)
    0xbf80_0000,
    0x3f80_0000,
    0x3f80_0000, // (-1, 1, 1)
    0x0000_0001,
    0x8000_0001,
    0x007f_ffff, // denormals
    0x7f80_0000,
    0xff80_0000,
    0x7fc0_0000, // infinities and a NaN
    0x7f80_0001,
    0x7fc1_2345,
    0xffc0_0000, // signalling and quiet NaNs
    0x0080_0000,
    0x4f00_0000,
    0xcf00_0000, // the normal edge and 2^31
    0x3eaa_aaab,
    0x3dcc_cccd,
    0x8000_0000, // rounding values and -0
    0x4120_0000,
    0x4120_0000,
    0x4120_0000, // (10, 10, 10)
];

#[test]
fn point3_unitize_vectors() {
    Diff::new(entry!(
        0x00a7_e960,
        point3_xenon::unitize_vectors(Ptr<NiPoint3>, i32, u32)
    ))
    .family(&NIMAIN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 8, 12]),
        Input::Of(&[0xc, 0x10, 0]),
    ])
    .setup(|e, c| {
        e.map(0x011f_4000, 0x1000);
        let table = e.mem.alloc(0x400);
        for i in 0..0x100u32 {
            e.mem.set_u32(table + 4 * i, (i << 15) & 0x7f_ffff);
        }
        e.mem.set_u32(SQRT_TABLE_POINTER, table);
        let points = e.mem.alloc(0x200);
        for (i, word) in POINTS.iter().enumerate() {
            e.mem.set_u32(points + 4 * i as u32, *word);
        }
        vec![points, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}
