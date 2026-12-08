//! Differential tests for the rotation accumulation transform interpolator.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{rot_accum, ANIMATION};
use engine_typed::crt;

/// The identity quaternion the class starts `PrevKeyRot` with.
fn identity(e: &mut Engine) {
    e.map(0x011a_9000, 0x1000);
    for (i, word) in [1u32, 2, 3, 4].into_iter().enumerate() {
        e.mem.set_u32(0x011a_9ea4 + 4 * i as u32, word);
    }
}

#[test]
fn factory_builds_the_interpolator() {
    Diff::new(entry!(0x00a4_3e40, rot_accum::create() -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            identity(e);
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| {
                    assert_eq!(a[0], 0x58);
                    e.mem.alloc(a[0]).into_ret()
                });
            }
            e.register(0x00a3_fa30, |e, a| {
                assert_eq!(a[1], 0);
                e.mem.set_u32(a[0], 0x9999);
                Ret::default()
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn link_object_takes_the_first_rotation_key() {
    // The transform data: none, no rotation keys, or some.
    Diff::new(entry!(0x00a4_3ac0, rot_accum::link_object(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.register(0x00a4_3330, |_, _| Ret::default());
            let this = e.mem.alloc(0x58);
            if case.word(0) != 0 {
                let data = e.mem.alloc(0x40);
                let keys = e.mem.alloc(0x20);
                e.mem.set_u16(data + 8, (case.word(0) - 1) as u16);
                e.mem.set_u32(data + 0x20, keys);
                for i in 0..5 {
                    e.mem.set_u32(keys + 4 * i, 0x100 + i);
                }
                e.mem.set_u32(this + 0x2c, data);
            }
            vec![this, 0x500]
        })
        .run()
        .assert_same();
}

#[test]
fn deleting_destructor_releases_the_data() {
    // The transform data (none or one), its count (0: the release deletes it), the flags.
    // The key-based destructor's stand-in is a member of the animation family now, so the
    // family isn't named: both sides call the double. The control words are the same either
    // way (the family runs on both kinds of thread).
    Diff::new(entry!(
        0x00a4_3df0,
        rot_accum::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case| {
        let this = e.mem.alloc(0x58);
        e.register(0x00a3_ca30, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        if case.word(0) != 0 {
            e.register(0x00fd_f1c4, |e, a| {
                let count = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], count);
                count.into_ret()
            });
            let data = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(data, vtable);
            e.mem.set_u32(data + 4, case.word(1));
            e.mem.set_u32(vtable + 4, 0x0270_0004);
            e.register(0x0270_0004, |_, _| Ret::default());
            e.mem.set_u32(this + 0x2c, data);
        }
        vec![this, case.word(2)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn clone_copies_the_transform_members() {
    Diff::new(entry!(0x00a4_3e90, rot_accum::create_clone(Ptr, Ptr) -> Ptr))
        .inputs(&[Input::Flag, Input::F32])
        .expect_stops(|case| case.word(0) == 0)
        .setup(|e, case| {
            identity(e);
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
            }
            e.register(0x00a3_fa30, |_, _| Ret::default());
            e.register(0x00a4_0360, |_, _| Ret::default());
            let this = e.mem.alloc(0x58);
            e.mem.set_u32(this + 0x48, case.f32(1).to_bits());
            vec![this, 0x300]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

/// `Update`'s fields: the last time, the transform value (`NiQuatTransform`: translate +0,
/// rotate +0xC, scale +0x1C), the data, the last key indices, `bPose` and `PrevKeyRot`.
const LAST_TIME: u32 = 0x8;
const TRANSFORM_VALUE: u32 = 0xc;
const DATA: u32 = 0x2c;
const LAST_TRANS_INDEX: u32 = 0x30;
const LAST_ROT_INDEX: u32 = 0x32;
const LAST_SCALE_INDEX: u32 = 0x34;
const POSE: u32 = 0x44;
const PREV_KEY_ROT: u32 = 0x48;

/// `-FLT_MAX` as the `double` at `010241b0` the transform's validity test compares with.
const LOWEST: u32 = 0x0102_41b0;
/// The interpolator's key interpolations, the quaternion functions.
const POS_KEY_GEN_INTERP: u32 = 0x00a2_7490;
const ROT_KEY_GEN_INTERP: u32 = 0x00a2_8740;
const FLOAT_KEY_GEN_INTERP: u32 = 0x00a2_6b40;
const QUATERNION_UNIT_INVERSE: u32 = 0x00a6_dc00;
const QUATERNION_PRODUCT: u32 = 0x00a2_bcf0;
const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
/// The word a `NiPointer` slot holds (`00559450`): the rotation key getter's translation reads
/// the data through it, the typed one in its own body.
const POINTER_GET: u32 = 0x0055_9450;

/// The `-FLT_MAX` double the validity test reads.
fn lowest(e: &mut Engine) {
    e.map(LOWEST, 8);
    e.mem.set_u64(LOWEST, f64::from(f32::MIN).to_bits());
}

/// The transform data behind `this`: each key list (translation, rotation, scale) with its `u16`
/// count from `counts`, type 2, size byte 7 and its own keys.
fn transform_data(e: &mut Engine, this: u32, counts: [u32; 3]) {
    let data = e.mem.alloc(0x40);
    let keys = e.mem.alloc(0x60);
    // count, type, size byte and keys of the translation, rotation and scale lists.
    let lists = [
        (0xa, 0x14, 0x1d, 0x24),
        (0x8, 0x10, 0x1c, 0x20),
        (0xc, 0x18, 0x1e, 0x28),
    ];
    for (i, (count, kind, size, key)) in lists.into_iter().enumerate() {
        e.mem
            .set_u16(data + count, u16::try_from(counts[i]).unwrap());
        e.mem.set_u32(data + kind, 2);
        e.mem.set_u8(data + size, 7);
        e.mem.set_u32(data + key, keys + 0x20 * i as u32);
    }
    e.mem.set_u32(this + DATA, data);
}

/// The doubles of `Update`'s callees called by address: the three key interpolations and the
/// quaternion maths. The key rotation and the inverse are the identity, the product answers its
/// second operand, so the rotation `Normalize` gets is the identity too and comes out exact.
fn update_doubles(e: &mut Engine) {
    e.register(POS_KEY_GEN_INTERP, |e, a| {
        for i in 0..3u32 {
            e.mem.set_f32(a[0] + 4 * i, 10.0 + i as f32);
        }
        e.mem.set_u32(a[5], 11);
        a[0].into_ret()
    });
    e.register(ROT_KEY_GEN_INTERP, |e, a| {
        e.mem.set_u32(a[0], 0x3f80_0000);
        for i in 1..4u32 {
            e.mem.set_u32(a[0] + 4 * i, 0);
        }
        e.mem.set_u32(a[5], 12);
        a[0].into_ret()
    });
    e.register(FLOAT_KEY_GEN_INTERP, |e, a| {
        e.mem.set_u32(a[4], 13);
        // A value that a store to a float rounds.
        (1.0f64 / 3.0).into_ret()
    });
    e.register(QUATERNION_UNIT_INVERSE, |e, a| {
        e.mem.set_u32(a[0], 0x3f80_0000);
        for i in 1..4u32 {
            e.mem.set_u32(a[0] + 4 * i, 0);
        }
        a[0].into_ret()
    });
    e.register(QUATERNION_PRODUCT, |e, a| {
        for i in 0..4u32 {
            let value = e.mem.u32(a[2] + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, value);
        }
        a[1].into_ret()
    });
    e.register(QUATERNION_FROM_ROTATION, |e, a| {
        e.mem.set_u32(a[0], 0x3f80_0000);
        for i in 1..4u32 {
            e.mem.set_u32(a[0] + 4 * i, 0);
        }
        Ret::default()
    });
}

#[test]
fn update_in_pose_or_at_the_last_time_copies_the_transform() {
    // bPose; the time (the last time is the same, so the compare takes the equal branch unless
    // the time is a NaN); which transform parts are valid: none, all, or only one of the three.
    Diff::new(entry!(0x00a4_3b00, rot_accum::update(Ptr, f32, Ptr, Ptr) -> bool))
        .family(&ANIMATION)
        // The rotation key getter's translation reads the data word through `NiPointer`'s get,
        // which the typed version does in its own body.
        .ignore_calls(&[POINTER_GET])
        .inputs(&[Input::Flag, Input::F32, Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            lowest(e);
            let this = e.mem.alloc(0x58);
            let value = e.mem.alloc(0x20);
            e.mem.set_u8(this + POSE, u8::from(case.word(0) != 0));
            e.mem.set_u32(this + LAST_TIME, case.f32(1).to_bits());
            let lowest = -f32::MAX;
            let (translate, rotate, scale) = match case.word(2) {
                0 => (2.0, 2.0, 2.0),
                1 => (lowest, lowest, lowest),
                2 => (lowest, lowest, 1.0),
                3 => (lowest, 1.0, lowest),
                _ => (1.0, lowest, lowest),
            };
            for i in 0..8u32 {
                e.mem
                    .set_u32(this + TRANSFORM_VALUE + 4 * i, lowest.to_bits());
            }
            e.mem.set_f32(this + TRANSFORM_VALUE, translate);
            e.mem.set_f32(this + TRANSFORM_VALUE + 0x10, rotate);
            e.mem.set_f32(this + TRANSFORM_VALUE + 0x1c, scale);
            vec![this, case.f32(1).to_bits(), 0, value]
        })
        .run()
        .assert_same();
}

#[test]
fn update_interpolates_the_keys_with_and_without_a_target() {
    // Each key list's count (none or some), whether there is a target, and the time.
    Diff::new(entry!(0x00a4_3b00, rot_accum::update(Ptr, f32, Ptr, Ptr) -> bool))
        .family(&ANIMATION)
        // The C runtime the typed `Normalize` calls its root from.
        .family(&crt::CRT)
        // The rotation key getter's translation reads the data word through `NiPointer`'s get,
        // which the typed version does in its own body; the C runtime's root translation takes
        // its argument's exponent through `00ed2808` and its body through `00ec605d`, which the
        // typed one does in place for a number.
        .ignore_calls(&[POINTER_GET, 0x00ed_2808, 0x00ec_605d])
        .inputs(&[
            Input::Of(&[0, 4]),
            Input::Of(&[0, 4]),
            Input::Of(&[0, 4]),
            Input::Flag,
            Input::Of(&[0x3f80_0000, 0x7fc0_0000, 0x7f80_0001, 0]),
        ])
        .setup(|e, case| {
            lowest(e);
            update_doubles(e);
            let this = e.mem.alloc(0x58);
            let value = e.mem.alloc(0x20);
            let target = if case.word(3) != 0 {
                e.mem.alloc(0xa0)
            } else {
                0
            };
            transform_data(e, this, [case.word(0), case.word(1), case.word(2)]);
            e.mem.set_u16(this + LAST_TRANS_INDEX, 1);
            e.mem.set_u16(this + LAST_ROT_INDEX, 2);
            e.mem.set_u16(this + LAST_SCALE_INDEX, 3);
            // The transform starts wholly invalid: only interpolated parts come out valid.
            for i in 0..8u32 {
                e.mem.set_u32(this + TRANSFORM_VALUE + 4 * i, 0xff7f_ffff);
            }
            for i in 0..4u32 {
                e.mem.set_u32(this + PREV_KEY_ROT + 4 * i, 0x800 + i);
            }
            // Not the time of any case.
            e.mem.set_u32(this + LAST_TIME, 0x3e80_0000);
            vec![this, case.word(4), target, value]
        })
        .run()
        .assert_same();
}
