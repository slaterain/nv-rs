//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpmultithreadedsimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{dispatch_memory_ops, HAVOK};

    #[test]
    fn compare_handle_pairs() {
        Diff::new(entry!(0x00d0_2160, dispatch_memory_ops::hkpmultithreadedsimulation::compare_handle_pairs(u32, u32) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let left = e.mem.alloc(8);
                let right = e.mem.alloc(8);
                let a = e.mem.alloc(0xe0);
                let b = e.mem.alloc(0xe0);
                e.mem.set_i32(a + 0xd4, -8);
                e.mem.set_i32(b + 0xd4, 4);
                e.mem.set_u32(left, a);
                e.mem.set_u32(right, a);
                e.mem.set_u32(left + 4, a);
                e.mem.set_u32(right + 4, b);
                args![left, right].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkmemutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{dispatch_memory_ops, HAVOK};

    #[test]
    fn copy_words_backward() {
        Diff::new(entry!(
            0x00d2_caf0,
            dispatch_memory_ops::hkmemutil::copy_words_backward(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let data = e.mem.alloc(32);
            for i in 0..32u32 {
                e.mem.set_u8(data + i, i as u8);
            }
            args![data + 4u32, data, 19u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_halfwords_backward() {
        Diff::new(entry!(
            0x00d2_cb20,
            dispatch_memory_ops::hkmemutil::copy_halfwords_backward(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let data = e.mem.alloc(32);
            for i in 0..32u32 {
                e.mem.set_u8(data + i, i as u8);
            }
            args![data + 2u32, data, 19u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkarraystreamwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{dispatch_memory_ops, HAVOK};

    #[test]
    fn destructor() {
        Diff::new(entry!(
            0x00d4_6c30,
            dispatch_memory_ops::hkarraystreamwriter::destructor(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let writer = e.mem.alloc(0x20);
            e.mem.set_u32(writer + 8, 0x4800);
            e.mem.set_u32(writer + 0x10, 0);
            args![writer].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_96_dispatch_agent_input {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{dispatch_memory_ops, HAVOK};

    #[test]
    fn dispatch_agent_input() {
        Diff::new(entry!(0x00d9_2380, dispatch_memory_ops::support_96_dispatch_agent_input::dispatch_agent_input(Ptr, u32, Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let table = e.mem.alloc(0x20);
                let object = e.mem.alloc(8);
                e.mem.set_u32(object, table);
                e.mem.set_u32(table + 0x18, 0x0800_0010);
                e.register_double(0x0800_0010, |_, _| Ret {
                    eax: 0x512,
                    ..Ret::default()
                });
                let agent = e.mem.alloc(0x20);
                e.mem.set_u32(agent, object);
                let input = e.mem.alloc(16);
                e.mem.set_u32(input, 1);
                e.mem.set_u32(input + 4, 2);
                e.mem.set_u32(input + 12, 3);
                args![input, 0u32, agent, 0u32, 4u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_99_forward_process_coordinates {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{dispatch_memory_ops, HAVOK};

    #[test]
    fn forward_process_coordinates() {
        Diff::new(entry!(0x00dd_c9c0, dispatch_memory_ops::support_99_forward_process_coordinates::forward_process_coordinates(Ptr, u32, u32, u32, f32, f32, f32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let table = e.mem.alloc(0x20);
                let object = e.mem.alloc(8);
                e.mem.set_u32(object, table);
                e.mem.set_u32(table + 0x18, 0x0800_0010);
                e.register_double(0x0800_0010, |_, _| Ret {
                    eax: 0x512,
                    ..Ret::default()
                });
                let base = e.mem.alloc(12);
                e.mem.set_u32(base, object);
                args![
                    base + 8u32,
                    1u32,
                    2u32,
                    3u32,
                    1.25f32,
                    2.0f32,
                    -0.5f32,
                    4u32
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_102_finish_last_job {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::dispatch_memory_ops;

    #[test]
    fn finish_last_job() {
        Diff::new(entry!(0x00df_7a90, dispatch_memory_ops::support_102_finish_last_job::finish_last_job(u32, u32, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let job = e.mem.alloc(0x20);
                let count = e.mem.alloc(4);
                e.mem.set_u32(job + 0x14, count);
                e.mem.set_u32(count, 1);
                e.register_double(0x00df_7a60, |_, _| Ret {
                    eax: 1,
                    ..Ret::default()
                });

                args![0u32, 0u32, job].to_vec()
            })
            .goes_by_address(&[0x00df_7a60]).run()
            .assert_same();
    }
}
