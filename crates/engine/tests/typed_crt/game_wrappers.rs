//! The game's own wrappers over runtime routines (`engine_typed::crt::game_wrappers`), each against
//! its translation. The routines they wrap run as the family's natives, but `vsprintf_s`, which
//! stands in (logging the words its `va_list` points at), so that test names no family.

use super::*;
use engine_typed::crt::game_wrappers;

#[test]
fn swap_word_in_place() {
    Diff::new(entry!(
        0x0040_1080,
        game_wrappers::swap_word_in_place(Ptr, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0x1122_3344, 0, 0x6b6b_6b6b, 0xff00_00ff]),
        Input::Flag,
    ])
    .setup(with(|e, case| {
        e.mem.set_u32(OUT, case.word(0));
        e.mem.set_u32(OUT + 4, 0x6b6b_6b6b);
        vec![OUT, case.word(1)]
    }))
    .run()
    .assert_same();
}

#[test]
fn floor_float() {
    Diff::new(entry!(0x0040_6ce0, game_wrappers::floor_float(f32) -> f32))
        .floor_wrapper()
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_6cc0, game_wrappers::floor_float_copy(f32) -> f32))
        .floor_wrapper()
        .run()
        .assert_same();
}

#[test]
fn round_to_int() {
    Diff::new(entry!(0x0040_6d90, game_wrappers::round_to_int(f32) -> i32))
        .common()
        .inputs(&[Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .setup(|_, case| vec![case.f32(0).to_bits()])
        .run()
        .assert_same();
}

#[test]
fn round_to_int_under_each_rounding_mode() {
    // Halves of both parities, both signs, and the edges of a word, under the four rounding modes
    // (nearest, down, up, chop) at both precisions.
    const TIES: &[u32] = &[
        0x3f00_0000, // 0.5
        0x3fc0_0000, // 1.5
        0x4020_0000, // 2.5
        0xc020_0000, // -2.5
        0xbfc0_0000, // -1.5
        0xbf00_0000, // -0.5
        0x4f00_0000, // 2^31
        0xcf00_0000, // -2^31
        0x7fc0_0000, // NaN
    ];
    Diff::new(entry!(0x0040_6d90, game_wrappers::round_to_int(f32) -> i32))
        .common()
        .control_words(&[0x027f, 0x067f, 0x0a7f, 0x0e7f, 0x007f, 0x087f])
        .inputs(&[Input::Of(TIES)])
        .setup(|_, case| vec![case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn strcpy_and_strcat() {
    Diff::new(entry!(0x0040_6d30, game_wrappers::strcpy_s(Ptr, u32, Ptr) -> i32))
        .string_wrapper()
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_6d50, game_wrappers::strcat_s(Ptr, u32, Ptr) -> i32))
        .string_wrapper()
        .run()
        .assert_same();
}

#[test]
fn sprintf_s() {
    // No variable words, one, three.
    Diff::new((0x0040_6d00, game_wrappers::sprintf_s as AbiFn))
        .by_address()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0x10, 0])])
        .setup(|e, case| {
            world(e);
            e.register(0x00ec_6bb5, |e, a| {
                for &word in &a[..4] {
                    log(e, 0x6bb5, word);
                }
                for k in 0..3 {
                    log(e, 0x6bb6, e.mem.u32(a[3] + 4 * k));
                }
                ret(a[1] ^ 0x6b)
            });
            let mut words = vec![OUT, case.word(1), PAGE + 0x10];
            words.extend((0..case.word(0)).map(|k| 0x6b6b_0000 + k));
            words
        })
        .run()
        .assert_same();
}

trait FloorWrapper {
    fn floor_wrapper(self) -> Diff;
}

impl FloorWrapper for Diff {
    fn floor_wrapper(self) -> Diff {
        self.common()
            .translation_calls_plainly(&[0x00ed_4563])
            .inputs(&[Input::F32, Input::Of(&[4, 0])])
            .float_sweep(FLOAT_SWEEP)
            .setup(with(|_, case| vec![case.f32(0).to_bits()]))
    }
}

trait StringWrapper {
    fn string_wrapper(self) -> Diff;
}

impl StringWrapper for Diff {
    fn string_wrapper(self) -> Diff {
        self.common()
            .inputs(&[
                Input::Of(&[1, 0, 2]),
                Input::Of(&[0, 1, 3, 6, 0x10, 0x60]),
                Input::Of(S_OR_NULL),
                Input::Of(&[0]),
            ])
            .max_cases(200)
            .setup(with(|e, case| {
                e.mem.write(OUT + 0x80, b"ab\0");
                let dst = match case.word(0) {
                    0 => 0,
                    1 => OUT + 0x82,
                    _ => OUT + 0x80,
                };
                vec![dst, case.word(1), case.word(2)]
            }))
    }
}
