//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpworldoperationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_split_ops;
    const AGENT_COPY_AND_RELINK_ENTRY: u32 = 0x00cf_eca0;
    const ARRAY_REDUCE: u32 = 0x00c9_09d0;
    const ARRAY_RESERVE_EXACT: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ENTITY_ISLAND: u32 = 0xcc;
    const ISLAND_ARRAY_38: u32 = 0x38;
    const ISLAND_BUILD_UNION_FIND: u32 = 0x00d0_74c0;
    const ISLAND_ENTITIES: u32 = 0x48;
    const ISLAND_ENTITY_COUNT: u32 = 0x4c;
    const ISLAND_INDEX: u32 = 0x20;
    const ISLAND_TRACK_CAPACITY: u32 = 0x64;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00cb_1280;
    const UNION_FIND_CONSTRUCTOR: u32 = 0x00d2_7f70;
    const UNION_FIND_FILL_SIZES: u32 = 0x00d2_8120;
    const UNION_FIND_PICK_GROUP: u32 = 0x00d2_81b0;
    const UNION_FIND_REINDEX: u32 = 0x00d2_82c0;
    const WORLD_AFTER_SPLIT: u32 = 0x00c9_1230;
    const WORLD_AFTER_SPLIT_MOVE: u32 = 0x00c9_11f0;
    const WORLD_FIXED_ISLAND: u32 = 0x20;
    const ALLOCATE_BLOCK: u32 = 0x0300_0100;
    const ALLOCATOR_VTABLE: u32 = 0x0300_0000;
    const FREE_ARRAY: u32 = 0x0300_0120;
    const FREE_BLOCK: u32 = 0x0300_0110;
    const NEW_ISLAND_BYTES: u32 = 0x70;
    fn array(e: &mut Engine, header: u32, values: &[u32], capacity: u32) {
        let data = e.mem.alloc(capacity * 4 + 4);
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
        entity
    }
    #[test]
    fn hkp_world_operation_util_split_simulation_island() {
        Diff::new(entry!(0x00cb_6060, island_split_ops::hkpworldoperationutil::hkp_world_operation_util_split_simulation_island(Ptr, Ptr, Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let entity_groups = [0u32, 0];
                let group_sizes = [2u32];
                let count = 2u32;
                let router = e.mem.alloc(0x20);
                let stack = e.mem.alloc(0x1000);
                e.mem.set_u32(router, stack);
                for (i, group) in entity_groups.iter().enumerate() {
                    e.mem.set_u32(stack + 4 * i as u32, *group);
                }
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(router + 0x10, allocator);
                e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
                e.put_vtable(
                    ALLOCATOR_VTABLE,
                    &[0, ALLOCATE_BLOCK, FREE_BLOCK, 0, FREE_ARRAY],
                );
                e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
                let new_island = e.mem.alloc(NEW_ISLAND_BYTES);
                e.register_double(ALLOCATE_BLOCK, move |_, _| new_island.into_ret());
                for address in [FREE_BLOCK, FREE_ARRAY] {
                    e.register_double(address, |_, _| Ret::default());
                }
                for address in [
                    MEM_SET,
                    WORLD_AFTER_SPLIT_MOVE,
                    WORLD_AFTER_SPLIT,
                    AGENT_COPY_AND_RELINK_ENTRY,
                    ARRAY_REDUCE,
                    UNION_FIND_REINDEX,
                ] {
                    e.register_double(address, |_, _| Ret::default());
                }
                e.register_double(UNION_FIND_CONSTRUCTOR, move |e, a| {
                    e.mem.set_u32(a[0], a[1]);
                    e.mem.set_u32(a[0] + 4, a[2]);
                    Ret::default()
                });
                for addr in [
                    ISLAND_BUILD_UNION_FIND,
                    UNION_FIND_PICK_GROUP,
                    ARRAY_RESERVE_MORE,
                    ARRAY_RESERVE_EXACT,
                ] {
                    e.register_double(addr, |_, _| Ret::default());
                }
                e.register_double(UNION_FIND_FILL_SIZES, move |e, a| {
                    let array = a[1];
                    let data = e.mem.u32(array);
                    for (i, size) in group_sizes.iter().enumerate() {
                        e.mem.set_u32(data + 4 * i as u32, *size);
                    }
                    e.mem.set_u32(array + 4, group_sizes.len() as u32);
                    Ret::default()
                });
                let world = e.mem.alloc(0x400);
                let island = e.mem.alloc(0x80);
                e.mem.set_u32(island, 0);
                let list = e.mem.alloc(0x10);
                array(e, list, &[], 4);
                let entities: Vec<u32> = (0..count).map(|_| entity(e, island)).collect();
                array(e, island + ISLAND_ENTITIES, &entities, 8);
                e.mem.set_u32(island + ISLAND_ENTITY_COUNT, count);
                array(e, island + ISLAND_ARRAY_38, &[], 4);
                e.mem.set_u16(island + ISLAND_INDEX, 0);
                e.mem.set_u32(world + WORLD_FIXED_ISLAND, 0x7777);

                e.mem.set_u32(island + ISLAND_TRACK_CAPACITY, 0x8000_0000);

                args![island, world, list, 0u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00d2_7f70,0x00d0_74c0,0x00d2_8120,0x00cb_1280,0x00d2_81b0]).run()
            .assert_same();
    }
}
