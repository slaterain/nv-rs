//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpcpubroadphasejob {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::broad_phase_job_ops;
    const ADD_PAIRS: u32 = 0x00cf_7080;
    const ALLOCATE_SECTORS: u32 = 0x00d9_6530;
    const FIND_PAIRS: u32 = 0x00d0_c030;
    pub(crate) const FINISH_ADD_AND_GET_NEXT_JOB: u32 = 0x00d0_5020;
    const FIRE_IMPULSE_LIMIT_BREACHED: u32 = 0x00d0_1700;
    const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PREPARE_ENTITY: u32 = 0x00cb_5480;
    const REMOVE_PAIRS: u32 = 0x00cf_70f0;
    const ALLOCATOR: u32 = 0x0900_0000;
    const BUFFER_ALLOCATOR: u32 = 0x0910_0000;
    const SECOND: u32 = 0x99;
    pub(crate) const LOCK_ISLAND: u32 = 0x00c9_11d0;
    pub(crate) const UNLOCK_ISLAND: u32 = 0x00c9_1210;
    #[test]
    fn hk_cpu_broad_phase_job() {
        Diff::new(entry!(0x00d9_3ba0, broad_phase_job_ops::hkpcpubroadphasejob::hk_cpu_broad_phase_job(Ptr, u32, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                e.register_double(0x00d0_4e80, |_, _| 0x55u32.into_ret());
                let (threads, counter, flag, found, grant) = (1u32, 1u32, 1u8, (2u32, 1u32), 1u32);
                let top = e.mem.alloc(0x2000);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router, top);
                let allocator = e.mem.alloc(64);
                let vt = e.mem.alloc(64);
                e.mem.set_u32(allocator, vt);
                for slot in (0..64u32).step_by(4) {
                    e.mem.set_u32(vt + slot, ALLOCATOR + slot);
                    e.register_double(ALLOCATOR + slot, |_, _| Ret::default());
                }
                let buffer_allocator = e.mem.alloc(64);
                let vt = e.mem.alloc(64);
                e.mem.set_u32(buffer_allocator, vt);
                for slot in (0..64u32).step_by(4) {
                    e.mem.set_u32(vt + slot, BUFFER_ALLOCATOR + slot);
                    e.register_double(BUFFER_ALLOCATOR + slot, |_, _| Ret::default());
                }
                e.mem.set_u32(router + 0x10, allocator);
                e.mem.set_u32(router + 0x18, buffer_allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(ALLOCATOR + 0x24, move |_, _| Ret {
                    eax: grant,
                    ..Ret::default()
                });
                e.register_double(PREPARE_ENTITY, move |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(LOCK_ISLAND, move |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(UNLOCK_ISLAND, move |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(REMOVE_PAIRS, move |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(ADD_PAIRS, move |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(ALLOCATE_SECTORS, move |_, _| Ret {
                    eax: 0xabc0,
                    ..Ret::default()
                });
                e.register_double(FINISH_ADD_AND_GET_NEXT_JOB, move |_, _| Ret {
                    eax: 0x66,
                    ..Ret::default()
                });
                e.register_double(FIND_PAIRS, move |e, a| {
                    e.mem.set_u32(a[3] + 4, found.0);
                    e.mem.set_u32(a[4] + 4, found.1);
                    Ret::default()
                });
                e.register_double(FIRE_IMPULSE_LIMIT_BREACHED, |_, _| Ret::default());
                e.register_double(INTERLOCKED_EXCHANGE_ADD, move |e, a| {
                    let old = e.mem.u32(a[0]);
                    e.mem.set_u32(a[0], old.wrapping_add(a[1]));
                    Ret {
                        eax: old,
                        ..Ret::default()
                    }
                });
                let world = e.mem.alloc(0x400);
                e.mem.set_u32(world + 0x33c, 4);
                e.mem.set_u32(world + 0x64, 0x6400);
                e.mem.set_u32(world + 0x7c, 0x7000);
                e.mem.set_u32(world + 0xe0, 8);
                for word in 0..4 {
                    e.mem.set_u32(world + 0x1d0 + 4 * word, 0xa1 + word);
                }
                let owner = e.mem.alloc(0x120);
                e.mem.set_u32(owner, world);
                e.mem.set_u32(owner + 0x110, 0x1100);
                let island_holder = e.mem.alloc(0x100);
                e.mem.set_u32(island_holder + 0xcc, 0x1515);
                let hub = e.mem.alloc(8);
                e.mem.set_u32(hub, island_holder);
                let entity = e.mem.alloc(0x100);
                e.mem.set_u32(entity + 0x48, hub);
                e.mem.set_u32(entity + 0x4c, 0x4c4c);
                e.mem.set_u32(entity + 0x58, 0x58585);
                e.mem.set_u32(entity + 0x5c, 0x5c5c);
                let group = e.mem.alloc(0x100);
                e.mem.set_u32(group + 8, 1);
                e.mem.set_u32(group + 0xc, counter);
                e.mem.set_u32(group + 0x10, threads);
                e.mem.set_u8(group + 0x20, flag);
                let job = e.mem.alloc(0x80);
                e.mem.set_u32(job + 0x14, entity);
                e.mem.set_u32(job + 0x18, group);

                args![owner, SECOND, job].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00d0_c030,0x00c9_11d0,0x00cf_70f0,0x00cf_7080,0x00c9_1210,0x00d0_4e80]).run()
            .assert_same();
    }
}
