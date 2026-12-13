//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod bhkragdollcontroller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{ragdoll_pose_ops, HAVOK};

    fn set_lanes(e: &mut Engine, addr: u32, v: [f32; 4]) {
        for (i, x) in (0u32..).zip(v) {
            e.mem.set_f32(addr + 4 * i, x);
        }
    }
    #[test]
    fn bhk_ragdoll_controller_cast_ray() {
        Diff::new(entry!(0x00c7_7460, ragdoll_pose_ops::bhkragdollcontroller::bhk_ragdoll_controller_cast_ray(Ptr, u32, u32, u32, u32, u32) -> u32))
            .family_with_doubles(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let base = e.mem.alloc(0x400);
                e.map(0x0101_2000, 0x1000);
                e.mem.set_f32(0x0101_2054, 1.0);
                let record = e.mem.alloc(0x200);
                e.mem.set_u32(base + 0x22c, record);
                e.mem.set_f32(record + 0x40, 1.0);
                e.mem.set_u8(base + 0x224, 1);
                e.mem.set_u32(base + 0x90, 0x3000);
                let hit = e.mem.alloc(16);
                let from = e.mem.alloc(16);
                let to = e.mem.alloc(16);
                e.mem.set_f32(from + 8, 5.0);
                let fraction = e.mem.alloc(4);
                let normal = e.mem.alloc(16);
                e.register_double(0x00c8_2870, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00cc_26c0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![base, hit, from, to, fraction, normal].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn resolve_leg_bones() {
        Diff::new(entry!(0x00c7_7ac0, ragdoll_pose_ops::bhkragdollcontroller::resolve_leg_bones(Ptr, u32, u32) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let base = e.mem.alloc(0x400);
                e.map(0x0109_b000, 0x1000);
                let names = e.mem.alloc(8);
                let setup = e.mem.alloc(16);
                e.mem.set_u32(setup + 4, names);
                let record = e.mem.alloc(0x100);
                e.register_double(0x00c4_b470, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![base, record, setup].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_ragdoll_controller_do_look_at_ik() {
        Diff::new(entry!(
            0x00c7_aa60,
            ragdoll_pose_ops::bhkragdollcontroller::bhk_ragdoll_controller_do_look_at_ik(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            set_lanes(e, 0x010c_71e0, [-0.5; 4]);
            set_lanes(e, 0x010c_7170, [1.0; 4]);
            for lane in 0..4u32 {
                e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
                let xyz = lane < 3;
                e.mem
                    .set_u32(0x010c_4c00 + 4 * lane, if xyz { 0x8000_0000 } else { 0 });
                e.mem
                    .set_u32(0x010c_4c10 + 4 * lane, if xyz { 0xffff_ffff } else { 0 });
            }
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_2068, 1.0);
            e.mem.set_f32(0x0101_2054, -1.0);
            e.mem.set_f64(0x0103_0f38, 2.0);
            let skeleton = e.mem.alloc(0x20);
            let parents = e.mem.alloc(8);
            for (bone, parent) in [0xffffu16, 0, 1, 0].into_iter().enumerate() {
                e.mem.set_u16(parents + 2 * bone as u32, parent);
            }
            e.mem.set_u32(skeleton + 0xc, parents);
            e.mem.set_u32(skeleton + 0x1c, 4);
            let flags = e.mem.alloc(0x10);
            e.mem.set_u32(flags + 8, 1);
            e.mem.set_u32(flags + 0xc, 4);
            let local = e.mem.alloc(4 * 0x30);
            let output = e.mem.alloc(4 * 0x30);
            // The parent of bone 2 (bone 1) is the identity; bone 2's local translation is (1, 2, 3).
            set_lanes(e, local + 0x40, [0.0, 0.0, 0.0, 1.0]);
            set_lanes(e, local + 0x50, [1.0; 4]);
            set_lanes(e, local + 0x60, [1.0, 2.0, 3.0, 0.0]);
            let pose = e.mem.alloc(0x30);
            e.mem.set_u32(pose, skeleton);
            e.mem.set_u32(pose + 4, output);
            e.mem.set_u32(pose + 0x10, local);
            e.mem.set_u32(pose + 0x1c, flags);
            e.mem.set_u8(pose + 0x28, 1);
            e.mem.set_u8(pose + 0x29, 1);
            // The kept bone transform: translation (1, 0, 0), the identity, scale 2.
            let kept = e.mem.alloc(0x30);
            set_lanes(e, kept, [1.0, 0.0, 0.0, 0.0]);
            set_lanes(e, kept + 0x10, [0.0, 0.0, 0.0, 1.0]);
            set_lanes(e, kept + 0x20, [2.0; 4]);
            let other_flags = e.mem.alloc(8);
            let other_local = e.mem.alloc(0x60);
            set_lanes(e, other_local + 0x40, [1.0, 0.0, 0.0, 1.0]);
            let other_pose = e.mem.alloc(0x30);
            e.mem.set_u32(other_pose + 0x10, other_local);
            e.mem.set_u32(other_pose + 0x1c, other_flags);
            let transform = e.mem.alloc(0x30);
            set_lanes(e, transform, [10.0, 20.0, 30.0, 0.0]);
            set_lanes(e, transform + 0x10, [0.0, 0.0, 0.0, 1.0]);
            set_lanes(e, transform + 0x20, [3.0; 4]);
            let base = e.mem.alloc(0x2b0);
            e.mem.set_u32(base + 0x88, pose);
            e.mem.set_u32(base + 0x54, other_pose);
            e.mem.set_u16(base + 0x144, 1);
            e.mem.set_f32(base + 0x134, 10.0);
            e.mem.set_f32(base + 0x138, 10.0);
            e.register_double(0x00cd_ad80, move |_, _| kept.into_ret());
            for addr in [0x00c6_6320, 0x00cd_a180, 0x00cd_a110] {
                e.register_double(addr, |_, _| 0u32.into_ret());
            }
            e.register_double(0x00c7_8160, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c7_8610, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });

            args![base, transform].to_vec()
        })
        .goes_by_address(&[0x00c7_8160, 0x00c7_8610, 0x00cd_ad80, 0x00c6_6320])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_controller_sync_ragdoll_to_3d() {
        Diff::new(entry!(
            0x00c7_d810,
            ragdoll_pose_ops::bhkragdollcontroller::bhk_ragdoll_controller_sync_ragdoll_to_3d(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let base = e.mem.alloc(0x400);
            let world = e.mem.alloc(0xb0);
            e.mem.set_u32(base + 0x58, world);
            e.mem.set_u32(base + 0x4c, 0x3800);
            for i in 0..13u32 {
                e.mem.set_u32(world + 0x68 + 4 * i, i + 1);
            }
            e.register_double(0x0043_f8d0, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(0x00c7_4dd0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c7_9680, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c7_d030, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00cd_b3e0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![base].to_vec()
        })
        .goes_by_address(&[0x00c7_4dd0, 0x00c7_9680, 0x00c7_d030, 0x00cd_b3e0])
        .run()
        .assert_same();
    }
}
