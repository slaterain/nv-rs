//! The differential tests of the bool interpolation controller
//! (`engine_typed::animation::bool_interp_controller`) against its translation: the constructor
//! body, the pose interpolator's creation and synchronisation, and the viewer strings.
//!
//! The world: the exe's `NiRTTI` records, a controller whose vtable's target-value slot is a
//! stand-in writing a bool byte into the word it is handed, and doubles of the base constructor,
//! the allocator, the bool interpolator's constructor and pose setter, the class cast and the
//! viewer-string helpers the code calls by address.
//!
//! No float is loaded or stored (the target value and the bool are plain words), so every
//! comparison runs bit for bit under both control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::bool_interp_controller;

/// The class's `NiRTTI` record and `NiSingleInterpController`'s (the parent's viewer strings
/// read the latter).
const RTTI: u32 = 0x011f_4228;
const SINGLE_INTERP_CONTROLLER_RTTI: u32 = 0x011f_3714;
/// The target-value slot and the interpolator field.
const TARGET_VALUE_SLOT: u32 = 0xec;
const INTERPOLATOR: u32 = 0x34;
/// The target-value slot's stand-in and the addresses the tests call by address.
const VALUE_SLOT: u32 = 0x0001_0100;
const INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a2_f8c0;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const BOOL_INTERPOLATOR_CONSTRUCT: u32 = 0x00a5_32d0;
const DYNAMIC_CAST: u32 = 0x0065_3290;
const BOOL_INTERPOLATOR_SET_POSE_VALUE: u32 = 0x00a5_31a0;
const INTERP_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a2_f980;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The exe's data pages the code reads: the two `NiRTTI` records.
fn constants(e: &mut Engine) {
    e.map(0x011f_3000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.mem.set_u32(RTTI, 0x0109_1111);
    e.mem.set_u32(SINGLE_INTERP_CONTROLLER_RTTI, 0x0109_2222);
}

/// A controller (0x38 bytes) whose vtable's target-value slot is `slot`.
fn controller(e: &mut Engine, slot: u32) -> u32 {
    let table = e.mem.alloc(0x100);
    e.mem.set_u32(table + TARGET_VALUE_SLOT, slot);
    let this = e.mem.alloc(0x38);
    e.mem.set_u32(this, table);
    this
}

#[test]
fn bool_interp_controller_construct() {
    // The interpolator the object already holds: the body stores null over it.
    Diff::new(entry!(
        0x00a3_8e00,
        bool_interp_controller::fn_00a38e00(Ptr<_>) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.register(INTERP_CONTROLLER_CONSTRUCT, |_, _| Ret::default());
        let this = controller(e, 0);
        e.mem.set_u32(this, 0x1111_1111);
        e.mem.set_u32(this + INTERPOLATOR, case.word(0) * 0x2222);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_interp_controller_create_pose_interpolator() {
    // The bool byte the target's slot writes, and whether the allocator gives a block.
    Diff::new(entry!(
        0x00a5_7710,
        bool_interp_controller::create_pose_interpolator(Ptr<_>, u32) -> Ptr<_>
    ))
    .inputs(&[Input::Of(&[0, 1, 0xff]), Input::Flag])
    .setup(|e, case| {
        let block = e.mem.alloc(0x18);
        let allocates = case.word(1) == 1;
        e.register_double(OPERATOR_NEW, move |_, _| {
            ret(if allocates { block } else { 0 })
        });
        e.register_double(BOOL_INTERPOLATOR_CONSTRUCT, |_, a| ret(a[0]));
        let value = u8::try_from(case.word(0)).unwrap();
        e.register_double(VALUE_SLOT, move |e, a| {
            e.mem.set_u8(a[1], value);
            Ret::default()
        });
        let this = controller(e, VALUE_SLOT);
        vec![this, 0]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn bool_interp_controller_synchronize_pose_interpolator() {
    // The interpolator (none, or an object) and the bool byte the target's slot writes.
    Diff::new(entry!(
        0x00a5_77c0,
        bool_interp_controller::synchronize_pose_interpolator(Ptr<_>, Ptr<_>, u32)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.register(DYNAMIC_CAST, |_, a| ret(a[0] + 0x10));
        e.register(BOOL_INTERPOLATOR_SET_POSE_VALUE, |_, _| Ret::default());
        let value = u8::try_from(case.word(1)).unwrap();
        e.register_double(VALUE_SLOT, move |e, a| {
            e.mem.set_u8(a[1], value);
            Ret::default()
        });
        let this = controller(e, VALUE_SLOT);
        let interpolator = if case.word(0) == 0 {
            0
        } else {
            e.mem.alloc(0x30)
        };
        vec![this, interpolator, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_interp_controller_get_viewer_strings() {
    // The strings array's capacity: room (no grow) or full (grow); size 2, step 3.
    Diff::new(entry!(
        0x00a5_7800,
        bool_interp_controller::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .goes_by_address(&[0x00a3_90a0])
    .setup(|e, case| {
        constants(e);
        e.register(INTERP_CONTROLLER_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xd1));
        e.register(STRINGS_GROW, |_, _| Ret::default());
        e.register(STRINGS_SET_AT, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(this + INTERPOLATOR, 0);
        let strings = e.mem.alloc(0x10);
        e.mem
            .set_u16(strings + 8, if case.word(0) == 0 { 4 } else { 2 });
        e.mem.set_u16(strings + 0xa, 2);
        e.mem.set_u16(strings + 0xe, 3);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
