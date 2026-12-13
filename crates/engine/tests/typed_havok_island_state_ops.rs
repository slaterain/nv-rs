//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpworldoperationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_state_ops;
    const ARRAY_RESERVE_EXACT: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ENTITIES_CHECK: u32 = 0x00d2_8560;
    const ENTITY_ISLAND: u32 = 0xcc;
    const ENTITY_MOTION: u32 = 0xe0;
    const ISLAND_DIRTY_INDEX: u32 = 0x22;
    const ISLAND_ENTITIES: u32 = 0x48;
    const ISLAND_ENTITY_COUNT: u32 = 0x4c;
    const ISLAND_FLAGS_26: u32 = 0x26;
    const ISLAND_INDEX: u32 = 0x20;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
    const WORLD_INACTIVE_ISLANDS: u32 = 0x34;
    const WORLD_STEP_TIME: u32 = 0x1d0;
    const MOTION_VTABLE: u32 = 0x0300_0100;
    const SLOT_40: u32 = 0x0300_0040;
    const SLOT_44: u32 = 0x0300_0044;
    fn array(e: &mut Engine, header: u32, values: &[u32], capacity: u32) {
        let data = e.mem.alloc(capacity * 4);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, values.len() as u32);
        e.mem.set_u32(header + 8, capacity);
    }
    fn entity(e: &mut Engine, island: u32) -> u32 {
        let entity = e.mem.alloc(0x120);
        e.mem.set_u32(entity + ENTITY_ISLAND, island);
        e.mem.set_u32(entity + ENTITY_MOTION, MOTION_VTABLE);
        entity
    }
    fn grow(e: &mut Engine, array: u32, capacity: u32) -> Ret {
        let size = e.mem.u32(array + 4);
        let fresh = e.mem.alloc(capacity * 4);
        let old = e.mem.bytes(e.mem.u32(array), size * 4);
        e.mem.write(fresh, &old);
        e.mem.set_u32(array, fresh);
        e.mem.set_u32(array + 8, capacity);
        Ret::default()
    }
    fn island(e: &mut Engine, index: u16, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x80);
        e.mem.set_u32(island, ISLAND_VTABLE);
        e.mem.set_u16(island + ISLAND_INDEX, index);
        e.mem.set_u16(island + ISLAND_DIRTY_INDEX, 0xffff);
        array(e, island + ISLAND_ENTITIES, entities, 8);
        e.mem
            .set_u32(island + ISLAND_ENTITY_COUNT, entities.len() as u32);
        island
    }
    fn world(e: &mut Engine) -> u32 {
        e.mem.alloc(0x400)
    }
    const ISLAND_VTABLE: u32 = 0x0300_0200;
    const INTERNAL_MERGE_TWO_ISLANDS: u32 = 0x00cb_4c60;
    const WORLD_CHECK_DETERMINISM: u32 = 0x00c9_10b0;
    const WORLD_DIRTY_ISLANDS: u32 = 0x40;
    const WORLD_MIN_ISLAND_SIZE: u32 = 0xb4;
    const WORLD_WANT_ISLANDS: u32 = 0xc8;
    #[test]
    fn hkp_world_operation_util_internal_deactivate_island() {
        Diff::new(entry!(0x00cb_5310, island_state_ops::hkpworldoperationutil::hkp_world_operation_util_internal_deactivate_island(Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let router = e.mem.alloc(0x20);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
                e.register_double(ARRAY_RESERVE_MORE, |e, a| grow(e, a[1], 8));
                e.register_double(ARRAY_RESERVE_EXACT, |e, a| grow(e, a[1], a[2]));
e.put_vtable(MOTION_VTABLE, &[0; 0x12]);e.put_vtable(ISLAND_VTABLE, &[0x0300_0300]);for slot in [SLOT_40,SLOT_44,0x0300_0300]{e.register_double(slot,|_,_|Ret::default());}
                e.mem.set_u32(MOTION_VTABLE + 0x40, SLOT_40);
                e.mem.set_u32(MOTION_VTABLE + 0x44, SLOT_44);
                let w = world(e);
                let (resting, other) = (island(e, 1, &[]), island(e, 0, &[]));
                let (first, second) = (entity(e, resting), entity(e, resting));
                array(e, resting + ISLAND_ENTITIES, &[first, second], 4);
                e.mem.set_u32(resting + ISLAND_ENTITY_COUNT, 2);
                e.mem.set_u8(resting + ISLAND_FLAGS_26, 0b1011);
                array(e, w + WORLD_ACTIVE_ISLANDS, &[other, resting], 4);
                array(e, w + WORLD_INACTIVE_ISLANDS, &[0x1111], 4);
                e.mem.set_f32(w + WORLD_STEP_TIME, 2.5);

                e.register_double(ENTITIES_CHECK, |_, _| 0u32.into_ret());

                args![w, resting].to_vec()
            })
            .goes_by_address(&[0x00d2_8560]).run()
            .assert_same();
    }

    #[test]
    fn hkp_world_operation_util_cleanup_dirty_islands() {
        Diff::new(entry!(
            0x00cb_55d0,
            island_state_ops::hkpworldoperationutil::hkp_world_operation_util_cleanup_dirty_islands(
                Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let router = e.mem.alloc(0x20);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            e.register_double(ARRAY_RESERVE_MORE, |e, a| grow(e, a[1], 8));
            e.register_double(ARRAY_RESERVE_EXACT, |e, a| grow(e, a[1], a[2]));
            e.put_vtable(MOTION_VTABLE, &[0; 0x12]);
            e.put_vtable(ISLAND_VTABLE, &[0x0300_0300]);
            for slot in [SLOT_40, SLOT_44, 0x0300_0300] {
                e.register_double(slot, |_, _| Ret::default());
            }
            e.mem.set_u32(MOTION_VTABLE + 0x40, SLOT_40);
            e.mem.set_u32(MOTION_VTABLE + 0x44, SLOT_44);
            for address in [WORLD_CHECK_DETERMINISM, INTERNAL_MERGE_TWO_ISLANDS] {
                e.register_double(address, |_, _| Ret::default());
            }
            let w = world(e);
            let (small, mine) = (island(e, 0, &[]), island(e, 1, &[]));
            let (small_entity, my_entity) = (entity(e, small), entity(e, mine));
            array(e, small + ISLAND_ENTITIES, &[small_entity], 4);
            array(e, mine + ISLAND_ENTITIES, &[my_entity], 4);
            e.mem.set_u32(mine + ISLAND_ENTITY_COUNT, 1);
            array(e, w + WORLD_ACTIVE_ISLANDS, &[small, mine], 4);
            array(e, w + WORLD_DIRTY_ISLANDS, &[mine], 4);
            e.mem.set_u32(w + WORLD_MIN_ISLAND_SIZE, 10);
            e.mem.set_u8(w + WORLD_WANT_ISLANDS, 1);
            e.mem.set_u8(small + ISLAND_FLAGS_26, 4);

            e.mem.set_u8(mine + ISLAND_FLAGS_26, 0b0001_0101);

            args![w].to_vec()
        })
        .goes_by_address(&[0x00cb_3d10, 0x00cb_5570, 0x00c9_10b0])
        .run()
        .assert_same();
    }
}
