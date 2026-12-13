//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpsimulation {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_steps_ops;
    const APPLY_FORCES_AND_STEP: u32 = 0x00d2_8a30;
    const CHECK_MEMORY_FOR_INTEGRATION: u32 = 0x00d0_1bc0;
    const CLEANUP_DIRTY_ISLANDS: u32 = 0x00cb_55d0;
    const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;
    const FIRE_ISLAND_POST_INTEGRATE: u32 = 0x00d0_15a0;
    const FIRE_WORLD_POST_INTEGRATE: u32 = 0x00d0_1440;
    const GET_MEM_USAGE_FOR_INTEGRATION: u32 = 0x00c9_2b50;
    const MARK_ISLAND_INACTIVE: u32 = 0x00cb_5420;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SOLVER_SETUP_SOLVE: u32 = 0x00d8_8b50;
    const SOLVE_UPLOAD: u32 = 0x00d8_92d0;
    const WORLD_GET_MEMORY_WATCH_DOG: u32 = 0x00c9_3570;
    const WORLD_UNLOCK_FIRST: u32 = 0x00c9_1120;
    const WORLD_UNLOCK_SECOND: u32 = 0x00c9_1140;
    const GUARD_SLOTS: u32 = 0x0900_3000;
    fn object(e: &mut Engine, slots: u32, size: u32) -> u32 {
        let table = e.mem.alloc(0x40);
        let entries: Vec<u32> = (0..16).map(|slot| slots + 4 * slot).collect();
        e.put_vtable(table, &entries);
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    const DISPATCHER_ADD_PAIRS: u32 = 0x00cf_7080;
    const DISPATCHER_REMOVE_DUPLICATES: u32 = 0x00cf_7130;
    const DISPATCHER_REMOVE_PAIRS: u32 = 0x00cf_70f0;
    const SET_OUT_OF_MEMORY_STATE: u32 = 0x00d8_8040;
    const ALLOCATOR_SLOTS: u32 = 0x0900_2000;
    const BROAD_PHASE_SLOTS: u32 = 0x0900_1000;
    fn entities(e: &mut Engine) -> (u32, [u32; 2]) {
        let list = e.mem.alloc(8);
        let mut bodies = [0; 2];
        for (index, body) in bodies.iter_mut().enumerate() {
            *body = e.mem.alloc(0x60);
            for word in 0..8u32 {
                let value = 0x100 * (index as u32 + 1) + word;
                e.mem.set_u32(*body + 0x30 + 4 * word, value);
            }
            e.mem.set_u32(list + 4 * index as u32, *body);
        }
        e.mem.set_u32(bodies[0] + 0x30, 0x500);
        (list, bodies)
    }
    #[test]
    fn hkp_simulation_integrate_internal() {
        Diff::new(entry!(0x00cf_8da0, simulation_steps_ops::hkpsimulation::hkp_simulation_integrate_internal(Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                let stream = e.mem.alloc(0x200);
                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.set_global(PROFILE_SLOT, 3u32);
                e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
                let enough = 1u32;
                let watchdog = 0u32;
                let guard = object(e, GUARD_SLOTS, 0x10);
                e.register_double(GUARD_SLOTS + 0x20, move |_, _| Ret {
                    eax: enough,
                    ..Ret::default()
                });
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x18, guard);
                e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
                e.register_double(GET_MEM_USAGE_FOR_INTEGRATION, {
                    move |e, a| {
                        e.mem.set_u32(a[1], 0x999);
                        Ret::default()
                    }
                });
                e.register_double(WORLD_GET_MEMORY_WATCH_DOG, move |_, _| Ret {
                    eax: watchdog,
                    ..Ret::default()
                });
                e.register_double(APPLY_FORCES_AND_STEP, move |_, _| Ret {
                    eax: 2,
                    ..Ret::default()
                });
                e.register_double(SOLVER_SETUP_SOLVE, move |_, _| Ret {
                    eax: 6,
                    ..Ret::default()
                });
                for address in [
                    SOLVE_UPLOAD,
                    CLEANUP_DIRTY_ISLANDS,
                    CHECK_MEMORY_FOR_INTEGRATION,
                    ENTITY_BATCH_RECALC_AABB,
                    MARK_ISLAND_INACTIVE,
                    FIRE_ISLAND_POST_INTEGRATE,
                    FIRE_WORLD_POST_INTEGRATE,
                    WORLD_UNLOCK_FIRST,
                    WORLD_UNLOCK_SECOND,
                ] {
                    e.register_double(address, move |_, _| Ret {
                        eax: 0,
                        ..Ret::default()
                    });
                }
                let world = e.mem.alloc(0x400);
                for (lane, value) in [1.0f32, -2.0, 4.0, 0.0].into_iter().enumerate() {
                    e.mem.set_f32(world + 0x10 + 4 * lane as u32, value);
                }
                e.mem.set_f32(world + 0x300, 3.0);
                e.mem.set_i32(world + 0x2f4, 5);
                e.mem.set_u32(world + 0x1b8, 0x1b8);
                e.mem.set_u32(world + 0x78, 0x7878);
                e.mem.set_u32(world + 0x94, 1);
                e.mem.set_u32(world + 0x98, 7);
                e.mem.set_u32(world + 0x18c, 1);
                e.mem.set_u32(world + 0x174, 1);
                e.mem.set_u8(world + 0xd5, 1);
                e.mem.set_u8(world + 0x305, 0);
                e.mem.set_u8(world + 0x306, 1);
                e.mem.set_u8(world + 0x307, 3);
                let list = e.mem.alloc(8);
                let mut islands = [0; 2];
                for (index, island) in islands.iter_mut().enumerate() {
                    *island = e.mem.alloc(0x6c);
                    e.mem.set_u32(*island + 0xc, index as u32);
                    e.mem.set_u32(*island + 0x18, world);
                    e.mem.set_u32(*island + 0x48, 0x4800 + index as u32);
                    e.mem.set_u32(*island + 0x4c, 3 + index as u32);
                    e.mem.set_u8(*island + 0x26, 4);
                    e.mem.set_u32(list + 4 * index as u32, *island);
                }
                e.mem.set_u32(world + 0x28, list);
                e.mem.set_u32(world + 0x2c, 2);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0xc, world);
                let step = e.mem.alloc(0x10);
                for (word, value) in [1.0f32, 1.5, 0.5, 2.0].into_iter().enumerate() {
                    e.mem.set_f32(step + 4 * word as u32, value);
                }

                args![this, step].to_vec()
            })
            .goes_by_address(&[0x00d8_92d0,0x00c9_2b50,0x00c8_5750,0x00cf_8b00,0x00cf_a6e0,0x00cb_5420,0x00d0_15a0,0x00d2_8a30,0x00d1_a330,0x00d0_1440]).run()
            .assert_same();
    }

    #[test]
    fn hkp_simulation_collide_entities_broad_phase_discrete() {
        Diff::new(entry!(0x00cf_9c60, simulation_steps_ops::hkpsimulation::hkp_simulation_collide_entities_broad_phase_discrete(u32, i32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                let stream = e.mem.alloc(0x200);
                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.set_global(PROFILE_SLOT, 3u32);
                e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
                let available = 1u32;
                let new_pairs = 2u32;
                let removed_pairs = 1u32;
                let allocator = object(e, ALLOCATOR_SLOTS, 0x10);
                e.register_double(ALLOCATOR_SLOTS + 0x24, move |_, _| Ret {
                    eax: available,
                    ..Ret::default()
                });
                e.register_double(ALLOCATOR_SLOTS + 0x10, move |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                let router = e.mem.alloc(0x20);
                let top = e.mem.alloc(0x1000);
                e.mem.set_u32(router, top);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
                let owned = e.mem.alloc(0x40);
                let broad_phase = object(e, BROAD_PHASE_SLOTS, 0x10);
                e.register_double(BROAD_PHASE_SLOTS + 0x2c, {
                    move |e, a| {
                        e.mem.set_u32(a[4] + 4, new_pairs);
                        e.mem.set_u32(a[5] + 4, removed_pairs);
                        e.mem.set_u32(a[5], owned);
                        e.mem.set_u32(a[5] + 8, 8);
                        Ret::default()
                    }
                });
                let world = e.mem.alloc(0x400);
                e.mem.set_u32(world + 0x33c, 4);
                e.mem.set_u32(world + 0x58, broad_phase);
                e.mem.set_u32(world + 0x64, 0x6464);
                e.mem.set_u32(world + 0x78, 0x7878);
                e.mem.set_u32(world + 0x7c, 0x7c00);
                for address in [
                    ENTITY_BATCH_RECALC_AABB,
                    DISPATCHER_REMOVE_DUPLICATES,
                    DISPATCHER_REMOVE_PAIRS,
                    DISPATCHER_ADD_PAIRS,
                    SET_OUT_OF_MEMORY_STATE,
                ] {
                    e.register_double(address, move |_, _| Ret {
                        eax: 0,
                        ..Ret::default()
                    });
                }
                let (list, _) = entities(e);
                args![list, 2u32, world].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00d1_a330,0x00cf_7130,0x00cf_70f0,0x00cf_7080]).run()
            .assert_same();
    }
}
