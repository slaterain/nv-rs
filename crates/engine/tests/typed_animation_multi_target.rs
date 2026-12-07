//! Differential tests for the multi-target tread transform controller.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{multi_target, ANIMATION};

/// A controller of `links` links (each target `0x1000 + index`, or null when its bit of
/// `nulls` is set) and `interps` blend interpolators.
fn controller(e: &mut Engine, links: u32, nulls: u32, interps: u32) -> u32 {
    let this = e.mem.alloc(0x44);
    let link_array = e.mem.alloc(4 * links.max(1));
    e.mem.set_u32(this + 0x3c, link_array);
    e.mem.set_u16(this + 0x40, links as u16);
    for i in 0..links {
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(link_array + 4 * i, item);
        if (nulls >> i) & 1 == 0 {
            let target = e.mem.alloc(0x40);
            e.mem.set_u32(item + 4, target);
            e.mem.set_u32(target + 8, 0x2000 + i);
        }
    }
    let array = e.mem.alloc(0x34 * interps.max(1));
    e.mem.set_u32(this + 0x34, array);
    e.mem.set_u16(this + 0x38, interps as u16);
    for i in 0..interps {
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(array + 0x34 * i, vtable);
        e.mem.set_u32(vtable + 0xb8, 0x0270_00b8);
        e.mem.set_u32(vtable + 0xc4, 0x0270_00c4);
    }
    e.register(0x0270_00b8, |_, a| a[0].into_ret());
    e.register(0x0270_00c4, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        Ret::default()
    });
    this
}

#[test]
fn interpolator_type_query_goes_to_the_slot() {
    Diff::new(entry!(
        0x00a2_fac0,
        multi_target::interpolator_is_correct_type(Ptr, Ptr, u32) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let vtable = e.mem.alloc(0xc0);
        e.mem.set_u32(vtable + 0xb8, 0x0270_00b8);
        let interpolator = e.mem.alloc(8);
        e.mem.set_u32(interpolator, vtable);
        e.register(0x0270_00b8, |_, a| a[0].into_ret());
        vec![0x1234, interpolator, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn interpolator_count_is_the_field() {
    Diff::new(entry!(0x00a3_5890, multi_target::get_interpolator_count(Ptr) -> u16))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 3, 0xffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x44);
            e.mem.set_u16(this + 0x38, case.word(0) as u16);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn interpolator_is_the_array_entry() {
    Diff::new(entry!(0x00a3_58a0, multi_target::get_interpolator(Ptr, u16) -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 5])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x44);
            let array = e.mem.alloc(0x200);
            e.mem.set_u32(this + 0x34, array);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn guarantee_time_range_visits_every_interpolator() {
    Diff::new(entry!(
        0x00a3_58b0,
        multi_target::guarantee_time_range(Ptr, f32, f32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::F32, Input::F32])
    .setup(|e, case| {
        let this = controller(e, 0, 0, case.word(0));
        vec![this, case.f32(1).to_bits(), case.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn create_blend_interpolator_is_the_array_entry() {
    Diff::new(entry!(
        0x00a3_5900,
        multi_target::create_blend_interpolator(Ptr, u16, u32, u32, u32, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x44);
        let array = e.mem.alloc(0x200);
        e.mem.set_u32(this + 0x34, array);
        vec![this, case.word(0), 1, 2, 3, 4]
    })
    .run()
    .assert_same();
}

#[test]
fn find_link_answers_the_first_matching_target() {
    Diff::new(entry!(0x00a3_5910, multi_target::find_link(Ptr, Ptr) -> u16))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0109_6000, 0x1000);
            e.mem.set_u16(0x0109_6320, 0xabcd);
            let count = case.word(0);
            let this = controller(e, count, 0, 0);
            let wanted = case.word(1);
            let links = e.mem.u32(this + 0x3c);
            let target = if wanted < count {
                e.mem.u32(e.mem.u32(links + 4 * wanted) + 4)
            } else {
                0x9999
            };
            vec![this, target]
        })
        .run()
        .assert_same();
}

#[test]
fn factory_builds_the_controller() {
    Diff::new(entry!(0x00a3_59d0, multi_target::create() -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| {
                    assert_eq!(a[0], 0x44);
                    e.mem.alloc(a[0]).into_ret()
                });
            }
            e.register(0x00a2_f8c0, |e, a| {
                e.mem.set_u32(a[0], 0x9999);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn clone_copies_the_base_members() {
    Diff::new(entry!(0x00a3_5a10, multi_target::create_clone(Ptr, Ptr) -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
            }
            e.register(0x00a2_f8c0, |_, _| Ret::default());
            e.register(0x00a2_f8a0, |_, _| Ret::default());
            vec![0x100, 0x200]
        })
        .run()
        .assert_same();
}

#[test]
fn interpolator_id_is_its_targets_name() {
    Diff::new(entry!(0x00a3_5e90, multi_target::get_interpolator_id(Ptr, u16) -> u32))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = controller(e, 2, 0, 0);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn interpolator_index_matches_the_target_name() {
    Diff::new(entry!(0x00a3_5eb0, multi_target::get_interpolator_index(Ptr, Ptr) -> u16))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0109_6000, 0x1000);
            e.mem.set_u16(0x0109_6320, 0xabcd);
            let this = controller(e, case.word(0), 0, 0);
            let name = e.mem.alloc(16);
            let texts = ["", "abc", "x"];
            let text = texts[case.word(1) as usize % 3];
            for (i, byte) in text.bytes().enumerate() {
                e.mem.set_u8(name + i as u32, byte);
            }
            let links = e.mem.u32(this + 0x3c);
            for i in 0..case.word(0) {
                let target = e.mem.u32(e.mem.u32(links + 4 * i) + 4);
                // Every other target is named "abc", the rest "abd".
                let text = if i % 2 == 0 { "abc" } else { "abd" };
                let string = e.mem.alloc(4);
                for (k, byte) in text.bytes().enumerate() {
                    e.mem.set_u8(string + k as u32, byte);
                }
                e.mem.set_u32(target + 8, string);
            }
            vec![this, name]
        })
        .run()
        .assert_same();
}

#[test]
fn interpolator_index_fx_matches_the_target_handle() {
    Diff::new(entry!(
        0x00a3_5f30,
        multi_target::get_interpolator_index_fx(Ptr, Ptr) -> u16
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.map(0x0109_6000, 0x1000);
        e.mem.set_u16(0x0109_6320, 0xabcd);
        let this = controller(e, 3, 0, case.word(0));
        let name = e.mem.alloc(4);
        e.mem.set_u32(name, case.word(1));
        let links = e.mem.u32(this + 0x3c);
        for i in 0..3 {
            let target = e.mem.u32(e.mem.u32(links + 4 * i) + 4);
            e.mem.set_u32(target + 8, i);
        }
        vec![this, name]
    })
    .run()
    .assert_same();
}

#[test]
fn set_link_sets_the_target_info_and_blend_index() {
    Diff::new(entry!(
        0x00a3_5f70,
        multi_target::set_link(Ptr, u16, Ptr, u16, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, case| {
        let this = controller(e, 2, 0, 0);
        let target = if case.word(0) == 0 {
            0
        } else {
            let target = e.mem.alloc(0x40);
            e.mem.set_u32(target + 0x30, case.f32(1).to_bits());
            target
        };
        vec![this, 1, target, case.word(0), 0x700]
    })
    .run()
    .assert_same();
}

#[test]
fn set_link_target_sets_the_target() {
    Diff::new(entry!(
        0x00a3_5fc0,
        multi_target::set_link_target(Ptr, u16, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, case| {
        let this = controller(e, 2, 0, 0);
        let target = if case.word(0) == 0 {
            0
        } else {
            let target = e.mem.alloc(0x40);
            e.mem.set_u32(target + 0x30, case.f32(1).to_bits());
            target
        };
        vec![this, 1, target]
    })
    .run()
    .assert_same();
}

#[test]
fn fill_link_takes_the_first_free_one() {
    Diff::new(entry!(0x00a3_5fe0, multi_target::fill_link(Ptr, Ptr, u16, Ptr) -> u16))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::F32])
        .setup(|e, case| {
            e.map(0x0109_6000, 0x1000);
            e.mem.set_u16(0x0109_6320, 0xabcd);
            // The first `case` links are free (their target word 0).
            let this = controller(e, 3, 0, 0);
            let links = e.mem.u32(this + 0x3c);
            for i in case.word(0)..3 {
                let item = e.mem.u32(links + 4 * i);
                e.mem.set_u32(item + 4, 0x3000 + i);
            }
            let target = e.mem.alloc(0x40);
            e.mem.set_u32(target + 0x30, case.f32(1).to_bits());
            vec![this, target, 2, 0x700]
        })
        .run()
        .assert_same();
}
