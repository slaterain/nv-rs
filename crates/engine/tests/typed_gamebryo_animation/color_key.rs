//! The differential test of `NiColorKey::GenInterp` (`engine_typed::animation::color_key`)
//! against its translation, at its exe address.
//!
//! The world: the `-FLT_MAX` double the first-key test compares with, the colour interpolation
//! table (every key type the test asks for points at one stand-in), five colour keys plus one past
//! the end the search may read, and the stand-in, which writes the ratio and both key addresses
//! into the local colour. Every comparison runs under both x87 control words: the ratio is x87
//! arithmetic and the key times are x87 loads.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::color_key;

const LOWEST_TIME: u32 = 0x0102_41b0;
const COLOR_KEY_INTERPOLATIONS: u32 = 0x011f_3cd8;
const INTERPOLATE: u32 = 0x7200_0000;
const KEY_SIZE: u32 = 0x14;

/// `count` colour keys of 0x14 bytes (time, then r, g, b, a) at times 0, 1, ..., the colour words
/// `0x100 * key + channel`, and one key past the end.
fn keys(e: &mut Engine, count: u32) -> u32 {
    let keys = e.mem.alloc(KEY_SIZE * (count + 1));
    for k in 0..=count {
        e.mem.set_f32(keys + k * KEY_SIZE, k as f32);
        for c in 0..4u32 {
            e.mem
                .set_u32(keys + k * KEY_SIZE + 4 + 4 * c, 0x100 * k + c);
        }
    }
    keys
}

#[test]
fn color_key_gen_interp() {
    // The time; the key type; the key count; the last index; the key size.
    Diff::new(entry!(
        0x00a2_96c0,
        color_key::gen_interp(Ptr, f32, Ptr, u32, u32, Ptr, u8) -> Ptr
    ))
    .inputs(&[
        Input::F32,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[1, 2, 5]),
        Input::Of(&[0, 2, 4, 5]),
        Input::Of(&[0x14, 0x10]),
    ])
    .max_cases(600)
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        e.map(0x0102_4000, 0x1000);
        e.set_global(LOWEST_TIME, f64::from(f32::MIN));
        e.map(0x011f_3000, 0x1000);
        for kind in 0..3u32 {
            e.mem
                .set_u32(COLOR_KEY_INTERPOLATIONS + 4 * kind, INTERPOLATE);
        }
        e.register(INTERPOLATE, |e, a| {
            e.mem.set_u32(a[3], a[0]);
            e.mem.set_u32(a[3] + 4, a[1]);
            e.mem.set_u32(a[3] + 8, a[2]);
            Ret::default()
        });
        let count = case.word(2);
        let keys = keys(e, count.max(5));
        let result = e.mem.alloc(16);
        let last = e.mem.alloc(4);
        e.mem.set_u32(last, case.word(3));
        vec![
            result,
            case.f32(0).to_bits(),
            keys,
            case.word(1),
            count,
            last,
            case.word(4),
        ]
    })
    .run()
    .assert_same();
}
