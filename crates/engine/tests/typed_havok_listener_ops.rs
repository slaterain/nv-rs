//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod hkpphysicscontext {
    #[test]
    fn withdraw_phantom() {
        for owner in [0u32, 0x5000] {
            Diff::new(entry!(
                0x00cd_1fa0,
                listener_ops::hkpphysicscontext::withdraw_phantom(Ptr, u32)
            ))
            .goes_by_address(&[WITHDRAW_OBJECT])
            .setup(move |e, _| {
                let base = e.mem.alloc(0x70);
                e.mem.set_u32(base + 0xc, owner);
                e.register_double(WITHDRAW_OBJECT, |_, _| Ret::default());
                args![base + 0x60u32, 0x4000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }

    #[test]
    fn announce_phantom() {
        for owner in [0u32, 0x5000] {
            Diff::new(entry!(
                0x00cd_1f70,
                listener_ops::hkpphysicscontext::announce_phantom(Ptr, u32)
            ))
            .goes_by_address(&[ANNOUNCE_OBJECT])
            .setup(move |e, _| {
                let base = e.mem.alloc(0x70);
                e.mem.set_u32(base + 0xc, owner);
                e.register_double(ANNOUNCE_OBJECT, |_, _| Ret::default());
                args![base + 0x60u32, 0x4000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }

    #[test]
    fn withdraw_entity() {
        for owner in [0u32, 0x5000] {
            Diff::new(entry!(
                0x00cd_1f60,
                listener_ops::hkpphysicscontext::withdraw_entity(Ptr, u32)
            ))
            .goes_by_address(&[WITHDRAW_OBJECT])
            .setup(move |e, _| {
                let base = e.mem.alloc(0x70);
                e.mem.set_u32(base + 0xc, owner);
                e.register_double(WITHDRAW_OBJECT, |_, _| Ret::default());
                args![base + 0x5cu32, 0x4000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }

    #[test]
    fn announce_entity() {
        for owner in [0u32, 0x5000] {
            Diff::new(entry!(
                0x00cd_1f30,
                listener_ops::hkpphysicscontext::announce_entity(Ptr, u32)
            ))
            .goes_by_address(&[ANNOUNCE_OBJECT])
            .setup(move |e, _| {
                let base = e.mem.alloc(0x70);
                e.mem.set_u32(base + 0xc, owner);
                e.register_double(ANNOUNCE_OBJECT, |_, _| Ret::default());
                args![base + 0x5cu32, 0x4000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }

    const LISTENER_KINDS: [(u32, u32, u32); 4] = [
        (0x08, 0x0c, 0x5c),
        (0x2c, 0x30, 0x60),
        (0x20, 0x24, 0x68),
        (0x14, 0x18, 0x64),
    ];
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::listener_ops;
    const ADD_ACTION_LISTENER: u32 = 0x00c9_37a0;
    const ADD_CONSTRAINT_LISTENER: u32 = 0x00c9_37e0;
    const ADD_DELETION_LISTENER: u32 = 0x00c9_3a60;
    const ADD_ENTITY_LISTENER: u32 = 0x00c9_3820;
    const ADD_PHANTOM_LISTENER: u32 = 0x00c9_3860;
    const ANNOUNCE_OBJECT: u32 = 0x00cd_1330;
    const GET_WORLD_RECORD: u32 = 0x00c9_1c50;
    const LOCK_WORLD: u32 = 0x00c9_1180;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    const RELEASE: u32 = 0x00c9_05b0;
    const REMOVE_ACTION_LISTENER: u32 = 0x00c9_1700;
    const REMOVE_CONSTRAINT_LISTENER: u32 = 0x00c9_1750;
    const REMOVE_DELETION_LISTENER: u32 = 0x00c9_1a70;
    const REMOVE_ENTITY_LISTENER: u32 = 0x00c9_17a0;
    const REMOVE_PHANTOM_LISTENER: u32 = 0x00c9_17f0;
    const RESERVE_MORE: u32 = 0x00c9_0940;
    const UNLOCK_WORLD: u32 = 0x00c9_1190;
    const VIEWER_REGISTRATIONS: [u32; 19] = [
        0x00d6_ad40,
        0x00d6_a850,
        0x00d6_a180,
        0x00d6_9a00,
        0x00d6_8e40,
        0x00d6_88d0,
        0x00d6_8800,
        0x00d6_86f0,
        0x00d6_7e10,
        0x00d6_78c0,
        0x00d6_6c90,
        0x00d6_6af0,
        0x00d6_5950,
        0x00d6_51c0,
        0x00d6_4630,
        0x00d6_3da0,
        0x00d6_3400,
        0x00d6_3000,
        0x00d6_2e60,
    ];
    const WITHDRAW_OBJECT: u32 = 0x00cd_10a0;
    const WORLD_LISTENER_TABLES: u32 = 0x00c9_29e0;
    const WORLD_RECORD_CONSTRUCTOR: u32 = 0x00c9_0b80;
    const FREE_SLOT: u32 = 0x0900_0750;
    struct Fx<'a> {
        e: &'a mut Engine,
        this: u32,

        owner: u32,
        world: u32,
        tables: u32,
        allocator: u32,
    }
    const LISTENER_ADDED: u32 = 0x0900_0710;
    const LISTENER_REMOVED: u32 = 0x0900_0720;
    const OUTSIDE: [u32; 23] = [
        OPERATOR_DELETE,
        RELEASE,
        REMOVE_ENTITY_LISTENER,
        REMOVE_PHANTOM_LISTENER,
        REMOVE_ACTION_LISTENER,
        REMOVE_CONSTRAINT_LISTENER,
        ADD_ENTITY_LISTENER,
        ADD_PHANTOM_LISTENER,
        ADD_ACTION_LISTENER,
        ADD_CONSTRAINT_LISTENER,
        REMOVE_DELETION_LISTENER,
        ADD_DELETION_LISTENER,
        LOCK_WORLD,
        UNLOCK_WORLD,
        GET_WORLD_RECORD,
        WORLD_RECORD_CONSTRUCTOR,
        ANNOUNCE_OBJECT,
        WITHDRAW_OBJECT,
        LISTENER_ADDED,
        CONTEXT_LISTENER_ADDED,
        CONTEXT_LISTENER_REMOVED,
        RECORD_DESTRUCTOR,
        FREE_SLOT,
    ];
    fn vtable_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        table
    }
    const CONTEXT_LISTENER_ADDED: u32 = 0x0900_0730;
    const CONTEXT_LISTENER_REMOVED: u32 = 0x0900_0731;
    const RECORD_DESTRUCTOR: u32 = 0x0900_0740;
    const KIND_PLAIN: u32 = 0x0900_0760;
    const KIND_SPECIAL: u32 = 0x0900_0761;

    const UNHOOK_WORLD: u32 = 0x00cd_2080;
    const REMOVE_WORLD: u32 = 0x00cd_2260;
    const HOOK_WORLD: u32 = 0x00cd_22f0;
    const DESTROY_PROCESS_CONTEXT: u32 = 0x00cd_27f0;
    #[test]
    fn hkp_world_deletion_listener_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cd_1e70, listener_ops::hkpphysicscontext::hkp_world_deletion_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        let f = Fx { e, this,
            owner,
            world,
            tables,
            allocator,
        }; let object = f.e.mem.alloc(0x10);
args![object,1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_action_listener_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cd_1e90, listener_ops::hkpphysicscontext::hkp_action_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        let f = Fx { e, this,
            owner,
            world,
            tables,
            allocator,
        }; let object = f.e.mem.alloc(0x10);
args![object,1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_constraint_listener_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cd_1eb0, listener_ops::hkpphysicscontext::hkp_constraint_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        let f = Fx { e, this,
            owner,
            world,
            tables,
            allocator,
        }; let object = f.e.mem.alloc(0x10);
args![object,1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_physics_context_register_all_physics_processes() {
        Diff::new(entry!(
            0x00cd_1ed0,
            listener_ops::hkpphysicscontext::hkp_physics_context_register_all_physics_processes()
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for address in OUTSIDE {
                e.register_double(address, |_, _| Ret::default());
            }
            for kind in 1..4 {
                e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
            }
            for kind in 0..4 {
                e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
            }
            for address in VIEWER_REGISTRATIONS {
                e.register_double(address, |_, _| Ret::default());
            }
            let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, free_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(RESERVE_MORE, |e, a| {
                let (array, element_size) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = (size * 2).max(4);
                let fresh = e.mem.alloc(capacity * element_size);
                let old = e.mem.u32(array);
                for word in 0..size * element_size / 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(fresh + 4 * word, value);
                }
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            let this = e.mem.alloc(0x100);
            let owner = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, owner);
            for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
                let table = vtable_with(
                    e,
                    &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
                );
                e.mem.set_u32(this + offset, table);
            }
            let world = e.mem.alloc(0x10);
            let tables = e.mem.alloc(0x40);
            e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
                eax: tables,
                ..Ret::default()
            });
            let _f = Fx {
                e,
                this,
                owner,
                world,
                tables,
                allocator,
            };
            args![].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_constraint_thunks_skip_constraints_whose_data_answers_eleven() {
        Diff::new(entry!(0x00cd_1fb0, listener_ops::hkpphysicscontext::the_constraint_thunks_skip_constraints_whose_data_answers_eleven(Ptr, u32))).goes_by_address(&[0x00cd_1330]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        let f = Fx { e, this,
            owner,
            world,
            tables,
            allocator,
        };
        f.e.register_double(KIND_PLAIN, |_, _| Ret {
            eax: 5,
            ..Ret::default()
        });
        f.e.register_double(KIND_SPECIAL, |_, _| Ret {
            eax: 0xb,
            ..Ret::default()
        });
        let plain_table = vtable_with(f.e, &[(0x20, KIND_PLAIN)]);
        let special_table = vtable_with(f.e, &[(0x20, KIND_SPECIAL)]);
        let (plain_data, special_data) = (f.e.mem.alloc(0x10), f.e.mem.alloc(0x10));
        f.e.mem.set_u32(plain_data, plain_table);
        f.e.mem.set_u32(special_data, special_table);
        let (plain, special, _bare) = (
            f.e.mem.alloc(0x20),
            f.e.mem.alloc(0x20),
            f.e.mem.alloc(0x20),
        );
        f.e.mem.set_u32(plain + 0xc, plain_data);
        f.e.mem.set_u32(special + 0xc, special_data);
        let (sub, _owner) = (f.this + 0x64, f.owner);
args![sub, plain].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_constraint_thunks_skip_constraints_whose_data_answers_eleven_ov2() {
        Diff::new(entry!(0x00cd_1ff0, listener_ops::hkpphysicscontext::the_constraint_thunks_skip_constraints_whose_data_answers_eleven_ov2(Ptr, u32))).goes_by_address(&[0x00cd_10a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        let f = Fx { e, this,
            owner,
            world,
            tables,
            allocator,
        };
        f.e.register_double(KIND_PLAIN, |_, _| Ret {
            eax: 5,
            ..Ret::default()
        });
        f.e.register_double(KIND_SPECIAL, |_, _| Ret {
            eax: 0xb,
            ..Ret::default()
        });
        let plain_table = vtable_with(f.e, &[(0x20, KIND_PLAIN)]);
        let special_table = vtable_with(f.e, &[(0x20, KIND_SPECIAL)]);
        let (plain_data, special_data) = (f.e.mem.alloc(0x10), f.e.mem.alloc(0x10));
        f.e.mem.set_u32(plain_data, plain_table);
        f.e.mem.set_u32(special_data, special_table);
        let (plain, special, _bare) = (
            f.e.mem.alloc(0x20),
            f.e.mem.alloc(0x20),
            f.e.mem.alloc(0x20),
        );
        f.e.mem.set_u32(plain + 0xc, plain_data);
        f.e.mem.set_u32(special + 0xc, special_data);
        let (sub, _owner) = (f.this + 0x64, f.owner);

args![sub, plain].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_action_thunks_pass_the_object_on_through_the_owner() {
        Diff::new(entry!(
            0x00cd_2020,
            listener_ops::hkpphysicscontext::the_action_thunks_pass_the_object_on_through_the_owner(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00cd_1330])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for address in OUTSIDE {
                e.register_double(address, |_, _| Ret::default());
            }
            for kind in 1..4 {
                e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
            }
            for kind in 0..4 {
                e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
            }
            for address in VIEWER_REGISTRATIONS {
                e.register_double(address, |_, _| Ret::default());
            }
            let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, free_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(RESERVE_MORE, |e, a| {
                let (array, element_size) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = (size * 2).max(4);
                let fresh = e.mem.alloc(capacity * element_size);
                let old = e.mem.u32(array);
                for word in 0..size * element_size / 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(fresh + 4 * word, value);
                }
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            let this = e.mem.alloc(0x100);
            let owner = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, owner);
            for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
                let table = vtable_with(
                    e,
                    &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
                );
                e.mem.set_u32(this + offset, table);
            }
            let world = e.mem.alloc(0x10);
            let tables = e.mem.alloc(0x40);
            e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
                eax: tables,
                ..Ret::default()
            });
            let f = Fx {
                e,
                this,
                owner,
                world,
                tables,
                allocator,
            };
            let (this, _owner, object) = (f.this, f.owner, 0x5000u32);
            args![this + 0x68, object].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_action_thunks_pass_the_object_on_through_the_owner_ov2() {
        Diff::new(entry!(0x00cd_2040, listener_ops::hkpphysicscontext::the_action_thunks_pass_the_object_on_through_the_owner_ov2(Ptr, u32))).goes_by_address(&[0x00cd_10a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        let f = Fx { e, this,
            owner,
            world,
            tables,
            allocator,
        };
        let (this, _owner, object) = (f.this, f.owner, 0x5000u32);

args![this + 0x68, object].to_vec()
}).run().assert_same();
    }

    #[test]
    fn unhooking_a_world_removes_its_record_and_tells_the_listeners() {
        Diff::new(entry!(0x00cd_2080, listener_ops::hkpphysicscontext::unhooking_a_world_removes_its_record_and_tells_the_listeners(Ptr, u32))).goes_by_address(&[0x00c9_17a0,0x00c9_17f0,0x00c9_1700,0x00c9_1750,0x00cd_10a0,0x00c9_29e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        let mut f = Fx { e, this,
            owner,
            world,
            tables,
            allocator,
        };
        let (this, world, _owner, _tables) = (f.this, f.world, f.owner, f.tables);
        f.set_array(this + 0x6c, &[0x111, world, 0x333]);
        let _records = f.add_records();
        f.fill_tables([&[0xe1, 0xe2], &[0xf1], &[], &[0xc1, 0xc2, 0xc3]]);
args![this, world].to_vec()
}).run().assert_same();
    }

    #[test]
    fn removing_a_world_tells_the_listeners_and_unhooks_it() {
        Diff::new(entry!(
            0x00cd_2260,
            listener_ops::hkpphysicscontext::removing_a_world_tells_the_listeners_and_unhooks_it(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00c9_1a70, 0x00cd_2080])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for address in OUTSIDE {
                e.register_double(address, |_, _| Ret::default());
            }
            for kind in 1..4 {
                e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
            }
            for kind in 0..4 {
                e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
            }
            for address in VIEWER_REGISTRATIONS {
                e.register_double(address, |_, _| Ret::default());
            }
            let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, free_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(RESERVE_MORE, |e, a| {
                let (array, element_size) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = (size * 2).max(4);
                let fresh = e.mem.alloc(capacity * element_size);
                let old = e.mem.u32(array);
                for word in 0..size * element_size / 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(fresh + 4 * word, value);
                }
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            let this = e.mem.alloc(0x100);
            let owner = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, owner);
            for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
                let table = vtable_with(
                    e,
                    &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
                );
                e.mem.set_u32(this + offset, table);
            }
            let world = e.mem.alloc(0x10);
            let tables = e.mem.alloc(0x40);
            e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
                eax: tables,
                ..Ret::default()
            });
            let mut f = Fx {
                e,
                this,
                owner,
                world,
                tables,
                allocator,
            };
            f.e.register_double(UNHOOK_WORLD, |_, _| Ret::default());
            let (this, world) = (f.this, f.world);
            let _listeners = f.add_context_listeners();
            f.set_array(this + 0x6c, &[0x111, world, 0x333]);
            args![this, world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hooking_a_world_appends_and_announces_a_record() {
        Diff::new(entry!(
            0x00cd_22f0,
            listener_ops::hkpphysicscontext::hooking_a_world_appends_and_announces_a_record(
                Ptr, u32
            )
        ))
        .goes_by_address(&[
            0x00c9_1180,
            0x00c9_3820,
            0x00c9_3860,
            0x00c9_37a0,
            0x00c9_37e0,
            0x00c8_5750,
            0x00c9_0b80,
            0x00c9_1c50,
            0x00cd_1330,
            0x00c9_29e0,
            0x00c9_1190,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for address in OUTSIDE {
                e.register_double(address, |_, _| Ret::default());
            }
            for kind in 1..4 {
                e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
            }
            for kind in 0..4 {
                e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
            }
            for address in VIEWER_REGISTRATIONS {
                e.register_double(address, |_, _| Ret::default());
            }
            let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, free_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(RESERVE_MORE, |e, a| {
                let (array, element_size) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = (size * 2).max(4);
                let fresh = e.mem.alloc(capacity * element_size);
                let old = e.mem.u32(array);
                for word in 0..size * element_size / 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(fresh + 4 * word, value);
                }
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            let this = e.mem.alloc(0x100);
            let owner = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, owner);
            for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
                let table = vtable_with(
                    e,
                    &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
                );
                e.mem.set_u32(this + offset, table);
            }
            let world = e.mem.alloc(0x10);
            let tables = e.mem.alloc(0x40);
            e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
                eax: tables,
                ..Ret::default()
            });
            let mut f = Fx {
                e,
                this,
                owner,
                world,
                tables,
                allocator,
            };
            let (this, world, _owner, _tables) = (f.this, f.world, f.owner, f.tables);
            let _records = f.add_records();
            f.fill_tables([&[0xe1], &[], &[0xa1, 0xa2], &[]]);
            args![this, world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_deletion_listener_thunk_passes_the_context_on() {
        Diff::new(entry!(
            0x00cd_2460,
            listener_ops::hkpphysicscontext::the_deletion_listener_thunk_passes_the_context_on(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00cd_2260])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for address in OUTSIDE {
                e.register_double(address, |_, _| Ret::default());
            }
            for kind in 1..4 {
                e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
            }
            for kind in 0..4 {
                e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
            }
            for address in VIEWER_REGISTRATIONS {
                e.register_double(address, |_, _| Ret::default());
            }
            let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, free_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(RESERVE_MORE, |e, a| {
                let (array, element_size) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = (size * 2).max(4);
                let fresh = e.mem.alloc(capacity * element_size);
                let old = e.mem.u32(array);
                for word in 0..size * element_size / 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(fresh + 4 * word, value);
                }
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            let this = e.mem.alloc(0x100);
            let owner = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, owner);
            for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
                let table = vtable_with(
                    e,
                    &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
                );
                e.mem.set_u32(this + offset, table);
            }
            let world = e.mem.alloc(0x10);
            let tables = e.mem.alloc(0x40);
            e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
                eax: tables,
                ..Ret::default()
            });
            let f = Fx {
                e,
                this,
                owner,
                world,
                tables,
                allocator,
            };
            f.e.register_double(REMOVE_WORLD, |_, _| Ret::default());
            let (this, world) = (f.this, f.world);
            args![this + 0x58, world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn a_listener_is_added_once_growing_the_array_when_it_is_full() {
        Diff::new(entry!(0x00cd_2470, listener_ops::hkpphysicscontext::a_listener_is_added_once_growing_the_array_when_it_is_full(Ptr, u32))).goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        let mut f = Fx { e, this,
            owner,
            world,
            tables,
            allocator,
        };
        let (this, _allocator) = (f.this, f.allocator);
        f.set_array(this + 0x84, &[10]);
        f.e.mem.set_u32(this + 0x8c, 1);
args![this, 20u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn switching_the_process_context_unhooks_and_hooks_every_world() {
        Diff::new(entry!(0x00cd_24d0, listener_ops::hkpphysicscontext::switching_the_process_context_unhooks_and_hooks_every_world(Ptr, u32))).goes_by_address(&[0x00cd_2080,0x00cd_22f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (before, after, _unhooked, _hooked) = [
            (1u32, 1u32, true, true),
            (1, 0, true, false),
            (0, 1, false, true),
            (0, 0, false, false),
        ][0];


        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        let mut f = Fx { e, this,
            owner,
            world,
            tables,
            allocator,
        };
            f.e.register_double(UNHOOK_WORLD, |_, _| Ret::default());
            f.e.register_double(HOOK_WORLD, |_, _| Ret::default());
            let this = f.this;
            f.set_array(this + 0x6c, &[0x111, 0x222]);
            f.e.mem.set_u32(this + 0xc, before);
args![this + 8, after].to_vec()
}).run().assert_same();
    }

    #[test]
    fn adding_a_world_hooks_the_deletion_listener_and_tells_the_listeners() {
        Diff::new(entry!(0x00cd_2530, listener_ops::hkpphysicscontext::adding_a_world_hooks_the_deletion_listener_and_tells_the_listeners(Ptr, u32))).goes_by_address(&[0x00c9_3a60,0x00c8_5750,0x00cd_22f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        let mut f = Fx { e, this,
            owner,
            world,
            tables,
            allocator,
        };
        f.e.register_double(HOOK_WORLD, |_, _| Ret::default());
        let (this, world, _allocator) = (f.this, f.world, f.allocator);
        let _listeners = f.add_context_listeners();
        f.set_array(this + 0x6c, &[0x111]);
args![this, world].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_destructor_removes_the_worlds_and_frees_owned_arrays() {
        Diff::new(entry!(0x00cd_2690, listener_ops::hkpphysicscontext::the_destructor_removes_the_worlds_and_frees_owned_arrays(Ptr))).goes_by_address(&[0x00cd_2260,0x00c8_5750,0x00cd_27f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        let mut f = Fx { e, this,
            owner,
            world,
            tables,
            allocator,
        };
        f.e.register_double(REMOVE_WORLD, |_, _| Ret::default());
        f.e.register_double(DESTROY_PROCESS_CONTEXT, |_, _| Ret::default());
        let (this, _allocator) = (f.this, f.allocator);
        f.add_context_listeners();
        f.set_array(this + 0x6c, &[0x111, 0x222, 0x333]);
        let _records = f.add_records();
        let _listeners_data = f.e.mem.u32(this + 0x84);
        let _worlds_data = f.e.mem.u32(this + 0x6c);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_process_context_body_frees_both_arrays() {
        Diff::new(entry!(
            0x00cd_27f0,
            listener_ops::hkpphysicscontext::the_process_context_body_frees_both_arrays(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for address in OUTSIDE {
                e.register_double(address, |_, _| Ret::default());
            }
            for kind in 1..4 {
                e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
            }
            for kind in 0..4 {
                e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
            }
            for address in VIEWER_REGISTRATIONS {
                e.register_double(address, |_, _| Ret::default());
            }
            let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, free_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(RESERVE_MORE, |e, a| {
                let (array, element_size) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = (size * 2).max(4);
                let fresh = e.mem.alloc(capacity * element_size);
                let old = e.mem.u32(array);
                for word in 0..size * element_size / 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(fresh + 4 * word, value);
                }
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            let this = e.mem.alloc(0x100);
            let owner = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, owner);
            for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
                let table = vtable_with(
                    e,
                    &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
                );
                e.mem.set_u32(this + offset, table);
            }
            let world = e.mem.alloc(0x10);
            let tables = e.mem.alloc(0x40);
            e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
                eax: tables,
                ..Ret::default()
            });
            let f = Fx {
                e,
                this,
                owner,
                world,
                tables,
                allocator,
            };
            let (object, _allocator) = (f.e.mem.alloc(0x40), f.allocator);
            let (first, second) = (f.e.mem.alloc(0x40), f.e.mem.alloc(0x40));
            f.e.mem.set_u32(object + 0x2c, first);
            f.e.mem.set_u32(object + 0x30, 3);
            f.e.mem.set_u32(object + 0x34, 6);
            f.e.mem.set_u32(object + 8, second);
            f.e.mem.set_u32(object + 0xc, 2);
            f.e.mem.set_u32(object + 0x10, 0x4000_0005);
            args![object].to_vec()
        })
        .run()
        .assert_same();
    }

    impl Fx<'_> {
        fn add_context_listeners(&mut self) -> [u32; 2] {
            let table = vtable_with(
                self.e,
                &[(4, CONTEXT_LISTENER_ADDED), (8, CONTEXT_LISTENER_REMOVED)],
            );
            let listeners = [self.e.mem.alloc(0x10), self.e.mem.alloc(0x10)];
            for listener in listeners {
                self.e.mem.set_u32(listener, table);
            }
            self.set_array(self.this + 0x84, &listeners);
            listeners
        }
        fn add_records(&mut self) -> u32 {
            let table = vtable_with(self.e, &[(0, RECORD_DESTRUCTOR)]);
            let records = self.e.mem.alloc(4 * 0xf0);
            for record in 0..3u32 {
                let at = records + record * 0xf0;
                for word in 1..0x3c {
                    self.e
                        .mem
                        .set_u32(at + 4 * word, 0x1000 * (record + 1) + word);
                }
                self.e.mem.set_u32(at, table);
            }
            self.e.mem.set_u32(self.this + 0x78, records);
            self.e.mem.set_u32(self.this + 0x7c, 3);
            self.e.mem.set_u32(self.this + 0x80, 4);
            records
        }
        fn fill_tables(&mut self, items: [&[u32]; 4]) {
            for ((data_at, _, _), entries) in LISTENER_KINDS.into_iter().zip(items) {
                self.set_array(self.tables + data_at, entries);
            }
        }
        fn set_array(&mut self, base: u32, items: &[u32]) {
            let data = self.e.mem.alloc(4 * items.len() as u32 + 16);
            for (index, item) in items.iter().enumerate() {
                self.e.mem.set_u32(data + 4 * index as u32, *item);
            }
            self.e.mem.set_u32(base, data);
            self.e.mem.set_u32(base + 4, items.len() as u32);
            self.e.mem.set_u32(base + 8, items.len() as u32 + 4);
        }
    }
}

mod hkpbvtreestreamagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{listener_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const STATIC_GET_PENETRATIONS: u32 = 0x00d3_12f0;
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    const STATIC_GET_CLOSEST_POINTS: u32 = 0x00d3_1110;
    const STATIC_LINEAR_CAST: u32 = 0x00d3_0f50;
    #[test]
    fn hkp_bv_tree_stream_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d2_dd30,
            listener_ops::hkpbvtreestreamagent::hkp_bv_tree_stream_agent_get_penetrations(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = new_log();
            log_double(e, &log, STATIC_GET_PENETRATIONS, 0);
            args![0x7777u32, 1u32, 2u32, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_tree_stream_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d2_dd50,
            listener_ops::hkpbvtreestreamagent::hkp_bv_tree_stream_agent_get_closest_points(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = new_log();
            log_double(e, &log, STATIC_GET_CLOSEST_POINTS, 0);
            args![0x7777u32, 1u32, 2u32, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_tree_stream_agent_linear_cast() {
        Diff::new(entry!(
            0x00d2_dd70,
            listener_ops::hkpbvtreestreamagent::hkp_bv_tree_stream_agent_linear_cast(
                Ptr, Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = new_log();
            log_double(e, &log, STATIC_LINEAR_CAST, 0);
            args![0x7777u32, 1u32, 2u32, 3u32, 4u32, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_115_a_property_makes_the_local_record_current {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::listener_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ERR_STREAM_CONSTRUCT: u32 = 0x00cb_1600;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const OSTREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const STATE_OFFSET: u32 = 0x100;
    fn walker_args(e: &mut Engine, bytes: &[u8]) -> Vec<u32> {
        e.map(0x0, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0xa110c);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, size, capacity) = (a[1], e.mem.u32(a[1] + 4), e.mem.u32(a[1] + 8));
            let data = e.mem.alloc((capacity + 4) * 4);
            for i in 0..size {
                let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                e.mem.set_u32(data + 4 * i, word);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity + 4);
            Ret::default()
        });
        for address in [ERR_STREAM_CONSTRUCT, OSTREAM_WRITE_TEXT, OSTREAM_DESTRUCT] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let array = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, 4);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, array);
        let state = e.mem.alloc(8);
        e.mem.set_u32(state, STATE_OFFSET);
        e.mem.set_u32(state + 4, 0xaa);
        let code = e.mem.alloc(0x100);
        e.mem.write(code, bytes);
        e.mem.set_u32(array + 4, 0);
        args![this, state, code].to_vec()
    }
    #[test]
    fn a_property_makes_the_local_record_current() {
        Diff::new(entry!(0x00e6_5ee0, listener_ops::support_115_a_property_makes_the_local_record_current::a_property_makes_the_local_record_current(Ptr, Ptr, Ptr))).setup(|e,_|walker_args(e,&[0x60, 5, 0x09, 1, 0x30])).goes_by_address(&[0x00c8_5750]).run().assert_same();
    }
    #[test]
    fn walk_far_subtree() {
        Diff::new(entry!(
            0x00e6_6290,
            listener_ops::support_115_a_property_makes_the_local_record_current::walk_far_subtree(
                Ptr, Ptr, Ptr
            )
        ))
        .setup(|e, _| walker_args(e, &[0x24, 0, 0, 0, 1, 0, 3, 0x32, 0x31, 0x35, 0x36]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
    #[test]
    fn walk_near_subtree() {
        Diff::new(entry!(
            0x00e6_6600,
            listener_ops::support_115_a_property_makes_the_local_record_current::walk_near_subtree(
                Ptr, Ptr, Ptr
            )
        ))
        .setup(|e, _| walker_args(e, &[0x24, 0, 0, 0, 1, 0, 3, 0x32, 0x31, 0x35, 0x36]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}
