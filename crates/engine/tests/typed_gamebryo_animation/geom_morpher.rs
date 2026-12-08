//! The differential tests of the geometry morpher's controller (`engine_typed::animation::geom_morpher`)
//! against its translation: one per exe address.
//!
//! Each test builds its objects in guest memory (controllers, morph data, interpolator item arrays,
//! streams and the exe's globals) and stands in for the functions the translation reaches by
//! address: the memory manager, the interlocked imports, the virtual slots' targets and the base
//! classes' methods. The harness compares the return value, memory and every outgoing call.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{geom_morpher, ANIMATION};

/// Stand-in addresses: the vtable slots of the test's objects and the functions they hold.
const VT_FN: u32 = 0x00ff_0000;
const VT_OTHER: u32 = 0x00ff_1000;
const VT_THIRD: u32 = 0x00ff_2000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// A block holding `words`.
fn block(e: &mut Engine, size: u32, words: &[u32]) -> u32 {
    let at = e.mem.alloc(size.max(4 * words.len() as u32));
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *w);
    }
    at
}

/// A vtable of 0x100 bytes with the given slots set.
fn vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x100);
    for (slot, target) in slots {
        e.mem.set_u32(vtable + slot, *target);
    }
    vtable
}

/// An object of `size` bytes whose vtable has `slots` set.
fn object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let vtable = vtable(e, slots);
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

/// A counted object (count at +4) whose vtable's delete-this slot holds `delete`.
fn counted(e: &mut Engine, count: u32, delete: u32) -> u32 {
    let object = object(e, 0x20, &[(0x04, delete)]);
    e.mem.set_u32(object + 4, count);
    object
}

/// A morph data object: `count` targets of `verts` vertices, the targets 16 bytes each (the first
/// word a marker, the weight a float).
fn morph_data(e: &mut Engine, count: u32, verts: u32) -> u32 {
    let data = e.mem.alloc(0x18);
    let targets = e.mem.alloc(0x10 * count.max(1));
    e.mem.set_u32(data + 0x8, count);
    e.mem.set_u32(data + 0xc, verts);
    e.mem.set_u32(data + 0x10, targets);
    for i in 0..count {
        e.mem.set_u32(targets + 0x10 * i, 0x7000 + 0x100 * i);
        e.mem.set_f32(targets + 0x10 * i + 8, i as f32 + 0.5);
    }
    data
}

/// An interpolator item array of `count` items behind its count word.
fn items(e: &mut Engine, count: u32) -> u32 {
    let block = e.mem.alloc(4 + 8 * count);
    e.mem.set_u32(block, count);
    block + 4
}

/// The interlocked import slots, counting in memory.
fn interlocked(e: &mut Engine) {
    e.register_double(0x00fd_f1c0, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        ret(count)
    });
    e.register_double(0x00fd_f1c4, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        ret(count)
    });
}

// ---- The controller's small functions ----

#[test]
fn queue_update_task_goes_through_slot_a0() {
    Diff::new(entry!(
        0x00a3_a730,
        geom_morpher::queue_update_task(Ptr<_>, u32, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 2, 0xffff_ffff]),
        Input::Of(&[0, 3]),
    ])
    .setup(|e, case| {
        let answer = 0x0101_0000 + case.word(0);
        e.register_double(VT_FN, move |_, a| ret(answer.wrapping_add(a[2])));
        let owner = object(e, 8, &[(0xa0, VT_FN)]);
        vec![owner, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_target_clears_rejected_targets_and_notifies_with_data() {
    Diff::new(entry!(
        0x00a3_a750,
        geom_morpher::set_target(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        e.register_double(0x00a6_d450, |_, _| Ret::default());
        e.register_double(VT_FN, |_, _| Ret::default());
        let check = case.word(0);
        e.register_double(VT_OTHER, move |_, _| ret(check));
        let this = object(e, 0x44, &[(0xec, VT_FN)]);
        let target = object(e, 0xc0, &[(0x18, VT_OTHER)]);
        if case.word(1) != 0 {
            e.mem.set_u32(this + 0x38, 0x7000);
        }
        vec![this, target]
    })
    .run()
    .assert_same();
}

#[test]
fn guarantee_time_range_visits_each_interpolator() {
    Diff::new(entry!(
        0x00a3_a7a0,
        geom_morpher::guarantee_time_range(Ptr<_>, f32, f32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::F32, Input::F32])
    .setup(|e, case| {
        let count = case.word(0);
        let data = morph_data(e, count, 0);
        e.register_double(VT_FN, |_, _| Ret::default());
        let interpolator = object(e, 8, &[(0xc4, VT_FN)]);
        e.register_double(VT_OTHER, move |e, a| {
            // The count is read again after each: the first call drops it to 1.
            if a[1] == 0 {
                e.mem.set_u32(data + 8, 1);
            }
            ret(if a[1] < count { interpolator } else { 0 })
        });
        let this = object(e, 0x44, &[(0xc4, VT_OTHER)]);
        e.mem.set_u32(this + 0x38, data);
        vec![this, case.f32(1).to_bits(), case.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn register_streamables_registers_the_data_and_the_interpolators() {
    Diff::new(entry!(
        0x00a3_a7f0,
        geom_morpher::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let base = case.word(0);
        e.register_double(0x00a2_f8b0, move |_, _| ret(base));
        e.register_double(VT_FN, |_, _| Ret::default());
        let data = object(e, 0x18, &[(0x54, VT_FN)]);
        let interpolator = object(e, 8, &[(0x54, VT_FN)]);
        let count = case.word(1);
        e.register_double(VT_OTHER, move |_, _| ret(count));
        e.register_double(VT_THIRD, move |_, a| {
            ret(if a[1] == 1 { interpolator } else { 0 })
        });
        let this = object(e, 0x44, &[(0xb4, VT_OTHER), (0xc4, VT_THIRD)]);
        e.mem.set_u32(this + 0x38, data);
        vec![this, 0x6000]
    })
    .run()
    .assert_same();
}

#[test]
fn get_interpolator_id_reads_the_target_name() {
    Diff::new(entry!(
        0x00a3_a870,
        geom_morpher::get_interpolator_id(Ptr<_>, u16) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x44);
        let data = morph_data(e, case.word(1), 0);
        e.mem.set_u32(this + 0x38, data);
        let name = block(e, 8, &[0x0abc_0000, 0x0def_0000]);
        e.register_double(0x00a4_1590, move |_, a| ret(name.wrapping_add(a[0] & 4)));
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_interpolator_assigns_the_item() {
    Diff::new(entry!(
        0x00a3_a8b0,
        geom_morpher::set_interpolator(Ptr<_>, u32, u16)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        interlocked(e);
        e.register_double(VT_FN, |_, _| Ret::default());
        let this = e.mem.alloc(0x44);
        let array = items(e, 4);
        e.mem.set_u32(this + 0x3c, array);
        let old = counted(e, if case.word(0) == 2 { 2 } else { 1 }, VT_FN);
        let new = counted(e, 0, VT_FN);
        let chosen = match case.word(0) {
            0 => new,
            1 => old,
            _ => new,
        };
        e.mem.set_u32(array + 8 * case.word(1), old);
        vec![this, chosen, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn create_pose_interpolator_poses_at_the_item_weight() {
    Diff::new(entry!(
        0x00a3_a900,
        geom_morpher::create_pose_interpolator(Ptr<_>, u16) -> u32
    ))
    // The float interpolator's constructor is an animation-family member now; this test doubles
    // it, so it leaves the family off (nothing here calls a typed function).
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        let this = e.mem.alloc(0x44);
        if case.word(0) != 0 {
            let array = items(e, 8);
            e.mem.set_u32(array + 4, 0x7f80_0001);
            e.mem.set_u32(array + 12, 0x3f00_0000);
            e.mem.set_u32(array + 20, 0x8000_0001);
            e.mem.set_u32(this + 0x3c, array);
        }
        let success = case.word(2);
        e.register_double(0x00aa_13e0, move |e, a| {
            (if success != 0 { e.mem.alloc(a[0]) } else { 0 }).into_ret()
        });
        e.register_double(0x00a3_c390, |_, a| ret(a[0]));
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn interp_item_construct_clears_the_item() {
    Diff::new(entry!(
        0x00a3_a940,
        geom_morpher::interp_item_construct(Ptr<_>) -> Ptr
    ))
    .family(&ANIMATION)
    .setup(|e, _| {
        let item = e.mem.alloc(8);
        e.mem.write(item, &[0xaa; 8]);
        vec![item]
    })
    .run()
    .assert_same();
}

#[test]
fn reset_time_extrema_widens_to_the_interpolator_ranges() {
    Diff::new(entry!(
        0x00a3_a950,
        geom_morpher::reset_time_extrema(Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        e.map(0x0109_6000, 0x1000);
        e.map(0x0101_5000, 0x1000);
        e.mem.set_f32(0x0109_6ce0, f32::MAX);
        e.mem.set_f32(0x0101_5f5c, -f32::MAX);
        let ranges = [
            (1.0f32, 4.0f32),
            (0.5, f32::NAN),
            (2.0, 6.0),
            (f32::NAN, -1.0),
        ];
        let mut interpolators = vec![];
        for (k, (start, end)) in ranges.iter().enumerate() {
            let target = VT_FN + 0x10 * k as u32;
            let (start, end) = (*start, *end);
            e.register_double(target, move |e, a| {
                e.mem.set_f32(a[1], start);
                e.mem.set_f32(a[2], end);
                Ret::default()
            });
            interpolators.push(object(e, 8, &[(0xc0, target)]));
        }
        let count = case.word(2).min(4);
        e.register_double(VT_OTHER, move |_, a| {
            ret(interpolators.get(a[1] as usize).copied().unwrap_or(0))
        });
        let this = object(e, 0x44, &[(0xc4, VT_OTHER)]);
        if case.word(1) != 0 {
            let data = morph_data(e, count, 0);
            e.mem.set_u32(this + 0x38, data);
        }
        e.mem
            .set_u8(this + 8, if case.word(0) != 0 { 0x20 } else { 0 });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn on_pre_display_marks_the_data_and_clears_the_flag() {
    Diff::new(entry!(0x00a3_aba0, geom_morpher::on_pre_display(Ptr<_>)))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            e.register_double(0x00a6_7090, |_, _| Ret::default());
            e.register_double(VT_FN, |_, _| Ret::default());
            let this = e.mem.alloc(0x44);
            if case.word(0) != 0 {
                let geometry = object(e, 0x40, &[(0xa0, VT_FN)]);
                e.mem.set_u32(geometry + 0x24, case.word(3));
                let target = e.mem.alloc(0xc0);
                e.mem.set_u32(target + 0xb8, geometry);
                e.mem.set_u32(this + 0x2c, target);
            }
            e.mem.set_u8(this + 0x40, case.word(1) as u8);
            e.mem.set_u16(this + 0x34, case.word(2) as u16);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn calculate_morph_bound_merges_the_target_bounds() {
    Diff::new(entry!(
        0x00a3_abe0,
        geom_morpher::calculate_morph_bound(Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 2, 5])])
    .setup(|e, case| {
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(0x011f_426c, 0x1111_1111);
        e.mem.set_u32(0x011f_426c + 4, 0x2222_2222);
        e.mem.set_u32(0x011f_426c + 8, 0x3333_3333);
        let this = e.mem.alloc(0x44);
        let data = morph_data(e, case.word(0), case.word(1));
        e.mem.set_u32(this + 0x38, data);
        let target = e.mem.alloc(0xc0);
        let geometry = e.mem.alloc(0x40);
        e.mem.set_u32(target + 0xb8, geometry);
        e.mem.set_u32(this + 0x2c, target);
        e.register_double(0x00a7_ee30, |e, a| {
            for k in 0..4 {
                e.mem.set_u32(a[0] + 4 * k, a[2].wrapping_add(k));
            }
            Ret::default()
        });
        e.register_double(0x00a7_f3f0, |e, a| {
            for k in 0..4 {
                let sum = e
                    .mem
                    .u32(a[0] + 4 * k)
                    .wrapping_add(e.mem.u32(a[1] + 4 * k));
                e.mem.set_u32(a[0] + 4 * k, sum);
            }
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn process_clone_passes_the_clone_to_each_interpolator() {
    Diff::new(entry!(
        0x00a3_acb0,
        geom_morpher::process_clone(Ptr<_>, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Word,
    ])
    .setup(|e, case| {
        e.register_double(0x00a6_d0c0, |_, _| Ret::default());
        let count = case.word(0);
        e.register_double(0x008d_3ed0, move |_, _| ret(count));
        e.register_double(VT_OTHER, |_, _| Ret::default());
        let this = e.mem.alloc(0x44);
        let array = items(e, 4);
        for i in 0..4 {
            if (case.word(1) >> i) & 1 == 0 {
                let interpolator = object(e, 8, &[(0x68, VT_OTHER)]);
                e.mem.set_u32(array + 8 * i, interpolator);
            }
        }
        e.mem.set_u32(this + 0x3c, array);
        vec![this, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_data_interpolators_and_weights() {
    Diff::new(entry!(
        0x00a3_ad00,
        geom_morpher::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3]),
        Input::F32,
        Input::Flag,
    ])
    .setup(|e, case| {
        let (base, data_equal, count) = (case.word(0), case.word(1), case.word(2));
        e.register_double(0x00c2_83f0, move |_, _| ret(base));
        e.register_double(0x008d_3ed0, move |_, _| ret(count));
        e.register_double(VT_FN, move |_, _| ret(data_equal));
        e.register_double(VT_OTHER, |_, _| ret(1));
        let this = e.mem.alloc(0x44);
        let other = e.mem.alloc(0x44);
        let data = object(e, 0x18, &[(0x5c, VT_FN)]);
        let other_data = object(e, 0x18, &[(0x5c, VT_FN)]);
        e.mem.set_u32(this + 0x38, data);
        e.mem.set_u32(other + 0x38, other_data);
        let array = items(e, 4);
        let other_array = items(e, 4);
        e.mem.set_u32(this + 0x3c, array);
        e.mem.set_u32(other + 0x3c, other_array);
        for i in 0..4 {
            let interpolator = if (case.word(3) >> i) & 1 == 0 {
                object(e, 8, &[(0x5c, VT_OTHER)])
            } else {
                0
            };
            e.mem.set_u32(array + 8 * i, interpolator);
            e.mem.set_u32(other_array + 8 * i, interpolator);
            let weight = case.f32(4).to_bits();
            e.mem.set_u32(array + 8 * i + 4, weight);
            let other_weight = if case.word(5) != 0 && i == 0 {
                weight ^ 1
            } else {
                weight
            };
            e.mem.set_u32(other_array + 8 * i + 4, other_weight);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn get_interpolator_count_keeps_the_pointer_high_half() {
    Diff::new(entry!(
        0x00a3_adc0,
        geom_morpher::get_interpolator_count(Ptr<_>) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 7, 0xffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x44);
        if case.word(0) != 0 {
            e.map(0x5000_0000, 0x1000);
            e.mem.set_u32(0x5000_0008, case.word(1));
            e.mem.set_u32(this + 0x38, 0x5000_0000);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn get_interpolator_index_finds_the_named_target() {
    Diff::new(entry!(
        0x00a3_add0,
        geom_morpher::get_interpolator_index(Ptr<_>, u32) -> u16
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        e.map(0x0109_6000, 0x1000);
        e.mem.set_u16(0x0109_6320, 0xabcd);
        let count = case.word(1);
        let this = e.mem.alloc(0x44);
        let data = morph_data(e, count, 0);
        e.mem.set_u32(this + 0x38, data);
        let targets = e.mem.u32(data + 0x10);
        for i in 0..count {
            let name = block(e, 4, &[0x6000 + i]);
            e.mem.set_u32(targets + 0x10 * i + 4, name);
        }
        let null_name = block(e, 4, &[0x9999]);
        e.register_double(0x00a4_1590, move |_, a| {
            ret(if a[0] == 0 { null_name } else { a[0] + 4 })
        });
        let match_at = case.word(2);
        e.register_double(0x00aa_1360, move |_, a| {
            ret(u32::from(a[0] != 0x6000 + match_at))
        });
        e.register_double(0x008d_3ed0, move |_, _| ret(count));
        vec![this, if case.word(0) != 0 { 0x1234 } else { 0 }]
    })
    .goes_by_address(&[0x00aa_1360])
    .run()
    .assert_same();
}

#[test]
fn synchronize_pose_interpolator_sets_the_cast_interpolator_pose() {
    Diff::new(entry!(
        0x00a3_ae50,
        geom_morpher::synchronize_pose_interpolator(Ptr<_>, u32, u16)
    ))
    // The float interpolator's pose setter is an animation-family member now; this test doubles
    // it, so it leaves the family off (nothing here calls a typed function).
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register_double(0x0065_3290, |_, a| ret(if a[0] != 0 { 0x8800 } else { 0 }));
        e.register_double(0x00a3_c500, |_, _| Ret::default());
        let this = e.mem.alloc(0x44);
        if case.word(0) != 0 {
            let array = items(e, 8);
            e.mem.set_u32(array + 4, 0x7f80_0001);
            e.mem.set_u32(array + 12, 0x3f80_0000);
            e.mem.set_u32(array + 20, 0x8000_0000);
            e.mem.set_u32(this + 0x3c, array);
        }
        vec![
            this,
            if case.word(1) != 0 { 0x4400 } else { 0 },
            case.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn get_interpolator_index_fx_matches_the_name_handle() {
    Diff::new(entry!(
        0x00a3_aeb0,
        geom_morpher::get_interpolator_index_fx(Ptr<_>, Ptr<_>) -> u16
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.map(0x0109_6000, 0x1000);
        e.mem.set_u16(0x0109_6320, 0xabcd);
        let count = case.word(0);
        let this = e.mem.alloc(0x44);
        let data = morph_data(e, count, 0);
        e.mem.set_u32(this + 0x38, data);
        let targets = e.mem.u32(data + 0x10);
        for i in 0..count {
            let name = block(e, 4, &[0x6000 + i]);
            e.mem.set_u32(targets + 0x10 * i + 4, name);
        }
        let null_name = block(e, 4, &[0x9999]);
        e.register_double(0x00a4_1590, move |_, a| {
            ret(if a[0] == 0 { null_name } else { a[0] + 4 })
        });
        e.register_double(0x008d_3ed0, move |_, _| ret(count));
        let wanted = block(e, 4, &[0x6000 + case.word(1)]);
        vec![this, wanted]
    })
    .run()
    .assert_same();
}

// ---- The controller's life and binary form ----

#[test]
fn destructor_releases_the_data_and_the_items() {
    Diff::new(entry!(0x00a3_af10, geom_morpher::destructor_body(Ptr<_>)))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            interlocked(e);
            e.register_double(VT_FN, |_, _| Ret::default());
            e.register_double(0x00aa_4060, |_, _| Ret::default());
            e.register_double(0x00a6_d290, |_, _| Ret::default());
            let this = object(e, 0x44, &[]);
            if case.word(0) != 0 {
                let data = counted(e, case.word(2), VT_FN);
                e.mem.set_u32(this + 0x38, data);
            }
            let count = case.word(1);
            if count > 0 {
                let array = items(e, count);
                for i in 0..count {
                    let interpolator = counted(e, case.word(2), VT_FN);
                    e.mem.set_u32(array + 8 * i, interpolator);
                }
                e.mem.set_u32(this + 0x3c, array);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn target_is_required_type_walks_the_rtti_chain() {
    Diff::new(entry!(
        0x00a3_afe0,
        geom_morpher::target_is_required_type(Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x44);
        if case.word(0) != 0 {
            let target_rtti = 0x011f_4acc;
            let record = match case.word(1) {
                0 => target_rtti,
                1 => {
                    let record = e.mem.alloc(8);
                    e.mem.set_u32(record + 4, target_rtti);
                    record
                }
                2 => {
                    let record = e.mem.alloc(8);
                    let next = e.mem.alloc(8);
                    e.mem.set_u32(record + 4, next);
                    next
                }
                _ => {
                    let record = e.mem.alloc(8);
                    let next = e.mem.alloc(8);
                    e.mem.set_u32(record + 4, next);
                    e.mem.set_u32(next + 4, target_rtti);
                    record
                }
            };
            let target = object(e, 8, &[(0x08, VT_FN)]);
            e.register_double(VT_FN, move |_, _| ret(record));
            e.mem.set_u32(this + 0x2c, target);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_stream() {
    Diff::new(entry!(
        0x00a3_b150,
        geom_morpher::load_binary(Ptr<_>, Ptr<_>)
    ))
    // NiInterpController::LoadBinary is an animation-family member now; this test doubles it, so it
    // leaves the family off (nothing here calls a typed function).
    .inputs(&[
        Input::Of(&[
            0x0400_0002,
            0x0a00_0102,
            0x0a01_0068,
            0x1401_0003,
            0x1402_0007,
        ]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .setup(|e, case| {
        interlocked(e);
        e.map(0, 0x1000);
        let version = case.word(0);
        let always = case.word(1);
        let count = case.word(2);
        let allocation = case.word(3);
        let mut words = Vec::new();
        if version >= 0x0a00_0102 {
            words.push(0x0f0f);
        }
        if version >= 0x0400_0002 {
            words.push(always);
        }
        if version >= 0x1401_0003 {
            words.push(count);
            for i in 0..count {
                words.push(0x3f00_0000 + i);
            }
        }
        let words = std::rc::Rc::new(words);
        let position = std::rc::Rc::new(std::cell::Cell::new(0usize));
        let stream = e.mem.alloc(0x5c4);
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 0x24c, input);
        e.mem.set_u32(stream + 0xd8, version);
        e.mem.set_u16(stream + 0x286, 0x0fe0);
        let read = 0x00ee_0c00;
        e.mem.set_u32(input + 8, read);
        let p = position.clone();
        e.register_double(read, move |e, a| {
            let index = p.get();
            p.set(index + 1);
            let word = words.get(index).copied().unwrap_or(0xdead_beef);
            let bytes = word.to_le_bytes();
            for (b, byte) in bytes.iter().enumerate().take(a[2].min(4) as usize) {
                e.mem.set_u8(a[1] + b as u32, *byte);
            }
            ret(a[2])
        });
        e.register_double(0x00a2_f910, |_, _| Ret::default());
        e.register_double(0x00a6_45b0, |_, _| Ret::default());
        e.register_double(0x00a6_4670, |_, _| Ret::default());
        let interpolator = counted(e, 0, VT_FN);
        e.register_double(0x00a6_4620, move |_, _| ret(interpolator));
        e.register_double(0x00aa_3e40, move |e, a| {
            (if allocation != 0 {
                e.mem.alloc(a[1])
            } else {
                0
            })
            .into_ret()
        });
        e.register_double(0x0040_1050, |_, _| Ret::default());
        e.register_double(VT_FN, |_, _| Ret::default());
        let this = object(e, 0x44, &[]);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_writes_the_flags_data_and_items() {
    Diff::new(entry!(
        0x00a3_b350,
        geom_morpher::save_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register_double(0x00c2_7120, |_, _| Ret::default());
        let stream = e.mem.alloc(0x260);
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 0x250, output);
        let write = 0x00ee_1e00;
        e.mem.set_u32(output + 0xc, write);
        e.register_double(write, |_, a| ret(a[2]));
        let vtable = vtable(e, &[(0x30, VT_FN)]);
        e.register_double(VT_FN, |_, _| Ret::default());
        e.mem.set_u32(stream, vtable);
        let this = e.mem.alloc(0x44);
        e.mem.set_u16(this + 0x34, 0x0102);
        e.mem.set_u8(this + 0x42, 1);
        if case.word(0) != 0 {
            let data = morph_data(e, case.word(1), 0);
            e.mem.set_u32(this + 0x38, data);
        }
        let array = items(e, 4);
        for i in 0..4 {
            e.mem.set_u32(array + 8 * i, 0x5100 + i);
            e.mem.set_f32(array + 8 * i + 4, i as f32 + 0.5);
        }
        e.mem.set_u32(this + 0x3c, array);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn rebuild_items_rebuilds_the_item_array() {
    Diff::new(entry!(0x00a3_b460, geom_morpher::rebuild_items(Ptr<_>)))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case| {
            interlocked(e);
            e.register_double(VT_FN, |_, _| Ret::default());
            e.register_double(0x00aa_4060, |_, _| Ret::default());
            let this = e.mem.alloc(0x44);
            let data = morph_data(e, case.word(1), 0);
            e.mem.set_u32(this + 0x38, data);
            if case.word(0) != 0 {
                let array = items(e, 2);
                for i in 0..2 {
                    let interpolator = counted(e, 1, VT_FN);
                    e.mem.set_u32(array + 8 * i, interpolator);
                }
                e.mem.set_u32(this + 0x3c, array);
            }
            let allocation = case.word(2);
            e.register_double(0x00aa_3e40, move |e, a| {
                (if allocation != 0 {
                    e.mem.alloc(a[1])
                } else {
                    0
                })
                .into_ret()
            });
            e.register_double(0x0040_1050, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn scalar_deleting_destructor_deletes_on_bit_0() {
    Diff::new(entry!(
        0x00a3_b530,
        geom_morpher::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 0xfffe])])
    .setup(|e, case| {
        e.register_double(0x00a6_d290, |_, _| Ret::default());
        e.register_double(0x00aa_1460, |_, _| Ret::default());
        vec![e.mem.alloc(0x44), case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn create_object_constructs_a_controller() {
    Diff::new(entry!(0x00a3_b550, geom_morpher::create_object() -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let success = case.word(0);
            e.register_double(0x00aa_13e0, move |e, a| {
                (if success != 0 { e.mem.alloc(a[0]) } else { 0 }).into_ret()
            });
            e.register_double(0x00a2_f8c0, |e, a| {
                e.mem.set_u32(a[0] + 4, 0x1234);
                e.mem.set_u32(a[0] + 0x30, 0x5678);
                Ret::default()
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn link_object_links_the_data_weights_and_interpolators() {
    Diff::new(entry!(
        0x00a3_b5a0,
        geom_morpher::link_object(Ptr<_>, Ptr<_>)
    ))
    // NiInterpController::LinkObject is an animation-family member now; this test doubles it, so it
    // leaves the family off (nothing here calls a typed function).
    .inputs(&[
        Input::Of(&[
            0x0400_000c,
            0x0401_000d,
            0x0a00_0102,
            0x0a01_0068,
            0x1401_0003,
        ]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        interlocked(e);
        let version = case.word(0);
        let count = case.word(2);
        e.register_double(0x00c9_a6b0, |_, _| Ret::default());
        e.register_double(VT_FN, |_, _| Ret::default());
        e.register_double(VT_OTHER, |_, _| Ret::default());
        let this = object(e, 0x44, &[(0xc8, VT_FN), (0xe0, VT_OTHER)]);
        e.mem.set_f32(this + 0x14, 1.0);
        e.mem.set_f32(this + 0x18, 2.0);
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 0xd8, version);
        let data = if case.word(1) != 0 {
            morph_data(e, count, 3)
        } else {
            0
        };
        e.register_double(0x00a6_3430, move |_, _| ret(data));
        if version < 0x1401_0003 {
            e.register_double(0x008d_3ed0, move |_, _| {
                ret(if data != 0 { count } else { 0 })
            });
            e.register_double(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register_double(0x0040_1050, |_, _| Ret::default());
        }
        e.register_double(0x00cc_0760, |_, _| ret(0x4400));
        e.register_double(0x00a6_3460, move |_, _| ret(count));
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_lists_each_target_with_its_value() {
    Diff::new(entry!(
        0x00a3_b700,
        geom_morpher::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x1000);
        let class_text = block(e, 4, &[0x0155_0000]);
        e.mem.set_u32(0x011f_3728, class_text);
        let target_name = block(e, 4, &[0x0188_0000]);
        e.register_double(0x00a4_1590, move |_, _| ret(target_name));
        e.register_double(0x00a7_d330, |_, a| ret(a[0] + 0x10));
        e.register_double(0x00a7_d510, |_, a| ret(a[0] + a[1]));
        let strings = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(strings + 4, data);
        e.mem.set_u16(strings + 8, 2);
        e.mem.set_u16(strings + 0xa, 2);
        e.mem.set_u16(strings + 0xc, 2);
        e.mem.set_u16(strings + 0xe, 1);
        e.register_double(0x0096_ad30, |e, a| {
            let old = e.mem.u32(a[0] + 4);
            let size = u32::from(e.mem.u16(a[0] + 0xa));
            let grown = e.mem.alloc(4 * a[1]);
            for i in 0..size {
                let word = e.mem.u32(old + 4 * i);
                e.mem.set_u32(grown + 4 * i, word);
            }
            e.mem.set_u32(a[0] + 4, grown);
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register_double(0x0096_ae90, |e, a| {
            let data = e.mem.u32(a[0] + 4);
            e.mem.set_u32(data + 4 * a[1], a[2]);
            Ret::default()
        });
        e.register_double(0x00ec_623a, |e, a| {
            e.mem.set_cstr(a[0], b"ab");
            Ret::default()
        });
        e.register_double(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0].max(0x10))));
        e.register_double(0x00ec_65a6, |e, a| {
            let text = e.mem.cstr(a[2]);
            for (i, b) in text.iter().enumerate() {
                e.mem.set_u8(a[0] + i as u32, *b);
            }
            e.mem.set_u8(a[0] + text.len() as u32, 0);
            Ret::default()
        });
        let count = case.word(0);
        let this = object(e, 0x44, &[(0xc4, VT_THIRD)]);
        let data = morph_data(e, count, 0);
        e.mem.set_u32(this + 0x38, data);
        let mut interpolators = vec![];
        for i in 0..count {
            let kind = (case.word(1) + i) % 3;
            let target = VT_FN + 0x10 * i;
            let record = e.mem.alloc(8);
            let interpolator = match kind {
                0 => {
                    e.mem.set_u32(record + 4, 0x011f_3e58);
                    let o = object(e, 0x40, &[(0x08, target)]);
                    e.mem.set_f32(o + 0x30, f32::from_bits(0x3f00_0000 + i));
                    o
                }
                1 => {
                    e.mem.set_u32(record + 4, 0x011f_3738);
                    let o = object(e, 0x40, &[(0x08, target)]);
                    e.mem.set_f32(o + 0xc, f32::from_bits(0x7f80_0001 + i));
                    o
                }
                _ => 0,
            };
            e.register_double(target, move |_, _| ret(record));
            interpolators.push(interpolator);
        }
        e.register_double(VT_THIRD, move |_, a| {
            ret(interpolators.get(a[1] as usize).copied().unwrap_or(0))
        });
        vec![this, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn set_morph_data_sets_the_data_and_notifies_on_request() {
    Diff::new(entry!(
        0x00a3_ba10,
        geom_morpher::set_morph_data(Ptr<_>, u32, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        interlocked(e);
        e.register_double(VT_FN, |_, _| Ret::default());
        e.register_double(0x00aa_4060, |_, _| Ret::default());
        let this = object(e, 0x44, &[(0xec, VT_FN)]);
        let data = morph_data(e, 2, 3);
        e.mem.set_u32(data + 4, 1);
        let allocation = case.word(2);
        e.register_double(0x00aa_3e40, move |e, a| {
            (if allocation != 0 {
                e.mem.alloc(a[1])
            } else {
                0
            })
            .into_ret()
        });
        e.register_double(0x0040_1050, |_, _| Ret::default());
        vec![this, if case.word(0) != 0 { data } else { 0 }, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_members_copies_flags_data_and_cloned_interpolators() {
    Diff::new(entry!(
        0x00a3_ba70,
        geom_morpher::copy_members(Ptr<_>, Ptr<_>, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Word,
    ])
    .setup(|e, case| {
        interlocked(e);
        e.map(0x011f_3000, 0x1000);
        e.mem.set_u8(0x011f_3724, u8::from(case.word(2) != 0));
        e.register_double(0x00a2_f8a0, |_, _| Ret::default());
        e.register_double(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register_double(0x0040_1050, |_, _| Ret::default());
        let count = if case.word(0) != 0 { case.word(3) } else { 0 };
        e.register_double(0x008d_3ed0, move |_, _| ret(count));
        e.register_double(0x00a5_d3f0, |e, _| {
            let clone = object(e, 8, &[(4, VT_FN)]);
            e.mem.set_u32(clone + 4, 0);
            ret(clone)
        });
        e.register_double(VT_FN, |_, _| Ret::default());
        e.register_double(VT_OTHER, |_, _| Ret::default());
        let source = object(e, 0x44, &[]);
        let destination = object(e, 0x44, &[(0xec, VT_OTHER)]);
        if case.word(1) != 0 {
            e.mem.set_u32(destination + 0x2c, 0x7000);
        }
        if case.word(0) != 0 {
            let data = morph_data(e, count.max(1), 3);
            e.mem.set_u32(source + 0x38, data);
            let array = items(e, count.max(1));
            for i in 0..count.max(1) {
                if (case.word(4) >> i) & 1 == 0 {
                    let interpolator = object(e, 8, &[(4, VT_FN)]);
                    e.mem.set_u32(array + 8 * i, interpolator);
                }
                e.mem.set_u32(array + 8 * i + 4, 0x3f00_0000 + i);
            }
            e.mem.set_u32(source + 0x3c, array);
        }
        e.mem.set_u16(source + 0x34, 0x0c);
        vec![source, destination, case.word(5)]
    })
    .run()
    .assert_same();
}

#[test]
fn create_clone_copies_the_members() {
    Diff::new(entry!(
        0x00a3_bb80,
        geom_morpher::create_clone(Ptr<_>, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        interlocked(e);
        e.map(0, 0x1000);
        e.map(0x011f_3000, 0x1000);
        e.mem.set_u8(0x011f_3724, 0);
        let success = case.word(0);
        e.register_double(0x00aa_13e0, move |e, a| {
            (if success != 0 { e.mem.alloc(a[0]) } else { 0 }).into_ret()
        });
        e.register_double(0x00a2_f8c0, |_, _| Ret::default());
        e.register_double(0x00a2_f8a0, |_, _| Ret::default());
        e.register_double(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register_double(0x0040_1050, |_, _| Ret::default());
        e.register_double(0x008d_3ed0, |_, _| ret(2));
        e.register_double(0x00a5_d3f0, |e, _| {
            let clone = object(e, 8, &[(4, VT_FN)]);
            e.mem.set_u32(clone + 4, 0);
            ret(clone)
        });
        e.register_double(VT_FN, |_, _| Ret::default());
        let this = object(e, 0x44, &[]);
        let data = morph_data(e, 2, 3);
        e.mem.set_u32(this + 0x38, data);
        let array = items(e, 2);
        for i in 0..2 {
            let interpolator = object(e, 8, &[(4, VT_FN)]);
            e.mem.set_u32(array + 8 * i, interpolator);
            e.mem.set_f32(array + 8 * i + 4, i as f32 + 0.25);
        }
        e.mem.set_u32(this + 0x3c, array);
        vec![this, 0x9000]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}
