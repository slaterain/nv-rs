//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpcpuintegratejob {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::solver_tasks_ops;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_CONSTRUCT: u32 = 0x00cb_1830;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_RELEASE: u32 = 0x00a2_9680;
    pub(crate) const FINISH_ADD_AND_GET_NEXT_JOB: u32 = 0x00d0_5020;
    pub(crate) const APPLY_FORCES_AND_STEP: u32 = 0x00d2_8a30;
    pub(crate) const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;
    #[test]
    fn create_build_jacobian_and_solve_jacobian_task_collection() {
        Diff::new(entry!(0x00d9_5130, solver_tasks_ops::hkpcpuintegratejob::create_build_jacobian_and_solve_jacobian_task_collection(Ptr, u32, Ptr, Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let router = e.mem.alloc(0x40);
                let top = e.mem.alloc(0x4000);
                e.mem.set_u32(router, top);
                let heap = e.mem.alloc(8);
                let vt = e.mem.alloc(0x30);
                e.mem.set_u32(heap, vt);
                for offset in [12u32, 16, 24] {
                    e.mem.set_u32(router + offset, heap);
                }
                e.mem.set_u32(vt + 4, 0x0800_0010);
                e.mem.set_u32(vt + 8, 0x0800_0020);
                e.mem.set_u32(vt + 0x10, 0x0800_0020);
                e.register_double(0x0800_0010, |e, a| e.mem.alloc(a[1].max(16)).into_ret());
                e.register_double(0x0800_0020, |_, _| 0u32.into_ret());
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                let task = e.mem.alloc(0xc0);
                let world = e.mem.alloc(0x200);
                e.mem.set_u32(task + 0x18, world);
                let entities = e.mem.alloc(8);
                e.mem.set_u32(task + 0x48, entities);
                e.mem.set_u32(task + 0x4c, 1);
                let entity = e.mem.alloc(0x300);
                e.mem.set_u32(entities, entity);
                // One constraint joins the island entity to a fixed body.
                let constraint = e.mem.alloc(0x30);
                e.mem.set_u32(task + 0x1c, 1);
                e.mem.set_u32(entity + 0xac, constraint);
                e.mem.set_u16(entity + 0xb0, 1);
                e.mem.set_u32(constraint + 4, entity);
                e.register_double(0x00cb_1930, |_, a| a[2].into_ret());
                e.register_double(0x00c9_08c0, |e, a| {
                    let data = e.mem.alloc(a[2] * a[3]);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let island = e.mem.alloc(0x100);
                let chunks = e.mem.alloc(0x40);
                let groups = e.mem.alloc(0x40);
                for addr in [
                    MAP_CONSTRUCT,
                    MAP_INSERT,
                    MAP_CLEAR_AND_DEALLOCATE,
                    MAP_RELEASE,
                ] {
                    e.register_double(addr, |_, _| 0u32.into_ret());
                }
                args![task, 0u32, island, chunks, groups].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00cb_1870,0x00cb_1930,0x00cb_1a90]).run()
            .assert_same();
    }

    #[test]
    fn integrate_job() {
        Diff::new(entry!(0x00d9_5cf0, solver_tasks_ops::hkpcpuintegratejob::integrate_job(Ptr, u32, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let router = e.mem.alloc(0x40);
                let top = e.mem.alloc(0x4000);
                e.mem.set_u32(router, top);
                let heap = e.mem.alloc(8);
                let vt = e.mem.alloc(0x30);
                e.mem.set_u32(heap, vt);
                for offset in [12u32, 16, 24] {
                    e.mem.set_u32(router + offset, heap);
                }
                e.mem.set_u32(vt + 4, 0x0800_0010);
                e.mem.set_u32(vt + 8, 0x0800_0020);
                e.register_double(0x0800_0010, |e, a| e.mem.alloc(a[1].max(16)).into_ret());
                e.register_double(0x0800_0020, |_, _| 0u32.into_ret());
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                let task = e.mem.alloc(0xc0);
                let world = e.mem.alloc(0x200);
                e.mem.set_u32(task + 0x18, world);
                let entities = e.mem.alloc(8);
                e.mem.set_u32(task + 0x48, entities);
                e.mem.set_u32(task + 0x4c, 1);
                let entity = e.mem.alloc(0x300);
                e.mem.set_u32(entities, entity);
                let owner = e.mem.alloc(0x180);
                e.mem.set_u32(owner, world);
                let job = e.mem.alloc(0x60);
                e.mem.set_u32(job + 0x14, task);
                e.register_double(APPLY_FORCES_AND_STEP, |_, _| 7u32.into_ret());
                e.register_double(ENTITY_BATCH_RECALC_AABB, |_, _| 0u32.into_ret());
                e.register_double(FINISH_ADD_AND_GET_NEXT_JOB, |_, _| 3u32.into_ret());
                args![owner, 0x5000u32, job].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00d2_8a30,0x00d1_a330,0x00d0_5020]).run()
            .assert_same();
    }
}
