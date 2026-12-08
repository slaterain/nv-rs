//! Differential tests for the frustum field-of-view controller.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{frustum_fov, ANIMATION};

/// `NiCamera::ms_RTTI`.
const NI_CAMERA_RTTI: u32 = 0x011f_4a18;

#[test]
fn get_target_float_value_doubles_the_arctangent() {
    Diff::new(entry!(
        0x00a4_2cd0,
        frustum_fov::get_target_float_value(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let camera = e.mem.alloc(0x100);
        e.mem.set_u32(camera + 0xe0, case.f32(0).to_bits());
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(this + 0x2c, camera);
        let value = e.mem.alloc(4);
        e.register(0x00ec_9050, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) * 0.25,
            ..Ret::default()
        });
        vec![this, value]
    })
    .run()
    .assert_same();
}

#[test]
fn interp_target_is_correct_type_walks_the_rtti_chain() {
    // The chain's shape (the camera itself, one base down, or a class that isn't one) and
    // whether the target is null.
    Diff::new(entry!(
        0x00a4_2d90,
        frustum_fov::interp_target_is_correct_type(Ptr, Ptr) -> bool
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
                1 => e.mem.set_u32(first + 4, NI_CAMERA_RTTI),
                2 => {
                    let second = e.mem.alloc(8);
                    e.mem.set_u32(first + 4, second);
                    e.mem.set_u32(second + 4, NI_CAMERA_RTTI);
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

/// The Interlocked stand-ins: the count at the argument is stepped and answered.
fn interlocked(e: &mut Engine) {
    e.register(0x00fd_f1c0, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(0x00fd_f1c4, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
}

#[test]
fn link_object_replaces_the_interpolator_for_old_files() {
    // The file version (new or old); the allocation (fails or not); the old interpolator (none,
    // count 0, count 1, or the same object the constructor answers).
    Diff::new(entry!(0x00a4_2d00, frustum_fov::link_object(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2, 3])])
        .expect_stops(|case| case.word(0) == 0 && case.word(1) == 0)
        .setup(|e, case| {
            interlocked(e);
            e.register(0x00a5_7630, |_, _| Ret::default());
            e.register(0x00a6_3430, |_, _| 0x7700u32.into_ret());
            let made = e.mem.alloc(0x18);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(vtable + 4, 0x0270_0004);
            e.mem.set_u32(vtable + 0xbc, 0x0270_00bc);
            e.mem.set_u32(made, vtable);
            e.mem.set_u32(made + 4, 1);
            e.register(0x0270_0004, |_, _| Ret::default());
            e.register(0x0270_00bc, |_, _| Ret::default());
            e.map(0x0300_0000, 0x1000);
            e.mem.set_u32(0x0300_0000, made);
            e.mem.set_u32(0x0300_0004, vtable);
            if case.word(1) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| {
                    assert_eq!(a[0], 0x18);
                    e.mem.u32(0x0300_0000).into_ret()
                });
            }
            e.register(0x00a3_c340, |e, a| {
                let made = e.mem.u32(0x0300_0000);
                let vtable = e.mem.u32(0x0300_0004);
                assert_eq!(a[0], made);
                e.mem.set_u32(a[0] + 8, a[1]);
                e.mem.set_u32(a[0], vtable);
                a[0].into_ret()
            });
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(
                stream + 0xd8,
                if case.word(0) != 0 {
                    0x0a01_0068
                } else {
                    0x0400_0002
                },
            );
            let this = e.mem.alloc(0x38);
            match case.word(2) {
                1 | 2 => {
                    let old = e.mem.alloc(0x18);
                    e.mem.set_u32(old, vtable);
                    e.mem.set_u32(old + 4, case.word(2) - 1);
                    e.mem.set_u32(this + 0x34, old);
                }
                3 => e.mem.set_u32(this + 0x34, made),
                _ => {}
            }
            vec![this, stream]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn update_sets_the_frustum_from_the_interpolated_value() {
    Diff::new(entry!(0x00a4_2dc0, frustum_fov::update(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 0x20]),
            Input::Of(&[0x3f80_0000, 0xbf80_0000, 0x7fc0_0000]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::F32,
        ])
        .setup(|e, case| {
            for page in [0x0109_6000, 0x0101_d000, 0x0109_7000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0109_6324, 7.0);
            e.mem.set_u64(0x0101_de30, 0.75f64.to_bits());
            e.mem.set_u64(0x0109_7800, (-0.75f64).to_bits());
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(vtable + 0xd4, 0x0270_00d4);
            e.mem.set_u32(vtable + 0x9c, 0x0270_009c);
            e.register(0x0270_00d4, |e, a| e.mem.u32(a[0] + 8).into_ret());
            e.register(0x0270_009c, |e, a| {
                let value = e.mem.u32(a[0] + 0xc);
                e.mem.set_u32(a[3], value);
                e.mem.u32(a[0] + 0x10).into_ret()
            });
            e.register(0x00a6_faf0, |_, _| Ret::default());
            let camera = e.mem.alloc(0x100);
            for i in 0..7 {
                e.mem.set_u32(camera + 0xdc + 4 * i, 0x4444 + i);
            }
            let interpolator = e.mem.alloc(0x20);
            e.mem.set_u32(interpolator, vtable);
            e.mem.set_u32(interpolator + 8, case.word(2));
            e.mem.set_u32(interpolator + 0xc, case.f32(4).to_bits());
            e.mem.set_u32(interpolator + 0x10, case.word(3));
            let this = e.mem.alloc(0x38);
            e.mem.set_u32(this + 0x34, interpolator);
            e.mem.set_u32(this + 0x2c, camera);
            e.mem.set_u8(this + 8, case.word(0) as u8 | 8);
            e.mem.set_u32(this + 0x20, 0x1234_5678);
            e.mem.set_u32(this + 0x28, case.word(1));
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, case.word(1));
            vec![this, data]
        })
        .run()
        .assert_same();
}

#[test]
fn create_clone_builds_the_controller() {
    Diff::new(entry!(0x00a4_2e90, frustum_fov::create_clone(Ptr, Ptr) -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| {
                    assert_eq!(a[0], 0x38);
                    e.mem.alloc(a[0]).into_ret()
                });
            }
            e.register(0x00a5_7640, |e, a| {
                e.mem.set_u32(a[0], 0x1111_1111);
                Ret::default()
            });
            e.register(0x00a5_7620, |_, _| Ret::default());
            vec![0x100, 0x200]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn factory_builds_the_controller() {
    Diff::new(entry!(0x00a4_2ee0, frustum_fov::create() -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| {
                    assert_eq!(a[0], 0x38);
                    e.mem.alloc(a[0]).into_ret()
                });
            }
            e.register(0x00a5_7640, |e, a| {
                e.mem.set_u32(a[0], 0x1111_1111);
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
    // The strings' size: below, at or above the capacity (2), so the array grows or not.
    Diff::new(entry!(
        0x00a4_2f10,
        frustum_fov::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x1000);
        e.mem.set_u32(0x011f_3ec8, 0x0109_7000);
        e.register(0x00a5_76c0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, a| a[0].into_ret());
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, 2);
        e.mem.set_u16(strings + 0xa, case.word(0) as u16);
        e.mem.set_u16(strings + 0xe, 4);
        vec![0x500, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_releases_and_deletes() {
    // The interpolator (none or one) and its count (0: the release deletes it); the flags.
    Diff::new(entry!(
        0x00a5_6a90,
        frustum_fov::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let this = e.mem.alloc(0x38);
        if case.word(1) != 0 {
            interlocked(e);
            e.register(0x00a6_d290, |_, _| Ret::default());
            e.register(0x00aa_1460, |_, _| Ret::default());
            let interpolator = e.mem.alloc(0x18);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, 0x0270_0004);
            e.mem.set_u32(interpolator, vtable);
            e.mem.set_u32(interpolator + 4, case.word(0));
            e.mem.set_u32(this + 0x34, interpolator);
            e.register(0x0270_0004, |_, _| Ret::default());
        } else {
            e.register(0x00a6_d290, |_, _| Ret::default());
            e.register(0x00aa_1460, |_, _| Ret::default());
        }
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}
