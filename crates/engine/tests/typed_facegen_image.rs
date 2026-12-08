//! The differential tests of `BSFaceGenImage` (`engine_typed::facegen::image`: its constructor
//! `0064ccf0`, destructors `0064ce20` and `0064cdf0`, the debug texture flag `0064d870`, its
//! colours from the texture `0064d880` and the pixel data's getters `0064da80`, `0064daa0`,
//! `0064dac0`) against their translations, on images whose colour vector is real (the vector's
//! constructor `0065c750`, its `_Buy` `0065d0d0`, destructor `0065c7c0`, iterators and the
//! family's own vector functions), the rest stand-ins over the case's objects: the `NiRefObject`
//! base, the `NiPointer` functions, the texture's virtual width and height, its conversion and
//! pixel data, the game's free. The colour vector's library helpers the typed functions do in
//! place, and the colours' checked `operator[]` (`0064db20`, four calls a pixel in the
//! translation), are left out of the call comparison ([`IGNORED`]); every other call, every byte
//! of memory and the heap compare. Each test's name starts `facegen_image_`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::facegen::{self, image};

/// What the typed functions do in place: the colour vector's helpers (as in
/// `typed_facegen_colours.rs`) and its checked `operator[]`.
const IGNORED: [u32; 25] = [
    0x0065_e750,
    0x0065_fd70,
    0x0065_fe40,
    0x006e_6da0,
    0x0065_e9a0,
    0x0064_e2d0,
    0x0064_e380,
    0x0064_dee0,
    0x0064_e550,
    0x0064_e710,
    0x0064_e7d0,
    0x0064_e8c0,
    0x0064_e5a0,
    0x0064_e7f0,
    0x0064_e3f0,
    0x0064_e600,
    0x0064_e630,
    0x0064_e840,
    0x0064_e920,
    0x0064_e9c0,
    0x0064_e680,
    0x0064_e6c0,
    0x0064_e860,
    0x0064_e980,
    0x0064_db20,
];

/// The test's words: the counters of `_invalid_parameter_noinfo`, the length error's throw
/// (`0065f640` is the face family's, through `_CxxThrowException`) and the frees.
const TEST: u32 = 0x0300_0000;
const INVALID: u32 = TEST;
const LENGTH_ERRORS: u32 = TEST + 4;
const FREES: u32 = TEST + 8;
/// The texture's vtable (its width and height at 0x94 and 0x98, stand-ins that read the texture's
/// +8 and +0xC).
const TEXTURE_VTABLE: u32 = TEST + 0x800;
const TEXTURE_WIDTH: u32 = TEST + 0xf00;
const TEXTURE_HEIGHT: u32 = TEST + 0xf10;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn counted(e: &mut Engine, at: u32) -> Ret {
    let n = e.mem.u32(at);
    e.mem.set_u32(at, n + 1);
    ret(0)
}

/// The stand-ins: the `NiRefObject` base's constructor (its count cleared) and destructor, the
/// `NiPointer` constructor and assignment (the word stored) and destructor (the word cleared), the
/// texture's vtable, the free (counted), and the counters.
fn stand_ins(e: &mut Engine) {
    e.map(TEST, 0x1000);
    e.register(0x00ec_7c56, |e, _| counted(e, INVALID));
    e.register(0x00ec_7894, |e, _| counted(e, LENGTH_ERRORS));
    e.register(0x0049_68b0, |e, a| {
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(0x0049_6910, |e, a| {
        e.mem.set_u32(a[0], 0x0700_0010);
        ret(0)
    });
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0045_cec0, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(0)
    });
    e.register(0x00aa_1460, |e, _| counted(e, FREES));
    e.register(TEXTURE_WIDTH, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.register(TEXTURE_HEIGHT, |e, a| ret(e.mem.u32(a[0] + 0xc)));
    e.mem.set_u32(TEXTURE_VTABLE + 0x94, TEXTURE_WIDTH);
    e.mem.set_u32(TEXTURE_VTABLE + 0x98, TEXTURE_HEIGHT);
}

/// A texture of `width` by `height` (0x10 bytes: the vtable, its count, the width and height).
fn texture(e: &mut Engine, width: u32, height: u32) -> u32 {
    let texture = e.mem.alloc(0x10);
    e.mem.set_u32(texture, TEXTURE_VTABLE);
    e.mem.set_u32(texture + 8, width);
    e.mem.set_u32(texture + 0xc, height);
    texture
}

#[test]
fn facegen_image_construct() {
    Diff::new(entry!(0x0064_ccf0, image::construct(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .family(&leaf::LEAVES)
        .inputs(&[
            // No texture, one of 256 by 256, one of 0 by 3.
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let this = e.mem.alloc(0x2c);
            for k in 0..11 {
                e.mem.set_u32(this + 4 * k, 0x0700_0100 + k);
            }
            let texture = match case.word(0) {
                1 => texture(e, 256, 256),
                2 => texture(e, 0, 3),
                _ => 0,
            };
            vec![this, texture]
        })
        .run()
        .assert_same();
}

/// An image (0x2C bytes) with a texture pointer word, a real colour vector of `size` colours, a
/// width and a height.
fn an_image(e: &mut Engine, size: u32) -> u32 {
    let this = e.mem.alloc(0x2c);
    e.mem.set_u32(this, 0x0700_0020);
    e.mem.set_u32(this + 4, 1);
    e.mem.set_u32(this + 8, 0x0700_0030);
    let vector = this + 0xc;
    e.call(0x0065_c750, &args![vector]);
    if size != 0 {
        e.call(0x0065_d0d0, &args![vector, size]);
        let first = e.mem.u32(vector + 0xc);
        for k in 0..4 * size {
            e.mem.set_u32(first + 4 * k, 0x3f80_0000 + k);
        }
        e.mem.set_u32(vector + 0x10, first + 16 * size);
    }
    e.mem.set_u32(this + 0x24, 2);
    e.mem.set_u32(this + 0x28, 3);
    this
}

#[test]
fn facegen_image_destructors() {
    Diff::new(entry!(0x0064_ce20, image::destruct(Ptr)))
        .family(&facegen::FACEGEN)
        .family(&leaf::LEAVES)
        .ignore_calls(&IGNORED)
        .inputs(&[Input::Of(&[0, 1, 6])])
        .setup(|e, case: &Case| {
            stand_ins(e);
            vec![an_image(e, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0064_cdf0,
        image::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .family(&leaf::LEAVES)
    .ignore_calls(&IGNORED)
    .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        stand_ins(e);
        vec![an_image(e, case.word(0)), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_image_debug_texture_flag() {
    Diff::new(entry!(0x0064_d870, image::debug_texture_flag() -> u8))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case: &Case| {
            e.map(0x011f_9000, 0x1000);
            e.mem.set_u8(0x011f_94b0, case.word(0) as u8);
            Vec::new()
        })
        .run()
        .assert_same();
}

/// Pixel data (0x64 bytes) of `levels` levels, level 0 `width` by `height` of four bytes a pixel
/// and level 1 a quarter of it, two faces: its pixels at +0x50, the width and height tables at
/// +0x54 and +0x58, the offset table at +0x5C (an entry a level, then a face's size) and the level
/// count at +0x60. Each byte is its own.
fn pixel_data(e: &mut Engine, width: u32, height: u32, levels: u32) -> u32 {
    let data = e.mem.alloc(0x64);
    let level_0 = 4 * width * height;
    let level_1 = level_0 / 4;
    let face = level_0 + level_1;
    let pixels = e.mem.alloc((2 * face).max(4));
    for k in 0..2 * face {
        e.mem.set_u8(pixels + k, (k * 37 + 11) as u8);
    }
    let widths = e.mem.alloc(8);
    let heights = e.mem.alloc(8);
    let offsets = e.mem.alloc(12);
    e.mem.set_u32(widths, width);
    e.mem.set_u32(widths + 4, width / 2);
    e.mem.set_u32(heights, height);
    e.mem.set_u32(heights + 4, height / 2);
    e.mem.set_u32(offsets, 0);
    e.mem.set_u32(offsets + 4, level_0);
    e.mem.set_u32(offsets + 8, face);
    e.mem.set_u32(data + 0x50, pixels);
    e.mem.set_u32(data + 0x54, widths);
    e.mem.set_u32(data + 0x58, heights);
    e.mem.set_u32(data + 0x5c, offsets);
    e.mem.set_u32(data + 0x60, levels);
    data
}

#[test]
fn facegen_image_pixel_data() {
    let inputs = [Input::Of(&[0, 1]), Input::Of(&[0, 1, 7])];
    let words =
        |e: &mut Engine, case: &Case| vec![pixel_data(e, 4, 2, 2), case.word(0), case.word(1)];
    Diff::new(entry!(0x0064_dac0, image::pixel_bytes(u32, u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&inputs)
        .setup(words)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_da80, image::level_width(u32, u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&inputs)
        .setup(words)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_daa0, image::level_height(u32, u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&inputs)
        .setup(words)
        .run()
        .assert_same();
}

/// The images `0064d880` reads: (colours already, a texture, its conversion answers one, width,
/// height of its level 0).
const COLOUR_CASES: [(u32, bool, bool, u32, u32); 7] = [
    (2, true, true, 2, 1),
    (0, false, true, 2, 1),
    (0, true, false, 2, 1),
    (0, true, true, 2, 1),
    (0, true, true, 3, 5),
    (0, true, true, 0, 4),
    (0, true, true, 1, 1),
];

#[test]
fn facegen_image_colour_vector() {
    Diff::new(entry!(0x0064_d880, image::colour_vector(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .family(&leaf::LEAVES)
        .ignore_calls(&IGNORED)
        .inputs(&[Input::Of(&[3, 0, 1, 2, 4, 5, 6])])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let (size, held, converts, width, height) = COLOUR_CASES[case.word(0) as usize];
            let this = an_image(e, size);
            if !held {
                e.mem.set_u32(this + 8, 0);
            }
            let data = pixel_data(e, width, height, 1);
            let converted = if converts {
                let converted = e.mem.alloc(8);
                e.mem.set_u32(converted, data);
                converted
            } else {
                0
            };
            // The conversion answers the converted texture; its pixel data is its first word.
            e.register_double(0x00b6_bbd0, move |_, _| ret(converted));
            e.register(0x004b_70d0, |e, a| ret(e.mem.u32(a[0])));
            vec![this]
        })
        .run()
        .assert_same();
}
