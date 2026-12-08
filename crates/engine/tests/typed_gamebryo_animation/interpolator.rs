//! The differential tests of `NiInterpolator`'s typed functions
//! (`engine_typed::animation::interpolator`) against their translation: the constructor, the
//! destructor, the default update, the empty active time range, the sequence interpolator, the
//! deleting destructor and the viewer strings.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{interpolator, ANIMATION};

/// The class's `NiRTTI` record and the float its constructor starts the last time from.
const RTTI: u32 = 0x011f_4200;
const INITIAL_LAST_TIME: u32 = 0x0101_5f5c;
/// The callees.
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const NI_OBJECT_CLONE: u32 = 0x00a5_d680;
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `SetUpDependencies` (the clone's slot +0xd0) and the address a test puts there.
const SLOT_SET_UP_DEPENDENCIES: u32 = 0xd0;
const SET_UP_DEPENDENCIES: u32 = 0x00ee_c000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The exe's data and the callees' stand-ins.
fn world(e: &mut Engine) {
    for page in [0x0101_5000, 0x0109_a000, 0x011f_4000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(RTTI, 0x0155_0000);
    e.register(NI_OBJECT_CONSTRUCT, |_, _| Ret::default());
    e.register(NI_OBJECT_DESTRUCT, |_, _| Ret::default());
    e.register(NI_OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(NI_GET_VIEWER_STRING, |_, _| ret(0x0166_0000));
    e.register(VIEWER_STRINGS_GROW, |_, _| Ret::default());
    e.register(VIEWER_STRINGS_SET_AT, |_, _| Ret::default());
}

#[test]
fn animation_interpolator_construct() {
    // The initial last time: a signalling NaN (the x87 copy quiets it), -FLT_MAX, and a plain 1.
    Diff::new(entry!(
        0x00a5_6ff0,
        interpolator::construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let last = [0x7fa0_0001, 0xff7f_ffff, 0x3f80_0000][case.word(0) as usize];
        e.mem.set_u32(INITIAL_LAST_TIME, last);
        let this = e.mem.alloc(0x0c);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_interpolator_destruct() {
    Diff::new(entry!(0x00a5_7010, interpolator::destruct(Ptr<_>)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x0c);
            e.mem.set_u32(this, 0x1111_1111);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn animation_interpolator_update_default() {
    Diff::new(entry!(
        0x00a5_7020,
        interpolator::update_default(Ptr<_>, u32, u32, u32) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 1, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0x0c);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_interpolator_get_active_time_range() {
    // The words the two outputs start as: the function writes both to zero.
    Diff::new(entry!(
        0x00a5_7030,
        interpolator::get_active_time_range(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 0x7fc0_0000, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x0c);
        let range = e.mem.alloc(8);
        e.mem.set_u32(range, case.word(0));
        e.mem.set_u32(range + 4, case.word(0) ^ 0x8000_0000);
        vec![this, range, range + 4]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_interpolator_get_sequence_interpolator() {
    Diff::new(entry!(
        0x00a5_7050,
        interpolator::get_sequence_interpolator(Ptr<_>, u32, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, _| {
        world(e);
        let this = e.mem.alloc(0x0c);
        let clone = e.mem.alloc(0x0c);
        let vtable = e.mem.alloc(0x100);
        e.mem
            .set_u32(vtable + SLOT_SET_UP_DEPENDENCIES, SET_UP_DEPENDENCIES);
        e.mem.set_u32(clone, vtable);
        e.register_double(NI_OBJECT_CLONE, move |_, _| ret(clone));
        e.register(SET_UP_DEPENDENCIES, |_, _| Ret::default());
        vec![this, 1, 2]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_interpolator_scalar_deleting_destructor() {
    // The flags: bit 0 says whether the sized delete runs.
    Diff::new(entry!(
        0x00a5_7080,
        interpolator::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x0c);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn animation_interpolator_get_viewer_strings() {
    // The array's capacity (+8), size (+0xa) and step (+0xe): full (grows) or not.
    Diff::new(entry!(
        0x00a5_70b0,
        interpolator::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 0xffff]),
        Input::Of(&[0, 4, 0x10]),
    ])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x0c);
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, case.word(0) as u16);
        e.mem.set_u16(strings + 0xa, case.word(1) as u16);
        e.mem.set_u16(strings + 0xe, case.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
