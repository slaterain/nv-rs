//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod bhkworld {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_ops::layouts::BhkWorld;
    use engine_typed::havok::{world_ops, HAVOK};

    fn quiet(e: &mut Engine, addresses: &[u32]) {
        for &address in addresses {
            e.register_double(address, |_, _| Ret::default());
        }
    }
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
    const GLOBAL_ABSOLUTE_MASK: u32 = 0x0101_7d10;
    const GLOBAL_ISLAND_SPLIT_FLAG: u32 = 0x0126_7b44;
    const GLOBAL_TOLERANCE: u32 = 0x0101_7d00;
    const HAVOK_RELEASE: u32 = 0x00c9_05b0;
    const MEMSET: u32 = 0x00ec_61c0;
    const SCOPE_WORD: u32 = 0x2b4;
    fn entity_batch_fixture(e: &mut Engine) -> (u32, u32, u32, u32, u32) {
        for lane in 0..4 {
            e.mem.set_u32(GLOBAL_ABSOLUTE_MASK + lane * 4, 0x7fff_ffff);
        }
        e.set_global(GLOBAL_TOLERANCE, 0.001f32);
        e.set_global(GLOBAL_ISLAND_SPLIT_FLAG, 1u8);
        let rigid = e.mem.alloc(0x200);
        let owner = e.mem.alloc(0x20);
        e.mem.set_u32(owner + 8, rigid);
        e.mem.set_u32(owner + 0x10, 0x1f);
        let island = e.mem.alloc(0x60);
        e.mem.set_u16(island + 0x20, 5);
        e.mem.set_u32(island + 0x48, 11);
        e.mem.set_u32(island + 0x4c, 22);

        let entity_a = e.mem.alloc(0x100);
        e.mem.set_u8(entity_a + 0x28, 1);
        e.mem.set_u8(entity_a + 0x20, 0x20);
        e.mem.set_u32(entity_a + 0x30 + 0xc, owner);
        e.mem.set_u32(entity_a + 0xcc, island);
        let entity_b = e.mem.alloc(0x100);
        e.mem.set_u32(entity_b + 0xcc, island);
        (rigid, owner, island, entity_a, entity_b)
    }
    fn memset_double(e: &mut Engine) {
        e.register_double(MEMSET, |e, a| {
            e.mem.write(a[0], &vec![0; a[2] as usize]);
            Ret::default()
        });
    }
    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let array = e.mem.alloc(items.len() as u32 * 4 + 16);
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(array + i as u32 * 4, *item);
        }
        array
    }
    fn scope_marker(e: &mut Engine) -> u32 {
        let tls = e.tls();
        e.mem.set_u32(tls + SCOPE_WORD, 7);
        tls
    }
    fn removal_entity(e: &mut Engine, flags: u32) -> (u32, u32) {
        let owner = e.mem.alloc(0x20);
        e.mem.set_u32(owner + 0x10, flags);
        let entity = e.mem.alloc(0x100);
        e.mem.set_u8(entity + 0x28, 1);
        e.mem.set_u8(entity + 0x20, 0x20);
        e.mem.set_u32(entity + 0x30 + 0xc, owner);
        (entity, owner)
    }
    const GLOBAL_ENTITY_REMOVE_PARTIAL_LIMIT: u32 = 0x011a_fe7c;
    const HEAP_FREE: u32 = 0x00aa_4060;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    fn action_list(e: &mut Engine) -> (u32, [u32; 3], [u32; 2]) {
        let items = [
            counted_object(e, 0x0400_2000, 0x0400_2100),
            counted_object(e, 0x0400_2200, 0x0400_2300),
            counted_object(e, 0x0400_2400, 0x0400_2500),
        ];
        let list = e.mem.alloc(8);
        let first = e.mem.alloc(8);
        let second = e.mem.alloc(8);
        e.mem.set_u32(list, items[0]);
        e.mem.set_u32(list + 4, first);
        e.mem.set_u32(first, items[1]);
        e.mem.set_u32(first + 4, second);
        e.mem.set_u32(second, items[2]);
        (list, items, [first, second])
    }
    fn interlocked_doubles(e: &mut Engine) {
        e.register_double(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });
        e.register_double(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });
    }
    fn counted_object(e: &mut Engine, table: u32, delete_address: u32) -> u32 {
        e.put_vtable(table, &[0, delete_address]);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        e.mem.set_u32(object + 4, 1);
        object
    }
    const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
    const HEAP_ALLOC: u32 = 0x00aa_3e40;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const HAVOK_ADD_REFERENCE: u32 = 0x00c9_0510;
    fn removal_object(e: &mut Engine, flags_at: u32, flags: u32) -> (u32, u32) {
        let body = e.mem.alloc(0x20);
        match flags_at {
            0x10 => e.mem.set_u32(body + 0x10, flags),
            _ => e.mem.set_u8(body + flags_at, flags as u8),
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object + 0xc, body);
        (object, body)
    }
    const GLOBAL_WORLD_COUNT: u32 = 0x0126_77a4;
    const GLOBAL_ZERO_VECTOR: u32 = 0x0126_7e30;
    fn constructor_doubles(e: &mut Engine, hk_world: u32, expected_cinfo: u32) -> u32 {
        let created = e.mem.alloc(0x360);
        let allocator = counted_object(e, 0x0400_d100, 0x0400_d200);
        e.register_double(0x0400_d200, move |_, a| {
            assert_eq!(a[1], 0x360);
            ret(created)
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        let mut slots = vec![0; 0x30];
        slots[0x8c / 4] = 0x0400_d28c;
        slots[0x94 / 4] = GETTER;
        slots[0xbc / 4] = 0x0400_d2bc;
        e.put_vtable(0x010c_40b4, &slots);
        e.register_double(GETTER, move |_, _| ret(hk_world));
        e.register_double(0x00c8_7c30, |e, a| {
            e.mem.set_u32(a[0], 0x010c_40b4);
            Ret::default()
        });
        e.register_double(0x0400_d2bc, move |_, a| {
            assert_eq!(a[1], expected_cinfo);
            Ret::default()
        });
        quiet(
            e,
            &[0x0400_d28c, 0x00c9_5a80, HAVOK_RELEASE, 0x00cb_fd20, MEMSET],
        );
        created
    }
    const GLOBAL_QUATERNION_BIAS: u32 = 0x010c_71e0;
    const OBJECT_RECORD: u32 = 0x00c4_3490;
    const REQUEST_CALLBACK_TABLE: u32 = 0x011a_fe88;
    const SET_COLLISION_OBJECT: u32 = 0x0062_bc90;
    fn move_fixture(e: &mut Engine, blocked: bool) -> MoveFixture {
        let this = world_with(e, 0);
        registered(e, 2);
        interlocked_doubles(e);
        let collision = e.mem.alloc(0x40);
        let body = e.mem.alloc(0x80);
        let node = visitable_object_with(e, 1, collision);
        let other = visitable_object_with(e, 2, FOUND);
        e.mem.set_u32(collision + 0x10, body);
        vtable_at(e, 0x0400_b400, &[(0xb4, 0x0400_b4f0)]);
        e.mem.set_u32(collision, 0x0400_b400);
        e.register_double(0x0400_b4f0, move |_, _| ret(blocked as u32));
        for lane in 0..4 {
            e.mem.set_f32(GLOBAL_QUATERNION_BIAS + lane * 4, -0.5);
        }
        let sink = record_requests(e, 0, 0);
        let prelude = record_requests(e, 0xa, 0);
        quiet(e, &[SET_COLLISION_OBJECT]);
        MoveFixture {
            this,
            node,
            other,
            collision,
            body,
            sink,
            prelude,
        }
    }
    const FOUND: u32 = 0x0abc_0001;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct MoveFixture {
        this: Ptr<BhkWorld>,
        node: u32,
        other: u32,
        collision: u32,
        body: u32,
        sink: u32,
        prelude: u32,
    }
    fn record_requests(e: &mut Engine, kind: u32, reply: u32) -> u32 {
        let sink = e.mem.alloc(0x40);
        let double = 0x0400_8000 + kind * 4;
        e.mem.set_u32(REQUEST_CALLBACK_TABLE + kind * 4, double);
        e.register_double(double, move |e, a| {
            let bytes = e.mem.bytes(a[1], 0x1c);
            e.mem.write(sink, &bytes);
            e.mem.set_u32(sink + 0x20, a[0]);
            let count = e.mem.u32(sink + 0x24);
            e.mem.set_u32(sink + 0x24, count + 1);
            if reply != 0 {
                e.mem.set_u32(a[1] + 0xc, reply);
            }
            Ret::default()
        });
        sink
    }
    fn registered(e: &mut Engine, bits: u32) {
        let record = e.mem.alloc(0x20);
        e.mem.set_u32(record + 0xc, bits);
        e.register_double(OBJECT_RECORD, move |_, _| ret(record));
    }
    fn visitable_object_with(e: &mut Engine, id: u32, found: u32) -> u32 {
        let base = 0x0400_c000 + id * 0x1000;
        vtable_at(e, base, &[(0xc, base + 0x800)]);
        vtable_at(e, base + 0x400, &[(0x38, base + 0x804)]);
        e.register_double(base + 0x800, |_, _| Ret::default());
        e.register_double(base + 0x804, move |_, _| ret(found));
        let object = e.mem.alloc(0xb0);
        let holder = e.mem.alloc(0x10);
        e.mem.set_u32(object, base);
        e.mem.set_u32(object + 0x1c, holder);
        e.mem.set_u32(holder, base + 0x400);
        object
    }
    fn vtable_at(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
        let mut table = vec![0u32; 0x80];
        for &(offset, target) in slots {
            table[(offset / 4) as usize] = target;
        }
        e.put_vtable(address, &table);
    }
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const PHYSICS_CONTEXT_ADD_WORLD: u32 = 0x00cd_2530;
    const PHYSICS_CONTEXT_CREATE: u32 = 0x00cd_25d0;
    const PHYSICS_REGISTER_PROCESSES: u32 = 0x00cd_1ed0;
    const VISUAL_DEBUGGER_CREATE: u32 = 0x00cd_1780;
    const VISUAL_DEBUGGER_SERVE: u32 = 0x00cd_0d00;
    fn allocator_with_log(e: &mut Engine) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let record = e.mem.alloc(0x40);
        vtable_at(
            e,
            0x0400_e000,
            &[(4, 0x0400_e0f0), (0xc, 0x0400_e0f4), (0x10, 0x0400_e0f8)],
        );
        e.mem.set_u32(allocator, 0x0400_e000);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        e.register_double(0x0400_e0f0, |e, a| ret(e.mem.alloc(a[1].max(0x100))));
        e.register_double(0x0400_e0f4, |e, a| {
            ret(e.mem.alloc(e.mem.u32(a[1]).max(16)))
        });
        e.register_double(0x0400_e0f8, move |e, a| {
            let count = e.mem.u32(record);
            e.mem.set_u32(record + 4 + count * 8, a[1]);
            e.mem.set_u32(record + 8 + count * 8, a[2]);
            e.mem.set_u32(record, count + 1);
            Ret::default()
        });
        (allocator, record)
    }
    const CLEANUP_DIRTY_ISLANDS: u32 = 0x00cb_55d0;
    const MARK_ISLAND_INACTIVE: u32 = 0x00cb_5420;
    const SERIALIZABLE_DESTRUCTOR: u32 = 0x00c8_77b0;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const WORLD_DESTRUCTOR_VTABLE: u32 = 0x010c_40b4;
    fn dying_world(e: &mut Engine) -> (Ptr<BhkWorld>, u32) {
        world_with(e, 0);
        let this: Ptr<BhkWorld> = Ptr::new(e.mem.alloc(0xb0) + 0x10);
        e.mem.set_u32(this.addr(), 0x0400_0000);

        vtable_at(e, WORLD_DESTRUCTOR_VTABLE, &[(0x94, GETTER)]);
        let (_, record) = allocator_with_log(e);
        quiet(
            e,
            &[
                HEAP_FREE,
                SERIALIZABLE_KILL,
                SERIALIZABLE_DESTRUCTOR,
                HAVOK_RELEASE,
            ],
        );
        interlocked_doubles(e);
        for (i, field) in [0x2cu32, 0x34, 0x3c, 0x44, 0x4c].into_iter().enumerate() {
            e.mem.set_u32(this.addr() + field, 0x0800_0000 + i as u32);
        }
        (this, record)
    }
    const WORLD_ADD_ACTION: u32 = 0x00c9_7370;
    const WORLD_ADD_CONSTRAINT: u32 = 0x00c9_7d30;
    const WORLD_ADD_ENTITY: u32 = 0x00c9_14d0;
    const WORLD_ADD_PHANTOM: u32 = 0x00c9_36a0;
    fn adding_world(e: &mut Engine, batching: bool) -> (Ptr<BhkWorld>, u32) {
        let world = 0x0500_0000;
        let this = world_with(e, world);
        if batching {
            e.set(this, BhkWorld::iBatchAdd, 1);
        }
        let entities = e.mem.alloc(0x3000 * 4);
        let phantoms = e.mem.alloc(0x400 * 4);
        let constraints = e.mem.alloc(0x400 * 4);
        let actions = e.mem.alloc(0x200 * 4);
        e.set(this, BhkWorld::pEntityBatch, Ptr::new(entities));
        e.set(this, BhkWorld::pPhantomBatch, Ptr::new(phantoms));
        e.set(
            this,
            BhkWorld::pConstraintInstanceBatch,
            Ptr::new(constraints),
        );
        e.set(this, BhkWorld::pActionBatch, Ptr::new(actions));
        quiet(
            e,
            &[
                HAVOK_ADD_REFERENCE,
                WORLD_ADD_ENTITY,
                WORLD_ADD_PHANTOM,
                WORLD_ADD_CONSTRAINT,
                WORLD_ADD_ACTION,
            ],
        );
        (this, world)
    }
    fn entity_with_owner(e: &mut Engine, flags: u32) -> (u32, u32) {
        let entity = e.mem.alloc(0x40);
        let owner = e.mem.alloc(0x40);
        e.mem.set_u8(entity + 0x28, 1);
        e.mem.set_u32(entity + 0xc, owner);
        e.mem.set_u32(owner + 0x10, flags);
        (entity, owner)
    }
    #[test]
    fn snapshot_save_returns_the_result_byte_and_closes_the_stream() {
        Diff::new(entry!(0x00c6_7430, world_ops::bhkworld::snapshot_save_returns_the_result_byte_and_closes_the_stream(Ptr, u32) -> bool)).goes_by_address(&[0x00cc_04d0,0x00cc_00e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = world_with(e, 0x0500_0000);
        e.register_double(0x00cc_04d0, |e, a| {

            e.mem.set_u32(a[0] + 8, 0x77);
            Ret::default()
        });
        e.register_double(0x00cc_0d60, |e, a| {

            e.mem.set_u8(a[0], 1);
            Ret::default()
        });
        quiet(e, &[0x00cc_00e0]);

args![this, 0x1201u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn add_entity_batch_updates_owners_removes_ownerless_and_splits_once() {
        Diff::new(entry!(
            0x00c6_74d0,
            world_ops::bhkworld::add_entity_batch_updates_owners_removes_ownerless_and_splits_once(
                Ptr, Ptr, u32
            )
        ))
        .goes_by_address(&[0x00c9_4bd0, 0x00c9_2a80, 0x00c9_c1d0, 0x00c9_1620])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let world = 0x0500_0000;
            let this = world_with(e, world);
            let (rigid, _owner, _island, entity_a, entity_b) = entity_batch_fixture(e);
            e.mem.set_f32(rigid + 0x1b0, 1.0);
            let entities = pointer_array(e, &[entity_a, entity_b]);
            quiet(
                e,
                &[
                    0x00c9_4bd0,
                    0x00c9_1620,
                    0x00c9_2a80,
                    0x00cb_6e70,
                    0x00c9_c1d0,
                    HAVOK_RELEASE,
                ],
            );
            memset_double(e);

            args![this, entities, 2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_constraint_batch_waits_for_entities_and_checks_islands() {
        Diff::new(entry!(
            0x00c6_7850,
            world_ops::bhkworld::add_constraint_batch_waits_for_entities_and_checks_islands(
                Ptr<BhkWorld>,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let world = 0x0500_0000;
            let this = world_with(e, world);
            let placed = e.mem.alloc(0xd0);
            e.mem.set_u32(placed + 0xcc, 1);
            let unplaced = e.mem.alloc(0xd0);
            let ok = e.mem.alloc(0x20);
            e.mem.set_u32(ok + 0x14, placed);
            let already_added = e.mem.alloc(0x20);
            e.mem.set_u32(already_added + 8, 1);
            let blocked = e.mem.alloc(0x20);
            e.mem.set_u32(blocked + 0x18, unplaced);
            let array = pointer_array(e, &[ok, already_added, blocked]);
            e.set(this, BhkWorld::pConstraintInstanceBatch, Ptr::new(array));
            e.set(this, BhkWorld::iConstraintInstanceBatchCount, 3);
            e.set(this, BhkWorld::iEntityBatchCount, 1);
            quiet(e, &[0x00c9_7d30, HAVOK_RELEASE]);
            memset_double(e);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn entity_removal_flush_clears_flag_five_releases_and_empties() {
        Diff::new(entry!(
            0x00c6_79a0,
            world_ops::bhkworld::entity_removal_flush_clears_flag_five_releases_and_empties(
                Ptr<BhkWorld>,
            )
        ))
        .goes_by_address(&[0x00c9_51b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let world = 0x0500_0000;
            let this = world_with(e, world);
            let (marked, _owner) = removal_entity(e, 0xff);
            let plain = e.mem.alloc(0x100);
            let array = pointer_array(e, &[marked, plain]);
            e.set(this, BhkWorld::pEntityRemoveBatch, Ptr::new(array));
            e.set(this, BhkWorld::iEntityRemoveBatchCount, 2);
            quiet(e, &[0x00c9_51b0, HAVOK_RELEASE]);
            memset_double(e);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_remove_batched_entities_partial() {
        Diff::new(entry!(
            0x00c6_7aa0,
            world_ops::bhkworld::bhk_world_remove_batched_entities_partial(Ptr<BhkWorld>)
        ))
        .goes_by_address(&[0x00c9_51b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let world = 0x0500_0000;
            let this = world_with(e, world);
            e.set_global(GLOBAL_ENTITY_REMOVE_PARTIAL_LIMIT, 2u32);
            let (marked, _owner) = removal_entity(e, 0xff);
            let plain: Vec<u32> = (0..4).map(|_| e.mem.alloc(0x100)).collect();
            let array = pointer_array(e, &[plain[0], plain[1], plain[2], marked, plain[3]]);
            e.set(this, BhkWorld::pEntityRemoveBatch, Ptr::new(array));
            e.set(this, BhkWorld::iEntityRemoveBatchCount, 5);
            quiet(e, &[0x00c9_51b0, HAVOK_RELEASE]);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn phantom_removal_flush_clears_flag_five() {
        Diff::new(entry!(
            0x00c6_7bc0,
            world_ops::bhkworld::phantom_removal_flush_clears_flag_five(Ptr<BhkWorld>)
        ))
        .goes_by_address(&[0x00c9_5800])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let world = 0x0500_0000;
            let this = world_with(e, world);
            let body = e.mem.alloc(0x20);
            e.mem.set_u8(body + 0x14, 0xff);
            let phantom = e.mem.alloc(0x20);
            e.mem.set_u32(phantom + 0xc, body);
            let bare = e.mem.alloc(0x20);
            let array = pointer_array(e, &[phantom, 0, bare]);
            e.set(this, BhkWorld::pPhantomBatch, Ptr::new(array));
            e.set(this, BhkWorld::iPhantomBatchCount, 3);
            quiet(e, &[0x00c9_5800, HAVOK_RELEASE]);
            memset_double(e);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn action_removal_flush_removes_only_actions_with_a_world() {
        Diff::new(entry!(
            0x00c6_7cd0,
            world_ops::bhkworld::action_removal_flush_removes_only_actions_with_a_world(
                Ptr<BhkWorld>,
            )
        ))
        .goes_by_address(&[0x00c9_7f50])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let world = 0x0500_0000;
            let this = world_with(e, world);
            let live = e.mem.alloc(0x20);
            e.mem.set_u32(live + 8, 1);
            let dead = e.mem.alloc(0x20);
            let array = pointer_array(e, &[live, dead, 0]);
            e.set(this, BhkWorld::pActionBatch, Ptr::new(array));
            e.set(this, BhkWorld::iActionBatchCount, 3);
            quiet(e, &[0x00c9_7f50, HAVOK_RELEASE]);
            memset_double(e);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constraint_removal_flush_removes_only_constraints_with_a_world() {
        Diff::new(entry!(
            0x00c6_7df0,
            world_ops::bhkworld::constraint_removal_flush_removes_only_constraints_with_a_world(
                Ptr<BhkWorld>,
            )
        ))
        .goes_by_address(&[0x00c9_7e80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let world = 0x0500_0000;
            let this = world_with(e, world);
            let live = e.mem.alloc(0x20);
            e.mem.set_u32(live + 8, 1);
            let dead = e.mem.alloc(0x20);
            let array = pointer_array(e, &[live, dead]);
            e.set(this, BhkWorld::pConstraintInstanceBatch, Ptr::new(array));
            e.set(this, BhkWorld::iConstraintInstanceBatchCount, 2);
            quiet(e, &[0x00c9_7e80, HAVOK_RELEASE]);
            memset_double(e);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn list_clear_destroys_following_nodes_then_releases_the_head() {
        Diff::new(entry!(
            0x00c6_7f20,
            world_ops::bhkworld::list_clear_destroys_following_nodes_then_releases_the_head(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            interlocked_doubles(e);
            let (list, _items, _nodes) = action_list(e);
            quiet(e, &[0x0400_2100, 0x0400_2300, 0x0400_2500, HEAP_FREE]);

            args![list].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn thread_state_element_and_table_constructors() {
        Diff::new(entry!(0x00c6_7fc0, world_ops::bhkworld::thread_state_element_and_table_constructors(Ptr) -> Ptr)).goes_by_address(&[0x00c8_5770]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        quiet(
            e,
            &[0x00c8_5770, INITIALIZE_CRITICAL_SECTION, 0x00ec_782f],
        );
        let element = e.mem.alloc(0x2c);
        e.mem.set_u32(element, 9);

args![element].to_vec()
}).run().assert_same();
    }

    #[test]
    fn thread_state_element_and_table_constructors_ov2() {
        Diff::new(entry!(0x00c6_7fe0, world_ops::bhkworld::thread_state_element_and_table_constructors_ov2(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        quiet(
            e,
            &[0x00c8_5770, INITIALIZE_CRITICAL_SECTION, 0x00ec_782f],
        );
        let element = e.mem.alloc(0x2c);
        e.mem.set_u32(element, 9);



        let table = e.mem.alloc(0x2e0);
        e.mem.set_u32(table + 0x2d8, 5);

args![table].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_tasklet_manager_callback_bhk_thread_state_create_thread_memory() {
        Diff::new(entry!(
            0x00c6_8050,
            world_ops::bhkworld::bhk_tasklet_manager_callback_bhk_thread_state_create_thread_memory(
                Ptr
            )
        ))
        .goes_by_address(&[0x00cb_bfc0, 0x00cb_b930])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let table = e.mem.alloc(0x2e0);
            e.mem.set_u32(table + 0x2d8, 2);
            let element = table + 0x18 + 2 * 0x2c;
            let block = e.mem.alloc(0x40);
            let allocator = counted_object(e, 0x0400_3000, 0x0400_3100);
            let manager = e.mem.alloc(8);
            e.put_vtable(0x0400_3200, &[0, 0, 0, 0x0400_3300]);
            e.mem.set_u32(manager, 0x0400_3200);
            e.register_double(0x0400_3100, move |_, _a| ret(block));
            e.register_double(0x0400_3300, move |_, _a| Ret::default());
            e.register_double(0x00cb_bfc0, move |_, _| ret(manager));
            e.register_double(0x00cb_b930, move |e, _a| {
                e.mem.set_u32(element + 0x14, allocator);
                Ret::default()
            });
            e.register_double(GET_CURRENT_THREAD_ID, |_, _| ret(0x1234));
            quiet(e, &[ENTER_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION]);

            args![table].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn thread_state_element_and_table_constructors_ov3() {
        Diff::new(entry!(
            0x00c6_8150,
            world_ops::bhkworld::thread_state_element_and_table_constructors_ov3(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            quiet(e, &[0x00c8_5770, INITIALIZE_CRITICAL_SECTION, 0x00ec_782f]);
            let element = e.mem.alloc(0x2c);
            e.mem.set_u32(element, 9);

            let table = e.mem.alloc(0x2e0);
            e.mem.set_u32(table + 0x2d8, 5);

            quiet(e, &[0x00ec_5fce, DELETE_CRITICAL_SECTION]);

            args![table].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_on_startup_callback_operator() {
        Diff::new(entry!(
            0x00c6_81b0,
            world_ops::bhkworld::bhk_on_startup_callback_operator()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_u32(0x0126_7830 + 0x2d8, 16);
            quiet(e, &[ENTER_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION]);

            args![].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_init_system() {
        Diff::new(entry!(
            0x00c6_8230,
            world_ops::bhkworld::bhk_world_init_system()
        ))
        .goes_by_address(&[
            0x00cd_0a60,
            0x00cd_06c0,
            0x00cb_bfb0,
            0x00cb_bb10,
            0x00c8_5750,
            0x00cb_fba0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            e.set_global(0x0126_8414, 0u8);
            e.set_global(0x0126_7b58, 0u32);
            let system = counted_object(e, 0x0400_4000, 0x0400_4100);
            e.register_double(0x00cb_bfa0, |e, a| {
                e.mem.set_u32(a[0], 0x32000);
                e.mem.set_u32(a[0] + 4, 0x0060_0000);
                Ret::default()
            });
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, 0x0099_0000);
            e.register_double(0x0400_4100, move |_e, _a| ret(router));
            e.register_double(0x00cd_0a60, move |_, _a| ret(system));
            let filter = e.mem.alloc(0x30);
            let allocator_object = e.mem.alloc(8);
            let allocator_table = 0x0400_4200;
            e.put_vtable(allocator_table, &[0, 0x0400_4300]);
            e.mem.set_u32(allocator_object, allocator_table);
            e.register_double(0x0400_4300, move |_, _a| ret(filter));
            let memory_router = e.mem.alloc(0x20);
            e.mem.set_u32(memory_router + 0x10, allocator_object);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(memory_router));
            e.register_double(HEAP_ALLOC, |e, _a| ret(e.mem.alloc(0x20)));
            e.register_double(0x00cb_f400, |_, a| ret(a[0]));
            quiet(
                e,
                &[
                    0x00ec_658f,
                    0x00cd_06c0,
                    0x00cb_bfb0,
                    0x00cb_bb10,
                    0x00c8_28f0,
                    0x00cb_fba0,
                    0x00a6_4900,
                ],
            );

            args![].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_create_cinfo() {
        Diff::new(entry!(
            0x00c6_87b0,
            world_ops::bhkworld::bhk_world_create_cinfo(Ptr<BhkWorld>, Ptr) -> Ptr
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c6_81c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let hk_world = 0x0500_0000;
            let this = world_with(e, hk_world);
            let created = e.mem.alloc(4);
            let object = e.mem.alloc(0x100);
            let allocator = counted_object(e, 0x0400_5000, 0x0400_5100);
            e.register_double(0x0400_5100, move |_, _a| ret(object));
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            quiet(e, &[0x00c9_0b80, 0x00c9_1c50]);

            args![this, created].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_update_debug_color() {
        Diff::new(entry!(
            0x00c6_88b0,
            world_ops::bhkworld::bhk_world_update_debug_color(Ptr<BhkWorld>)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = world_with(e, 0);
            let pairs = pointer_array(e, &[1, 2, 3, 4, 5, 6]);
            e.set(this, BhkWorld::debugColorData, Ptr::new(pairs));
            e.set(this, BhkWorld::debugColorCount, 3);
            e.set_global(0x0126_81e0, 0x0777_0000u32);
            quiet(e, &[0x00c9_84a0]);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn removal_flush_order_depends_on_the_partial_flag() {
        Diff::new(entry!(
            0x00c6_8a00,
            world_ops::bhkworld::removal_flush_order_depends_on_the_partial_flag(Ptr<BhkWorld>, u8)
        ))
        .goes_by_address(&[0x00c6_7df0, 0x00c6_7cd0, 0x00c6_7bc0, 0x00c6_79a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = 0x0500_0000;
            let this = world_with(e, world);

            let entity = e.mem.alloc(0x100);
            let constraint = e.mem.alloc(0x20);
            e.mem.set_u32(constraint + 8, 1);
            let action = e.mem.alloc(0x20);
            e.mem.set_u32(action + 8, 1);
            let phantom = e.mem.alloc(0x20);
            for (array_field, count_field, item) in [
                (
                    BhkWorld::pConstraintInstanceBatch,
                    BhkWorld::iConstraintInstanceBatchCount,
                    constraint,
                ),
                (BhkWorld::pActionBatch, BhkWorld::iActionBatchCount, action),
                (
                    BhkWorld::pPhantomBatch,
                    BhkWorld::iPhantomBatchCount,
                    phantom,
                ),
                (
                    BhkWorld::pEntityRemoveBatch,
                    BhkWorld::iEntityRemoveBatchCount,
                    entity,
                ),
            ] {
                let array = pointer_array(e, &[item]);
                e.set(this, array_field, Ptr::new(array));
                e.set(this, count_field, 1);
            }
            let _entities = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
            quiet(
                e,
                &[
                    0x00c9_7e80,
                    0x00c9_7f50,
                    0x00c9_5800,
                    0x00c9_51b0,
                    HAVOK_RELEASE,
                ],
            );
            memset_double(e);
            e.set_global(GLOBAL_ENTITY_REMOVE_PARTIAL_LIMIT, 1u32);
            let _flushes = [0x00c9_7e80, 0x00c9_7f50, 0x00c9_5800, 0x00c9_51b0];
            let partial = [0u8, 1][0];

            args![this, partial].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn flush_of_entity_additions_clamps_and_empties_the_batch() {
        Diff::new(entry!(
            0x00c6_8a40,
            world_ops::bhkworld::flush_of_entity_additions_clamps_and_empties_the_batch(
                Ptr<BhkWorld>,
            )
        ))
        .allow_nan_payloads()
        .max_calls(20000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let world = 0x0500_0000;
            let this = world_with(e, world);
            let entity = e.mem.alloc(0x100);
            let array = pointer_array(e, &vec![entity; 3000]);
            e.set(this, BhkWorld::pEntityBatch, Ptr::new(array));
            e.set(this, BhkWorld::iEntityBatchCount, 3500);
            quiet(
                e,
                &[
                    0x00c9_4bd0,
                    0x00c9_1620,
                    0x00c9_2a80,
                    0x00cb_6e70,
                    HAVOK_RELEASE,
                ],
            );
            memset_double(e);

            args![this].to_vec()
        })
        .goes_by_address(&[0x00c6_74d0])
        .run()
        .assert_same();
    }

    #[test]
    fn list_destructor_body_clears_the_list_once() {
        Diff::new(entry!(
            0x00c6_8ae0,
            world_ops::bhkworld::list_destructor_body_clears_the_list_once(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            interlocked_doubles(e);
            let (list, _items, _) = action_list(e);
            quiet(e, &[0x0400_2100, 0x0400_2300, 0x0400_2500, HEAP_FREE]);

            args![list].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_cinfo_delete() {
        Diff::new(entry!(0x00c6_8bc0, world_ops::bhkworld::bhk_world_cinfo_delete(Ptr, u8) -> Ptr))
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let this = e.mem.alloc(0xf0);
                e.mem.set_u16(this + 4, 0xf0);
                let allocator = counted_object(e, 0x0400_8000, 0x0400_8100);
                e.put_vtable(0x0400_8000, &[0, 0, 0x0400_8100]);
                e.register_double(0x0400_8100, move |_, _a| Ret::default());
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                quiet(e, &[0x0055_3540]);

                args![this, 0u8].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_world_remove() {
        Diff::new(entry!(
            0x00c6_8bf0,
            world_ops::bhkworld::bhk_world_remove(Ptr<BhkWorld>, Ptr) -> bool
        ))
        .goes_by_address(&[0x00c9_1620])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = 0x0500_0000;
            let this = world_with(e, world);
            let (object, _body) = removal_object(e, 0x10, 0x01);
            let array = e.mem.alloc(0x40);
            e.set(this, BhkWorld::pEntityRemoveBatch, Ptr::new(array));
            quiet(e, &[HAVOK_ADD_REFERENCE]);

            e.register_double(0x00c9_1620, |e, a| {
                e.mem.set_u8(a[1], 1);
                ret(a[1])
            });
            args![this, object].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_remove_ov2() {
        Diff::new(entry!(
            0x00c6_8cb0,
            world_ops::bhkworld::bhk_world_remove_ov2(Ptr<BhkWorld>, Ptr) -> bool
        ))
        .goes_by_address(&[0x00c9_2c70])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = 0x0500_0000;
            let this = world_with(e, world);
            let (object, _body) = removal_object(e, 0x14, 0x01);
            let array = e.mem.alloc(0x40);
            e.set(this, BhkWorld::pPhantomBatch, Ptr::new(array));
            quiet(e, &[HAVOK_ADD_REFERENCE, 0x00c9_2c70]);

            args![this, object].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_remove_ov3() {
        Diff::new(entry!(
            0x00c6_8d50,
            world_ops::bhkworld::bhk_world_remove_ov3(Ptr<BhkWorld>, Ptr) -> bool
        ))
        .goes_by_address(&[0x00c9_7e80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = 0x0500_0000;
            let this = world_with(e, world);
            let object = e.mem.alloc(0x20);
            let array = e.mem.alloc(0x40);
            e.set(this, BhkWorld::pConstraintInstanceBatch, Ptr::new(array));
            quiet(e, &[HAVOK_ADD_REFERENCE, 0x00c9_7e80]);

            args![this, object].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn end_of_batch_removal_flushes_when_the_level_reaches_zero() {
        Diff::new(entry!(
            0x00c6_8f00,
            world_ops::bhkworld::end_of_batch_removal_flushes_when_the_level_reaches_zero(
                Ptr<BhkWorld>,
                u8,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = 0x0500_0000;
            let this = world_with(e, world);
            quiet(e, &[0x00c9_51b0, HAVOK_RELEASE]);
            let entity = e.mem.alloc(0x100);
            let array = pointer_array(e, &[entity]);
            e.set(this, BhkWorld::pEntityRemoveBatch, Ptr::new(array));
            e.set(this, BhkWorld::iEntityRemoveBatchCount, 1);
            memset_double(e);

            e.set(this, BhkWorld::iBatchRemove, 2);

            args![this, 0u8].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bs_simple_list_ni_pointer_bhk_action_remove() {
        Diff::new(entry!(
            0x00c6_8f50,
            world_ops::bhkworld::bs_simple_list_ni_pointer_bhk_action_remove(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            interlocked_doubles(e);
            quiet(e, &[0x0400_2100, 0x0400_2300, 0x0400_2500, HEAP_FREE]);

            let (list, _items, _nodes) = action_list(e);
            let stranger = counted_object(e, 0x0400_c000, 0x0400_c100);
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, stranger);

            args![list, slot].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn world_constructor_initialises_fields_and_arrays() {
        Diff::new(entry!(
            0x00c6_9010,
            world_ops::bhkworld::world_constructor_initialises_fields_and_arrays(
                Ptr<BhkWorld>,
                Ptr,
            )
                -> Ptr<BhkWorld>
        ))
        .goes_by_address(&[0x00c8_7c30, 0x00c6_7f20, 0x00c6_6c90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let this: Ptr<BhkWorld> = e.new_object();
            let hk_world = e.mem.alloc(0x304);
            e.mem.set_f32(hk_world + 0x1e4, 0.25);
            e.mem.set_f32(hk_world + 0x1e8, 0.75);
            constructor_doubles(e, hk_world, 0x0900_00f0);
            e.set_global(GLOBAL_WORLD_COUNT, 4u32);
            e.set_global(0x0126_7b38, 3.0f32);
            for lane in 0..4 {
                e.mem
                    .set_f32(GLOBAL_ZERO_VECTOR + lane * 4, lane as f32 + 1.0);
            }
            let blocks: Vec<u32> = (0..5).map(|_| e.mem.alloc(12000)).collect();
            let sizes = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
            let seen_sizes = sizes.clone();
            let mut next = 0;
            let handed = blocks.clone();
            e.register_double(HEAP_ALLOC, move |_, a| {
                seen_sizes.borrow_mut().push(a[1]);
                next += 1;
                ret(handed[next - 1])
            });
            let cinfo = Ptr::<()>::new(0x0900_0000);
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_get_viewer_strings() {
        Diff::new(entry!(
            0x00c6_9240,
            world_ops::bhkworld::bhk_world_get_viewer_strings(Ptr<BhkWorld>, Ptr)
        ))
        .goes_by_address(&[0x00c8_78c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let this: Ptr<BhkWorld> = e.new_object();
            e.set(this, BhkWorld::bEnabled, true);
            e.set(this, BhkWorld::pDebugger, Ptr::new(0x0700_0000));
            e.mem.set_u32(0x0126_7824, 0x0abc_0001);
            let counters = [
                0x0126_77a4u32,
                0x0126_8154,
                0x0126_8188,
                0x0126_81fc,
                0x0126_81bc,
                0x0126_80f8,
                0x0126_8238,
                0x0126_8654,
            ];
            for (i, counter) in counters.into_iter().enumerate() {
                e.mem.set_u32(counter, 100 + i as u32);
            }

            let strings = e.mem.alloc(0x20);
            e.mem.set_u16(strings + 8, 2);
            e.mem.set_u16(strings + 0xa, 0);
            e.mem.set_u16(strings + 0xe, 4);
            quiet(e, &[0x00c8_78c0]);
            e.register_double(0x00a7_d330, |_, _a| ret(0x1000));
            e.register_double(0x00a7_d370, |_, a| ret(a[0] ^ (a[1] & 0xff)));
            e.register_double(0x00a7_d510, |_, a| ret(a[0] + a[1]));
            let pushed = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
            let seen_pushed = pushed.clone();
            e.register_double(0x0096_ae90, move |e, a| {
                seen_pushed.borrow_mut().push((a[1], e.mem.u32(a[2])));
                let count = e.mem.u16(a[0] + 0xa) + 1;
                e.mem.set_u16(a[0] + 0xa, count);
                Ret::default()
            });
            let grown = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
            let seen_grown = grown.clone();
            e.register_double(0x0096_ad30, move |e, a| {
                seen_grown.borrow_mut().push(a[1]);
                let capacity = e.mem.u16(a[0] + 8) + 4;
                e.mem.set_u16(a[0] + 8, capacity);
                Ret::default()
            });

            e.mem.set_u8(this.addr() + BhkWorld::bEnabled.off, 2);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn remove_action_updates_the_list_then_queues_or_removes() {
        Diff::new(entry!(
            0x00c6_9580,
            world_ops::bhkworld::remove_action_updates_the_list_then_queues_or_removes(
                Ptr<BhkWorld>,
                Ptr,
            )
                -> bool
        ))
        .goes_by_address(&[0x00c6_8f50, 0x00c9_7f50])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            interlocked_doubles(e);
            let _tls = scope_marker(e);
            let world = 0x0500_0000;
            let this = world_with(e, world);
            let reference = counted_object(e, 0x0400_e000, 0x0400_e100);
            let action = e.mem.alloc(0x20);
            e.mem.set_u32(action + 0x10, reference);
            let array = e.mem.alloc(0x400);
            e.set(this, BhkWorld::pActionBatch, Ptr::new(array));

            e.mem.set_u32(this.addr() + 0x90, reference);
            e.mem.set_u32(reference + 4, 1);
            quiet(
                e,
                &[0x0400_e100, HAVOK_ADD_REFERENCE, 0x00c9_7f50, HEAP_FREE],
            );

            args![this, action].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_add_objects_and_move_controller() {
        Diff::new(entry!(
            0x00c6_9960,
            world_ops::bhkworld::bhk_world_add_objects_and_move_controller(
                Ptr<BhkWorld>,
                Ptr,
                Ptr,
            ) -> bool
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let f = move_fixture(e, false);
            let _scope = scope_marker(e);
            let this = f.this;
            args![this, 0u32, f.other].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_update_actions() {
        Diff::new(entry!(
            0x00c6_a540,
            world_ops::bhkworld::bhk_world_update_actions(Ptr<BhkWorld>, f32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = world_with(e, 0);
            interlocked_doubles(e);
            quiet(e, &[HEAP_FREE]);
            e.register_double(0x0400_d0f0, |_, _| ret(0x0500_0000));
            e.register_double(0x0400_d0f4, |_, _| Ret::default());
            e.register_double(0x0400_d0f8, |_, _| ret(0));
            let live = e.mem.alloc(0x20);
            let dead = e.mem.alloc(0x20);

            let delete = e.mem.alloc(8);
            e.mem.set_u32(delete, 0);
            vtable_at(
                e,
                0x0400_d000,
                &[(0x94, 0x0400_d0f0), (0xc4, 0x0400_d0f4), (4, 0x0400_d0fc)],
            );
            vtable_at(
                e,
                0x0400_d400,
                &[(0x94, 0x0400_d0f8), (0xc4, 0x0400_d0f4), (4, 0x0400_d0fc)],
            );
            e.register_double(0x0400_d0fc, move |e, _a| {
                let n = e.mem.u32(delete);
                e.mem.set_u32(delete, n + 1);

                Ret::default()
            });
            e.mem.set_u32(live, 0x0400_d000);
            e.mem.set_u32(live + 4, 1);
            e.mem.set_u32(dead, 0x0400_d400);
            e.mem.set_u32(dead + 4, 1);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, dead);
            e.mem.set_u32(this.addr() + 0x90, live);
            e.mem.set_u32(this.addr() + 0x94, second);

            args![this, 0.25f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_set_visual_debugger() {
        Diff::new(entry!(
            0x00c6_a640,
            world_ops::bhkworld::bhk_world_set_visual_debugger(Ptr<BhkWorld>, u8)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00cd_25d0,
            0x00c9_0940,
            0x00cd_1780,
            0x00cd_0d00,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = 0x0500_0000;
            let this = world_with(e, world);
            let _scope = scope_marker(e);
            let (_, _record) = allocator_with_log(e);
            quiet(
                e,
                &[
                    PHYSICS_REGISTER_PROCESSES,
                    VISUAL_DEBUGGER_SERVE,
                    HAVOK_RELEASE,
                ],
            );
            e.register_double(PHYSICS_CONTEXT_CREATE, |_, a| ret(a[0]));

            e.register_double(PHYSICS_CONTEXT_ADD_WORLD, move |e, a| {
                e.mem.set_u32(0x0126_9000, a[0]);
                Ret::default()
            });
            e.register_double(ARRAY_GROW, |e, a| {
                let data = e.mem.alloc(16);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            e.register_double(VISUAL_DEBUGGER_CREATE, |e, a| {
                let _entry = e.mem.u32(e.mem.u32(a[1]));

                ret(a[0])
            });

            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_deactivate_all_islands() {
        Diff::new(entry!(
            0x00c6_a870,
            world_ops::bhkworld::bhk_world_deactivate_all_islands(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_5420])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = e.mem.alloc(0x100);
            let this = world_with(e, world);
            let (_, _record) = allocator_with_log(e);
            e.set_global(GLOBAL_TOLERANCE, 0.001f32);
            for lane in 0..4 {
                e.mem.set_u32(GLOBAL_ABSOLUTE_MASK + lane * 4, 0x7fff_ffff);
                e.mem.set_u32(GLOBAL_ZERO_VECTOR + lane * 4, 0);
            }
            let still_body = e.mem.alloc(0x200);
            let moving_body = e.mem.alloc(0x200);
            let spinning_body = e.mem.alloc(0x200);
            e.mem.set_f32(moving_body + 0x1b0, 1.0);
            e.mem.set_f32(spinning_body + 0x1c0 + 8, -2.0);
            let island = |e: &mut Engine, bodies: &[u32]| {
                let island = e.mem.alloc(0x60);
                let array = pointer_array(e, bodies);
                e.mem.set_u32(island + 0x48, array);
                e.mem.set_u32(island + 0x4c, bodies.len() as u32);
                island
            };
            let quiet_island = island(e, &[still_body, still_body]);
            let moving_island = island(e, &[still_body, moving_body]);
            let spinning_island = island(e, &[spinning_body]);
            let empty_island = island(e, &[]);
            let islands = pointer_array(
                e,
                &[quiet_island, moving_island, spinning_island, empty_island],
            );
            e.mem.set_u32(world + 0x28, islands);
            e.mem.set_u32(world + 0x2c, 4);
            quiet(e, &[CLEANUP_DIRTY_ISLANDS, MARK_ISLAND_INACTIVE]);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destructor_body_tears_the_world_down_in_order() {
        Diff::new(entry!(
            0x00c6_aca0,
            world_ops::bhkworld::destructor_body_tears_the_world_down_in_order(Ptr<BhkWorld>)
        ))
        .goes_by_address(&[
            0x00c8_76a0,
            0x00c6_7f20,
            0x00c6_8ae0,
            0x00c8_5750,
            0x00c8_77b0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _record) = dying_world(e);
            let _scope = scope_marker(e);
            e.set_global(GLOBAL_WORLD_COUNT, 5u32);
            let debugger = e.mem.alloc(0x10);
            e.set(this, BhkWorld::pDebugger, Ptr::new(debugger));

            vtable_at(e, 0x0400_9400, &[(0, 0x0400_94f0)]);
            let listener = e.mem.alloc(0x10);
            e.mem.set_u32(listener, 0x0400_9400);
            e.register_double(0x0400_94f0, move |_, _a| Ret::default());
            let listeners = pointer_array(e, &[listener, 0]);
            e.set(this, BhkWorld::entityListeners, Ptr::new(listeners));
            e.set(this, BhkWorld::entityListenerCount, 2);
            e.mem.set_u32(this.addr() + 0x78, 4);

            let colors = e.mem.alloc(0x20);
            e.set(this, BhkWorld::debugColorData, Ptr::new(colors));
            e.set(this, BhkWorld::debugColorCount, 2);
            e.mem.set_u32(this.addr() + 0x84, 3);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_scalar_deleting_destructor() {
        Diff::new(entry!(
            0x00c6_b070,
            world_ops::bhkworld::bhk_world_scalar_deleting_destructor(
                Ptr<BhkWorld>,
                u8,
            ) -> Ptr<BhkWorld>
        ))
        .goes_by_address(&[0x00c6_aca0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _) = dying_world(e);

            e.mem.set_u8(this.addr() - 1, 5);

            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_add() {
        Diff::new(entry!(
            0x00c6_b0a0,
            world_ops::bhkworld::bhk_world_add(Ptr<BhkWorld>, Ptr)
        ))
        .goes_by_address(&[0x00c9_14d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _world) = adding_world(e, false);
            let (entity, _owner) = entity_with_owner(e, 0);

            args![this, entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_add_ov2() {
        Diff::new(entry!(
            0x00c6_b320,
            world_ops::bhkworld::bhk_world_add_ov2(Ptr<BhkWorld>, Ptr)
        ))
        .goes_by_address(&[0x00c9_7d30])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _world) = adding_world(e, false);
            let constraint = e.mem.alloc(0x40);
            let first = e.mem.alloc(0xd0);
            let second = e.mem.alloc(0xd0);
            e.mem.set_u32(constraint + 0x14, first);
            e.mem.set_u32(constraint + 0x18, second);
            e.mem.set_u32(first + 0xcc, 1);
            e.mem.set_u32(second + 0xcc, 1);

            args![this, constraint].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_add_ov3() {
        Diff::new(entry!(
            0x00c6_b3c0,
            world_ops::bhkworld::bhk_world_add_ov3(Ptr<BhkWorld>, Ptr)
        ))
        .goes_by_address(&[0x00c9_7370, 0x00c6_8b50])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _world) = adding_world(e, false);
            let _scope = scope_marker(e);
            interlocked_doubles(e);
            let inner = e.mem.alloc(0x20);
            e.mem.set_u32(inner + 4, 1);
            let action = e.mem.alloc(0x40);
            e.mem.set_u32(action + 0x10, inner);

            args![this, action].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkreferencedobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{world_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const LOCK_RECORD: u32 = 0x0126_81d4;
    const LOCK_TLS_INDEX: u32 = 0x0126_81d8;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TLS_SET_VALUE: u32 = 0x00fd_f04c;
    const LOCK: u32 = 0x0900_0000;
    fn install_imports(e: &mut Engine) -> (Rc<RefCell<u32>>, CallLog) {
        let slot = Rc::new(RefCell::new(0u32));
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let (s, l) = (Rc::clone(&slot), Rc::clone(&log));
        e.register_double(TLS_GET_VALUE, move |_, a| {
            l.borrow_mut().push((TLS_GET_VALUE, a[0]));
            Ret {
                eax: *s.borrow(),
                ..Ret::default()
            }
        });
        let (s, l) = (Rc::clone(&slot), Rc::clone(&log));
        e.register_double(TLS_SET_VALUE, move |_, a| {
            l.borrow_mut().push((TLS_SET_VALUE, a[1]));
            *s.borrow_mut() = a[1];
            Ret::default()
        });
        for import in [ENTER_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION] {
            let l = Rc::clone(&log);
            e.register_double(import, move |_, a| {
                l.borrow_mut().push((import, a[0]));
                Ret::default()
            });
        }
        (slot, log)
    }
    fn object(e: &mut Engine, size: u16, count: u16) -> (u32, Rc<RefCell<Vec<u32>>>) {
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable, DESTRUCTOR_DOUBLE);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        e.mem.set_u16(object + 4, size);
        e.mem.set_u16(object + 6, count);
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&log);
        e.register_double(DESTRUCTOR_DOUBLE, move |_, a| {
            l.borrow_mut().extend_from_slice(a);
            Ret::default()
        });
        (object, log)
    }
    type CallLog = crate::Observations<(u32, u32)>;
    const DESTRUCTOR_DOUBLE: u32 = 0x0900_0100;
    fn add_references_objects(e: &mut Engine) -> (u32, u32, u32) {
        let (first, _) = object(e, 0x20, 1);
        let (second, _) = object(e, 0x20, 7);

        let array = e.mem.alloc(0x20);
        e.mem.set_u32(array, first);
        e.mem.set_u32(array + 8, second);
        (array, first, second)
    }
    #[test]
    fn add_reference_locks_only_when_enabled_and_not_owner() {
        Diff::new(entry!(
            0x00c9_0510,
            world_ops::hkreferencedobject::add_reference_locks_only_when_enabled_and_not_owner(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(LOCK, 0x100);
            e.mem.set_u32(LOCK_RECORD, LOCK);
            e.mem.set_u32(LOCK_TLS_INDEX, 3);

            let (_, _log) = install_imports(e);
            let (obj, _) = object(e, 0x20, 1);
            args![obj].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn remove_reference_destroys_the_last_reference_without_locking() {
        Diff::new(entry!(0x00c9_05b0, world_ops::hkreferencedobject::remove_reference_destroys_the_last_reference_without_locking(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.map(LOCK, 0x100);
        e.mem.set_u32(LOCK_RECORD, LOCK);
        e.mem.set_u32(LOCK_TLS_INDEX, 3);

        let (_, _log) = install_imports(e);
        e.mem.set_u32(LOCK + 8, 1);
        let (obj, _destroyed) = object(e, 0x20, 1);
args![obj].to_vec()
}).run().assert_same();
    }

    #[test]
    fn add_references() {
        Diff::new(entry!(
            0x00c9_0670,
            world_ops::hkreferencedobject::add_references(Ptr, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(LOCK, 0x100);
            e.mem.set_u32(LOCK_RECORD, LOCK);
            e.mem.set_u32(LOCK_TLS_INDEX, 3);

            let (_, _log) = install_imports(e);
            let (array, _first, _second) = add_references_objects(e);
            args![array, 2u32, 8u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdataobjectdict {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_ops;
    use engine_typed::havok::world_ops::hkdataobjectdict::{multi_map, tracker};
    use engine_typed::havok::world_ops::layouts::{
        ArrayOfTuplesImplementation, HkDataClassDict, HkDataObjectDict, HkDataWorldDict,
        ObjectTracker,
    };
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    pub const ADD_REFERENCE: u32 = 0x00c9_0510;
    pub const ARRAY_GROW: u32 = 0x00c9_0940;
    pub const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    pub const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub const MEM_COPY: u32 = 0x00cb_1260;
    pub const MEM_SET: u32 = 0x00ec_61c0;
    pub const POINTER_MAP_AFTER_CLEAR: u32 = 0x00a2_9680;
    pub const POINTER_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    pub const POINTER_MAP_FIND_KEY: u32 = 0x00cb_18f0;
    pub const POINTER_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    pub const POINTER_MAP_REMOVE: u32 = 0x00cb_19b0;
    pub const POINTER_MAP_RESET: u32 = 0x00cb_1a60;
    pub const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    pub const STRING_DUP: u32 = 0x00cb_1410;
    pub const STRING_FREE: u32 = 0x00cb_13c0;
    pub const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
    pub const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;
    pub const STRING_MAP_FIND_ITERATOR: u32 = 0x00d8_7580;
    pub const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;
    pub const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;
    pub const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;
    pub const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
    pub const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
    pub const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;
    pub const STRING_MAP_REMOVE: u32 = 0x00d8_7820;
    fn basics(e: &mut Engine) -> (u32, u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 8, FREE);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let temp_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(temp_vtable + 0xc, TEMP_ALLOCATE);
        e.mem.set_u32(temp_vtable + 0x10, TEMP_BUFFER_FREE);
        let temp_allocator = e.mem.alloc(8);
        e.mem.set_u32(temp_allocator, temp_vtable);
        let stack = e.mem.alloc(0x2000);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, stack);
        e.mem.set_u32(block + 0xc, temp_allocator);
        e.mem.set_u32(block + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(block));
        e.register(ALLOCATE, |e, a| ret(e.mem.alloc(a[1])));
        e.register(TEMP_ALLOCATE, |e, a| {
            let wanted = e.mem.u32(a[1]);
            ret(e.mem.alloc(wanted))
        });
        for address in [FREE, BUFFER_FREE, TEMP_BUFFER_FREE] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(ARRAY_GROW, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
            grow(e, a[1], a[2], (capacity * 2).max(4));
            Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[3], a[2]);
            Ret::default()
        });
        e.register(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            ret(a[0])
        });
        e.register(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            ret(a[0])
        });
        e.register(STRING_DUP, |e, a| {
            let copy = read_text(e, a[0]);
            ret(text(e, &copy))
        });
        for address in [STRING_FREE, ADD_REFERENCE, REMOVE_REFERENCE] {
            e.register(address, |_, _| Ret::default());
        }
        (block, allocator, stack)
    }
    fn member_world(e: &mut Engine) -> (u32, u32, u32, u32, u32, u32, u32) {
        let maps = string_maps(e);
        pointer_maps(e);
        let (world, tracker) = make_world_with_maps(e);
        let (a, b) = (text(e, "A"), text(e, "B"));
        put_entry(&maps, tracker + 0x4c, "A", a, a);
        put_entry(&maps, tracker + 0x4c, "B", b, b);
        let class = class_dict(e, world, &[(a, 0, 8), (b, 0, 8)]);
        let cname = text(e, "C");
        put_entry(&maps, tracker, "C", cname, class);
        e.register_double(DATA_CLASS_GET_NAME, move |_, _| ret(cname));
        let object = dict_object(e, class, &[(b, 0), (a, 0)]);
        chain_add(e, tracker + tracker::OBJECT_MAP, class, object);
        let array = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x10);
        let (first, second) = (e.mem.alloc(0x10), e.mem.alloc(0x10));
        e.mem.set_u32(first + 8, 2);
        e.mem.set_u32(second + 8, 2);
        e.mem.set_u32(records, a);
        e.mem.set_u32(records + 4, first);
        e.mem.set_u32(records + 8, b);
        e.mem.set_u32(records + 0xc, second);
        e.mem.set_u32(array + 0xc, records);
        e.mem.set_u32(array + 0x10, 2);
        chain_add(e, tracker + tracker::ARRAY_MAP, class, array);
        let handle = e.mem.alloc(4);
        e.mem.set_u32(handle, class);
        (world, class, object, array, a, b, handle)
    }
    fn text(e: &mut Engine, text: &str) -> u32 {
        let block = e.mem.alloc(text.len() as u32 + 1);
        for (i, byte) in text.bytes().enumerate() {
            e.mem.set_u8(block + i as u32, byte);
        }
        block
    }
    const ALLOCATE: u32 = 0x0900_e004;
    const BUFFER_FREE: u32 = 0x0900_e010;
    const FREE: u32 = 0x0900_e008;
    const TEMP_ALLOCATE: u32 = 0x0900_e10c;
    const TEMP_BUFFER_FREE: u32 = 0x0900_e110;
    fn chain_add(e: &mut Engine, multi: u32, key: u32, value: u32) {
        let entries = e.mem.u32(multi);
        let size = e.mem.u32(multi + 4);
        e.mem.set_u32(entries + size * 8, value);
        e.mem.set_i32(entries + size * 8 + 4, -1);
        e.mem.set_u32(multi + 4, size + 1);
        let map = multi + multi_map::MAP;
        let table = e.mem.u32(map);
        match table_find(e, map, key) {
            None => {
                let slot = (0..MAP_SLOTS)
                    .find(|slot| e.mem.u32(table + slot * 8) == 0)
                    .expect("a free slot");
                e.mem.set_u32(table + slot * 8, key);
                e.mem.set_u32(table + slot * 8 + 4, size);
            }
            Some(slot) => {
                let mut index = e.mem.u32(table + slot * 8 + 4);
                while e.mem.i32(entries + index * 8 + 4) != -1 {
                    index = e.mem.i32(entries + index * 8 + 4) as u32;
                }
                e.mem.set_u32(entries + index * 8 + 4, size);
            }
        }
    }
    fn class_dict(e: &mut Engine, world: u32, members: &[(u32, u32, u32)]) -> u32 {
        let class = e.mem.alloc(0x40);
        e.mem.set_u32(class + 8, 1);
        e.mem.set_u32(class + 0xc, world);

        let data = e.mem.alloc(0x18 + 0x18 * members.len().max(1) as u32) + 0x18;
        for (i, (name, handle, member_type)) in members.iter().enumerate() {
            let record = data + 0x18 * i as u32;
            e.mem.set_u32(record, *name);
            e.mem.set_u32(record + 4, *handle);
            e.mem.set_u32(record + 0x10, *member_type);
        }
        e.mem.set_u32(class + 0x28, data);
        e.mem.set_u32(class + 0x2c, members.len() as u32);
        e.mem.set_u32(class + 0x30, members.len().max(1) as u32);
        class
    }
    fn dict_object(e: &mut Engine, class: u32, records: &[(u32, u32)]) -> u32 {
        let object = e.mem.alloc(0x1c);
        e.mem.set_u32(object + 8, 1);
        e.mem.set_u32(object + 0xc, class);
        let data = e.mem.alloc(0x10 * records.len().max(1) as u32);
        for (i, (name, value)) in records.iter().enumerate() {
            e.mem.set_u32(data + 0x10 * i as u32, *name);
            e.mem.set_u32(data + 0x10 * i as u32 + 8, *value);
        }
        e.mem.set_u32(object + 0x10, data);
        e.mem.set_u32(object + 0x14, records.len() as u32);
        e.mem.set_u32(object + 0x18, records.len().max(1) as u32);
        object
    }
    fn grow(e: &mut Engine, array: u32, element_size: u32, capacity: u32) {
        let data = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let block = e.mem.alloc(capacity * element_size);
        for i in 0..size * element_size {
            let byte = e.mem.u8(data + i);
            e.mem.set_u8(block + i, byte);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, capacity);
    }
    fn make_world_with_maps(e: &mut Engine) -> (u32, u32) {
        let (world, tracker) = make_world(e);
        multi_map_at(e, tracker + tracker::DERIVED_MAP);
        multi_map_at(e, tracker + tracker::OBJECT_MAP);
        multi_map_at(e, tracker + tracker::ARRAY_MAP);
        (world, tracker)
    }
    fn pointer_maps(e: &mut Engine) {
        e.register(POINTER_MAP_GET_WITH_DEFAULT, |e, a| {
            match table_find(e, a[0], a[1]) {
                Some(slot) => ret(e.mem.u32(e.mem.u32(a[0]) + slot * 8 + 4)),
                None => ret(a[2]),
            }
        });
        e.register(POINTER_MAP_FIND_KEY, |e, a| {
            ret(table_find(e, a[0], a[1]).unwrap_or(MAP_SLOTS))
        });
        e.register(POINTER_MAP_REMOVE, |e, a| {
            let table = e.mem.u32(a[0]);
            e.mem.set_u32(table + a[1] * 8, 0);
            Ret::default()
        });
        for address in [
            POINTER_MAP_RESET,
            POINTER_MAP_CLEAR_AND_DEALLOCATE,
            POINTER_MAP_AFTER_CLEAR,
        ] {
            e.register(address, |_, _| Ret::default());
        }
    }
    fn put_entry(maps: &StringMaps, map: u32, key: &str, pointer: u32, value: u32) {
        maps.borrow_mut()
            .entry(map)
            .or_default()
            .push((key.to_string(), pointer, value));
    }
    fn read_text(e: &Engine, address: u32) -> String {
        let mut out = String::new();
        let mut at = address;
        while e.mem.u8(at) != 0 {
            out.push(char::from(e.mem.u8(at)));
            at += 1;
        }
        out
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn string_maps(e: &mut Engine) -> StringMaps {
        let state: StringMaps = Rc::default();
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |e, a| {
            let key = read_text(e, a[1]);
            let found = maps
                .borrow()
                .get(&a[0])
                .and_then(|m| m.iter().find(|entry| entry.0 == key).map(|entry| entry.2));
            ret(found.unwrap_or(a[2]))
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_INSERT, move |e, a| {
            let key = read_text(e, a[1]);
            let mut maps = maps.borrow_mut();
            let entries = maps.entry(a[0]).or_default();
            match entries.iter_mut().find(|entry| entry.0 == key) {
                Some(entry) => {
                    entry.1 = a[1];
                    entry.2 = a[2];
                }
                None => entries.push((key, a[1], a[2])),
            }
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_REMOVE, move |e, a| {
            let key = read_text(e, a[1]);
            if let Some(entries) = maps.borrow_mut().get_mut(&a[0]) {
                entries.retain(|entry| entry.0 != key);
            }
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_FIND_ITERATOR, move |e, a| {
            let key = read_text(e, a[1]);
            let maps = maps.borrow();
            let entries = maps.get(&a[0]);
            let position = entries.and_then(|m| m.iter().position(|entry| entry.0 == key));
            ret(position.unwrap_or(entries.map_or(0, Vec::len)) as u32)
        });
        e.register(STRING_MAP_GET_ITERATOR, |_, _| ret(0));
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_IS_VALID, move |e, a| {
            let length = maps.borrow().get(&a[0]).map_or(0, Vec::len);
            e.mem.set_u8(a[1], u8::from((a[2] as usize) < length));
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_GET_VALUE, move |_, a| {
            ret(maps.borrow()[&a[0]][a[1] as usize].2)
        });
        e.register(STRING_MAP_GET_NEXT, |_, a| ret(a[1] + 1));
        for address in [STRING_MAP_CONSTRUCT, STRING_MAP_DESTRUCT] {
            e.register(address, |_, _| Ret::default());
        }
        state
    }
    const MAP_SLOTS: u32 = 16;
    type StringMaps = Rc<RefCell<HashMap<u32, Vec<(String, u32, u32)>>>>;
    fn make_world(e: &mut Engine) -> (u32, u32) {
        let world = e.mem.alloc(0x0c);
        let tracker = e.mem.alloc(0x88);
        e.mem.set_u32(world + 8, tracker);
        (world, tracker)
    }
    fn multi_map_at(e: &mut Engine, at: u32) {
        let entries = e.mem.alloc(0x100);
        e.mem.set_u32(at, entries);
        e.mem.set_u32(at + 4, 0);
        e.mem.set_u32(at + 8, 32);
        let table = e.mem.alloc(8 * MAP_SLOTS);
        e.mem.set_u32(at + multi_map::MAP, table);
        e.mem.set_i32(at + multi_map::FREE_HEAD, -1);
    }
    fn table_find(e: &Engine, map: u32, key: u32) -> Option<u32> {
        let table = e.mem.u32(map);
        if key == 0 {
            return None;
        }
        (0..MAP_SLOTS).find(|slot| e.mem.u32(table + slot * 8) == key)
    }
    pub const ERROR_REPORTER: u32 = 0x0126_8360;
    pub const OSTREAM_CONSTRUCT: u32 = 0x00cb_1600;
    pub const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
    pub const OSTREAM_WRITE_INT: u32 = 0x00cc_0280;
    pub const OSTREAM_WRITE_STRING: u32 = 0x00cc_01c0;
    const SLOT_B: u32 = 0x0900_b004;
    const SLOT_C: u32 = 0x0900_b008;
    fn named_object(e: &mut Engine, size: u32, name: u32, refs: u32) -> u32 {
        e.register_double(SLOT_A, move |_, _| ret(name));
        let object = object_with(e, size, &[(8, SLOT_A)]);
        e.mem.set_u32(object + 8, refs);
        object
    }
    fn object_with(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in (0..0x80).step_by(4) {
            e.mem.set_u32(vtable + slot, ANY_SLOT);
        }
        e.register(ANY_SLOT, |_, _| Ret::default());
        for &(slot, target) in slots {
            e.mem.set_u32(vtable + slot, target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }
    const ANY_SLOT: u32 = 0x0900_f000;
    const SLOT_A: u32 = 0x0900_b000;
    pub const MULTI_MAP_INSERT: u32 = 0x00dc_9ec0;
    const SLOT_D: u32 = 0x0900_b00c;
    fn record_inserts(e: &mut Engine) -> Rc<RefCell<Vec<[u32; 3]>>> {
        let seen: Rc<RefCell<Vec<[u32; 3]>>> = Rc::default();
        let record = Rc::clone(&seen);
        e.register_double(MULTI_MAP_INSERT, move |e, a| {
            record.borrow_mut().push([a[0], a[1], e.mem.u32(a[2])]);
            Ret::default()
        });
        seen
    }
    pub const UID_FROM_CLASS_VERSION_CACHE: u32 = 0x00dc_8d20;
    fn class_with_slots(e: &mut Engine, world: u32, slots: &[(u32, u32)]) -> u32 {
        let class = class_dict(e, world, &[]);
        let prototype = object_with(e, 8, slots);
        let vtable = e.mem.u32(prototype);
        e.mem.set_u32(class, vtable);
        class
    }
    fn handle_doubles(e: &mut Engine) {
        e.register(UID_FROM_CLASS_VERSION_CACHE, |_, a| ret(a[1]));
    }
    pub const MULTI_MAP_CONSTRUCT: u32 = 0x00dc_9e70;
    fn class_vtable_for_new_classes(e: &mut Engine) {
        e.mem.set_u32(0x010d_73c8 + 8, 0x00dc_ac10);
        e.mem.set_u32(0x010d_73c8 + 0x10, SLOT_D);
        e.register(SLOT_D, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    }
    pub const CLASS_MEMBER_ACCESSOR_AS_CSTRING: u32 = 0x00d8_7220;
    pub const CLASS_MEMBER_ACCESSOR_CONSTRUCT: u32 = 0x00d8_71a0;
    pub const DATA_OBJECT_TYPE_NAME: u32 = 0x011b_7bfc;
    pub const HK_CLASS_GET_ATTRIBUTE: u32 = 0x00d4_7260;
    pub const HK_CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;
    pub const HK_CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;
    pub const HK_CLASS_GET_NAME: u32 = 0x00d4_6d40;
    pub const HK_CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;
    pub const HK_CLASS_GET_PARENT: u32 = 0x00d4_6d50;
    pub const HK_CLASS_MEMBER_GET_ATTRIBUTE: u32 = 0x00d8_6960;
    pub const HK_CLASS_MEMBER_GET_CLASS: u32 = 0x00d8_6920;
    pub const HK_CLASS_MEMBER_GET_CSTYLE_ARRAY_SIZE: u32 = 0x00d8_6940;
    pub const TYPE_FROM_MEMBER_TYPE: u32 = 0x00dc_1c50;
    fn wrap_doubles(e: &mut Engine) -> (u32, Vec<u32>, u32, StringMaps) {
        basics(e);
        let maps = string_maps(e);
        handle_doubles(e);
        class_vtable_for_new_classes(e);
        record_inserts(e);
        let (world, _) = make_world_with_maps(e);
        let hk_class = e.mem.alloc(0x10);
        let mut members = Vec::new();
        for (i, flags) in [0x400u16, 0, 0, 0, 0].into_iter().enumerate() {
            let member = e.mem.alloc(0x20);
            let name = text(e, &format!("m{i}"));
            e.mem.set_u32(member, name);
            e.mem.set_u8(member + 0xc, 2 + i as u8);
            e.mem.set_u8(member + 0xd, 20 + i as u8);
            e.mem.set_u16(member + 0x10, flags);
            members.push(member);
        }
        let member_classes = [0, 0, 0xc2, 0xc3, 0xc4];
        let classes: Vec<(u32, u32)> = members.iter().copied().zip(member_classes).collect();
        e.register_double(HK_CLASS_MEMBER_GET_CLASS, move |_, a| {
            ret(classes.iter().find(|m| m.0 == a[0]).map_or(0, |m| m.1))
        });
        let list = members.clone();
        e.register_double(HK_CLASS_GET_DECLARED_MEMBER, move |_, a| {
            ret(list[a[1] as usize])
        });
        let list = members.clone();
        e.register_double(HK_CLASS_MEMBER_GET_CSTYLE_ARRAY_SIZE, move |_, a| {
            ret(100 + list.iter().position(|m| *m == a[0]).unwrap() as u32)
        });
        e.register(TYPE_FROM_MEMBER_TYPE, |_, a| ret(a[0] * 0x100 + a[1]));
        let member_two = members[2];
        e.register_double(HK_CLASS_MEMBER_GET_ATTRIBUTE, move |_, a| {
            ret(if a[0] == member_two { 0xa2 } else { 0 })
        });
        e.register(HK_CLASS_GET_ATTRIBUTE, |_, a| {
            ret(if a[0] == 0xc3 { 0xa3 } else { 0 })
        });
        e.register(CLASS_MEMBER_ACCESSOR_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let holders: Vec<(u32, u32)> = [(0xa2, "Attr2"), (0xa3, "Attr3")]
            .into_iter()
            .map(|(attribute, name)| {
                let holder = e.mem.alloc(4);
                let pointer = text(e, name);
                e.mem.set_u32(holder, pointer);
                (attribute, holder)
            })
            .collect();
        e.register_double(CLASS_MEMBER_ACCESSOR_AS_CSTRING, move |e, a| {
            let attribute = e.mem.u32(a[0]);
            ret(holders.iter().find(|h| h.0 == attribute).unwrap().1)
        });
        let class_names: Vec<(u32, u32)> = [(hk_class, "Wrapped"), (0xc4, "Plain4")]
            .into_iter()
            .map(|(class, name)| (class, text(e, name)))
            .collect();
        e.register_double(HK_CLASS_GET_NAME, move |_, a| {
            ret(class_names.iter().find(|c| c.0 == a[0]).map_or(0, |c| c.1))
        });
        e.register(HK_CLASS_GET_DESCRIBED_VERSION, |_, _| ret(6));
        e.register(HK_CLASS_GET_PARENT, |_, _| ret(0));
        e.register(HK_CLASS_GET_NUM_DECLARED_MEMBERS, |_, _| ret(5));
        e.mem.set_u32(DATA_OBJECT_TYPE_NAME, 0x7e57);
        (hk_class, members, world, maps)
    }
    fn world_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> (u32, u32) {
        let (_, tracker) = make_world(e);
        let world = object_with(e, 0x0c, slots);
        e.mem.set_u32(world + 8, tracker);
        (world, tracker)
    }
    pub const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;
    pub const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;
    fn tracked_class(
        e: &mut Engine,
        tracker: u32,
        maps: &StringMaps,
        label: &str,
        parent: u32,
    ) -> u32 {
        e.register(SLOT_A, |e, a| ret(e.mem.u32(a[0] + 0x30)));
        e.register(SLOT_D, |e, a| ret(e.mem.u32(a[0] + 0x18)));
        e.register(SLOT_B, |_, _| Ret::default());
        let class = object_with(e, 0x40, &[(0, SLOT_B), (8, SLOT_A), (0x10, SLOT_D)]);
        let name = text(e, label);
        e.mem.set_u32(class + 8, 2);
        e.mem.set_u32(class + 0x18, parent);
        e.mem.set_u32(class + 0x30, name);
        put_entry(maps, tracker, label, name, class);
        class
    }

    fn array_init_empty(e: &mut Engine, array: u32) {
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
    }
    fn empty_array(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(0x10);
        array_init_empty(e, array);
        array
    }
    fn struct_array(e: &mut Engine, tracker: u32) -> u32 {
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(owner + 8, tracker);
        e.register_double(SLOT_A, move |_, _| ret(owner));
        let class = object_with(e, 0x40, &[(4, SLOT_A)]);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x18, class);
        e.mem.set_u32(this + 0x14, 0x8000_0000);
        this
    }
    fn router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        e.mem.set_u32(vtable + 0x10, BUF_FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router_block = e.mem.alloc(0x20);
        e.mem.set_u32(router_block + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router_block));
        e.register(FREE_SLOT, |_, _| Ret::default());
        e.register(BUF_FREE_SLOT, |_, _| Ret::default());
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[3], a[2]);
            Ret::default()
        });
        e.register(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            ret(a[0])
        });
        allocator
    }
    const BUF_FREE_SLOT: u32 = 0x0900_5010;
    const FREE_SLOT: u32 = 0x0900_5008;
    fn two_level_classes(e: &mut Engine) -> (u32, u32, u32, u32, Vec<u32>) {
        let maps = string_maps(e);
        let (world, tracker) = make_world(e);
        let names: Vec<u32> = ["p1", "p2", "c1"]
            .iter()
            .map(|name| {
                let pointer = text(e, name);
                put_entry(&maps, tracker + 0x4c, name, pointer, pointer);
                pointer
            })
            .collect();
        let handle = e.mem.alloc(0x10);
        let parent =
            class_with_methods(e, world, &[(names[0], handle, 1), (names[1], handle, 2)], 0);
        let child = class_with_methods(e, world, &[(names[2], handle, 3)], parent);
        (world, tracker, parent, child, names)
    }
    fn class_with_methods(
        e: &mut Engine,
        world: u32,
        members: &[(u32, u32, u32)],
        parent: u32,
    ) -> u32 {
        e.register(SLOT_C, |e, a| ret(e.mem.u32(a[0] + 0x2c)));
        let class = class_with_slots(e, world, &[(0x18, SLOT_C), (0x24, 0x00dc_ad80)]);
        let donor = class_dict(e, world, members);
        for offset in [0x28u32, 0x2c, 0x30] {
            let word = e.mem.u32(donor + offset);
            e.mem.set_u32(class + offset, word);
        }
        e.mem.set_u32(class + 0x18, parent);
        class
    }
    const SLOT_E: u32 = 0x0900_b010;
    fn struct_fixture(e: &mut Engine) -> (u32, u32, [u32; 2], [u32; 2]) {
        basics(e);
        let maps = string_maps(e);
        let (world, tracker) = make_world(e);
        let (a, b) = (text(e, "a"), text(e, "b"));
        put_entry(&maps, tracker + 0x4c, "a", a, a);
        put_entry(&maps, tracker + 0x4c, "b", b, b);
        let class = class_dict(e, world, &[]);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x18, class);
        let (first, second) = (stub_object(e, STUB_A, 0x20), stub_object(e, STUB_B, 0x20));
        let records = e.mem.alloc(0x10);
        for (i, (name, array)) in [(a, first), (b, second)].into_iter().enumerate() {
            e.mem.set_u32(records + 8 * i as u32, name);
            e.mem.set_u32(records + 8 * i as u32 + 4, array);
        }
        e.mem.set_u32(this + 0xc, records);
        e.mem.set_u32(this + 0x10, 2);
        e.mem.set_u32(this + 0x14, 2);
        let view = e.mem.alloc(0x14);
        e.mem.set_u32(view + 0xc, this);
        e.mem.set_u32(view + 0x10, 7);
        (this, view, [first, second], [a, b])
    }
    const STUB_A: u32 = 0x0910_0000;
    const STUB_B: u32 = 0x0910_1000;
    fn stub_object(e: &mut Engine, base: u32, size: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in (0..0x80).step_by(4) {
            e.mem.set_u32(vtable + slot, base + slot);
            e.register(base + slot, |_, _| ret(0x99));
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }
    fn read_fixture(e: &mut Engine, member_type: u32, extra: u32) -> u32 {
        basics(e);
        e.register(SLOT_A, |_, _| ret(0xc1a5));
        e.register(SLOT_E, |_, _| Ret::default());
        e.mem.set_u32(0x010d_707c + 0x10, SLOT_E);
        let world = object_with(e, 0x0c, &[(0x24, SLOT_A)]);
        let handle = e.mem.alloc(0x10);
        let kind = text(e, "K");
        e.mem.set_u32(handle + 8, kind);
        let class = class_dict(e, world, &[(0xa0, handle, member_type)]);
        let record = e.mem.u32(class + 0x28);
        e.mem.set_u32(record + 0x14, extra);
        class
    }
    #[test]
    fn hk_data_world_dict_rename_class_member() {
        Diff::new(entry!(
            0x00dc_73f0,
            world_ops::hkdataobjectdict::hk_data_world_dict_rename_class_member(
                Ptr<HkDataWorldDict>,
                u32,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[
            0x00d8_7800,
            0x00cb_1410,
            0x00db_a680,
            0x00dc_92d0,
            0x00dc_9180,
            0x00c8_5750,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let (world, _class, _object, _array, _a, _b, handle) = member_world(e);
            let (raw_a, raw_z) = (text(e, "A"), text(e, "Z"));
            args![world, handle, raw_a, raw_z].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_dict_remove_class_member() {
        Diff::new(entry!(
            0x00dc_7600,
            world_ops::hkdataobjectdict::hk_data_world_dict_remove_class_member(
                Ptr<HkDataWorldDict>,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[
            0x00d8_7800,
            0x00db_a680,
            0x00dc_92d0,
            0x00dc_90f0,
            0x00dc_9180,
            0x00dc_8ea0,
            0x00dc_9470,
            0x00c8_5750,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let (world, _class, _object, _array, _, _b, handle) = member_world(e);
            let raw_a = text(e, "A");
            args![world, handle, raw_a].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn tracker_teardown_reports_objects_still_referenced_from_outside() {
        Diff::new(entry!(0x00dc_7750, world_ops::hkdataobjectdict::tracker_teardown_reports_objects_still_referenced_from_outside(Ptr<ObjectTracker>))).goes_by_address(&[0x00c8_5750,0x00dc_8fc0,0x00d8_7410,0x00d8_74b0,0x00d8_7440,0x00dc_8e30,0x00dc_9030,0x00d8_7480,0x00cb_1600,0x00cc_01c0,0x00cc_00e0,0x00dc_90a0,0x00cb_1a90,0x00d8_77d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let (_router, _, _stack) = basics(e);
        let maps = string_maps(e);
        pointer_maps(e);
        let (_, tracker) = make_world_with_maps(e);
        let class_name = text(e, "C");
        let class = named_object(e, 0x40, class_name, 2);
        put_entry(&maps, tracker, "C", class_name, class);
        e.register_double(SLOT_B, move |_, _| ret(class));
        let object = object_with(e, 0x1c, &[(8, SLOT_B)]);
        e.mem.set_u32(object + 8, 2);
        e.mem.set_u16(object + 6, 1);
        chain_add(e, tracker + tracker::OBJECT_MAP, class, object);
        e.register(SLOT_C, |_, _| Ret::default());
        let reporter = object_with(e, 0x10, &[(0xc, SLOT_C)]);
        e.mem.set_u32(ERROR_REPORTER, reporter);
        e.register(OSTREAM_CONSTRUCT, |_, _| Ret::default());
        e.register(OSTREAM_WRITE_STRING, |_, a| ret(a[0]));
        e.register(OSTREAM_WRITE_INT, |_, a| ret(a[0]));
        e.register(OSTREAM_DESTRUCT, |_, _| Ret::default());
args![tracker].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_data_world_dict_new_object() {
        Diff::new(entry!(
            0x00dc_7c40,
            world_ops::hkdataobjectdict::hk_data_world_dict_new_object(
                Ptr<HkDataWorldDict>,
                u32,
            ) -> u32
        ))
        .goes_by_address(&[0x00c8_5750, 0x00dc_9ec0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let (world, _tracker) = make_world(e);
            let seen: Rc<RefCell<Vec<[u32; 3]>>> = Rc::default();
            let record = Rc::clone(&seen);
            e.register_double(MULTI_MAP_INSERT, move |e, a| {
                record.borrow_mut().push([a[0], a[1], e.mem.u32(a[2])]);
                Ret::default()
            });

            e.register(SLOT_C, |_, _| ret(0x9999));
            e.mem.set_u32(0x010d_6ee4 + 8, SLOT_C);
            let class = e.mem.alloc(0x40);
            e.mem.set_u32(class + 8, 1);
            let handle = e.mem.alloc(4);
            e.mem.set_u32(handle, class);
            args![world, handle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_dict_set_class_parent() {
        Diff::new(entry!(
            0x00dc_7cc0,
            world_ops::hkdataobjectdict::hk_data_world_dict_set_class_parent(
                Ptr<HkDataWorldDict>,
                u32,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            pointer_maps(e);
            let (world, tracker) = make_world_with_maps(e);
            let derived_map = tracker + tracker::DERIVED_MAP;
            let _inserts = record_inserts(e);
            e.register_double(SLOT_B, |e, a| ret(e.mem.u32(a[0] + 0x18)));
            e.register(SLOT_D, |_, _| Ret::default());
            let old_parent = object_with(e, 0x40, &[(0, SLOT_D)]);
            e.mem.set_u32(old_parent + 8, 1);
            let new_parent = e.mem.alloc(0x40);
            e.mem.set_u32(new_parent + 8, 1);
            let class = object_with(e, 0x40, &[(0x10, SLOT_B)]);
            e.mem.set_u32(class + 0x18, old_parent);
            chain_add(e, derived_map, old_parent, class);
            let (handle, parent_handle) = (e.mem.alloc(4), e.mem.alloc(4));
            e.mem.set_u32(handle, class);
            e.mem.set_u32(parent_handle, new_parent);
            args![world, handle, parent_handle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_dict_add_class_member() {
        Diff::new(entry!(
            0x00dc_7d20,
            world_ops::hkdataobjectdict::hk_data_world_dict_add_class_member(
                Ptr<HkDataWorldDict>,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00d8_7800, 0x00dc_8d70, 0x00dc_9f20])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let maps = string_maps(e);
            handle_doubles(e);
            let (world, tracker) = make_world(e);
            let name = text(e, "m");
            put_entry(&maps, tracker + 0x4c, "m", name, name);
            e.register(SLOT_C, |_, _| ret(0xffff_ffff));
            let class = class_with_slots(e, world, &[(0x20, SLOT_C)]);
            let handle = e.mem.alloc(4);
            e.mem.set_u32(handle, class);
            let kind = text(e, "K");
            args![world, handle, name, 7u32, kind, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_dict_construct() {
        Diff::new(entry!(
            0x00dc_8030,
            world_ops::hkdataobjectdict::hk_data_world_dict_construct(
                Ptr<HkDataWorldDict>,
            )
                -> Ptr<HkDataWorldDict>
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (_, _allocator, _) = basics(e);
            e.register(STRING_MAP_CONSTRUCT, |_, _| Ret::default());
            e.register(MULTI_MAP_CONSTRUCT, |_, _| Ret::default());
            let world = e.mem.alloc(0x0c);
            args![world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_dict_new_class() {
        Diff::new(entry!(
            0x00dc_80c0,
            world_ops::hkdataobjectdict::hk_data_world_dict_new_class(
                Ptr<HkDataWorldDict>,
                u32,
            ) -> u32
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00dc_abb0,
            0x00d8_7800,
            0x00dc_a820,
            0x00cb_1410,
            0x00dc_8d70,
            0x00dc_9f20,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let maps = string_maps(e);
            handle_doubles(e);
            class_vtable_for_new_classes(e);
            let _inserts = record_inserts(e);
            let (world, tracker) = make_world_with_maps(e);
            let parent = e.mem.alloc(0x40);
            e.mem.set_u32(parent + 8, 1);
            let parent_name = text(e, "Par");
            put_entry(&maps, tracker, "Par", parent_name, parent);
            let (class_name, member_name, kind) = (text(e, "Cls"), text(e, "m1"), text(e, "K"));
            let members = e.mem.alloc(0x10);
            e.mem.set_u32(members, member_name);
            e.mem.set_u32(members + 4, 3);
            e.mem.set_u32(members + 8, 9);
            e.mem.set_u32(members + 0xc, kind);
            let description = e.mem.alloc(0x14);
            e.mem.set_u32(description, class_name);
            e.mem.set_u32(description + 4, 4);
            e.mem.set_u32(description + 8, parent_name);
            e.mem.set_u32(description + 0xc, members);
            e.mem.set_u32(description + 0x10, 1);
            args![world, description].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_dict_wrap_class() {
        Diff::new(entry!(
            0x00dc_8270,
            world_ops::hkdataobjectdict::hk_data_world_dict_wrap_class(
                Ptr<HkDataWorldDict>,
                u32,
            ) -> u32
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00d4_7120,
            0x00d4_6d40,
            0x00dc_abb0,
            0x00d4_6d50,
            0x00dc_a820,
            0x00d4_6f70,
            0x00d4_6f80,
            0x00d8_7800,
            0x00cb_1410,
            0x00d8_6940,
            0x00dc_9f20,
            0x00d8_6920,
            0x00dc_1c50,
            0x00d8_6960,
            0x00d8_71a0,
            0x00d8_7220,
            0x00dc_8d70,
            0x00d4_7260,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (hk_class, _members, world, _maps) = wrap_doubles(e);
            let _tracker = e.mem.u32(world + 8);
            args![world, hk_class].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_dict_copy_class_from_world() {
        Diff::new(entry!(
            0x00dc_85a0,
            world_ops::hkdataobjectdict::hk_data_world_dict_copy_class_from_world(
                Ptr<HkDataWorldDict>,
                u32,
                u32,
            )
                -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            e.register(SLOT_A, |_, _| ret(0xe1));
            let (world, _) = world_with_slots(e, &[(0x24, SLOT_A)]);
            let source = object_with(e, 8, &[]);
            let name = text(e, "Src");
            args![world, name, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_dict_remove_class() {
        Diff::new(entry!(
            0x00dc_8870,
            world_ops::hkdataobjectdict::hk_data_world_dict_remove_class(Ptr<HkDataWorldDict>, u32)
        ))
        .goes_by_address(&[0x00db_a650, 0x00db_a660, 0x00dc_bdd0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let maps = string_maps(e);
            pointer_maps(e);
            e.register(DATA_CLASS_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                ret(a[0])
            });
            e.register(DATA_CLASS_DESTRUCT, |_, _| Ret::default());
            let (world, tracker) = make_world_with_maps(e);
            let class = tracked_class(e, tracker, &maps, "Cls", 0);
            let handle = e.mem.alloc(4);
            e.mem.set_u32(handle, class);
            args![world, handle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn union_clear_array() {
        Diff::new(entry!(
            0x00dc_88c0,
            world_ops::hkdataobjectdict::union_clear_array(u32, u32, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            e.register(SLOT_B, |_, _| Ret::default());
            let object = object_with(e, 0x20, &[(0, SLOT_B)]);
            e.mem.set_u32(object + 8, 1);
            let values = e.mem.alloc(0x10);
            e.mem.set_u32(values, object);
            args![0x10u32, values, 2i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn array_of_tuples_implementation_deleting_destructor() {
        Diff::new(entry!(
            0x00dc_8cd0,
            world_ops::hkdataobjectdict::array_of_tuples_implementation_deleting_destructor(
                Ptr<ArrayOfTuplesImplementation>,
                u8,
            )
                -> Ptr<
                ArrayOfTuplesImplementation,
            >
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (_, _allocator, _) = basics(e);
            e.register(SLOT_B, |_, _| Ret::default());
            let elements = object_with(e, 0x20, &[(0, SLOT_B)]);
            e.mem.set_u32(elements + 8, 1);
            let tuples = e.mem.alloc(0x28);
            e.mem.set_u32(tuples + 0x20, elements);
            e.mem.set_u16(tuples + 4, 0x28);
            args![tuples, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn object_tracker_intern_class_name_handle() {
        Diff::new(entry!(0x00dc_8d70, world_ops::hkdataobjectdict::object_tracker_intern_class_name_handle(u32, u32, u32) -> u32)).goes_by_address(&[0x00d8_7800,0x00c8_5750,0x00dc_8d20]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let (_, _allocator, _) = basics(e);
        let _maps = string_maps(e);
        handle_doubles(e);
        let (_, tracker) = make_world(e);
        let name = text(e, "K");
        let out = e.mem.alloc(4);
args![tracker, out, name].to_vec()
}).run().assert_same();
    }

    #[test]
    fn struct_array_implementation_remove_member() {
        Diff::new(entry!(
            0x00dc_8ea0,
            world_ops::hkdataobjectdict::struct_array_implementation_remove_member(u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            e.register(SLOT_B, |_, _| Ret::default());
            let arrays: Vec<u32> = (0..3)
                .map(|_| {
                    let array = object_with(e, 0x20, &[(0, SLOT_B)]);
                    e.mem.set_u32(array + 8, 1);
                    array
                })
                .collect();
            let this = e.mem.alloc(0x20);
            let records = e.mem.alloc(0x18);
            for (i, array) in arrays.iter().enumerate() {
                e.mem.set_u32(records + 8 * i as u32, 0xa0 + i as u32);
                e.mem.set_u32(records + 8 * i as u32 + 4, *array);
            }
            e.mem.set_u32(this + 0xc, records);
            e.mem.set_u32(this + 0x10, 3);
            args![this, 0xa1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn object_tracker_get_tracked_struct_arrays() {
        Diff::new(entry!(
            0x00dc_9180,
            world_ops::hkdataobjectdict::object_tracker_get_tracked_struct_arrays(
                u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00dc_8e30, 0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            pointer_maps(e);
            let (_, tracker) = make_world_with_maps(e);
            let (array_map, derived_map) =
                (tracker + tracker::ARRAY_MAP, tracker + tracker::DERIVED_MAP);
            chain_add(e, array_map, 0xc1, 0x51);
            chain_add(e, array_map, 0xc1, 0x52);
            chain_add(e, derived_map, 0xc1, 0xc2);
            chain_add(e, array_map, 0xc2, 0x53);
            let out = empty_array(e);
            args![tracker, 0xc1u32, 1u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn object_tracker_find_tracked_objects_by_base() {
        Diff::new(entry!(
            0x00dc_92d0,
            world_ops::hkdataobjectdict::object_tracker_find_tracked_objects_by_base(
                u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00d8_7800, 0x00dc_8e30, 0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let maps = string_maps(e);
            pointer_maps(e);
            let (_, tracker) = make_world_with_maps(e);
            let name = text(e, "Foo");
            put_entry(&maps, tracker, "Foo", name, 0xc1);
            chain_add(e, tracker + tracker::OBJECT_MAP, 0xc1, 0x11);
            e.register(SLOT_A, |_, _| ret(2));
            e.register(SLOT_B, |_, a| ret(0xe0 + a[1]));
            let array = object_with(e, 0x20, &[(0x14, SLOT_A), (0x50, SLOT_B)]);
            chain_add(e, tracker + tracker::ARRAY_MAP, 0xc1, array);
            let out = empty_array(e);
            args![tracker, name, 0u32, 1u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_dict_write_access() {
        Diff::new(entry!(
            0x00dc_9710,
            world_ops::hkdataobjectdict::hk_data_object_dict_write_access(
                Ptr<HkDataObjectDict>,
                u32,
                u32,
                u32,
            ) -> u32
        ))
        .goes_by_address(&[0x00dc_8e50])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let class = class_dict(e, 0, &[(0xa0, 0, 1)]);
            let object = dict_object(e, class, &[]);
            let out = e.mem.alloc(8);
            args![object, out, 0xffu32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_dict_assign_ov6() {
        Diff::new(entry!(
            0x00dc_9950,
            world_ops::hkdataobjectdict::hk_data_object_dict_assign_ov6(
                Ptr<HkDataObjectDict>,
                u32,
                u32,
                i32,
            )
        ))
        .goes_by_address(&[0x00dc_73e0, 0x00dc_9710, 0x00c8_5750, 0x00cb_1260])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (_, _allocator, _) = basics(e);
            let class = class_dict(e, 0, &[(0xa0, 0, 6)]);
            let object = dict_object(e, class, &[]);
            let source = e.mem.alloc(0x10);
            for i in 0..3 {
                e.mem.set_u32(source + 4 * i, 0x100 + i);
            }
            args![object, 0xa0u32, source, 3i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn struct_array_implementation_add_member_impl() {
        Diff::new(entry!(0x00dc_9c20, world_ops::hkdataobjectdict::struct_array_implementation_add_member_impl(u32, u32) -> i32)).goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00d8_7800]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        basics(e);
        let maps = string_maps(e);
        let (_, tracker) = make_world(e);
        let this = struct_array(e, tracker);
        let (name, kind) = (0xa0u32, text(e, "K"));
        put_entry(&maps, tracker, "K", kind, 0xc1);
        let handle = e.mem.alloc(0x10);
        e.mem.set_u32(handle + 8, kind);
        let description = e.mem.alloc(0x18);
        e.mem.set_u32(description, name);
        e.mem.set_u32(description + 4, handle);
        e.mem.set_u32(description + 0x10, 1);
args![this, description].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_data_class_dict_add_member() {
        Diff::new(entry!(
            0x00dc_9f20,
            world_ops::hkdataobjectdict::hk_data_class_dict_add_member(
                Ptr<HkDataClassDict>,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let class = class_dict(e, 0, &[(1, 0, 1)]);
            let handle = e.mem.alloc(4);
            e.mem.set_u32(handle, 0x2002);
            args![class, 0xa0u32, 3u32, handle, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn int_array_implementation_set_all_ov3() {
        Diff::new(entry!(
            0x00dc_a3c0,
            world_ops::hkdataobjectdict::int_array_implementation_set_all_ov3(u32, u32, i32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            router(e);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x14, 0x8000_0000);
            let source = e.mem.alloc(8);
            e.mem.write(source, &[0, 5, 0x80]);
            args![this, source, 3i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cstring_array_implementation_destruct() {
        Diff::new(entry!(
            0x00dc_a6b0,
            world_ops::hkdataobjectdict::cstring_array_implementation_destruct(u32)
        ))
        .goes_by_address(&[0x00cb_13c0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (_, _allocator, _) = basics(e);
            let this = e.mem.alloc(0x20);
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, 0x1111);
            e.mem.set_u32(data + 4, 0x2222);
            e.mem.set_u32(this + 0xc, data);
            e.mem.set_u32(this + 0x10, 2);
            e.mem.set_u32(this + 0x14, 2);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn object_tracker_track_class() {
        Diff::new(entry!(
            0x00dc_a820,
            world_ops::hkdataobjectdict::object_tracker_track_class(u32, u32)
        ))
        .goes_by_address(&[0x00d8_74b0, 0x00dc_9ec0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let maps = string_maps(e);
            let _inserts = record_inserts(e);
            let (_, tracker) = make_world(e);
            let parent = tracked_class(e, tracker, &maps, "P", 0);
            let class = tracked_class(e, tracker, &maps, "C", parent);

            maps.borrow_mut()
                .get_mut(&tracker)
                .unwrap()
                .retain(|entry| entry.0 != "C");
            args![tracker, class].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_dict_is_super_class() {
        Diff::new(entry!(
            0x00dc_ac80,
            world_ops::hkdataobjectdict::hk_data_class_dict_is_super_class(
                Ptr<HkDataClassDict>,
                u32,
                u32,
            ) -> u32
        ))
        .goes_by_address(&[0x00d8_7800, 0x00cb_1410])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let maps = string_maps(e);
            let (world, tracker) = make_world(e);
            let base_name = text(e, "Base");
            put_entry(&maps, tracker + 0x4c, "Base", base_name, base_name);
            let class = class_dict(e, world, &[]);
            let handle = e.mem.alloc(0x10);
            e.mem.set_u32(handle + 8, base_name);
            e.mem.set_u32(class + 0x10, handle);
            let base = tracked_class(e, tracker, &maps, "Base", 0);
            let derived = tracked_class(e, tracker, &maps, "Derived", base);
            let unrelated = tracked_class(e, tracker, &maps, "Other", 0);
            let out = e.mem.alloc(4);
            let (other, _expected) = [(derived, 1), (base, 1), (unrelated, 0), (0, 0)][0];
            e.mem.set_u8(out, 0xee);
            args![class, out, other].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_dict_get_member_index_by_name() {
        Diff::new(entry!(
            0x00dc_ada0,
            world_ops::hkdataobjectdict::hk_data_class_dict_get_member_index_by_name(
                Ptr<HkDataClassDict>,
                u32,
            )
                -> i32
        ))
        .goes_by_address(&[0x00d8_7800])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let (_, _, _, child, _) = two_level_classes(e);
            let (name, _expected) = [("c1", 2), ("p2", 1), ("p1", 0), ("zz", -1)][0];
            let raw = text(e, name);
            args![child, raw].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn struct_array_implementation_construct() {
        Diff::new(entry!(0x00dc_aeb0, world_ops::hkdataobjectdict::struct_array_implementation_construct(u32, u32) -> u32)).goes_by_address(&[0x00dc_9c20,0x00dc_9ec0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        basics(e);
        let maps = string_maps(e);
        let _inserts = record_inserts(e);
        let (world, tracker) = make_world_with_maps(e);
        let kind = text(e, "K");
        put_entry(&maps, tracker, "K", kind, 0xc1);
        let handle = e.mem.alloc(0x10);
        e.mem.set_u32(handle + 8, kind);
        e.register_double(SLOT_A, move |_, _| ret(world));
        e.register(SLOT_E, |_, _| ret(0xabcd));
        let class = class_with_methods(e, world, &[(0xa0, handle, 1), (0xb0, handle, 10)], 0);
        let vtable = e.mem.u32(class);
        e.mem.set_u32(vtable + 4, SLOT_A);
        e.mem.set_u32(class + 8, 1);
        e.mem.set_u32(0x010d_73fc + 0x18, SLOT_E);
        let this = e.mem.alloc(0x20);
args![this, class].to_vec()
}).run().assert_same();
    }

    #[test]
    fn struct_array_implementation_find_or_add() {
        Diff::new(entry!(0x00dc_b5d0, world_ops::hkdataobjectdict::struct_array_implementation_find_or_add(u32, u32) -> i32)).goes_by_address(&[0x00d8_7800]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let (this, _, _, _) = struct_fixture(e);
        let raw = text(e, "b");
args![this, raw].to_vec()
}).run().assert_same();
    }

    #[test]
    fn struct_array_destructor_body_unregisters_and_frees() {
        Diff::new(entry!(
            0x00dc_b890,
            world_ops::hkdataobjectdict::struct_array_destructor_body_unregisters_and_frees(u32)
        ))
        .goes_by_address(&[0x00dc_8e30, 0x00dc_b4b0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (_, _allocator, _) = basics(e);
            pointer_maps(e);
            let (world, tracker) = make_world_with_maps(e);
            let array_map = tracker + tracker::ARRAY_MAP;
            e.register_double(SLOT_A, move |_, _| ret(world));
            e.register(SLOT_C, |_, _| ret(0xabcd));
            e.register(SLOT_B, |_, _| Ret::default());
            let class = object_with(e, 0x40, &[(4, SLOT_A)]);
            e.mem.set_u32(class + 8, 2);
            e.mem.set_u32(0x010d_73fc + 0x18, SLOT_C);
            let this = e.mem.alloc(0x20);
            let first = object_with(e, 0x20, &[(0, SLOT_B)]);
            e.mem.set_u32(first + 8, 1);
            let records = e.mem.alloc(0x10);
            e.mem.set_u32(records, 0xa0);
            e.mem.set_u32(records + 4, first);
            e.mem.set_u32(this + 0xc, records);
            e.mem.set_u32(this + 0x10, 1);
            e.mem.set_u32(this + 0x14, 1);
            e.mem.set_u32(this + 0x18, class);
            chain_add(e, array_map, 0xabcd, 0x7777);
            chain_add(e, array_map, 0xabcd, this);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn class_clear_releases_the_handles_and_the_pointer_blocks() {
        Diff::new(entry!(
            0x00dc_b990,
            world_ops::hkdataobjectdict::class_clear_releases_the_handles_and_the_pointer_blocks(
                u32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (_, _allocator, _) = basics(e);
            let class = class_dict(e, 0, &[(0xa0, 0x1001, 1), (0xb0, 0x1002, 1)]);
            e.mem.set_u32(class + 0x10, 0x1000);
            let block = e.mem.alloc(0x10);
            let elements = e.mem.alloc(0x10);
            e.mem.set_u32(block + 4, elements);
            e.mem.set_u32(block + 8, 2);
            e.mem.set_u32(block + 0xc, 2);
            let pointers = e.mem.alloc(8);
            e.mem.set_u32(pointers, block);
            e.mem.set_u32(class + 0x1c, pointers);
            e.mem.set_u32(class + 0x20, 1);
            e.mem.set_u32(class + 0x24, 1);
            args![class].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_dict_read_access() {
        Diff::new(entry!(
            0x00dc_ba40,
            world_ops::hkdataobjectdict::hk_data_object_dict_read_access(
                Ptr<HkDataObjectDict>,
                u32,
                u32,
                u32,
            ) -> u32
        ))
        .goes_by_address(&[0x00dc_8e50])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let class = read_fixture(e, 8, 0);
            let object = dict_object(e, class, &[]);
            let out = e.mem.alloc(8);
            e.mem.set_u32(out, 0x1111);
            args![object, out, 0xffu32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_dict_assign_ov8() {
        Diff::new(entry!(
            0x00dc_bd40,
            world_ops::hkdataobjectdict::hk_data_object_dict_assign_ov8(
                Ptr<HkDataObjectDict>,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00dc_ba40, 0x00dc_9710])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let source_class = read_fixture(e, 8, 0);
            let value = e.mem.alloc(0x20);
            e.mem.set_u32(value + 8, 1);
            let source_object = dict_object(e, source_class, &[(0xa0, value)]);
            let target_class = class_dict(e, 0, &[(0xb0, 0, 8)]);
            let target = dict_object(e, target_class, &[]);
            let source = e.mem.alloc(8);
            e.mem.set_u32(source, source_object);
            e.mem.set_u32(source + 4, 0xa0);
            args![target, 0xb0u32, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn object_tracker_untrack_class() {
        Diff::new(entry!(
            0x00dc_bdd0,
            world_ops::hkdataobjectdict::object_tracker_untrack_class(u32, u32)
        ))
        .goes_by_address(&[
            0x00d8_7800,
            0x00dc_8fe0,
            0x00dc_b990,
            0x00c8_5750,
            0x00dc_8e30,
            0x00d8_7820,
            0x00dc_9030,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (_router, _, _stack) = basics(e);
            let maps = string_maps(e);
            pointer_maps(e);
            let (_, tracker) = make_world_with_maps(e);
            let derived_map = tracker + tracker::DERIVED_MAP;
            let base = tracked_class(e, tracker, &maps, "P", 0);
            let middle = tracked_class(e, tracker, &maps, "C", base);
            let leaf = tracked_class(e, tracker, &maps, "D", middle);
            chain_add(e, derived_map, base, middle);
            chain_add(e, derived_map, middle, leaf);
            put_entry(&maps, tracker + 0x5c, "C", 0, 0xc0c0);
            put_entry(&maps, tracker + 0x5c, "D", 0, 0xd0d0);
            args![tracker, middle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn class_destructor_body_frees_the_arrays_and_releases_parent_and_name() {
        Diff::new(entry!(0x00dc_bfc0, world_ops::hkdataobjectdict::class_destructor_body_frees_the_arrays_and_releases_parent_and_name(u32))).goes_by_address(&[0x00dc_b990,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let (_, _allocator, _) = basics(e);
        e.register(SLOT_B, |_, _| Ret::default());
        let parent = object_with(e, 0x40, &[(0, SLOT_B)]);
        e.mem.set_u32(parent + 8, 2);
        let class = class_dict(e, 0, &[(0xa0, 0x1001, 1)]);
        e.mem.set_u32(class + 0x10, 0x1000);
        e.mem.set_u32(class + 0x18, parent);
        let other = e.mem.alloc(0x18 + 0x18);
        e.mem.set_u32(other + 4 + 0x18, 0x1003);
        e.mem.set_u32(class + 0x34, other + 0x18);
        e.mem.set_u32(class + 0x38, 1);
        e.mem.set_u32(class + 0x3c, 1);
        let words = e.mem.alloc(8);
        e.mem.set_u32(class + 0x1c, words);
        e.mem.set_u32(class + 0x20, 0);
        e.mem.set_u32(class + 0x24, 2);
        let (_members, _member_capacity) = (e.mem.u32(class + 0x28), e.mem.u32(class + 0x30));
args![class].to_vec()
}).run().assert_same();
    }
}
