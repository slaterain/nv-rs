//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod hkpmousespringaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::collection_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COLLECTOR_CONSTANT: u32 = 0x0104_da48;
    const COLLIDABLE_CONSTANT: u32 = 0x0101_2054;
    const DAMPING_DEFAULT: u32 = 0x0101_6248;
    const ELASTICITY_DEFAULT: u32 = 0x0101_7870;
    const LIMIT_DEFAULT: u32 = 0x0101_ffc0;
    const MAX_FORCE_DEFAULT: u32 = 0x0101_b2d0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;
    const STRING_ASSIGN: u32 = 0x00cb_0c10;
    const UNARY_ACTION_CONSTRUCT: u32 = 0x00d2_b260;

    const ARRAY_ALLOC: u32 = 0x0900_0033;
    const ARRAY_FREE: u32 = 0x0900_0034;
    const BLOCK_ALLOC: u32 = 0x0900_0031;
    const BLOCK_FREE: u32 = 0x0900_0032;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    fn vectors(e: &mut Engine) -> (u32, u32) {
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        set_words(
            e,
            first,
            &[1.0f32.to_bits(), 2.0f32.to_bits(), 3.0f32.to_bits(), 4],
        );
        set_words(
            e,
            second,
            &[5.0f32.to_bits(), 6.0f32.to_bits(), 7.0f32.to_bits(), 8],
        );
        (first, second)
    }
    fn set_words(e: &mut Engine, address: u32, words: &[u32]) {
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(address + 4 * index as u32, *word);
        }
    }

    #[test]
    fn hkp_mouse_spring_action_hkp_mouse_spring_action_ov2() {
        Diff::new(entry!(0x00cb_b560, collection_ops::hkpmousespringaction::hkp_mouse_spring_action_hkp_mouse_spring_action_ov2(Ptr, Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(DAMPING_DEFAULT, 0.5f32);
                e.set_global(ELASTICITY_DEFAULT, 0.3f32);
                e.set_global(MAX_FORCE_DEFAULT, 250.0f32);
                e.set_global(LIMIT_DEFAULT, 0.95f32);
                e.set_global(COLLECTOR_CONSTANT, 3.5f32);
                e.set_global(COLLIDABLE_CONSTANT, -1.0f32);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, BLOCK_ALLOC);
                e.mem.set_u32(vtable + 8, BLOCK_FREE);
                e.mem.set_u32(vtable + 0xc, ARRAY_ALLOC);
                e.mem.set_u32(vtable + 0x10, ARRAY_FREE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(BLOCK_ALLOC, move |e, a| {
                    sink.borrow_mut().push((BLOCK_ALLOC, a[1..].to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_ALLOC, move |e, a| {
                    let requested = e.mem.u32(a[1]);
                    sink.borrow_mut().push((ARRAY_ALLOC, vec![requested]));

                    e.mem.set_u32(a[1], requested + 6);
                    Ret {
                        eax: e.mem.alloc(requested + 8),
                        ..Ret::default()
                    }
                });
                for address in [BLOCK_FREE, ARRAY_FREE] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a[1..].to_vec()));
                        Ret::default()
                    });
                }
                log_callees(
                    e,
                    &log,
                    &[UNARY_ACTION_CONSTRUCT, STRING_ASSIGN, SPHERE_CONSTRUCT],
                );
                let action = e.mem.alloc(0x60);
                let (_log, action) = (log, action);
                let (first, second) = vectors(e);
                let entity = e.mem.alloc(0x20);
                args![
                    action,
                    first,
                    second,
                    0.25f32.to_bits(),
                    0x7f80_0001u32,
                    0.75f32.to_bits(),
                    entity,
                    0u32
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_constructor_makes_every_node_a_root {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::collection_ops::layouts::HkUnionFind;
    use engine_typed::havok::{collection_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn forest(e: &mut Engine, entries: &[i32]) -> (u32, u32) {
        let data = e.mem.alloc(entries.len() as u32 * 4);
        for (i, v) in entries.iter().enumerate() {
            e.mem.set_i32(data + 4 * i as u32, *v);
        }
        let array = e.mem.alloc(12);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, entries.len() as u32);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, array);
        e.mem.set_u32(this + 4, entries.len() as u32);
        (this, data)
    }

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn array_router(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0x7777);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        calls
    }
    fn temp_allocator(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATE_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(e.mem.u32(a[1])),
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_DOUBLE, move |e, a| {
            let table: Vec<u32> = (0..3).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            free_log
                .borrow_mut()
                .push(vec![a[2], table[0], table[1], table[2]]);
            Ret::default()
        });
        log
    }
    const ALLOCATE_DOUBLE: u32 = 0x0900_0100;
    const FREE_DOUBLE: u32 = 0x0900_0110;
    #[test]
    fn constructor_makes_every_node_a_root() {
        Diff::new(entry!(0x00d2_7f70, collection_ops::support_92_constructor_makes_every_node_a_root::constructor_makes_every_node_a_root(Ptr<HkUnionFind>, Ptr, i32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let data = e.mem.alloc(12);
                let array = e.mem.alloc(12);
                e.mem.set_u32(array, data);
                let this = e.mem.alloc(8);
                args![this, array, 3i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn join_merges_into_the_smaller_root_and_compresses_paths() {
        Diff::new(entry!(0x00d2_8030, collection_ops::support_92_constructor_makes_every_node_a_root::join_merges_into_the_smaller_root_and_compresses_paths(Ptr<HkUnionFind>, i32, i32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _data) = forest(e, &[-1, -1, -1, -1, -1]);
                args![this, 1i32, 3i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn flatten_points_every_node_at_its_root() {
        Diff::new(entry!(0x00d2_80e0, collection_ops::support_92_constructor_makes_every_node_a_root::flatten_points_every_node_at_its_root(Ptr<HkUnionFind>)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _data) = forest(e, &[-4, 0, 1, 2, -1, 4]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn numbering_groups_collects_their_sizes() {
        Diff::new(entry!(0x00d2_8120, collection_ops::support_92_constructor_makes_every_node_a_root::numbering_groups_collects_their_sizes(Ptr<HkUnionFind>, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let _calls = array_router(e);
                let (this, _data) = forest(e, &[-2, 0, -3, 2, 2, -1]);
                let sizes_data = e.mem.alloc(16);
                let sizes = e.mem.alloc(12);
                e.mem.set_u32(sizes, sizes_data);
                e.mem.set_u32(sizes + 8, 4);
                args![this, sizes].to_vec()
            })
            .goes_by_address(&[0x00d2_80e0,0x00c8_5750]).run()
            .assert_same();
    }

    #[test]
    fn moving_the_biggest_group_to_the_front_renumbers_the_nodes() {
        Diff::new(entry!(0x00d2_81b0, collection_ops::support_92_constructor_makes_every_node_a_root::moving_the_biggest_group_to_the_front_renumbers_the_nodes(Ptr<HkUnionFind>, Ptr) -> i32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let _frees = temp_allocator(e);
                let (this, _data) = forest(e, &[0, 1, 2, 0, 2, 1]);
                let (sizes_owner, _sizes_data) = forest(e, &[1, 5, 3]);
                let sizes = e.mem.u32(sizes_owner);

                let _frame = e.next_stack_local(0x18);
                args![this, sizes].to_vec()
            })
            .goes_by_address(&[0x00c8_5750]).run()
            .assert_same();
    }
}

mod hkpboxboxagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::collection_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    fn body_with_radius(e: &mut Engine, radius: f32) -> u32 {
        let body = e.mem.alloc(0x10);
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(body, shape);
        e.mem.set_f32(shape + 0x2c, radius);
        body
    }
    #[test]
    fn builds_the_agent_when_both_scaled_radii_exceed_the_tolerance() {
        Diff::new(entry!(0x00d4_01d0, collection_ops::hkpboxboxagent::builds_the_agent_when_both_scaled_radii_exceed_the_tolerance(u32, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let tolerance: f32 = 1.0;

                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sizes = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&sizes);
                e.register_double(ALLOCATE_SLOT_DOUBLE, move |e, a| {
                    log.borrow_mut().push(a[1]);
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                e.map(0x010c_f000, 0x1000);
                e.set_global(0x010c_f200, 2.0f64);
                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, tolerance);
                let fallback = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&fallback);
                e.register_double(0x00da_cc00, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    Ret {
                        eax: 0x4242,
                        ..Ret::default()
                    }
                });
                e.register_double(0x00db_0920, |_, _| Ret::default());
                let (input, _fallback, _sizes) = (input, fallback, sizes);
                let a = body_with_radius(e, 0.75);
                let b = body_with_radius(e, 2.0);
                args![a, b, input, 0x7777u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00db_0920]).run()
            .assert_same();
    }
}

mod hkpshapecollectionagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{collection_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;
    fn agent_with_pairs(e: &mut Engine, pairs: &[(u32, u32)], capacity: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        let data = e.mem.alloc(8 * capacity.max(1));
        for (index, (key, agent)) in pairs.iter().enumerate() {
            e.mem.set_u32(data + 8 * index as u32, *key);
            e.mem.set_u32(data + 8 * index as u32 + 4, *agent);
        }
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x10, pairs.len() as u32);
        e.mem.set_u32(this + 0x14, capacity);
        this
    }
    fn collection(e: &mut Engine, keys: &'static [u32], log: &Log) -> u32 {
        e.register_double(COLLECTION_FIRST_KEY, move |_, _| Ret {
            eax: keys.first().copied().unwrap_or(u32::MAX),
            ..Ret::default()
        });
        e.register_double(COLLECTION_NEXT_KEY, move |_, a| {
            let at = keys.iter().position(|k| *k == a[1]).unwrap();
            Ret {
                eax: keys.get(at + 1).copied().unwrap_or(u32::MAX),
                ..Ret::default()
            }
        });
        let sink = log.clone();
        e.register_double(COLLECTION_CHILD, move |_, a| {
            sink.borrow_mut().push(("child", vec![a[1], a[2]]));

            Ret {
                eax: a[2] + 0x100,
                ..Ret::default()
            }
        });
        object(
            e,
            8,
            &[
                (8, COLLECTION_FIRST_KEY),
                (0xc, COLLECTION_NEXT_KEY),
                (0x14, COLLECTION_CHILD),
            ],
        )
    }
    fn entry_with(e: &mut Engine, collection: u32) -> Ptr {
        let owner = object(e, 8, &[(0x10, OWNER_SLOT_10)]);
        e.register_double(OWNER_SLOT_10, move |_, _| Ret {
            eax: collection,
            ..Ret::default()
        });
        let entry = e.mem.alloc(0x10);
        e.mem.set_u32(entry, owner);
        e.mem.set_u32(entry + 8, 0xe8e8);
        Ptr::new(entry)
    }
    fn object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for &(slot, target) in slots {
            e.mem.set_u32(table + slot, target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    const COLLECTION_CHILD: u32 = 0x0900_0114;
    const COLLECTION_FIRST_KEY: u32 = 0x0900_0108;
    const COLLECTION_NEXT_KEY: u32 = 0x0900_010c;
    const OWNER_SLOT_10: u32 = 0x0900_0110;
    fn static_scene(e: &mut Engine, log: &Log, table_offset: u32) -> (Ptr, u32, u32) {
        let collection = collection(e, &[4, 6, 8], log);
        let first = entry_with(e, collection);
        let second_object = e.mem.alloc(0x20);
        e.mem.set_u32(second_object + 0xc, 2);
        let second = e.mem.alloc(8);
        e.mem.set_u32(second, second_object);
        let dispatcher = e.mem.alloc(0x1000);
        e.register_double(COLLECTION_CHILD, move |e, a| {
            let child = a[2] + 0x100;
            e.mem.set_u32(child + 0xc, a[1] - 4);
            Ret {
                eax: child,
                ..Ret::default()
            }
        });
        for (type_word, index) in [(0u32, 1u8), (4, 2)] {
            e.mem
                .set_u8(dispatcher + 0x20 * (type_word + 0xd) + 2, index);
        }
        for (index, target) in [(1u32, DISPATCHED), (2, DISPATCHED + 4)] {
            e.mem
                .set_u32(dispatcher + table_offset + 0x14 * index, target);
        }
        for target in [DISPATCHED, DISPATCHED + 4] {
            let sink = log.clone();
            e.register_double(target, move |e, a| {
                let mut words = vec![target];
                words.extend((0..4).map(|i| e.mem.u32(a[0] + 4 * i)));
                words.extend(&a[1..]);
                sink.borrow_mut().push(("dispatched", words));
                Ret::default()
            });
        }
        let filter_owner = e.mem.alloc(0x20);
        let filter_table = e.mem.alloc(0x20);
        e.mem.set_u32(filter_table + 4, FILTER_SLOT_4);
        e.mem.set_u32(filter_owner + 0xc, filter_table);
        let third = e.mem.alloc(0x20);
        e.mem.set_u32(third, dispatcher);
        e.mem.set_u32(third + 0xc, filter_owner);
        let sink = log.clone();
        e.register_double(FILTER_SLOT_4, move |e, a| {
            e.mem.set_u8(a[1], u8::from(a[6] != 6));
            sink.borrow_mut().push(("filter", a.to_vec()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        (first, second, third)
    }
    const DISPATCHED: u32 = 0x0900_0400;
    const FILTER_SLOT_4: u32 = 0x0900_0304;
    const AGENT_LINEAR_CAST: u32 = 0x0900_0214;
    const DISPATCH_TABLE: u32 = 0x9ac;
    const AGENT_SLOT_C: u32 = 0x0900_0212;
    #[test]
    fn hkp_shape_collection_agent_process_collision() {
        Diff::new(entry!(
            0x00d4_37a0,
            collection_ops::hkpshapecollectionagent::hkp_shape_collection_agent_process_collision(
                Ptr, Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let records: u32 = 4;
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(32);
            let area = e.mem.alloc(12 * records.max(1));
            e.mem.set_u32(stream + 4, area);
            e.mem.set_u32(stream + 12, area);
            e.register_double(0x00fd_f044, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log: Log = Rc::new(RefCell::new(vec![]));
            let collection = collection(e, &[], &log);
            let entry = entry_with(e, collection);
            let sink = log.clone();
            let (slot, double) = (0x18, 0x0900_0218);
            e.register_double(double, move |e, a| {
                let record = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect::<Vec<_>>();
                let mut words = vec![a[0]];
                words.extend(record);
                words.extend(&a[2..]);
                sink.borrow_mut().push(("agent", words));
                Ret::default()
            });
            let agent_a = object(e, 8, &[(slot, double)]);
            let agent_b = object(e, 8, &[(slot, double)]);
            let this = agent_with_pairs(e, &[(5, agent_a), (9, agent_b)], 2);
            args![this, entry, 1u32, 2u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_shape_collection_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d4_3880,
            collection_ops::hkpshapecollectionagent::hkp_shape_collection_agent_get_closest_points(
                Ptr, Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let records: u32 = 4;
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(32);
            let area = e.mem.alloc(12 * records.max(1));
            e.mem.set_u32(stream + 4, area);
            e.mem.set_u32(stream + 12, area);
            e.register_double(0x00fd_f044, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log: Log = Rc::new(RefCell::new(vec![]));
            let collection = collection(e, &[], &log);
            let entry = entry_with(e, collection);
            let sink = log.clone();
            let (slot, double) = (0x10, 0x0900_0210);
            e.register_double(double, move |e, a| {
                let record = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect::<Vec<_>>();
                let mut words = vec![a[0]];
                words.extend(record);
                words.extend(&a[2..]);
                sink.borrow_mut().push(("agent", words));
                Ret::default()
            });
            let agent_a = object(e, 8, &[(slot, double)]);
            let agent_b = object(e, 8, &[(slot, double)]);
            let this = agent_with_pairs(e, &[(5, agent_a), (9, agent_b)], 2);
            args![this, entry, 1u32, 2u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_static_closest_points_walk_dispatches_through_the_table_at_0x9a8() {
        Diff::new(entry!(0x00d4_3960, collection_ops::hkpshapecollectionagent::the_static_closest_points_walk_dispatches_through_the_table_at_0x9a8(Ptr, Ptr, Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let records: u32 = 4;
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(32);
                let area = e.mem.alloc(12 * records.max(1));
                e.mem.set_u32(stream + 4, area);
                e.mem.set_u32(stream + 12, area);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let (_stream, _start) = (stream, area);
                let log: Log = Rc::new(RefCell::new(vec![]));
                let (first, second, third) = static_scene(e, &log, 0x9a8);

                let fourth = e.mem.alloc(8);
                e.mem.set_u8(fourth + 4, 1);
                args![first, second, third, fourth].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_shape_collection_agent_linear_cast() {
        Diff::new(entry!(
            0x00d4_3aa0,
            collection_ops::hkpshapecollectionagent::hkp_shape_collection_agent_linear_cast(
                Ptr, Ptr, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let records: u32 = 4;
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(32);
            let area = e.mem.alloc(12 * records.max(1));
            e.mem.set_u32(stream + 4, area);
            e.mem.set_u32(stream + 12, area);
            e.register_double(0x00fd_f044, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let (_stream, _start) = (stream, area);
            let log: Log = Rc::new(RefCell::new(vec![]));
            let collection = collection(e, &[], &log);
            let entry = entry_with(e, collection);
            let sink = log.clone();
            e.register_double(AGENT_LINEAR_CAST, move |e, a| {
                let record = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect::<Vec<_>>();
                let mut words = vec![a[0]];
                words.extend(record);
                words.extend(&a[2..]);
                sink.borrow_mut().push(("agent", words));
                Ret::default()
            });
            let agent_a = object(e, 8, &[(0x14, AGENT_LINEAR_CAST)]);
            let agent_b = object(e, 8, &[(0x14, AGENT_LINEAR_CAST)]);
            let this = e.mem.alloc(0x20);
            let pairs = e.mem.alloc(16);
            for (i, (key, agent)) in [(5u32, agent_a), (9, agent_b)].into_iter().enumerate() {
                e.mem.set_u32(pairs + 8 * i as u32, key);
                e.mem.set_u32(pairs + 8 * i as u32 + 4, agent);
            }
            e.mem.set_u32(this + 0xc, pairs);
            e.mem.set_i32(this + 0x10, 2);
            args![this, entry, 1u32, 2u32, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_filtered_keys_are_dispatched_through_the_table() {
        Diff::new(entry!(0x00d4_3b90, collection_ops::hkpshapecollectionagent::the_filtered_keys_are_dispatched_through_the_table(Ptr, Ptr, Ptr, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let records: u32 = 4;
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(32);
                let area = e.mem.alloc(12 * records.max(1));
                e.mem.set_u32(stream + 4, area);
                e.mem.set_u32(stream + 12, area);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let (_stream, _start) = (stream, area);
                let log: Log = Rc::new(RefCell::new(vec![]));
                let collection = collection(e, &[4, 6, 8], &log);
                let first = entry_with(e, collection);

                let second_object = e.mem.alloc(0x20);
                e.mem.set_u32(second_object + 0xc, 2);
                let second = e.mem.alloc(8);
                e.mem.set_u32(second, second_object);

                let dispatcher = e.mem.alloc(0x1000);

                e.register_double(COLLECTION_CHILD, move |e, a| {
                    let child = a[2] + 0x100;
                    e.mem.set_u32(child + 0xc, a[1] - 4);
                    Ret {
                        eax: child,
                        ..Ret::default()
                    }
                });

                for (type_word, index) in [(0u32, 1u8), (4, 2)] {
                    e.mem
                        .set_u8(dispatcher + 0x20 * (type_word + 0xd) + 2, index);
                }

                for (index, target) in [(1u32, DISPATCHED), (2, DISPATCHED + 4)] {
                    e.mem
                        .set_u32(dispatcher + DISPATCH_TABLE + 0x14 * index, target);
                }
                let seen = Rc::new(RefCell::new(vec![]));
                for target in [DISPATCHED, DISPATCHED + 4] {
                    let sink = seen.clone();
                    e.register_double(target, move |e, a| {
                        let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
                        sink.borrow_mut().push((target, record, a[1..].to_vec()));
                        Ret::default()
                    });
                }
                let filter_owner = e.mem.alloc(0x20);
                let filter_table = e.mem.alloc(0x20);
                e.mem.set_u32(filter_table + 4, FILTER_SLOT_4);
                e.mem.set_u32(filter_owner + 0xc, filter_table);
                let third = e.mem.alloc(0x20);
                e.mem.set_u32(third, dispatcher);
                e.mem.set_u32(third + 0xc, filter_owner);
                let sink = log.clone();
                e.register_double(FILTER_SLOT_4, move |e, a| {
                    let enabled = a[6] != 6;
                    e.mem.set_u8(a[1], u8::from(enabled));
                    sink.borrow_mut().push(("filter", a.to_vec()));
                    Ret {
                        eax: a[1],
                        ..Ret::default()
                    }
                });
                args![first, second, third, 0xaau32, 0xbbu32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_shape_collection_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d4_3cd0,
            collection_ops::hkpshapecollectionagent::hkp_shape_collection_agent_get_penetrations(
                Ptr, Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let records: u32 = 4;
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(32);
            let area = e.mem.alloc(12 * records.max(1));
            e.mem.set_u32(stream + 4, area);
            e.mem.set_u32(stream + 12, area);
            e.register_double(0x00fd_f044, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let (_stream, _start) = (stream, area);
            let log: Log = Rc::new(RefCell::new(vec![]));
            let collection = collection(e, &[], &log);
            let entry = entry_with(e, collection);
            let agent_a = object(e, 8, &[(0xc, AGENT_SLOT_C)]);
            let agent_b = object(e, 8, &[(0xc, AGENT_SLOT_C)]);
            let agent_c = object(e, 8, &[(0xc, AGENT_SLOT_C)]);
            let sink = log.clone();
            e.register_double(AGENT_SLOT_C, move |e, a| {
                let record = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect::<Vec<_>>();
                let mut words = vec![a[0]];
                words.extend(record);
                words.extend(&a[2..]);
                sink.borrow_mut().push(("agent", words));

                if a[0] == agent_b {
                    e.mem.set_u8(a[4] + 4, 1);
                }
                Ret::default()
            });
            let this = agent_with_pairs(e, &[(5, agent_a), (6, agent_b), (7, agent_c)], 3);
            let output = e.mem.alloc(8);
            args![this, entry, 1u32, 2u32, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_static_penetrations_walk_stops_when_the_flag_is_set() {
        Diff::new(entry!(0x00d4_3dc0, collection_ops::hkpshapecollectionagent::the_static_penetrations_walk_stops_when_the_flag_is_set(Ptr, Ptr, Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let records: u32 = 4;
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(32);
                let area = e.mem.alloc(12 * records.max(1));
                e.mem.set_u32(stream + 4, area);
                e.mem.set_u32(stream + 12, area);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let (_stream, _start) = (stream, area);
                let log: Log = Rc::new(RefCell::new(vec![]));
                let (first, second, third) = static_scene(e, &log, 0x9a4);
                let fourth = e.mem.alloc(8);
                e.mem.set_u8(fourth + 4, 1);
                args![first, second, third, fourth].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_95_draws_the_two_counts_and_writes_the_low_count_back {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::collection_ops;
    use std::rc::Rc;
    const DRAW_ARROW: u32 = 0x00d6_7a50;
    const EMPTY_DESTRUCTOR: u32 = 0x00a2_9680;
    const ENTITY_REMOVE_LISTENER: u32 = 0x00c9_c670;
    const LARGEST_COMPONENT: u32 = 0x00d6_79c0;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_FIND_KEY: u32 = 0x00cb_18f0;
    const MAP_REMOVE: u32 = 0x00cb_1fb0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_BUFFER_CONSTRUCT: u32 = 0x00cb_bd80;
    const STRING_BUFFER_FORMAT: u32 = 0x00d6_1d00;
    const TEXT_SCALE: u32 = 0x0101_e2bc;
    const WORLD_REMOVE_ISLAND_ACTIVATION_LISTENER: u32 = 0x00c9_1a20;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
    const ALLOCATOR: u32 = 0x0900_0120;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;
    const FREE_ARRAY: u32 = 0x0900_0203;
    const GET_TAG: u32 = 0x0900_0204;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const PROCESS_OBJECT_VTABLE: u32 = 0x0900_0160;
    const RESERVE: u32 = 0x00c9_0940;
    const ROUTER: u32 = 0x0900_0100;
    const STRING_DATA_OFFSET: u32 = 0xc;
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn draws_the_two_counts_and_writes_the_low_count_back() {
        Diff::new(entry!(0x00d6_8030, collection_ops::support_95_draws_the_two_counts_and_writes_the_low_count_back::draws_the_two_counts_and_writes_the_low_count_back(Ptr, u32, i32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let value: u32 = 0x0200_0005;

                e.map(0x0900_0000, 0x1000);
                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::default();

                e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    WORLD_REMOVE_ISLAND_ACTIVATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    ENTITY_REMOVE_LISTENER,
                    MAP_REMOVE,
                    MAP_CLEAR_AND_DEALLOCATE,
                    EMPTY_DESTRUCTOR,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let seen = Rc::clone(&log);
                e.register_double(RESERVE, move |e, a| {
                    seen.borrow_mut().push((RESERVE, a.to_vec()));
                    let array = a[1];
                    let data = e.mem.alloc(16);
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, 4);
                    Ret::default()
                });
                e.mem.set_u32(PROCESS_OBJECT_VTABLE + 4, GET_TAG);
                record(e, &log, GET_TAG, 0x7777);
                let this = e.mem.alloc(0x80);
                e.mem.set_u32(this + 8, PROCESS_OBJECT_VTABLE);
                e.mem.set_u32(this + 0x18, 0x5ee5);
                let data = e.mem.alloc(0x20);
                e.mem.set_u32(data + 8 + 4, value);
                e.mem.set_u32(this + 0x34, data);
                e.mem.set_u32(this + 0x3c, 3);
                e.mem.set_u32(TEXT_SCALE, 0.1f32.to_bits());
                let seen = Rc::clone(&log);
                e.register_double(MAP_FIND_KEY, move |_, a| {
                    seen.borrow_mut().push((MAP_FIND_KEY, a.to_vec()));
                    Ret {
                        eax: if a[1] == 0xe1 { 1 } else { 4 },
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(STRING_BUFFER_CONSTRUCT, move |e, a| {
                    seen.borrow_mut()
                        .push((STRING_BUFFER_CONSTRUCT, a.to_vec()));

                    e.mem.set_u32(a[0], a[0] + STRING_DATA_OFFSET);
                    e.mem.set_u32(a[0] + 4, 1);
                    e.mem.set_u32(a[0] + 8, 0x8000_0080);
                    Ret::default()
                });
                record(e, &log, STRING_BUFFER_FORMAT, 0);
                record(e, &log, DRAW_ARROW, 0);
                record(e, &log, LARGEST_COMPONENT, 3);
                let (_log, this) = (log, this);
                args![this, 0xe1u32, 3i32].to_vec()
            })
            .goes_by_address(&[0x00cb_18f0,0x00cb_bd80,0x00d6_7a50,0x00c8_5750]).run()
            .assert_same();
    }

    #[test]
    fn shows_every_entity_with_the_largest_axis_of_the_world() {
        Diff::new(entry!(0x00d6_8130, collection_ops::support_95_draws_the_two_counts_and_writes_the_low_count_back::shows_every_entity_with_the_largest_axis_of_the_world(Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let value: u32 = 0x0200_0005;

                e.map(0x0900_0000, 0x1000);
                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::default();

                e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    WORLD_REMOVE_ISLAND_ACTIVATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    ENTITY_REMOVE_LISTENER,
                    MAP_REMOVE,
                    MAP_CLEAR_AND_DEALLOCATE,
                    EMPTY_DESTRUCTOR,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let seen = Rc::clone(&log);
                e.register_double(RESERVE, move |e, a| {
                    seen.borrow_mut().push((RESERVE, a.to_vec()));
                    let array = a[1];
                    let data = e.mem.alloc(16);
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, 4);
                    Ret::default()
                });
                e.mem.set_u32(PROCESS_OBJECT_VTABLE + 4, GET_TAG);
                record(e, &log, GET_TAG, 0x7777);
                let this = e.mem.alloc(0x80);
                e.mem.set_u32(this + 8, PROCESS_OBJECT_VTABLE);
                e.mem.set_u32(this + 0x18, 0x5ee5);
                let data = e.mem.alloc(0x20);
                e.mem.set_u32(data + 8 + 4, value);
                e.mem.set_u32(this + 0x34, data);
                e.mem.set_u32(this + 0x3c, 3);
                e.mem.set_u32(TEXT_SCALE, 0.1f32.to_bits());
                let seen = Rc::clone(&log);
                e.register_double(MAP_FIND_KEY, move |_, a| {
                    seen.borrow_mut().push((MAP_FIND_KEY, a.to_vec()));
                    Ret {
                        eax: if a[1] == 0xe1 { 1 } else { 4 },
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(STRING_BUFFER_CONSTRUCT, move |e, a| {
                    seen.borrow_mut()
                        .push((STRING_BUFFER_CONSTRUCT, a.to_vec()));

                    e.mem.set_u32(a[0], a[0] + STRING_DATA_OFFSET);
                    e.mem.set_u32(a[0] + 4, 1);
                    e.mem.set_u32(a[0] + 8, 0x8000_0080);
                    Ret::default()
                });
                record(e, &log, STRING_BUFFER_FORMAT, 0);
                record(e, &log, DRAW_ARROW, 0);
                record(e, &log, LARGEST_COMPONENT, 3);
                let (_log, viewer) = (log, this);
                let this = viewer + 0x2c;
                let island_entities = |e: &mut Engine, entities: &[u32]| {
                    let island = e.mem.alloc(0x60);
                    let data = e.mem.alloc(4 * entities.len() as u32 + 4);
                    for (i, v) in entities.iter().enumerate() {
                        e.mem.set_u32(data + 4 * i as u32, *v);
                    }
                    e.mem.set_u32(island + 0x48, data);
                    e.mem.set_u32(island + 0x4c, entities.len() as u32);
                    island
                };
                let world = e.mem.alloc(0x80);
                let first = island_entities(e, &[0xe2, 0xe3]);
                let second = island_entities(e, &[0xe4]);
                let single = island_entities(e, &[0xe5]);
                let list = e.mem.alloc(8);
                e.mem.set_u32(list, first);
                e.mem.set_u32(list + 4, second);
                e.mem.set_u32(world + 0x28, list);
                e.mem.set_u32(world + 0x2c, 2);
                e.mem.set_u32(world + 0x20, single);
                args![this, world].to_vec()
            })
            .goes_by_address(&[0x00d6_79c0,0x00d6_8030]).run()
            .assert_same();
    }
}

mod hkpsymmetricagentlinearcast {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{collection_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const NEGATE_MASK: u32 = 0x010c_4c00;
    fn contact_point(e: &mut Engine) -> u32 {
        let point = e.mem.alloc(0x30);
        store_vec(e, point, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, point + 0x10, [0.5, 0.25, 2.0, 3.0]);
        e.mem.set_u32(point + 0x20, 7);
        e.mem.set_u32(point + 0x24, 8);
        point
    }
    fn inner_collector(e: &mut Engine, status: u32) -> (u32, Received) {
        let received: Received = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&received);
        e.register_double(INNER_SLOT_DOUBLE, move |e, a| {
            let words = std::array::from_fn(|index| e.mem.u32(a[1] + 4 * index as u32));
            sink.borrow_mut().push((a[1], words));
            Ret::default()
        });
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, INNER_SLOT_DOUBLE);
        let inner = e.mem.alloc(0x20);
        e.mem.set_u32(inner, vtable);
        e.mem.set_u32(inner + 4, status);
        (inner, received)
    }
    const INNER_SLOT_DOUBLE: u32 = 0x0900_0004;
    type Received = crate::Observations<(u32, [u32; 10])>;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn hkp_symmetric_agent_flip_collector_add_cd_point() {
        Diff::new(entry!(0x00da_7070, collection_ops::hkpsymmetricagentlinearcast::hkp_symmetric_agent_flip_collector_add_cd_point(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for lane in 0..4u32 {
                    let sign = if lane < 3 { 0x8000_0000 } else { 0 };
                    e.mem.set_u32(NEGATE_MASK + 4 * lane, sign);
                }

                let (inner, _received) = inner_collector(e, 0x7fa0_0001);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 8, inner);
                let point = contact_point(e);
                args![this, point].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_flip_cast_collector_add_cd_point() {
        Diff::new(entry!(0x00da_70e0, collection_ops::hkpsymmetricagentlinearcast::hkp_symmetric_agent_flip_cast_collector_add_cd_point(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for lane in 0..4u32 {
                    let sign = if lane < 3 { 0x8000_0000 } else { 0 };
                    e.mem.set_u32(NEGATE_MASK + 4 * lane, sign);
                }

                let (inner, _received) = inner_collector(e, 0x1234);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x20, inner);
                store_vec(e, this + 0x10, [10.0, 20.0, 30.0, 40.0]);
                let point = contact_point(e);
                args![this, point].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkp1dbilateralconstraintbuildjacobian {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::collection_ops;
    const BUILD_BALL_SOCKET: u32 = 0x00d6_c970;
    type Lanes = [f32; 4];
    const X87_SQRT: u32 = 0x00ec_6040;
    fn store(e: &mut Engine, address: u32, lanes: Lanes) {
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *value);
        }
    }
    fn data(e: &mut Engine, at_20: f32, at_24: f32) -> u32 {
        let first = body(e, [1.0, 0.0, 0.0], [1.0, 1.0, 1.0, 2.0]);
        let second = body(e, [0.0, 2.0, 0.0], [1.0, 1.0, 1.0, 3.0]);
        let data = e.mem.alloc(0x40);
        e.mem.set_f32(data + 0x20, at_20);
        e.mem.set_f32(data + 0x24, at_24);
        e.mem.set_u32(data + 0x30, first);
        e.mem.set_u32(data + 0x34, second);
        data
    }
    fn body(e: &mut Engine, position: [f32; 3], mass: Lanes) -> u32 {
        let body = e.mem.alloc(0x80);
        store(e, body + 0x30, mass);
        store(e, body + 0x40, [position[0], position[1], position[2], 0.0]);
        store(e, body + 0x50, [1.0, 0.0, 0.0, 0.0]);
        store(e, body + 0x60, [0.0, 1.0, 0.0, 0.0]);
        store(e, body + 0x70, [0.0, 0.0, 1.0, 0.0]);
        body
    }
    #[test]
    fn hk_stabilized_ball_socket_constraint_build_jacobian_no_schema() {
        Diff::new(entry!(0x00dc_fc00, collection_ops::hkp1dbilateralconstraintbuildjacobian::hk_stabilized_ball_socket_constraint_build_jacobian_no_schema(u32, u32, f32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let w: [f32; 3] = [0.0, 0.0, 16.0];
                e.map(0x0100_0000, 0x0030_0000);
                e.register_double(BUILD_BALL_SOCKET, move |e, a| {
                    for (index, offset) in [0x0cu32, 0x3c, 0x6c].into_iter().enumerate() {
                        e.mem.set_f32(a[3] + offset, w[index]);
                    }
                    Ret::default()
                });
                e.register(X87_SQRT, |_, a| {
                    let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                    Ret {
                        st0: value.sqrt(),
                        ..Ret::default()
                    }
                });
                let data = data(e, 4.0, 5.0);
                let record = e.mem.alloc(0x100);
                let first = e.mem.alloc(0x10);
                let second = e.mem.alloc(0x10);
                store(e, second, [0.0, 4.0, 0.0, 0.0]);
                args![first, second, 0.25f32, data, record].to_vec()
            })
            .goes_by_address(&[0x00d6_c970]).run()
            .assert_same();
    }
}

mod hkdisplayaabb {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::collection_ops;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn extents_box(e: &mut Engine) -> u32 {
        let this = dirty_box(e);
        for (offset, value) in [(0x60, 1.0f32), (0x64, 2.0), (0x68, 3.0), (0x6c, 9.0)] {
            e.mem.set_f32(this + offset, value);
        }
        for (offset, value) in [(0x70, 10.0f32), (0x74, 20.0), (0x78, 30.0), (0x7c, 9.0)] {
            e.mem.set_f32(this + offset, value);
        }
        this
    }
    fn install_reserve(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            let old = e.mem.u32(a[1]);
            let size = e.mem.u32(a[1] + 4);
            let grown = (e.mem.alloc(a[2] * a[3] + 16) + 15) & !15;
            for word in 0..size * 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(grown + 4 * word, value);
            }
            e.mem.set_u32(a[1], grown);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }
    fn dirty_box(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x80);
        for offset in (0..0x80).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    #[test]
    fn hk_display_aabb_build_geometry() {
        Diff::new(entry!(
            0x00de_15c0,
            collection_ops::hkdisplayaabb::hk_display_aabb_build_geometry(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            install_reserve(e);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, 0x0900_0044);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x0900_0044, move |e, _| Ret {
                eax: e.mem.alloc(0x18),
                ..Ret::default()
            });

            let this = extents_box(e);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .run()
        .assert_same();
    }
}

mod hkdisplaybox {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::collection_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    fn extents_box(e: &mut Engine) -> u32 {
        let this = dirty_box(e);
        for (offset, value) in [(0x60, 1.0f32), (0x64, 2.0), (0x68, 3.0), (0x6c, 9.0)] {
            e.mem.set_f32(this + offset, value);
        }
        this
    }
    fn install_reserve(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            let old = e.mem.u32(a[1]);
            let size = e.mem.u32(a[1] + 4);
            let grown = (e.mem.alloc(a[2] * a[3] + 16) + 15) & !15;
            for word in 0..size * 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(grown + 4 * word, value);
            }
            e.mem.set_u32(a[1], grown);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }
    fn install_transform(e: &mut Engine, marker: u32) -> TransformLog {
        let log = TransformLog::default();
        let sink = Rc::clone(&log);
        e.register_double(SET_TRANSFORMED_POS, move |e, a| {
            let vector = words(e, a[2], 4);
            let call = sink.borrow().len() as u32;
            sink.borrow_mut().push((a[0], a[1], a[2], vector.clone()));
            for (i, word) in vector.iter().take(3).enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, *word);
            }
            e.mem.set_u32(a[0] + 12, marker + call);
            Ret::default()
        });
        log
    }
    type TransformLog = Rc<RefCell<Vec<TransformCall>>>;
    fn dirty_box(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x80);
        for offset in (0..0x80).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }
    fn words(e: &Engine, address: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(address + 4 * i)).collect()
    }
    type TransformCall = (u32, u32, u32, Vec<u32>);
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    #[test]
    fn hk_display_box_build_geometry() {
        Diff::new(entry!(
            0x00de_2190,
            collection_ops::hkdisplaybox::hk_display_box_build_geometry(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            install_reserve(e);
            let transforms = install_transform(e, 0x2000);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, 0x0900_0044);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x0900_0044, move |e, _| Ret {
                eax: e.mem.alloc(0x18),
                ..Ret::default()
            });

            let _transforms = transforms;
            let this = extents_box(e);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00c7_f640])
        .run()
        .assert_same();
    }
}

mod hkpmountedballgun {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::collection_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_COPY: u32 = 0x00cb_1260;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ALLOC_DOUBLE: u32 = 0x0900_0012;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    #[test]
    fn hk_queue_hkp_rigid_body_p_set_capacity() {
        Diff::new(entry!(
            0x00e4_5460,
            collection_ops::hkpmountedballgun::hk_queue_hkp_rigid_body_p_set_capacity(Ptr, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let capacity: u32 = 4;
            let head: u32 = 1;
            let values: &[u32] = &[1, 2];

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOC_DOUBLE);
            e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(ALLOC_DOUBLE, move |e, a| {
                sink.borrow_mut().push((ALLOC_DOUBLE, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            log_callees(e, &log, &[FREE_SLOT_DOUBLE]);
            e.register_double(MEMORY_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            let queue = e.mem.alloc(0x14);
            if capacity != 0 {
                let data = e.mem.alloc(4 * capacity);
                e.mem.set_u32(queue, data);
                for (index, value) in values.iter().enumerate() {
                    let slot = (head + index as u32) % capacity;
                    e.mem.set_u32(data + 4 * slot, *value);
                }
                e.mem
                    .set_u32(queue + 0xc, (head + values.len() as u32) % capacity);
            }
            e.mem.set_u32(queue + 4, capacity);
            e.mem.set_u32(queue + 8, head);
            e.mem.set_u32(queue + 0x10, values.len() as u32);
            let (_log, queue) = (log, queue);
            args![queue, 4i32].to_vec()
        })
        .run()
        .assert_same();
    }
}
