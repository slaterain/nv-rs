//! Four-by-four matrix operations, intersections and constraint registry entries.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{matrix_four, HAVOK};
fn matrices(e: &mut Engine, mode: u32) -> [u32; 4] {
    for p in [0x0104_da4c, 0x0101_1d78, 0x010c_7160] {
        e.map(p, 16);
    }
    e.mem.set_f32(0x0104_da4c, 1.192_092_9e-7);
    let a = e.mem.alloc(64);
    let b = e.mem.alloc(64);
    let c = e.mem.alloc(64);
    let out = e.mem.alloc(64);
    for i in 0..16 {
        let bits = match mode {
            0 => {
                if i % 5 == 0 {
                    0x3f80_0000
                } else {
                    0
                }
            }
            1 => 0x4000_0000,
            2 => {
                if i % 5 == 0 {
                    0x4040_0000
                } else {
                    0x3eaa_aaab + i * 33
                }
            }
            3 => [0x7f80_0001, 0x8000_0000, 0x3f80_0000, 0x3f00_0000][(i % 4) as usize],
            _ => {
                if i % 5 == 0 {
                    0x4000_0000
                } else {
                    0x3f00_0000
                }
            }
        };
        e.mem.set_u32(a + i * 4, bits);
        e.mem.set_u32(
            b + i * 4,
            if i % 5 == 0 {
                0x3f80_0000
            } else {
                0x3d00_0000 + i
            },
        );
        e.mem.set_u32(c + i * 4, 0x3f00_0000 + i * 0x1234);
        e.mem.set_u32(out + i * 4, 0xa5a5_a5a5);
    }
    [a, b, c, out]
}
fn planes(e: &mut Engine, mode: u32) -> Vec<u32> {
    let [a, b, c, out] = matrices(e, mode);
    for (p, lane) in [(a, 0), (b, 1), (c, 2)] {
        for i in 0..4 {
            e.mem.set_f32(
                p + 4 * i,
                if i == 3 {
                    -2.0
                } else if i == lane && mode != 1 {
                    1.0
                } else {
                    0.0
                },
            );
        }
    }
    e.register_double(0x00cd_4f10, move |_, _| Ret {
        eax: u32::from(mode == 1),
        ..Ret::default()
    });
    vec![a, b, c, out]
}

#[test]
fn transpose_four() {
    Diff::new(entry!(0x00de_87c0, matrix_four::transpose_four(Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, _, _, _] = matrices(e, mode);
            vec![a]
        })
        .run()
        .assert_same();
}

#[test]
fn scale_into() {
    Diff::new(entry!(0x00de_88a0, matrix_four::scale_into(Ptr, Ptr, Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, b, c, _] = matrices(e, mode);
            vec![a, if mode == 4 { a } else { c }, b]
        })
        .run()
        .assert_same();
}

#[test]
fn invert_four() {
    Diff::new(entry!(0x00de_8910, matrix_four::invert_four(Ptr, f32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, _, _, _] = matrices(e, mode);
            vec![a, 0x3586_37bd]
        })
        .run()
        .assert_same();
}

#[test]
fn invert_source() {
    Diff::new(entry!(0x00de_8c50, matrix_four::invert_source(Ptr, Ptr, f32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, _, _, out] = matrices(e, mode);
            vec![out, a, 0x3586_37bd]
        })
        .run()
        .assert_same();
}

#[test]
fn add_four() {
    Diff::new(entry!(0x00de_8c90, matrix_four::add_four(Ptr, Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, b, _, _] = matrices(e, mode);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn subtract_four() {
    Diff::new(entry!(0x00de_8ce0, matrix_four::subtract_four(Ptr, Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, b, _, _] = matrices(e, mode);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn scale_rows() {
    Diff::new(entry!(0x00de_8d30, matrix_four::scale_rows(Ptr, Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, _, c, _] = matrices(e, mode);
            vec![a, c]
        })
        .run()
        .assert_same();
}

#[test]
fn product_four() {
    Diff::new(entry!(
        0x00de_8da0,
        matrix_four::product_four(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let [a, b, _, out] = matrices(e, mode);
        vec![if mode == 4 { b } else { out }, a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn postmultiply_four() {
    Diff::new(entry!(
        0x00de_8e50,
        matrix_four::postmultiply_four(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let [a, b, _, _] = matrices(e, mode);
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn set_homogeneous_column() {
    Diff::new(entry!(
        0x00de_8f10,
        matrix_four::set_homogeneous_column(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let [a, _, _, _] = matrices(e, mode);
        vec![a]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_quiet() {
    Diff::new(entry!(0x00de_9080, matrix_four::copy_quiet(Ptr, Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, _, _, out] = matrices(e, mode);
            vec![out, a]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_affine() {
    Diff::new(entry!(0x00de_90f0, matrix_four::copy_affine(Ptr, Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, _, _, out] = matrices(e, mode);
            vec![out, a]
        })
        .run()
        .assert_same();
}

#[test]
fn inverse_transform_product() {
    Diff::new(entry!(
        0x00de_9140,
        matrix_four::inverse_transform_product(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let [a, b, _, out] = matrices(e, mode);
        vec![out, a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn product_inverse() {
    Diff::new(entry!(
        0x00de_9270,
        matrix_four::product_inverse(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let [a, b, _, out] = matrices(e, mode);
        vec![out, a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn intersect_planes() {
    Diff::new(entry!(0x00de_92d0, matrix_four::intersect_planes(Ptr, Ptr, Ptr, Ptr) -> bool))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            planes(e, mode)
        })
        .run()
        .assert_same();
}

#[test]
fn intersect_planes_cross() {
    Diff::new(entry!(0x00de_9410, matrix_four::intersect_planes_cross(Ptr, Ptr, Ptr, Ptr) -> bool))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            planes(e, mode)
        })
        .run()
        .assert_same();
}

#[test]
fn hkp_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8540,
        matrix_four::hkp_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8140,
        matrix_four::hkp_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_bridge_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8550,
        matrix_four::hkp_bridge_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_bridge_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8160,
        matrix_four::hkp_bridge_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_bridge_atoms_finish() {
    Diff::new(entry!(
        0x00de_8570,
        matrix_four::hkp_bridge_atoms_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_bridge_atoms_cleanup() {
    Diff::new(entry!(
        0x00de_8180,
        matrix_four::hkp_bridge_atoms_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_simple_contact_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_81a0,
        matrix_four::hkp_simple_contact_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_simple_contact_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_81c0,
        matrix_four::hkp_simple_contact_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ball_socket_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8590,
        matrix_four::hkp_ball_socket_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ball_socket_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_81e0,
        matrix_four::hkp_ball_socket_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_stiff_spring_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_85a0,
        matrix_four::hkp_stiff_spring_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_stiff_spring_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8200,
        matrix_four::hkp_stiff_spring_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_set_local_transforms_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8730,
        matrix_four::hkp_set_local_transforms_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_set_local_transforms_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8220,
        matrix_four::hkp_set_local_transforms_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_set_local_translations_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_85b0,
        matrix_four::hkp_set_local_translations_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_set_local_translations_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8240,
        matrix_four::hkp_set_local_translations_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_set_local_rotations_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_85c0,
        matrix_four::hkp_set_local_rotations_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_set_local_rotations_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8260,
        matrix_four::hkp_set_local_rotations_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_overwrite_pivot_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_85d0,
        matrix_four::hkp_overwrite_pivot_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_overwrite_pivot_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8280,
        matrix_four::hkp_overwrite_pivot_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_lin_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_85e0,
        matrix_four::hkp_lin_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_lin_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_82a0,
        matrix_four::hkp_lin_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_lin_soft_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_85f0,
        matrix_four::hkp_lin_soft_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_lin_soft_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_82c0,
        matrix_four::hkp_lin_soft_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_lin_limit_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8600,
        matrix_four::hkp_lin_limit_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_lin_limit_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_82e0,
        matrix_four::hkp_lin_limit_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp2d_ang_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8610,
        matrix_four::hkp2d_ang_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp2d_ang_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8300,
        matrix_four::hkp2d_ang_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ang_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8620,
        matrix_four::hkp_ang_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ang_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8320,
        matrix_four::hkp_ang_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ang_limit_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8630,
        matrix_four::hkp_ang_limit_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ang_limit_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8340,
        matrix_four::hkp_ang_limit_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_twist_limit_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8640,
        matrix_four::hkp_twist_limit_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_twist_limit_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8360,
        matrix_four::hkp_twist_limit_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_cone_limit_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8650,
        matrix_four::hkp_cone_limit_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_cone_limit_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8380,
        matrix_four::hkp_cone_limit_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ang_friction_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8660,
        matrix_four::hkp_ang_friction_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ang_friction_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_83a0,
        matrix_four::hkp_ang_friction_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ang_motor_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8670,
        matrix_four::hkp_ang_motor_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ang_motor_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_83c0,
        matrix_four::hkp_ang_motor_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ragdoll_motor_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8680,
        matrix_four::hkp_ragdoll_motor_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ragdoll_motor_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_83e0,
        matrix_four::hkp_ragdoll_motor_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_lin_friction_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8690,
        matrix_four::hkp_lin_friction_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_lin_friction_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8400,
        matrix_four::hkp_lin_friction_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_lin_motor_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_86a0,
        matrix_four::hkp_lin_motor_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_lin_motor_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8420,
        matrix_four::hkp_lin_motor_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_pulley_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_86b0,
        matrix_four::hkp_pulley_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_pulley_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8440,
        matrix_four::hkp_pulley_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_modifier_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_86c0,
        matrix_four::hkp_modifier_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_modifier_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8460,
        matrix_four::hkp_modifier_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_soft_contact_modifier_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_86d0,
        matrix_four::hkp_soft_contact_modifier_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_soft_contact_modifier_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8480,
        matrix_four::hkp_soft_contact_modifier_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_mass_changer_modifier_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_86e0,
        matrix_four::hkp_mass_changer_modifier_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_mass_changer_modifier_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_84a0,
        matrix_four::hkp_mass_changer_modifier_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_center_of_mass_changer_modifier_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_86f0,
        matrix_four::hkp_center_of_mass_changer_modifier_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_center_of_mass_changer_modifier_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_84c0,
        matrix_four::hkp_center_of_mass_changer_modifier_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_viscous_surface_modifier_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8700,
        matrix_four::hkp_viscous_surface_modifier_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_viscous_surface_modifier_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_84e0,
        matrix_four::hkp_viscous_surface_modifier_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_moving_surface_modifier_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8710,
        matrix_four::hkp_moving_surface_modifier_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_moving_surface_modifier_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8500,
        matrix_four::hkp_moving_surface_modifier_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ignore_modifier_constraint_atom_finish() {
    Diff::new(entry!(
        0x00de_8720,
        matrix_four::hkp_ignore_modifier_constraint_atom_finish(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }, mode.saturating_sub(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_ignore_modifier_constraint_atom_cleanup() {
    Diff::new(entry!(
        0x00de_8520,
        matrix_four::hkp_ignore_modifier_constraint_atom_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn hk_aabb_cleanup() {
    Diff::new(entry!(0x00de_8740, matrix_four::hk_aabb_cleanup(Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let object = e.mem.alloc(32);
            e.mem.set_u32(object + 8, 0x1234);
            for slot in [0x00d2_1ce0, 0x00d2_1de0] {
                e.register(slot, |_, _| Ret::default());
            }
            vec![if mode == 0 { 0 } else { object }]
        })
        .run()
        .assert_same();
}

#[test]
fn hk_aabb_uint32_cleanup() {
    Diff::new(entry!(
        0x00de_8760,
        matrix_four::hk_aabb_uint32_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let object = e.mem.alloc(32);
        e.mem.set_u32(object + 8, 0x1234);
        for slot in [0x00d2_1ce0, 0x00d2_1de0] {
            e.register(slot, |_, _| Ret::default());
        }
        vec![if mode == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}
