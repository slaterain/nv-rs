//! Differential tests for the blend tread transform interpolator.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{tread, ANIMATION};

#[test]
fn factory_and_clone() {
    for (entry, cloning) in [
        (entry!(0x00a4_2f90, tread::create() -> Ptr), false),
        (
            entry!(0x00a4_2ff0, tread::create_clone(Ptr, Ptr) -> Ptr),
            true,
        ),
    ] {
        Diff::new(entry)
            .family(&ANIMATION)
            .inputs(&[Input::Flag, Input::F32])
            .expect_stops(move |case| cloning && case.word(0) == 0)
            .setup(move |e, case| {
                let original = e.mem.alloc(0x34);
                e.mem.set_u32(original + 0x30, case.f32(1).to_bits());
                if case.word(0) == 0 {
                    e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
                } else {
                    e.register(0x00aa_13e0, |e, a| {
                        assert_eq!(a[0], 0x34);
                        e.mem.alloc(a[0]).into_ret()
                    });
                }
                e.register(0x00a3_6890, |e, a| {
                    e.mem.set_u32(a[0], 0x1234);
                    e.mem.set_u32(a[0] + 0x30, 0x5678);
                    0u32.into_ret()
                });
                e.register(0x00a3_7510, |_, _| 0u32.into_ret());
                if cloning {
                    vec![original, 0x9876]
                } else {
                    vec![]
                }
            })
            .run()
            .assert_same();
    }
}

#[test]
fn restore_vtable_before_base_destructor() {
    Diff::new(entry!(0x00a4_2f80, tread::destruct(Ptr)))
        .family(&ANIMATION)
        .setup(|e, _| {
            let object = e.mem.alloc(0x34);
            e.register(0x00a3_7170, |e, a| {
                assert_eq!(e.mem.u32(a[0]), 0x0109_7904);
                0u32.into_ret()
            });
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn interpolator_type_query() {
    Diff::new(entry!(0x00a3_9100, tread::supports_transform(Ptr, Ptr) -> bool))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0x100, 2])])
        .setup(|e, case| {
            let object = e.mem.alloc(8);
            let table = e.mem.alloc(0xbc);
            e.mem.set_u32(object, table);
            e.mem.set_u32(object + 4, case.word(0));
            e.mem.set_u32(table + 0xb8, 0x0270_00b8);
            e.register(0x0270_00b8, |e, a| e.mem.u32(a[0] + 4).into_ret());
            vec![0x1234, object]
        })
        .run()
        .assert_same();
}
