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

#[test]
fn single_tread_update() {
    Diff::new(entry!(0x00a4_3040, tread::store_single(Ptr,f32,Ptr,Ptr) -> bool))
        .family(&ANIMATION)
        .goes_by_address(&[0x00ec_6040])
        .inputs(&[
            Input::Flag,
            Input::Of(&[0x100, 2]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0x7f80_1234, 0xff7f_ffff]),
            Input::Flag,
        ])
        .setup(|e, c| {
            for addr in [0x0109_6000, 0x0101_5000, 0x0101_2000, 0x0102_4000] {
                e.map(addr, 0x1000);
            }
            e.mem.set_f32(0x0109_696c, f32::MIN);
            e.mem.set_f32(0x0101_5f5c, f32::MIN);
            e.mem.set_u64(0x0101_2070, 1f64.to_bits());
            e.mem.set_u64(0x0102_41b0, f64::from(f32::MIN).to_bits());
            let owner = e.mem.alloc(0x34);
            let child = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x90);
            let output = e.mem.alloc(0x20);
            e.mem.set_u8(owner + 12, c.word(0) as u8);
            e.mem.set_u32(owner + 0x20, c.word(3));
            e.mem.set_f32(owner + 0x30, 0.25);
            e.mem.set_u32(owner + 0x18, child);
            e.mem.set_u32(child, vtable);
            e.mem.set_u32(child + 4, c.word(1));
            e.mem
                .set_f32(child + 0x18, [-0.75, 0.125, 1.25][c.word(2) as usize]);
            e.mem.set_u32(vtable + 0x8c, 0x0270_008c);
            e.mem.set_f32(output + 12, 1.0);
            e.mem
                .set_f32(output + 0x10, if c.word(4) == 0 { f32::MIN } else { 2.0 });
            e.register(0x0270_008c, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register(0x00ec_6040, |_, a| {
                let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    st0: x.sqrt(),
                    ..Ret::default()
                }
            });
            vec![owner, 0.5f32.to_bits(), 0x1234, output]
        })
        .run()
        .assert_same();
}

#[test]
fn tread_update_records_time_for_every_count() {
    Diff::new(entry!(0x00a4_32d0, tread::update(Ptr, f32, Ptr, Ptr) -> bool))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 1, 2, 255]),
            Input::Of(&[0x100, 2]),
            Input::Of(&[0, 0x7f80_1234, 0x8000_0000]),
        ])
        .setup(|e, c| {
            for page in [0x0109_6000, 0x0101_5000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0109_696c, f32::MIN);
            e.mem.set_f32(0x0101_5f5c, f32::MIN);
            let owner = e.mem.alloc(0x34);
            let value = e.mem.alloc(32);
            e.mem.set_u8(owner + 14, c.word(0) as u8);
            e.mem.set_u8(owner + 12, 1);
            e.mem.set_f32(owner + 0x20, f32::MIN);
            e.mem.set_u32(owner + 8, 0x5555_5555);
            e.mem.set_u32(owner + 0x30, c.word(1));
            e.register(0x00a4_3160, |e, a| e.mem.u32(a[0] + 0x30).into_ret());
            vec![owner, c.word(2), 0x1234, value]
        })
        .run()
        .assert_same();
}
