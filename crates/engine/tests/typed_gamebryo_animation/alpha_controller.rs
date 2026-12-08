//! Differential tests for `NiAlphaController`: the target's value, the clone and object factories,
//! the viewer strings and the target type test.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{alpha_controller, ANIMATION};

#[test]
fn get_target_float_value_reads_the_alpha() {
    // The target's alpha word: ordinary floats, the invalid marker and NaNs.
    Diff::new(entry!(
        0x00a5_69f0,
        alpha_controller::get_target_float_value(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let target = e.mem.alloc(0x48);
        e.mem.set_u32(target + 0x3c, case.f32(0).to_bits());
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(this + 0x2c, target);
        let value = e.mem.alloc(4);
        vec![this, value]
    })
    .run()
    .assert_same();
}

#[test]
fn create_clone_builds_the_controller_or_copies_into_nothing() {
    // Whether the allocation succeeds; the cloning word.
    Diff::new(entry!(
        0x00a5_6ae0,
        alpha_controller::create_clone(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, case| {
        let object = e.mem.alloc(0x38);
        let allocated = case.word(0) != 0;
        e.register_double(0x00aa_13e0, move |_, _| {
            if allocated {
                object.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(0x00a5_7640, |e, a| {
            e.mem.set_u8(a[0] + 4, 0x11);
            Ret::default()
        });
        e.register(0x00a5_7620, |e, a| {
            if a[1] != 0 {
                e.mem.set_u32(a[1] + 8, a[2]);
            }
            Ret::default()
        });
        let this = e.mem.alloc(0x38);
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_object_builds_the_controller() {
    // Whether the allocation succeeds.
    Diff::new(entry!(
        0x00a5_6b30,
        alpha_controller::create_object() -> Ptr<_>
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let object = e.mem.alloc(0x38);
        let allocated = case.word(0) != 0;
        e.register_double(0x00aa_13e0, move |_, _| {
            if allocated {
                object.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(0x00a5_7640, |e, a| {
            e.mem.set_u8(a[0] + 4, 0x11);
            Ret::default()
        });
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_appends_the_class_name_growing_a_full_array() {
    // The capacity (high 16 bits) and size (low 16 bits) of the viewer-string array; the class
    // name's string; the array's grow step.
    // The parent class's viewer strings are a stand-in here, so no family is named (it is now a
    // family member, which would replace the stand-in on the typed side only). The default
    // threads still run both control words.
    Diff::new(entry!(
        0x00a5_6b60,
        alpha_controller::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[
        Input::Of(&[
            0x0002_0004,
            0x0003_0003,
            0x0004_0000,
            0x0000_0005,
            0xffff_0000,
            0x0001_ffff,
        ]),
        Input::Of(&[0x7777_0001, 0, 0xffff_ffff]),
        Input::Of(&[0, 5, 0xffff]),
    ])
    .setup(|e, case| {
        e.map(0x011f_4084, 4);
        e.mem.set_u32(0x011f_4084, 0x5151_0001);
        let this = e.mem.alloc(0x38);
        let strings = e.mem.alloc(0x20);
        e.mem.set_u16(strings + 8, (case.word(0) >> 16) as u16);
        e.mem.set_u16(strings + 0xa, case.word(0) as u16);
        e.mem.set_u16(strings + 0xe, case.word(2) as u16);
        e.register(0x00a5_76c0, |_, _| Ret::default());
        let text = case.word(1);
        e.register_double(0x00a7_d330, move |_, _| text.into_ret());
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u32(a[0] + 0x18, a[1]);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            e.mem.set_u32(a[0] + 0x10, e.mem.u32(a[2]));
            e.mem.set_u32(a[0] + 0x14, a[1]);
            Ret::default()
        });
        vec![this, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn interp_target_is_correct_type_walks_the_rtti_chain() {
    // The chain's shape (the material class itself, one base down, a class that isn't one) and
    // whether the target is null.
    Diff::new(entry!(
        0x00bc_3050,
        alpha_controller::interp_target_is_correct_type(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, 0x0270_0008);
        let target = if case.word(1) == 0 {
            0
        } else {
            e.mem.alloc(0x20)
        };
        if target != 0 {
            e.mem.set_u32(target, vtable);
            let first = e.mem.alloc(8);
            e.mem.set_u32(target + 0x10, first);
            match case.word(0) {
                1 => e.mem.set_u32(first + 4, 0x011f_4a5c),
                2 => {
                    let second = e.mem.alloc(8);
                    e.mem.set_u32(first + 4, second);
                    e.mem.set_u32(second + 4, 0x011f_4a5c);
                }
                3 => {
                    let other = e.mem.alloc(8);
                    e.mem.set_u32(first + 4, other);
                }
                _ => e.mem.set_u32(first + 4, 0),
            }
        }
        e.register(0x0270_0008, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
        vec![0x1234, target]
    })
    .run()
    .assert_same();
}
