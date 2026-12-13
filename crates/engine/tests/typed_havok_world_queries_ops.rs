//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpcpuworldgetclosestpointsjob {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_queries_ops;
    const COLLECTOR: u32 = 0x18;
    const COLLECT_WITH_LISTENER_A: u32 = 0x00d1_d500;
    const COLLECT_WITH_LISTENER_B: u32 = 0x00d1_b9b0;
    const FLOAT_EPSILON: u32 = 0x0104_da4c;
    const FLOAT_MAX: u32 = 0x0104_da48;
    const HALF: u32 = 0x0101_1588;
    const POINTS: u32 = 0xd0;
    const LISTENER: u32 = 0x0910_0000;
    const OBJECT: u32 = 0x0900_0000;
    fn entry(e: &mut Engine, at: u32, object: u32, words: (u32, u32)) -> u32 {
        let target = e.mem.alloc(0x20);
        e.mem.set_u32(target, object);
        e.mem.set_u32(target + 8, 0xaa);
        e.mem.set_u32(object + 0xc, 0xc0c);
        e.mem.set_u32(at, target);
        e.mem.set_u32(at + 4, words.0);
        e.mem.set_u32(at + 8, words.1);
        e.mem.set_u32(at + 0xc, 0xdead);
        target
    }
    fn group(e: &mut Engine) -> u32 {
        let group = e.mem.alloc(0x80);
        for word in 0..32 {
            e.mem.set_u32(group + 4 * word, 0x100 + word);
        }
        e.mem.set_f32(group + 8, 2.0);
        e.mem.set_u32(group + 0x70, 0x777);
        group
    }
    fn object_with_slot(e: &mut Engine, base: u32, slot: u32) -> u32 {
        let vtable = e.mem.alloc(slot + 4);
        e.mem.set_u32(vtable + slot, base + slot);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }
    #[test]
    fn hk_cpu_world_get_closest_points_job() {
        Diff::new(entry!(0x00df_6b50, world_queries_ops::hkpcpuworldgetclosestpointsjob::hk_cpu_world_get_closest_points_job(u32, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                e.register_double(0x00d0_4e80, |_, _| 0x55u32.into_ret());
                e.mem.set_u32(FLOAT_MAX, 0x7f7f_ffee);
                e.mem.set_u32(FLOAT_EPSILON, 0x3400_0000);
                e.mem.set_f64(HALF, 0.5);
                let query_object = object_with_slot(e, OBJECT, 0x1c);
                let listener = object_with_slot(e, LISTENER, 0x74);
                for addr in [OBJECT + 0x1c, LISTENER + 0x74, COLLECT_WITH_LISTENER_B] {
                    e.register_double(addr, |_, _| Ret::default());
                }
                e.register_double(COLLECT_WITH_LISTENER_A, |e, a| {
                    e.mem.set_u32(a[1] - POINTS + COLLECTOR + 0x14, 0x9000);
                    Ret::default()
                });
                let group = group(e);
                let entries = e.mem.alloc(0x20);
                entry(e, entries, query_object, (0x31, 0x32));
                entry(e, entries + 0x10, query_object, (0x41, 0x42));
                let job = e.mem.alloc(0x40);
                e.mem.set_u32(job + 0x18, group);
                e.mem.set_u32(job + 0x20, listener);
                e.mem.set_u32(job + 0x24, 0x2400);
                e.mem.set_u32(job + 0x28, 0x2800);
                e.mem.set_f32(job + 0x2c, 5.0);
                e.mem.set_u32(job + 0x34, entries);
                e.mem.set_u32(job + 0x38, 2);

                args![0x99u32, job].to_vec()
            })
            .goes_by_address(&[0x00d1_d500,0x00d1_b9b0,0x00d0_4e80]).run()
            .assert_same();
    }
}

mod hkpcpuworldlinearcastjob {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_queries_ops;
    const CAST_WITH_LISTENER_A: u32 = 0x00d1_cc50;
    const CAST_WITH_LISTENER_B: u32 = 0x00d1_c2b0;
    const CAST_WITH_LISTENER_C: u32 = 0x00df_2750;
    const COLLECTOR: u32 = 0x20;
    const FLOAT_EPSILON: u32 = 0x0104_da4c;
    const FLOAT_MAX: u32 = 0x0104_da48;
    const ONES_VECTOR: u32 = 0x010e_c7f0;
    const SWEEP: u32 = 0x60;
    const SHAPE: u32 = 0x0900_0000;
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    #[test]
    fn hk_cpu_world_linear_cast_job() {
        Diff::new(entry!(0x00df_7340, world_queries_ops::hkpcpuworldlinearcastjob::hk_cpu_world_linear_cast_job(u32, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                e.register_double(0x00d0_4e80, |_, _| 0x55u32.into_ret());
                e.mem.set_u32(FLOAT_MAX, 0x7f7f_ffee);
                e.mem.set_u32(FLOAT_EPSILON, 0x3400_0000);
                e.mem.set_f32(HALF_F32, 0.5);
                for lane in 0..4 {
                    e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
                }
                let shape = e.mem.alloc(16);
                let vt = e.mem.alloc(0x30);
                e.mem.set_u32(shape, vt);
                e.mem.set_u32(vt + 0x1c, SHAPE + 0x1c);
                e.mem.set_u32(shape + 0xc, 0xc0c);
                e.register_double(SHAPE + 0x1c, move |e, a| {
                    for (lane, (low, high)) in
                        [(-1.0f32, 3.0f32), (-2.0, 2.0), (-3.0, 1.0), (0.0, 0.0)]
                            .into_iter()
                            .enumerate()
                    {
                        e.mem.set_f32(a[3] + 4 * lane as u32, low);
                        e.mem.set_f32(a[3] + 0x10 + 4 * lane as u32, high);
                    }
                    Ret::default()
                });
                let group = e.mem.alloc(0x80);
                for word in 0..32 {
                    e.mem.set_u32(group + 4 * word, 0x100 + word);
                }
                e.mem.set_u32(group + 0x70, 0x777);
                let transform = e.mem.alloc(0x40);
                for lane in 0..4 {
                    e.mem.set_f32(transform + 0x30 + 4 * lane, 0.5);
                }
                let body = e.mem.alloc(0x10);
                e.mem.set_u32(body, shape);
                e.mem.set_u32(body + 8, transform);
                let entry = e.mem.alloc(0x30);
                for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                    e.mem.set_f32(entry + 4 * lane as u32, value);
                }
                e.mem.set_f32(entry + 0x10, 0.25);
                e.mem.set_f32(entry + 0x14, 8.0);
                e.mem.set_u32(entry + 0x20, body);
                e.mem.set_u32(entry + 0x24, 0x2424);
                e.mem.set_u32(entry + 0x28, 0x2828);
                let job = e.mem.alloc(0x40);
                e.mem.set_u32(job + 0x18, group);
                e.mem.set_u32(job + 0x24, entry);
                e.mem.set_u32(job + 0x28, 1);
                for addr in [CAST_WITH_LISTENER_B, CAST_WITH_LISTENER_C] {
                    e.register_double(addr, |_, _| Ret::default());
                }
                e.register_double(CAST_WITH_LISTENER_A, |e, a| {
                    e.mem.set_u32(a[2] - SWEEP + COLLECTOR + 0x14, 0x9999);
                    Ret::default()
                });
                e.mem.set_u32(job + 0x30, 0x3000);
                e.mem.set_u32(job + 0x34, 0x3400);
                e.mem.set_u32(job + 0x38, 0x3800);

                args![0x99u32, job].to_vec()
            })
            .goes_by_address(&[0x00d1_cc50,0x00d1_c2b0,0x00d0_4e80]).run()
            .assert_same();
    }
}
