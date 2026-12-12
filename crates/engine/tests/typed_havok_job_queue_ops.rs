//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod support_92_dispatch_integration_job {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{job_queue_ops, HAVOK};

    #[test]
    fn dispatch_integration_job() {
        Diff::new(entry!(0x00d0_1e50, job_queue_ops::support_92_dispatch_integration_job::dispatch_integration_job(u32, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let job = e.mem.alloc(0x40);
                e.mem.set_u8(job, 0);
                e.mem.set_u32(job + 0x1c, 0x1234);
                e.register_double(0x00d9_5cf0, |_, _| Ret {
                    eax: 0x55,
                    ..Ret::default()
                });

                args![0x7000u32, job].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_94_append_constraint_command {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{job_queue_ops, HAVOK};

    #[test]
    fn append_constraint_command() {
        Diff::new(entry!(0x00d5_21b0, job_queue_ops::support_94_append_constraint_command::append_constraint_command(Ptr, u8, f32, f32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0101_1000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                e.mem.set_u32(0x0126_8108, 1);
                e.register_double(0x00fd_f044, |_, _| 0u32.into_ret());
                e.mem.set_u32(0x0101_1d78, 0x3f80_0000);
                let kit = e.mem.alloc(16);
                let scheme = e.mem.alloc(0x100);
                e.mem.set_u32(kit + 4, scheme);
                let commands = e.mem.alloc(32);
                let vectors = e.mem.alloc(64);
                e.mem.set_u32(scheme + 16, vectors);
                e.mem.set_u32(scheme + 20, 1);
                e.mem.set_u32(scheme + 24, 4);
                e.mem.set_u32(scheme + 28, commands);
                e.mem.set_u32(scheme + 36, 8);
                args![kit, 3u32, 1.5f32, -2.0f32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_99_classify_shape_list {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::job_queue_ops;

    #[test]
    fn classify_shape_list() {
        Diff::new(entry!(0x00dd_a850, job_queue_ops::support_99_classify_shape_list::classify_shape_list(u32) -> i32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let shape = e.mem.alloc(0x60);
                e.mem.set_u32(shape + 0x50, 6);
                e.mem.set_u32(shape + 8, 0x8100);
                e.register_double(0x00dd_a830, |_, _| Ret {
                    eax: 0x35,
                    ..Ret::default()
                });

                args![shape].to_vec()
            })
            .goes_by_address(&[0x00dd_a830]).run()
            .assert_same();
    }
}

mod hkasplinecompressedanimationctor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::job_queue_ops;

    #[test]
    fn write_compressed_vector_samples() {
        Diff::new(entry!(
            0x00e3_1b20,
            job_queue_ops::hkasplinecompressedanimationctor::write_compressed_vector_samples(
                Ptr, u8, u32, u32, u32, u32, i32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x90);
            let low = e.mem.alloc(16);
            let high = e.mem.alloc(16);
            let mean = e.mem.alloc(16);
            let samples = e.mem.alloc(12);
            let values = e.mem.alloc(16);
            e.mem.set_u32(samples, values);
            e.mem.set_f32(values, 0.5);
            e.mem.set_f32(high, 1.0);
            e.mem.set_f32(mean + 4, 0.25);
            e.register_double(0x00e3_1850, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00e3_1b00, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00e3_0f70, |_, _| Ret {
                eax: 128,
                ..Ret::default()
            });
            e.register_double(0x00e3_17c0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![this, 0x12u32, 0u32, mean, low, high, 0i32, samples].to_vec()
        })
        .goes_by_address(&[0x00e3_1850, 0x00e3_1b00, 0x00e3_0f70, 0x00e3_17c0])
        .run()
        .assert_same();
    }
}
