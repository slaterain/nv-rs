//! `NiPixelFormat`'s default constructor and its format from RGBA masks, against their
//! translations.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{layout::NiPixelFormat, pixel_format, NIMAIN};

#[test]
fn pixel_format_default() {
    Diff::new(entry!(
        0x00a7_cca0,
        pixel_format::default(Ptr<NiPixelFormat>) -> Ptr<NiPixelFormat>
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        let this = e.mem.alloc(0x44);
        for offset in (0..0x44).step_by(4) {
            e.mem.set_u32(this + offset, 0xaaaa_aaaa);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn pixel_format_from_rgba_masks() {
    Diff::new(entry!(
        0x00a7_cd20,
        pixel_format::create_from_rgba_masks(
            Ptr<NiPixelFormat>,
            u8,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr<NiPixelFormat>
    ))
    .family(&NIMAIN)
    .translation_calls_plainly(&[0x00a7_cca0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Of(&[8, 16, 24, 32, 0]),
        Input::Of(&[0, 0xff, 0xff00, 0xff0000, 0xff00_0000, 0x0f0f, 0x1234_5678]),
        Input::Of(&[0, 0xff, 0x00ff, 0xff0000, 0x0000_ff00, 0xffff_ffff]),
        Input::Of(&[0, 0x1f, 0x7e0, 0xf800, 0x0f00, 0x8000_0000]),
        Input::Of(&[0, 0xff00_0000, 0x1, 0xffff_ffff]),
    ])
    .setup(|e, c| {
        let out = e.mem.alloc(0x44);
        for offset in (0..0x44).step_by(4) {
            e.mem.set_u32(out + offset, 0xbbbb_bbbb);
        }
        vec![out, c.word(0), c.word(1), c.word(2), c.word(3), c.word(4)]
    })
    .run()
    .assert_same();
}
