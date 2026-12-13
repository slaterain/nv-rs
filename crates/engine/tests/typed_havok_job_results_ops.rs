//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod support_90_report_map_error {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::job_results_ops;
    const ADD_REFERENCE: u32 = 0x00c9_03a0;
    const OSTREAM_CONSTRUCT: u32 = 0x00cc_00b0;
    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const OSTREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
    #[test]
    fn report_map_error() {
        Diff::new(entry!(
            0x00cb_1750,
            job_results_ops::support_90_report_map_error::report_map_error(u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let table = e.mem.alloc(0x20);
            let reporter = e.mem.alloc(8);
            e.mem.set_u32(table + 12, 0x0900_000c);
            e.mem.set_u32(reporter, table);
            e.mem.set_u32(0x0126_8360, reporter);
            for addr in [
                OSTREAM_CONSTRUCT,
                ADD_REFERENCE,
                OSTREAM_WRITE_TEXT,
                OSTREAM_DESTRUCT,
                0x0900_000c,
            ] {
                e.register_double(addr, |_, _| 0u32.into_ret());
            }
            e.register_double(0x00d2_74c0, |_, _| Ret {
                eax: 0x7777,
                ..Ret::default()
            });

            args![0x5555u32].to_vec()
        })
        .goes_by_address(&[0x00cb_1600, 0x00cc_01c0, 0x00cc_00e0])
        .run()
        .assert_same();
    }
}

mod support_102_wrap_job_array {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::job_results_ops;

    #[test]
    fn wrap_job_array() {
        Diff::new(entry!(0x00df_8800, job_results_ops::support_102_wrap_job_array::wrap_job_array(u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let router = e.mem.alloc(0x20);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                let job = e.mem.alloc(0x80);
                e.mem.set_u32(job + 0x50, 0x9000);
                e.mem.set_u32(job + 0x54, 0xaa);
                e.mem.set_u32(job + 0x58, 0xbb);
                e.mem.set_u32(job + 0x5c, 6);
                e.register_double(0x00d9_df50, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d9_dab0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d0_4e80, |_, _| Ret {
                    eax: 0x1234,
                    ..Ret::default()
                });

                args![0x4000u32, job].to_vec()
            })
            .goes_by_address(&[0x00d9_df50,0x00d9_dab0,0x00d0_4e80,0x00c8_5750]).run()
            .assert_same();
    }
}

mod support_102_finish_job_by_kind {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::job_results_ops;

    #[test]
    fn finish_job_by_kind() {
        Diff::new(entry!(0x00df_9920, job_results_ops::support_102_finish_job_by_kind::finish_job_by_kind(u32, u32, Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let job = e.mem.alloc(0x70);
                let counter = e.mem.alloc(4);
                e.mem.set_u32(counter, 1);
                e.mem.set_u32(job + 0x14, counter);
                let out = e.mem.alloc(0x60);
                e.register_double(0x00df_9840, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00df_7d00, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![0u32, 0u32, job, out].to_vec()
            })
            .goes_by_address(&[0x00df_9840]).run()
            .assert_same();
    }
}
