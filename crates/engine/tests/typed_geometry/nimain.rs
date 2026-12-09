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

/// `00a92660` and `00a926b0`: four floats equal or differing at each position, with NaNs, signed
/// zeros and equal pairs.
#[test]
fn four_float_comparisons() {
    Diff::new(entry!(0x00a9_2660, vectors::equal(Ptr, Ptr) -> bool))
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
