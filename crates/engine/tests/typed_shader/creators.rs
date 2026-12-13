//! The shader manager's creators and pass-on slots (`engine_typed::shader::creators`) against the
//! translations: the creator of shader 0x18 and of a shader texture set, the base `LinkObject` and
//! `RegisterStreamables`, `CopyTo` and the empty `GetRenderPasses`.
//!
//! What stands in: the allocation, the declaration and shader constructors, the base calls, and
//! the virtual slots of the declaration and the shader (test functions past `.text` answering 0).

use super::{ret, set, vtable, Common};
use engine_core::abi::Unread;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader;

/// Where the stand-ins' objects are.
const DECLARATION: u32 = 0x0400_0000;
const SHADER: u32 = 0x0500_0000;

/// A stand-in for every virtual slot the creators reach.
fn slots(e: &mut Engine, list: &[u32]) {
    for slot in list {
        e.register(super::VT_FN + slot, |_, _| Ret::default());
    }
}

#[test]
fn creators_shader_18() {
    // The allocation succeeds or fails.
    Diff::new(entry!(
        0x00ba_58b0,
        shader::creators::make_shader_18() -> Ptr<_>
    ))
    .common()
    // A null shader is used as it is, and its slot call reads the zero page: both stop there.
    .expect_stops(|case| case.word(0) == 0)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(0x011f_9000, 0x1000);
        e.map(DECLARATION, 0x2000);
        e.map(SHADER, 0x1000);
        set(e, 0x011f_9508, 0x1234);
        e.register(0x00e7_6700, |_, _| ret(DECLARATION));
        let block = if case.word(0) != 0 { SHADER } else { 0 };
        e.register_double(0x00aa_13e0, move |_, _| ret(block));
        e.register(0x00ba_53f0, |_, a| ret(a[0]));
        slots(e, &[0x8c, 0x94, 0xb4, 0x4c, 0x13c, 0x140, 0x11c, 0xc0]);
        let vt = vtable(e, &[]);
        set(e, DECLARATION, vt);
        if block != 0 {
            set(e, SHADER, vt);
        }
        Vec::new()
    })
    .run()
    .assert_same();
}

#[test]
fn creators_texture_set_create() {
    // The allocation fails or succeeds; the block it answers.
    Diff::new(entry!(
        0x00ba_8a00,
        shader::creators::texture_set_create_object() -> u32
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0x4000, 0])])
    .setup(|e, case| {
        let block = if case.word(0) != 0 { case.word(1) } else { 0 };
        e.register_double(0x00aa_13e0, move |_, _| ret(block));
        e.register(0x0051_d0d0, |_, a| ret(a[0] + 1));
        Vec::new()
    })
    .run()
    .assert_same();
}

#[test]
fn creators_base_jumps() {
    // The object and the stream pass on; the base's answer.
    Diff::new(entry!(
        0x00ba_8a70,
        shader::creators::link_object(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0x1000, 0])])
    .setup(|e, case| {
        let this = e.mem.alloc(8);
        e.register(0x00a9_50c0, |_, _| ret(0x77));
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_8a80,
        shader::creators::register_streamables(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0x1000, 0])])
    .setup(|e, case| {
        let this = e.mem.alloc(8);
        e.register(0x00a9_9e40, |_, a| ret(a[1] + 1));
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn creators_render_passes_empty() {
    // The object and the six words it does not read (given, so each is taken).
    Diff::new(entry!(
        0x00ba_8a90,
        shader::creators::get_render_passes(
            Ptr<_>,
            Unread,
            Unread,
            Unread,
            Unread,
            Unread,
            Unread,
        ) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let this = e.mem.alloc(8);
        let mut words = vec![this];
        words.extend((1..=6).map(|i| i + case.word(0)));
        words
    })
    .run()
    .assert_same();
}

#[test]
fn creators_copy_to() {
    // The object's slot +0x98 answers 0.
    Diff::new(entry!(0x00ba_8aa0, shader::creators::copy_to(Ptr<_>, u32)))
        .common()
        .inputs(&[Input::Of(&[0x1000, 0x2000])])
        .setup(|e, case| {
            let this = e.mem.alloc(8);
            let vt = vtable(e, &[]);
            set(e, this, vt);
            e.register(super::VT_FN + 0x98, |_, _| Ret::default());
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}
