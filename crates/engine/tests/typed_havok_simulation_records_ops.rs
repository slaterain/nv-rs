//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkaragdollrigidbodycontroller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_records_ops;

    #[test]
    fn release_ragdoll_arrays() {
        Diff::new(entry!(
            0x00cd_b6f0,
            simulation_records_ops::hkaragdollrigidbodycontroller::release_ragdoll_arrays(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let ctrl = e.mem.alloc(0x50);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(ctrl + 0x38, 0x2500);
            for offset in [0u32, 12, 44, 60] {
                let data = e.mem.alloc(48);
                e.mem.set_u32(ctrl + offset, data);
                e.mem.set_u32(ctrl + offset + 4, 1);
                e.mem.set_u32(ctrl + offset + 8, 0x8000_0001);
            }
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x00c9_05b0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![ctrl].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}

mod support_94_matches_string_suffix {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_records_ops;

    #[test]
    fn matches_string_suffix() {
        Diff::new(entry!(0x00d6_1700, simulation_records_ops::support_94_matches_string_suffix::matches_string_suffix(Ptr, u32) -> bool))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let header = e.mem.alloc(16);
                let text = e.mem.alloc(16);
                e.mem.write(text, b"render.hkx\0");
                let suffix = e.mem.alloc(8);
                e.mem.write(suffix, b".hkx\0");
                e.mem.set_u32(header, text);
                e.mem.set_u32(header + 4, 11);
                e.register_double(0x00cb_10d0, |_, _| Ret {
                    eax: 4,
                    ..Ret::default()
                });

                args![header, suffix].to_vec()
            })
            .goes_by_address(&[0x00cb_10d0]).run()
            .assert_same();
    }
}

mod support_97_write_simulation_job {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{simulation_records_ops, HAVOK};

    #[test]
    fn write_simulation_job() {
        Diff::new(entry!(0x00d9_6870, simulation_records_ops::support_97_write_simulation_job::write_simulation_job(u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let job = e.mem.alloc(0x80);
                let source = e.mem.alloc(0x60);
                let out = e.mem.alloc(0x60);
                e.mem.set_u32(job + 0x68, 0x345);
                e.mem.set_u32(job + 0x6c, 0x234);
                e.mem.set_u32(job + 0x4c, 0x123);
                e.mem.set_u8(job + 0x58, 6);
                args![job, source, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod random_sample {
    use engine_core::typed::diff::{Diff, Input};
    use engine_core::AbiFn;
    use engine_typed::havok::{simulation_records_ops::random_sample::advance_sample, HAVOK};
    #[test]
    fn returns_seed_and_scaled_sample() {
        Diff::new((0x00e6_2ac0, advance_sample as AbiFn))
            .family(&HAVOK)
            .inputs(&[Input::Of(&[0, 1, 0x1234_5678, 0x8000_0000, u32::MAX])])
            .setup(|e, c| {
                e.map(0x0102_2000, 0x1000);
                e.mem.set_f64(0x0102_29b8, 1.0 / 2147483648.0);
                vec![c.word(0)]
            })
            .run()
            .assert_same();
    }
}
