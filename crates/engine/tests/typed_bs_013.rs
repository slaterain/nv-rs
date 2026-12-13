//! Differential fixtures adapted from the corresponding engine-bs unit tests.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
mod bspsysmultitargetemitterctlr_cases {
    use super::*;
    use engine_typed::particles::{bspsysmultitargetemitterctlr, PARTICLES};
    const LINK_OBJECT_TARGET_00C1C0E0: u32 = 0x00c1_c0e0;
    const BASE_CONSTRUCTOR_00C1C390: u32 = 0x00c1_c390;
    const BASE_DESTRUCTOR_00C1C300: u32 = 0x00c1_c300;
    const NI_NEW: u32 = 0x00aa_13e0;
    const NI_DELETE: u32 = 0x00aa_1460;
    const NI_ALLOC: u32 = 0x00aa_1070;
    const NI_FREE: u32 = 0x00aa_10f0;
    const EMITTER_CTLR_LOAD_BINARY: u32 = 0x00c1_bdf0;
    const STREAM_LOAD_SHORT_00A30370: u32 = 0x00a3_0370;
    const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
    const FLOAT_MAX: u32 = 0x010c_2d4c;
    const DOUBLE_ZERO: u32 = 0x0101_2060;
    const MATH_00EC9130: u32 = 0x00ec_9130;
    const GET_BIRTH_RATE_INTERPOLATOR: u32 = 0x0063_9b60;
    const AGES_ADD_00C1C240: u32 = 0x00c1_c240;
    const MAX_PER_TARGET: u32 = 0x011a_fa9c;
    const EMITTER_CTLR_COPY_MEMBERS: u32 = 0x00c1_bd30;
    const EMITTER_CTLR_PROCESS_CLONE: u32 = 0x00c1_bdc0;
    const EMITTER_CTLR_REGISTER_STREAMABLES: u32 = 0x00c1_be10;
    const EMITTER_CTLR_SAVE_BINARY: u32 = 0x00c1_be40;
    const EMITTER_CTLR_IS_EQUAL: u32 = 0x00c1_be60;
    const EMITTER_CTLR_GET_VIEWER_STRINGS: u32 = 0x00c1_ce70;
    const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
    const STREAM_SAVE_SHORT: u32 = 0x00a3_03a0;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
    const NI_GET_VIEWER_STRING_SHORT: u32 = 0x00a7_d490;
    const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
    const RTTI: u32 = 0x0120_3340;
    use bspsysmultitargetemitterctlr::BSPSysMultiTargetEmitterCtlr;
    mod tests {
        use super::*;

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_link_object_matches() {
            Diff::new(entry!(
                0x00c5_cc90,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_link_object(
                    Ptr, Ptr
                )
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                e.register(LINK_OBJECT_TARGET_00C1C0E0, |_, _| Ret::default());

                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c5cea0_matches() {
            Diff::new(entry!(0x00c5_cea0,bspsysmultitargetemitterctlr::fn_00c5cea0(Ptr) -> u32))
                .family(&PARTICLES)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod emitter_tests {
        use super::*;
        fn word(value: u32) -> Ret {
            Ret {
                eax: value,
                ..Ret::default()
            }
        }
        fn controller(e: &mut Engine) -> (Ptr<C>, u32, u32) {
            globals(e);
            let this = e.new_object::<C>();
            let master = e.mem.alloc(0xe0);
            e.mem.set_u16(master + 0xb8, 1);
            let particles = e.mem.alloc(0x70);
            e.mem.set_f32(particles + 0x64, 7.0);
            let node = e.mem.alloc(0xc);
            e.mem.set_u32(node + 8, particles);
            e.mem.set_u32(master + 0xac, node);
            e.mem.set_u32(master + 0xc0, node);
            e.set(this, C::pMasterParticleSystem, master);
            let target = e.mem.alloc(0xe0);
            e.mem.set_f32(target + 0xd4, 0.5);
            e.set(this, C::m_pkTarget, target);
            let emitter = e.mem.alloc(0x60);
            let mut slots = vec![0u32; 0xb0 / 4];
            slots[0xa4 / 4] = EMITTER_EMIT;
            slots[0xac / 4] = EMITTER_SET_SYSTEM;
            e.put_vtable(0x0002_0000, &slots);
            e.mem.set_u32(emitter, 0x0002_0000);
            e.mem.set_f32(emitter + 0x50, 3.0);
            e.mem.set_u32(emitter + 0x54, 0x4444);
            e.set(this, C::m_pkModifier, emitter);
            e.set(this, C::m_uFlags, 8);
            e.set(this, C::usMaxFullEmitters, 3);
            let interpolator = e.mem.alloc(0x10);
            let mut slots = vec![0u32; 0xa0 / 4];
            slots[0x9c / 4] = INTERPOLATOR_RATE;
            e.put_vtable(0x0002_1000, &slots);
            e.mem.set_u32(interpolator, 0x0002_1000);
            e.register_double(GET_BIRTH_RATE_INTERPOLATOR, move |_, _| word(interpolator));
            e.register(INTERPOLATOR_RATE, |e, a| {
                assert_eq!(a[1], 0);
                e.mem.set_f32(a[3], 10.0);
                word(1)
            });
            e.register(MATH_00EC9130, |_, a| {
                let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                let y = f64::from_bits(u64::from(a[2]) | u64::from(a[3]) << 32);
                st0(x % y)
            });
            e.register(AGES_ADD_00C1C240, |_, _| Ret::default());
            e.register(EMITTER_SET_SYSTEM, |_, _| Ret::default());
            e.register(EMITTER_EMIT, |e, a| {
                assert_eq!(e.mem.f32(a[0] + 0x50), 7.0);
                Ret::default()
            });
            (this, emitter, particles)
        }
        type C = BSPSysMultiTargetEmitterCtlr;
        const INTERPOLATOR_RATE: u32 = 0x0001_0010;
        const EMITTER_SET_SYSTEM: u32 = 0x0001_0020;
        const EMITTER_EMIT: u32 = 0x0001_0030;

        fn st0(value: f64) -> Ret {
            Ret {
                st0: value,
                ..Ret::default()
            }
        }
        fn globals(e: &mut Engine) {
            e.map(0x010c_2000, 0x1000);
            e.set_global(FLOAT_MAX, f32::MAX);
            e.map(0x0101_2000, 0x100);
            e.set_global(DOUBLE_ZERO, 0.0f64);
            e.map(0x011a_f000, 0x1000);
            e.set_global(MAX_PER_TARGET, 100u16);
        }

        #[test]
        fn fn_00c5c400_matches() {
            Diff::new(entry!(
                0x00c5_c400,
                bspsysmultitargetemitterctlr::fn_00c5c400(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                )
                    -> Ptr<BSPSysMultiTargetEmitterCtlr>
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let this = e.new_object::<C>();
                e.mem.write(this.addr() + 0x5c, &[0xcd; 8]);
                e.register(BASE_CONSTRUCTOR_00C1C390, |_, _| Ret::default());
                e.register(BASE_DESTRUCTOR_00C1C300, |_, _| Ret::default());
                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5c440_matches() {
            Diff::new(entry!(
                0x00c5_c440,
                bspsysmultitargetemitterctlr::fn_00c5c440(Ptr<BSPSysMultiTargetEmitterCtlr>)
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let this = e.new_object::<C>();
                e.mem.write(this.addr() + 0x5c, &[0xcd; 8]);
                e.register(BASE_CONSTRUCTOR_00C1C390, |_, _| Ret::default());
                e.register(BASE_DESTRUCTOR_00C1C300, |_, _| Ret::default());

                e.set(this, C::pMasterParticleSystem, 5);
                e.mem.set_u32(this.addr(), 0);

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_update_matches() {
            Diff::new(entry!(
                0x00c5_c470,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_update(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    Ptr,
                )
            ))
            .goes_by_address(&[0x00c5_c790])
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, c| {
                let (this, _, _) = controller(e);
                let master = e.get(this, C::pMasterParticleSystem);
                if c.word(0) == 0 {
                    e.mem.set_u16(master + 0xb8, 0);
                } else {
                    e.set(this, C::m_fStartTime, (-f32::MAX).to_bits());
                    e.set(this, C::m_fLastTime, 1.0f32.to_bits());
                    e.set(this, C::m_fFrequency, 1.0f32.to_bits());
                    e.set(this, C::m_fHiKeyTime, 4.0f32.to_bits());
                    e.set(this, C::m_fLastScaledTime, 0.25f32.to_bits());
                }
                let time = e.mem.alloc(4);
                e.mem.set_f32(time, 2.0);

                args![this, time].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_emit_particles_matches() {
            Diff::new(entry!(
                0x00c5_c790,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_emit_particles(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    f32,
                    f32,
                    f32,
                    f32,
                    f32,
                    f32,
                )
            ))
            .goes_by_address(&[0x00c5_ce40])
            .setup(|e, _| {
                let (this, _, _) = controller(e);
                e.register(AGES_ADD_00C1C240, |e, a| {
                    let value = e.mem.u32(a[1]);
                    let used = e.mem.u32(a[0] + 8);
                    e.mem.set_u32(0x0003_0000 + 4 * used, value);
                    e.mem.set_u32(a[0] + 8, used + 1);
                    Ret::default()
                });
                e.map(0x0003_0000, 0x100);
                args![this, 1.25f32, 1.0f32, 0.25f32, 0.0f32, 4.0f32, 10.0f32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5cbb0_matches() {
            Diff::new(
                entry!(0x00c5_cbb0,bspsysmultitargetemitterctlr::fn_00c5cbb0() -> Ptr<BSPSysMultiTargetEmitterCtlr>),
            )
            .family(&PARTICLES)
            .setup(|e, _| {
                let block = e.mem.alloc(0x64);
                e.register_double(NI_NEW, move |_, _a| word(block));
                e.register(BASE_CONSTRUCTOR_00C1C390, |_, _| Ret::default());
                args![].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_load_binary_matches() {
            Diff::new(entry!(
                0x00c5_cc30,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_load_binary(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    Ptr,
                )
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let this = e.new_object::<C>();
                e.register(EMITTER_CTLR_LOAD_BINARY, |_, _| Ret::default());
                e.register(STREAM_LOAD_SHORT_00A30370, |e, a| {
                    e.mem.set_u16(a[1], 0);
                    Ret::default()
                });
                e.register(STREAM_RESOLVE_LINK_ID, |_, _| word(0x9000));
                args![this, 0x500u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00c5_ce10,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_scalar_deleting_destructor(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    u32,
                )
                    -> Ptr<
                    BSPSysMultiTargetEmitterCtlr,
                >
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let this = e.new_object::<C>();
                e.register(BASE_DESTRUCTOR_00C1C300, |_, _| Ret::default());
                e.register(NI_DELETE, |_, _| Ret::default());

                args![this, 1u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5ce40_matches() {
            Diff::new(entry!(0x00c5_ce40,bspsysmultitargetemitterctlr::fn_00c5ce40(Ptr) -> u32))
                .family(&PARTICLES)
                .setup(|e, _| {
                    let master = e.mem.alloc(0xe0);
                    let second = e.mem.alloc(0xc);
                    e.mem.set_u32(second + 8, 0x22);
                    let first = e.mem.alloc(0xc);
                    e.mem.set_u32(first, second);
                    e.mem.set_u32(first + 8, 0x11);
                    e.mem.set_u32(master + 0xac, first);
                    e.mem.set_u32(master + 0xc0, first);
                    args![master].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c1beb0_matches() {
            Diff::new(entry!(
                0x00c1_beb0,
                bspsysmultitargetemitterctlr::fn_00c1beb0(Ptr, u32)
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let set = e.mem.alloc(0xc);
                let old = e.mem.alloc(8);
                e.mem.set_f32(old, 1.5);
                e.mem.set_u32(old + 4, 0x7f80_0001);
                e.mem.set_u32(set, old);
                e.mem.set_u32(set + 4, 2);
                e.mem.set_u32(set + 8, 2);
                e.register(NI_ALLOC, |e, a| word(e.mem.alloc(a[0])));
                e.register(NI_FREE, |_, _| Ret::default());

                args![set, 4u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod n068_tests {
        use super::*;
        use std::cell::RefCell;
        use std::rc::Rc;
        fn logged(e: &mut Engine, log: &Log, address: u32, eax: u32) {
            let log = log.clone();
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                eax.into_ret()
            });
        }
        fn controller(e: &mut Engine, master: u32, most: u16) -> Controller {
            let this = e.new_object::<BSPSysMultiTargetEmitterCtlr>();
            e.set(
                this,
                BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem,
                master,
            );
            e.set(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters, most);
            this
        }
        type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
        type Controller = Ptr<BSPSysMultiTargetEmitterCtlr>;

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_create_clone_matches() {
            Diff::new(entry!(
                0x00c5_ca90,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_create_clone(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    u32,
                )
                    -> Ptr<
                    BSPSysMultiTargetEmitterCtlr,
                >
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, BASE_CONSTRUCTOR_00C1C390, 0);
                logged(e, &log, EMITTER_CTLR_COPY_MEMBERS, 0);
                let block = e.mem.alloc(0x64);
                e.mem.write(block, &[0xab; 0x64]);
                logged(e, &log, NI_NEW, block);
                let this = controller(e, 0x7000, 12);
                args![this, 0x5555u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_process_clone_matches() {
            Diff::new(entry!(
                0x00c5_cb50,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_process_clone(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    u32,
                )
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, EMITTER_CTLR_PROCESS_CLONE, 0);
                let this = controller(e, 0x7000, 1);
                let clone = controller(e, 0x7000, 1);
                e.register_double(CLONE_MAP_LOOKUP, move |e, a| {
                    if a[1] == this.addr() {
                        e.mem.set_u32(a[2], clone.addr());
                        return 1u32.into_ret();
                    }
                    if a[1] == 0x7000 {
                        e.mem.set_u32(a[2], 0x7100);
                        return 1u32.into_ret();
                    }
                    0u32.into_ret()
                });
                let cloning = e.mem.alloc(8);
                e.mem.set_u32(cloning, 0x9900);
                args![this, cloning].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_register_streamables_matches() {
            Diff::new(entry!(
                0x00c5_ccb0,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_register_streamables(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    Ptr,
                )
                    -> bool
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, EMITTER_CTLR_REGISTER_STREAMABLES, 0x300);
                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_save_binary_matches() {
            Diff::new(entry!(
                0x00c5_cce0,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_save_binary(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    Ptr,
                )
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, EMITTER_CTLR_SAVE_BINARY, 0);
                logged(e, &log, STREAM_SAVE_SHORT, 0);
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 0x30, 0x0040_6500);
                logged(e, &log, 0x0040_6500, 0);
                let stream = e.mem.alloc(4);
                e.mem.set_u32(stream, vtable);
                let this = controller(e, 0x7000, 3);
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_is_equal_matches() {
            Diff::new(entry!(
                0x00c5_cd20,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_is_equal(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                )
                    -> bool
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, EMITTER_CTLR_IS_EQUAL, 1);
                let this = controller(e, 0x7000, 3);
                let same = controller(e, 0x7000, 3);
                let _other_master = controller(e, 0x7001, 3);
                let _other_most = controller(e, 0x7000, 4);
                args![this, same].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c5_cd80,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_get_viewer_strings(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    Ptr,
                )
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, EMITTER_CTLR_GET_VIEWER_STRINGS, 0);
                e.map(RTTI, 4);
                e.set_global::<u32>(RTTI, 0x0101_0000);
                e.register(NI_GET_VIEWER_STRING, |_, a| (a[0] + 1).into_ret());
                e.register(NI_GET_VIEWER_STRING_POINTER, |_, a| {
                    (a[0] + a[1]).into_ret()
                });
                e.register(NI_GET_VIEWER_STRING_SHORT, |_, a| (a[0] + a[1]).into_ret());
                let l = log.clone();
                e.register_double(VIEWER_STRINGS_ADD, move |e, a| {
                    l.borrow_mut().push((0, vec![a[0], e.mem.u32(a[1])]));
                    Ret::default()
                });
                let this = controller(e, 0x7000, 3);
                args![this, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bspsyssimplecolormodifier_cases {
    use super::*;
    use engine_typed::particles::{bspsyssimplecolormodifier, PARTICLES};
    const LINK_OBJECT_TARGET_00C31650: u32 = 0x00c3_1650;
    const REGISTER_STREAMABLES_TARGET_00C31670: u32 = 0x00c3_1670;
    const FADE_IN: u32 = 0x48;
    const PSYS_MODIFIER_CONSTRUCT: u32 = 0x00c3_1720;
    const PSYS_MODIFIER_DESTRUCT: u32 = 0x00c3_1750;
    const PSYS_MODIFIER_COPY_MEMBERS: u32 = 0x00c3_1780;
    const PSYS_MODIFIER_LOAD_BINARY: u32 = 0x00c3_18b0;
    const STREAM_READ_FLOAT: u32 = 0x00a2_6df0;
    const COLOR_A_LOAD_BINARY: u32 = 0x00a6_9800;
    const NI_ALLOCATE: u32 = 0x00aa_13e0;
    const NI_SIZED_DELETE: u32 = 0x00aa_1460;
    const PSYS_MODIFIER_SAVE_BINARY: u32 = 0x00c3_1950;
    const PSYS_MODIFIER_IS_EQUAL: u32 = 0x00c3_1830;
    const PSYS_MODIFIER_GET_VIEWER_STRINGS: u32 = 0x00c3_19e0;
    const STREAM_SAVE_FLOAT: u32 = 0x00a3_da50;
    const COLOR_A_SAVE_BINARY: u32 = 0x00a6_98a0;
    const COLOR_A_EQUAL: u32 = 0x004a_4cc0;
    const COLOR_A_GET_VIEWER_STRING: u32 = 0x00a6_9720;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
    const RTTI: u32 = 0x0120_4390;
    const PERCENT_SCALE: u32 = 0x0101_7a40;
    mod tests {
        use super::*;

        #[test]
        fn fn_00c60910_matches() {
            Diff::new(entry!(
                0x00c6_0910,
                bspsyssimplecolormodifier::fn_00c60910(Ptr, Ptr)
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                e.register(LINK_OBJECT_TARGET_00C31650, |_, _| Ret::default());

                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c60930_matches() {
            Diff::new(entry!(0x00c6_0930,bspsyssimplecolormodifier::fn_00c60930(Ptr, Ptr) -> u8))
                .family(&PARTICLES)
                .setup(|e, _| {
                    // The double sets bit 8 too: only the low byte (AL) is the result.
                    e.register(REGISTER_STREAMABLES_TARGET_00C31670, |_, a| {
                        (0x100 | (a[1] & 1)).into_ret()
                    });
                    let argument = 0x2001u32;
                    args![0x1000u32, argument].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod constant_getter_tests {
        use super::*;
        fn logged(e: &mut Engine, log: &Log, address: u32, eax: u32) {
            let log = log.clone();
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                eax.into_ret()
            });
        }
        type Log = std::rc::Rc<std::cell::RefCell<Vec<(u32, Vec<u32>)>>>;

        #[test]
        fn fn_00c60d40_matches() {
            Diff::new(entry!(0x00c6_0d40,bspsyssimplecolormodifier::fn_00c60d40(Ptr) -> u32))
                .family(&PARTICLES)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c60240_matches() {
            Diff::new(entry!(0x00c6_0240,bspsyssimplecolormodifier::fn_00c60240(Ptr) -> Ptr))
                .family(&PARTICLES)
                .setup(|e, _| {
                    let log = Log::default();
                    logged(e, &log, PSYS_MODIFIER_CONSTRUCT, 0);
                    let this = e.mem.alloc(0x60);
                    e.mem.write(this, &[0xaa; 0x60]);
                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c60700_matches() {
            Diff::new(entry!(
                0x00c6_0700,
                bspsyssimplecolormodifier::fn_00c60700(Ptr, Ptr, u32)
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, PSYS_MODIFIER_COPY_MEMBERS, 0);
                let this = e.mem.alloc(0x60);
                for b in 0x18..0x60 {
                    e.mem.set_u8(this + b, b as u8);
                }
                e.mem.set_u32(this + FADE_IN, 0x7f80_0001);
                let destination = e.mem.alloc(0x60);
                args![this, destination, 0x9000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c607d0_matches() {
            Diff::new(entry!(0x00c6_07d0,bspsyssimplecolormodifier::fn_00c607d0() -> Ptr))
                .family(&PARTICLES)
                .setup(|e, _| {
                    let log = Log::default();
                    let block = e.mem.alloc(0x60);
                    logged(e, &log, NI_ALLOCATE, block);
                    logged(e, &log, PSYS_MODIFIER_CONSTRUCT, 0);
                    logged(e, &log, PSYS_MODIFIER_COPY_MEMBERS, 0);
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_psys_simple_color_modifier_create_clone_matches() {
            Diff::new(entry!(0x00c6_0670,bspsyssimplecolormodifier::bs_psys_simple_color_modifier_create_clone(Ptr, u32) -> Ptr)).family(&PARTICLES).setup(|e,_|{


        let log = Log::default();
        let block = e.mem.alloc(0x60);
        logged(e, &log, NI_ALLOCATE, block);
        logged(e, &log, PSYS_MODIFIER_CONSTRUCT, 0);
        logged(e, &log, PSYS_MODIFIER_COPY_MEMBERS, 0);


        let this = e.mem.alloc(0x60);
args![this, 0x9000u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_psys_simple_color_modifier_load_binary_matches() {
            Diff::new(entry!(
                0x00c6_0850,
                bspsyssimplecolormodifier::bs_psys_simple_color_modifier_load_binary(Ptr, Ptr)
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                for address in [
                    PSYS_MODIFIER_LOAD_BINARY,
                    STREAM_READ_FLOAT,
                    COLOR_A_LOAD_BINARY,
                ] {
                    logged(e, &log, address, 0);
                }
                let this = e.mem.alloc(0x60);
                args![this, 0x5000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_simple_color_modifier_scalar_deleting_destructor_matches() {
            Diff::new(entry!(0x00c6_0d10,bspsyssimplecolormodifier::bs_psys_simple_color_modifier_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&PARTICLES).setup(|e,_|{


        let log = Log::default();
        logged(e, &log, PSYS_MODIFIER_DESTRUCT, 0);
        logged(e, &log, NI_SIZED_DELETE, 0);
args![0x5000u32, 1u32].to_vec()
}).run().assert_same();
        }
    }
    mod n068_tests {
        use super::*;
        use std::cell::RefCell;
        use std::rc::Rc;
        fn logged(e: &mut Engine, log: &Log, address: u32, eax: u32) {
            let log = log.clone();
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                eax.into_ret()
            });
        }
        fn modifier(e: &mut Engine) -> u32 {
            let this = e.mem.alloc(0x60);
            for (i, field) in (1u32..).zip([0x48, 0x4c, 0x50, 0x54, 0x58, 0x5c]) {
                e.mem.set_f32(this + field, i as f32 * 0.125);
            }
            this
        }
        type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

        #[test]
        fn bs_psys_simple_color_modifier_save_binary_matches() {
            Diff::new(entry!(
                0x00c6_0950,
                bspsyssimplecolormodifier::bs_psys_simple_color_modifier_save_binary(Ptr, Ptr)
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, PSYS_MODIFIER_SAVE_BINARY, 0);
                logged(e, &log, STREAM_SAVE_FLOAT, 0);
                logged(e, &log, COLOR_A_SAVE_BINARY, 0);
                args![0x1000u32, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_simple_color_modifier_is_equal_matches() {
            Diff::new(entry!(0x00c6_0a10,bspsyssimplecolormodifier::bs_psys_simple_color_modifier_is_equal(Ptr, u32) -> bool)).family(&PARTICLES).setup(|e,_|{


        let log = Log::default();
        logged(e, &log, PSYS_MODIFIER_IS_EQUAL, 1);
        logged(e, &log, COLOR_A_EQUAL, 1);
        let this = modifier(e);
        let other = modifier(e);
args![this, other].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_psys_simple_color_modifier_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c6_0b20,
                bspsyssimplecolormodifier::bs_psys_simple_color_modifier_get_viewer_strings(
                    Ptr, Ptr
                )
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, PSYS_MODIFIER_GET_VIEWER_STRINGS, 0);
                e.map(RTTI, 4);
                e.set_global::<u32>(RTTI, 0x0101_0000);
                e.map(PERCENT_SCALE, 8);
                e.mem.set_f64(PERCENT_SCALE, 100.0);
                e.register(NI_GET_VIEWER_STRING, |_, a| (a[0] + 1).into_ret());
                logged(e, &log, NI_GET_VIEWER_STRING_FLOAT, 0x7000);
                e.register(COLOR_A_GET_VIEWER_STRING, |_, a| (a[0] + a[1]).into_ret());
                let l = log.clone();
                e.register_double(VIEWER_STRINGS_ADD, move |e, a| {
                    l.borrow_mut().push((0, vec![a[0], e.mem.u32(a[1])]));
                    Ret::default()
                });
                let this = modifier(e);
                args![this, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bspsysstripupdatemodifier_cases {
    use super::*;
    use engine_typed::particles::{bspsysstripupdatemodifier, PARTICLES};
    const LINK_OBJECT_TARGET_00C31650: u32 = 0x00c3_1650;
    const REGISTER_STREAMABLES_TARGET_00C31670: u32 = 0x00c3_1670;
    const UPDATE_DELTA_TIME: u32 = 0x18;
    const MODIFIER_CONSTRUCT: u32 = 0x00c3_1720;
    const MODIFIER_DESTRUCT: u32 = 0x00c3_1750;
    const MODIFIER_COPY_MEMBERS: u32 = 0x00c3_1780;
    const MODIFIER_LOAD_BINARY: u32 = 0x00c3_18b0;
    const MODIFIER_SAVE_BINARY: u32 = 0x00c3_1950;
    const MODIFIER_IS_EQUAL: u32 = 0x00c3_1830;
    const MODIFIER_GET_VIEWER_STRINGS: u32 = 0x00c3_19e0;
    const STRIP_DATA_INITIALIZE_POINT: u32 = 0x00c2_5d40;
    const STRIP_DATA_POINT_TIME: u32 = 0x00c2_5de0;
    const STRIP_DATA_UPDATE_POINT: u32 = 0x00c2_6120;
    const NI_ALLOCATE: u32 = 0x00aa_13e0;
    const NI_SIZED_DELETE: u32 = 0x00aa_1460;
    const STREAM_READ_WORD: u32 = 0x00a2_6df0;
    const STREAM_SAVE_WORD: u32 = 0x00a3_da50;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
    const RTTI: u32 = 0x0120_4388;
    mod tests {
        use super::*;

        #[test]
        fn fn_00c5ff90_matches() {
            Diff::new(entry!(
                0x00c5_ff90,
                bspsysstripupdatemodifier::fn_00c5ff90(Ptr, Ptr)
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                e.register(LINK_OBJECT_TARGET_00C31650, |_, _| Ret::default());

                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5ffb0_matches() {
            Diff::new(entry!(0x00c5_ffb0,bspsysstripupdatemodifier::fn_00c5ffb0(Ptr, Ptr) -> u8))
                .family(&PARTICLES)
                .setup(|e, _| {
                    // The double sets bit 8 too: only the low byte (AL) is the result.
                    e.register(REGISTER_STREAMABLES_TARGET_00C31670, |_, a| {
                        (0x100 | (a[1] & 1)).into_ret()
                    });
                    let argument = 0x2001u32;
                    args![0x1000u32, argument].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c600f0_matches() {
            Diff::new(entry!(0x00c6_00f0,bspsysstripupdatemodifier::fn_00c600f0(Ptr) -> u32))
                .family(&PARTICLES)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod n068_tests {
        use super::*;
        use std::cell::RefCell;
        use std::rc::Rc;
        fn logged(e: &mut Engine, log: &Log, address: u32, eax: u32) {
            let log = log.clone();
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                eax.into_ret()
            });
        }
        type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

        #[test]
        fn fn_00c5fee0_matches() {
            Diff::new(entry!(0x00c5_fee0,bspsysstripupdatemodifier::fn_00c5fee0() -> Ptr))
                .family(&PARTICLES)
                .setup(|e, _| {
                    let log = Log::default();
                    logged(e, &log, MODIFIER_CONSTRUCT, 0);
                    logged(e, &log, MODIFIER_DESTRUCT, 0);
                    logged(e, &log, NI_SIZED_DELETE, 0);
                    let block = e.mem.alloc(0x1c);
                    logged(e, &log, NI_ALLOCATE, block);
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_psys_strip_update_modifier_scalar_deleting_destructor_matches() {
            Diff::new(entry!(0x00c6_00c0,bspsysstripupdatemodifier::bs_psys_strip_update_modifier_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&PARTICLES).setup(|e,_|{


        let log = Log::default();
        logged(e, &log, MODIFIER_CONSTRUCT, 0);
        logged(e, &log, MODIFIER_DESTRUCT, 0);
        logged(e, &log, NI_SIZED_DELETE, 0);
        let block = e.mem.alloc(0x1c);
        logged(e, &log, NI_ALLOCATE, block);



        e.mem.set_u32(block, 0);
args![block, 1u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_psys_strip_update_modifier_create_clone_matches() {
            Diff::new(entry!(0x00c5_fe30,bspsysstripupdatemodifier::bs_psys_strip_update_modifier_create_clone(Ptr, u32) -> Ptr)).family(&PARTICLES).setup(|e,_|{


        let log = Log::default();
        logged(e, &log, MODIFIER_CONSTRUCT, 0);
        logged(e, &log, MODIFIER_COPY_MEMBERS, 0);
        let block = e.mem.alloc(0x1c);
        logged(e, &log, NI_ALLOCATE, block);
        let this = e.mem.alloc(0x1c);
        e.mem.set_f32(this + UPDATE_DELTA_TIME, 0.5);
args![this, 0x5555u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_psys_strip_update_modifier_initialize_matches() {
            Diff::new(entry!(
                0x00c5_fd70,
                bspsysstripupdatemodifier::bs_psys_strip_update_modifier_initialize(Ptr, u32, u16)
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, STRIP_DATA_INITIALIZE_POINT, 0);
                args![0x1000u32, 0x2000u32, 0x0005_0007u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_strip_update_modifier_update_matches() {
            Diff::new(entry!(
                0x00c5_fda0,
                bspsysstripupdatemodifier::bs_psys_strip_update_modifier_update(Ptr, f32, u32)
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                e.register(STRIP_DATA_POINT_TIME, |_, a| {
                    // Point times 1.0, 2.5 and NaN.
                    [1.0f64, 2.5, f64::NAN][a[1] as usize].into_ret()
                });
                logged(e, &log, STRIP_DATA_UPDATE_POINT, 0);
                let data = e.mem.alloc(0x80);
                e.mem.set_u16(data + 0x50, 3);
                let this = e.mem.alloc(0x1c);
                e.mem.set_f32(this + UPDATE_DELTA_TIME, 0.5);
                args![this, 3.0f32, data].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5ff60_matches() {
            Diff::new(entry!(
                0x00c5_ff60,
                bspsysstripupdatemodifier::fn_00c5ff60(Ptr, Ptr)
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, MODIFIER_LOAD_BINARY, 0);
                logged(e, &log, MODIFIER_SAVE_BINARY, 0);
                logged(e, &log, STREAM_READ_WORD, 0);
                logged(e, &log, STREAM_SAVE_WORD, 0);
                args![0x1000u32, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5ffd0_matches() {
            Diff::new(entry!(
                0x00c5_ffd0,
                bspsysstripupdatemodifier::fn_00c5ffd0(Ptr, Ptr)
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, MODIFIER_LOAD_BINARY, 0);
                logged(e, &log, MODIFIER_SAVE_BINARY, 0);
                logged(e, &log, STREAM_READ_WORD, 0);
                logged(e, &log, STREAM_SAVE_WORD, 0);
                e.call(0x00c5_ff60, &args![0x1000u32, 0x6000u32]);
                args![0x1000u32, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_strip_update_modifier_is_equal_matches() {
            Diff::new(entry!(0x00c6_0000,bspsysstripupdatemodifier::bs_psys_strip_update_modifier_is_equal(Ptr, u32) -> bool)).family(&PARTICLES).setup(|e,_|{


        let log = Log::default();
        logged(e, &log, MODIFIER_IS_EQUAL, 1);
        let this = e.mem.alloc(0x1c);
        let other = e.mem.alloc(0x1c);
        e.mem.set_f32(this + UPDATE_DELTA_TIME, 0.25);
        e.mem.set_f32(other + UPDATE_DELTA_TIME, 0.25);
args![this, other].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_psys_strip_update_modifier_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c6_0050,
                bspsysstripupdatemodifier::bs_psys_strip_update_modifier_get_viewer_strings(
                    Ptr, Ptr
                )
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, MODIFIER_GET_VIEWER_STRINGS, 0);
                e.map(RTTI, 4);
                e.set_global::<u32>(RTTI, 0x0101_0000);
                e.register(NI_GET_VIEWER_STRING, |_, a| (a[0] + 1).into_ret());
                logged(e, &log, NI_GET_VIEWER_STRING_FLOAT, 0x7000);
                let l = log.clone();
                e.register_double(VIEWER_STRINGS_ADD, move |e, a| {
                    l.borrow_mut().push((0, vec![a[0], e.mem.u32(a[1])]));
                    Ret::default()
                });
                let this = e.mem.alloc(0x1c);
                e.mem.set_u32(this + UPDATE_DELTA_TIME, 0x7f80_0001);
                args![this, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsrangenode_cases {
    use super::*;
    use engine_typed::scene::{bsrangenode, SCENE};
    const BS_NI_NODE_CONSTRUCTOR: u32 = 0x00c5_f570;
    const BASE_COPY_MEMBERS: u32 = 0x00c5_fb60;
    const NI_NODE_LOAD_BINARY: u32 = 0x00a5_dd40;
    const NI_NODE_LINK_OBJECT: u32 = 0x00a5_e9d0;
    const STREAM_LOAD_BYTE: u32 = 0x00a6_43b0;
    const RANGE_CHANGED_CALLBACK: u32 = 0x0120_2e08;
    const NI_ALLOCATE: u32 = 0x00aa_13e0;
    const NI_NODE_REGISTER_STREAMABLES: u32 = 0x00a5_e5b0;
    const NI_NODE_SAVE_BINARY: u32 = 0x00a5_e880;
    const NI_NODE_IS_EQUAL: u32 = 0x00a5_e600;
    const NI_NODE_GET_VIEWER_STRINGS: u32 = 0x00a5_ea70;
    const STREAM_SAVE_BYTE: u32 = 0x00a2_9550;
    const NI_GET_VIEWER_STRING_BYTE: u32 = 0x00a7_d410;
    const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
    const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
    use bsrangenode::BSRangeNode;
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c457d0_matches() {
            Diff::new(entry!(0x00c4_57d0,bsrangenode::fn_00c457d0(Ptr) -> u32))
                .family(&SCENE)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod tests {
        use super::*;
        fn range_node(e: &mut Engine, low: u8, high: u8, flags: u32) -> Ptr<BSRangeNode> {
            let this = e.new_object::<BSRangeNode>();
            e.set(this, BSRangeNode::cMin, low);
            e.set(this, BSRangeNode::cMax, high);
            e.set(this, BSRangeNode::m_uFlags, flags);
            this
        }

        #[test]
        fn bs_range_node_constructor_matches() {
            Diff::new(entry!(
                0x00c4_50d0,
                bsrangenode::bs_range_node_constructor(Ptr<BSRangeNode>) -> Ptr<BSRangeNode>
            ))
            .family_with_doubles(&SCENE)
            .setup(|e, _| {
                e.register(BS_NI_NODE_CONSTRUCTOR, |_, _| Ret::default());
                let this = e.new_object::<BSRangeNode>();
                e.set(this, BSRangeNode::cCurrent, 9);
                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_range_node_set_current_matches() {
            Diff::new(entry!(
                0x00c4_55a0,
                bsrangenode::bs_range_node_set_current(Ptr<BSRangeNode>, u8) -> bool
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.map(RANGE_CHANGED_CALLBACK, 4);
                let this = range_node(e, 2, 4, 0x10);
                args![this, 3u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_range_node_copy_members_matches() {
            Diff::new(entry!(
                0x00c4_51b0,
                bsrangenode::bs_range_node_copy_members(Ptr<BSRangeNode>, Ptr<BSRangeNode>, Ptr)
            ))
            .family_with_doubles(&SCENE)
            .setup(|e, _| {
                e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
                e.map(RANGE_CHANGED_CALLBACK, 4);
                let this = range_node(e, 1, 3, 0);
                e.set(this, BSRangeNode::cCurrent, 7);
                let destination = range_node(e, 0, 0xff, 0);
                args![this, destination, 0x5555u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_range_node_load_binary_matches() {
            Diff::new(entry!(
                0x00c4_5220,
                bsrangenode::bs_range_node_load_binary(Ptr<BSRangeNode>, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.register(NI_NODE_LOAD_BINARY, |_, _| Ret::default());
                e.map(RANGE_CHANGED_CALLBACK, 4);
                let mut bytes = vec![9u8, 6, 5].into_iter();
                e.register_double(STREAM_LOAD_BYTE, move |e, a| {
                    e.mem.set_u8(a[1], bytes.next_back().unwrap());
                    Ret::default()
                });
                let this = range_node(e, 0, 0xff, 0);
                args![this, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c452a0_matches() {
            Diff::new(entry!(
                0x00c4_52a0,
                bsrangenode::fn_00c452a0(Ptr<BSRangeNode>, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.register(NI_NODE_LINK_OBJECT, |_, _| Ret::default());
                args![0x5000u32, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod n068_tests {
        use super::*;
        use std::cell::RefCell;
        use std::rc::Rc;
        fn logged(e: &mut Engine, log: &Log, address: u32, eax: u32) {
            let log = log.clone();
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                eax.into_ret()
            });
        }
        fn node(e: &mut Engine, low: u8, high: u8, current: u8) -> Ptr<BSRangeNode> {
            let this = e.new_object::<BSRangeNode>();
            e.set(this, BSRangeNode::cMin, low);
            e.set(this, BSRangeNode::cMax, high);
            e.set(this, BSRangeNode::cCurrent, current);
            this
        }
        type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

        #[test]
        fn bs_range_node_create_clone_matches() {
            Diff::new(entry!(
                0x00c4_5120,
                bsrangenode::bs_range_node_create_clone(Ptr<BSRangeNode>, Ptr) -> Ptr<BSRangeNode>
            ))
            .family_with_doubles(&SCENE)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, BS_NI_NODE_CONSTRUCTOR, 0);
                logged(e, &log, BASE_COPY_MEMBERS, 0);
                e.map(RANGE_CHANGED_CALLBACK, 4);
                let block = e.mem.alloc(0xb0);
                logged(e, &log, NI_ALLOCATE, block);
                let this = node(e, 2, 9, 4);
                args![this, 0x5555u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c45440_matches() {
            Diff::new(entry!(0x00c4_5440,bsrangenode::fn_00c45440() -> Ptr<BSRangeNode>))
                .family_with_doubles(&SCENE)
                .setup(|e, _| {
                    let log = Log::default();
                    logged(e, &log, BS_NI_NODE_CONSTRUCTOR, 0);
                    logged(e, &log, BASE_COPY_MEMBERS, 0);
                    e.map(RANGE_CHANGED_CALLBACK, 4);
                    let block = e.mem.alloc(0xb0);
                    logged(e, &log, NI_ALLOCATE, block);
                    let this = node(e, 2, 9, 4);
                    let _clone = e.call(0x00c4_5120, &args![this, 0x5555u32]).u32();

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c452c0_matches() {
            Diff::new(entry!(
                0x00c4_52c0,
                bsrangenode::fn_00c452c0(Ptr<BSRangeNode>, Ptr) -> bool
            ))
            .family(&SCENE)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, NI_NODE_REGISTER_STREAMABLES, 0x200);
                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_range_node_save_binary_matches() {
            Diff::new(entry!(
                0x00c4_52f0,
                bsrangenode::bs_range_node_save_binary(Ptr<BSRangeNode>, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, NI_NODE_SAVE_BINARY, 0);
                let l = log.clone();
                e.register_double(STREAM_SAVE_BYTE, move |e, a| {
                    l.borrow_mut()
                        .push((STREAM_SAVE_BYTE, vec![a[0], u32::from(e.mem.u8(a[1]))]));
                    Ret::default()
                });
                let this = node(e, 3, 7, 5);
                args![this, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_range_node_is_equal_matches() {
            Diff::new(entry!(
                0x00c4_5380,
                bsrangenode::bs_range_node_is_equal(Ptr<BSRangeNode>, Ptr<BSRangeNode>) -> bool
            ))
            .family(&SCENE)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, NI_NODE_IS_EQUAL, 1);
                let this = node(e, 1, 2, 3);
                let same = node(e, 1, 2, 3);
                args![this, same].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_range_node_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c4_54c0,
                bsrangenode::bs_range_node_get_viewer_strings(Ptr<BSRangeNode>, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, NI_NODE_GET_VIEWER_STRINGS, 0);
                e.register(NI_GET_VIEWER_STRING_BYTE, |_, a| (a[0] + a[1]).into_ret());
                e.register(NI_GET_VIEWER_STRING_BOOL, |_, a| (a[0] + a[1]).into_ret());
                let l = log.clone();
                e.register_double(VIEWER_STRINGS_ADD, move |e, a| {
                    l.borrow_mut().push((0, vec![a[0], e.mem.u32(a[1])]));
                    Ret::default()
                });
                let this = node(e, 1, 2, 3);
                e.set(this, BSRangeNode::bEnabled, 7);
                args![this, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsreference_cases {
    use super::*;
    use engine_typed::scene::{bsreference, SCENE};
    const REGISTER_STREAMABLES_TARGET_00A5D2F0: u32 = 0x00a5_d2f0;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
    const NI_ALLOCATE: u32 = 0x00aa_13e0;
    const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
    const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
    const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
    const OBJECT_BASE_STREAM_CALL: u32 = 0x00a8_9af0;
    const NI_STREAM_LOAD_C_STRING: u32 = 0x00a6_4ce0;
    const NI_STREAM_SAVE_C_STRING: u32 = 0x00a6_4160;
    const NI_STREAM_READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
    const NI_STREAM_GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
    const STREAM_SAVE_WORD: u32 = 0x0044_adf0;
    const REFERENCE_MAP_LOOKUP: u32 = 0x0085_3130;
    const NAME: u32 = 0x8;
    const NI_T_ARRAY_CONSTRUCT: u32 = 0x0068_ac40;
    const NODE_ARRAY_SET_SIZE: u32 = 0x00c4_c920;
    mod tests {
        use super::*;

        #[test]
        fn bs_node_references_register_streamables_matches() {
            Diff::new(
                entry!(0x00c6_4b70,bsreference::bs_node_references_register_streamables(Ptr, Ptr) -> u8),
            )
            .family(&SCENE)
            .setup(|e, _| {
                // The double sets bit 8 too: only the low byte (AL) is the result.
                e.register(REGISTER_STREAMABLES_TARGET_00A5D2F0, |_, a| {
                    (0x100 | (a[1] & 1)).into_ret()
                });
                let argument = 0x2001u32;
                args![0x1000u32, argument].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod n068_tests {
        use super::*;
        use std::cell::RefCell;
        use std::rc::Rc;
        fn logged(e: &mut Engine, log: &Log, address: u32, eax: u32) {
            let log = log.clone();
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                eax.into_ret()
            });
        }
        type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

        #[test]
        fn bs_reference_set_name_matches() {
            Diff::new(entry!(
                0x00c6_4780,
                bsreference::bs_reference_set_name(Ptr, u32)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, MEMORY_MANAGER_DEALLOCATE, 0);
                let block = e.mem.alloc(0x10);
                logged(e, &log, MEMORY_MANAGER_ALLOCATE, block);
                let this = e.mem.alloc(0xc);
                e.mem.set_u32(this + NAME, 0x7777);
                let name = e.mem.alloc(8);
                e.mem.set_cstr(name, b"Bip01");
                args![this, name].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c64810_matches() {
            Diff::new(entry!(0x00c6_4810,bsreference::fn_00c64810() -> u32))
                .family(&SCENE)
                .setup(|e, _| {
                    let log = Log::default();
                    logged(e, &log, NI_OBJECT_CONSTRUCT, 0);
                    logged(e, &log, NI_T_ARRAY_CONSTRUCT, 0);
                    logged(e, &log, NI_ALLOCATE, 0);
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c649f0_matches() {
            Diff::new(entry!(0x00c6_49f0,bsreference::fn_00c649f0() -> u32))
                .family(&SCENE)
                .setup(|e, _| {
                    let log = Log::default();
                    logged(e, &log, NI_OBJECT_CONSTRUCT, 0);
                    logged(e, &log, NI_T_ARRAY_CONSTRUCT, 0);
                    logged(e, &log, NI_ALLOCATE, 0);

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_reference_load_binary_matches() {
            Diff::new(entry!(
                0x00c6_48a0,
                bsreference::bs_reference_load_binary(Ptr, u32)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, NI_OBJECT_LOAD_BINARY, 0);
                e.register(NI_STREAM_LOAD_C_STRING, |e, a| {
                    e.mem.set_u32(a[1], 0x4242);
                    Ret::default()
                });
                e.register(REFERENCE_MAP_LOOKUP, |e, a| {
                    e.mem.set_u32(a[2], 0x5151);
                    1u32.into_ret()
                });
                let vtable = e.mem.alloc(0x30);
                e.mem.set_u32(vtable + 0x28, 0x0040_6200);
                logged(e, &log, 0x0040_6200, 0);
                let stream = e.mem.alloc(0x600);
                e.mem.set_u32(stream, vtable);
                let this = e.mem.alloc(0xc);
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c64930_matches() {
            Diff::new(entry!(0x00c6_4930, bsreference::fn_00c64930(Ptr, u32)))
                .family(&SCENE)
                .setup(|_e, _| args![0x1000u32, 0x2000u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c64940_matches() {
            Diff::new(entry!(0x00c6_4940,bsreference::fn_00c64940(Ptr, u32) -> bool))
                .family(&SCENE)
                .setup(|e, _| {
                    e.call(0x00c6_4930, &args![0x1000u32, 0x2000u32]);
                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_reference_save_binary_matches() {
            Diff::new(entry!(
                0x00c6_4950,
                bsreference::bs_reference_save_binary(Ptr, u32)
            ))
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, OBJECT_BASE_STREAM_CALL, 0);
                logged(e, &log, NI_STREAM_SAVE_C_STRING, 0);
                let this = e.mem.alloc(0xc);
                e.mem.set_u32(this + NAME, 0x3333);
                args![this, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_reference_is_equal_matches() {
            Diff::new(entry!(0x00c6_4980,bsreference::bs_reference_is_equal(Ptr, u32) -> bool))
                .family(&SCENE)
                .setup(|e, _| {
                    let log = Log::default();
                    logged(e, &log, NI_OBJECT_IS_EQUAL, 1);
                    let this = e.mem.alloc(0xc);
                    let other = e.mem.alloc(0xc);
                    let a = e.mem.alloc(8);
                    e.mem.set_cstr(a, b"Name");
                    let b = e.mem.alloc(8);
                    e.mem.set_cstr(b, b"nAME");
                    args![this, other].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_node_references_load_binary_matches() {
            Diff::new(entry!(
                0x00c6_4aa0,
                bsreference::bs_node_references_load_binary(Ptr, u32)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, NI_OBJECT_LOAD_BINARY, 0);
                logged(e, &log, NI_STREAM_READ_MULTIPLE_LINK_IDS, 0);
                args![0x1000u32, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_node_references_link_object_matches() {
            Diff::new(entry!(
                0x00c6_4ad0,
                bsreference::bs_node_references_link_object(Ptr, u32)
            ))
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, OBJECT_BASE_STREAM_CALL, 0);
                logged(e, &log, NODE_ARRAY_SET_SIZE, 0);
                logged(e, &log, NI_STREAM_GET_NUMBER_OF_LINK_IDS, 0);
                args![0x1000u32, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_node_references_save_binary_matches() {
            Diff::new(entry!(
                0x00c6_4b90,
                bsreference::bs_node_references_save_binary(Ptr, u32)
            ))
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, OBJECT_BASE_STREAM_CALL, 0);
                e.register(STREAM_SAVE_WORD, |_, _| Ret::default());
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 0x30, 0x0040_6400);
                logged(e, &log, 0x0040_6400, 0);
                let stream = e.mem.alloc(4);
                e.mem.set_u32(stream, vtable);
                let first = e.mem.alloc(0x20);
                e.mem.set_u32(first + 0x18, 0x1111);
                let third = e.mem.alloc(0x20);
                e.mem.set_u32(third + 0x18, 0x3333);
                let base = e.mem.alloc(0x10);
                e.mem.set_u32(base, first);
                e.mem.set_u32(base + 8, third);
                e.mem.set_u32(base + 0xc, 0x9999);
                let this = e.mem.alloc(0x18);
                e.mem.set_u32(this + 0xc, base);
                e.mem.set_u16(this + 0x14, 3);
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsscenegraph_cases {
    use super::*;
    use engine_typed::scene::bsscenegraph;
    const NO_LOD_FAR_DISTANCE_MIN: u32 = 0x0120_3124;
    const NO_LOD_FAR_DISTANCE_MAX: u32 = 0x0120_3130;
    const NO_LOD_FAR_DISTANCE_PCT: u32 = 0x0120_313c;
    const NEAR_DISTANCE: u32 = 0x0120_3148;
    const DEFAULT_FOV: u32 = 0x0120_3154;
    const AUTO_VIEW_LOW_FRAME_RATE: u32 = 0x0120_3198;
    const AUTO_VIEW_HI_FRAME_RATE: u32 = 0x0120_31a4;
    const AUTO_VIEW_MIN_DISTANCE: u32 = 0x0120_31b0;
    const MENU_FAR_DISTANCE: u32 = 0x0108_3c64;
    const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
    const HALF: u32 = 0x0101_1588;
    const ASPECT_0_75: u32 = 0x0101_de30;
    const AUTO_VIEW_STEP: u32 = 0x0102_0758;
    const ONE: u32 = 0x0101_2070;
    const ZERO: u32 = 0x0101_2060;
    const RENDERER_GLOBAL: u32 = 0x011f_4748;
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const ALLOCATE: u32 = 0x00aa_13e0;
    const FREE_SIZED: u32 = 0x00aa_1460;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    const VISIBLE_ARRAY_RELEASE: u32 = 0x00aa_10f0;
    const NI_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
    const NI_NODE_DESTRUCT: u32 = 0x00a5_e930;
    const NI_NODE_ATTACH_CHILD: u32 = 0x00a5_ed10;
    const NI_CAMERA_CONSTRUCT: u32 = 0x00a7_12f0;
    const NI_CAMERA_SET_VIEW_FRUSTUM: u32 = 0x00a6_faf0;
    const NI_FRUSTUM_CONSTRUCT: u32 = 0x00a7_1b70;
    const NI_AV_OBJECT_UPDATE: u32 = 0x00a5_9c60;
    const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
    const SET_NAME: u32 = 0x00a5_b950;
    const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
    const FIXED_STRING_RELEASE: u32 = 0x0043_81d0;
    const FORMAT: u32 = 0x0040_6d00;
    const CULLER_CONSTRUCT: u32 = 0x004a_0eb0;
    const SCENE_GRAPH_FINISH: u32 = 0x0054_6780;
    const RENDERER_HEIGHT: u32 = 0x004d_ee70;
    const RENDERER_WIDTH: u32 = 0x004d_ee10;
    const TANGENT: u32 = 0x00ec_a590;
    const FABS: u32 = 0x00ec_6cde;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const SLOT_GET_FAR_DISTANCE: u32 = 0x100;
    const SLOT_RENDERER_TARGET: u32 = 0xcc;
    const SLOT_RENDERER_DEFAULT_TARGET: u32 = 0xc8;
    const SLOT_TARGET_BUFFER: u32 = 0xb0;
    type Graph = Ptr<BSSceneGraph>;
    use bsscenegraph::BSSceneGraph;
    mod tests {
        use super::*;
        fn setup_engine(e: &mut Engine) {
            for address in [
                NO_LOD_FAR_DISTANCE_MIN,
                MENU_FAR_DISTANCE,
                DEGREES_TO_RADIANS,
                HALF,
                ASPECT_0_75,
                AUTO_VIEW_STEP,
                ONE,
                RENDERER_GLOBAL,
                EMPTY_FIXED_STRING,
                FRUSTUM_RECORD,
                BUFFER,
                TARGET_HOLDER,
            ] {
                map_page(e, address);
            }
            e.set_global(NO_LOD_FAR_DISTANCE_MIN, 100.0f32);
            e.set_global(NO_LOD_FAR_DISTANCE_MAX, 1100.0f32);
            e.set_global(NO_LOD_FAR_DISTANCE_PCT, 0.5f32);
            e.set_global(NEAR_DISTANCE, 10.0f32);
            e.set_global(DEFAULT_FOV, 75.0f32);
            e.set_global(AUTO_VIEW_LOW_FRAME_RATE, 20i32);
            e.set_global(AUTO_VIEW_HI_FRAME_RATE, 40i32);
            e.set_global(AUTO_VIEW_MIN_DISTANCE, 2000i32);
            e.set_global(MENU_FAR_DISTANCE, 20480.0f32);
            e.set_global(DEGREES_TO_RADIANS, f64::from_bits(0x3f91_df46_a000_0000));
            e.set_global(HALF, 0.5f64);
            e.set_global(ASPECT_0_75, 0.75f64);
            e.set_global(AUTO_VIEW_STEP, 10.0f64);
            e.set_global(ONE, 1.0f64);
            e.set_global(ZERO, 0.0f64);
            for address in [
                NI_NODE_DESTRUCT,
                NI_NODE_ATTACH_CHILD,
                NI_FRUSTUM_CONSTRUCT,
                NI_AV_OBJECT_UPDATE,
                SET_NAME,
                FIXED_STRING_RELEASE,
                FORMAT,
                SCENE_GRAPH_FINISH,
                VISIBLE_ARRAY_RELEASE,
                MEMORY_DEALLOCATE,
                FREE_SIZED,
                NOTHING,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            for address in [NI_NODE_CONSTRUCT, NI_CAMERA_CONSTRUCT, CULLER_CONSTRUCT] {
                e.register(address, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
            }
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
            e.register(MEMORY_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            // A handle with a reference count 8 bytes before it.
            e.register(FIXED_STRING_CREATE, |e, _| {
                let block = e.mem.alloc(0x10);
                e.mem.set_u32(block, 1);
                Ret {
                    eax: block + 8,
                    ..Ret::default()
                }
            });
            e.register(NI_POINTER_ASSIGN, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            e.register(NI_CAMERA_SET_VIEW_FRUSTUM, |e, a| {
                for word in 0..7 {
                    let value = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(FRUSTUM_RECORD + 4 * word, value);
                }
                Ret::default()
            });
            e.register(TANGENT, |_, a| Ret {
                st0: f64::take(a, &mut 0).tan(),
                ..Ret::default()
            });
            e.register(FABS, |_, a| Ret {
                st0: f64::take(a, &mut 0).abs(),
                ..Ret::default()
            });
            e.register(FAR_DISTANCE, |_, _| Ret {
                st0: SLOT_FAR,
                ..Ret::default()
            });
            e.register(RENDERER_HEIGHT, |_, _| Ret {
                eax: 600,
                ..Ret::default()
            });
            e.register(RENDERER_WIDTH, |_, _| Ret {
                eax: 800,
                ..Ret::default()
            });
            e.register(TARGET_BUFFER, |_, _| Ret {
                eax: BUFFER,
                ..Ret::default()
            });
            e.register(RENDERER_DEFAULT_TARGET, |_, _| Ret {
                eax: 0x1234,
                ..Ret::default()
            });
            e.register(RENDERER_TARGET, |e, _| Ret {
                eax: e.mem.u32(TARGET_HOLDER),
                ..Ret::default()
            });
            let mut table = vec![NOTHING; 0x48];
            table[(SLOT_GET_FAR_DISTANCE / 4) as usize] = FAR_DISTANCE;
            e.put_vtable(GRAPH_VTABLE, &table);
            e.put_vtable(0x010c_2714, &table);
            let mut table = vec![NOTHING; 0x48];
            table[(SLOT_RENDERER_TARGET / 4) as usize] = RENDERER_TARGET;
            table[(SLOT_RENDERER_DEFAULT_TARGET / 4) as usize] = RENDERER_DEFAULT_TARGET;
            e.put_vtable(RENDERER_VTABLE, &table);
            let mut table = vec![NOTHING; 0x48];
            table[(SLOT_TARGET_BUFFER / 4) as usize] = TARGET_BUFFER;
            e.put_vtable(TARGET_VTABLE, &table);
            e.put_vtable(OBJECT_VTABLE, &[NOTHING; 0x48]);
        }
        const GRAPH_VTABLE: u32 = 0x7500_0000;
        const RENDERER_VTABLE: u32 = 0x7500_1000;
        const TARGET_VTABLE: u32 = 0x7500_2000;
        const OBJECT_VTABLE: u32 = 0x7500_3000;
        const FAR_DISTANCE: u32 = 0x7501_0000;
        const NOTHING: u32 = 0x7501_1000;
        const RENDERER_TARGET: u32 = 0x7501_2000;
        const RENDERER_DEFAULT_TARGET: u32 = 0x7501_3000;
        const TARGET_BUFFER: u32 = 0x7501_4000;
        const FRUSTUM_RECORD: u32 = 0x7600_0000;
        const BUFFER: u32 = 0x7600_1000;
        const TARGET_HOLDER: u32 = 0x7600_2000;
        const SLOT_FAR: f64 = 1000.0;

        fn map_page(e: &mut Engine, address: u32) {
            e.map(address & !0xfff, 0x1000);
        }

        #[test]
        fn bs_scene_graph_bs_scene_graph_matches() {
            Diff::new(entry!(
                0x00c5_17b0,
                bsscenegraph::bs_scene_graph_bs_scene_graph(
                    Ptr<BSSceneGraph>,
                    u32,
                    bool,
                    Ptr,
                ) -> Ptr<BSSceneGraph>
            ))
            .setup(|e, _| {
                setup_engine(e);
                let graph: Graph = e.new_object();

                args![graph, 0x4444u32, false, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c51df0_matches() {
            Diff::new(entry!(
                0x00c5_1df0,
                bsscenegraph::fn_00c51df0(Ptr<BSSceneGraph>)
            ))
            .setup(|e, _| {
                setup_engine(e);
                let graph: Graph = e.new_object();
                let culler = e.mem.alloc(8);
                e.mem.set_u32(culler, OBJECT_VTABLE);
                e.set(graph, BSSceneGraph::pCuller, Ptr::new(culler));
                let visible = e.mem.alloc(8);
                e.mem.set_u32(visible, 0x9876);
                e.set(graph, BSSceneGraph::pVisArray, Ptr::new(visible));
                e.set(graph, BSSceneGraph::spCamera, Ptr::new(0x5555));

                args![graph].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scene_graph_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00c5_2830,
                bsscenegraph::bs_scene_graph_scalar_deleting_destructor(
                    Ptr<BSSceneGraph>,
                    u32,
                )
                    -> Ptr<BSSceneGraph>
            ))
            .goes_by_address(&[0x00c5_1df0])
            .setup(|e, _| {
                setup_engine(e);
                let graph: Graph = e.new_object();

                args![graph, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scene_graph_get_rtti_matches() {
            Diff::new(entry!(
                0x00c5_2870,
                bsscenegraph::bs_scene_graph_get_rtti(Ptr<BSSceneGraph>) -> u32
            ))
            .setup(|e, _| {
                setup_engine(e);
                args![0u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsscissortrishape_cases {
    use super::*;
    use engine_typed::scene::{bsscissortrishape, SCENE};
    const ALLOCATE: u32 = 0x00aa_13e0;
    const FREE_SIZED: u32 = 0x00aa_1460;
    const NI_TRI_SHAPE_CONSTRUCT_DEFAULT: u32 = 0x00a7_44a0;
    const NI_TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4410;
    const NI_TRI_SHAPE_DESTRUCT: u32 = 0x00a8_9760;
    const NI_TRI_SHAPE_COPY_MEMBERS: u32 = 0x00a7_44c0;
    const NI_TRI_SHAPE_GET_VIEWER_STRINGS: u32 = 0x00a7_4690;
    const NI_TRI_SHAPE_RENDER_IMMEDIATE: u32 = 0x00a7_45c0;
    type Shape = Ptr<BSScissorTriShape>;
    use bsscissortrishape::BSScissorTriShape;
    mod tests {
        use super::*;
        fn setup_engine(e: &mut Engine) {
            for addr in [
                NI_TRI_SHAPE_CONSTRUCT_DEFAULT,
                NI_TRI_SHAPE_CONSTRUCT,
                NI_TRI_SHAPE_DESTRUCT,
                NI_TRI_SHAPE_COPY_MEMBERS,
                NI_TRI_SHAPE_GET_VIEWER_STRINGS,
                NI_TRI_SHAPE_RENDER_IMMEDIATE,
                FREE_SIZED,
                DEVICE_SET_STATE,
                DEVICE_SET_RECTANGLE,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
        }
        fn set_rect(e: &mut Engine, shape: Shape, rect: [i32; 4]) {
            e.set(shape, BSScissorTriShape::kRect_left, rect[0]);
            e.set(shape, BSScissorTriShape::kRect_top, rect[1]);
            e.set(shape, BSScissorTriShape::kRect_right, rect[2]);
            e.set(shape, BSScissorTriShape::kRect_bottom, rect[3]);
        }
        const DEVICE_SET_STATE: u32 = 0x7100_1000;
        const DEVICE_SET_RECTANGLE: u32 = 0x7100_2000;

        #[test]
        fn fn_00c5ceb0_matches() {
            Diff::new(entry!(
                0x00c5_ceb0,
                bsscissortrishape::fn_00c5ceb0(Ptr<BSScissorTriShape>) -> Ptr<BSScissorTriShape>
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                let shape: Shape = e.new_object();

                args![shape].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scissor_tri_shape_bs_scissor_tri_shape_matches() {
            Diff::new(entry!(
                0x00c5_cf30,
                bsscissortrishape::bs_scissor_tri_shape_bs_scissor_tri_shape(
                    Ptr<BSScissorTriShape>,
                    u16,
                    u32,
                    u32,
                    u32,
                    u32,
                    u16,
                    u32,
                    u16,
                    u32,
                    i32,
                    i32,
                    i32,
                    i32,
                )
                    -> Ptr<
                    BSScissorTriShape,
                >
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                let shape: Shape = e.new_object();

                args![
                    shape,
                    0xffff_0003u32,
                    2u32,
                    3u32,
                    4u32,
                    5u32,
                    0x1_0006u32,
                    7u32,
                    0x2_0008u32,
                    9u32,
                    -1i32,
                    2i32,
                    30i32,
                    40i32
                ]
                .to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5cfb0_matches() {
            Diff::new(entry!(
                0x00c5_cfb0,
                bsscissortrishape::fn_00c5cfb0(Ptr<BSScissorTriShape>)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                let shape: Shape = e.new_object();

                args![shape].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5cfd0_matches() {
            Diff::new(entry!(
                0x00c5_cfd0,
                bsscissortrishape::fn_00c5cfd0(Ptr<BSScissorTriShape>, i32, i32, i32, i32)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                let shape: Shape = e.new_object();
                args![shape, 1i32, 2i32, 3i32, 4i32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scissor_tri_shape_create_clone_matches() {
            Diff::new(entry!(
                0x00c5_d010,
                bsscissortrishape::bs_scissor_tri_shape_create_clone(
                    Ptr<BSScissorTriShape>,
                    u32,
                )
                    -> Ptr<BSScissorTriShape>
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                let shape: Shape = e.new_object();
                set_rect(e, shape, [5, 6, 7, 8]);

                args![shape, 0x44u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scissor_tri_shape_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c5_d0f0,
                bsscissortrishape::bs_scissor_tri_shape_get_viewer_strings(
                    Ptr<BSScissorTriShape>,
                    Ptr,
                )
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);

                args![0x10u32, 0x20u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scissor_tri_shape_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00c5_d260,
                bsscissortrishape::bs_scissor_tri_shape_scalar_deleting_destructor(
                    Ptr<BSScissorTriShape>,
                    u32,
                )
                    -> Ptr<
                    BSScissorTriShape,
                >
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                let shape: Shape = e.new_object();

                args![shape, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scissor_tri_shape_get_rtti_matches() {
            Diff::new(entry!(
                0x00c5_d2a0,
                bsscissortrishape::bs_scissor_tri_shape_get_rtti(Ptr<BSScissorTriShape>) -> u32
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                args![0u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod edges {
    use super::*;
    use engine_core::typed::diff::Input;
    use engine_typed::particles::{
        bspsysmultitargetemitterctlr as multi, bspsysstripupdatemodifier as strip, PARTICLES,
    };
    use engine_typed::scene::{bsrangenode as range, bsscissortrishape as shape, SCENE};
    use multi::BSPSysMultiTargetEmitterCtlr;
    use range::BSRangeNode;
    use shape::BSScissorTriShape;
    fn copy(e: &mut Engine, base: u32) -> Vec<u32> {
        e.register(base, |_, _| Ret::default());
        let from = e.mem.alloc(0x100);
        let to = e.mem.alloc(0x100);
        e.mem.set_u16(from + 0x60, 37);
        for i in 0..4 {
            e.mem.set_u32(from + 0xc4 + i * 4, i + 4);
        }
        vec![from, to, 0x3456]
    }
    #[test]
    fn copy_fields() {
        Diff::new(entry!(
            0x00c5_cb20,
            multi::fn_00c5cb20(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                u32,
            )
        ))
        .family(&PARTICLES)
        .setup(|e, _| copy(e, 0x00c1_bd30))
        .run()
        .assert_same();
        Diff::new(entry!(0x00c5_fec0, strip::fn_00c5fec0(Ptr, Ptr, u32)))
            .family(&PARTICLES)
            .setup(|e, _| copy(e, 0x00c3_1780))
            .run()
            .assert_same();
        Diff::new(entry!(
            0x00c5_d0a0,
            shape::fn_00c5d0a0(Ptr<BSScissorTriShape>, Ptr<BSScissorTriShape>, u32)
        ))
        .family(&SCENE)
        .setup(|e, _| copy(e, 0x00a7_44c0))
        .run()
        .assert_same();
    }
    #[test]
    fn strip_lifetime() {
        Diff::new(entry!(0x00c5_fd30,strip::fn_00c5fd30(Ptr)->Ptr))
            .family(&PARTICLES)
            .setup(|e, _| {
                e.register(0x00c3_1720, |_, _| Ret::default());
                vec![e.mem.alloc(28)]
            })
            .run()
            .assert_same();
        Diff::new(entry!(
            0x00c5_fd50,
            strip::bs_psys_strip_update_modifier_destructor(Ptr)
        ))
        .family(&PARTICLES)
        .setup(|e, _| {
            e.register(0x00c3_1750, |_, _| Ret::default());
            vec![e.mem.alloc(28)]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn clipping_state_restored() {
        Diff::new(entry!(
            0x00c5_d110,
            shape::bs_scissor_tri_shape_render_immediate(Ptr<BSScissorTriShape>, Ptr)
        ))
        .family(&SCENE)
        .inputs(&[Input::Of(&[0, 1, 2, u32::MAX])])
        .setup(|e, c| {
            let s = e.mem.alloc(0xd4);
            let r = e.mem.alloc(0x290);
            let dev = e.mem.alloc(4);
            let table = e.mem.alloc(0x130);
            e.mem.set_u32(s + 0xc4, c.word(0));
            e.mem.set_u32(s + 0xcc, c.word(0));
            e.mem.set_u32(r + 0x288, dev);
            e.mem.set_u32(dev, table);
            e.mem.set_u32(table + 0xe4, 0x00ff_3000);
            e.mem.set_u32(table + 0x12c, 0x00ff_3010);
            for a in [0x00ff_3000, 0x00ff_3010, 0x00a7_45c0] {
                e.register(a, |_, _| Ret::default());
            }
            vec![s, r]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn name_ranges() {
        Diff::new(entry!(
            0x00c4_5670,
            range::bs_range_node_parse_name_for_ranges(Ptr<BSRangeNode>)
        ))
        .family(&SCENE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = e.mem.alloc(0xb0);
            let name = e.mem.alloc(32) + 1;
            let names: &[&[u8]] = &[b"Range3-7", b"Range7-3", b"Range-4", b"Range5-", b"Range6"];
            e.mem.set_cstr(name, names[c.word(0) as usize]);
            e.mem.set_u32(s + 8, name);
            e.map(0x0103_45e0, 2);
            e.mem.set_cstr(0x0103_45e0, b"-");
            e.register(0x00ec_7750, |e, a| {
                e.mem
                    .cstr(a[0])
                    .iter()
                    .position(|x| *x == b'-')
                    .map_or(0, |i| a[0] + i as u32)
                    .into_ret()
            });
            e.register(0x00ec_a6d3, |e, a| {
                e.mem
                    .cstr(a[0])
                    .iter()
                    .take_while(|x| x.is_ascii_digit())
                    .fold(0u32, |n, x| n * 10 + u32::from(x - b'0'))
                    .into_ret()
            });
            vec![s]
        })
        .run()
        .assert_same();
    }
}
