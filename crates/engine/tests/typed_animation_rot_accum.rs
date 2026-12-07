//! Differential tests for the rotation accumulation transform interpolator.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{rot_accum, ANIMATION};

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
    Diff::new(entry!(
        0x00a4_3df0,
        rot_accum::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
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
    .run()
    .assert_same();
}

#[test]
fn clone_copies_the_transform_members() {
    Diff::new(entry!(0x00a4_3e90, rot_accum::create_clone(Ptr, Ptr) -> Ptr))
        .family(&ANIMATION)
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
        .run()
        .assert_same();
}
