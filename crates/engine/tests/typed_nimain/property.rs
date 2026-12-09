//! `NiProperty`'s natives against their translations: the binary load (only old files read the
//! flags) and the viewer strings.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{property, NIMAIN};

const OBJECT_NET_LOAD: u32 = 0x00a5_c080;
const PARENT_VIEWER: u32 = 0x00a5_ca80;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const RTTI: u32 = 0x011f_4420;
const FAKE_READ: u32 = 0x00ff_2700;

#[test]
fn property_load_binary() {
    Diff::new(entry!(0x00a5_d7f0, property::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0a00_0101, 0x0a00_0102, 0x0a00_0103, 0])])
        .setup(|e, c| {
            e.register(OBJECT_NET_LOAD, |_, _| Ret::default());
            e.register(FAKE_READ, |e, a| {
                e.mem.set_u16(a[1], 0xbeef);
                a[2].into_ret()
            });
            let this = e.mem.alloc(0x18);
            let stream = e.mem.alloc(0x5c4);
            let input = e.mem.alloc(0x10);
            e.mem.set_u32(input + 4, 10);
            e.mem.set_u32(input + 8, FAKE_READ);
            e.mem.set_u32(stream + 0xd8, c.word(0));
            e.mem.set_u32(stream + 0x24c, input);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn property_get_viewer_strings() {
    Diff::new(entry!(0x00a5_d850, property::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.map(0x011f_4000, 0x1000);
            e.mem.set_u32(RTTI, 0x5151_0001);
            e.register(PARENT_VIEWER, |_, _| Ret::default());
            e.register(GET_VIEWER_STRING, |_, _| 0x7777_0001u32.into_ret());
            e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(ARRAY_SET_AT, |_, _| Ret::default());
            let this = e.mem.alloc(0x40);
            let strings = e.mem.alloc(0x10);
            let (capacity, size) = match c.word(0) {
                0 => (4u16, 2u16),
                1 => (3, 3),
                2 => (0, 0),
                _ => (1, 0),
            };
            e.mem.set_u16(strings + 8, capacity);
            e.mem.set_u16(strings + 0xa, size);
            e.mem.set_u16(strings + 0xe, 5);
            vec![this, strings]
        })
        .run()
        .assert_same();
}
