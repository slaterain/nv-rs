//! The differential tests of `NiFloatInterpController`'s typed functions
//! (`engine_typed::animation::float_interp_controller`) against their translation: the pose
//! interpolator's creation and synchronisation, and the viewer strings.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{float_interp_controller, ANIMATION};

/// The controller's `GetTargetFloatValue` slot (+0xec) and the address a test puts there.
const SLOT_GET_TARGET_FLOAT_VALUE: u32 = 0xec;
const GET_TARGET_FLOAT_VALUE: u32 = 0x00ff_2000;
/// The callees.
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const OBJECT_CAST: u32 = 0x0065_3290;
const FLOAT_INTERPOLATOR_RTTI: u32 = 0x011f_3738;
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const INITIAL_LAST_TIME: u32 = 0x0101_5f5c;
const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The `NiRTTI` records the viewer-string chain reads, and the `"IsManagerControlled"` label.
const RTTI_INTERP_CONTROLLER: u32 = 0x011f_36b4;
const RTTI_SINGLE_INTERP_CONTROLLER: u32 = 0x011f_3714;
const RTTI_FLOAT_INTERP_CONTROLLER: u32 = 0x011f_4220;
const TEXT_IS_MANAGER_CONTROLLED: u32 = 0x0109_6414;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The exe's data and the callees' stand-ins.
fn world(e: &mut Engine) {
    for page in [0x0101_5000, 0x0109_6000, 0x011f_3000, 0x011f_4000] {
        e.map(page, 0x1000);
    }
    // The last time the interpolator's constructor starts from: a signalling NaN, so the x87
    // copy's quieting shows.
    e.mem.set_u32(INITIAL_LAST_TIME, 0x7fa0_0001);
    e.mem.set_u32(RTTI_INTERP_CONTROLLER, 0x0100_0001);
    e.mem.set_u32(RTTI_SINGLE_INTERP_CONTROLLER, 0x0100_0002);
    e.mem.set_u32(RTTI_FLOAT_INTERP_CONTROLLER, 0x0100_0003);
    e.mem.set_u32(TEXT_IS_MANAGER_CONTROLLED, 0x0100_0004);
    e.register(NI_OBJECT_CONSTRUCT, |_, _| Ret::default());
    e.register(TIME_CONTROLLER_GET_VIEWER_STRINGS, |_, _| Ret::default());
    e.register(NI_GET_VIEWER_STRING, |_, _| ret(0x0166_0000));
    e.register(NI_GET_VIEWER_STRING_BOOL, |_, _| ret(0x0167_0000));
    e.register(STRINGS_GROW, |_, _| Ret::default());
    e.register(STRINGS_SET_AT, |_, _| Ret::default());
}

/// A controller whose `GetTargetFloatValue` (slot +0xec) writes `value` into the float it is
/// handed.
fn controller(e: &mut Engine, value: u32) -> u32 {
    let vtable = e.mem.alloc(0x100);
    e.register_double(GET_TARGET_FLOAT_VALUE, move |e, a| {
        e.mem.set_u32(a[1], value);
        Ret::default()
    });
    e.mem
        .set_u32(vtable + SLOT_GET_TARGET_FLOAT_VALUE, GET_TARGET_FLOAT_VALUE);
    let this = e.mem.alloc(0x40);
    e.mem.set_u32(this, vtable);
    this
}

#[test]
fn animation_float_interp_controller_create_pose_interpolator() {
    // The allocation succeeds or not; the target float: a signalling NaN (the x87 copies quiet
    // it), 1, -FLT_MAX.
    Diff::new(entry!(
        0x00a5_75e0,
        float_interp_controller::create_pose_interpolator(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0x7f80_0001, 0x3f80_0000, 0xff7f_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        let this = controller(e, case.word(1));
        let block = e.mem.alloc(0x18);
        if case.word(0) == 1 {
            e.register_double(NI_ALLOCATE, move |_, _| ret(block));
        } else {
            e.register(NI_ALLOCATE, |_, _| Ret::default());
        }
        vec![this, 0]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn animation_float_interp_controller_synchronize_pose_interpolator() {
    // The target float: a signalling NaN (the x87 copies quiet it), 1, -FLT_MAX.
    Diff::new(entry!(
        0x00a5_7670,
        float_interp_controller::synchronize_pose_interpolator(Ptr<_>, Ptr<_>, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0x7f80_0001, 0x3f80_0000, 0xff7f_ffff])])
    .setup(|e, case| {
        world(e);
        let this = controller(e, case.word(0));
        let cast = e.mem.alloc(0x18);
        e.register_double(OBJECT_CAST, move |_, a| {
            assert_eq!(a[1], FLOAT_INTERPOLATOR_RTTI);
            ret(cast)
        });
        let interpolator = e.mem.alloc(0x18);
        vec![this, interpolator, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_float_interp_controller_get_viewer_strings() {
    // The array's capacity (+8), size (+0xa) and step (+0xe): full (grows) or not.
    Diff::new(entry!(
        0x00a5_76c0,
        float_interp_controller::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 0xffff]),
        Input::Of(&[0, 1, 4]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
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
