//! The tall grass shader property's methods (`engine_typed::shader::tall_grass`) against the
//! translations: the RTTI getter, the initialising slot, the field setters and the pass set-up.
//!
//! What stands in: the shader's initialize call (a double that records the allocation context it
//! runs under); the object's virtual slots are test functions past `.text` answering 0.

use super::{ret, set, vtable, Common};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader;

/// Where the recorded allocation context goes.
const RECORD: u32 = 0x0f00_0000;

#[test]
fn tall_grass_rtti_and_fields() {
    Diff::new(entry!(
        0x00ba_a630,
        shader::tall_grass::tall_grass_get_rtti() -> Ptr<_>
    ))
    .common()
    .setup(|_, _| Vec::new())
    .run()
    .assert_same();
    // The word and the byte, the byte from any word's low byte.
    Diff::new(entry!(
        0x00ba_a640,
        shader::tall_grass::tall_grass_set_fields(Ptr<_>, u32, u8)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234_5678, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x128);
        e.mem.write(this, &[0xcc; 0x128]);
        vec![this, case.word(0), case.word(0) >> 24]
    })
    .run()
    .assert_same();
}

#[test]
fn tall_grass_initialize() {
    // The initialize answer: false or true; the allocation context before 0x55.
    Diff::new(entry!(
        0x00ba_a660,
        shader::tall_grass::tall_grass_initialize(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(RECORD, 0x1000);
        let answer = if case.word(0) != 0 { 1 } else { 0 };
        e.register_double(0x00e8_0570, move |e, _| {
            let tls = e.tls();
            e.mem.set_u32(RECORD, e.mem.u32(tls + 0x2b4));
            ret(answer)
        });
        let this = e.mem.alloc(0x138);
        let vt = vtable(e, &[]);
        set(e, this, vt);
        for slot in [0x12cu32, 0x134, 0x130] {
            e.register(super::VT_FN + slot, |_, _| Ret::default());
        }
        let tls = e.tls();
        set(e, tls + 0x2b4, 0x55);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn tall_grass_pass_word() {
    // The fourth word's +0x10 passed to the object's slot +0x24.
    Diff::new(entry!(
        0x00ba_a700,
        shader::tall_grass::tall_grass_pass_word(
            Ptr<_>,
            u32,
            u32,
            u32,
            Ptr<_>,
            u32,
            u32,
            u32,
        ) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x9999])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x20);
        let object = e.mem.alloc(0x10);
        let vt = vtable(e, &[]);
        e.register(super::VT_FN + 0x24, |_, _| Ret::default());
        set(e, object, vt);
        set(e, this + 0x1c, object);
        let holder = e.mem.alloc(0x14);
        set(e, holder + 0x10, case.word(0));
        vec![this, 1, 2, 3, holder, 5, 6, 7]
    })
    .run()
    .assert_same();
}
