//! Differential tests for `NiTextureTransformController` and `NiTextureTransform` in
//! `engine_typed::animation::texture_transform`: each typed function against its translation.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{texture_transform, ANIMATION};

/// A return word.
fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The typed functions of this file that the ones under test reach: their entries join the family
/// with the file, so until then their direct calls go by address, and the translations call them
/// plainly. `construct` is not listed under itself, where it is the entry.
const SETTERS_AND_MAP: &[u32] = &[0x00a4_6220, 0x00a4_6270, 0x00a4_62b0, 0x00a4_6420];
const INTERNAL_MAP: &[u32] = &[0x00a4_6420];
const CONSTRUCT: &[u32] = &[0x00a4_6740];

#[test]
fn set_target_forgets_the_map_for_a_new_target() {
    // The target argument, the controller's current target and its map.
    Diff::new(entry!(
        0x00a4_61a0,
        texture_transform::set_target(Ptr<_>, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 0x1000, 0x2000]),
        Input::Of(&[0x1000, 0x2000]),
        Input::Of(&[0, 0x3000]),
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + 0x2c, case.word(1));
        e.mem.set_u32(this + 0x3c, case.word(2));
        e.register(0x00a6_d450, |_, a| ret(a[1]));
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_the_map_settings() {
    // The base's answer, then the other object's last index, shader flag, map index and member
    // (this object's are fixed at 1).
    Diff::new(entry!(
        0x00a4_61e0,
        texture_transform::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    // The base `IsEqual` is a family member now: without the family its typed call goes by
    // address, to the translation the double below stands beside.
    .goes_by_address(&[0x00a5_7c10])
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        let base = case.word(0) != 0;
        e.register_double(0x00a3_9030, move |_, _| ret(u32::from(base)));
        let this = e.mem.alloc(0x50);
        let other = e.mem.alloc(0x50);
        for offset in [0x38, 0x44, 0x48] {
            e.mem.set_u32(this + offset, 1);
        }
        e.mem.set_u8(this + 0x40, 1);
        e.mem.set_u32(other + 0x38, case.word(1));
        e.mem.set_u8(other + 0x40, case.word(2) as u8);
        e.mem.set_u32(other + 0x44, case.word(3));
        e.mem.set_u32(other + 0x48, case.word(4));
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn set_translate_marks_the_matrix_dirty_on_a_change() {
    // The point's two floats, the transform's two, and its dirty flag.
    Diff::new(entry!(
        0x00a4_6220,
        texture_transform::set_translate(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32, Input::Flag])
    .setup(|e, case| {
        let transform = e.mem.alloc(0x48);
        e.mem.set_u32(transform, case.f32(2).to_bits());
        e.mem.set_u32(transform + 4, case.f32(3).to_bits());
        e.mem.set_u8(transform + 0x1c, case.word(4) as u8);
        let point = e.mem.alloc(8);
        e.mem.set_u32(point, case.f32(0).to_bits());
        e.mem.set_u32(point + 4, case.f32(1).to_bits());
        vec![transform, point]
    })
    .run()
    .assert_same();
}

#[test]
fn set_rotate_marks_the_matrix_dirty_on_a_change() {
    // The rotation, the transform's rotation and its dirty flag.
    Diff::new(entry!(
        0x00a4_6270,
        texture_transform::set_rotate(Ptr<_>, f32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::F32, Input::F32, Input::Flag])
    .setup(|e, case| {
        let transform = e.mem.alloc(0x48);
        e.mem.set_u32(transform + 8, case.f32(1).to_bits());
        e.mem.set_u8(transform + 0x1c, case.word(2) as u8);
        vec![transform, case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn set_scale_marks_the_matrix_dirty_on_a_change() {
    // The point's two floats, the transform's scale and its dirty flag.
    Diff::new(entry!(
        0x00a4_62b0,
        texture_transform::set_scale(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32, Input::Flag])
    .setup(|e, case| {
        let transform = e.mem.alloc(0x48);
        e.mem.set_u32(transform + 0xc, case.f32(2).to_bits());
        e.mem.set_u32(transform + 0x10, case.f32(3).to_bits());
        e.mem.set_u8(transform + 0x1c, case.word(4) as u8);
        let point = e.mem.alloc(8);
        e.mem.set_u32(point, case.f32(0).to_bits());
        e.mem.set_u32(point + 4, case.f32(1).to_bits());
        vec![transform, point]
    })
    .run()
    .assert_same();
}

#[test]
fn get_ctlr_id_formats_once_by_member() {
    // The member, whether the ID is cached, the map index and the shader flag.
    Diff::new(entry!(
        0x00a4_6300,
        texture_transform::get_ctlr_id(Ptr<_>) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Flag,
        Input::Of(&[0, 1, 7]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0x50);
        e.mem
            .set_u32(this + 0x4c, if case.word(1) != 0 { 0x1234 } else { 0 });
        e.mem.set_u32(this + 0x48, case.word(0));
        e.mem.set_u32(this + 0x44, case.word(2));
        e.mem.set_u8(this + 0x40, case.word(3) as u8);
        e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0])));
        e.register(0x00a3_05b0, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn shader_map_at_is_range_checked() {
    // The index, whether the shader map array exists and its count.
    Diff::new(entry!(
        0x00a4_63e0,
        texture_transform::shader_map_at(Ptr<_>, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 0xffff_ffff]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let property = e.mem.alloc(0x40);
        if case.word(1) != 0 {
            let holder = e.mem.alloc(0x10);
            let array = e.mem.alloc(0x10);
            for i in 0..4u32 {
                e.mem.set_u32(array + 4 * i, 0x1000 + i);
            }
            e.mem.set_u32(holder + 4, array);
            e.mem.set_u16(holder + 0xa, case.word(2) as u16);
            e.mem.set_u32(property + 0x2c, holder);
        }
        vec![property, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn shader_map_count_reads_the_array_size() {
    // Whether the shader map array exists and its count.
    Diff::new(entry!(
        0x00a4_6410,
        texture_transform::shader_map_count(Ptr<_>) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        let property = e.mem.alloc(0x40);
        if case.word(0) != 0 {
            let holder = e.mem.alloc(0x10);
            e.mem.set_u16(holder + 0xa, case.word(1) as u16);
            e.mem.set_u32(property + 0x2c, holder);
        }
        vec![property]
    })
    .run()
    .assert_same();
}

#[test]
fn set_internal_map_searches_the_target_maps() {
    // The map already set, the target present, the shader flag, the map index, the shader map
    // array present and its count.
    Diff::new(entry!(
        0x00a4_6420,
        texture_transform::set_internal_map(Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0x50);
        e.mem
            .set_u32(this + 0x3c, if case.word(0) != 0 { 0x777 } else { 0 });
        let target = if case.word(1) != 0 {
            e.mem.alloc(0x40)
        } else {
            0
        };
        e.mem.set_u32(this + 0x2c, target);
        e.mem.set_u8(this + 0x40, case.word(2) as u8);
        e.mem.set_u32(this + 0x44, case.word(3));
        if target != 0 {
            let maps = e.mem.alloc(0x10);
            for i in 0..4u32 {
                e.mem.set_u32(maps + 4 * i, 0x2000 + i);
            }
            e.mem.set_u32(target + 0x20, maps);
            if case.word(4) != 0 {
                let holder = e.mem.alloc(0x10);
                let array = e.mem.alloc(0x10);
                for i in 0..4u32 {
                    e.mem.set_u32(array + 4 * i, 0x3000 + i);
                }
                e.mem.set_u32(holder + 4, array);
                e.mem.set_u16(holder + 0xa, case.word(5) as u16);
                e.mem.set_u32(target + 0x2c, holder);
            }
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn update_writes_the_value_into_the_member() {
    // The update data's time, the scaled time, the flags' low byte, whether there is an
    // interpolator, the map (none, with a transform, without one), the member, the
    // interpolator's answers (its update succeeds, its slot +0xD4) and whether the target exists.
    Diff::new(entry!(0x00a4_6490, texture_transform::update(Ptr<_>, u32)))
        .family(&ANIMATION)
        .goes_by_address(SETTERS_AND_MAP)
        .translation_calls_plainly(SETTERS_AND_MAP)
        .inputs(&[
            Input::F32,
            Input::F32,
            Input::Of(&[0x00, 0x08, 0x20, 0x28, 0x48, 0x88, 0xff]),
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            e.map(0x0109_6324, 4);
            e.mem.set_u32(0x0109_6324, 0xc040_0000);
            e.map(0x0101_6248, 4);
            e.mem.set_f32(0x0101_6248, 0.5);
            e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1])));
            e.register(0x00a8_8eb0, |e, a| {
                let this = a[0];
                e.mem.set_u32(this, e.mem.u32(a[1]));
                e.mem.set_u32(this + 4, e.mem.u32(a[1] + 4));
                e.mem.set_u32(this + 8, a[2]);
                e.mem.set_u32(this + 0xc, e.mem.u32(a[3]));
                e.mem.set_u32(this + 0x10, e.mem.u32(a[3] + 4));
                ret(this)
            });
            let succeed = case.word(6) != 0;
            let always = case.word(7) != 0;
            e.register_double(0x0300_0000, move |e, a| {
                e.mem.set_u32(a[3], 0x3f40_0000);
                ret(u32::from(succeed))
            });
            e.register_double(0x0300_0010, move |_, _| ret(u32::from(always)));
            e.register(0x0300_0020, |_, _| Ret {
                st0: 1.0,
                ..Ret::default()
            });
            let mut slots = vec![0u32; 0x36];
            slots[0x9c / 4] = 0x0300_0000;
            slots[0xa4 / 4] = 0x0300_0020;
            slots[0xd4 / 4] = 0x0300_0010;
            let vtable = e.mem.alloc(0xd8);
            for (i, slot) in slots.iter().enumerate() {
                e.mem.set_u32(vtable + 4 * i as u32, *slot);
            }
            let this = e.mem.alloc(0x50);
            // `DontDoUpdate` asks the controller's own slot +0xA4 too.
            e.mem.set_u32(this, vtable);
            let target = if case.word(8) != 0 {
                e.mem.alloc(0x40)
            } else {
                0
            };
            e.mem.set_u32(this + 0x2c, target);
            if target != 0 {
                let maps = e.mem.alloc(0x10);
                let map = e.mem.alloc(0x10);
                e.mem.set_u32(maps, map);
                e.mem.set_u32(target + 0x20, maps);
            }
            e.mem.set_u8(this + 8, case.word(2) as u8);
            e.mem.set_u32(this + 0x28, case.f32(1).to_bits());
            e.mem.set_u32(this + 0x48, case.word(5));
            if case.word(3) != 0 {
                let interp = e.mem.alloc(8);
                e.mem.set_u32(interp, vtable);
                e.mem.set_u32(this + 0x34, interp);
            }
            match case.word(4) {
                1 => {
                    let map = e.mem.alloc(0x10);
                    let transform = e.mem.alloc(0x48);
                    for (i, word) in [
                        0x3f80_0000u32,
                        0x4000_0000,
                        0x4040_0000,
                        0x4080_0000,
                        0x40a0_0000,
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        e.mem.set_u32(transform + 4 * i as u32, word);
                    }
                    e.mem.set_u32(map + 0xc, transform);
                    e.mem.set_u32(this + 0x3c, map);
                }
                2 => {
                    let map = e.mem.alloc(0x10);
                    e.mem.set_u32(this + 0x3c, map);
                }
                _ => {}
            }
            let data = e.mem.alloc(4);
            e.mem.set_u32(data, case.f32(0).to_bits());
            vec![this, data]
        })
        .run()
        .assert_same();
}

#[test]
fn get_target_float_value_reads_the_member_of_the_transform() {
    // The member, whether the map is set, whether the target exists, whether the map has a
    // transform and the word of each of the transform's five floats.
    Diff::new(entry!(
        0x00a4_6660,
        texture_transform::get_target_float_value(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .goes_by_address(INTERNAL_MAP)
    .translation_calls_plainly(INTERNAL_MAP)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0x3f80_0000, 0x7f80_0001, 0x7fc1_2345]),
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + 0x48, case.word(0));
        if case.word(1) != 0 {
            let map = e.mem.alloc(0x10);
            if case.word(3) != 0 {
                let transform = e.mem.alloc(0x20);
                for i in 0..5u32 {
                    e.mem.set_u32(transform + 4 * i, case.word(4));
                }
                e.mem.set_u32(map + 0xc, transform);
            }
            e.mem.set_u32(this + 0x3c, map);
        } else if case.word(2) != 0 {
            let target = e.mem.alloc(0x40);
            let maps = e.mem.alloc(0x10);
            let map = e.mem.alloc(0x10);
            e.mem.set_u32(maps, map);
            e.mem.set_u32(target + 0x20, maps);
            e.mem.set_u32(this + 0x2c, target);
        }
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, 0x1234_5678);
        vec![this, value]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_finds_the_map_in_the_target() {
    // Whether the target exists, whether the controller already holds it, the map, the member
    // and whether the target has a shader map array.
    Diff::new(entry!(
        0x00a4_6740,
        texture_transform::construct(Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .family(&ANIMATION)
    .goes_by_address(INTERNAL_MAP)
    .translation_calls_plainly(INTERNAL_MAP)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 0x200, 0x300, 0x999]),
        Input::Of(&[0, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        e.register(0x00a5_7640, |e, a| {
            e.mem.set_u8(a[0] + 4, 0x11);
            Ret::default()
        });
        e.register(0x00a6_d450, |e, a| {
            e.mem.set_u32(a[0] + 0x2c, a[1]);
            ret(a[1])
        });
        e.register(0x00aa_10f0, |_, _| Ret::default());
        let property = e.mem.alloc(0x40);
        let maps = e.mem.alloc(8);
        e.mem.set_u32(maps, 0x100);
        e.mem.set_u32(maps + 4, 0x200);
        e.mem.set_u32(property + 0x20, maps);
        e.mem.set_u16(property + 0x26, 2);
        if case.word(4) != 0 {
            let holder = e.mem.alloc(0x10);
            let array = e.mem.alloc(8);
            e.mem.set_u32(array, 0x300);
            e.mem.set_u32(array + 4, 0x400);
            e.mem.set_u32(holder + 4, array);
            e.mem.set_u16(holder + 0xa, 2);
            e.mem.set_u32(property + 0x2c, holder);
        }
        let this = e.mem.alloc(0x50);
        let target = if case.word(0) != 0 { property } else { 0 };
        e.mem
            .set_u32(this + 0x2c, if case.word(1) != 0 { target } else { 0 });
        e.mem.set_u32(this + 0x4c, 0x4242);
        vec![this, target, case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_releases_and_frees_on_flag() {
    // The free flag, the interpolator's count, whether it exists and the control ID.
    Diff::new(entry!(
        0x00a4_6890,
        texture_transform::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0, 0x4444]),
    ])
    .setup(|e, case| {
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        e.register(0x00a6_d290, |_, _| Ret::default());
        e.register(0x00fd_f1c4, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        e.register(0x0300_0000, |_, _| Ret::default());
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + 0x4c, case.word(3));
        if case.word(2) != 0 {
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, 0x0300_0000);
            let interp = e.mem.alloc(8);
            e.mem.set_u32(interp, vtable);
            e.mem.set_u32(interp + 4, case.word(1));
            e.mem.set_u32(this + 0x34, interp);
        }
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn create_clone_copies_the_members() {
    // Whether the allocation succeeds and the cloning word.
    Diff::new(entry!(
        0x00a4_68f0,
        texture_transform::create_clone(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&ANIMATION)
    .goes_by_address(CONSTRUCT)
    .translation_calls_plainly(CONSTRUCT)
    .inputs(&[Input::Flag, Input::Of(&[0, 0x55, 0xffff_ffff])])
    .expect_stops(|case| case.word(0) == 0)
    .setup(|e, case| {
        let allocated = case.word(0) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            if allocated {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        e.register(0x00a5_7640, |_, _| Ret::default());
        e.register(0x00a6_d450, |e, a| {
            e.mem.set_u32(a[0] + 0x2c, a[1]);
            ret(a[1])
        });
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(0x00a5_7620, |e, a| {
            if a[1] != 0 {
                e.mem.set_u32(a[1] + 8, a[2]);
            }
            Ret::default()
        });
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + 0x38, 7);
        e.mem.set_u8(this + 0x40, 1);
        e.mem.set_u32(this + 0x44, 2);
        e.mem.set_u32(this + 0x48, 4);
        e.mem.set_u32(this + 0x4c, 0x9999);
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_object_builds_the_controller() {
    // Whether the allocation succeeds.
    Diff::new(entry!(
        0x00a4_6950,
        texture_transform::create_object() -> Ptr<_>
    ))
    .family(&ANIMATION)
    .goes_by_address(CONSTRUCT)
    .translation_calls_plainly(CONSTRUCT)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let allocated = case.word(0) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            if allocated {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        e.register(0x00a5_7640, |_, _| Ret::default());
        e.register(0x00a6_d450, |e, a| {
            e.mem.set_u32(a[0] + 0x2c, a[1]);
            ret(a[1])
        });
        e.register(0x00aa_10f0, |_, _| Ret::default());
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_flag_index_and_member() {
    // The stream's file version, the shader byte, the map index and the member.
    Diff::new(entry!(
        0x00a4_6970,
        texture_transform::load_binary(Ptr<_>, u32)
    ))
    // The base `LoadBinary` is a family member now: without the family its typed call goes by
    // address, to the translation the double below stands beside.
    .goes_by_address(&[0x00a5_7c70])
    .inputs(&[
        Input::Of(&[0x0a01_0067, 0x0a01_0068]),
        Input::Flag,
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 2, 5]),
    ])
    .setup(|e, case| {
        e.register(0x00a3_8f80, |_, _| Ret::default());
        e.register(0x00a6_45b0, |_, _| Ret::default());
        let this = e.mem.alloc(0x50);
        let stream = e.mem.alloc(0x250);
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 0x24c, input);
        e.mem.set_u32(stream + 0xd8, case.word(0));
        let shader = case.word(1) != 0;
        let map_index = case.word(2);
        let member = case.word(3);
        e.register_double(0x0300_0000, move |e, a| {
            let buffer = a[1];
            if a[2] == 1 {
                e.mem.set_u8(buffer, u8::from(shader));
            } else if buffer == this + 0x44 {
                e.mem.set_u32(buffer, map_index);
            } else {
                e.mem.set_u32(buffer, member);
            }
            ret(a[2])
        });
        e.mem.set_u32(input + 8, 0x0300_0000);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_writes_the_map_settings() {
    // The shader flag, the map index and the member.
    Diff::new(entry!(
        0x00a4_6a30,
        texture_transform::save_binary(Ptr<_>, u32)
    ))
    // The base `SaveBinary` is a family member now: without the family its typed call goes by
    // address, to the translation the double below stands beside.
    .goes_by_address(&[0x00a5_7c00])
    .inputs(&[Input::Flag, Input::Of(&[0, 5]), Input::Of(&[0, 4])])
    .setup(|e, case| {
        e.register(0x00a3_9010, |e, a| {
            e.mem.set_u8(a[0] + 0x10, 0x77);
            Ret::default()
        });
        let this = e.mem.alloc(0x50);
        e.mem.set_u8(this + 0x40, case.word(0) as u8);
        e.mem.set_u32(this + 0x44, case.word(1));
        e.mem.set_u32(this + 0x48, case.word(2));
        let stream = e.mem.alloc(0x250);
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 0x250, output);
        e.register(0x0300_0000, |_, a| ret(a[2]));
        e.mem.set_u32(output + 0xc, 0x0300_0000);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_appends_the_class_name_growing_a_full_array() {
    // The array's capacity (high 16 bits) and size (low 16 bits); the class name's string; the
    // array's grow step.
    Diff::new(entry!(
        0x00a4_6ac0,
        texture_transform::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    // The parent `GetViewerStrings` is a family member now, doubled below: without the family
    // the double is allowed (the function has no `typed_call!` of its own).
    .inputs(&[
        Input::Of(&[
            0x0002_0004,
            0x0003_0003,
            0x0004_0000,
            0x0000_0005,
            0xffff_0000,
            0x0001_ffff,
        ]),
        Input::Of(&[0x7777_0001, 0, 0xffff_ffff]),
        Input::Of(&[0, 5, 0xffff]),
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0x50);
        let strings = e.mem.alloc(0x20);
        e.mem.set_u16(strings + 8, (case.word(0) >> 16) as u16);
        e.mem.set_u16(strings + 0xa, case.word(0) as u16);
        e.mem.set_u16(strings + 0xe, case.word(2) as u16);
        e.register(0x00a5_76c0, |_, _| Ret::default());
        let text = case.word(1);
        e.register_double(0x00a7_d330, move |_, _| ret(text));
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u32(a[0] + 0x18, a[1]);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            e.mem.set_u32(a[0] + 0x10, e.mem.u32(a[2]));
            e.mem.set_u32(a[0] + 0x14, a[1]);
            Ret::default()
        });
        e.map(0x011f_3f20, 4);
        e.mem.set_u32(0x011f_3f20, 0x5151_0001);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
