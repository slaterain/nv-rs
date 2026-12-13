//! `NiPlane::GetViewerString` against its translation: the text is sized from the prefix and the
//! plane's four floats are widened to doubles for `NiSprintf`.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{layout::NiPlane, plane, NIMAIN};

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_SPRINTF: u32 = 0x00a3_05b0;

#[test]
fn plane_get_viewer_string() {
    Diff::new(entry!(
        0x00a6_9a60,
        plane::get_viewer_string(Ptr<NiPlane>, u32) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Of(&[0, 1, 5, 6]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, c| {
        let prefix = e.mem.alloc(0x10);
        let text: &[u8] = match c.word(0) {
            0 => b"\0",
            1 => b"p\0",
            5 => b"plane\0",
            _ => b"a longer prefix\0",
        };
        e.mem.write(prefix, text);
        let this = e.mem.alloc(0x10);
        for i in 0..4u32 {
            e.mem.set_u32(this + 4 * i, c.f32(1 + i as usize).to_bits());
        }
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NI_SPRINTF, |_, _| Ret::default());
        vec![this, prefix]
    })
    .run()
    .assert_same();
}
