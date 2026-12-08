//! The differential test of `engine_typed::animation::old_animation_converter` against the
//! translation in `engine_gamebryo`'s `nioldanimationconverter.rs`: the native
//! `ConvertPathController` runs on the same memory and inputs as its translation, under both x87
//! control words, and the results, the memory written and the calls made are compared.
//!
//! The world: an old path controller with its target, next controller, flags, path and percent
//! data, floats and words; a target node; transform controllers with vtable stand-ins for the
//! virtual calls; the exe's constants the path interpolator's constructor reads.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{old_animation_converter, ANIMATION};

const ONE: u32 = 0x3f80_0000;
/// `-FLT_MAX`, the unset marker.
const LOWEST: u32 = 0xff7f_ffff;

/// The callees the setup doubles.
const GET_CONTROLLER: u32 = 0x00a5_c570;
const REMOVE_CONTROLLER: u32 = 0x00a5_c480;
const SET_CONTROLLERS: u32 = 0x00a5_c000;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const COPY_CONTROLLER_SETTINGS: u32 = 0x00a4_24e0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const TABLE_FREE: u32 = 0x00aa_10f0;

/// The vtable slots the virtual calls use.
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_GET_INTERPOLATOR: u32 = 0xc4;
const SLOT_SET_INTERPOLATOR: u32 = 0xc8;
const SLOT_SET_TARGET: u32 = 0x98;
const SLOT_COLLAPSE: u32 = 0xbc;

/// The old controller's fields.
const OLD_TARGET: u32 = 0x2c;
const NEXT_CONTROLLER: u32 = 0x30;
const OLD_FLAGS: u32 = 0x34;
const OLD_PATH_DATA: u32 = 0x40;
const OLD_PERCENT_DATA: u32 = 0x44;

/// The path interpolator's vtable (`0109720c`) and the transform controller's (`0109687c`).
const PATH_INTERPOLATOR_VTABLE: u32 = 0x0109_720c;
const TRANSFORM_CONTROLLER_VTABLE: u32 = 0x0109_687c;

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at.wrapping_add(4 * i), *v);
    }
}

#[test]
fn convert_path_controller_links_the_interpolator() {
    // A target or not; the existing transform controller (none, empty interpolator, used one);
    // the interpolator's allocation; the transform controller's allocation; the old flags
    // (bit 4 refreshes the path's total length); the old next controller.
    Diff::new(entry!(
        0x00a4_2900,
        old_animation_converter::convert_path_controller(Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0x00, 0x10, 0x52, 0x7e]),
        Input::Flag,
    ])
    // With both allocations failed the null interpolator's fields overlap the null
    // controller's, and the exe reads the 16-bit word it wrote as a pointer: it stops. A
    // controller with an empty interpolator is reused instead, so it doesn't.
    .expect_stops(|case| case.word(2) == 0 && case.word(3) == 0 && case.word(1) != 1)
    .setup(|e, case| {
        // The path interpolator's constructor reads these constants.
        for page in [
            0x011a_9000u32,
            0x011f_4000,
            0x0101_2000,
            0x0101_5000,
            0x0109_7000,
            0x0109_c000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
        e.mem.set_u32(0x0101_5f5c, LOWEST);
        words(e, 0x011a_9424, &[0x7f7f_ffff; 3]);
        words(e, 0x011f_4208, &[ONE, 0, 0, 0]);
        e.mem.set_u32(
            PATH_INTERPOLATOR_VTABLE.wrapping_add(SLOT_COLLAPSE),
            0x00ee_4000,
        );
        e.register(0x00ee_4000, |_, _| Ret::default());
        // The transform controller's vtable slots the virtual calls use are stand-ins too.
        e.map(0x0109_6000, 0x1000);
        for slot in [
            SLOT_DELETE_THIS,
            SLOT_GET_INTERPOLATOR,
            SLOT_SET_INTERPOLATOR,
            SLOT_SET_TARGET,
        ] {
            let stand_in = 0x00ee_6000u32.wrapping_add(slot);
            e.mem
                .set_u32(TRANSFORM_CONTROLLER_VTABLE.wrapping_add(slot), stand_in);
            e.register(stand_in, |_, _| Ret::default());
        }
        for (address, step) in [
            (INTERLOCKED_INCREMENT, 1u32),
            (INTERLOCKED_DECREMENT, u32::MAX),
        ] {
            e.register_double(address, move |e, a| {
                let count = e.mem.u32(a[0]).wrapping_add(step);
                e.mem.set_u32(a[0], count);
                count.into_ret()
            });
        }
        e.register(TABLE_FREE, |_, _| Ret::default());
        e.register_double(TABLE_ALLOCATE, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(REMOVE_CONTROLLER, |_, _| Ret::default());
        e.register(SET_CONTROLLERS, |_, _| Ret::default());
        e.register(COPY_CONTROLLER_SETTINGS, |_, _| Ret::default());

        // Address 0's vtable, for a null controller or interpolator.
        let null_table = e.mem.alloc(0x100);
        for slot in [
            SLOT_DELETE_THIS,
            SLOT_GET_INTERPOLATOR,
            SLOT_SET_INTERPOLATOR,
            SLOT_SET_TARGET,
            SLOT_COLLAPSE,
        ] {
            let stand_in = 0x00ee_5000u32.wrapping_add(slot);
            e.mem.set_u32(null_table.wrapping_add(slot), stand_in);
            e.register(stand_in, |_, _| Ret::default());
        }
        e.map(0, 0x1000);
        e.mem.set_u32(0, null_table);

        let existing = if case.word(1) != 0 {
            let table = e.mem.alloc(0x100);
            for (slot, stand_in) in [
                (SLOT_DELETE_THIS, 0x00ee_4100u32),
                (SLOT_GET_INTERPOLATOR, 0x00ee_4110),
                (SLOT_SET_INTERPOLATOR, 0x00ee_4120),
                (SLOT_SET_TARGET, 0x00ee_4130),
            ] {
                e.mem.set_u32(table.wrapping_add(slot), stand_in);
            }
            let answer = if case.word(1) == 1 { 0u32 } else { 0x9999 };
            e.register_double(0x00ee_4110, move |_, _| answer.into_ret());
            e.register(0x00ee_4100, |_, _| Ret::default());
            e.register_double(0x00ee_4120, |_, _| Ret::default());
            e.register(0x00ee_4130, |_, _| Ret::default());
            let object = e.mem.alloc(0x38);
            e.mem.set_u32(object, table);
            e.mem.set_u32(object.wrapping_add(4), 1);
            object
        } else {
            0
        };
        e.register_double(GET_CONTROLLER, move |_, _| existing.into_ret());

        let interpolator = e.mem.alloc(0x5c);
        let transform = e.mem.alloc(0x38);
        let interpolator_ok = case.word(2) != 0;
        let transform_ok = case.word(3) != 0;
        e.register_double(NI_ALLOCATE, move |_, a| match a[0] {
            0x5c if interpolator_ok => interpolator.into_ret(),
            0x38 if transform_ok => transform.into_ret(),
            _ => 0u32.into_ret(),
        });

        let old = e.mem.alloc(0x64);
        let target = e.mem.alloc(0x20);
        if case.word(0) != 0 {
            e.mem.set_u32(old.wrapping_add(OLD_TARGET), target);
        }
        if case.word(5) != 0 {
            let next = e.mem.alloc(0x38);
            e.mem.set_u32(next.wrapping_add(4), 1);
            e.mem.set_u32(old.wrapping_add(NEXT_CONTROLLER), next);
        }
        e.mem
            .set_u8(old.wrapping_add(OLD_FLAGS), case.word(4) as u8);
        let path = e.mem.alloc(0x18);
        e.mem.set_u32(path.wrapping_add(4), 1);
        e.mem.set_u32(path.wrapping_add(8), 1);
        let percent = e.mem.alloc(0x18);
        e.mem.set_u32(percent.wrapping_add(4), 1);
        e.mem.set_u32(old.wrapping_add(OLD_PATH_DATA), path);
        e.mem.set_u32(old.wrapping_add(OLD_PERCENT_DATA), percent);
        e.mem.set_u32(old.wrapping_add(0x50), 1.5f32.to_bits());
        e.mem.set_u32(old.wrapping_add(0x54), 0x7f80_0002);
        e.mem.set_u16(old.wrapping_add(0x58), 0x1234);
        e.mem.set_u32(old.wrapping_add(0x60), 0x5678);
        vec![old]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}
