//! Differential tests for the multi-target transform controller.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{multi_target_transform, ANIMATION};

const INVALID_INDEX: u32 = 0x0109_6320;
const TIME_CONTROLLER_IS_EQUAL: u32 = 0x00c2_83f0;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_PROCESS_CLONE: u32 = 0x00a6_d0c0;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a2_f8a0;
const TIME_CONTROLLER_SAVE_BINARY: u32 = 0x00c2_7120;
const INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a2_f8c0;
const INTERP_CONTROLLER_RESET_TIME_EXTREMA: u32 = 0x00a2_f8f0;
const INTERP_CONTROLLER_LOAD_BINARY: u32 = 0x00a2_f910;
const INTERP_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a2_f980;
const BLEND_INTERPOLATOR_COPY_MEMBERS: u32 = 0x00a4_0aa0;
const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
const TRANSFORM_INTERPOLATOR_CONSTRUCT: u32 = 0x00a3_fae0;
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_OV6: u32 = 0x00a7_d490;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;

/// A controller (0x40 bytes) with `count` blend interpolators whose vtable word is `vtable`, and
/// a zeroed target table. Answers the controller and its first interpolator.
fn controller(e: &mut Engine, count: u16, vtable: u32) -> (u32, u32) {
    let this = e.mem.alloc(0x40);
    let block = e.mem.alloc(4 + 0x30 * u32::from(count));
    e.mem.set_u32(block, u32::from(count));
    for i in 0..u32::from(count) {
        e.mem.set_u32(block + 4 + 0x30 * i, vtable);
    }
    let table = e.mem.alloc(4 * u32::from(count) + 4);
    e.mem.set_u32(this + 0x34, block + 4);
    e.mem.set_u32(this + 0x38, table);
    e.mem.set_u16(this + 0x3c, count);
    (this, block + 4)
}

/// A controller with `targets` in its target table and a matching count.
fn target_controller(e: &mut Engine, targets: &[u32]) -> u32 {
    let this = e.mem.alloc(0x40);
    let table = e.mem.alloc(4 * targets.len() as u32 + 4);
    for (index, target) in targets.iter().enumerate() {
        e.mem.set_u32(table + 4 * index as u32, *target);
    }
    e.mem.set_u32(this + 0x38, table);
    e.mem.set_u16(this + 0x3c, targets.len() as u16);
    this
}

/// A zero-terminated string in fresh memory.
fn text(e: &mut Engine, value: &str) -> u32 {
    let at = e.mem.alloc(8);
    for (i, byte) in value.bytes().enumerate() {
        e.mem.set_u8(at + i as u32, byte);
    }
    at
}

/// The doubles the array set-up calls: the array and table allocators, the vector constructor
/// iterator, the reference count and `memset` (`allocate` false: the array allocation fails).
fn array_doubles(e: &mut Engine, allocate: bool) {
    if allocate {
        e.register(0x00aa_1420, |e, a| e.mem.alloc(a[0]).into_ret());
    } else {
        e.register(0x00aa_1420, |_, _| Ret::default());
    }
    e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(0x0040_1050, |_, _| Ret::default());
    e.register(0x00fd_f1c0, |_, _| 1u32.into_ret());
    e.register(0x00ec_61c0, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        a[0].into_ret()
    });
}

#[test]
fn interpolator_count_is_the_word_at_0x3c() {
    Diff::new(entry!(
        0x00a2_fa20,
        multi_target_transform::get_interpolator_count(Ptr) -> u16
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 3, 0xffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 0x3c, case.word(0) as u16);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn interpolator_is_the_array_entry() {
    Diff::new(entry!(
        0x00a2_fa30,
        multi_target_transform::get_interpolator(Ptr, u16) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x200);
        e.mem.set_u32(this + 0x34, array);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn create_blend_interpolator_is_the_array_entry() {
    Diff::new(entry!(
        0x00a2_fa50,
        multi_target_transform::create_blend_interpolator(Ptr, u16, u32, u32, u32, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x200);
        e.mem.set_u32(this + 0x34, array);
        vec![this, case.word(0), 1, 2, 3, 4]
    })
    .run()
    .assert_same();
}

#[test]
fn guarantee_time_range_visits_every_interpolator() {
    Diff::new(entry!(
        0x00a2_fa70,
        multi_target_transform::guarantee_time_range(Ptr, f32, f32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::F32, Input::F32])
    .setup(|e, case| {
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(vtable + 0xc4, 0x0300_1000);
        e.register(0x0300_1000, |_, _| Ret::default());
        let (this, _) = controller(e, case.word(0) as u16, vtable);
        vec![this, case.f32(1).to_bits(), case.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_the_counts_and_the_targets() {
    Diff::new(entry!(
        0x00a2_fae0,
        multi_target_transform::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,              // the time-controller comparison
        Input::Of(&[0, 1, 2]),    // our count
        Input::Of(&[0, 1, 2]),    // their count
        Input::Of(&[0, 1, 2, 3]), // our null targets
        Input::Of(&[0, 1, 2, 3]), // their null targets
        Input::Flag,              // the target comparison
    ])
    .setup(|e, case| {
        let parent = case.word(0) != 0;
        e.register_double(TIME_CONTROLLER_IS_EQUAL, move |_, _| parent.into_ret());
        let answer = case.word(5) != 0;
        e.register_double(0x0300_1000, move |_, _| answer.into_ret());
        let vtable = e.mem.alloc(0x60);
        e.mem.set_u32(vtable + 0x5c, 0x0300_1000);
        let make = |e: &mut Engine, count: u32, nulls: u32| -> Vec<u32> {
            (0..count)
                .map(|i| {
                    if (nulls >> i) & 1 != 0 {
                        0
                    } else {
                        let target = e.mem.alloc(0x40);
                        e.mem.set_u32(target, vtable);
                        target
                    }
                })
                .collect()
        };
        let ours = make(e, case.word(1), case.word(3));
        let theirs = make(e, case.word(2), case.word(4));
        let this = target_controller(e, &ours);
        let other = target_controller(e, &theirs);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_deletes_the_array_and_frees_the_table() {
    Diff::new(entry!(0x00a2_fb70, multi_target_transform::destructor(Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.register(0x00aa_4060, |_, _| Ret::default());
            e.register(0x00aa_10f0, |_, _| Ret::default());
            e.register(TIME_CONTROLLER_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x40);
            match case.word(0) {
                0 => {}
                1 => {
                    let block = e.mem.alloc(4);
                    e.mem.set_u32(this + 0x34, block + 4);
                }
                _ => {
                    let block = e.mem.alloc(4 + 0x30 * 2);
                    e.mem.set_u32(block, 2);
                    let vtable = e.mem.alloc(4);
                    e.mem.set_u32(vtable, 0x0300_0000);
                    e.mem.set_u32(block + 4, vtable);
                    e.mem.set_u32(this + 0x34, block + 4);
                    e.register(0x0300_0000, |_, _| Ret::default());
                }
            }
            let table = e.mem.alloc(8);
            e.mem.set_u32(this + 0x38, table);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn interpolator_id_is_the_targets_name() {
    Diff::new(entry!(
        0x00a2_fd40,
        multi_target_transform::get_interpolator_id(Ptr, u16) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        let table = e.mem.alloc(16);
        e.mem.set_u32(this + 0x38, table);
        for i in 0..3u32 {
            let target = e.mem.alloc(0x10);
            e.mem.set_u32(target + 8, 0x100 + i);
            e.mem.set_u32(table + 4 * i, target);
        }
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn interpolator_index_matches_the_target_name() {
    Diff::new(entry!(
        0x00a2_fd60,
        multi_target_transform::get_interpolator_index(Ptr, Ptr) -> u16
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.map(INVALID_INDEX, 2);
        e.mem.set_u16(INVALID_INDEX, 0xabcd);
        let count = case.word(0);
        let this = e.mem.alloc(0x40);
        let table = e.mem.alloc(4 * count.max(1));
        e.mem.set_u32(this + 0x38, table);
        e.mem.set_u16(this + 0x3c, count as u16);
        for i in 1..count {
            let target = e.mem.alloc(0x10);
            let name = text(e, if i % 2 == 0 { "abd" } else { "abe" });
            e.mem.set_u32(target + 8, name);
            e.mem.set_u32(table + 4 * i, target);
        }
        let name = match case.word(1) {
            0 => 0,
            1 => text(e, "abc"),
            2 => text(e, "abd"),
            _ => text(e, "abe"),
        };
        vec![this, name]
    })
    .run()
    .assert_same();
}

#[test]
fn reset_time_extrema_widens_the_range_and_runs_the_base_when_empty() {
    Diff::new(entry!(
        0x00a2_fde0,
        multi_target_transform::reset_time_extrema(Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 0x20]), // the flags byte
        Input::Of(&[0, 1, 2]), // the interpolator count
        Input::Of(&[0, 1, 2]), // the range an interpolator answers
        Input::Flag,           // the range starts empty
    ])
    .setup(|e, case| {
        e.map(0x0109_643c, 4);
        e.set_global(0x0109_643c, f32::MAX);
        e.map(0x0101_5f5c, 4);
        e.set_global(0x0101_5f5c, -f32::MAX);
        e.map(0x0102_31b0, 8);
        e.set_global(0x0102_31b0, f64::from(f32::MAX));
        e.map(0x0102_41b0, 8);
        e.set_global(0x0102_41b0, -f64::from(f32::MAX));
        let mode = case.word(2);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(vtable + 0xc0, 0x0300_1000);
        e.register_double(0x0300_1000, move |e, a| {
            let (low, high) = match mode {
                0 => (2.0f32, 5.0),
                1 => (-1.0, 1.0),
                _ => (f32::MAX, -f32::MAX),
            };
            e.mem.set_u32(a[1], low.to_bits());
            e.mem.set_u32(a[2], high.to_bits());
            Ret::default()
        });
        e.register(INTERP_CONTROLLER_RESET_TIME_EXTREMA, |_, _| Ret::default());
        let count = case.word(1);
        let this = e.mem.alloc(0x40);
        e.mem.set_u8(this + 8, case.word(0) as u8);
        let (low, high) = if case.word(3) == 0 {
            (100.0f32, -100.0)
        } else {
            (f32::MAX, -f32::MAX)
        };
        e.mem.set_f32(this + 0x14, low);
        e.mem.set_f32(this + 0x18, high);
        let block = e.mem.alloc(4 + 0x30 * count);
        e.mem.set_u32(block, count);
        for i in 0..count {
            e.mem.set_u32(block + 4 + 0x30 * i, vtable);
        }
        e.mem.set_u32(this + 0x34, block + 4);
        e.mem.set_u16(this + 0x3c, count as u16);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn array_set_up_builds_the_interpolators_and_targets() {
    Diff::new(entry!(
        0x00a2_feb0,
        multi_target_transform::create_arrays(Ptr, u16)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, case| {
        array_doubles(e, case.word(1) == 0);
        let this = e.mem.alloc(0x40);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1420])
    .run()
    .assert_same();
}

#[test]
fn vector_deleting_destructor_destroys_arrays_back_to_front() {
    Diff::new(entry!(
        0x00a2_ff70,
        multi_target_transform::blend_vector_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a3_7170])
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let count = case.word(1);
        let block = e.mem.alloc(4 + 0x30 * count);
        e.mem.set_u32(block, count);
        e.register(0x00a3_7170, |_, _| Ret::default());
        crate::gamebryo_heap(e);
        vec![block + 4, case.word(0)]
    })
    .family(&engine_typed::crt::CRT)
    .run()
    .assert_same();
}

#[test]
fn create_pose_interpolator_builds_the_transform_from_the_target() {
    Diff::new(entry!(
        0x00a2_ffe0,
        multi_target_transform::create_pose_interpolator(Ptr, u16) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case| {
        e.register(QUATERNION_FROM_ROTATION, |e, a| {
            for (word, value) in [0x3f80_0000u32, 0x11, 0x22, 0x33].iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * word as u32, *value);
            }
            Ret::default()
        });
        if case.word(1) == 0 {
            e.register(0x00aa_13e0, |_, _| Ret::default());
        } else {
            e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        }
        e.register(TRANSFORM_INTERPOLATOR_CONSTRUCT, |_, a| a[0].into_ret());
        let target = e.mem.alloc(0x70);
        for word in 0..3u32 {
            e.mem.set_u32(target + 0x58 + 4 * word, 0xa0 + word);
        }
        e.mem.set_u32(target + 0x64, 0x7f80_0001);
        let spare = e.mem.alloc(0x10);
        let this = e.mem.alloc(0x40);
        let table = e.mem.alloc(12);
        e.mem.set_u32(table, spare);
        e.mem.set_u32(table + 4, target);
        e.mem.set_u32(this + 0x38, table);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn member_copy_copies_the_base_then_each_interpolator() {
    Diff::new(entry!(
        0x00a3_0070,
        multi_target_transform::copy_members(Ptr, Ptr, Ptr)
    ))
    .translation_calls_plainly(&[0x00a2_feb0])
    .goes_by_address(&[0x00a2_feb0, 0x00a4_0aa0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        array_doubles(e, true);
        e.register(TIME_CONTROLLER_COPY_MEMBERS, |_, _| Ret::default());
        e.register(BLEND_INTERPOLATOR_COPY_MEMBERS, |_, _| Ret::default());
        let vtable = e.mem.alloc(0x100);
        let (this, _) = controller(e, case.word(0) as u16, vtable);
        let destination = e.mem.alloc(0x40);
        vec![this, destination, 0x7777]
    })
    .run()
    .assert_same();
}

#[test]
fn process_clone_stores_the_clones_of_the_targets() {
    Diff::new(entry!(
        0x00a3_00d0,
        multi_target_transform::process_clone(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(vtable + 0x68, 0x0300_1000);
        e.register(0x0300_1000, |_, _| Ret::default());
        e.register(TIME_CONTROLLER_PROCESS_CLONE, |_, _| Ret::default());
        let (this, _) = controller(e, 3, vtable);
        let table = e.mem.u32(this + 0x38);
        let found_target = e.mem.alloc(0x10);
        let missing_target = e.mem.alloc(0x10);
        let present = case.word(0);
        e.mem
            .set_u32(table, if present & 1 != 0 { found_target } else { 0 });
        e.mem
            .set_u32(table + 4, if present & 2 != 0 { missing_target } else { 0 });
        let clone = e.mem.alloc(0x40);
        let clone_table = e.mem.alloc(12);
        e.mem.set_u32(clone + 0x38, clone_table);
        for i in 0..3 {
            e.mem.set_u32(clone_table + 4 * i, 0xdead_0000);
        }
        let controller_addr = this;
        let clone_addr = clone;
        e.register_double(CLONE_MAP_GET_AT, move |e, a| {
            if a[1] == controller_addr {
                e.mem.set_u32(a[2], clone_addr);
                true.into_ret()
            } else if a[1] == found_target {
                e.mem.set_u32(a[2], 0xc1);
                true.into_ret()
            } else {
                false.into_ret()
            }
        });
        let process = e.mem.alloc(8);
        e.mem.set_u32(process, 0x7777);
        vec![this, process]
    })
    .run()
    .assert_same();
}

#[test]
fn rebuild_replaces_the_interpolators_and_clears_the_targets() {
    Diff::new(entry!(
        0x00a3_0160,
        multi_target_transform::rebuild_interpolators(Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        array_doubles(e, true);
        e.register(0x00aa_4060, |_, _| Ret::default());
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(vtable, 0x0300_0000);
        e.register(0x0300_0000, |_, _| Ret::default());
        let (this, _) = controller(e, case.word(0) as u16, vtable);
        if case.word(1) != 0 {
            let block = e.mem.u32(this + 0x34) - 4;
            e.mem.set_u32(block, 0);
        }
        vec![this]
    })
    .goes_by_address(&[0x00aa_1420])
    .run()
    .assert_same();
}

#[test]
fn interpolator_index_fx_matches_the_target_handle() {
    Diff::new(entry!(
        0x00a3_0240,
        multi_target_transform::get_interpolator_index_fx(Ptr, Ptr) -> u16
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.map(INVALID_INDEX, 2);
        e.mem.set_u16(INVALID_INDEX, 0xabcd);
        let count = case.word(0);
        let this = e.mem.alloc(0x40);
        let table = e.mem.alloc(4 * count.max(1));
        e.mem.set_u32(this + 0x38, table);
        e.mem.set_u16(this + 0x3c, count as u16);
        for i in 1..count {
            let target = e.mem.alloc(0x10);
            e.mem.set_u32(target + 8, i);
            e.mem.set_u32(table + 4 * i, target);
        }
        let id = e.mem.alloc(4);
        e.mem.set_u32(id, case.word(1));
        vec![this, id]
    })
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_deletes_only_with_bit_0() {
    Diff::new(entry!(
        0x00a3_0280,
        multi_target_transform::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a2_fb70])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(TIME_CONTROLLER_DESTRUCT, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn target_is_required_type_walks_the_class_chain() {
    Diff::new(entry!(
        0x00a3_02a0,
        multi_target_transform::target_is_required_type(Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 8, 0x0300_1000);
        let chain = e.mem.alloc(0x20);
        e.mem.set_u32(chain, 0);
        e.mem.set_u32(chain + 4, 0x011f_4280);
        let other = e.mem.alloc(0x20);
        e.mem.set_u32(other, 0);
        e.mem.set_u32(other + 4, 0);
        let answer = match case.word(0) {
            0 => 0,
            1 => chain,
            2 => other,
            _ => 0x011f_4280,
        };
        e.register_double(0x0300_1000, move |_, _| answer.into_ret());
        let this = e.mem.alloc(0x40);
        if case.word(0) != 0 {
            let target = e.mem.alloc(0x10);
            e.mem.set_u32(target, vtable);
            e.mem.set_u32(this + 0x2c, target);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn create_clone_makes_an_empty_controller_and_copies_into_it() {
    Diff::new(entry!(
        0x00a3_02d0,
        multi_target_transform::create_clone(Ptr, Ptr) -> Ptr
    ))
    .translation_calls_plainly(&[0x00a3_0070])
    .goes_by_address(&[0x00a3_0070, 0x00a2_feb0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        array_doubles(e, true);
        if case.word(0) == 0 {
            e.register(0x00aa_13e0, |_, _| Ret::default());
            e.mem.map(0, 0x1000);
        } else {
            e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        }
        e.register(INTERP_CONTROLLER_CONSTRUCT, |_, _| Ret::default());
        e.register(TIME_CONTROLLER_COPY_MEMBERS, |_, _| Ret::default());
        e.register(BLEND_INTERPOLATOR_COPY_MEMBERS, |_, _| Ret::default());
        let vtable = e.mem.alloc(0x100);
        let (this, _) = controller(e, 2, vtable);
        vec![this, 0x7777]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_count_and_resolves_the_links() {
    const READ: u32 = 0x0300_2000;
    Diff::new(entry!(
        0x00a3_03d0,
        multi_target_transform::load_binary(Ptr, Ptr)
    ))
    .translation_calls_plainly(&[0x00a2_feb0])
    .goes_by_address(&[0x00a2_feb0])
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        array_doubles(e, true);
        e.register(INTERP_CONTROLLER_LOAD_BINARY, |_, _| Ret::default());
        let count = case.word(0);
        let done = case.word(1);
        e.register_double(READ, move |e, a| {
            e.mem.set_u16(a[1], count as u16);
            done.into_ret()
        });
        let next = std::rc::Rc::new(std::cell::RefCell::new(0x100u32));
        let counter = next.clone();
        e.register_double(STREAM_RESOLVE_LINK_ID, move |_, _| {
            *counter.borrow_mut() += 1;
            (*counter.borrow()).into_ret()
        });
        let stream = e.mem.alloc(0x260);
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(input + 4, 10);
        e.mem.set_u32(input + 8, READ);
        e.mem.set_u32(stream + 0x24c, input);
        let this = e.mem.alloc(0x40);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_writes_the_count_then_each_target_link() {
    const WRITE: u32 = 0x0300_2000;
    Diff::new(entry!(
        0x00a3_0440,
        multi_target_transform::save_binary(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        e.register(TIME_CONTROLLER_SAVE_BINARY, |_, _| Ret::default());
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(vtable + 0x30, 0x0300_1000);
        e.register(0x0300_1000, |_, _| Ret::default());
        e.register_double(WRITE, |e, a| {
            assert_eq!(e.mem.u32(a[3]), 2);
            2u32.into_ret()
        });
        let stream = e.mem.alloc(0x260);
        e.mem.set_u32(stream, vtable);
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(output + 4, 100);
        e.mem.set_u32(output + 0xc, WRITE);
        e.mem.set_u32(stream + 0x250, output);
        let count = case.word(0);
        let targets: Vec<u32> = (0..count).map(|i| 0x4000 + i).collect();
        let this = target_controller(e, &targets);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_appends_the_class_name_and_the_count() {
    const NAME: u32 = 0x5151;
    Diff::new(entry!(
        0x00a3_04b0,
        multi_target_transform::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.map(0x011f_36bc, 4);
        e.mem.set_u32(0x011f_36bc, NAME);
        e.register(INTERP_CONTROLLER_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(GET_VIEWER_STRING, |_, _| 0x1111u32.into_ret());
        e.register(GET_VIEWER_STRING_OV6, |_, _| 0x2222u32.into_ret());
        e.register(VIEWER_STRINGS_GROW, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register_double(VIEWER_STRINGS_SET_AT, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 0x3c, case.word(0) as u16);
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, case.word(1) as u16);
        e.mem.set_u16(strings + 0xa, case.word(1) as u16);
        e.mem.set_u16(strings + 0xe, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
