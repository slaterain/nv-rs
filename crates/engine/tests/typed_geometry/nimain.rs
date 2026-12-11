//! The Nimain core functions of gamebryo-039 (`gamebryo-039`), against their translations.
//!
//! The world: blocks of words built from the case's arguments, objects with their vtable slots,
//! global pages mapped where a function reads one. What stands in: everything a function calls
//! that is not in this batch (each test says what).

use super::geometry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::geometry::vectors;

/// A block of four words.
fn block(e: &mut Engine, words: [u32; 4]) -> u32 {
    let at = e.mem.alloc(0x10);
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *word);
    }
    at
}

/// `00a6db70` and `00a6dba0`: the component-by-component sum and difference, with the
/// destination separate or the source itself.
#[test]
fn four_float_sum_and_difference() {
    Diff::new(entry!(0x00a6_db70, vectors::add(Ptr, Ptr, Ptr) -> Ptr))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
        .float_sweep(64)
        .setup(|e, c| {
            let this = block(
                e,
                [
                    c.f32(0).to_bits(),
                    c.f32(1).to_bits(),
                    c.f32(2).to_bits(),
                    c.f32(3).to_bits(),
                ],
            );
            let other = block(
                e,
                [
                    c.f32(3).to_bits(),
                    c.f32(2).to_bits(),
                    c.f32(1).to_bits(),
                    c.f32(0).to_bits(),
                ],
            );
            let out = if c.f32(0).to_bits() & 1 == 0 {
                this
            } else {
                e.mem.alloc(0x10)
            };
            vec![this, out, other]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a6_dba0, vectors::subtract(Ptr, Ptr, Ptr) -> Ptr))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
        .float_sweep(64)
        .setup(|e, c| {
            let this = block(
                e,
                [
                    c.f32(0).to_bits(),
                    c.f32(1).to_bits(),
                    c.f32(2).to_bits(),
                    c.f32(3).to_bits(),
                ],
            );
            let other = block(
                e,
                [
                    c.f32(3).to_bits(),
                    c.f32(2).to_bits(),
                    c.f32(1).to_bits(),
                    c.f32(0).to_bits(),
                ],
            );
            let out = if c.f32(0).to_bits() & 1 == 0 {
                other
            } else {
                e.mem.alloc(0x10)
            };
            vec![this, out, other]
        })
        .run()
        .assert_same();
}

/// `00a926b0`: four floats differing at each position, with NaNs, signed zeros and equal pairs.
/// (`00a92660`, the equality, is the culling family's.)
#[test]
fn four_float_comparisons() {
    Diff::new(entry!(0x00a9_26b0, vectors::unequal(Ptr, Ptr) -> u32))
        .family(&geometry::GEOMETRY)
        .inputs(&[
            Input::F32,
            Input::F32,
            Input::F32,
            Input::F32,
            Input::F32,
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .max_cases(256)
        .setup(|e, c| {
            let this = block(
                e,
                [
                    c.f32(0).to_bits(),
                    c.f32(1).to_bits(),
                    c.f32(2).to_bits(),
                    c.f32(3).to_bits(),
                ],
            );
            let mut words = [
                c.f32(0).to_bits(),
                c.f32(1).to_bits(),
                c.f32(2).to_bits(),
                c.f32(3).to_bits(),
            ];
            let at = c.word(5);
            if at < 4 {
                words[at as usize] = c.f32(4).to_bits();
            }
            let other = block(e, words);
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// The objects that are only a constructor, a destructor or a factory (`engine-gamebryo`'s
/// `NiMain/run_00a6f000`, `run_00a6fae0`, `run_00a71ce0`, `run_00a744a0`, `run_00a75dc0`,
/// `run_00a877a0`, `run_00a89740`, `run_00a8a920`, `run_00a8a990`, `run_00a8ff30`, `run_00a91fe0`,
/// `run_00a80fa0`): each with its callees doubled, its batch callees the real typed pair.
mod objects {
    use super::*;
    use engine_typed::geometry::nimain_objects;

    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const TABLE_ALLOCATE: u32 = 0x00aa_1070;
    const MEMSET: u32 = 0x00ec_61c0;
    const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
    const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
    const AV_OBJECT_TAIL: u32 = 0x00a5_a390;
    const COPY_MEMBERS_TARGET: u32 = 0x00a9_b140;
    const GEOMETRY_CONSTRUCT: u32 = 0x00a8_0540;
    const GEOMETRY_DESTRUCT: u32 = 0x00a8_0580;
    const GEOMETRY_DATA_CONSTRUCT: u32 = 0x00a6_7b20;
    const TRI_BASED_GEOM_DATA_DEFAULT: u32 = 0x00a8_a970;
    const VECTOR_EXTRA_DATA_BASE: u32 = 0x00a7_b2e0;

    #[test]
    fn palette_creation() {
        Diff::new(entry!(0x00a6_f000, nimain_objects::palette_create() -> u32))
            .family(&geometry::GEOMETRY)
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                let succeeds = c.word(0) != 0;
                e.register_double(OPERATOR_NEW, move |e, a| {
                    if succeeds {
                        e.mem.alloc(a[0]).into_ret()
                    } else {
                        0u32.into_ret()
                    }
                });
                e.register(OBJECT_CONSTRUCT, |_, _| Ret::default());
                e.register_double(TABLE_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
                e.register(MEMSET, |_, _| Ret::default());
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn base_object_constructor_and_copy() {
        Diff::new(entry!(
            0x00a6_fae0,
            nimain_objects::av_object_construct(Ptr) -> u32
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 0x55, 0xffff_ffff])])
        .setup(|e, c| {
            let answer = c.word(0);
            e.register_double(AV_OBJECT_TAIL, move |_, _| answer.into_ret());
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a7_44c0,
            nimain_objects::tri_shape_copy_members(Ptr, Ptr, Ptr)
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, c| {
            let mark = c.word(0);
            e.register_double(COPY_MEMBERS_TARGET, move |e, a| {
                e.mem.set_u32(a[1].wrapping_add(8), mark);
                Ret::default()
            });
            vec![e.mem.alloc(0x10), e.mem.alloc(0x10), e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn tri_shape_factory_and_strips_factory() {
        Diff::new(entry!(
            0x00a7_1ce0,
            nimain_objects::tri_strips_create() -> u32
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let succeeds = c.word(0) != 0;
            e.register_double(OPERATOR_NEW, move |e, a| {
                if succeeds {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(GEOMETRY_CONSTRUCT, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a7_44d0,
            nimain_objects::tri_shape_create_object() -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let succeeds = c.word(0) != 0;
            e.register_double(OPERATOR_NEW, move |e, a| {
                if succeeds {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(GEOMETRY_CONSTRUCT, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn tri_shape_constructor_and_create() {
        Diff::new(entry!(0x00a7_44a0, nimain_objects::tri_shape_construct(Ptr) -> Ptr))
            .family(&geometry::GEOMETRY)
            .inputs(&[Input::Word])
            .setup(|e, c| {
                e.register(GEOMETRY_CONSTRUCT, |_, _| Ret::default());
                let this = e.mem.alloc(0xc4);
                e.mem.set_u32(this + 8, c.word(0));
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn strips_data_constructors() {
        Diff::new(entry!(
            0x00a7_5dc0,
            nimain_objects::tri_strips_data_construct(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.register(GEOMETRY_DATA_CONSTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x50);
            let w = c.word(0);
            vec![
                this,
                w,
                w.wrapping_add(1),
                w.wrapping_add(2),
                w.wrapping_add(3),
                w.wrapping_add(4),
                w.wrapping_add(5),
                w.wrapping_add(6),
                w.wrapping_add(7),
                w ^ 0xabcd_0003,
                w.wrapping_add(0x100),
                w.wrapping_add(0x200),
            ]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a7_5e20,
            nimain_objects::tri_strips_data_default(Ptr) -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let mark = c.word(0);
            e.register_double(TRI_BASED_GEOM_DATA_DEFAULT, move |e, a| {
                e.mem.set_u32(a[0].wrapping_add(0x40), mark);
                Ret::default()
            });
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this + 0x44, c.word(0) | 0x0100_0000);
            e.mem.set_u32(this + 0x48, 0x1234);
            e.mem.set_u32(this + 0x4c, 0x5678);
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn tri_based_geom_constructors_and_destructors() {
        Diff::new(entry!(
            0x00a8_9740,
            nimain_objects::tri_based_geom_construct(Ptr) -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let mark = c.word(0);
            e.register_double(GEOMETRY_CONSTRUCT, move |e, a| {
                e.mem.set_u32(a[0].wrapping_add(4), mark);
                Ret::default()
            });
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a8_9760,
            nimain_objects::tri_based_geom_destruct(Ptr)
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let mark = c.word(0);
            e.register_double(GEOMETRY_DESTRUCT, move |e, a| {
                e.mem.set_u32(a[0].wrapping_add(4), mark);
                Ret::default()
            });
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this, 0x1111);
            vec![this]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a8_a920,
            nimain_objects::tri_based_geom_data_construct(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let w = c.word(0);
            e.register_double(GEOMETRY_DATA_CONSTRUCT, move |e, a| {
                e.mem.set_u32(a[0], w);
                Ret::default()
            });
            let this = e.mem.alloc(0x50);
            vec![
                this,
                w,
                w.wrapping_add(1),
                w.wrapping_add(2),
                w.wrapping_add(3),
                w.wrapping_add(4),
                w.wrapping_add(5),
                w.wrapping_add(6),
                w ^ 0xabcd_0123,
            ]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a8_a990,
            nimain_objects::tri_based_geom_data_destruct(Ptr)
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            // The destructor body the native jumps to is this family's member: its world is
            // set up empty (no renderer, no group, no arrays) and the memory manager doubled.
            e.map(0x011f_4000, 0x1000);
            e.mem.set_u32(0x011f_4748, 0);
            e.mem.set_u32(0x011f_4880, 0);
            e.register(0x00aa_4060, |_, _| Ret::default());
            e.register(0x00fd_f1c4, |_, _| Ret::default());
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn screen_element_and_screen_elements() {
        Diff::new(entry!(
            0x00a8_ff50,
            nimain_objects::screen_element_construct(Ptr) -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .setup(|e, _| {
            let this = e.mem.alloc(0x18);
            e.mem.write(this, &[0xaa; 0x18]);
            vec![this]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a8_77a0,
            nimain_objects::screen_elements_create() -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let succeeds = c.word(0) != 0;
            e.register_double(OPERATOR_NEW, move |e, a| {
                if succeeds {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(GEOMETRY_CONSTRUCT, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn extra_data_and_collision_objects() {
        Diff::new(entry!(
            0x00a9_1fe0,
            nimain_objects::vector_extra_data_create() -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let succeeds = c.word(0) != 0;
            e.register_double(OPERATOR_NEW, move |e, a| {
                if succeeds {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(VECTOR_EXTRA_DATA_BASE, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a8_0fa0,
            nimain_objects::collision_object_construct(Ptr) -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let mark = c.word(0);
            e.register_double(OBJECT_CONSTRUCT, move |e, a| {
                e.mem.set_u32(a[0], mark);
                Ret::default()
            });
            let this = e.mem.alloc(0xc);
            e.mem.set_u32(this + 8, 0xdead_beef);
            vec![this]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a8_0fc0,
            nimain_objects::collision_object_destruct(Ptr)
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let mark = c.word(0);
            e.register_double(OBJECT_DESTRUCT, move |e, a| {
                e.mem.set_u32(a[0].wrapping_add(4), mark);
                Ret::default()
            });
            let this = e.mem.alloc(0xc);
            e.mem.set_u32(this, 0x3333);
            vec![this]
        })
        .run()
        .assert_same();
    }
}

/// The NiMain objects that call into each other and the small global-state steps: the light
/// copies, the point light's creation, the shade property, the skin partition, its sort
/// comparisons, a transform's save and the frustum planes' set.
mod objects_more {
    use super::*;
    use engine_typed::geometry::nimain_objects;

    const LIGHT_BASE_COPY: u32 = 0x00a6_8d40;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const NI_LIGHT_CONSTRUCT: u32 = 0x00a7_1f60;
    const NI_FREE: u32 = 0x00aa_10f0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const OBJECT_BASE_CONSTRUCTOR: u32 = 0x00a5_c200;
    const SHADE_PROPERTY_SLOT: u32 = 0x011f_5ae8;
    const FRUSTUM_PLANES_SET: u32 = 0x00a7_4e10;
    const MATRIX_SAVE_BINARY: u32 = 0x00a5_9a90;
    const THREE_FLOATS_SAVE_BINARY: u32 = 0x00a6_9780;
    const WRITE: u32 = 0x0300_0000;
    /// The cell closures read to vary with the case.
    const CELL: u32 = 0x0400_0000;

    fn cell(e: &mut Engine, value: u32) {
        e.map(CELL, 4);
        e.mem.set_u32(CELL, value);
    }

    #[test]
    fn light_copies() {
        Diff::new(entry!(
            0x00a7_1ec0,
            nimain_objects::light_copy_members(Ptr, Ptr, Ptr)
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.register(LIGHT_BASE_COPY, |_, _| Ret::default());
            let this = e.mem.alloc(0x100);
            let clone = e.mem.alloc(0x100);
            for offset in (0..0x100u32).step_by(4) {
                e.mem.set_u32(this + offset, c.word(0) ^ offset);
                e.mem.set_u32(clone + offset, 0xaaaa_aaaa);
            }
            e.mem.set_u32(this + 0xc4, 0x7f80_0001);
            vec![this, clone, 0x3000]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a7_d6a0,
            nimain_objects::point_light_copy_members(Ptr, Ptr, Ptr)
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.register(LIGHT_BASE_COPY, |_, _| Ret::default());
            let this = e.mem.alloc(0xfc);
            let clone = e.mem.alloc(0xfc);
            for offset in [0xf0u32, 0xf4, 0xf8] {
                e.mem.set_u32(this + offset, c.word(0) ^ offset);
                e.mem.set_u32(clone + offset, 0xaaaa_aaaa);
            }
            e.mem.set_u32(this + 0xf8, 0x7f80_0001);
            vec![this, clone, 0x77]
        })
        .run()
        .assert_same();
    }

    fn seam_size(e: &mut Engine, _: &[u32]) -> Option<u32> {
        let value = e.mem.u32(CELL);
        if value == 0 {
            None
        } else {
            Some(value * 0x110)
        }
    }

    #[test]
    fn point_light_construct_and_create() {
        Diff::new(entry!(
            0x00a7_d670,
            nimain_objects::point_light_construct(Ptr) -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.register(NI_LIGHT_CONSTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0xfc);
            e.mem.write(this, &[0xaa; 0xfc]);
            vec![this]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a7_d6e0,
            nimain_objects::point_light_create() -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            cell(e, c.word(0));
            e.on_site_for_test(0x00a7_d6e2, seam_size);
            e.set_jip_patches(if c.word(0) != 0 {
                engine_core::extend::jip_patches::INSTALLED
            } else {
                0
            });
            e.register_double(OPERATOR_NEW, |e, a| {
                if e.mem.u32(CELL) == 2 {
                    0u32.into_ret()
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            e.register(NI_LIGHT_CONSTRUCT, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn shade_properties() {
        Diff::new(entry!(
            0x00a8_14e0,
            nimain_objects::shade_property_create() -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            cell(e, c.word(0));
            e.register_double(OPERATOR_NEW, |e, a| {
                if e.mem.u32(CELL) != 0 {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(OBJECT_BASE_CONSTRUCTOR, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
        Diff::new(entry!(0x00a8_1520, nimain_objects::shade_property_build()))
            .family(&geometry::GEOMETRY)
            .inputs(&[Input::Flag, Input::Flag, Input::Of(&[1, 2])])
            .setup(|e, c| {
                cell(e, c.word(0));
                e.map(0x011f_5000, 0x1000);
                e.put_vtable(0x0160_0000, &[0, 0x0160_1000]);
                e.register(0x0160_1000, |_, _| Ret::default());
                let old = e.mem.alloc(8);
                e.mem.set_u32(old, 0x0160_0000);
                e.mem.set_u32(old + 4, c.word(2));
                e.mem
                    .set_u32(SHADE_PROPERTY_SLOT, if c.word(1) != 0 { old } else { 0 });
                e.register_double(OPERATOR_NEW, |e, a| {
                    if e.mem.u32(CELL) != 0 {
                        e.mem.alloc(a[0]).into_ret()
                    } else {
                        0u32.into_ret()
                    }
                });
                e.register(OBJECT_BASE_CONSTRUCTOR, |_, _| Ret::default());
                e.register_double(INTERLOCKED_DECREMENT, |e, a| {
                    let count = e.mem.u32(a[0]).wrapping_sub(1);
                    e.mem.set_u32(a[0], count);
                    count.into_ret()
                });
                e.register_double(INTERLOCKED_INCREMENT, |e, a| {
                    let count = e.mem.u32(a[0]).wrapping_add(1);
                    e.mem.set_u32(a[0], count);
                    count.into_ret()
                });
                vec![]
            })
            .run()
            .assert_same();
        Diff::new(entry!(
            0x00a8_1590,
            nimain_objects::shade_property_release()
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Flag, Input::Of(&[1, 2])])
        .setup(|e, c| {
            e.map(0x011f_5000, 0x1000);
            e.put_vtable(0x0160_0000, &[0, 0x0160_1000]);
            e.register(0x0160_1000, |_, _| Ret::default());
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, 0x0160_0000);
            e.mem.set_u32(object + 4, c.word(1));
            e.mem
                .set_u32(SHADE_PROPERTY_SLOT, if c.word(0) != 0 { object } else { 0 });
            e.register_double(INTERLOCKED_DECREMENT, |e, a| {
                let count = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], count);
                count.into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn skin_partition() {
        Diff::new(entry!(
            0x00a8_1ba0,
            nimain_objects::partition_construct(Ptr) -> Ptr
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            let this = e.mem.alloc(0x2c);
            e.mem.write(this, &[0xaa; 0x2c]);
            vec![this]
        })
        .run()
        .assert_same();
        Diff::new(entry!(0x00a8_1bd0, nimain_objects::partition_destruct(Ptr)))
            .family(&geometry::GEOMETRY)
            .inputs(&[Input::Word])
            .setup(|e, c| {
                e.register(NI_FREE, |_, _| Ret::default());
                let this = e.mem.alloc(0x2c);
                for (i, offset) in [4u32, 8, 0xc, 0x10, 0x14, 0x18].iter().enumerate() {
                    e.mem.set_u32(this + offset, c.word(0) ^ (0x100 + i as u32));
                }
                e.mem.set_u32(this, 0);
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn sort_comparisons() {
        Diff::new(entry!(
            0x00a8_1b30,
            nimain_objects::compare_floats(Ptr, Ptr) -> i32
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::F32, Input::F32])
        .max_cases(256)
        .float_sweep(64)
        .setup(|e, c| {
            let a = e.mem.alloc(8);
            let b = e.mem.alloc(8);
            e.mem.set_u32(a + 4, c.f32(0).to_bits());
            e.mem.set_u32(b + 4, c.f32(1).to_bits());
            vec![a, b]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a8_1b80,
            nimain_objects::compare_halfwords(Ptr, Ptr) -> i32
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            let a = e.mem.alloc(8);
            let b = e.mem.alloc(8);
            e.mem.set_u16(a, c.word(0) as u16);
            e.mem.set_u16(b, c.word(1) as u16);
            vec![a, b]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn transform_save_and_frustum_planes() {
        Diff::new(entry!(
            0x00a8_6cd0,
            nimain_objects::transform_save(Ptr, Ptr)
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.register(MATRIX_SAVE_BINARY, |_, _| Ret::default());
            e.register(THREE_FLOATS_SAVE_BINARY, |_, _| Ret::default());
            let stream = e.mem.alloc(0x260);
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(stream + 0x250, output);
            e.mem.set_u32(output + 0xc, WRITE);
            e.mem.set_u32(output + 4, 6);
            e.register(WRITE, |_, a| a[2].into_ret());
            let this = e.mem.alloc(0x34);
            for offset in (0..0x34u32).step_by(4) {
                e.mem.set_u32(this + offset, c.word(0) ^ offset);
            }
            vec![this, stream]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a7_55d0,
            nimain_objects::frustum_planes_set(Ptr, Ptr)
        ))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.register(FRUSTUM_PLANES_SET, |_, _| Ret::default());
            let this = e.mem.alloc(0x30);
            let object = e.mem.alloc(0x100);
            e.mem.set_u32(object + 0xdc, c.word(0));
            e.mem.set_u32(object + 0x68, c.word(0) ^ 0x1234);
            vec![this, object]
        })
        .run()
        .assert_same();
    }
}
