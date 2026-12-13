//! The PP lighting derived class's methods (`engine_typed::shader::pp_lighting`, from
//! `run_00bb4520`) against the translations: the constructor and destructor, the RTTI getter,
//! the create function, the pass set-up and the vtable jumps.
//!
//! What stands in: the base class's constructor and destructor, the base methods the jumps
//! reach, the allocation, the pass list's maker and `Add`.

use super::{ret, set, vtable, Common};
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

#[test]
fn pp_lighting_more_slots() {
    // The constructor taking an object.
    Diff::new(entry!(
        0x00bb_4540,
        shader::pp_lighting::construct_with_object(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0x0b10_0000])])
    .setup(|e, _case| {
        e.register(0x00b6_6f50, |_, _| Ret::default());
        let this = e.mem.alloc(0x108);
        e.mem.write(this, &[0xcc; 0x108]);
        let object = e.mem.alloc(0x10);
        let vt = vtable(e, &[]);
        set(e, object, vt);
        e.register(super::VT_FN + 0xcc, |_, _| Ret::default());
        vec![this, object]
    })
    .run()
    .assert_same();
    // The deleting destructor: the flag word.
    Diff::new(entry!(
        0x00bb_4650,
        shader::pp_lighting::delete_object(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0xffff_fffe])])
    .setup(|e, case| {
        e.register(0x00b6_7380, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = e.mem.alloc(0x108);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
    // The clone: the allocation succeeds or fails; the process word.
    Diff::new(entry!(
        0x00bb_4680,
        shader::pp_lighting::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x00b6_6f50, |_, _| Ret::default());
        e.register(0x00b6_65d0, |_, _| Ret::default());
        let block = if case.word(0) != 0 { 0x0b01_0000 } else { 0 };
        e.map(0x0b01_0000, 0x1000);
        e.register_double(0x00aa_13e0, move |_, _| ret(block));
        let tls = e.tls();
        set(e, tls + 0x2b4, 0x55);
        let this = e.mem.alloc(0x108);
        vec![this, 0x7000]
    })
    .run()
    .assert_same();
    // The single pass: flags' bits 26/27, bit 1, colours; a pass already kept; the allocation
    // fails or not.
    Diff::new(entry!(
        0x00bb_5dd0,
        shader::pp_lighting::own_pass(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 2, 0x0400_0000, 0x0800_0000, 0x0600_0002]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        e.register(0x00ba_8ec0, |_, a| ret(a[0] + 0x10));
        let fail = case.word(3) != 0;
        e.register_double(0x00aa_3e40, move |e, a| {
            ret(if fail { 0 } else { e.mem.alloc(a[1].max(4)) })
        });
        let this = e.mem.alloc(0x108);
        set(e, this + 0x20, case.word(0));
        if case.word(1) != 0 {
            set(e, this + 0x100, 0x0b02_0000);
        }
        let geometry = e.mem.alloc(0xc0);
        let data = e.mem.alloc(0x30);
        set(e, data + 0x28, case.word(2));
        set(e, geometry + 0xb8, data);
        vec![this, geometry]
    })
    .run()
    .assert_same();
    // The geometry set-up: bit 19 of the flags; the geometry's property none or one; the
    // base's answer.
    Diff::new(entry!(
        0x00bb_5ff0,
        shader::pp_lighting::setup_geometry(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0x0008_0000]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let answer = case.word(2);
        e.register_double(0x00b6_7a40, move |_, _| ret(answer));
        let property = if case.word(1) != 0 { 0x0b03_0000 } else { 0 };
        e.register_double(0x00a5_9d30, move |_, _| ret(property));
        e.register(0x00a5_9d30, |_, _| ret(0));
        e.register(0x0065_4640, |_, _| Ret::default());
        let this = e.mem.alloc(0x108);
        set(e, this + 0x20, case.word(0));
        let geometry = e.mem.alloc(0xc0);
        vec![this, geometry]
    })
    .run()
    .assert_same();
}

#[test]
fn pp_lighting_viewer_strings() {
    // The array's size against its capacity: room or full.
    Diff::new(entry!(
        0x00bb_5fa0,
        shader::pp_lighting::get_viewer_strings(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(0x0120_0000, 0x1000);
        set(e, 0x0120_07b0, 0x0102_0000);
        e.register(0x00b6_90d0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, a| ret(a[0] + 1));
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            let value = e.mem.u32(a[2]);
            let base = e.mem.u32(a[0] + 4);
            e.mem.set_u32(base + 4 * a[1], value);
            Ret::default()
        });
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, 4);
        e.mem
            .set_u16(strings + 0xa, if case.word(0) != 0 { 4 } else { 1 });
        e.mem.set_u16(strings + 0xe, 4);
        let base = e.mem.alloc(0x40);
        set(e, strings + 4, base);
        vec![0x900, strings]
    })
    .run()
    .assert_same();
}
