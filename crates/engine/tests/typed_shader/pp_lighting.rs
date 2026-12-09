//! The PP lighting derived class's methods (`engine_typed::shader::pp_lighting`, from
//! `run_00bb4520`) against the translations: the constructor and destructor, the RTTI getter,
//! the create function, the pass set-up and the vtable jumps.
//!
//! What stands in: the base class's constructor and destructor, the base methods the jumps
//! reach, the allocation, the pass list's maker and `Add`.

use super::{ret, set, Common};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader;

#[test]
fn pp_lighting_slots() {
    // The constructor on a filled object.
    Diff::new(entry!(
        0x00bb_4520,
        shader::pp_lighting::construct(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .setup(|e, _| {
        e.register(0x00b6_6f50, |_, _| Ret::default());
        let this = e.mem.alloc(0x108);
        e.mem.write(this, &[0xcc; 0x108]);
        vec![this]
    })
    .run()
    .assert_same();
    // The destructor.
    Diff::new(entry!(0x00bb_45b0, shader::pp_lighting::destroy(Ptr<_>)))
        .common()
        .setup(|e, _| {
            e.register(0x00b6_7380, |_, _| Ret::default());
            let this = e.mem.alloc(0x108);
            vec![this]
        })
        .run()
        .assert_same();
    // The RTTI getter.
    Diff::new(entry!(
        0x00bb_45c0,
        shader::pp_lighting::rtti(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        vec![this]
    })
    .run()
    .assert_same();
    // The three jumps: the word passed on, the bool answered.
    Diff::new(entry!(
        0x00bb_44f0,
        shader::pp_lighting::jump_68dc0(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234])])
    .setup(|e, case| {
        e.register(0x00b6_8dc0, |_, _| Ret::default());
        vec![0x1000, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_4500,
        shader::pp_lighting::jump_667e0(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let answer = case.word(0);
        e.register_double(0x00b6_67e0, move |_, _| ret(answer));
        vec![0x1000, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_4510,
        shader::pp_lighting::post_link_object(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234])])
    .setup(|e, case| {
        e.register(0x00b6_8fe0, |_, _| Ret::default());
        vec![0x1000, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn pp_lighting_create() {
    // The allocation succeeds or fails.
    Diff::new(entry!(0x00bb_45d0, shader::pp_lighting::create_object() -> u32))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x00b6_6f50, |_, _| Ret::default());
            let block = if case.word(0) != 0 { 0x0b00_0000 } else { 0 };
            e.map(0x0b00_0000, 0x1000);
            e.register_double(0x00aa_13e0, move |_, _| ret(block));
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn pp_lighting_setup_passes() {
    // The float at +0xe0 (swept, as words: negative, zero, positive, NaN); the +0xb8 block's
    // +0x28 set or not; the +0x9c block present or not with a bit 9; the flags' bit 1; the pass
    // list already holding a pass.
    Diff::new(entry!(
        0x00bb_5c90,
        shader::pp_lighting::setup_passes(Ptr<_>, u32) -> u32
    ))
    .common()
    .allow_nan_payloads()
    .inputs(&[
        Input::Of(&[0x3f80_0000, 0, 0xbf80_0000, 0x7fc0_0000]),
        Input::Flag,
        Input::Of(&[0, 1, 0x200]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        e.register(0x00ba_97b0, |_, _| Ret::default());
        e.register(0x00ba_9ee0, |_, _| Ret::default());
        let this = e.mem.alloc(0x108);
        e.mem.write(this, &[0xcc; 0x108]);
        set(e, this + 0xe0, case.word(0));
        e.mem.set_u8(this + 0x20, case.word(3) as u8);
        let list = e.mem.alloc(0x20);
        if case.word(4) != 0 {
            set(e, list + 0x10, 1);
        }
        set(e, this + 0x50, list);
        let geometry = e.mem.alloc(0xc0);
        let data = e.mem.alloc(0x30);
        set(e, data + 0x28, case.word(1));
        set(e, geometry + 0xb8, data);
        if case.word(2) != 0 {
            let block = e.mem.alloc(0x20);
            e.mem.set_u16(block + 0x18, case.word(2) as u16);
            set(e, geometry + 0x9c, block);
        }
        vec![this, geometry]
    })
    .run()
    .assert_same();
}
