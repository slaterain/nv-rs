//! The differential tests of `engine_typed::animation::light_dimmer` against the translations in
//! `engine_gamebryo`'s `nilightdimmercontroller.rs`: each native function runs on the same memory
//! and inputs as its translation, under both x87 control words, and the results, the memory
//! written and the calls made are compared.
//!
//! The world: controller objects with their flags, scaled time, target and interpolator;
//! interpolators whose vtable slots are stand-ins for the virtual calls; lights, viewer-string
//! arrays and the exe's constants.
//!
//! `is_equal` reaches the base's `IsEqual` (`00a57c10`) as a `typed_call!`; the family is not
//! named there, so `goes_by_address` says the direct run goes by address, and the base's own
//! callee (`00a39030`) is a double.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{light_dimmer, ANIMATION};

/// The exe's constants the code reads.
const FORCED_TIME: u32 = 0x0109_6324;
const RTTI: u32 = 0x011f_3fa0;

/// The callees the setup doubles (or that the family runs).
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a5_7640;
const COPY_MEMBERS: u32 = 0x00a5_7620;
const BASE_IS_EQUAL: u32 = 0x00a5_7c10;
const SINGLE_IS_EQUAL: u32 = 0x00a3_9030;
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a5_76c0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const DYNAMIC_CAST: u32 = 0x0065_3290;
const NI_LIGHT_RTTI: u32 = 0x011f_4a28;

/// The vtable stand-ins' slots.
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;
const SLOT_UPDATE_FLOAT: u32 = 0x9c;

/// The interlocked decrement, counting in memory.
fn interlocked(e: &mut Engine) {
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
}

#[test]
fn is_equal_answers_the_base() {
    // The base's answer.
    Diff::new(entry!(
        0x00a4_cf50,
        light_dimmer::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .goes_by_address(&[BASE_IS_EQUAL])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let answer = case.word(0);
        e.register_double(SINGLE_IS_EQUAL, move |_, _| answer.into_ret());
        let this = e.mem.alloc(0x38);
        let other = e.mem.alloc(0x38);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn get_target_float_value_reads_the_dimmer() {
    // A target or not; the dimmer's word.
    Diff::new(entry!(
        0x00a4_cf70,
        light_dimmer::get_target_float_value(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x3f80_0000, 0x7f80_0001, 0x7fc1_2345, 0x8000_0000]),
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0x38);
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, 9.0f32.to_bits());
        if case.word(0) != 0 {
            let light = e.mem.alloc(0xc8);
            e.mem.set_u32(light.wrapping_add(0xc4), case.word(1));
            e.mem.set_u32(this.wrapping_add(0x2c), light);
        }
        vec![this, value]
    })
    .run()
    .assert_same();
}

#[test]
fn update_stores_the_interpolated_dimmer() {
    // Forced; the update time equal to the last time (DontDoUpdate skips); the interpolator's
    // always-update answer; whether its float update gives a value; a target; an interpolator.
    Diff::new(entry!(0x00a4_cfa0, light_dimmer::update(Ptr<_>, Ptr<_>)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            e.map(FORCED_TIME, 4);
            e.mem.set_u32(FORCED_TIME, 0x4040_0000);
            let this = e.mem.alloc(0x38);
            let update = e.mem.alloc(8);
            let forced = case.word(0) != 0;
            e.mem
                .set_u16(this.wrapping_add(8), if forced { 0x20 } else { 0x08 });
            e.mem.set_u32(this.wrapping_add(0x28), 0x4010_0000);
            e.mem.set_u32(update, 0x4020_0000);
            e.mem.set_u32(
                this.wrapping_add(0x20),
                if case.word(1) != 0 {
                    0x4020_0000
                } else {
                    0x4100_0000
                },
            );
            let always = case.word(2) != 0;
            let gives = case.word(3) != 0;
            let table = e.mem.alloc(0x100);
            e.mem
                .set_u32(table.wrapping_add(SLOT_ALWAYS_UPDATE), 0x00ee_1000);
            e.mem
                .set_u32(table.wrapping_add(SLOT_UPDATE_FLOAT), 0x00ee_1010);
            e.register_double(0x00ee_1000, move |_, _| always.into_ret());
            e.register_double(0x00ee_1010, move |e, a| {
                if gives {
                    e.mem.set_u32(a[3], 0x3e80_0000);
                }
                gives.into_ret()
            });
            if case.word(5) != 0 {
                let object = e.mem.alloc(8);
                e.mem.set_u32(object, table);
                e.mem.set_u32(this.wrapping_add(0x34), object);
            }
            if case.word(4) != 0 {
                e.mem.set_u32(this.wrapping_add(0x2c), 0x9000);
            }
            let light = e.mem.alloc(0xc8);
            e.register_double(DYNAMIC_CAST, move |_, a| {
                assert_eq!(a[1], NI_LIGHT_RTTI);
                light.into_ret()
            });
            vec![this, update]
        })
        .run()
        .assert_same();
}

#[test]
fn scalar_deleting_destructor_releases_and_deletes_on_bit_0() {
    // The flags; the interpolator none, counted twice, or counted once.
    Diff::new(entry!(
        0x00a4_d030,
        light_dimmer::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        interlocked(e);
        e.register(TIME_CONTROLLER_DESTRUCT, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        if case.word(1) != 0 {
            let delete_this = 0x00ee_3000;
            e.register(delete_this, |_, _| Ret::default());
            let table = e.mem.alloc(8);
            e.mem
                .set_u32(table.wrapping_add(SLOT_DELETE_THIS), delete_this);
            let interpolator = e.mem.alloc(8);
            e.mem.set_u32(interpolator, table);
            e.mem.set_u32(
                interpolator.wrapping_add(4),
                if case.word(1) == 2 { 2 } else { 1 },
            );
            e.mem.set_u32(this.wrapping_add(0x34), interpolator);
        }
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn create_clone_copies_the_members() {
    // The allocation succeeds or fails; the cloning process word.
    Diff::new(entry!(
        0x00a4_d080,
        light_dimmer::create_clone(Ptr<_>, Ptr<_>) -> u32
    ))
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, case| {
        // A failed allocation is a null object the member copy writes through.
        e.map(0, 0x1000);
        let success = case.word(0) != 0;
        e.register_double(OPERATOR_NEW, move |e, a| {
            assert_eq!(a[0], 0x38);
            if success {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(INTERP_CONTROLLER_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            Ret::default()
        });
        e.register(COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_object_builds_the_controller() {
    // The allocation succeeds or fails.
    Diff::new(entry!(0x00a4_d0d0, light_dimmer::create_object() -> u32))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let success = case.word(0) != 0;
            e.register_double(OPERATOR_NEW, move |e, a| {
                assert_eq!(a[0], 0x38);
                if success {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(INTERP_CONTROLLER_CONSTRUCT, |e, a| {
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
    // The capacity (high 16 bits) and size (low 16 bits) of the array; the class name's word;
    // the grow step; the string the name gives.
    Diff::new(entry!(
        0x00a4_d100,
        light_dimmer::get_viewer_strings(Ptr<_>, Ptr<_>)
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
        let this = e.mem.alloc(0x38);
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
