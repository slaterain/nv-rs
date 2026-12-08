//! The differential test of the transform controller functions in
//! `engine_typed::animation::transform_controller` against their translations in
//! `engine_gamebryo`'s `nitransformcontroller.rs`. Each test runs the native function and the
//! translation on the same memory and inputs and compares the results, the memory written and
//! the calls made, under both x87 control words. The world: controllers, targets, interpolators,
//! streams and vtables whose slots are stand-ins for the virtual calls, and the exe's constants.
//!
//! Two functions of the batch are called by address while this batch is not yet in
//! `animation/mod.rs`: `translation_calls_plainly` compares their words (the translation reaches
//! them with a plain Rust call), and the family is named so the address runs the typed version.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{self, transform_controller};

/// The exe's constants the functions read.
const INVALID_TRANSLATE: u32 = 0x011a_8400;
const INVALID_ROTATE: u32 = 0x011f_3704;
const INVALID_SCALE: u32 = 0x0109_6b8c;
const UNSET_DOUBLE: u32 = 0x0102_41b0;
const TRANSFORM_CONTROLLER_RTTI: u32 = 0x011f_36ec;
const TRANSFORM_INTERPOLATOR_RTTI: u32 = 0x011f_3e50;
const AV_OBJECT_RTTI: u32 = 0x011f_4280;

/// `-FLT_MAX`, a quiet NaN and 1.0.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const ONE: u32 = 0x3f80_0000;

/// The names the code calls (its own callees, each doubled or run through the family).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
const TRANSFORM_INTERPOLATOR_CONSTRUCT: u32 = 0x00a3_fae0;
const TRANSFORM_INTERPOLATOR_FROM_DATA: u32 = 0x00a3_fa30;
const SINGLE_LOAD_BINARY: u32 = 0x00a3_8f80;
const STREAM_READ_LINK: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK: u32 = 0x00a6_3430;
const BLEND_INTERPOLATOR_CONSTRUCT: u32 = 0x00a3_70b0;
const BLEND_TRANSFORM_CONSTRUCT: u32 = 0x00a4_0980;
const SINGLE_INTERP_CONSTRUCT: u32 = 0x00a3_8e00;
const COPY_MEMBERS: u32 = 0x00a3_8ef0;
const SINGLE_IS_EQUAL: u32 = 0x00a3_9030;
const SINGLE_GET_VIEWER_STRINGS: u32 = 0x00a3_90a0;
const DATA_SET_ROTATION_KEYS: u32 = 0x00a4_e2e0;
const DATA_SET_POSITION_KEYS: u32 = 0x00a4_e350;
const DATA_SET_SCALE_KEYS: u32 = 0x00a4_e3b0;
const DYNAMIC_CAST: u32 = 0x0065_3290;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
/// The stream's version word and the version below which the old data link is read.
const STREAM_VERSION: u32 = 0xd8;
const LINK_VERSION: u32 = 0x0a01_0068;

/// The vtable stand-ins: a slot address per virtual call, and the answers they give.
const SLOT_DELETE_THIS: u32 = 0x0270_0004;
const SLOT_LINK: u32 = 0x0270_00bc;
const GET_RTTI: u32 = 0x0300_0200;

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at.wrapping_add(4 * i), *v);
    }
}

/// The exe's data pages and the constants the functions read.
fn exe_data(e: &mut Engine) {
    for page in [0x0102_4000, 0x0109_6000, 0x011a_8000, 0x011f_3000] {
        e.map(page, 0x1000);
    }
    words(e, INVALID_TRANSLATE, &[LOWEST, 0x4000_0000, 0x4040_0000]);
    words(e, INVALID_ROTATE, &[ONE, LOWEST, 0x3f00_0000, 0x3e80_0000]);
    e.mem.set_u32(INVALID_SCALE, LOWEST);
    e.mem.set_u64(UNSET_DOUBLE, f64::from(f32::MIN).to_bits());
    e.mem.set_u32(TRANSFORM_CONTROLLER_RTTI, 0x0108_0000);
}

/// A vtable whose slot `slot` holds `target` (registered by the caller).
fn vtable(e: &mut Engine, slot: u32, target: u32) -> u32 {
    let table = e.mem.alloc(slot + 8);
    e.mem.set_u32(table.wrapping_add(slot), target);
    table
}

#[test]
fn is_equal_asks_the_parent() {
    Diff::new(entry!(
        0x00a3_60b0,
        transform_controller::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register(SINGLE_IS_EQUAL, |_, a| (a[0] == a[1]).into_ret());
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_body_releases_the_interpolator() {
    // No interpolator; one counted twice (no delete); one counted once (deleted).
    Diff::new(entry!(
        0x00a3_60d0,
        transform_controller::fn_00a360d0(Ptr<_>)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], count);
            count.into_ret()
        });
        e.register(TIME_CONTROLLER_DESTRUCT, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        if case.word(0) != 0 {
            let table = vtable(e, 4, SLOT_DELETE_THIS);
            e.register(SLOT_DELETE_THIS, |_, _| Ret::default());
            let interpolator = e.mem.alloc(8);
            e.mem.set_u32(interpolator, table);
            e.mem.set_u32(interpolator.wrapping_add(4), case.word(0));
            e.mem.set_u32(this.wrapping_add(0x34), interpolator);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn create_pose_interpolator_builds_from_the_target() {
    // The allocation succeeds or fails; the target's scale.
    Diff::new(entry!(
        0x00a3_6100,
        transform_controller::create_pose_interpolator(Ptr<_>, u32) -> Ptr<_>
    ))
    .inputs(&[Input::Flag, Input::F32])
    .local_at(QUATERNION_FROM_ROTATION, 0, 0x10)
    .setup(|e, case| {
        exe_data(e);
        let this = e.mem.alloc(0x38);
        let target = e.mem.alloc(0x70);
        e.mem.set_u32(this.wrapping_add(0x2c), target);
        words(
            e,
            target.wrapping_add(0x58),
            &[0x1111_1111, 0x2222_2222, 0x3333_3333],
        );
        e.mem
            .set_u32(target.wrapping_add(0x64), case.f32(1).to_bits());
        e.register(QUATERNION_FROM_ROTATION, |e, a| {
            words(e, a[0], &[10, 11, 12, 13]);
            0u32.into_ret()
        });
        let success = case.word(0) != 0;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if success {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(TRANSFORM_INTERPOLATOR_CONSTRUCT, |_, a| a[0].into_ret());
        vec![this, 0]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_old_link() {
    // A current file, an old one, and a version word of zero.
    Diff::new(entry!(
        0x00a3_6190,
        transform_controller::load_binary(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[Input::Of(&[LINK_VERSION, LINK_VERSION - 1, 0])])
    .setup(|e, case| {
        e.register(SINGLE_LOAD_BINARY, |_, _| Ret::default());
        e.register(STREAM_READ_LINK, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        let stream = e.mem.alloc(0x100);
        e.mem
            .set_u32(stream.wrapping_add(STREAM_VERSION), case.word(0));
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn link_object_replaces_the_interpolator() {
    // A current file or an old one; the allocation succeeds or fails; the old interpolator is
    // none, the same one, or another one counted twice or once (released and deleted).
    Diff::new(entry!(
        0x00a3_61c0,
        transform_controller::link_object(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.map(0, 0x1000);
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
        e.register(STREAM_GET_OBJECT_FROM_LINK, |_, _| 0u32.into_ret());
        let table = vtable(e, 0xbc, SLOT_LINK);
        e.register(SLOT_LINK, |_, _| Ret::default());
        let delete_table = vtable(e, 4, SLOT_DELETE_THIS);
        e.register(SLOT_DELETE_THIS, |_, _| Ret::default());
        // Address 0 gets a vtable so a failed allocation still has somewhere to call slot 0xbc.
        e.mem.set_u32(0, table);
        let new = e.mem.alloc(8);
        e.mem.set_u32(new, table);
        e.mem.set_u32(new.wrapping_add(4), 1);
        let success = case.word(1) != 0;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if success {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register_double(TRANSFORM_INTERPOLATOR_FROM_DATA, move |e, a| {
            e.mem.set_u32(a[0], table);
            a[0].into_ret()
        });
        let this = e.mem.alloc(0x38);
        match case.word(2) {
            0 => {}
            1 => {
                e.mem.set_u32(this.wrapping_add(0x34), new);
                e.mem.set_u32(new.wrapping_add(4), 2);
            }
            kind => {
                let old = e.mem.alloc(8);
                e.mem.set_u32(old, delete_table);
                e.mem
                    .set_u32(old.wrapping_add(4), if kind == 3 { 1 } else { 2 });
                e.mem.set_u32(this.wrapping_add(0x34), old);
            }
        }
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(
            stream.wrapping_add(STREAM_VERSION),
            if case.word(0) == 0 {
                LINK_VERSION
            } else {
                LINK_VERSION - 1
            },
        );
        vec![this, stream]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn accum_transform_interpolator_constructor_builds_the_array() {
    // The flag; the threshold; the item count (none, one, three); the array allocation succeeds
    // or fails.
    Diff::new(entry!(
        0x00a3_63b0,
        transform_controller::fn_00a363b0(Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .inputs(&[
        Input::Of(&[0, 1, 0xffff]),
        Input::F32,
        Input::Of(&[0, 1, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        exe_data(e);
        e.register(BLEND_INTERPOLATOR_CONSTRUCT, |e, a| {
            e.mem.set_u8(a[0].wrapping_add(0xd), a[3] as u8);
            Ret::default()
        });
        let success = case.word(3) != 0;
        e.register_double(MEMORY_ALLOCATE, move |e, a| {
            assert_eq!(a[0], MEMORY_MANAGER);
            if success {
                e.mem.alloc(a[1]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(VECTOR_CONSTRUCT, |_, _| Ret::default());
        let this = e.mem.alloc(0x58);
        vec![this, case.word(0), case.f32(1).to_bits(), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_deletes_on_bit_0() {
    Diff::new(entry!(
        0x00a3_6490,
        transform_controller::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(0x011f_4400, 0x10);
        e.register(MEMORY_MANAGER_FREE, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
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
        let this = e.mem.alloc(0x58);
        e.mem.set_u32(this.wrapping_add(0x50), 0x7000);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn set_pose_value_stores_the_set_parts() {
    // Data or none; the three tested words (unset marker, NaN, a value); the copied words swept.
    Diff::new(entry!(
        0x00a3_64b0,
        transform_controller::set_pose_value(Ptr<_>, u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .inputs(&[
        Input::Flag,
        Input::Of(&[LOWEST, NAN, ONE]),
        Input::Of(&[LOWEST, NAN, ONE]),
        Input::Of(&[LOWEST, NAN, ONE]),
        Input::F32Swept(0x4000_0000),
        Input::F32Swept(0x4040_0000),
        Input::F32Swept(0x3f00_0000),
        Input::F32Swept(0x3e80_0000),
        Input::F32Swept(0x3e00_0000),
    ])
    .setup(|e, case| {
        exe_data(e);
        e.register(DATA_SET_ROTATION_KEYS, |_, _| Ret::default());
        e.register(DATA_SET_POSITION_KEYS, |_, _| Ret::default());
        e.register(DATA_SET_SCALE_KEYS, |_, _| Ret::default());
        let this = e.mem.alloc(0x48);
        if case.word(0) != 0 {
            e.mem.set_u32(this.wrapping_add(0x2c), 0x7000);
        }
        vec![
            this,
            case.word(1),
            case.f32(4).to_bits(),
            case.f32(5).to_bits(),
            case.f32(6).to_bits(),
            case.word(2),
            case.f32(7).to_bits(),
            case.f32(8).to_bits(),
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_controller_constructor_sets_the_vtable() {
    Diff::new(entry!(
        0x00a3_6560,
        transform_controller::fn_00a36560(Ptr<_>) -> Ptr<_>
    ))
    .setup(|e, _| {
        e.register(SINGLE_INTERP_CONSTRUCT, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(this, 0x1111_1111);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn synchronize_pose_interpolator_gives_the_target_transform() {
    // The interpolator present or not; the cast answers the pose or null; the target's
    // translation x and scale (the pose's parts are unset when the cast answers null).
    Diff::new(entry!(
        0x00a3_6590,
        transform_controller::synchronize_pose_interpolator(Ptr<_>, Ptr<_>, u32)
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_64b0])
    .inputs(&[Input::Flag, Input::Flag, Input::F32, Input::F32])
    .local_at(QUATERNION_FROM_ROTATION, 0, 0x10)
    .setup(|e, case| {
        exe_data(e);
        let this = e.mem.alloc(0x38);
        let target = e.mem.alloc(0x68);
        e.mem.set_u32(this.wrapping_add(0x2c), target);
        let pose = e.mem.alloc(0x48);
        let cast = case.word(1) != 0;
        let interpolator = if case.word(0) != 0 { e.mem.alloc(8) } else { 0 };
        let pose_set = case.word(0) != 0 && cast;
        e.register_double(DYNAMIC_CAST, move |_, a| {
            assert_eq!(a[1], TRANSFORM_INTERPOLATOR_RTTI);
            if cast {
                pose.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register_double(QUATERNION_FROM_ROTATION, move |e, a| {
            let x = if pose_set { 0x3f00_0000 } else { LOWEST };
            words(e, a[0], &[ONE, x, 0x3e80_0000, 0x3e00_0000]);
            0u32.into_ret()
        });
        let translate_x = if pose_set {
            case.f32(2).to_bits()
        } else {
            LOWEST
        };
        let scale = if pose_set {
            case.f32(3).to_bits()
        } else {
            LOWEST
        };
        e.mem.set_u32(target.wrapping_add(0x58), translate_x);
        e.mem.set_u32(target.wrapping_add(0x5c), 0x4000_0000);
        e.mem.set_u32(target.wrapping_add(0x60), 0x4040_0000);
        e.mem.set_u32(target.wrapping_add(0x64), scale);
        vec![this, interpolator, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn create_blend_interpolator_makes_the_right_kind() {
    // The accumulate flag; the allocation succeeds or fails; the flag, threshold and count.
    Diff::new(entry!(
        0x00a3_6620,
        transform_controller::create_blend_interpolator(Ptr<_>, u32, u32, u32, u32, u32) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_63b0])
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::F32,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 3]),
    ])
    .setup(|e, case| {
        exe_data(e);
        let success = case.word(1) != 0;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if success {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(BLEND_TRANSFORM_CONSTRUCT, |_, a| a[0].into_ret());
        // The real blend interpolator constructor runs in the accumulate branch: its base
        // interpolator constructor runs too, needing the NiObject constructor and the float it
        // starts the last time from.
        e.register(0x00a5_d3a0, |_, _| Ret::default());
        e.map(0x0101_5000, 0x1000);
        e.mem.set_u32(0x0101_5f5c, LOWEST);
        e.mem.set_u32(0x0109_696c, LOWEST);
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(VECTOR_CONSTRUCT, |_, _| Ret::default());
        vec![
            0,
            9,
            case.word(3),
            case.word(0),
            case.f32(2).to_bits(),
            case.word(4),
        ]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_clone_copies_the_members() {
    // The allocation succeeds or fails; the cloning process.
    Diff::new(entry!(
        0x00a3_67c0,
        transform_controller::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, case| {
        let success = case.word(0) != 0;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if success {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(SINGLE_INTERP_CONSTRUCT, |_, _| Ret::default());
        e.register(COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn transform_controller_factory_makes_an_object() {
    Diff::new(entry!(
        0x00a3_6810,
        transform_controller::fn_00a36810() -> Ptr<_>
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let success = case.word(0) != 0;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if success {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(SINGLE_INTERP_CONSTRUCT, |_, _| Ret::default());
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_appends_the_class_name() {
    // The size and the capacity: room left, full, and past the 16-bit range.
    Diff::new(entry!(
        0x00a3_6840,
        transform_controller::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[Input::Of(&[0, 4, 0xffff]), Input::Of(&[8, 4, 0])])
    .local_at(STRINGS_SET_AT, 2, 4)
    .setup(|e, case| {
        exe_data(e);
        e.register(SINGLE_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, a| (a[0] + 1).into_ret());
        e.register(STRINGS_GROW, |_, _| Ret::default());
        e.register(STRINGS_SET_AT, |_, _| Ret::default());
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings.wrapping_add(8), case.word(1) as u16);
        e.mem
            .set_u16(strings.wrapping_add(0xa), case.word(0) as u16);
        e.mem.set_u16(strings.wrapping_add(0xe), 2);
        vec![0x5000, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn interp_target_is_correct_type_walks_the_rtti_chain() {
    // The target: null; itself the class; a derived record; a chain that misses; no record.
    Diff::new(entry!(
        0x00a4_4de0,
        transform_controller::interp_target_is_correct_type(Ptr<_>, Ptr<_>) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let kind = case.word(0);
        if kind == 0 {
            return vec![0, 0];
        }
        let record = e.mem.alloc(8);
        let rtti = match kind {
            1 => AV_OBJECT_RTTI,
            2 => {
                let base = e.mem.alloc(8);
                e.mem.set_u32(base.wrapping_add(4), AV_OBJECT_RTTI);
                e.mem.set_u32(record.wrapping_add(4), base);
                record
            }
            3 => {
                let other = e.mem.alloc(8);
                e.mem.set_u32(other.wrapping_add(4), 0);
                e.mem.set_u32(record.wrapping_add(4), other);
                record
            }
            _ => 0,
        };
        let table = vtable(e, 8, GET_RTTI);
        let target = e.mem.alloc(8);
        e.mem.set_u32(target, table);
        e.register_double(GET_RTTI, move |_, _| rtti.into_ret());
        vec![0, target]
    })
    .run()
    .assert_same();
}
