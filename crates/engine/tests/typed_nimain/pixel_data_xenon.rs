//! `NiPixelData::AllocateData` against its translation: the one allocation carved into the
//! pixels and the width, height and offset tables.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{pixel_data_xenon, NIMAIN};

const ALLOCATE: u32 = 0x00aa_1070;

#[test]
fn pixel_data_allocate_data() {
    Diff::new(entry!(
        0x00a8_f010,
        pixel_data_xenon::allocate_data(Ptr<pixel_data_xenon::NiPixelData>, u32, u32, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 16]),
        Input::Of(&[0, 1, 2, 6]),
        Input::Of(&[0, 1, 3, 4, 10, 16, 0x4000_0000]),
    ])
    .setup(|e, c| {
        let this = e.mem.alloc(0x74);
        e.register(ALLOCATE, |e, a| {
            let size = if a[0] > 0x1000 { 0x1000 } else { a[0] };
            e.mem.alloc(size.max(4)).into_ret()
        });
        vec![this, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}
