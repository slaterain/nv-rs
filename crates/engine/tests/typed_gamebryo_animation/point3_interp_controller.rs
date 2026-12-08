//! Differential tests of `NiPoint3InterpController`
//! (`engine_typed::animation::point3_interp_controller`) against its translation: the pose
//! interpolator's creation and synchronisation, and the viewer strings.
//!
//! The world: a controller whose `GetTargetPoint3Value` slot (+0xec) writes a point into the
//! local it is handed, the class's RTTI record, and stand-ins for the callees the translation
//! reaches by address (the allocator, the point3 interpolator's constructor and pose setter, the
//! RTTI-checked cast, the parent viewer strings and the viewer-string helpers).
//!
//! Every comparison runs under both x87 control words (the animation family is `Threads::Both`):
//! the functions only move the point's words through the x87, which is exact under both.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::point3_interp_controller;

/// The controller's `GetTargetPoint3Value` slot and the stand-in a test puts there.
const SLOT_GET_TARGET_POINT_VALUE: u32 = 0xec;
const GET_TARGET_POINT_VALUE: u32 = 0x00ff_2000;
/// The class's `NiRTTI` record.
const RTTI: u32 = 0x011f_4238;
const CLASS_NAME: u32 = 0x5151_0002;
/// The callees the translations reach by address.
const ALLOCATE: u32 = 0x00aa_13e0;
const POINT3_CONSTRUCT: u32 = 0x00a4_9650;
const POINT3_SET_POSE_VALUE: u32 = 0x00a4_94b0;
const OBJECT_CAST: u32 = 0x0065_3290;
const POINT3_INTERPOLATOR_RTTI: u32 = 0x011f_3f70;
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a3_90a0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The exe's data these read: the class's RTTI record.
fn world(e: &mut Engine) {
    e.map(0x011f_4000, 0x1000);
    e.mem.set_u32(RTTI, CLASS_NAME);
}

/// A controller whose `GetTargetPoint3Value` (slot +0xec) writes the point `point` into the three
/// words it is handed.
fn controller(e: &mut Engine, point: [u32; 3]) -> u32 {
    let vtable = e.mem.alloc(0x100);
    e.register_double(GET_TARGET_POINT_VALUE, move |e, a| {
        for (i, word) in point.iter().enumerate() {
            e.mem.set_u32(a[1] + 4 * i as u32, *word);
        }
        Ret::default()
    });
    e.mem
        .set_u32(vtable + SLOT_GET_TARGET_POINT_VALUE, GET_TARGET_POINT_VALUE);
    let this = e.mem.alloc(0x40);
    e.mem.set_u32(this, vtable);
    this
}

#[test]
fn create_pose_interpolator_builds_one_at_the_target_point() {
    // The allocation succeeds or not; the point's three words.
    Diff::new(entry!(
        0x00a5_7c20,
        point3_interp_controller::create_pose_interpolator(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[POINT3_CONSTRUCT])
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x8000_0000, 0x7fc0_0000]),
        Input::Of(&[0, 0x3f80_0000, 0xff7f_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        let point = [case.word(1), case.word(2), case.word(3)];
        let this = controller(e, point);
        let success = case.word(0) != 0;
        e.register_double(ALLOCATE, move |e, a| {
            assert_eq!(a[0], 0x20);
            if success {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        e.register(POINT3_CONSTRUCT, |_, a| a[0].into_ret());
        vec![this, 0]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn synchronize_pose_interpolator_sets_the_cast_interpolator_pose() {
    // The interpolator is null or not; the point's three words.
    Diff::new(entry!(
        0x00a5_7cb0,
        point3_interp_controller::synchronize_pose_interpolator(Ptr, Ptr, u32)
    ))
    .goes_by_address(&[POINT3_SET_POSE_VALUE])
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x8000_0000, 0x7fc0_0000]),
        Input::Of(&[0, 0x3f80_0000, 0xff7f_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        let point = [case.word(1), case.word(2), case.word(3)];
        let this = controller(e, point);
        let cast = e.mem.alloc(0x20);
        e.register_double(OBJECT_CAST, move |_, a| {
            assert_eq!(a[1], POINT3_INTERPOLATOR_RTTI);
            ret(cast)
        });
        e.register(POINT3_SET_POSE_VALUE, |_, _| Ret::default());
        let interpolator = if case.word(0) != 0 {
            e.mem.alloc(0x20)
        } else {
            0
        };
        vec![this, interpolator, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn viewer_strings_add_the_class_name() {
    // The array's capacity (+8), size (+0xa) and step (+0xe): full (grows) or not.
    Diff::new(entry!(
        0x00a5_7d10,
        point3_interp_controller::get_viewer_strings(Ptr, Ptr)
    ))
    .goes_by_address(&[PARENT_GET_VIEWER_STRINGS])
    .inputs(&[
        Input::Of(&[4, 3, 0]),
        Input::Of(&[2, 3, 5]),
        Input::Of(&[5, 0, 0xffff]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(PARENT_GET_VIEWER_STRINGS, |e, a| {
            e.mem.set_u32(a[0], 0xdead_beef);
            Ret::default()
        });
        e.register(NI_GET_VIEWER_STRING, |_, a| {
            assert_eq!(a[0], CLASS_NAME);
            ret(0x52)
        });
        e.register(STRINGS_GROW, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(STRINGS_SET_AT, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size.wrapping_add(1));
            assert_eq!(e.mem.u32(a[2]), 0x52);
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, case.word(0) as u16);
        e.mem.set_u16(strings + 0xa, case.word(1) as u16);
        e.mem.set_u16(strings + 0xe, case.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
