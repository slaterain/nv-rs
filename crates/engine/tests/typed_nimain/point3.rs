//! `NiPoint3::GetViewerString` against its translation: the text is sized from the name and each
//! component is widened to a double for `NiSprintf`.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{layout::NiPoint3, point3, NIMAIN};

const ALLOCATE_TEXT: u32 = 0x00aa_1070;
const NI_SPRINTF: u32 = 0x00a3_05b0;

#[test]
fn point3_get_viewer_string() {
    Diff::new(entry!(
        0x00a5_9af0,
        point3::get_viewer_string(Ptr<NiPoint3>, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 7, 8]),
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, c| {
        let name = e.mem.alloc(0x20);
        let text: &[u8] = match c.word(0) {
            0 => b"\0",
            1 => b"a\0",
            2 => b"m_kPos\0",
            3 => b"a much longer name\0",
            7 => b"1234567\0",
            _ => b"xy\0",
        };
        e.mem.write(name, text);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, c.f32(1).to_bits());
        e.mem.set_u32(this + 4, c.f32(2).to_bits());
        e.mem.set_u32(this + 8, c.f32(3).to_bits());
        e.mem.set_u32(this + 0xc, 0xdead_beef);
        e.register(ALLOCATE_TEXT, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NI_SPRINTF, |_, _| Ret::default());
        vec![this, name]
    })
    .run()
    .assert_same();
}
