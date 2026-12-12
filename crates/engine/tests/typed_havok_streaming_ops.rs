//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod bhkpcollisionobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streaming_ops;
    use engine_typed::havok::streaming_ops::layouts::BhkNiCollisionObject;

    #[test]
    fn bhk_p_collision_object_load_binary() {
        Diff::new(entry!(
            0x00c8_7f60,
            streaming_ops::bhkpcollisionobject::bhk_p_collision_object_load_binary(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0x14, 0x15, 0x16])])
        .setup(|e, case| {
            let this = e.mem.alloc(32);
            let stream = e.mem.alloc(16);
            e.mem.set_u32(stream + 4, case.word(0));
            e.register_double(0x00a8_0fd0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c6_c330, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_p_collision_object_link_object() {
        Diff::new(entry!(
            0x00c8_7f80,
            streaming_ops::bhkpcollisionobject::bhk_p_collision_object_link_object(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0x14, 0x15, 0x16])])
        .setup(|e, case| {
            let this = e.mem.alloc(32);
            let stream = e.mem.alloc(16);
            e.mem.set_u32(stream + 4, case.word(0));
            e.register_double(0x00a8_0ff0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c6_bb70, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkphantomoverlaplistener {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{streaming_ops, HAVOK};

    #[test]
    fn hkp_phantom_overlap_listener_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cb_f6e0, streaming_ops::bhkphantomoverlaplistener::hkp_phantom_overlap_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let listener = e.mem.alloc(8);
                e.register_double(0x00aa_4060, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![listener, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_90_forward_adjusted_destructor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streaming_ops;

    #[test]
    fn forward_adjusted_destructor() {
        Diff::new(entry!(0x00cb_fc00, streaming_ops::support_90_forward_adjusted_destructor::forward_adjusted_destructor(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = e.mem.alloc(0x100) + 0x10;
                e.mem.set_u32(this + 12, 0x3456);
                e.register_double(0x00df_f470, |_, _| Ret {
                    eax: 0x42,
                    ..Ret::default()
                });

                args![this, 0x4201u32].to_vec()
            })
            .goes_by_address(&[0x00df_f470]).run()
            .assert_same();
    }
}

mod hkmathtypes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{streaming_ops, HAVOK};

    #[test]
    fn hk_math_hk_floor() {
        Diff::new(entry!(0x00cb_fd80, streaming_ops::hkmathtypes::hk_math_hk_floor(f32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|_, _| args![-2.125f32].to_vec())
            .run()
            .assert_same();
    }
}

mod hkostream {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streaming_ops;

    #[test]
    fn write_signed_short() {
        Diff::new(
            entry!(0x00cc_01e0, streaming_ops::hkostream::write_signed_short(Ptr, i16) -> Ptr),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let stream = e.mem.alloc(16);
            e.mem.set_u32(stream + 8, 0x77);
            e.register_double(0x00cb_0f60, |e, a| {
                e.mem.set_cstr(a[0], b"formatted");
                Ret::default()
            });
            e.register_double(0x00cc_0080, |e, a| {
                let _ = e.mem.u8(a[1]);
                Ret::default()
            });
            args![stream, -37i16].to_vec()
        })
        .goes_by_address(&[0x00cc_0080])
        .run()
        .assert_same();
    }

    #[test]
    fn write_unsigned_short() {
        Diff::new(
            entry!(0x00cc_0230, streaming_ops::hkostream::write_unsigned_short(Ptr, u16) -> Ptr),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let stream = e.mem.alloc(16);
            e.mem.set_u32(stream + 8, 0x77);
            e.register_double(0x00cb_0f60, |e, a| {
                e.mem.set_cstr(a[0], b"formatted");
                Ret::default()
            });
            e.register_double(0x00cc_0080, |e, a| {
                let _ = e.mem.u8(a[1]);
                Ret::default()
            });
            args![stream, 65531u16].to_vec()
        })
        .goes_by_address(&[0x00cc_0080])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ostream_shl_ov3() {
        Diff::new(
            entry!(0x00cc_0280, streaming_ops::hkostream::hk_ostream_shl_ov3(Ptr, u32) -> Ptr),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let stream = e.mem.alloc(16);
            e.mem.set_u32(stream + 8, 0x77);
            e.register_double(0x00cb_0f60, |e, a| {
                e.mem.set_cstr(a[0], b"formatted");
                Ret::default()
            });
            e.register_double(0x00cc_0080, |e, a| {
                let _ = e.mem.u8(a[1]);
                Ret::default()
            });
            args![stream, -234567i32].to_vec()
        })
        .goes_by_address(&[0x00cc_0080])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ostream_shl_ov4() {
        Diff::new(
            entry!(0x00cc_02d0, streaming_ops::hkostream::hk_ostream_shl_ov4(Ptr, u32) -> Ptr),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let stream = e.mem.alloc(16);
            e.mem.set_u32(stream + 8, 0x77);
            e.register_double(0x00cb_0f60, |e, a| {
                e.mem.set_cstr(a[0], b"formatted");
                Ret::default()
            });
            e.register_double(0x00cc_0080, |e, a| {
                let _ = e.mem.u8(a[1]);
                Ret::default()
            });
            args![stream, 0xff20_0530u32].to_vec()
        })
        .goes_by_address(&[0x00cc_0080])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ostream_shl_ov5() {
        Diff::new(
            entry!(0x00cc_0320, streaming_ops::hkostream::hk_ostream_shl_ov5(Ptr, u32) -> Ptr),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let stream = e.mem.alloc(16);
            e.mem.set_u32(stream + 8, 0x77);
            e.register_double(0x00cb_0f60, |e, a| {
                e.mem.set_cstr(a[0], b"formatted");
                Ret::default()
            });
            e.register_double(0x00cc_0080, |e, a| {
                let _ = e.mem.u8(a[1]);
                Ret::default()
            });
            args![stream, (-1.25f32).to_bits()].to_vec()
        })
        .goes_by_address(&[0x00cc_0080])
        .run()
        .assert_same();
    }
}

mod hkapose {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streaming_ops;

    #[test]
    fn hka_pose_get_synced_pose_model_space() {
        Diff::new(entry!(0x00cd_a8d0, streaming_ops::hkapose::hka_pose_get_synced_pose_model_space(Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = e.mem.alloc(0x100) + 0x10;
                e.mem.set_u32(this + 12, 0x3456);
                e.register_double(0x00cd_a340, |_, _| Ret {
                    eax: 0x42,
                    ..Ret::default()
                });

                args![this].to_vec()
            })
            .goes_by_address(&[0x00cd_a340]).run()
            .assert_same();
    }
}

mod hkpcharactermotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streaming_ops::layouts::HkpCharacterMotion;
    use engine_typed::havok::{streaming_ops, HAVOK};

    #[test]
    fn hkp_character_motion_get_inertia_local() {
        Diff::new(entry!(
            0x00d1_ecc0,
            streaming_ops::hkpcharactermotion::hkp_character_motion_get_inertia_local(
                Ptr<HkpCharacterMotion>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x140);
            e.mem.set_f32(this + 0xc0, 0.125);
            let out = e.mem.alloc(0x30);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_motion_get_inertia_world() {
        Diff::new(entry!(
            0x00d1_ed00,
            streaming_ops::hkpcharactermotion::hkp_character_motion_get_inertia_world(
                Ptr<HkpCharacterMotion>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x140);
            e.mem.set_f32(this + 0xc0, 0.125);
            let out = e.mem.alloc(0x30);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_motion_get_inertia_inv_world() {
        Diff::new(entry!(
            0x00d1_ee80,
            streaming_ops::hkpcharactermotion::hkp_character_motion_get_inertia_inv_world(
                Ptr<HkpCharacterMotion>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x140);
            e.mem.set_f32(this + 0xc0, 0.125);
            let out = e.mem.alloc(0x30);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstdiostreamreader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{streaming_ops, HAVOK};

    #[test]
    fn hk_stdio_stream_reader_seek() {
        Diff::new(entry!(0x00d2_bd30, streaming_ops::hkstdiostreamreader::hk_stdio_stream_reader_seek(Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = e.mem.alloc(0x100) + 0x10;
                e.mem.set_u32(this + 12, 0x3456);
                e.register_double(0x00ec_b65a, |_, _| Ret {
                    eax: 0x42,
                    ..Ret::default()
                });

                args![this, 17u32, 2u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_stdio_stream_reader_tell() {
        Diff::new(entry!(0x00d2_bd50, streaming_ops::hkstdiostreamreader::hk_stdio_stream_reader_tell(Ptr) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = e.mem.alloc(0x100) + 0x10;
                e.mem.set_u32(this + 12, 0x3456);
                e.register_double(0x00ec_b562, |_, _| Ret {
                    eax: 0x42,
                    ..Ret::default()
                });

                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpbvtreestreamagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{streaming_ops, HAVOK};

    #[test]
    fn static_reversed_penetrations() {
        Diff::new(entry!(
            0x00d2_e970,
            streaming_ops::hkpbvtreestreamagent::static_reversed_penetrations(Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let output = e.mem.alloc(0x1000);
            e.register_double(0x00d3_12f0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![0x1100u32, 0x1200u32, 0x1300u32, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn static_reversed_closest_points() {
        Diff::new(entry!(
            0x00d2_e9b0,
            streaming_ops::hkpbvtreestreamagent::static_reversed_closest_points(Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let output = e.mem.alloc(0x1000);
            e.register_double(0x00d3_1110, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![0x1100u32, 0x1200u32, 0x1300u32, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reversed_tree_penetrations() {
        Diff::new(entry!(
            0x00d2_ebb0,
            streaming_ops::hkpbvtreestreamagent::reversed_tree_penetrations(
                Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let output = e.mem.alloc(0x1000);
            e.register_double(0x00d2_dd30, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![0x2100u32, 0x1100u32, 0x1200u32, 0x1300u32, output].to_vec()
        })
        .goes_by_address(&[0x00d2_dd30])
        .run()
        .assert_same();
    }

    #[test]
    fn reversed_tree_closest_points() {
        Diff::new(entry!(
            0x00d2_ebf0,
            streaming_ops::hkpbvtreestreamagent::reversed_tree_closest_points(
                Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let output = e.mem.alloc(0x1000);
            e.register_double(0x00d2_dd50, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![0x2100u32, 0x1100u32, 0x1200u32, 0x1300u32, output].to_vec()
        })
        .goes_by_address(&[0x00d2_dd50])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_bv_tree_stream_agent_process_collision() {
        Diff::new(entry!(0x00d2_ec50, streaming_ops::hkpbvtreestreamagent::hkp_symmetric_agent_linear_cast_bv_tree_stream_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let output = e.mem.alloc(0x3080);
let point=e.mem.alloc(0x30); e.mem.set_u32(output,point);
for i in 0..3{e.mem.set_u32(0x010c_4c00+4*i,0x8000_0000);}
e.register_double(0x00d2_df90, |e,a| {
let at=e.mem.u32(a[4]);
e.mem.set_f32(at,3.0);
e.mem.set_f32(at+0x10,1.0);
e.mem.set_f32(at+0x1c,-0.5);
e.mem.set_u32(a[4],at+0x30);
Ret::default()
});

                args![0x2100u32, 0x1100u32, 0x1200u32, 0x1300u32, output].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_shape_collection_agent_get_penetrations() {
        Diff::new(entry!(0x00d2_ed90, streaming_ops::hkpbvtreestreamagent::hkp_symmetric_agent_linear_cast_shape_collection_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let output = e.mem.alloc(0x1000);
                e.register_double(0x00d4_3cd0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![0x2100u32, 0x1100u32, 0x1200u32, 0x1300u32, output].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_shape_collection_agent_get_closest_points() {
        Diff::new(entry!(0x00d2_edd0, streaming_ops::hkpbvtreestreamagent::hkp_symmetric_agent_linear_cast_shape_collection_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let output = e.mem.alloc(0x1000);
                e.register_double(0x00d4_3880, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![0x2100u32, 0x1100u32, 0x1200u32, 0x1300u32, output].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_shape_collection_agent_process_collision() {
        Diff::new(entry!(0x00d2_ee10, streaming_ops::hkpbvtreestreamagent::hkp_symmetric_agent_linear_cast_shape_collection_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let output = e.mem.alloc(0x3080);
let point=e.mem.alloc(0x30); e.mem.set_u32(output,point);
for i in 0..3{e.mem.set_u32(0x010c_4c00+4*i,0x8000_0000);}
e.register_double(0x00d4_37a0, |e,a| {
let at=e.mem.u32(a[4]);
e.mem.set_f32(at,3.0);
e.mem.set_f32(at+0x10,1.0);
e.mem.set_f32(at+0x1c,-0.5);
e.mem.set_u32(a[4],at+0x30);
Ret::default()
});

                args![0x2100u32, 0x1100u32, 0x1200u32, 0x1300u32, output].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpconstraintdatacloningutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streaming_ops;

    #[test]
    fn hkp_limited_hinge_constraint_data_atoms_assign() {
        Diff::new(entry!(0x00d8_5a20, streaming_ops::hkpconstraintdatacloningutil::hkp_limited_hinge_constraint_data_atoms_assign(Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let dest = e.mem.alloc(0xd0);
                let source = e.mem.alloc(0xd0);
                for i in 0..52 {
                    e.mem.set_u32(source + 4 * i, i + 1);
                }
                e.register_double(0x00d8_5300, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![dest, source].to_vec()
            })
            .goes_by_address(&[0x00d8_5300]).run()
            .assert_same();
    }

    #[test]
    fn assign_constraint_atom_tail() {
        Diff::new(entry!(0x00d8_5af0, streaming_ops::hkpconstraintdatacloningutil::assign_constraint_atom_tail(Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let dest = e.mem.alloc(0xd0);
                let source = e.mem.alloc(0xd0);
                for i in 0..52 {
                    e.mem.set_u32(source + 4 * i, i + 1);
                }
                e.register_double(0x00d8_5300, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![dest, source].to_vec()
            })
            .goes_by_address(&[0x00d8_5300]).run()
            .assert_same();
    }
}

mod support_96_forward_four_arguments {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{streaming_ops, HAVOK};

    #[test]
    fn forward_four_arguments() {
        Diff::new(entry!(0x00d9_2200, streaming_ops::support_96_forward_four_arguments::forward_four_arguments(u32, Ptr, u32, u32, u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let holder = e.mem.alloc(4);
                let obj = e.mem.alloc(8);
                let vt = e.mem.alloc(48);
                e.mem.set_u32(holder, obj);
                e.mem.set_u32(obj, vt);
                e.mem.set_u32(vt + 32, 0x0900_0004);
                e.register_double(0x0900_0004, |_, _| Ret {
                    eax: 0x4211,
                    ..Ret::default()
                });

                args![0u32, holder, 3u32, 5u32, 7u32, 9u32, 11u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn report_held_object() {
        Diff::new(entry!(0x00d9_2230, streaming_ops::support_96_forward_four_arguments::report_held_object(u32, Ptr, u32, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let holder = e.mem.alloc(4);
                let obj = e.mem.alloc(8);
                let vt = e.mem.alloc(48);
                e.mem.set_u32(holder, obj);
                e.mem.set_u32(obj, vt);
                e.mem.set_u32(vt + 12, 0x0900_0004);
                e.register_double(0x0900_0004, |_, _| Ret {
                    eax: 0x4211,
                    ..Ret::default()
                });

                args![0u32, holder, 0u32, obj].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn forward_two_floats() {
        Diff::new(entry!(0x00d9_2270, streaming_ops::support_96_forward_four_arguments::forward_two_floats(u32, Ptr, f32, f32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let holder = e.mem.alloc(4);
                let obj = e.mem.alloc(8);
                let vt = e.mem.alloc(48);
                e.mem.set_u32(holder, obj);
                e.mem.set_u32(obj, vt);
                e.mem.set_u32(vt + 40, 0x0900_0004);
                e.register_double(0x0900_0004, |_, _| Ret {
                    eax: 0x4211,
                    ..Ret::default()
                });

                args![0u32, holder, 0.25f32, 1.5f32, 9u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpsymmetricagentlinearcast {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{streaming_ops, HAVOK};

    #[test]
    fn hkp_symmetric_agent_flip_body_collector_add_cd_body_pair() {
        Diff::new(entry!(0x00da_7150, streaming_ops::hkpsymmetricagentlinearcast::hkp_symmetric_agent_flip_body_collector_add_cd_body_pair(Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let collector = e.mem.alloc(12);
                let target = e.mem.alloc(8);
                let vt = e.mem.alloc(8);
                e.mem.set_u32(collector + 8, target);
                e.mem.set_u32(target, vt);
                e.mem.set_u32(vt + 4, 0x0900_0010);
                e.register_double(0x0900_0010, |e, a| {
                    e.mem.set_u8(a[0] + 4, 1);
                    Ret::default()
                });
                args![collector, 0x100u32, 0x200u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkversionpatchmanager {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{streaming_ops, HAVOK};

    #[test]
    fn validate_patch_names() {
        Diff::new(entry!(0x00db_7cb0, streaming_ops::hkversionpatchmanager::validate_patch_names(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2,3,4])]).setup(|e, case| {
                let patch = e.mem.alloc(16);
                let mode=case.word(0);
e.mem.set_u32(patch,if mode==0 || mode==4 {0} else {0x4444});
e.mem.set_u32(patch+4,if mode==2 {0} else {0x1234});
                e.mem.set_u32(patch + 8, if mode<=1 {u32::MAX} else {1});
                e.mem.set_u32(patch + 12, if mode==2 {u32::MAX} else {2});
                args![patch].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkbinarytagfilewriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streaming_ops;

    #[test]
    fn writer_worth_writing_data_object_value() {
        Diff::new(entry!(0x00db_e980, streaming_ops::hkbinarytagfilewriter::writer_worth_writing_data_object_value(Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let value = e.mem.alloc(8);
                let writer = e.mem.alloc(8);
                e.register_double(0x00db_a920, |_, _| Ret {
                    eax: 2,
                    ..Ret::default()
                });
                e.register_double(0x00db_a990, |_, _| Ret {
                    eax: 13,
                    ..Ret::default()
                });

                args![writer, value].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn writer_worth_writing_data_array_value() {
        Diff::new(entry!(0x00db_eab0, streaming_ops::hkbinarytagfilewriter::writer_worth_writing_data_array_value(Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let value = e.mem.alloc(8);
                let writer = e.mem.alloc(8);
                e.register_double(0x00db_ac40, |_, _| Ret {
                    eax: 2,
                    ..Ret::default()
                });
                e.register_double(0x00db_ac90, |_, _| Ret {
                    eax: 13,
                    ..Ret::default()
                });

                args![writer, value].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdataobjectutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streaming_ops;
    use engine_typed::havok::streaming_ops::layouts::HkClassMember;

    #[test]
    fn assign_enumerated_member() {
        Diff::new(entry!(
            0x00dc_1bf0,
            streaming_ops::hkdataobjectutil::assign_enumerated_member(
                u32,
                Ptr<HkClassMember>,
                Ptr,
                u32,
            ) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0x18, 0x1f, 3])])
        .setup(|e, case| {
            let member = e.mem.alloc(0x20);
            let value = e.mem.alloc(8);
            let target = e.mem.alloc(8);
            e.mem.set_u8(member + 12, case.word(0) as u8);
            e.mem.set_u32(member + 8, 1);
            e.register_double(0x00db_a990, |_, _| Ret {
                eax: 42,
                ..Ret::default()
            });
            e.register_double(0x00d8_6bc0, |e, a| {
                e.mem.set_u32(a[1], a[2]);
                Ret::default()
            });
            args![target, member, value, 0u32].to_vec()
        })
        .goes_by_address(&[0x00db_a990, 0x00d8_6bc0])
        .run()
        .assert_same();
    }
}

mod support_102_hkp_mopp_bv_tree_shape_finish_loaded_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streaming_ops;

    #[test]
    fn hkp_mopp_bv_tree_shape_finish_loaded_object() {
        Diff::new(entry!(0x00df_b290, streaming_ops::support_102_hkp_mopp_bv_tree_shape_finish_loaded_object::hkp_mopp_bv_tree_shape_finish_loaded_object(Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = e.mem.alloc(0x100) + 0x10;
                e.mem.set_u32(this + 12, 0x3456);
                e.register_double(0x00df_b2d0, |_, _| Ret {
                    eax: 0x42,
                    ..Ret::default()
                });

                args![this, 1u32].to_vec()
            })
            .goes_by_address(&[0x00df_b2d0]).run()
            .assert_same();
    }
}

mod hkgpmesh {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streaming_ops;

    #[test]
    fn hkgp_mesh_internals_simple_collector_add_leaf() {
        Diff::new(entry!(0x00e2_37b0, streaming_ops::hkgpmesh::hkgp_mesh_internals_simple_collector_add_leaf(Ptr, Ptr) -> f32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, 0x3131);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let collector = e.mem.alloc(16);
                let data = e.mem.alloc(8);
                e.mem.set_u32(collector + 4, data);
                e.mem.set_u32(collector + 12, 2);
                let node = e.mem.alloc(0x30);
                e.mem.set_u32(node + 0x20, 0x1234);
                args![collector, node].to_vec()
            })
            .goes_by_address(&[0x00c8_5750]).run()
            .assert_same();
    }
}

mod forwarded_words {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_core::AbiFn;
    use engine_typed::havok::streaming_ops::forwarded_words::*;
    #[test]
    fn check_forward_inner_arguments() {
        Diff::new((0x00d2_7200, forward_inner_arguments as AbiFn))
            .setup(|e, _| {
                let object = e.mem.alloc(64) + 8;
                let receiver = e.mem.alloc(8);
                let table = e.mem.alloc(80);
                e.mem.set_u32(object + 24, receiver);
                e.mem.set_u32(receiver, table);
                e.mem.set_u32(table + 16, 0x0900_0004);
                e.register_double(0x0900_0004, |_, a| Ret {
                    eax: a[1],
                    ..Ret::default()
                });
                vec![object, 3, 5, 7, 9]
            })
            .run()
            .assert_same();
    }
    #[test]
    fn check_supporting_vertex() {
        Diff::new((0x00e2_2470, supporting_vertex as AbiFn))
            .setup(|e, _| {
                let object = e.mem.alloc(64) + 8;
                let receiver = e.mem.alloc(8);
                let table = e.mem.alloc(80);
                e.mem.set_u32(object + 4, receiver);
                e.mem.set_u32(receiver, table);
                e.mem.set_u32(table + 8, 0x0900_0004);
                e.register_double(0x0900_0004, |_, a| Ret {
                    eax: a[1],
                    ..Ret::default()
                });
                vec![object, 3, 5, 7, 9]
            })
            .run()
            .assert_same();
    }
    #[test]
    fn check_forward_handler_arguments() {
        Diff::new((0x00dd_ca00, forward_handler_arguments as AbiFn))
            .setup(|e, _| {
                let object = e.mem.alloc(64) + 8;
                let receiver = e.mem.alloc(8);
                let table = e.mem.alloc(80);
                e.mem.set_u32(object - 8, receiver);
                e.mem.set_u32(receiver, table);
                e.mem.set_u32(table + 28, 0x0900_0004);
                e.register_double(0x0900_0004, |_, a| Ret {
                    eax: a[1],
                    ..Ret::default()
                });
                vec![object, 3, 5, 7, 9]
            })
            .run()
            .assert_same();
    }
    #[test]
    fn check_forward_with_process_id() {
        Diff::new((0x00dd_cab0, forward_with_process_id as AbiFn))
            .setup(|e, _| {
                let object = e.mem.alloc(64) + 8;
                let receiver = e.mem.alloc(8);
                let table = e.mem.alloc(80);
                e.mem.set_u32(object - 8, receiver);
                e.mem.set_u32(receiver, table);
                e.mem.set_u32(table + 52, 0x0900_0004);
                e.register_double(0x0900_0004, |_, a| Ret {
                    eax: a[1],
                    ..Ret::default()
                });
                e.map(0x0126_9000, 0x1000);
                e.set_global(0x0126_9cdc, 1234u32);
                vec![object, 3, 5, 7, 9]
            })
            .run()
            .assert_same();
    }
    #[test]
    fn check_forward_handler_slot_sixteen() {
        Diff::new((0x00dd_cad0, forward_handler_slot_sixteen as AbiFn))
            .setup(|e, _| {
                let object = e.mem.alloc(64) + 8;
                let receiver = e.mem.alloc(8);
                let table = e.mem.alloc(80);
                e.mem.set_u32(object - 8, receiver);
                e.mem.set_u32(receiver, table);
                e.mem.set_u32(table + 64, 0x0900_0004);
                e.register_double(0x0900_0004, |_, a| Ret {
                    eax: a[1],
                    ..Ret::default()
                });
                vec![object, 3, 5, 7, 9]
            })
            .run()
            .assert_same();
    }
    #[test]
    fn check_forward_handler_slot_seventeen() {
        Diff::new((0x00dd_cae0, forward_handler_slot_seventeen as AbiFn))
            .setup(|e, _| {
                let object = e.mem.alloc(64) + 8;
                let receiver = e.mem.alloc(8);
                let table = e.mem.alloc(80);
                e.mem.set_u32(object - 8, receiver);
                e.mem.set_u32(receiver, table);
                e.mem.set_u32(table + 68, 0x0900_0004);
                e.register_double(0x0900_0004, |_, a| Ret {
                    eax: a[1],
                    ..Ret::default()
                });
                vec![object, 3, 5, 7, 9]
            })
            .run()
            .assert_same();
    }
    #[test]
    fn check_print_formatted_arguments() {
        Diff::new((0x00cc_0410, print_formatted_arguments as AbiFn))
            .setup(|e, _| {
                let stream = e.mem.alloc(12);
                e.mem.set_u32(stream + 8, 0x55);
                e.register_double(0x00cb_0f50, |e, a| {
                    let v = e.mem.u32(a[3] + 4);
                    e.mem.set_u32(a[0], v);
                    Ret::default()
                });
                e.register_double(0x00cc_0080, |_, _| Ret::default());
                vec![stream, 0x4444, 7, 8]
            })
            .run()
            .assert_same();
    }
}
