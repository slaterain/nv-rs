//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod bhkworld {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::patching_ops::layouts::BhkWorld;
    use engine_typed::havok::{patching_ops, HAVOK};

    fn world_with(e: &mut Engine, hk_world: u32) -> Ptr<BhkWorld> {
        let this: Ptr<BhkWorld> = e.new_object();
        let mut slots = vec![0; 0x30];
        slots[0x94 / 4] = GETTER;
        e.put_vtable(0x0400_0000, &slots);
        e.mem.set_u32(this.addr(), 0x0400_0000);
        e.mem.set_u32(this.addr() + 0x98, hk_world);
        e.register_double(GETTER, |e, a| ret(e.mem.u32(a[0] + 0x98)));
        this
    }
    const GETTER: u32 = 0x0400_0094;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let array = e.mem.alloc(items.len() as u32 * 4 + 16);
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(array + i as u32 * 4, *item);
        }
        array
    }
    const REFERENCE_OWNER_NOTIFY: u32 = 0x0055_33f0;
    const MEMSET: u32 = 0x00ec_61c0;
    const SCOPE_WORD: u32 = 0x2b4;
    fn memset_double(e: &mut Engine) {
        e.register_double(MEMSET, |e, a| {
            e.mem.write(a[0], &vec![0; a[2] as usize]);
            Ret::default()
        });
    }
    fn scope_marker(e: &mut Engine) -> u32 {
        let tls = e.tls();
        e.mem.set_u32(tls + SCOPE_WORD, 7);
        tls
    }
    #[test]
    fn scaled_broad_phase_shift_scales_the_input_with_a_zero_w() {
        Diff::new(entry!(
            0x00c6_8750,
            patching_ops::bhkworld::scaled_broad_phase_shift_scales_the_input_with_a_zero_w(
                Ptr<BhkWorld>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c6_6c00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = world_with(e, 0x0500_0000);
            e.set_global(0x0126_77d8, 2.0f32);
            let input = e.mem.alloc(16);
            for (i, value) in [1.0f32, 2.5, -3.0].into_iter().enumerate() {
                e.mem.set_f32(input + i as u32 * 4, value);
            }
            e.register_double(0x00c9_6a20, |_e, _a| Ret::default());

            args![this, input].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn scene_visit_marks_flags_calls_back_and_recurses_into_children() {
        Diff::new(entry!(
            0x00c6_8900,
            patching_ops::bhkworld::scene_visit_marks_flags_calls_back_and_recurses_into_children(
                Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let request = e.mem.alloc(0x10);
            e.mem.set_u8(request + 4, 1);

            let found = 0x0888_0000u32;
            e.put_vtable(0x0400_6000, &[0; 0x20]);
            e.mem.set_u32(0x0400_6000 + 0x38, 0x0400_6038);
            e.register_double(0x0400_6038, move |_, _| ret(found));
            let holder = e.mem.alloc(8);
            e.mem.set_u32(holder, 0x0400_6000);

            e.put_vtable(0x0400_6100, &[0, 0, 0, 0x0400_610c]);
            let root = e.mem.alloc(0xb0);
            e.mem.set_u32(root, 0x0400_6100);
            e.register_double(0x0400_610c, move |_, a| ret(a[0]));
            let child = e.mem.alloc(0xb0);
            e.put_vtable(0x0400_6200, &[0, 0, 0, 0x0400_620c]);
            e.register_double(0x0400_620c, |_, _| Ret::default());
            e.mem.set_u32(child, 0x0400_6200);
            e.mem.set_u32(child + 0x1c, holder);
            e.mem.set_u32(child + 0x30, 0x1f);
            let children = pointer_array(e, &[child, 0]);
            e.mem.set_u32(root + 0xa0, children);
            e.mem.set_u16(root + 0xa6, 2);
            e.register_double(0x0400_6300, |_, _| Ret::default());

            args![root, request, 0x0400_6300u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn request_callback_table_dispatches_by_kind() {
        Diff::new(entry!(
            0x00c6_8e90,
            patching_ops::bhkworld::request_callback_table_dispatches_by_kind(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let request = e.mem.alloc(0x10);
            e.mem.set_u32(request + 8, 2);
            e.set_global(0x011a_fe88 + 8, 0x0400_a000u32);
            let holder = e.mem.alloc(8);
            e.put_vtable(0x0400_a100, &[0; 0x20]);
            e.mem.set_u32(0x0400_a100 + 0x38, 0x0400_a138);
            e.mem.set_u32(holder, 0x0400_a100);
            e.register_double(0x0400_a138, |_, _| ret(0x0aaa_0000));
            let object = e.mem.alloc(0x40);
            e.mem.set_u32(object + 0x1c, holder);
            e.register_double(0x0400_a000, |_, _| Ret::default());

            args![object, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn notifies_and_stores_the_value() {
        Diff::new(entry!(
            0x00c6_a620,
            patching_ops::bhkworld::notifies_and_stores_the_value(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = e.mem.alloc(0x40);
            e.register_double(REFERENCE_OWNER_NOTIFY, move |_, _a| Ret::default());

            args![this, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn action_batch_flush_clamps_and_skips_without_a_world() {
        Diff::new(entry!(
            0x00c6_aac0,
            patching_ops::bhkworld::action_batch_flush_clamps_and_skips_without_a_world(
                Ptr<BhkWorld>,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _scope = scope_marker(e);
            let this = world_with(e, 0);
            memset_double(e);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpaabbtreeworldmanager {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::patching_ops;
    const MAP_GET: u32 = 0x00cb_1980;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn entity(e: &mut Engine) -> u32 {
        e.mem.alloc(0x60)
    }
    fn install_map(e: &mut Engine, present: Vec<u32>) {
        e.register_double(MAP_GET, move |e, a| {
            assert_eq!(e.mem.u32(a[2]), a[1]);
            Ret {
                eax: u32::from(!present.contains(&a[1])),
                ..Ret::default()
            }
        });
        nothing(e, MAP_INSERT);
    }
    fn install_router(e: &mut Engine) -> Router {
        install_router_with(e, 0x16, 0)
    }
    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let list = put_words(e, entities);
        e.mem.set_u32(island + 0x48, list);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }
    fn manager(e: &mut Engine) -> u32 {
        e.mem.alloc(0x80)
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Router {
        router: u32,
        allocator: u32,
    }
    fn install_router_with(e: &mut Engine, granted: u32, fail_size: u32) -> Router {
        let table = e.mem.alloc(0x20);
        for (slot, double) in [
            (4, TAKE),
            (8, FREE_BLOCK),
            (0xc, TAKE_SIZED),
            (0x10, FREE_DATA),
        ] {
            e.mem.set_u32(table + slot, double);
        }
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(TAKE, move |e, a| Ret {
            eax: if a[1] == fail_size {
                0
            } else {
                e.mem.alloc(a[1])
            },
            ..Ret::default()
        });
        e.register_double(TAKE_SIZED, move |e, a| {
            let wanted = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], granted);
            Ret {
                eax: e.mem.alloc(wanted),
                ..Ret::default()
            }
        });
        nothing(e, FREE_BLOCK);
        nothing(e, FREE_DATA);
        Router { router, allocator }
    }
    fn nothing(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }
    fn put_words(e: &mut Engine, words: &[u32]) -> u32 {
        let at = e.mem.alloc(4 * words.len() as u32 + 4);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, *word);
        }
        at
    }
    const FREE_BLOCK: u32 = 0x0900_0002;
    const FREE_DATA: u32 = 0x0900_0004;
    const TAKE: u32 = 0x0900_0001;
    const TAKE_SIZED: u32 = 0x0900_0003;
    #[test]
    fn records_the_flagged_collidables_with_minus_one() {
        Diff::new(entry!(
            0x00d0_89f0,
            patching_ops::hkpaabbtreeworldmanager::records_the_flagged_collidables_with_minus_one(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _router = install_router(e);
            install_map(e, vec![]);
            let mgr = manager(e);
            let ents: Vec<u32> = (0..3).map(|_| entity(e)).collect();
            for (ent, flag) in ents.iter().zip([1u8, 0, 1]) {
                e.mem.set_u8(ent + 0x10 + 0x18, flag);
            }
            let isl = island(e, &ents);
            e.mem.set_u8(mgr + 0x68, 5);
            args![mgr + 0x1c, isl].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn records_the_flagged_collidables_with_one() {
        Diff::new(entry!(
            0x00d0_8a40,
            patching_ops::hkpaabbtreeworldmanager::records_the_flagged_collidables_with_one(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _router = install_router(e);
            install_map(e, vec![]);
            let mgr = manager(e);
            let ents: Vec<u32> = (0..3).map(|_| entity(e)).collect();
            for (ent, flag) in ents.iter().zip([1u8, 0, 1]) {
                e.mem.set_u8(ent + 0x10 + 0x18, flag);
            }
            let isl = island(e, &ents);
            e.mem.set_u8(mgr + 0x68, 5);
            args![mgr + 0x1c, isl].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcontinuoussimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::patching_ops;
    use engine_typed::havok::patching_ops::layouts::HkpContinuousSimulation;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BROAD_PHASE_LOCK: u32 = 0x00d9_7050;
    const BROAD_PHASE_UNLOCK: u32 = 0x00d9_7060;
    const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;
    const ENTITY_MOTION_TYPE: u32 = 0xe8;
    const ENTITY_SIMULATION_ISLAND: u32 = 0xcc;
    const ENTITY_STORAGE_INDEX: u32 = 0xa8;
    const ENTITY_UID: u32 = 0xd4;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const REMOVE_DUPLICATES: u32 = 0x00cf_7130;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const WORLD_BROAD_PHASE: u32 = 0x58;
    const WORLD_COLLISION_DISPATCHER: u32 = 0x80;
    const WORLD_COLLISION_INPUT: u32 = 0x78;
    const ALLOCATE_FN: u32 = 0x0400_2104;
    const ALLOCATOR: u32 = ROUTER_BLOCK + 0x40;
    const ALLOCATOR_VTABLE: u32 = 0x0400_2000;
    const CAN_ALLOCATE_FN: u32 = 0x0400_2124;
    const DELETE_FN: u32 = 0x0400_2108;
    const FREE_FN: u32 = 0x0400_2110;
    const ROUTER_BLOCK: u32 = 0x0400_1000;
    const STACK_BASE: u32 = 0x0500_0000;
    const STREAM: u32 = 0x0400_3000;
    const STREAM_RECORDS: u32 = 0x0400_3100;
    fn body(e: &mut Engine, motion_type: u8, uid: u32, storage_index: u16, island: u32) -> u32 {
        let body = e.mem.alloc(0x220);
        e.mem.set_u8(body + ENTITY_MOTION_TYPE, motion_type);
        e.mem.set_u32(body + ENTITY_UID, uid);
        e.mem.set_u16(body + ENTITY_STORAGE_INDEX, storage_index);
        e.mem.set_u32(body + ENTITY_SIMULATION_ISLAND, island);
        body
    }
    fn bounded_body(e: &mut Engine, low: [u32; 3], high: [u32; 3]) -> u32 {
        let body = e.mem.alloc(0x220);
        for axis in 0..3u32 {
            e.mem.set_u32(body + 0x30 + 4 * axis, low[axis as usize]);
            e.mem.set_u32(body + 0x40 + 4 * axis, high[axis as usize]);
            e.mem.set_u8(body + 0x3c + axis, axis as u8 + 1);
            e.mem.set_u8(body + 0x4c + axis, 1);
        }
        e.mem.set_u8(body + 0x3f, 1);
        body
    }
    fn quiet(e: &mut Engine, addresses: &[u32]) {
        for &address in addresses {
            e.register_double(address, |_, _| Ret::default());
        }
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn virtual_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    fn word_array(e: &mut Engine, items: &[u32], capacity: u32) -> u32 {
        let array = e.mem.alloc(16);
        let data = e.mem.alloc(4 * capacity.max(1));
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        array
    }
    fn world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0x400);
        let input = e.mem.alloc(0x100);
        e.mem.set_u32(world + WORLD_COLLISION_INPUT, input);
        let dispatcher = e.mem.alloc(0x2000);
        e.mem
            .set_u32(world + WORLD_COLLISION_DISPATCHER, dispatcher);
        e.mem.set_u32(input, dispatcher);
        world
    }
    const EVENT_CONTACT_MANAGER: u32 = 0x14;
    const EVENT_ENTITY_A: u32 = 0xc;
    const EVENT_ENTITY_B: u32 = 0x10;
    const EVENT_TIME: u32 = 0;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_DESTRUCTOR: u32 = 0x00a2_9680;
    const MAP_FIND_KEY: u32 = 0x00cb_18f0;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const TOI_EVENT_SIZE: u32 = 0x70;
    const WORLD_SIMULATION: u32 = 8;
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    fn events(e: &mut Engine, this: Ptr<HkpContinuousSimulation>, count: i32) -> u32 {
        let data = e.mem.alloc(TOI_EVENT_SIZE * count.max(1) as u32);
        e.set(this, HkpContinuousSimulation::event_data, data);
        e.set(this, HkpContinuousSimulation::event_count, count);
        e.set(
            this,
            HkpContinuousSimulation::event_capacity,
            0x8000_0000 | count as u32,
        );
        data
    }
    fn map_doubles(e: &mut Engine) -> Rc<RefCell<Vec<u32>>> {
        let keys: Rc<RefCell<Vec<u32>>> = Rc::default();
        e.register_double(MAP_RESERVE, |e, a| {
            e.mem.set_i32(a[0] + 8, 7);
            Ret::default()
        });
        let inserted = keys.clone();
        e.register_double(MAP_INSERT, move |_, a| {
            inserted.borrow_mut().push(a[2]);
            Ret::default()
        });
        let known = keys.clone();
        e.register_double(MAP_FIND_KEY, move |_, a| {
            ret(if known.borrow().contains(&a[1]) { 0 } else { 8 })
        });
        quiet(e, &[MAP_CLEAR_AND_DEALLOCATE, MAP_DESTRUCTOR]);
        keys
    }
    fn reporting_manager(e: &mut Engine, address: u32, seen: Seen) -> u32 {
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        virtual_object(e, &[(0x20, address)])
    }
    fn set_event(e: &mut Engine, event: u32, time: f32, first: u32, second: u32, manager: u32) {
        e.mem.set_f32(event + EVENT_TIME, time);
        e.mem.set_u32(event + EVENT_ENTITY_A, first);
        e.mem.set_u32(event + EVENT_ENTITY_B, second);
        e.mem.set_u32(event + EVENT_CONTACT_MANAGER, manager);
    }
    fn simulation(e: &mut Engine, world: u32) -> Ptr<HkpContinuousSimulation> {
        let this: Ptr<HkpContinuousSimulation> = e.new_object();
        e.set(this, HkpContinuousSimulation::world, Ptr::new(world));
        e.mem.set_u32(world + WORLD_SIMULATION, this.addr());
        this
    }
    const ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const CALC_CONTENT_STATISTICS_BASE: u32 = 0x00c9_0360;
    const MAP_GET_MEM_SIZE: u32 = 0x00cb_17e0;
    const SIM_ENTITIES_MAP: u32 = 0x3c;
    const BASE_RESET_COLLISION_INFORMATION: u32 = 0x00cf_a430;
    const BACK_STEP_MOTION_STATE: u32 = 0x00cf_1b10;
    const ENTITY_MOTION_STATE: u32 = 0xf0;
    const ISLAND_ENTITY_COUNT: u32 = 0x4c;
    const ISLAND_ENTITY_DATA: u32 = 0x48;
    const WORLD_GET_CURRENT_PSI_TIME: u32 = 0x00c9_1030;
    fn write_vec4(e: &mut Engine, address: u32, value: [f32; 4]) {
        for (i, lane) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * i as u32, *lane);
        }
    }
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BASE_SIMULATION_CONSTRUCTOR: u32 = 0x00cf_87c0;
    const RESOURCE_MANAGER_CONSTRUCTOR: u32 = 0x00d9_fb90;
    const WORLD_SIZE_OF_TOI_EVENT_QUEUE: u32 = 0x334;
    const BASE_SIMULATION_DESTRUCTOR: u32 = 0x00cf_86d0;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const COLLIDABLE_OWNER_OFFSET: u32 = 0x10;
    const ENTITY_COLLIDABLE: u32 = 0x10;
    const ENTRY_QUALITY_INDEX: u32 = 0xc;
    const GET_COLLISION_ENTRIES_SORTED: u32 = 0x00d0_8260;
    const INTERPOLATE_MOTION_STATE: u32 = 0x00cf_1510;
    const DISPATCHER_ADD_PAIRS: u32 = 0x00cf_7080;
    const DISPATCHER_REMOVE_PAIRS: u32 = 0x00cf_70f0;
    const WORLD_BROAD_PHASE_DISPATCHER: u32 = 0x64;
    const WORLD_BROAD_PHASE_UPDATE_SIZE: u32 = 0x33c;
    const WORLD_COLLISION_FILTER: u32 = 0x7c;
    const WORLD_LOCK_ISLAND: u32 = 0x00c9_11d0;
    const WORLD_UNLOCK_ISLAND: u32 = 0x00c9_1210;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ENTRY_COLLIDABLE_A: u32 = 0x10;
    const ENTRY_COLLIDABLE_B: u32 = 0x14;
    const ENTRY_CONTACT_MANAGER: u32 = 8;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MEM_SET: u32 = 0x00cb_1280;
    const OUTPUT_TOI_TIME: u32 = 0x3030;
    const PROCESS_AGENT: u32 = 0x00cf_edd0;
    const TOI_TIME_NOT_SET: u32 = 0x0104_da48;
    const TOI_TIME_SENTINEL: u32 = 0x0104_e138;
    fn agent_entry(e: &mut Engine, manager: u32, quality: i8, first: u32, second: u32) -> u32 {
        let entry = e.mem.alloc(0x20);
        e.mem.set_u32(entry + ENTRY_CONTACT_MANAGER, manager);
        e.mem.set_i8(entry + ENTRY_QUALITY_INDEX, quality);
        for (slot, body) in [(ENTRY_COLLIDABLE_A, first), (ENTRY_COLLIDABLE_B, second)] {
            let collidable = body + ENTITY_COLLIDABLE;

            e.mem.set_i8(
                collidable + COLLIDABLE_OWNER_OFFSET,
                -(ENTITY_COLLIDABLE as i8),
            );
            e.mem.set_u32(entry + slot, collidable);
        }
        entry
    }
    fn pair_array(e: &mut Engine, pairs: &[(u32, u32)]) -> u32 {
        let array = e.mem.alloc(16);
        let data = e.mem.alloc(8 * pairs.len().max(1) as u32);
        for (i, (entry, other)) in pairs.iter().enumerate() {
            e.mem.set_u32(data + 8 * i as u32, *entry);
            e.mem.set_u32(data + 8 * i as u32 + 4, *other);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, pairs.len() as u32);
        e.mem.set_u32(array + 8, 0x8000_0000 | pairs.len() as u32);
        array
    }
    const ENTITY_QUALITY_TYPE: u32 = 0x2a;
    const FREEZE_MOTION_STATE: u32 = 0x00cf_1d50;
    const INVALIDATE_TIM: u32 = 0x00cc_0ea0;
    fn set_vtable(e: &mut Engine, object: u32, slots: &[(u32, u32)]) {
        let vtable = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        e.mem.set_u32(object, vtable);
    }
    const ENTITY_MASTER_CONSTRAINTS: u32 = 0xac;
    const ENTITY_MASTER_CONSTRAINT_COUNT: u32 = 0xb0;
    const ENTITY_SLAVE_CONSTRAINTS: u32 = 0xb4;
    const ENTITY_SLAVE_CONSTRAINT_COUNT: u32 = 0xb8;
    const ENTITY_WORLD: u32 = 8;
    const INSTANCE_INTERNAL: u32 = 0x30;
    const INSTANCE_PRIORITY: u32 = 0x1c;
    const INTERNAL_ENTITY_A: u32 = 4;
    const INTERNAL_ENTITY_B: u32 = 8;
    const QUICK_SORT_RECURSIVE: u32 = 0x00dd_7d00;
    fn instance(e: &mut Engine, first: u32, second: u32, priority: u8) -> u32 {
        let instance = e.mem.alloc(0x40);
        let internal = e.mem.alloc(0x40);
        e.mem.set_u32(instance + INSTANCE_INTERNAL, internal);
        e.mem.set_u32(internal, instance);
        e.mem.set_u32(internal + INTERNAL_ENTITY_A, first);
        e.mem.set_u32(internal + INTERNAL_ENTITY_B, second);
        e.mem.set_u8(instance + INSTANCE_PRIORITY, priority);
        instance
    }
    const FIRE_ISLAND_POST_COLLIDE_CALLBACK: u32 = 0x00d0_1650;
    const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
    const WORLD_INTEGER_2F4: u32 = 0x2f4;
    const WORLD_ISLAND_POST_COLLIDE_LISTENER_COUNT: u32 = 0x198;
    const WORLD_VALUE_300: u32 = 0x300;
    fn collide_fixture(e: &mut Engine) -> (u32, Ptr<HkpContinuousSimulation>, u32, u32) {
        let world = world(e);
        let this = simulation(e, world);
        let island = e.mem.alloc(0x80);
        let islands = word_array(e, &[island], 1);
        for k in 0..3 {
            let word = e.mem.u32(islands + 4 * k);
            e.mem.set_u32(world + WORLD_ACTIVE_ISLANDS + 4 * k, word);
        }
        let step_info = e.mem.alloc(0x10);
        for (k, value) in [1.0f32, 3.0, 2.0, 0.5].iter().enumerate() {
            e.mem.set_f32(step_info + 4 * k as u32, *value);
        }
        e.mem.set_f32(world + WORLD_VALUE_300, 2.0);
        e.mem.set_i32(world + WORLD_INTEGER_2F4, 3);
        e.set_global(TOI_TIME_NOT_SET, 123.0f32);
        (world, this, island, step_info)
    }
    const BASE_SIMULATION_CALLBACK_FUNCTION: u32 = 0x00cf_9480;
    const HK_SOLVE_UPLOAD: u32 = 0x00d8_92d0;
    const INTERNAL_ADD_ACCUMULATORS: u32 = 0x00d8_8670;
    const INTERNAL_ADD_JACOBIAN_SCHEMAS: u32 = 0x00d8_8760;
    const ONE_STEP_INTEGRATE: u32 = 0x00d8_8580;
    const SET_ROTATION: u32 = 0x00cb_2d90;
    const SOLVE_STEP_JACOBIANS: u32 = 0x00d8_aac0;
    const SUB_SOLVE: u32 = 0x00d8_8340;
    fn solve_fixture(e: &mut Engine, rounds: i32) -> Solve {
        let world = world(e);
        let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
        let island = e.mem.alloc(0x80);
        e.mem.set_u32(island + 0x18, world);
        let simulation_object = virtual_object(e, &[(0x48, 0x0600_0148)]);
        e.mem.set_u32(world + WORLD_SIMULATION, simulation_object);
        let a = body(e, 1, 1, 0, island);
        let b = body(e, 1, 2, 1, island);
        for body in [a, b] {
            e.mem.set_u32(body + ENTITY_WORLD, world);
            let ms = body + ENTITY_MOTION_STATE;
            write_vec4(e, ms + 0x80, [1.0, 2.0, 3.0, 0.0]);
            write_vec4(e, ms + 0x50, [10.0, 20.0, 30.0, 40.0]);
        }
        let entity_array = word_array(e, &[a, b], 2);
        e.mem
            .set_u32(island + ISLAND_ENTITY_DATA, e.mem.u32(entity_array));
        e.mem.set_u32(island + ISLAND_ENTITY_COUNT, 2);

        let manager = virtual_object(e, &[(0x14, 0x0600_0214), (0x10, 0x0600_0210)]);
        let contact_manager = virtual_object(e, &[(0x48, 0x0600_0248)]);
        let event = e.mem.alloc(TOI_EVENT_SIZE);
        set_event(e, event, 1.0, a, b, contact_manager);
        let limits = e.mem.alloc(0x20);
        for (k, word) in [1u32, 100, 100, 100, rounds as u32, 1].iter().enumerate() {
            e.mem.set_u32(limits + 4 * k as u32, *word);
        }
        let solver = e.mem.alloc(0x80);
        let accumulators = e.mem.alloc(0x400);
        e.mem.set_u32(solver + 0xc, accumulators);
        let solver_table = e.mem.alloc(0x400);
        e.mem.set_u32(solver + 0x18, solver_table);
        let table = e.mem.alloc(8);
        let flags = e.mem.alloc(4);
        e.mem.set_u32(flags, table);
        let bodies = word_array(e, &[], 8);

        e.register_double(SET_ROTATION, |e, a| {
            write_vec4(e, a[0], [1.0, 0.0, 0.0, 0.0]);
            write_vec4(e, a[0] + 0x10, [0.0, 1.0, 0.0, 0.0]);
            write_vec4(e, a[0] + 0x20, [0.0, 0.0, 1.0, 0.0]);
            Ret::default()
        });
        quiet(
            e,
            &[
                INTERPOLATE_MOTION_STATE,
                BACK_STEP_MOTION_STATE,
                INVALIDATE_TIM,
                HK_SOLVE_UPLOAD,
                INTERNAL_ADD_ACCUMULATORS,
                INTERNAL_ADD_JACOBIAN_SCHEMAS,
                SUB_SOLVE,
                ONE_STEP_INTEGRATE,
                SOLVE_STEP_JACOBIANS,
                GET_COLLISION_ENTRIES_SORTED,
                0x0600_0148,
                0x0600_0248,
                0x0600_0214,
                0x0600_0210,
            ],
        );
        Solve {
            world,
            input,
            island,
            a,
            b,
            event,
            manager,
            contact_manager,
            limits,
            solver,
            flags,
            table,
            bodies,
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Solve {
        world: u32,
        input: u32,
        island: u32,
        a: u32,
        b: u32,
        event: u32,
        manager: u32,
        contact_manager: u32,
        limits: u32,
        solver: u32,
        flags: u32,
        table: u32,
        bodies: u32,
    }
    const FIRE_POST_SIMULATION_CALLBACK: u32 = 0x00d0_1380;
    const SNAP_SIMULATE_TIME: u32 = 0x00cf_89c0;
    const WORLD_POST_SIMULATION_LISTENER_COUNT: u32 = 0x168;
    fn toi_simulation(
        e: &mut Engine,
        queued: &[(f32, u32, u32)],
    ) -> (u32, Ptr<HkpContinuousSimulation>, u32) {
        let world = world(e);
        let this = simulation(e, world);
        set_vtable(e, this.addr(), &[(0x44, 0x0600_1044), (0x3c, 0x0600_103c)]);
        e.register_double(0x0600_1044, |_, _| Ret::default());
        e.register_double(0x0600_103c, |_, _| Ret::default());
        let manager = virtual_object(
            e,
            &[
                (0x44, 0x0600_0044),
                (0x20, 0x0600_0020),
                (0x48, 0x0600_0048),
            ],
        );
        e.register_double(0x0600_0044, |_, _| Ret::default());
        e.register_double(0x0600_0020, |_, _| Ret::default());
        e.register_double(0x0600_0048, |_, _| Ret::default());
        let data = events(e, this, queued.len() as i32);
        for (i, (time, uid_a, uid_b)) in queued.iter().enumerate() {
            let a = body(e, 1, *uid_a, 0, 0x111);
            let b = body(e, 1, *uid_b, 0, 0x222);
            set_event(e, data + i as u32 * TOI_EVENT_SIZE, *time, a, b, manager);
        }
        (world, this, manager)
    }
    const COLLISION_INPUT_STEP_INFO: u32 = 0x50;
    const RIGID_MOTION_UTIL_STEP: u32 = 0x00d2_8680;
    const ARRAY_INSERT_AT: u32 = 0x00cd_1e20;
    #[test]
    fn hkp_continuous_simulation_collide_entities_broad_phase_continuous_find_pairs() {
        Diff::new(entry!(0x00d0_c030, patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_collide_entities_broad_phase_continuous_find_pairs(u32, i32, u32, u32, u32))).goes_by_address(&[0x00c8_5750,0x00d1_a330,0x00d9_7050,0x00d9_7060,0x00cf_7130]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(ROUTER_BLOCK, 0x1000);
        e.map(STREAM, 0x1000);
        e.map(STACK_BASE, 0x4_0000);
        e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
        e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[
                0,
                ALLOCATE_FN,
                DELETE_FN,
                0,
                FREE_FN,
                0,
                0,
                0,
                0,
                CAN_ALLOCATE_FN,
            ],
        );
        e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
        e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(DELETE_FN, |_, _| Ret::default());
        e.register_double(FREE_FN, |_, _| Ret::default());
        e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
        e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
        e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, |_, a| {
            assert_eq!(a, [5]);
            ret(STREAM)
        });

        let world = world(e);
        let broad_phase = virtual_object(e, &[(0x2c, 0x0600_002c)]);
        e.mem.set_u32(broad_phase + 0x10, 1);
        e.mem.set_u32(world + WORLD_BROAD_PHASE, broad_phase);
        let first = bounded_body(e, [10, 20, 30], [50, 60, 70]);

        let second = bounded_body(e, [100, 20, 30], [5, 60, 70]);
        let entities = word_array(e, &[first, second], 2);
        let added = word_array(e, &[], 4);
        let removed = word_array(e, &[], 4);
        quiet(
            e,
            &[BROAD_PHASE_LOCK, BROAD_PHASE_UNLOCK, REMOVE_DUPLICATES],
        );
        e.register_double(ENTITY_BATCH_RECALC_AABB, |e, a| {

            let body = e.mem.u32(a[1]);
            for (axis, (low, high)) in [(11u32, 9u32), (22, 9), (33, 9)].iter().enumerate() {
                e.mem.set_u32(body + 0x30 + 4 * axis as u32, *low);
                e.mem.set_u32(body + 0x40 + 4 * axis as u32, *high);
            }
            Ret::default()
        });
        let captured = Rc::new(RefCell::new((vec![], vec![])));
        let captured_in = captured.clone();
        e.register_double(0x0600_002c, move |e, a| {
            *captured_in.borrow_mut() = (e.mem.bytes(a[1], 8), e.mem.bytes(a[2], 64));

            e.mem.set_u32(a[4] + 4, 1);
            Ret::default()
        });
        let list = e.mem.u32(entities);

args![list, 2i32, world, added, removed].to_vec()
}).run().assert_same();
    }

    #[test]
    fn c290_cancels_the_events_of_the_listed_bodies() {
        Diff::new(entry!(
            0x00d0_c290,
            patching_ops::hkpcontinuoussimulation::c290_cancels_the_events_of_the_listed_bodies(
                Ptr<HkpContinuousSimulation>,
                u32,
                i32,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_1fe0, 0x00cb_18f0, 0x00cb_1a90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(ROUTER_BLOCK, 0x1000);
            e.map(STREAM, 0x1000);
            e.map(STACK_BASE, 0x4_0000);
            e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
            e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[
                    0,
                    ALLOCATE_FN,
                    DELETE_FN,
                    0,
                    FREE_FN,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOCATE_FN,
                ],
            );
            e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
            e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
            e.register_double(DELETE_FN, |_, _| Ret::default());
            e.register_double(FREE_FN, |_, _| Ret::default());
            e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
            e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
            e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, |_, a| {
                assert_eq!(a, [5]);
                ret(STREAM)
            });

            let _keys = map_doubles(e);
            let world = world(e);
            let this = simulation(e, world);
            let seen = Seen::default();
            let a = body(e, 1, 1, 0, 0x111);
            let b = body(e, 1, 2, 0, 0x222);
            let c = body(e, 5, 3, 0, 0x333);
            let d = body(e, 1, 4, 0, 0x444);
            let f = body(e, 1, 5, 0, 0x555);
            let data = events(e, this, 3);
            let managers: Vec<u32> = (0..3)
                .map(|_| reporting_manager(e, 0x0600_0020, seen.clone()))
                .collect();

            set_event(e, data, 1.0, c, a, managers[0]);
            set_event(e, data + TOI_EVENT_SIZE, 2.0, d, f, managers[1]);
            set_event(e, data + 2 * TOI_EVENT_SIZE, 3.0, f, b, managers[2]);
            let entities = word_array(e, &[a, b], 2);
            let list = e.mem.u32(entities);

            let _frame = e.next_stack_local(0x1c);
            args![this, list, 2i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_calc_content_statistics() {
        Diff::new(entry!(0x00d0_c8d0, patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_calc_content_statistics(Ptr<HkpContinuousSimulation>, u32, u32))).goes_by_address(&[0x00d0_6f80,0x00cb_17e0,0x00c9_0360]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(ROUTER_BLOCK, 0x1000);
        e.map(STREAM, 0x1000);
        e.map(STACK_BASE, 0x4_0000);
        e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
        e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[
                0,
                ALLOCATE_FN,
                DELETE_FN,
                0,
                FREE_FN,
                0,
                0,
                0,
                0,
                CAN_ALLOCATE_FN,
            ],
        );
        e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
        e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(DELETE_FN, |_, _| Ret::default());
        e.register_double(FREE_FN, |_, _| Ret::default());
        e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
        e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
        e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, |_, a| {
            assert_eq!(a, [5]);
            ret(STREAM)
        });

        let world = world(e);
        let this = simulation(e, world);
        let _data = events(e, this, 2);

        e.set(this, HkpContinuousSimulation::event_capacity, 4);
        let manager = e.mem.alloc(0x20);
        e.set(
            this,
            HkpContinuousSimulation::toi_resource_manager,
            Ptr::new(manager),
        );
        let map_data = e.mem.alloc(0x40);
        e.mem.set_u32(this.addr() + SIM_ENTITIES_MAP, map_data);
        e.register_double(ALLOCATED_SIZE, |_, a| ret(a[1] + 1));
        e.register_double(MAP_GET_MEM_SIZE, |_, _a| {

            ret(0x40)
        });
        quiet(
            e,
            &[CALC_CONTENT_STATISTICS_BASE, 0x0600_000c, 0x0600_0014],
        );
        let collector = virtual_object(e, &[(0xc, 0x0600_000c), (0x14, 0x0600_0014)]);

args![this, collector, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_reset_collision_information_for_entities() {
        Diff::new(entry!(0x00d0_c970, patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_reset_collision_information_for_entities(Ptr<HkpContinuousSimulation>, u32, i32, u32, u32))).goes_by_address(&[0x00cf_a430]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(ROUTER_BLOCK, 0x1000);
        e.map(STREAM, 0x1000);
        e.map(STACK_BASE, 0x4_0000);
        e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
        e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[
                0,
                ALLOCATE_FN,
                DELETE_FN,
                0,
                FREE_FN,
                0,
                0,
                0,
                0,
                CAN_ALLOCATE_FN,
            ],
        );
        e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
        e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(DELETE_FN, |_, _| Ret::default());
        e.register_double(FREE_FN, |_, _| Ret::default());
        e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
        e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
        e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, |_, a| {
            assert_eq!(a, [5]);
            ret(STREAM)
        });

        let _keys = map_doubles(e);
        quiet(e, &[BASE_RESET_COLLISION_INFORMATION]);
        let world = world(e);
        let this = simulation(e, world);
        let seen = Seen::default();
        let a = body(e, 1, 1, 0, 0x111);
        let b = body(e, 1, 2, 0, 0x222);
        let data = events(e, this, 2);
        let manager = reporting_manager(e, 0x0600_0020, seen.clone());
        set_event(e, data, 1.0, a, b, manager);
        set_event(e, data + TOI_EVENT_SIZE, 2.0, b, b, manager);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, a);
        e.mem.set_u32(list + 4, b);


args![this, list, 2i32, 0x55u32, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_ls_backstep_and_freeze_entire_island() {
        Diff::new(entry!(
            0x00d0_cde0,
            patching_ops::hkpcontinuoussimulation::hk_ls_backstep_and_freeze_entire_island(
                f32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cf_1b10, 0x00c8_5750, 0x00c9_1030])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(ROUTER_BLOCK, 0x1000);
            e.map(STREAM, 0x1000);
            e.map(STACK_BASE, 0x4_0000);
            e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
            e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[
                    0,
                    ALLOCATE_FN,
                    DELETE_FN,
                    0,
                    FREE_FN,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOCATE_FN,
                ],
            );
            e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
            e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
            e.register_double(DELETE_FN, |_, _| Ret::default());
            e.register_double(FREE_FN, |_, _| Ret::default());
            e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
            e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
            e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, |_, a| {
                assert_eq!(a, [5]);
                ret(STREAM)
            });

            let island = e.mem.alloc(0x80);
            let world = e.mem.alloc(0x20);
            e.mem.set_u32(island + 0x18, world);
            let first = body(e, 1, 1, 0, island);
            let second = body(e, 1, 2, 1, island);
            let bodies = word_array(e, &[first, second], 2);
            e.mem
                .set_u32(island + ISLAND_ENTITY_DATA, e.mem.u32(bodies));
            e.mem.set_u32(island + ISLAND_ENTITY_COUNT, 2);
            let table = e.mem.alloc(4);
            e.mem.write(table, &[0, 0x10]);
            let flags = e.mem.alloc(4);
            e.mem.set_u32(flags, table);
            let added = word_array(e, &[], 4);
            for (i, body) in [first, second].iter().enumerate() {
                let ms = body + ENTITY_MOTION_STATE;
                write_vec4(e, ms + 0x50, [i as f32 + 1.0; 4]);
                write_vec4(e, ms + 0x70, [i as f32 + 5.0; 4]);
            }
            e.register_double(WORLD_GET_CURRENT_PSI_TIME, |_, _a| Ret {
                st0: 3.0,
                ..Ret::default()
            });
            quiet(e, &[BACK_STEP_MOTION_STATE]);

            args![1.0f32, island, flags, added].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_new() {
        Diff::new(entry!(
            0x00d0_d020,
            patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_new(
                Ptr<HkpContinuousSimulation>,
                u32,
            )
                -> Ptr<
                HkpContinuousSimulation,
            >
        ))
        .goes_by_address(&[
            0x00cf_87c0,
            0x00c8_5750,
            0x00cb_1fe0,
            0x00d9_fb90,
            0x00c9_08c0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(ROUTER_BLOCK, 0x1000);
            e.map(STREAM, 0x1000);
            e.map(STACK_BASE, 0x4_0000);
            e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
            e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[
                    0,
                    ALLOCATE_FN,
                    DELETE_FN,
                    0,
                    FREE_FN,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOCATE_FN,
                ],
            );
            e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
            e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
            e.register_double(DELETE_FN, |_, _| Ret::default());
            e.register_double(FREE_FN, |_, _| Ret::default());
            e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
            e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
            e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, |_, a| {
                assert_eq!(a, [5]);
                ret(STREAM)
            });

            let world = e.mem.alloc(0x400);
            e.mem.set_u32(world + WORLD_SIZE_OF_TOI_EVENT_QUEUE, 64);
            let this: Ptr<HkpContinuousSimulation> = e.new_object();

            e.set(this, HkpContinuousSimulation::event_count, 9);
            e.set(this, HkpContinuousSimulation::processed_toi_count, 9);
            e.mem.set_u32(this.addr() + SIM_ENTITIES_MAP + 8, 5);
            quiet(
                e,
                &[BASE_SIMULATION_CONSTRUCTOR, MAP_RESERVE, ARRAY_RESERVE],
            );
            e.register_double(RESOURCE_MANAGER_CONSTRUCTOR, |_, a| ret(a[0]));

            args![this, world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_destroy() {
        Diff::new(entry!(
            0x00d0_d0d0,
            patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_destroy(
                Ptr<HkpContinuousSimulation>,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_1a90, 0x00cf_86d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(ROUTER_BLOCK, 0x1000);
            e.map(STREAM, 0x1000);
            e.map(STACK_BASE, 0x4_0000);
            e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
            e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[
                    0,
                    ALLOCATE_FN,
                    DELETE_FN,
                    0,
                    FREE_FN,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOCATE_FN,
                ],
            );
            e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
            e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
            e.register_double(DELETE_FN, |_, _| Ret::default());
            e.register_double(FREE_FN, |_, _| Ret::default());
            e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
            e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
            e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, |_, a| {
                assert_eq!(a, [5]);
                ret(STREAM)
            });

            let world = world(e);
            let this = simulation(e, world);
            let _data = events(e, this, 2);
            e.set(this, HkpContinuousSimulation::event_capacity, 3);
            let manager = virtual_object(e, &[(0, 0x0600_0000)]);
            e.set(
                this,
                HkpContinuousSimulation::toi_resource_manager,
                Ptr::new(manager),
            );
            quiet(
                e,
                &[
                    0x0600_0000,
                    MAP_CLEAR_AND_DEALLOCATE,
                    MAP_DESTRUCTOR,
                    BASE_SIMULATION_DESTRUCTOR,
                ],
            );

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ls_collect_agent_entries_to_process() {
        Diff::new(entry!(
            0x00d0_d2c0,
            patching_ops::hkpcontinuoussimulation::hk_ls_collect_agent_entries_to_process(
                u32, i32, f32, u32, u32
            )
        ))
        .goes_by_address(&[0x00d0_8260, 0x00c8_5750, 0x00cf_1510, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(ROUTER_BLOCK, 0x1000);
            e.map(STREAM, 0x1000);
            e.map(STACK_BASE, 0x4_0000);
            e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
            e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[
                    0,
                    ALLOCATE_FN,
                    DELETE_FN,
                    0,
                    FREE_FN,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOCATE_FN,
                ],
            );
            e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
            e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
            e.register_double(DELETE_FN, |_, _| Ret::default());
            e.register_double(FREE_FN, |_, _| Ret::default());
            e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
            e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
            e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, |_, a| {
                assert_eq!(a, [5]);
                ret(STREAM)
            });

            let entity = body(e, 1, 1, 0, 0);
            let table = e.mem.alloc(8);
            let flags = e.mem.alloc(4);
            e.mem.set_u32(flags, table);

            let setups = [(1u8, 1u8, 0u8), (3, 5, 0), (3, 1, 0), (2, 1, 8), (2, 1, 1)];
            let pairs = e.mem.alloc(8 * 5);
            let mut entries = vec![];
            let mut others = vec![];
            for (i, (quality, motion_type, state)) in setups.iter().enumerate() {
                let other = body(e, *motion_type, 10 + i as u32, i as u16, 0);
                e.mem.set_u8(table + i as u32, *state);
                let collidable = other + ENTITY_COLLIDABLE;
                e.mem.set_i8(
                    collidable + COLLIDABLE_OWNER_OFFSET,
                    -(ENTITY_COLLIDABLE as i8),
                );
                let entry = e.mem.alloc(0x20);
                e.mem.set_u8(entry + ENTRY_QUALITY_INDEX, *quality);
                e.mem.set_u32(pairs + 8 * i as u32, entry);
                e.mem.set_u32(pairs + 8 * i as u32 + 4, collidable);
                entries.push(entry);
                others.push(other);
            }
            e.register_double(GET_COLLISION_ENTRIES_SORTED, move |e, a| {
                e.mem.set_u32(a[1], pairs);
                e.mem.set_u32(a[1] + 4, 5);
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });
            quiet(e, &[INTERPOLATE_MOTION_STATE]);
            e.register_double(ARRAY_GROW, |e, a| {
                let (array, element) = (a[1], a[2]);
                let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
                let data = e.mem.alloc(element * capacity * 2);
                let old = e.mem.bytes(e.mem.u32(array), element * capacity);
                e.mem.write(data, &old);
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity * 2);
                Ret::default()
            });

            let output = word_array(e, &[], 2);

            let _frame = e.next_stack_local(0x1c);
            args![entity, 2i32, 1.5f32, flags, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_collide_entities_broad_phase_continuous() {
        Diff::new(entry!(0x00d0_d3f0, patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_collide_entities_broad_phase_continuous(u32, i32, u32, u32))).goes_by_address(&[0x00c8_5750,0x00d9_7050,0x00d9_7060,0x00cf_7130,0x00c9_11d0,0x00cf_70f0,0x00cf_7080,0x00c9_1210]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(ROUTER_BLOCK, 0x1000);
        e.map(STREAM, 0x1000);
        e.map(STACK_BASE, 0x4_0000);
        e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
        e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[
                0,
                ALLOCATE_FN,
                DELETE_FN,
                0,
                FREE_FN,
                0,
                0,
                0,
                0,
                CAN_ALLOCATE_FN,
            ],
        );
        e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
        e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(DELETE_FN, |_, _| Ret::default());
        e.register_double(FREE_FN, |_, _| Ret::default());
        e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
        e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
        e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, |_, a| {
            assert_eq!(a, [5]);
            ret(STREAM)
        });

        let world = world(e);
        let broad_phase = virtual_object(e, &[(0x2c, 0x0600_002c)]);
        e.mem.set_u32(world + WORLD_BROAD_PHASE, broad_phase);
        let pair_dispatcher = e.mem.alloc(0x40);
        e.mem
            .set_u32(world + WORLD_BROAD_PHASE_DISPATCHER, pair_dispatcher);
        e.mem.set_u32(world + WORLD_BROAD_PHASE_UPDATE_SIZE, 8);
        let filter = e.mem.alloc(0x40);
        e.mem.set_u32(world + WORLD_COLLISION_FILTER, filter);
        let island = 0x7777u32;
        let first = bounded_body(e, [10, 20, 30], [50, 60, 70]);
        e.mem.set_u32(first + ENTITY_SIMULATION_ISLAND, island);
        let entities = word_array(e, &[first], 1);
        let list = e.mem.u32(entities);
        quiet(
            e,
            &[
                BROAD_PHASE_LOCK,
                BROAD_PHASE_UNLOCK,
                REMOVE_DUPLICATES,
                WORLD_LOCK_ISLAND,
                WORLD_UNLOCK_ISLAND,
                DISPATCHER_REMOVE_PAIRS,
                DISPATCHER_ADD_PAIRS,
            ],
        );
        e.mem.set_u32(broad_phase + 0x10, 1);
        let found = Rc::new(RefCell::new((0u32, 0u32)));
        let found_in = found.clone();
        e.register_double(0x0600_002c, move |e, a| {


            let (added, removed) = (a[4], a[5]);
            for (array, pairs) in [(added, 1u32), (removed, 2)] {
                for k in 0..pairs {
                    let at = e.mem.u32(array) + 8 * k;
                    e.mem.set_u32(at, 0x100 * (k + 1));
                    e.mem.set_u32(at + 4, 0x200 * (k + 1));
                }
                e.mem.set_u32(array + 4, pairs);
            }
            *found_in.borrow_mut() = (e.mem.u32(added), e.mem.u32(removed));
            Ret::default()
        });
        let accept = Rc::new(Cell::new(1u32));
        let accept_in = accept.clone();
        e.register_double(0x0400_2124, move |_, _a| {

            ret(accept_in.get())
        });
        let export = e.mem.alloc(4);
        e.mem.set_u8(export, 2);

        let _frame = e.next_stack_local(0x48);
args![list, 1i32, world, export].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_collide_entities_of_one_island_narrow_phase_continuous_toi_only() {
        Diff::new(entry!(0x00d0_db40, patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_collide_entities_of_one_island_narrow_phase_continuous_toi_only(Ptr<HkpContinuousSimulation>, u32, i32, u32, u32))).goes_by_address(&[0x00c8_5750,0x00cb_1280,0x00d0_8260,0x00cf_edd0,0x00d0_d150,0x00cb_1930]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(ROUTER_BLOCK, 0x1000);
        e.map(STREAM, 0x1000);
        e.map(STACK_BASE, 0x4_0000);
        e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
        e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[
                0,
                ALLOCATE_FN,
                DELETE_FN,
                0,
                FREE_FN,
                0,
                0,
                0,
                0,
                CAN_ALLOCATE_FN,
            ],
        );
        e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
        e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(DELETE_FN, |_, _| Ret::default());
        e.register_double(FREE_FN, |_, _| Ret::default());
        e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
        e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
        e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, |_, a| {
            assert_eq!(a, [5]);
            ret(STREAM)
        });

        e.set_global(TOI_TIME_NOT_SET, 123.0f32);
        e.set_global(TOI_TIME_SENTINEL, 123.0f64);
        let world = world(e);
        let this = simulation(e, world);
        let data = e.mem.alloc(TOI_EVENT_SIZE * 4);
        e.set(this, HkpContinuousSimulation::event_data, data);
        e.set(this, HkpContinuousSimulation::event_capacity, 0x8000_0004);
        let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
        let dispatcher = e.mem.u32(world + WORLD_COLLISION_DISPATCHER);


        e.mem.set_u32(dispatcher + 0x1c30, 0x11);
        let island = e.mem.alloc(0x80);
        e.mem.set_u32(island + ISLAND_ENTITY_COUNT, 2);
        let other_island = e.mem.alloc(0x80);
        let x = body(e, 1, 5, 0, island);
        let y = body(e, 1, 6, 1, island);
        let z = body(e, 1, 7, 2, other_island);
        let manager = virtual_object(e, &[(0x18, 0x0600_0018)]);
        let entry_a = agent_entry(e, manager, 0, x, y);
        let entry_b = agent_entry(e, manager, 1, y, z);
        let x_pairs = pair_array(e, &[(entry_a, y + ENTITY_COLLIDABLE)]);
        let y_pairs = pair_array(
            e,
            &[
                (entry_a, x + ENTITY_COLLIDABLE),
                (entry_b, z + ENTITY_COLLIDABLE),
            ],
        );
        e.register_double(GET_COLLISION_ENTRIES_SORTED, move |e, a| {
            let source = if a[0] == x + ENTITY_COLLIDABLE {
                x_pairs
            } else {
                y_pairs
            };
            for k in 0..3 {
                let word = e.mem.u32(source + 4 * k);
                e.mem.set_u32(a[1] + 4 * k, word);
            }
            Ret::default()
        });
        quiet(e, &[MEM_SET, ADD_REFERENCE, 0x0600_0018]);
        e.register_double(MAP_GET_WITH_DEFAULT, |_, _| ret(0));
        quiet(e, &[MAP_INSERT]);
        let processed = Rc::new(RefCell::new(vec![]));
        let processed_in = processed.clone();
        e.register_double(PROCESS_AGENT, move |e, a| {
            processed_in.borrow_mut().push(a.to_vec());

            e.mem.set_f32(a[2] + OUTPUT_TOI_TIME, 0.5);
            Ret::default()
        });
        let entities = word_array(e, &[x, y], 2);
        let list = e.mem.u32(entities);
        let map = e.mem.alloc(12);

args![this, list, 2i32, input, map].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_handle_simple_toi() {
        Diff::new(entry!(
            0x00d0_e210,
            patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_handle_simple_toi(
                Ptr<HkpContinuousSimulation>,
                u32,
                u32,
                u32,
                f32,
            )
        ))
        .goes_by_address(&[0x00cc_0ea0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(ROUTER_BLOCK, 0x1000);
            e.map(STREAM, 0x1000);
            e.map(STACK_BASE, 0x4_0000);
            e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
            e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[
                    0,
                    ALLOCATE_FN,
                    DELETE_FN,
                    0,
                    FREE_FN,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOCATE_FN,
                ],
            );
            e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
            e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
            e.register_double(DELETE_FN, |_, _| Ret::default());
            e.register_double(FREE_FN, |_, _| Ret::default());
            e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
            e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
            e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, |_, a| {
                assert_eq!(a, [5]);
                ret(STREAM)
            });

            let world = world(e);
            let this = simulation(e, world);
            let _input = e.mem.u32(world + WORLD_COLLISION_INPUT);
            let queued_seen = Seen::default();
            let data = events(e, this, 2);
            let queued_manager = reporting_manager(e, 0x0600_0120, queued_seen.clone());

            let frozen = body(e, 1, 1, 0, 0x111);
            let other = body(e, 1, 2, 0, 0x222);
            let third = body(e, 1, 3, 0, 0x333);
            e.mem.set_u8(frozen + ENTITY_QUALITY_TYPE, 3);
            set_event(e, data, 1.0, frozen, third, queued_manager);
            set_event(e, data + TOI_EVENT_SIZE, 2.0, other, third, queued_manager);
            let event_seen = Seen::default();
            let manager = virtual_object(e, &[(0x20, 0x0600_0020), (0x48, 0x0600_0048)]);
            e.register_double(0x0600_0048, |_, _| Ret::default());
            e.register_double(0x0600_0020, {
                let seen = event_seen.clone();
                move |_, a| {
                    seen.borrow_mut().push(a.to_vec());
                    Ret::default()
                }
            });
            set_vtable(e, this.addr(), &[(0x3c, 0x0600_003c)]);
            let narrow = Rc::new(RefCell::new(vec![]));
            let narrow_in = narrow.clone();
            e.register_double(0x0600_003c, move |e, a| {
                narrow_in.borrow_mut().push((a.to_vec(), e.mem.u32(a[1])));
                Ret::default()
            });
            quiet(e, &[FREEZE_MOTION_STATE, INVALIDATE_TIM]);
            let event = e.mem.alloc(TOI_EVENT_SIZE);
            set_event(e, event, 0.5, frozen, other, manager);
            e.mem.set_f32(event + EVENT_TIME, 0.5);

            args![this, world, event, 0u32, 1.5f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ls_toi_activate_entities_and_check_constraints() {
        Diff::new(entry!(0x00d0_e4b0, patching_ops::hkpcontinuoussimulation::hk_ls_toi_activate_entities_and_check_constraints(u32, i32, f32, u32, u32, u32, u32))).goes_by_address(&[0x00c8_5750,0x00cf_1510,0x00d0_d2c0,0x00dd_7d00]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(ROUTER_BLOCK, 0x1000);
        e.map(STREAM, 0x1000);
        e.map(STACK_BASE, 0x4_0000);
        e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
        e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[
                0,
                ALLOCATE_FN,
                DELETE_FN,
                0,
                FREE_FN,
                0,
                0,
                0,
                0,
                CAN_ALLOCATE_FN,
            ],
        );
        e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
        e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(DELETE_FN, |_, _| Ret::default());
        e.register_double(FREE_FN, |_, _| Ret::default());
        e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
        e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
        e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, |_, a| {
            assert_eq!(a, [5]);
            ret(STREAM)
        });

        let world = world(e);
        let input = e.mem.alloc(0x100);

        for (k, value) in [0.0f32, 2.0, 3.0, 4.0].iter().enumerate() {
            e.mem.set_f32(input + 0x50 + 4 * k as u32, *value);
        }
        let simulation_object = virtual_object(e, &[(0x48, 0x0600_0048)]);
        e.mem.set_u32(world + WORLD_SIMULATION, simulation_object);
        let island = 0x4242u32;
        let make = |e: &mut Engine, motion: u8, uid: u32, index: u16| {
            let b = body(e, motion, uid, index, island);
            e.mem.set_u32(b + ENTITY_WORLD, world);
            b
        };
        let main = make(e, 1, 1, 0);
        let p = make(e, 1, 2, 1);
        let q = make(e, 5, 3, 2);
        let r = make(e, 1, 4, 3);
        let t = make(e, 1, 5, 4);
        let u = make(e, 1, 6, 5);
        let table = e.mem.alloc(8);
        e.mem.write(table, &[0, 0, 0, 0x10, 1, 0]);
        let flags = e.mem.alloc(4);
        e.mem.set_u32(flags, table);

        let masters = e.mem.alloc(0x60);
        let master_instances = [instance(e, main, p, 3), instance(e, main, p, 0)];
        for (k, inst) in master_instances.iter().enumerate() {
            let block = masters + 0x30 * k as u32;
            e.mem.set_u32(block, *inst);
            e.mem.set_u32(block + INTERNAL_ENTITY_A, main);
            e.mem.set_u32(block + INTERNAL_ENTITY_B, p);
        }
        e.mem.set_u32(main + ENTITY_MASTER_CONSTRAINTS, masters);
        e.mem.set_u16(main + ENTITY_MASTER_CONSTRAINT_COUNT, 2);


        let slave_instances = [
            instance(e, q, main, 3),
            instance(e, main, r, 3),
            instance(e, t, main, 3),
            instance(e, main, u, 3),
        ];
        let slaves = word_array(e, &slave_instances, 4);
        e.mem
            .set_u32(main + ENTITY_SLAVE_CONSTRAINTS, e.mem.u32(slaves));
        e.mem.set_i32(main + ENTITY_SLAVE_CONSTRAINT_COUNT, 4);

        let manager = e.mem.alloc(0x40);
        let entry = agent_entry(e, manager, 3, main, q);
        let pairs = pair_array(e, &[(entry, q + ENTITY_COLLIDABLE)]);
        e.register_double(GET_COLLISION_ENTRIES_SORTED, move |e, a| {
            for k in 0..3 {
                let word = e.mem.u32(pairs + 4 * k);
                e.mem.set_u32(a[1] + 4 * k, word);
            }
            Ret::default()
        });
        let narrow = Rc::new(RefCell::new(vec![]));
        let narrow_in = narrow.clone();
        e.register_double(0x0600_0048, move |e, a| {
            narrow_in.borrow_mut().push((
                a.to_vec(),
                e.mem.u32(a[1]),
                e.mem.bytes(input + 0x50, 16),
            ));
            Ret::default()
        });
        quiet(e, &[INTERPOLATE_MOTION_STATE, QUICK_SORT_RECURSIVE]);
        let entities = word_array(e, &[main], 1);
        let new_entities = word_array(e, &[], 8);
        let constraints = word_array(e, &[], 8);



        let block = e.next_stack_local(0x60);
        let _frame = (block + 0xf) & !0xf;
args![input,
                1i32,
                1.5f32,
                entities,
                flags,
                new_entities,
                constraints].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_collide_internal() {
        Diff::new(entry!(
            0x00d0_ef40,
            patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_collide_internal(
                Ptr<HkpContinuousSimulation>,
                u32,
            )
        ))
        .goes_by_address(&[0x00d0_d3f0, 0x00d0_d8b0, 0x00d0_1650])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(ROUTER_BLOCK, 0x1000);
            e.map(STREAM, 0x1000);
            e.map(STACK_BASE, 0x4_0000);
            e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
            e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[
                    0,
                    ALLOCATE_FN,
                    DELETE_FN,
                    0,
                    FREE_FN,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOCATE_FN,
                ],
            );
            e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
            e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
            e.register_double(DELETE_FN, |_, _| Ret::default());
            e.register_double(FREE_FN, |_, _| Ret::default());
            e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
            e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
            e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, |_, a| {
                assert_eq!(a, [5]);
                ret(STREAM)
            });

            let (world, this, _island, step_info) = collide_fixture(e);
            e.mem
                .set_u32(world + WORLD_ISLAND_POST_COLLIDE_LISTENER_COUNT, 1);
            e.register_double(FIRE_ISLAND_POST_COLLIDE_CALLBACK, |_, _| Ret::default());

            e.set(this, HkpContinuousSimulation::word_28, 1);
            let seen = Seen::default();
            let data = events(e, this, 2);
            let manager = reporting_manager(e, 0x0600_0020, seen.clone());
            let a = body(e, 1, 1, 0, 0x111);
            let b = body(e, 1, 2, 0, 0x222);
            set_event(e, data, 1.0, a, b, manager);
            set_event(e, data + TOI_EVENT_SIZE, 2.0, b, a, manager);

            args![this, step_info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn visit_collisions_with_base_simulation() {
        Diff::new(entry!(
            0x00d0_f2e0,
            patching_ops::hkpcontinuoussimulation::visit_collisions_with_base_simulation(
                u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cf_9480])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(ROUTER_BLOCK, 0x1000);
            e.map(STREAM, 0x1000);
            e.map(STACK_BASE, 0x4_0000);
            e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
            e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[
                    0,
                    ALLOCATE_FN,
                    DELETE_FN,
                    0,
                    FREE_FN,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOCATE_FN,
                ],
            );
            e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
            e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
            e.register_double(DELETE_FN, |_, _| Ret::default());
            e.register_double(FREE_FN, |_, _| Ret::default());
            e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
            e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
            e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, |_, a| {
                assert_eq!(a, [5]);
                ret(STREAM)
            });

            quiet(e, &[BASE_SIMULATION_CALLBACK_FUNCTION]);

            args![0x10u32, 0x20u32, 0x30u32, 0x40u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ls_localized_solve_toi() {
        Diff::new(entry!(0x00d0_f300, patching_ops::hkpcontinuoussimulation::hk_ls_localized_solve_toi(u32, u32, u32, u32, u32, u32, u32, f32) -> u32)).goes_by_address(&[0x00c8_5750,0x00cf_1510,0x00cb_2d90]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(ROUTER_BLOCK, 0x1000);
        e.map(STREAM, 0x1000);
        e.map(STACK_BASE, 0x4_0000);
        e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
        e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[
                0,
                ALLOCATE_FN,
                DELETE_FN,
                0,
                FREE_FN,
                0,
                0,
                0,
                0,
                CAN_ALLOCATE_FN,
            ],
        );
        e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
        e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(DELETE_FN, |_, _| Ret::default());
        e.register_double(FREE_FN, |_, _| Ret::default());
        e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
        e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
        e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, |_, a| {
            assert_eq!(a, [5]);
            ret(STREAM)
        });

        let s = solve_fixture(e, 1);
        let asked = Rc::new(RefCell::new(vec![]));
        let asked_in = asked.clone();
        e.register_double(0x0600_0248, move |_, a| {
            asked_in.borrow_mut().push(a.to_vec());
            Ret::default()
        });

args![s.limits, s.solver, s.event, s.manager, s.world, s.bodies, s.flags, 2.5f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_advance_time() {
        Diff::new(entry!(
            0x00d0_fe00,
            patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_advance_time(
                Ptr<HkpContinuousSimulation>,
            )
                -> u32
        ))
        .goes_by_address(&[0x00d0_ed10, 0x00d0_1380])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(ROUTER_BLOCK, 0x1000);
            e.map(STREAM, 0x1000);
            e.map(STACK_BASE, 0x4_0000);
            e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
            e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[
                    0,
                    ALLOCATE_FN,
                    DELETE_FN,
                    0,
                    FREE_FN,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOCATE_FN,
                ],
            );
            e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
            e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
            e.register_double(DELETE_FN, |_, _| Ret::default());
            e.register_double(FREE_FN, |_, _| Ret::default());
            e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
            e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
            e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, |_, a| {
                assert_eq!(a, [5]);
                ret(STREAM)
            });

            let (world, this, _) = toi_simulation(e, &[]);
            e.register_double(SNAP_SIMULATE_TIME, |_, _| Ret {
                st0: 2.5,
                ..Ret::default()
            });
            e.register_double(0x0600_1040, |_, _| Ret::default());
            e.register_double(FIRE_POST_SIMULATION_CALLBACK, |_, _| Ret::default());
            set_vtable(e, this.addr(), &[(0x40, 0x0600_1040), (0x3c, 0x0600_103c)]);
            e.mem
                .set_u32(world + WORLD_POST_SIMULATION_LISTENER_COUNT, 1);
            let _input = e.mem.u32(world + WORLD_COLLISION_INPUT);
            e.set(this, HkpContinuousSimulation::float_20, 2.0);
            e.mem.set_u32(this.addr() + SIM_ENTITIES_MAP + 4, 3);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_reintegrate_and_recollide_entities() {
        Diff::new(entry!(0x00d0_fed0, patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_reintegrate_and_recollide_entities(Ptr<HkpContinuousSimulation>, u32, i32, u32, u32))).goes_by_address(&[0x00cf_1b10,0x00d2_8680,0x00d1_a330]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(ROUTER_BLOCK, 0x1000);
        e.map(STREAM, 0x1000);
        e.map(STACK_BASE, 0x4_0000);
        e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
        e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[
                0,
                ALLOCATE_FN,
                DELETE_FN,
                0,
                FREE_FN,
                0,
                0,
                0,
                0,
                CAN_ALLOCATE_FN,
            ],
        );
        e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
        e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(DELETE_FN, |_, _| Ret::default());
        e.register_double(FREE_FN, |_, _| Ret::default());
        e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
        e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
        e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, |_, a| {
            assert_eq!(a, [5]);
            ret(STREAM)
        });

        let (world, this, _) = toi_simulation(e, &[]);
        let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
        e.set(this, HkpContinuousSimulation::float_14, 1.0);
        e.set(this, HkpContinuousSimulation::float_18, 3.0);
        set_vtable(e, this.addr(), &[(0x20, 0x0600_1020)]);

        for k in 0..4 {
            e.mem
                .set_f32(input + COLLISION_INPUT_STEP_INFO + 4 * k, 9.0 + k as f32);
        }
        let moving = body(e, 1, 1, 0, 0);
        let fixed = body(e, 5, 2, 1, 0);
        let entities = word_array(e, &[moving, fixed], 2);
        let list = e.mem.u32(entities);
        let _step_words =
            |e: &Engine, at: u32| -> Vec<f32> { (0..4).map(|k| e.mem.f32(at + 4 * k)).collect() };
        let during = Rc::new(RefCell::new(vec![]));
        {
            let during = during.clone();
            e.register_double(0x0600_1020, move |e, a| {
                during.borrow_mut().push((
                    a.to_vec(),
                    (0..4)
                        .map(|k| e.mem.f32(input + COLLISION_INPUT_STEP_INFO + 4 * k))
                        .collect::<Vec<f32>>(),
                ));
                Ret::default()
            });
        }
        let utility = Rc::new(RefCell::new(vec![]));
        {
            let utility = utility.clone();
            e.register_double(RIGID_MOTION_UTIL_STEP, move |e, a| {
                utility.borrow_mut().push((
                    a.to_vec(),
                    (0..4)
                        .map(|k| e.mem.f32(a[0] + 4 * k))
                        .collect::<Vec<f32>>(),
                ));
                Ret::default()
            });
        }
        quiet(e, &[BACK_STEP_MOTION_STATE, ENTITY_BATCH_RECALC_AABB]);

args![this, list, 2i32, world, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_simulate_toi() {
        Diff::new(entry!(
            0x00d1_00a0,
            patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_simulate_toi(
                Ptr<HkpContinuousSimulation>,
                u32,
                u32,
                f32,
                f32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(ROUTER_BLOCK, 0x1000);
            e.map(STREAM, 0x1000);
            e.map(STACK_BASE, 0x4_0000);
            e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
            e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[
                    0,
                    ALLOCATE_FN,
                    DELETE_FN,
                    0,
                    FREE_FN,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOCATE_FN,
                ],
            );
            e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
            e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
            e.register_double(DELETE_FN, |_, _| Ret::default());
            e.register_double(FREE_FN, |_, _| Ret::default());
            e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
            e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
            e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, |_, a| {
                assert_eq!(a, [5]);
                ret(STREAM)
            });

            let (world, this, _) = toi_simulation(e, &[]);
            let asked = Rc::new(RefCell::new(vec![]));
            let asked_in = asked.clone();
            e.register_double(0x0600_030c, move |e, a| {
                asked_in.borrow_mut().push((
                    a.to_vec(),
                    (0..8)
                        .map(|k| e.mem.u32(a[3] + 4 * k))
                        .collect::<Vec<u32>>(),
                ));
                ret(1)
            });
            let manager = virtual_object(e, &[(0xc, 0x0600_030c)]);
            e.set(
                this,
                HkpContinuousSimulation::toi_resource_manager,
                Ptr::new(manager),
            );
            let event = e.mem.alloc(TOI_EVENT_SIZE);

            args![this, world, event, 2.0f32, 0.5f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn d10710_inserts_with_the_array_function_and_a_final_1() {
        Diff::new(entry!(0x00d1_0710, patching_ops::hkpcontinuoussimulation::d10710_inserts_with_the_array_function_and_a_final_1(u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(ROUTER_BLOCK, 0x1000);
        e.map(STREAM, 0x1000);
        e.map(STACK_BASE, 0x4_0000);
        e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
        e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[
                0,
                ALLOCATE_FN,
                DELETE_FN,
                0,
                FREE_FN,
                0,
                0,
                0,
                0,
                CAN_ALLOCATE_FN,
            ],
        );
        e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
        e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(DELETE_FN, |_, _| Ret::default());
        e.register_double(FREE_FN, |_, _| Ret::default());
        e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
        e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
        e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, |_, a| {
            assert_eq!(a, [5]);
            ret(STREAM)
        });

        quiet(e, &[ARRAY_INSERT_AT]);

args![0x10u32, 0x20u32, 0x30u32, 0x40u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d1_0730, patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_scalar_deleting_destructor(Ptr<HkpContinuousSimulation>, u32) -> Ptr<HkpContinuousSimulation>)).goes_by_address(&[0x00d0_d0d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.map(ROUTER_BLOCK, 0x1000);
        e.map(STREAM, 0x1000);
        e.map(STACK_BASE, 0x4_0000);
        e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
        e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[
                0,
                ALLOCATE_FN,
                DELETE_FN,
                0,
                FREE_FN,
                0,
                0,
                0,
                0,
                CAN_ALLOCATE_FN,
            ],
        );
        e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
        e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(DELETE_FN, |_, _| Ret::default());
        e.register_double(FREE_FN, |_, _| Ret::default());
        e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
        e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
        e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, |_, a| {
            assert_eq!(a, [5]);
            ret(STREAM)
        });

        let world = world(e);
        let this = simulation(e, world);
        e.set(this, HkpContinuousSimulation::event_capacity, 0x8000_0000);
        e.mem.set_u16(this.addr() + 4, 0x50);
        quiet(
            e,
            &[
                MAP_CLEAR_AND_DEALLOCATE,
                MAP_DESTRUCTOR,
                BASE_SIMULATION_DESTRUCTOR,
            ],
        );

args![this, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hksolverallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::patching_ops;
    const BASE_ALLOCATOR_DESTRUCTOR: u32 = 0x00cb_f1a0;
    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

    #[test]
    fn the_destructor_body_deletes_the_section_and_runs_the_base_part() {
        Diff::new(entry!(0x00d5_e940, patching_ops::hksolverallocator::the_destructor_body_deletes_the_section_and_runs_the_base_part(Ptr))).goes_by_address(&[0x00cb_f1a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(DELETE_CRITICAL_SECTION, |_, _| Ret::default());
        e.register(BASE_ALLOCATOR_DESTRUCTOR, |_, _| Ret::default());
        let this = e.mem.alloc(0x130);









args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintdatacloningutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::patching_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPY_ATOMS_BASE: u32 = 0x00d8_5300;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn install(e: &mut Engine) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            sink.borrow_mut().push((ALLOCATE_SLOT, a.to_vec()));
            let block = e.mem.alloc(a[1]);
            for offset in 0..a[1] {
                e.mem.set_u8(block + offset, 0xcc);
            }
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        for address in CONSTRUCTORS.into_iter().chain([0x00d4_df30, 0x00cd_f710]) {
            let sink = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                e.mem.set_u32(a[0], address);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        let sink = Rc::clone(&log);
        e.register_double(MEM_COPY, move |e, a| {
            sink.borrow_mut().push((MEM_COPY, a.to_vec()));
            for offset in 0..a[2] {
                let byte = e.mem.u8(a[1] + offset);
                e.mem.set_u8(a[0] + offset, byte);
            }
            Ret::default()
        });
        for address in [REMOVE_REFERENCE, 0x00de_e6f0, COPY_ATOMS_BASE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x30),
            ..Ret::default()
        });
        e.register_double(PATH_SLOT, |_, _| Ret {
            eax: PATH_ANSWER,
            ..Ret::default()
        });
        e.register_double(MOTOR_CLONE_SLOT, |_, _| Ret {
            eax: MOTOR_CLONE,
            ..Ret::default()
        });
        e.register_double(0x00cd_f6d0, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x38),
            ..Ret::default()
        });
        log
    }
    fn make_data(e: &mut Engine, kind: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, TYPE_SLOT);
        e.mem.set_u32(vtable + 0x34, PATH_SLOT);
        e.mem.set_u32(vtable + 0xc, MOTOR_CLONE_SLOT);
        let data = e.mem.alloc(0x200);
        e.mem.set_u32(data, vtable);
        e.mem.set_u32(data + 0x30, kind);
        for offset in (0x40..0x1f0).step_by(4) {
            e.mem.set_u32(data + offset, 0x1000_0000 + offset);
        }
        for offset in (4..0x30).step_by(4) {
            e.mem.set_u32(data + offset, 0x2000_0000 + offset);
        }
        data
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0004;
    const CONSTRUCTORS: [u32; 11] = [
        0x00d5_4290,
        0x00cb_e7b0,
        0x00cb_9090,
        0x00de_e750,
        0x00d4_fe80,
        0x00cd_f2f0,
        0x00d4_f0f0,
        0x00d4_edc0,
        0x00de_efd0,
        0x00d5_2fc0,
        0x00d4_f2a0,
    ];
    type CallLog = crate::Observations<(u32, Vec<u32>)>;
    const MOTOR_CLONE: u32 = 0xc10e_0001;
    const MOTOR_CLONE_SLOT: u32 = 0x0900_000c;
    const PATH_ANSWER: u32 = 0x7a7a_0001;
    const PATH_SLOT: u32 = 0x0900_0034;
    const TYPE_SLOT: u32 = 0x0900_0020;
    #[test]
    fn the_unnamed_copy_runs_this_units_constructor() {
        Diff::new(entry!(0x00d8_55c0, patching_ops::hkpconstraintdatacloningutil::the_unnamed_copy_runs_this_units_constructor(Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00d8_4bd0,0x00cb_1260]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let _log = install(e);
        let source = make_data(e, 0);
args![source].to_vec()
}).run().assert_same();
    }
}

mod hkstacktracer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::patching_ops;
    const LOADER_CONSTRUCTOR: u32 = 0x00da_2840;
    #[test]
    fn hk_stack_tracer_constructor() {
        Diff::new(entry!(0x00da_2b90, patching_ops::hkstacktracer::hk_stack_tracer_constructor(Ptr) -> Ptr)).goes_by_address(&[0x00da_2840]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_9000, 0x1000);
        e.register(LOADER_CONSTRUCTOR, |_, _| Ret::default());

        let _object = e.call(0x00da_2bc0, &args![]).u32();







        let other = e.mem.alloc(0x40);
args![other].to_vec()
}).run().assert_same();
    }
}

mod hkversionpatchmanager {
    const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;
    const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;
    const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;
    const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;
    const EASY_FREE: u32 = 0x00c8_56c0;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::patching_ops;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ARRAY_SWAP: u32 = 0x00d9_ec10;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_DESTRUCT: u32 = 0x00a2_9680;
    const MAP_FIND_KEY: u32 = 0x00cb_18f0;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_MOVE: u32 = 0x00d2_cc70;
    const MULTI_MAP_FIRST: u32 = 0x00dc_8e30;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    const STRING_DUPLICATE: u32 = 0x00cb_1410;
    const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
    const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;
    const STRING_MAP_GET_OR_INSERT: u32 = 0x00d8_7600;
    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
    const STRING_MAP_REMOVE: u32 = 0x00d8_7820;
    const U64_MAP_CLEAR: u32 = 0x00cb_1e00;
    const U64_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1e40;
    const U64_MAP_FIND_KEY: u32 = 0x00cb_1c60;
    const U64_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1cb0;
    const U64_MAP_INSERT: u32 = 0x00cb_1bc0;
    const U64_MAP_RESERVE: u32 = 0x00cb_2030;
    const UID_CLASS_NAME: u32 = 0x00db_7cf0;
    const UID_VERSION: u32 = 0x00db_7c70;
    const BLOCK_FREE: u32 = 0x0900_0008;
    const BUFFER_FREE: u32 = 0x0900_0010;
    const CLASS_NAME_FN: u32 = 0x0900_0300;
    const CLASS_VERSION_FN: u32 = 0x0900_0304;
    type Calls = crate::Observations<(&'static str, Vec<u32>)>;
    type MapStore = Rc<RefCell<HashMap<(u32, u64), u64>>>;
    const NONE: u32 = 0xffff_ffff;
    const OTHER_BUFFER_FREE: u32 = 0x0900_0020;
    struct Rig<'a> {
        e: &'a mut Engine,
        calls: Calls,
        maps: MapStore,
    }
    type WordStore = Rc<RefCell<HashMap<(u32, u32), u32>>>;
    fn grow(e: &mut Engine, array: u32, capacity: u32, entry: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let block = e.mem.alloc(capacity * entry);
        if size > 0 {
            let bytes = e.mem.bytes(old, size * entry);
            e.mem.write(block, &bytes);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, capacity);
    }
    fn key64(a: &[u32]) -> u64 {
        u64::from(a[0]) | (u64::from(a[1]) << 32)
    }
    fn note(calls: &Calls, tag: &'static str, a: &[u32]) {
        calls.borrow_mut().push((tag, a.to_vec()));
    }
    const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;
    const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;
    const DATA_CLASS_IS_NULL: u32 = 0x00db_a670;
    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;
    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;
    const WORLD_ADD_MEMBER: u32 = 0x00dc_7d20;
    const WORLD_CAST_OBJECT: u32 = 0x00dc_7dc0;
    const WORLD_CONSTRUCT: u32 = 0x00dc_8030;
    const WORLD_COPY_CLASS_FROM_WORLD: u32 = 0x00dc_85a0;
    const WORLD_CREATE_CLASS: u32 = 0x00dc_80c0;
    const WORLD_DESTRUCT: u32 = 0x00dc_8080;
    const WORLD_FIND_ALL_CLASSES: u32 = 0x00dc_7390;
    const WORLD_FIND_CLASS: u32 = 0x00dc_7300;
    const WORLD_FIND_OBJECTS_BY_BASE_CLASS: u32 = 0x00dc_73c0;
    const WORLD_FIND_OBJECTS_BY_EXACT_CLASS: u32 = 0x00dc_73a0;
    const WORLD_REMOVE_CLASS: u32 = 0x00dc_8870;
    const WORLD_REMOVE_MEMBER: u32 = 0x00dc_7600;
    const WORLD_RENAME_CLASS: u32 = 0x00dc_7320;
    const WORLD_RENAME_MEMBER: u32 = 0x00dc_73f0;
    const WORLD_SET_CLASS_PARENT: u32 = 0x00dc_7cc0;
    const WORLD_SET_CLASS_VERSION: u32 = 0x00dc_72e0;
    const WORLD_WRAP_CLASS: u32 = 0x00dc_8270;
    fn install_worlds(rig: &mut Rig) -> Worlds {
        let classes: Table = Rc::default();
        let scratch: Table = Rc::default();
        let listing: Listing = Rc::default();
        let objects: Listing = Rc::default();
        let all: Listing = Rc::default();
        let world =
            rig.object_with(&[(0x24, GET_CLASS), (0xc, CREATE_CLASS), (0x20, LIST_CLASSES)]);
        let (c, t) = (Rc::clone(&rig.calls), Rc::clone(&classes));
        rig.e.register_double(GET_CLASS, move |_, a| {
            note(&c, "get_class", &a[1..]);
            Ret {
                eax: t.borrow().get(&a[1]).copied().unwrap_or(0),
                ..Ret::default()
            }
        });
        let (c, t) = (Rc::clone(&rig.calls), Rc::clone(&classes));
        rig.e.register_double(CREATE_CLASS, move |e, a| {
            let (name, version) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
            note(
                &c,
                "create_class",
                &[name, version, e.mem.u32(a[1] + 8), e.mem.u32(a[1] + 0x10)],
            );
            t.borrow_mut().insert(name, CREATED_CLASS);
            Ret::default()
        });
        let l = Rc::clone(&listing);
        rig.e.register_double(LIST_CLASSES, move |e, a| {
            fill_words(e, a[1], &l.borrow());
            Ret::default()
        });
        let (c, t) = (Rc::clone(&rig.calls), Rc::clone(&scratch));
        rig.e.register_double(WORLD_FIND_CLASS, move |_, a| {
            note(&c, "find_class", &a[1..]);
            Ret {
                eax: t.borrow().get(&a[1]).copied().unwrap_or(0),
                ..Ret::default()
            }
        });
        let (c, t) = (Rc::clone(&rig.calls), Rc::clone(&scratch));
        rig.e.register_double(WORLD_CREATE_CLASS, move |e, a| {
            let (name, version) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
            note(&c, "scratch_create", &[name, version]);
            t.borrow_mut().insert(name, SCRATCH_CLASS);
            Ret {
                eax: SCRATCH_CLASS,
                ..Ret::default()
            }
        });
        for (address, tag, source) in [
            (WORLD_FIND_OBJECTS_BY_BASE_CLASS, "find_base", &objects),
            (WORLD_FIND_OBJECTS_BY_EXACT_CLASS, "find_exact", &objects),
        ] {
            let (c, l) = (Rc::clone(&rig.calls), Rc::clone(source));
            rig.e.register_double(address, move |e, a| {
                note(&c, tag, &[a[1]]);
                fill_words(e, a[2], &l.borrow());
                Ret::default()
            });
        }
        let l = Rc::clone(&all);
        rig.e.register_double(WORLD_FIND_ALL_CLASSES, move |e, a| {
            fill_words(e, a[1], &l.borrow());
            Ret::default()
        });
        for (address, tag) in [
            (DATA_CLASS_CONSTRUCT, "class_construct"),
            (DATA_OBJECT_CONSTRUCT, "object_construct"),
        ] {
            let c = Rc::clone(&rig.calls);
            rig.e.register_double(address, move |e, a| {
                note(&c, tag, a);
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
        }
        rig.e.register_double(DATA_CLASS_IS_NULL, |e, a| Ret {
            eax: u32::from(e.mem.u32(a[0]) == 0),
            ..Ret::default()
        });
        let c = Rc::clone(&rig.calls);
        rig.e.register_double(OBJECT_FUNCTION, move |_, a| {
            note(&c, "object_function", a);
            Ret::default()
        });
        for (address, tag) in [
            (WORLD_RENAME_CLASS, "rename_class"),
            (WORLD_RENAME_MEMBER, "rename_member"),
            (WORLD_ADD_MEMBER, "add_member"),
            (WORLD_REMOVE_MEMBER, "remove_member"),
            (WORLD_SET_CLASS_PARENT, "set_parent"),
            (WORLD_REMOVE_CLASS, "remove_class"),
            (WORLD_SET_CLASS_VERSION, "set_version"),
            (WORLD_CAST_OBJECT, "cast_object"),
            (WORLD_WRAP_CLASS, "wrap_class"),
            (WORLD_COPY_CLASS_FROM_WORLD, "copy_class"),
            (WORLD_CONSTRUCT, "world_construct"),
            (WORLD_DESTRUCT, "world_destruct"),
            (DATA_CLASS_DESTRUCT, "class_destruct"),
            (DATA_OBJECT_DESTRUCT, "object_destruct"),
        ] {
            let c = Rc::clone(&rig.calls);
            rig.e.register_double(address, move |_, a| {
                note(&c, tag, a);
                Ret::default()
            });
        }
        Worlds {
            world,
            classes,
            scratch,
            listing,
            objects,
            all,
        }
    }
    const CREATED_CLASS: u32 = 0x00c1_a550;
    const CREATE_CLASS: u32 = 0x0900_0104;
    const GET_CLASS: u32 = 0x0900_0100;
    const LIST_CLASSES: u32 = 0x0900_0108;
    type Listing = Rc<RefCell<Vec<u32>>>;
    const OBJECT_FUNCTION: u32 = 0x0900_0200;
    const SCRATCH_CLASS: u32 = 0x00c1_a5a0;
    type Table = Rc<RefCell<HashMap<u32, u32>>>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Worlds {
        world: u32,
        classes: Table,
        scratch: Table,
        listing: Listing,
        objects: Listing,
        all: Listing,
    }
    fn fill_words(e: &mut Engine, array: u32, words: &[u32]) {
        if words.is_empty() {
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
            return;
        }
        let data = e.mem.alloc(words.len().max(1) as u32 * 4);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *word);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        e.mem.set_u32(array + 8, words.len() as u32);
    }
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    #[test]
    fn asks_the_version_word_function_of_the_cache() {
        Diff::new(entry!(0x00db_7c90, patching_ops::hkversionpatchmanager::asks_the_version_word_function_of_the_cache(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00db_7c70]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let cache = rig.cache();
        let manager = rig.manager(cache, &[]);
        let calls = Rc::clone(&rig.calls);
        rig.e.register_double(UID_VERSION, move |_, a| {
            note(&calls, "version", a);
            Ret {
                eax: 0x55,
                ..Ret::default()
            }
        });
args![manager, 7u32, 9u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn interns_a_string_once() {
        Diff::new(entry!(0x00db_7d00, patching_ops::hkversionpatchmanager::interns_a_string_once(Ptr, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let cache = rig.cache();
        let _text = rig.name();
args![cache, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn asks_the_class_name_function_of_the_cache() {
        Diff::new(entry!(0x00db_7d40, patching_ops::hkversionpatchmanager::asks_the_class_name_function_of_the_cache(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00db_7cf0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let cache = rig.cache();
        let manager = rig.manager(cache, &[]);
        let calls = Rc::clone(&rig.calls);
        rig.e.register_double(UID_CLASS_NAME, move |_, a| {
            note(&calls, "class_name", a);
            Ret {
                eax: 0x66,
                ..Ret::default()
            }
        });
args![manager, 4u32, 8u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_version_patch_manager_uid_from_class_version_get() {
        Diff::new(entry!(0x00db_7d60, patching_ops::hkversionpatchmanager::hk_version_patch_manager_uid_from_class_version_get(Ptr, u32, u32) -> u64)).goes_by_address(&[0x00db_7d00,0x00d8_7600,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let cache = rig.cache();
        rig.e.mem.set_u32(cache + 0x18, 1);
        let (a, _b) = (rig.name(), rig.name());
args![cache, a, 3u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_version_patch_manager_get_uid() {
        Diff::new(entry!(0x00db_7dd0, patching_ops::hkversionpatchmanager::hk_version_patch_manager_get_uid(Ptr, u32, u32) -> u64)).goes_by_address(&[0x00db_7d60]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let cache = rig.cache();
        let manager = rig.manager(cache, &[]);
        let (a, _b) = (rig.name(), rig.name());
args![manager, a, 3u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_version_patch_manager_find_last_patch_index_for_uid() {
        Diff::new(entry!(0x00db_7de0, patching_ops::hkversionpatchmanager::hk_version_patch_manager_find_last_patch_index_for_uid(Ptr, u64, u32) -> i32)).goes_by_address(&[0x00cb_1cb0,0x00cb_0fa0,0x00db_7d60]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let cache = rig.cache();
        let (a, b, z) = (rig.name(), rig.name(), rig.name());
        let p0 = rig.patch(a, a, 1, 2, &[]);
        let p1 = rig.patch(a, b, 2, 3, &[]);
        let p2 = rig.patch(b, b, 3, NONE, &[]);
        let manager = rig.manager(cache, &[p0, p1, p2]);
        let u0 = rig.uid(cache, a, 1);
        let u1 = rig.uid(cache, a, 2);
        let u2 = rig.uid(cache, b, 3);
        let _unknown = rig.uid(cache, z, 1);
        rig.set_map_value(manager + 0x18, u0, 0);
        rig.set_map_value(manager + 0x18, u1, 1);
        rig.set_map_value(manager + 0x18, u2, 2);
args![manager, u0, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn walks_the_multimap() {
        Diff::new(entry!(0x00db_7e70, patching_ops::hkversionpatchmanager::walks_the_multimap(u32, u32, Ptr, Ptr) -> u32)).goes_by_address(&[0x00cb_18f0,0x00c8_5750,0x00dc_8e30]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let multimap = rig.multimap();
        rig.link(multimap, 1, 2);
        rig.link(multimap, 2, 3);
        rig.link(multimap, 1, 4);
let visited = rig.record(&[0,0,3]); args![3u32, 1u32, multimap, visited].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_version_patch_manager_uid_from_class_version_destructor() {
        Diff::new(entry!(0x00db_7f50, patching_ops::hkversionpatchmanager::hk_version_patch_manager_uid_from_class_version_destructor(Ptr))).goes_by_address(&[0x00d8_7410,0x00d8_74b0,0x00d8_7440,0x00c8_5750,0x00c8_56c0,0x00d8_7480,0x00d8_77d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let cache = rig.cache();
        rig.e.mem.set_u32(cache + 0x14, 2);
        rig.install_iteration(&[0x100, 0x200]);
        let _data = rig.e.mem.u32(cache + 0x10);
args![cache].to_vec()
}).run().assert_same();
    }

    #[test]
    fn apply_patches_finally() {
        Diff::new(entry!(0x00db_8000, patching_ops::hkversionpatchmanager::apply_patches_finally(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00db_a650,0x00db_a660]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let worlds = install_worlds(&mut rig);
        let (n, parent, x, y) = (rig.name(), rig.name(), rig.name(), rig.name());
        worlds.classes.borrow_mut().insert(parent, 0x2222);
        let add = rig.record(&[x, y, 3, 4]);
        let rename = rig.record(&[x, y]);
        let set_parent = rig.record(&[x, parent]);
        let patch = rig.patch(
            0,
            n,
            NONE,
            3,
            &[(1, add), (3, rename), (7, set_parent), (6, add)],
        );
        let patches = rig.word_array(&[patch], 1);
args![worlds.world, patches].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_sort_step_places_each_node_after_what_it_leads_to() {
        Diff::new(entry!(0x00db_83c0, patching_ops::hkversionpatchmanager::the_sort_step_places_each_node_after_what_it_leads_to(i32, Ptr, Ptr, i32, Ptr, Ptr) -> i32)).goes_by_address(&[0x00c8_5750,0x00dc_8e30]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let multimap = rig.multimap();
        rig.link(multimap, 0, 1);
        rig.link(multimap, 1, 2);
        let state = rig.word_array(&[NONE, NONE, NONE], 3);
        let stack = rig.word_array(&[], 4);
        let carried = rig.record(&[0, 0, 0]);
args![0u32, state, multimap, 0u32, stack, carried].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_version_patch_manager_destructor() {
        Diff::new(entry!(
            0x00db_85e0,
            patching_ops::hkversionpatchmanager::hk_version_patch_manager_destructor(Ptr)
        ))
        .goes_by_address(&[0x00db_7f50, 0x00c8_5750, 0x00cb_1e40])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
            let cache = rig.cache();
            rig.install_iteration(&[]);
            let manager = rig.manager(cache, &[]);
            let _patch_data = rig.e.mem.u32(manager + 0xc);
            rig.e.mem.set_u32(manager, 0x1111);
            args![manager].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_version_patch_manager_recompute_patch_dependencies() {
        Diff::new(entry!(0x00db_8670, patching_ops::hkversionpatchmanager::hk_version_patch_manager_recompute_patch_dependencies(Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00cb_1e00,0x00db_7d60,0x00cb_0fa0,0x00db_a360,0x00cb_1cb0,0x00db_a210,0x00dc_9ec0,0x00d9_ec10,0x00c9_08c0,0x00db_83c0,0x00db_a430,0x00d8_77d0,0x00db_a3d0,0x00cb_1e40]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let cache = rig.cache();
        let (a, b) = (rig.name(), rig.name());
        let dependency = rig.record(&[b, 2]);
        let p0 = rig.patch(a, a, 1, 2, &[(6, dependency)]);
        let p1 = rig.patch(b, b, 1, 2, &[]);
        let manager = rig.manager(cache, &[p0, p1]);
args![manager].to_vec()
}).run().assert_same();
    }

    #[test]
    fn collecting_a_class_reaches_what_it_depends_on() {
        Diff::new(entry!(
            0x00db_94b0,
            patching_ops::hkversionpatchmanager::collecting_a_class_reaches_what_it_depends_on(
                Ptr, u32, u32, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00db_7dd0, 0x00cb_1cb0, 0x00db_a4d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
            let worlds = install_worlds(&mut rig);
            let cache = rig.cache();
            let (a, b) = (rig.name(), rig.name());
            let dependency = rig.record(&[b, 2]);
            let pa = rig.patch(0, a, NONE, 1, &[(6, dependency)]);
            let pb = rig.patch(0, b, NONE, 2, &[]);
            let manager = rig.manager(cache, &[pa, pb]);
            let (ua, ub) = (rig.uid(cache, a, 1), rig.uid(cache, b, 2));
            let new_classes = rig.record(&[0, 0, 3]);
            rig.set_map_value(new_classes, ua, 0);
            rig.set_map_value(new_classes, ub, 1);
            let states = rig.record(&[0, 0, 3]);
            let collected = rig.record_array(&[], 4);
            args![
                collected,
                a,
                1u32,
                worlds.world,
                manager,
                new_classes,
                states
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_version_patch_manager_prepare_patches() {
        Diff::new(entry!(0x00db_95c0, patching_ops::hkversionpatchmanager::hk_version_patch_manager_prepare_patches(Ptr, Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00dc_7390,0x00d8_7410,0x00d8_74b0,0x00d8_77d0,0x00cb_1e40,0x00dc_8080]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let worlds = install_worlds(&mut rig);
        rig.install_iteration(&[]);
        let cache = rig.cache();
        let manager = rig.manager(cache, &[]);
        let registry = rig.e.mem.alloc(8);
        let out = rig.word_array(&[], 4);
args![manager, worlds.world, registry, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_version_patch_manager_apply_patches() {
        Diff::new(entry!(0x00db_a0d0, patching_ops::hkversionpatchmanager::hk_version_patch_manager_apply_patches(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00db_95c0,0x00db_8000,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let worlds = install_worlds(&mut rig);
        rig.install_iteration(&[]);
        for (address, tag) in [(ADD_REFERENCE, "add_ref"), (REMOVE_REFERENCE, "remove_ref")] {
            let calls = Rc::clone(&rig.calls);
            rig.e.register_double(address, move |_, a| {
                note(&calls, tag, a);
                Ret::default()
            });
        }
        let cache = rig.cache();
        let manager = rig.manager(cache, &[]);
        let registry = rig.e.mem.alloc(8);
args![manager, worlds.world, registry].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_version_patch_manager_apply_patches_debug() {
        Diff::new(entry!(0x00db_a1a0, patching_ops::hkversionpatchmanager::hk_version_patch_manager_apply_patches_debug(Ptr, Ptr) -> u32)).goes_by_address(&[0x00db_8000]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let cache = rig.cache();
        let manager = rig.manager(cache, &[]);
        let world = rig.e.mem.alloc(8);
args![manager, world].to_vec()
}).run().assert_same();
    }

    #[test]
    fn reads_the_chain_head() {
        Diff::new(entry!(0x00db_a210, patching_ops::hkversionpatchmanager::reads_the_chain_head(Ptr, u64) -> i32)).goes_by_address(&[0x00cb_1cb0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let rig = Rig { e, calls, maps };
        let multimap = rig.e.mem.alloc(0x1c);
        rig.set_map_value(multimap + 0xc, 0x1_0000_0002, 5);
args![multimap, 0x1_0000_0002u64].to_vec()
}).run().assert_same();
    }

    #[test]
    fn splices_records() {
        Diff::new(entry!(
            0x00db_a270,
            patching_ops::hkversionpatchmanager::splices_records(Ptr, u32, i32, i32, u32, i32)
        ))
        .goes_by_address(&[0x00d2_cc70])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
            let array =
                rig.record_array(&[[1, 0, 0, 0], [2, 0, 0, 0], [3, 0, 0, 0], [4, 0, 0, 0]], 8);
            let source = rig.record_array(&[[0x10, 1, 1, 1], [0x11, 2, 2, 2]], 2);
            let source_data = rig.e.mem.u32(source);
            args![array, 0x1234u32, 1u32, 1u32, source_data, 2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn inserts_records_without_deleting() {
        Diff::new(entry!(
            0x00db_a320,
            patching_ops::hkversionpatchmanager::inserts_records_without_deleting(
                Ptr, u32, i32, u32, i32
            )
        ))
        .goes_by_address(&[0x00db_a270])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
            let array = rig.record_array(&[[1, 0, 0, 0], [2, 0, 0, 0]], 4);
            let source = rig.record_array(&[[9, 0, 0, 0], [8, 0, 0, 0]], 2);
            let source_data = rig.e.mem.u32(source);
            args![array, 0x1234u32, 1u32, source_data, 2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn inserts_one_record() {
        Diff::new(entry!(
            0x00db_a340,
            patching_ops::hkversionpatchmanager::inserts_one_record(Ptr, u32, i32, u32)
        ))
        .goes_by_address(&[0x00db_a320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
            let array = rig.record_array(&[[1, 0, 0, 0], [2, 0, 0, 0]], 4);
            let source = rig.record_array(&[[9, 0, 0, 0], [8, 0, 0, 0]], 2);
            let source_data = rig.e.mem.u32(source);
            args![array, 0x1234u32, 0u32, source_data].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_serialize_multi_map_u64_insert() {
        Diff::new(entry!(
            0x00db_a360,
            patching_ops::hkversionpatchmanager::hk_serialize_multi_map_u64_insert(Ptr, u64, Ptr)
        ))
        .goes_by_address(&[0x00cb_1cb0, 0x00db_e710, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
            let multimap = rig.multimap();
            let key = 0x7_0000_0001u64;
            let (first, _second) = (rig.record(&[7]), rig.record(&[9]));
            args![multimap, key, first].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_serialize_multi_map_u64_destructor() {
        Diff::new(entry!(
            0x00db_a3d0,
            patching_ops::hkversionpatchmanager::hk_serialize_multi_map_u64_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_1e40])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
            let multimap = rig.multimap();
            let _data = rig.e.mem.u32(multimap);
            rig.e.mem.set_u32(multimap + 4, 3);
            rig.set_map_value(multimap + 0xc, 5, 1);
            args![multimap].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_serialize_multi_map_char_ptr_destructor() {
        Diff::new(entry!(
            0x00db_a430,
            patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_1a90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
            let multimap = rig.multimap();
            let _data = rig.e.mem.u32(multimap);
            rig.set_map_value(multimap + 0xc, 5, 1);
            args![multimap].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn releases_the_record_array() {
        Diff::new(entry!(
            0x00db_a490,
            patching_ops::hkversionpatchmanager::releases_the_record_array(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let rig = Rig { e, calls, maps };
            let object = rig.e.mem.alloc(0x18);
            let data = rig.e.mem.alloc(64);
            rig.e.mem.set_u32(object + 0xc, data);
            rig.e.mem.set_u32(object + 0x10, 2);
            rig.e.mem.set_u32(object + 0x14, 4);
            args![object].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn inserts_a_record_in_order() {
        Diff::new(entry!(
            0x00db_a4d0,
            patching_ops::hkversionpatchmanager::inserts_a_record_in_order(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
            let array = rig.record_array(&[], 2);
            let key = [5u32, 3, 9, 4][0];
            let item = rig.record(&[key * 10, 0, key, 0]);
            args![array, item].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_serialize_multi_map_u64_get_free_index() {
        Diff::new(entry!(0x00db_e710, patching_ops::hkversionpatchmanager::hk_serialize_multi_map_u64_get_free_index(Ptr) -> i32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let multimap = rig.multimap();
        let data = rig.e.mem.u32(multimap);
        rig.e.mem.set_u32(multimap + 0x18, 1);
        rig.e.mem.set_u32(data + 8 + 4, 5);
args![multimap].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_version_patch_manager_uid_from_class_version_cache() {
        Diff::new(entry!(0x00dc_8d20, patching_ops::hkversionpatchmanager::hk_version_patch_manager_uid_from_class_version_cache(Ptr, Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
        let owner = rig.e.mem.alloc(0x60);
        let out = rig.record(&[0xdead]);
        let _text = rig.name();
args![owner, out, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_serialize_multi_map_char_ptr_insert() {
        Diff::new(entry!(
            0x00dc_9ec0,
            patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_insert(
                Ptr, u32, Ptr
            )
        ))
        .goes_by_address(&[0x00cb_1930, 0x00db_e710, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let calls: Calls = Rc::default();
            let maps: MapStore = Rc::default();
            let words: WordStore = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let other_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
            let other = e.mem.alloc(0x10);
            e.mem.set_u32(other, other_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, other);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (addr, tag) in [
                (BLOCK_FREE, "block_free"),
                (BUFFER_FREE, "free"),
                (OTHER_BUFFER_FREE, "other_free"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[1..]);
                    Ret::default()
                });
            }
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                note(&c, "reserve", &a[1..]);
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let c = Rc::clone(&calls);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                note(&c, "reserve_more", &a[1..]);
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                grow(e, a[1], capacity, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                Ret::default()
            });
            e.register_double(ARRAY_SWAP, |e, a| {
                for word in 0..3 {
                    let mine = e.mem.u32(a[0] + word * 4);
                    let theirs = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, theirs);
                    e.mem.set_u32(a[1] + word * 4, mine);
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
                Ret {
                    eax: found.map_or(a[3], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(U64_MAP_INSERT, move |_, a| {
                let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
                m.borrow_mut().insert((a[0], key64(&a[2..])), value);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(U64_MAP_CLEAR, move |_, a| {
                note(&c, "map_clear", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(U64_MAP_RESERVE, |e, a| {
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            e.register_double(MAP_RESERVE, |e, a| {
                let table = e.mem.alloc(4 * 8);
                for slot in 0..4 {
                    e.mem.set_u32(table + slot * 8, NONE);
                }
                e.mem.set_u32(a[0], table);
                e.mem.set_u32(a[0] + 8, 3);
                Ret::default()
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(a[2], |v| v as u32),
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_FIND_KEY, move |e, a| {
                let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
                let mask = e.mem.i32(a[0] + 8);
                Ret {
                    eax: if present { 0 } else { (mask + 1) as u32 },
                    ..Ret::default()
                }
            });
            let m = Rc::clone(&maps);
            e.register_double(MAP_INSERT, move |e, a| {
                m.borrow_mut()
                    .insert((a[0], u64::from(a[2])), u64::from(a[3]));
                let table = e.mem.u32(a[0]);
                if table != 0 {
                    for slot in 0..4 {
                        let key = e.mem.u32(table + slot * 8);
                        if key == NONE || key == a[2] {
                            e.mem.set_u32(table + slot * 8, a[2]);
                            e.mem.set_u32(table + slot * 8 + 4, a[3]);
                            break;
                        }
                    }
                }
                Ret::default()
            });
            let m = Rc::clone(&maps);
            let c = Rc::clone(&calls);
            e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
                note(&c, "ptr_map_release", &a[..1]);
                m.borrow_mut().retain(|k, _| k.0 != a[0]);
                Ret::default()
            });
            e.register_double(MAP_DESTRUCT, |_, _| Ret::default());
            let m = Rc::clone(&maps);
            e.register_double(MULTI_MAP_FIRST, move |_, a| {
                let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
                Ret {
                    eax: found.map_or(NONE, |v| v as u32),
                    ..Ret::default()
                }
            });
            for (addr, tag) in [
                (STRING_MAP_CONSTRUCT, "string_map_construct"),
                (STRING_MAP_DESTRUCT, "string_map_destruct"),
            ] {
                let c = Rc::clone(&calls);
                e.register_double(addr, move |_, a| {
                    note(&c, tag, &a[..1]);
                    Ret::default()
                });
            }
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                note(&c, "string_get", a);
                let found = w.borrow().get(&(a[0], a[1])).copied();
                Ret {
                    eax: found.unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            let w = Rc::clone(&words);
            let c = Rc::clone(&calls);
            e.register_double(STRING_MAP_INSERT, move |_, a| {
                note(&c, "string_insert", a);
                w.borrow_mut().insert((a[0], a[1]), a[2]);
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_REMOVE, move |_, a| {
                w.borrow_mut().remove(&(a[0], a[1]));
                Ret::default()
            });
            let w = Rc::clone(&words);
            e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
                let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let c = Rc::clone(&calls);
            e.register_double(STRING_DUPLICATE, move |_, a| {
                note(&c, "string_dup", a);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COMPARE, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            e.register_double(UID_CLASS_NAME, |e, a| {
                let data = e.mem.u32(a[0] + 0x10);
                Ret {
                    eax: e.mem.u32(data + a[1] * 4),
                    ..Ret::default()
                }
            });
            e.register_double(UID_VERSION, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            e.register_double(CLASS_NAME_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(CLASS_VERSION_FN, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            let mut rig = Rig { e, calls, maps };
            let multimap = rig.multimap();
            let (first, _second) = (rig.record(&[7]), rig.record(&[9]));
            args![multimap, 0x77u32, first].to_vec()
        })
        .run()
        .assert_same();
    }

    impl Rig<'_> {
        fn cache(&mut self) -> u32 {
            let cache = self.e.mem.alloc(0x2c);
            let data = self.e.mem.alloc(16 * 4);
            self.e.mem.set_u32(cache + 0x10, data);
            self.e.mem.set_u32(cache + 0x18, 16);
            cache
        }
        fn install_iteration(&mut self, values: &[u32]) {
            let count = values.len() as u32;
            self.e.register_double(STRING_MAP_GET_ITERATOR, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });
            self.e.register_double(STRING_MAP_IS_VALID, move |e, a| {
                e.mem.set_u8(a[1], u8::from(a[2] <= count));
                Ret::default()
            });
            let values = values.to_vec();
            self.e
                .register_double(STRING_MAP_GET_VALUE, move |_, a| Ret {
                    eax: values[a[1] as usize - 1],
                    ..Ret::default()
                });
            self.e.register_double(STRING_MAP_GET_NEXT, |_, a| Ret {
                eax: a[1] + 1,
                ..Ret::default()
            });
            let calls = Rc::clone(&self.calls);
            self.e.register_double(EASY_FREE, move |_, a| {
                note(&calls, "easy_free", a);
                Ret::default()
            });
        }
        fn link(&mut self, multimap: u32, key: u32, value: u32) {
            let slot = self.record(&[value]);
            self.e.call(0x00dc_9ec0, &args![multimap, key, slot]);
        }
        fn manager(&mut self, cache: u32, patches: &[u32]) -> u32 {
            let manager = self.e.mem.alloc(0x30);
            let array = self.word_array(patches, 8);
            for word in 0..3 {
                let value = self.e.mem.u32(array + word * 4);
                self.e.mem.set_u32(manager + 0xc + word * 4, value);
            }
            self.e.mem.set_u32(manager + 8, cache);
            self.e.mem.set_u32(manager + 0x20, 3);
            manager
        }
        fn multimap(&mut self) -> u32 {
            let multimap = self.e.mem.alloc(0x1c);
            let data = self.e.mem.alloc(16 * 8);
            self.e.mem.set_u32(multimap, data);
            self.e.mem.set_u32(multimap + 8, 16);
            self.e.mem.set_u32(multimap + 0x14, 3);
            self.e.mem.set_u32(multimap + 0x18, NONE);
            multimap
        }
        fn name(&mut self) -> u32 {
            self.e.mem.alloc(8)
        }
        fn object_with(&mut self, slots: &[(u32, u32)]) -> u32 {
            let vtable = self.e.mem.alloc(0x40);
            for (slot, function) in slots {
                self.e.mem.set_u32(vtable + slot, *function);
            }
            let object = self.e.mem.alloc(0x10);
            self.e.mem.set_u32(object, vtable);
            object
        }
        fn patch(
            &mut self,
            old_name: u32,
            new_name: u32,
            old_version: u32,
            new_version: u32,
            entries: &[(u32, u32)],
        ) -> u32 {
            let patch = self.e.mem.alloc(0x18);
            let data = self.e.mem.alloc(8 * entries.len().max(1) as u32);
            for (i, (tag, record)) in entries.iter().enumerate() {
                self.e.mem.set_u32(data + 8 * i as u32, *tag);
                self.e.mem.set_u32(data + 8 * i as u32 + 4, *record);
            }
            for (i, word) in [old_name, new_name, old_version, new_version]
                .iter()
                .enumerate()
            {
                self.e.mem.set_u32(patch + 4 * i as u32, *word);
            }
            self.e.mem.set_u32(patch + 0x10, data);
            self.e.mem.set_u32(patch + 0x14, entries.len() as u32);
            patch
        }
        fn record(&mut self, words: &[u32]) -> u32 {
            let record = self.e.mem.alloc(4 * words.len() as u32);
            for (i, word) in words.iter().enumerate() {
                self.e.mem.set_u32(record + 4 * i as u32, *word);
            }
            record
        }
        fn record_array(&mut self, records: &[[u32; 4]], capacity: u32) -> u32 {
            let array = self.e.mem.alloc(0xc);
            let data = self.e.mem.alloc(capacity.max(1) * 16);
            for (i, record) in records.iter().enumerate() {
                for (j, word) in record.iter().enumerate() {
                    self.e
                        .mem
                        .set_u32(data + 16 * i as u32 + 4 * j as u32, *word);
                }
            }
            self.e.mem.set_u32(array, data);
            self.e.mem.set_u32(array + 4, records.len() as u32);
            self.e.mem.set_u32(array + 8, capacity);
            array
        }
        fn set_map_value(&self, map: u32, key: u64, value: u64) {
            self.maps.borrow_mut().insert((map, key), value);
        }
        fn uid(&mut self, cache: u32, name: u32, version: u32) -> u64 {
            self.e.call(0x00db_7d60, &args![cache, name, version]).u64()
        }
        fn word_array(&mut self, words: &[u32], capacity: u32) -> u32 {
            let array = self.e.mem.alloc(0xc);
            let data = self.e.mem.alloc(capacity.max(1) * 4);
            for (i, word) in words.iter().enumerate() {
                self.e.mem.set_u32(data + 4 * i as u32, *word);
            }
            self.e.mem.set_u32(array, data);
            self.e.mem.set_u32(array + 4, words.len() as u32);
            self.e.mem.set_u32(array + 8, capacity);
            array
        }
    }
}

mod hkistream {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::patching_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEMORY_STREAM_READER_CONSTRUCTOR: u32 = 0x00e0_5b40;
    const STREAM_READER_CONSTRUCTOR: u32 = 0x00d4_66e0;
    const ALLOCATOR_SLOT_TARGET: u32 = 0x4400_4001;
    fn router_with_allocator(e: &mut Engine, block: u32) {
        e.put_vtable(0x4400_4200, &[0, ALLOCATOR_SLOT_TARGET]);
        e.register_double(ALLOCATOR_SLOT_TARGET, move |_, _| Ret {
            eax: block,
            ..Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_4200);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(router + 0xc, 0x7777);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
    }
    #[test]
    fn the_constructors_build_their_readers() {
        Diff::new(entry!(0x00dc_c6f0, patching_ops::hkistream::the_constructors_build_their_readers(Ptr, u32) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let block = e.mem.alloc(0x40);
        router_with_allocator(e, block);
        e.register(MEMORY_STREAM_READER_CONSTRUCTOR, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(STREAM_READER_CONSTRUCTOR, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let _this = e.mem.alloc(0x20);







        let other = e.mem.alloc(0x20);

args![other, 0x6000u32].to_vec()
}).run().assert_same();
    }
}
