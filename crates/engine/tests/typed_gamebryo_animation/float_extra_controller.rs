//! Differential tests for `NiFloatExtraDataController`'s typed functions
//! (`engine_typed::animation::float_extra_controller`) against their translations in
//! `engine_gamebryo`'s `nifloatextradatacontroller.rs`: the pose interpolator's creation and
//! synchronization, the clone factory, the per-frame update and the viewer strings.
//!
//! The world: controllers with their flags, times, interpolators and extra data; interpolators
//! and objects whose vtable slots are stand-ins; the exe's constants. Everything else runs as
//! translated, in both engines, under both x87 control words (the family runs on main and on the
//! AI threads).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{float_extra_controller, ANIMATION};

// The controller's fields, as the translation reads them.
const FLAGS: u32 = 0x08;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
const EXTRA_DATA: u32 = 0x3c;
const EXTRA_DATA_VALUE: u32 = 0x0c;
const SIZE: u32 = 0x40;

// The exe's data.
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const SCALED_TIME_RESET: u32 = 0x0109_6324;
const CLASS_NAME_POINTER: u32 = 0x011f_3e6c;

/// The empty `NiFixedString` handle the global holds.
const EMPTY: u32 = 0x0500_0008;
/// `-FLT_MAX`, the invalid marker; a quiet NaN; 1.0.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const ONE: u32 = 0x3f80_0000;

// The callees.
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const KEY_BASED_CONSTRUCT: u32 = 0x00a3_ca10;
const EXTRA_DATA_CONTROLLER_CONSTRUCT: u32 = 0x00a5_72a0;
const BASE_COPY_MEMBERS: u32 = 0x00a3_8ef0;
const OBJECT_CAST: u32 = 0x0065_3290;
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a5_7420;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The exe's data pages and the constants the functions read.
fn world(e: &mut Engine) {
    for page in [0x0109_6000, 0x0109_b000, 0x011f_3000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(SCALED_TIME_RESET, LOWEST);
    e.mem.set_u32(FIXED_STRING_EMPTY, EMPTY);
    e.mem.set_u32(CLASS_NAME_POINTER, 0x011f_3000);
    e.mem.set_u32(0x011f_3000, 0x5151_0001);
}

/// Counting `Interlocked` doubles.
fn counts(e: &mut Engine) {
    e.register_double(INTERLOCKED_INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register_double(INTERLOCKED_DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
}

/// A counted string handle (a block whose first word is the count, the handle 8 bytes in).
fn handle(e: &mut Engine, count: u32) -> u32 {
    let at = e.mem.alloc(0x10).wrapping_add(8);
    e.mem.set_u32(at.wrapping_sub(8), count);
    at
}

#[test]
fn create_pose_interpolator_holds_the_extra_data_value() {
    // Whether the allocation succeeds; the extra data's float.
    Diff::new(entry!(
        0x00a4_1240,
        float_extra_controller::create_pose_interpolator(Ptr<_>, u32) -> Ptr<_>
    ))
    .inputs(&[Input::Flag, Input::F32])
    .goes_by_address(&[0x00a3_c390])
    .setup(|e, case| {
        let block = e.mem.alloc(0x18);
        let allocated = case.word(0) != 0;
        e.register_double(
            NI_ALLOCATE,
            move |_, _| {
                if allocated {
                    ret(block)
                } else {
                    ret(0)
                }
            },
        );
        e.register(KEY_BASED_CONSTRUCT, |_, _| Ret::default());
        let extra = e.mem.alloc(0x10);
        e.mem
            .set_u32(extra.wrapping_add(EXTRA_DATA_VALUE), case.f32(1).to_bits());
        let this = e.mem.alloc(SIZE);
        e.mem.set_u32(this.wrapping_add(EXTRA_DATA), extra);
        vec![this, 9]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_clone_builds_and_copies() {
    // Whether the allocation succeeds; the cloning word; the source's extra-data name (empty or a
    // counted handle).
    Diff::new(entry!(
        0x00a4_1280,
        float_extra_controller::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        counts(e);
        // The member copy reads the destination's name even when the clone is null (address 0x38).
        e.map(0, 0x100);
        e.mem.set_u32(0x38, EMPTY);
        e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
        e.register(EXTRA_DATA_CONTROLLER_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x38), EMPTY);
            Ret::default()
        });
        let block = e.mem.alloc(SIZE);
        let allocated = case.word(0) != 0;
        e.register_double(
            NI_ALLOCATE,
            move |_, _| {
                if allocated {
                    ret(block)
                } else {
                    ret(0)
                }
            },
        );
        let name = if case.word(2) == 0 {
            EMPTY
        } else {
            handle(e, 1)
        };
        let this = e.mem.alloc(SIZE);
        e.mem.set_u32(this.wrapping_add(0x38), name);
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn synchronize_pose_interpolator_sets_the_extra_data_value() {
    // The interpolator present or not; whether the cast finds a float interpolator; the extra
    // data's float.
    Diff::new(entry!(
        0x00a4_12d0,
        float_extra_controller::synchronize_pose_interpolator(Ptr<_>, Ptr<_>, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Flag, Input::F32])
    .setup(|e, case| {
        world(e);
        // A failed cast calls `SetPoseValue` at address 0: its float data word must be readable.
        e.map(0, 0x100);
        let cast = e.mem.alloc(0x18);
        let found = case.word(1) != 0;
        e.register_double(
            OBJECT_CAST,
            move |_, _| {
                if found {
                    ret(cast)
                } else {
                    ret(0)
                }
            },
        );
        let extra = e.mem.alloc(0x10);
        e.mem
            .set_u32(extra.wrapping_add(EXTRA_DATA_VALUE), case.f32(2).to_bits());
        let this = e.mem.alloc(SIZE);
        e.mem.set_u32(this.wrapping_add(EXTRA_DATA), extra);
        let interpolator = if case.word(0) != 0 { e.mem.alloc(8) } else { 0 };
        vec![this, interpolator, 7]
    })
    .run()
    .assert_same();
}

#[test]
fn update_stores_the_interpolated_value() {
    // The flags (inactive, active, disabled 0x20, forced 0x80, both); the time; whether the last
    // time equals it; the interpolator (none, its update succeeding or failing); its always-update
    // answer; the float it writes; whether there is extra data.
    Diff::new(entry!(
        0x00a4_1300,
        float_extra_controller::update(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0x08, 0x00, 0x20, 0x28, 0x88]),
        Input::Of(&[ONE, 0, NAN, LOWEST]),
        Input::Flag,
        Input::Of(&[1, 0, 2]),
        Input::Flag,
        Input::Of(&[ONE, NAN, LOWEST]),
        Input::Flag,
    ])
    .max_cases(2048)
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x48);
        e.mem.set_u8(this.wrapping_add(FLAGS), case.word(0) as u8);
        e.mem.set_u32(this.wrapping_add(SCALED_TIME), ONE);
        e.mem.set_u32(this.wrapping_add(TARGET), 0x6000);
        let time = case.word(1);
        let last = if case.word(2) != 0 {
            time
        } else {
            time ^ 0x0000_1000
        };
        e.mem.set_u32(this.wrapping_add(0x20), last);
        let update = e.mem.alloc(4);
        e.mem.set_u32(update, time);
        let kind = case.word(3);
        if kind != 0 {
            let update_slot = 0x00f0_0100;
            let always_slot = 0x00f0_0104;
            let table = e.mem.alloc(0x100);
            e.mem.set_u32(table.wrapping_add(0x9c), update_slot);
            e.mem.set_u32(table.wrapping_add(0xd4), always_slot);
            let interpolator = e.mem.alloc(0x10);
            e.mem.set_u32(interpolator, table);
            e.mem.set_u32(this.wrapping_add(INTERPOLATOR), interpolator);
            let value = case.word(5);
            let succeeds = kind == 1;
            e.register_double(update_slot, move |e, a| {
                e.mem.set_u32(a[3], value);
                ret(u32::from(succeeds))
            });
            let always = case.word(4) != 0;
            e.register_double(always_slot, move |_, _| ret(u32::from(always)));
        }
        let extra = e.mem.alloc(0x10);
        e.mem.set_u32(
            this.wrapping_add(EXTRA_DATA),
            if case.word(6) != 0 { extra } else { 0 },
        );
        vec![this, update]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_appends_the_class_name() {
    // The array's capacity, size and grow step.
    Diff::new(entry!(
        0x00a4_1380,
        float_extra_controller::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 0xffff]),
        Input::Of(&[0, 1, 0xffff]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(PARENT_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register_double(NI_GET_VIEWER_STRING, |e, a| {
            ret(e.mem.u32(a[0]).wrapping_add(1))
        });
        e.register(STRINGS_GROW, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x18), a[1]);
            Ret::default()
        });
        e.register(STRINGS_SET_AT, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x10), e.mem.u32(a[2]));
            e.mem.set_u32(a[0].wrapping_add(0x14), a[1]);
            let size = e.mem.u16(a[0].wrapping_add(0xa)).wrapping_add(1);
            e.mem.set_u16(a[0].wrapping_add(0xa), size);
            Ret::default()
        });
        let this = e.mem.alloc(SIZE);
        let strings = e.mem.alloc(0x20);
        e.mem.set_u16(strings.wrapping_add(8), case.word(0) as u16);
        e.mem
            .set_u16(strings.wrapping_add(0xa), case.word(1) as u16);
        e.mem
            .set_u16(strings.wrapping_add(0xe), case.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
