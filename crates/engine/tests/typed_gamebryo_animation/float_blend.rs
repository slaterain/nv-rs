//! Differential tests for the float blend interpolator's constructor, factory and clone, its type
//! query, its equality, its binary load and save and its viewer strings.
//!
//! The functions of the base class the constructor and the rest call are members of the animation
//! family, and each test stands in for them, so none names the family: a named family's members
//! may not be doubled. Nothing here makes a `typed_call!` into it, so no run is lost: the default
//! is still both threads' control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::float_blend;

/// The invalid float value (`0109a918`) a constructor stores: `-FLT_MAX`, a signalling NaN and a
/// quiet NaN with a payload (the x87 load quiets them).
const INVALIDS: [u32; 3] = [0xff7f_ffff, 0x7f80_0001, 0x7fc1_2345];

fn world(e: &mut Engine, invalid: u32) {
    e.map(0x0109_a000, 0x1000);
    e.mem.set_u32(0x0109_a918, invalid);
}

#[test]
fn constructor_stores_the_vtable_and_the_invalid_value() {
    Diff::new(entry!(
        0x00a40520,
        float_blend::construct(Ptr, u32, f32, u32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::F32,
        Input::Of(&[0, 1, 0xff]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e, INVALIDS[case.word(3) as usize]);
        e.register(0x00a3_70b0, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x10), a[2]);
            e.mem.set_u32(a[0].wrapping_add(0x14), a[1]);
            e.mem.set_u32(a[0].wrapping_add(0x18), a[3]);
            Ret::default()
        });
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this, 0x1111_1111);
        e.mem.set_u32(this + 0x30, 0x2222_2222);
        vec![this, case.word(0), case.f32(1).to_bits(), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn interpolator_is_correct_type_asks_the_slot() {
    Diff::new(entry!(
        0x00a40560,
        float_blend::interpolator_is_correct_type(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Of(&[0, 0x100])])
    .setup(|e, case| {
        let vtable = e.mem.alloc(0xb0);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 4, case.word(0));
        e.mem.set_u32(vtable + 0xa8, 0x0270_00a8);
        e.register(0x0270_00a8, |e, a| e.mem.u32(a[0] + 4).into_ret());
        vec![0x1234, object]
    })
    .run()
    .assert_same();
}

#[test]
fn factory_builds_the_object() {
    Diff::new(entry!(0x00a40580, float_blend::create() -> Ptr))
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e, INVALIDS[case.word(1) as usize]);
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| {
                    assert_eq!(a[0], 0x34);
                    e.mem.alloc(a[0]).into_ret()
                });
            }
            e.register(0x00a3_6890, |e, a| {
                e.mem.set_u32(a[0], 0x4444_4444);
                e.mem.set_u32(a[0].wrapping_add(0x30), 0x5555_5555);
                Ret::default()
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn is_equal_compares_the_value_after_the_base() {
    Diff::new(entry!(0x00a405b0, float_blend::is_equal(Ptr, Ptr) -> bool))
        .inputs(&[Input::Flag, Input::F32, Input::F32])
        .setup(|e, case| {
            let answer = case.word(0);
            e.register_double(0x00a3_6fd0, move |_, _| answer.into_ret());
            let a = e.mem.alloc(0x34);
            let b = e.mem.alloc(0x34);
            e.mem.set_u32(a + 0x30, case.f32(1).to_bits());
            e.mem.set_u32(b + 0x30, case.f32(2).to_bits());
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn clone_copies_the_members_and_the_value() {
    Diff::new(entry!(
        0x00a405f0,
        float_blend::create_clone(Ptr, Ptr) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::F32, Input::Of(&[0, 1, 2])])
    .expect_stops(|case| case.word(0) == 0)
    .setup(|e, case| {
        world(e, INVALIDS[case.word(2) as usize]);
        if case.word(0) == 0 {
            e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
        } else {
            e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        }
        e.register(0x00a3_6890, |e, a| {
            e.mem.set_u32(a[0], 0x4444_4444);
            Ret::default()
        });
        e.register(0x00a3_7510, |e, a| {
            e.mem.set_u32(a[1].wrapping_add(8), a[2]);
            Ret::default()
        });
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 0x30, case.f32(1).to_bits());
        vec![this, 0x9876]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_value() {
    Diff::new(entry!(0x00a40870, float_blend::load_binary(Ptr, Ptr)))
        .inputs(&[Input::F32])
        .setup(|e, case| {
            e.register(0x00a3_7980, |_, _| Ret::default());
            let stream = e.mem.alloc(0x260);
            let input = e.mem.alloc(0x20);
            e.mem.set_u32(stream + 0x24c, input);
            e.mem.set_u32(input + 8, 0x0270_0100);
            let source = e.mem.alloc(4);
            e.mem.set_u32(source, case.f32(0).to_bits());
            e.mem.set_u32(input + 0x10, source);
            e.register(0x0270_0100, |e, a| {
                assert_eq!(e.mem.u32(a[3]), a[2]);
                let at = e.mem.u32(a[0] + 0x10) + e.mem.u32(a[0] + 4);
                for i in 0..a[2] {
                    let byte = e.mem.u8(at + i);
                    e.mem.set_u8(a[1] + i, byte);
                }
                a[2].into_ret()
            });
            let this = e.mem.alloc(0x34);
            e.mem.set_u32(this + 0x30, 0x2222_2222);
            vec![this, stream]
        })
        .local_at(0x0270_0100, 3, 4)
        .run()
        .assert_same();
}

#[test]
fn save_binary_writes_the_value() {
    Diff::new(entry!(0x00a408b0, float_blend::save_binary(Ptr, Ptr)))
        .inputs(&[Input::F32])
        .setup(|e, case| {
            e.register(0x00a3_7ec0, |_, _| Ret::default());
            let stream = e.mem.alloc(0x260);
            let output = e.mem.alloc(0x20);
            e.mem.set_u32(stream + 0x250, output);
            e.mem.set_u32(output + 0xc, 0x0270_0104);
            let destination = e.mem.alloc(4);
            e.mem.set_u32(output + 0x10, destination);
            e.register(0x0270_0104, |e, a| {
                assert_eq!(e.mem.u32(a[3]), a[2]);
                let at = e.mem.u32(a[0] + 0x10) + e.mem.u32(a[0] + 4);
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(at + i, byte);
                }
                a[2].into_ret()
            });
            let this = e.mem.alloc(0x34);
            e.mem.set_u32(this + 0x30, case.f32(0).to_bits());
            vec![this, stream]
        })
        .local_at(0x0270_0104, 3, 4)
        .run()
        .assert_same();
}

#[test]
fn viewer_strings_add_the_class_and_the_value() {
    const LOG: u32 = 0x0300_0000;
    Diff::new(entry!(
        0x00a408f0,
        float_blend::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[Input::F32, Input::Of(&[0, 1, 4]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x00a3_8080, |_, _| Ret::default());
        e.map(0x011f_3000, 0x1000);
        e.map(LOG, 0x1000);
        e.mem.set_u32(0x011f_3e58, 0x0109_7000);
        e.register(0x00a7_d330, |_, a| a[0].into_ret());
        e.register(0x00a7_d550, |e, a| {
            e.mem.set_u32(LOG + 0x100, a[1]);
            a[0].into_ret()
        });
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            let index = a[1];
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(LOG + 4 * index, text);
            e.mem.set_u16(a[0] + 0xa, index as u16 + 1);
            Ret::default()
        });
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, case.word(1) as u16);
        e.mem.set_u16(strings + 0xa, case.word(2) as u16);
        e.mem.set_u16(strings + 0xe, 4);
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 0x30, case.f32(0).to_bits());
        vec![this, strings]
    })
    .local_at(0x0096_ae90, 2, 4)
    .run()
    .assert_same();
}
