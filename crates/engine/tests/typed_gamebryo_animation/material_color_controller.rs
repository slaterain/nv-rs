//! The differential tests of `engine_typed::animation::material_color_controller` against the
//! translations in `engine_gamebryo`'s `nimaterialcolorcontroller.rs`: each native function runs on
//! the same memory and inputs as its translation, under both x87 control words, and the results,
//! the memory written and the calls made are compared.
//!
//! The world: controller objects with their color selector, target and interpolator; materials
//! with their colors; streams with their binary input streams; interpolators, viewer-string arrays
//! and the exe's constants.
//!
//! A `typed_call!` into the animation family goes by address here (`goes_by_address`): the callee
//! itself is doubled, so the test compares this function's own work, and the callee's direct
//! branch runs in its own test.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::material_color_controller;

/// The exe's constants the code reads.
const RTTI: u32 = 0x011f_3f88;
const BLACK_COLOR: u32 = 0x011f_4998;

/// The callees the setup doubles.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const POINT3_INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a5_7c80;
const COPY_MEMBERS: u32 = 0x00a5_7620;
const BASE_IS_EQUAL: u32 = 0x00a5_7c10;
const BASE_LOAD_BINARY: u32 = 0x00a5_7c70;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_SKIP_LINK: u32 = 0x00a6_45b0;
const POINT3_INTERPOLATOR_CONSTRUCT: u32 = 0x00a4_95f0;
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a5_7d10;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at.wrapping_add(4 * i), *v);
    }
}

/// A vtable whose slots hold `target`s.
fn table(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let size = slots.iter().map(|(slot, _)| slot + 4).max().unwrap_or(4);
    let table = e.mem.alloc(size);
    for (slot, target) in slots {
        e.mem.set_u32(table.wrapping_add(*slot), *target);
    }
    table
}

/// The interlocked operations, counting in memory.
fn interlocked(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
}

#[test]
fn create_builds_the_controller() {
    // The allocation succeeds or fails.
    Diff::new(entry!(0x00a4_b790, material_color_controller::create() -> Ptr))
        .goes_by_address(&[0x00a5_7c80])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let success = case.word(0) != 0;
            e.register_double(NI_ALLOCATE, move |e, a| {
                assert_eq!(a[0], 0x3c);
                if success {
                    let object = e.mem.alloc(a[0]);
                    e.mem.write(object, &[0xaa; 0x3c]);
                    object.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(POINT3_INTERP_CONTROLLER_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], 0x1234);
                Ret::default()
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn get_viewer_strings_appends_the_class_name() {
    // The capacity (high 16 bits) and size (low 16 bits) of the array; the class name's word; the
    // grow step; the string the name gives.
    Diff::new(entry!(
        0x00a4_b880,
        material_color_controller::get_viewer_strings(Ptr, Ptr)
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
        Input::Of(&[0x7777_0001, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        e.map(RTTI, 4);
        e.mem.set_u32(RTTI, case.word(1));
        let this = e.mem.alloc(0x3c);
        let strings = e.mem.alloc(0x20);
        e.mem
            .set_u16(strings.wrapping_add(8), (case.word(0) >> 16) as u16);
        e.mem
            .set_u16(strings.wrapping_add(0xa), case.word(0) as u16);
        e.mem
            .set_u16(strings.wrapping_add(0xe), case.word(2) as u16);
        e.register(PARENT_GET_VIEWER_STRINGS, |_, _| Ret::default());
        let text = case.word(3);
        e.register_double(NI_GET_VIEWER_STRING, move |_, _| text.into_ret());
        e.register(STRINGS_GROW, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x18), a[1]);
            Ret::default()
        });
        e.register(STRINGS_SET_AT, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x10), e.mem.u32(a[2]));
            e.mem.set_u32(a[0].wrapping_add(0x14), a[1]);
            Ret::default()
        });
        vec![this, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn get_target_point3_value_picks_the_driven_color() {
    // The color selector; whether the material's +0x34 pointer is set; the three lanes.
    Diff::new(entry!(
        0x00a4_b3c0,
        material_color_controller::get_target_point3_value(Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 9, 0xffff]),
        Input::Flag,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        e.map(BLACK_COLOR, 0xc);
        let material = e.mem.alloc(0x48);
        for k in 0..3u32 {
            let lane = case.f32(2 + k as usize).to_bits();
            e.mem.set_u32(BLACK_COLOR + 4 * k, lane);
            e.mem.set_u32(material + 0x1c + 4 * k, lane);
            e.mem.set_u32(material + 0x28 + 4 * k, lane ^ 0x8000_0000);
        }
        if case.word(1) != 0 {
            let elsewhere = e.mem.alloc(0xc);
            for k in 0..3u32 {
                e.mem.set_u32(
                    elsewhere + 4 * k,
                    case.f32(2 + k as usize).to_bits() ^ 0x0000_0001,
                );
            }
            e.mem.set_u32(material + 0x34, elsewhere);
        } else {
            e.mem.set_u32(material + 0x34, 0);
        }
        let this = e.mem.alloc(0x3c);
        e.mem.set_u32(this + 0x2c, material);
        e.mem.set_u16(this + 0x38, case.word(0) as u16);
        let value = e.mem.alloc(0xc);
        words(e, value, &[0x1111_1111, 0x2222_2222, 0x3333_3333]);
        vec![this, value]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_selector_bits() {
    // The base's answer and the two selector words.
    Diff::new(entry!(
        0x00a4_b540,
        material_color_controller::is_equal(Ptr, Ptr) -> u8
    ))
    .goes_by_address(&[0x00a5_7c10])
    .inputs(&[
        Input::Of(&[0, 1, 2, 0x100]),
        Input::Of(&[0, 1, 2, 7, 8, 0x0b, 0xff, 0xffff]),
        Input::Of(&[0, 1, 2, 3, 7, 0x0b, 0xffff]),
    ])
    .setup(|e, case| {
        let answer = case.word(0);
        e.register_double(BASE_IS_EQUAL, move |_, _| answer.into_ret());
        let this = e.mem.alloc(0x3c);
        let other = e.mem.alloc(0x3c);
        e.mem.set_u16(this + 0x38, case.word(1) as u16);
        e.mem.set_u16(other + 0x38, case.word(2) as u16);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn load_binary_takes_old_flags_or_reads_them() {
    // The stream version; the old flags word; the bytes the read moves.
    Diff::new(entry!(
        0x00a4_b7c0,
        material_color_controller::load_binary(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00a5_7c70])
    .inputs(&[
        Input::Of(&[0, 0x0a00_0101, 0x0a00_0102, 0x0a01_0067, 0x0a01_0068]),
        Input::Word,
        Input::Of(&[0, 1, 2, 0x10]),
    ])
    .setup(|e, case| {
        e.register(BASE_LOAD_BINARY, |_, _| Ret::default());
        e.register(STREAM_SKIP_LINK, |_, _| Ret::default());
        let moved = case.word(2);
        let binary = e.mem.alloc(0x10);
        e.mem.set_u32(binary + 8, 0x00ee_4000);
        e.register_double(0x00ee_4000, move |e, a| {
            assert_eq!(a[2], 2);
            e.mem.set_u16(a[1], 0x1234);
            moved.into_ret()
        });
        let stream = e.mem.alloc(0x290);
        e.mem.set_u32(stream + 0x24c, binary);
        e.mem.set_u32(stream + 0xd8, case.word(0));
        e.mem.set_u16(stream + 0x286, case.word(1) as u16);
        let this = e.mem.alloc(0x3c);
        vec![this, stream]
    })
    .local_at(0x00ee_4000, 3, 4)
    .run()
    .assert_same();
}

#[test]
fn link_object_makes_the_interpolator_of_old_files() {
    // The version old or current; the allocation succeeds or fails; the data present or not; the
    // old interpolator none, the new one, or another counted twice or once.
    Diff::new(entry!(
        0x00a4_b4b0,
        material_color_controller::link_object(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00a4_95f0])
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        e.map(0, 0x1000);
        interlocked(e);
        let collapse = 0x00ee_2000;
        let delete_this = 0x00ee_2100;
        e.register(collapse, |_, _| Ret::default());
        e.register(delete_this, |_, _| Ret::default());
        let shared = table(e, &[(4, delete_this), (0xbc, collapse)]);
        e.mem.set_u32(0, shared);
        // The base's link reads take it as a counted object too: a real one when present.
        let data = if case.word(2) != 0 {
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, shared);
            e.mem.set_u32(object + 4, 1);
            object
        } else {
            0
        };
        e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| data.into_ret());
        let made = e.mem.alloc(0x20);
        e.mem.set_u32(made, shared);
        e.mem.set_u32(made + 4, 1);
        let success = case.word(1) != 0;
        e.register_double(NI_ALLOCATE, move |_, a| {
            assert_eq!(a[0], 0x20);
            if success {
                made.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register_double(POINT3_INTERPOLATOR_CONSTRUCT, move |_, _| made.into_ret());
        let this = e.mem.alloc(0x3c);
        match case.word(3) {
            0 => {}
            1 => e.mem.set_u32(this + 0x34, made),
            2 | 3 => {
                let old = e.mem.alloc(8);
                e.mem.set_u32(old, shared);
                e.mem
                    .set_u32(old + 4, if case.word(3) == 3 { 1 } else { 2 });
                e.mem.set_u32(this + 0x34, old);
            }
            _ => {}
        }
        let stream = e.mem.alloc(0x290);
        e.mem.set_u32(
            stream + 0xd8,
            if case.word(0) != 0 {
                0x0a01_0067
            } else {
                0x0a01_0068
            },
        );
        vec![this, stream]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn get_ctlr_id_names_the_driven_color() {
    Diff::new(entry!(
        0x00a4_b470,
        material_color_controller::get_ctlr_id(Ptr) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 7, 8, 9, 0x0b, 0xffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x3c);
        e.mem.set_u16(this + 0x38, case.word(0) as u16);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn create_clone_copies_the_selector() {
    // The allocation succeeds or fails; the selector; the cloning process word.
    Diff::new(entry!(
        0x00a4_b740,
        material_color_controller::create_clone(Ptr, Ptr) -> u32
    ))
    .goes_by_address(&[0x00a5_7c80])
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 0xffff]), Input::Word])
    .setup(|e, case| {
        // A failed allocation is a null object the selector is written through.
        e.map(0, 0x1000);
        let success = case.word(0) != 0;
        e.register_double(NI_ALLOCATE, move |e, a| {
            assert_eq!(a[0], 0x3c);
            if success {
                let object = e.mem.alloc(a[0]);
                e.mem.write(object, &[0xaa; 0x3c]);
                object.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(POINT3_INTERP_CONTROLLER_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            Ret::default()
        });
        e.register(COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(0x3c);
        e.mem.set_u16(this + 0x38, case.word(1) as u16);
        vec![this, case.word(2)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_releases_and_deletes_on_bit_0() {
    // The flags; the interpolator none, counted twice, or counted once.
    Diff::new(entry!(
        0x00a4_b6f0,
        material_color_controller::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        interlocked(e);
        e.register(TIME_CONTROLLER_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x3c);
        e.mem.set_u32(this, 0x1111_1111);
        if case.word(1) != 0 {
            let delete_this = 0x00ee_3000;
            e.register(delete_this, |_, _| Ret::default());
            let shared = table(e, &[(4, delete_this)]);
            let interpolator = e.mem.alloc(8);
            e.mem.set_u32(interpolator, shared);
            e.mem
                .set_u32(interpolator + 4, if case.word(1) == 2 { 2 } else { 1 });
            e.mem.set_u32(this + 0x34, interpolator);
        }
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}
