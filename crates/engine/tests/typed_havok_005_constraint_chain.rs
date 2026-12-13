//! The differential tests of the havok-005 functions (the `engine_typed::havok` family) of
//! `bhkConstraintChain`: the Cinfo's binary load and save, the destructor and save, the entity
//! registration and comparison, `Init`, `Add`, `Remove`, `ProcessEntities`, `CopyCinfo`,
//! `LinkObject` and `CopyMembers`, each native version against its translation on the same
//! memory and inputs.
//!
//! The family is [`Threads::Both`], so every comparison runs under the main thread's and the
//! Havok threads' control words. Callees outside the family are doubled; a callee that is a
//! family member runs for real, as it does in play, so its own callees are doubled too.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};

fn answer(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

mod constraint_chain {
    use super::*;
    use engine_typed::havok::constraint_chain as cc;

    const SCOPE_WORD: u32 = 0x2b4;
    const READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
    const GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
    const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
    const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
    const CONSTRAINT_SAVE_BINARY: u32 = 0x00c8_9920;
    const CONSTRAINT_REGISTER_STREAMABLES: u32 = 0x00c8_98e0;
    const CONSTRAINT_IS_EQUAL: u32 = 0x00c8_96c0;
    const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
    const CONSTRAINT_COPY_CINFO: u32 = 0x00c8_9c80;
    const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
    const CONSTRAINT_LINK_OBJECT: u32 = 0x00c8_9860;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const INSTANCE_CONSTRUCT: u32 = 0x00dd_0530;
    const INSTANCE_ADD_ENTITY: u32 = 0x00dd_04d0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_ADD: u32 = 0x00c6_b320;
    const WORLD_REMOVE: u32 = 0x00c6_8d50;
    const NO_EFFECT: u32 = 0x00a2_9680;
    const OSTREAM_CONSTRUCT: u32 = 0x00cc_0500;
    const OSTREAM_WRITE_STRING: u32 = 0x00cc_01c0;
    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const ERROR_REPORTER: u32 = 0x0126_8360;
    const INSTANCE_COUNT: u32 = 0x0126_8f80;
    const WRITER: u32 = 0x0900_0060;
    const READER_OBJECT: u32 = 0x0900_0070;
    const READER: u32 = 0x0900_0071;

    fn object_with_slots(e: &mut Engine, vtable: u32, size: u32, slots: &[(u32, u32)]) -> u32 {
        let mut table = vec![0u32; 0x100];
        for (offset, target) in slots {
            table[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(vtable, &table);
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }

    fn route_memory(e: &mut Engine, router: u32) {
        const ROUTER_INDEX: u32 = 0x0126_8108;
        const TLS_GET_VALUE: u32 = 0x00fd_f044;
        const ROUTER_CELL: u32 = 0x0900_0f00;
        e.map(ROUTER_INDEX, 4);
        e.set_global(ROUTER_INDEX, 7u32);
        e.map(ROUTER_CELL, 4);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register_double(TLS_GET_VALUE, |e, a| {
            answer(if a[0] == 7 { e.mem.u32(ROUTER_CELL) } else { 0 })
        });
    }

    /// The memory router with an allocator whose allocation (virtual `+4`) hands out zeroed
    /// blocks; `hkArrayUtil::_reserve` allocates the buffer and records the capacity.
    fn install_router(e: &mut Engine) -> u32 {
        let allocator = object_with_slots(
            e,
            0x0200_1000,
            0x20,
            &[
                (4, 0x0900_0010),
                (8, 0x0900_0011),
                (0xc, 0x0900_0012),
                (0x10, 0x0900_0013),
                (0x14, 0x0900_0014),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        e.register_double(0x0900_0010, |e, a| answer(e.mem.alloc(a[1])));
        e.register(0x0900_0011, nothing);
        e.register(0x0900_0013, nothing);
        e.register_double(0x0900_0012, |e, a| {
            let size = e.mem.u32(a[1]);
            let block = e.mem.alloc(size);
            e.mem.set_u32(a[1], size);
            answer(block)
        });
        e.register(0x00ec_44d0, nothing);
        e.register_double(0x0900_0014, |e, a| {
            let size = e.mem.u32(a[3]);
            let block = e.mem.alloc(size);
            e.mem.set_u32(a[3], size);
            answer(block)
        });
        allocator
    }

    /// A chain object whose Havok constraint holds the entities `entities`.
    fn chain_with_entities(e: &mut Engine, entities: &[u32]) -> (u32, u32) {
        let this = e.mem.alloc(0x14);
        let object = e.mem.alloc(0x48);
        let data = e.mem.alloc(0x40);
        for (index, entity) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entity);
        }
        e.mem.set_u32(this + 8, object);
        e.mem.set_u32(object + 0x38, data);
        e.mem.set_u32(object + 0x3c, entities.len() as u32);
        (this, object)
    }

    #[test]
    fn cinfo_load_binary_reads_the_link_ids_then_the_base() {
        Diff::new(entry!(
            0x00d5_3200,
            cc::hk_constraint_chain_cinfo_load_binary(Ptr, Ptr)
        ))
        .goes_by_address(&[CINFO_LOAD_BINARY])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(READ_MULTIPLE_LINK_IDS, nothing);
            e.register(CINFO_LOAD_BINARY, nothing);
            let this = object_with_slots(e, 0x0200_0000, 0x20, &[(0x10, 0x0900_0001)]);
            e.register(0x0900_0001, nothing);
            let stream = e.mem.alloc(0x300);
            let reader = e.mem.alloc(0x20);
            e.mem.set_u32(reader + 8, READER);
            e.mem.set_u32(stream + 0x24c, reader);
            e.register(READER, |_, a| a[2].into_ret());
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destructor_kills_counts_down_and_runs_the_base() {
        Diff::new(entry!(
            0x00d5_3220,
            cc::bhk_constraint_chain_destructor(Ptr)
        ))
        .goes_by_address(&[CONSTRAINT_DESTRUCT])
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(0x00fd_f1c4, nothing);
            e.register(CONSTRAINT_DESTRUCT, nothing);
            e.map(INSTANCE_COUNT, 4);
            e.mem.set_u32(INSTANCE_COUNT, 5);
            let this = e.mem.alloc(0x14);
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn save_binary_forwards_to_the_base() {
        Diff::new(entry!(
            0x00d5_3290,
            cc::bhk_constraint_chain_save_binary(Ptr, Ptr)
        ))
        .goes_by_address(&[CONSTRAINT_SAVE_BINARY])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(CONSTRAINT_SAVE_BINARY, nothing);
            vec![e.mem.alloc(0x14), e.mem.alloc(0x300)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn register_streamables_registers_each_entity_wrapper() {
        Diff::new(entry!(
            0x00d5_32a0,
            cc::bhk_constraint_chain_register_streamables(Ptr, Ptr) -> u8
        ))
        .goes_by_address(&[CONSTRAINT_REGISTER_STREAMABLES])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(CONSTRAINT_REGISTER_STREAMABLES, |_, _| answer(1));
            let mut entities = vec![];
            for _ in 0..2 {
                let wrapper = object_with_slots(e, 0x0200_2000, 0x20, &[(0x54, 0x0900_0020)]);
                let entity = e.mem.alloc(0x20);
                e.mem.set_u32(entity + 0xc, wrapper);
                entities.push(entity);
            }
            e.register(0x0900_0020, nothing);
            let (this, _) = chain_with_entities(e, &entities);
            vec![this, 0x9000]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn is_equal_compares_the_entity_pointers() {
        Diff::new(entry!(
            0x00d5_32f0,
            cc::bhk_constraint_chain_is_equal(Ptr, Ptr) -> bool
        ))
        .goes_by_address(&[CONSTRAINT_IS_EQUAL])
        .inputs(&[Input::Of(&[0u32, 1, 2])])
        .setup(|e, c| {
            e.register(CONSTRAINT_IS_EQUAL, |_, _| answer(1));
            let (a, _) = chain_with_entities(e, &[0x10, 0x20, 0x30]);
            let (b, _) = match c.word(0) {
                0 => chain_with_entities(e, &[0x10, 0x20, 0x30]),
                1 => chain_with_entities(e, &[0x10, 0x20, 0x31]),
                _ => chain_with_entities(e, &[0x10, 0x20]),
            };
            vec![a, b]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cinfo_save_binary_writes_the_count_and_the_link_ids() {
        Diff::new(entry!(
            0x00d5_3360,
            cc::hk_constraint_chain_cinfo_save_binary(Ptr, Ptr)
        ))
        .goes_by_address(&[CINFO_SAVE_BINARY])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(CINFO_SAVE_BINARY, nothing);
            let this = e.mem.alloc(0x30);
            let array = e.mem.alloc(0x10);
            let entity = e.mem.alloc(0x20);
            e.mem.set_u32(entity + 0xc, 0x7777);
            e.mem.set_u32(array, entity);
            e.mem.set_u32(this + 0x14, array);
            e.mem.set_u32(this + 0x18, 2);
            let stream = object_with_slots(e, 0x0200_3000, 0x300, &[(0x30, 0x0900_0030)]);
            e.register(0x0900_0030, nothing);
            let output = e.mem.alloc(0x20);
            e.mem.set_u32(output + 0xc, WRITER);
            e.mem.set_u32(output + 4, 10);
            e.mem.set_u32(stream + 0x250, output);
            e.register(WRITER, |e, a| {
                let count = e.mem.u32(a[1]);
                e.mem.set_u32(a[0] + 0x10, count);
                let size = e.mem.u32(a[3]);
                e.mem.set_u32(a[0] + 0x14, size);
                a[2].into_ret()
            });
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init_creates_the_instance_from_the_cinfo() {
        Diff::new(entry!(0x00d5_33e0, cc::bhk_constraint_chain_init(Ptr, Ptr)))
            .goes_by_address(&[MEMORY_ROUTER])
            .inputs(&[Input::Word, Input::Of(&[1u32])])
            .setup(|e, c| {
                install_router(e);
                let this = object_with_slots(
                    e,
                    0x0200_4000,
                    0x14,
                    &[(0x8c, 0x0900_0041), (0xbc, 0x0900_0042)],
                );
                e.register(0x0900_0041, nothing);
                e.register(0x0900_0042, nothing);
                e.register(INSTANCE_CONSTRUCT, |_, a| a[0].into_ret());
                e.register(INSTANCE_ADD_ENTITY, nothing);
                e.register(REMOVE_REFERENCE, nothing);
                let cinfo = e.mem.alloc(0x30);
                let array = e.mem.alloc(0x10);
                e.mem.set_u32(cinfo + 4, 0x5555);
                e.mem.set_u32(cinfo + 0x14, array);
                let count = if c.word(1) == 0 { 0 } else { 2 };
                e.mem.set_u32(cinfo + 0x18, count);
                e.mem.set_u32(array, 0xe1);
                e.mem.set_u32(array + 4, 0xe2);
                let base = if c.word(1) == 0 { 0 } else { cinfo + 4 };
                vec![this, base]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn add_adds_the_constraint_to_a_different_world() {
        Diff::new(entry!(0x00d5_34e0, cc::bhk_constraint_chain_add(Ptr, Ptr) -> bool))
            .inputs(&[Input::Of(&[0u32, 1, 2])])
            .setup(|e, c| {
                let (this, _) = chain_with_entities(e, &[]);
                let scenario = c.word(0);
                let mut table = vec![0u32; 0x100];
                table[0x94 / 4] = 0x0900_0051;
                table[0xa0 / 4] = 0x0900_0052;
                table[0xd8 / 4] = 0x0900_0053;
                e.put_vtable(0x0200_5000, &table);
                e.mem.set_u32(this, 0x0200_5000);
                let world = object_with_slots(e, 0x0200_6000, 0x40, &[(0x94, 0x0900_0061)]);
                e.register(0x0900_0051, |_, _| answer(0x111));
                e.register(0x0900_0052, nothing);
                e.register(0x0900_0053, nothing);
                e.register_double(0x0900_0061, move |_, _| {
                    answer(if scenario == 1 { 0x111 } else { 0x222 })
                });
                e.register(WORLD_ADD, nothing);
                if scenario == 2 {
                    vec![this, 0]
                } else {
                    vec![this, world]
                }
            })
            .run()
            .assert_same();
    }

    #[test]
    fn remove_removes_the_constraint_from_its_world() {
        Diff::new(entry!(0x00d5_35d0, cc::bhk_constraint_chain_remove(Ptr) -> u8))
            .inputs(&[Input::Of(&[0u32, 1])])
            .setup(|e, c| {
                let (this, _) = chain_with_entities(e, &[]);
                let mut table = vec![0u32; 0x100];
                table[0x94 / 4] = 0x0900_0071;
                table[0xd8 / 4] = 0x0900_0072;
                e.put_vtable(0x0200_5000, &table);
                e.mem.set_u32(this, 0x0200_5000);
                let owner = e.mem.alloc(0x360);
                let has_world = c.word(0) != 0;
                if has_world {
                    e.mem.set_u32(owner + 0x350, 0x4000);
                }
                e.register_double(0x0900_0071, move |_, _| answer(owner));
                e.register(0x0900_0072, nothing);
                e.register(WORLD_REMOVE, |_, _| answer(1));
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn process_entities_prepares_the_entities_and_reports_unlinked_ones() {
        Diff::new(entry!(
            0x00d5_36a0,
            cc::bhk_constraint_chain_process_entities(Ptr, Ptr, bool) -> bool
        ))
        .inputs(&[Input::Of(&[0u32, 1]), Input::Of(&[0u32, 1])])
        .setup(|e, c| {
            let (this, world) = {
                let (this, _) = chain_with_entities(e, &[]);
                let world = e.mem.alloc(0x40);
                (this, world)
            };
            let mut this_table = vec![0u32; 0x100];
            this_table[0xc8 / 4] = 0x0900_0081;
            this_table[0xcc / 4] = 0x0900_0082;
            e.put_vtable(0x0200_5000, &this_table);
            e.mem.set_u32(this, 0x0200_5000);
            let mut world_table = vec![0u32; 0x100];
            world_table[0x94 / 4] = 0x0900_0083;
            e.put_vtable(0x0200_6000, &world_table);
            e.mem.set_u32(world, 0x0200_6000);
            e.mem.set_u32(world + 0x18, 1);
            e.register(0x0900_0081, nothing);
            e.register_double(0x0900_0082, |e, _| {
                let source = e.mem.alloc(0x40);
                e.mem.set_u32(source + 0x2c, 0xabcd_1234);
                answer(source)
            });
            e.register_double(0x0900_0083, |e, _| {
                let object = e.mem.alloc(0x40);
                e.mem.set_u32(object + 0x24, 0x66);
                answer(object)
            });
            e.register(NO_EFFECT, nothing);
            let entities = [e.mem.alloc(0x40), e.mem.alloc(0x40)];
            for entity in entities {
                let wrapper = object_with_slots(
                    e,
                    0x0200_7000,
                    0x20,
                    &[
                        (0x94, 0x0900_0084),
                        (0x9c, 0x0900_0085),
                        (0xc8, 0x0900_0086),
                    ],
                );
                e.mem.set_u32(entity + 0xc, wrapper);
                e.mem.set_u32(entity + 0x2c, 0x1111_2222);
                let havok = e.mem.alloc(0x20);
                e.mem.set_u32(wrapper + 8, havok);
                e.mem
                    .set_u32(havok + 8, if c.word(0) == 0 { 0x5000 } else { 0 });
            }
            e.register(0x0900_0084, |_, _| answer(0));
            e.register(0x0900_0085, nothing);
            e.register(0x0900_0086, nothing);
            let object = e.mem.u32(this + 8);
            let data = e.mem.u32(object + 0x38);
            e.mem.set_u32(data, entities[0]);
            e.mem.set_u32(data + 4, entities[1]);
            e.mem.set_u32(object + 0x3c, 2);
            vec![this, world, u32::from(c.word(0) == 0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_cinfo_sizes_and_fills_the_entity_array() {
        Diff::new(entry!(
            0x00d5_3900,
            cc::bhk_constraint_chain_copy_cinfo(Ptr, Ptr)
        ))
        .goes_by_address(&[CONSTRAINT_COPY_CINFO, MEMORY_ROUTER, ARRAY_RESERVE])
        .inputs(&[Input::Of(&[0u32, 1]), Input::Word])
        .setup(|e, c| {
            install_router(e);
            let (this, _) =
                chain_with_entities(e, if c.word(0) == 0 { &[] } else { &[0x10, 0x20] });
            let cinfo = e.mem.alloc(0x30);
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn link_object_sizes_and_fills_the_entity_array() {
        Diff::new(entry!(
            0x00d5_3970,
            cc::bhk_constraint_chain_link_object(Ptr, Ptr)
        ))
        .goes_by_address(&[MEMORY_ROUTER, ARRAY_RESERVE, CONSTRAINT_LINK_OBJECT])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            install_router(e);
            e.register(GET_NUMBER_OF_LINK_IDS, |_, _| answer(2));
            e.register(GET_OBJECT_FROM_LINK_ID, |e, _| {
                let object = e.mem.alloc(0x10);
                e.mem.set_u32(object + 8, 0xabc0);
                answer(object)
            });
            let cinfo = e.mem.alloc(0x30);
            let this = object_with_slots(e, 0x0200_8000, 0x14, &[(0xb4, 0x0900_0091)]);
            e.register_double(0x0900_0091, move |_, _| answer(cinfo + 4));
            let stream = e.mem.alloc(0x300);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_members_moves_the_wrappers_and_refills_the_array() {
        Diff::new(entry!(
            0x00d5_3a80,
            cc::bhk_constraint_chain_copy_members(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[MEMORY_ROUTER, ARRAY_RESERVE, CONSTRAINT_COPY_MEMBERS])
        .inputs(&[Input::Of(&[0u32, 1]), Input::Word])
        .setup(|e, c| {
            install_router(e);
            e.register(CONSTRAINT_COPY_MEMBERS, nothing);
            e.register(ARRAY_RESERVE, |e, a| {
                let block = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let cinfo = e.mem.alloc(0x30);
            let this = object_with_slots(e, 0x0200_8000, 0x14, &[(0xb4, 0x0900_0091)]);
            e.register_double(0x0900_0091, move |_, _| answer(cinfo + 4));
            let process = e.mem.alloc(0x20);
            let map =
                object_with_slots(e, 0x0200_9000, 0x20, &[(4, 0x0900_0092), (8, 0x0900_0093)]);
            e.mem.set_u32(process, map);
            let buckets = e.mem.alloc(8);
            e.mem.set_u32(map + 8, buckets);
            let wrapper = object_with_slots(e, 0x0200_a000, 0x20, &[(0x48, 0x0900_0094)]);
            e.register(0x0900_0092, |_, _| answer(0));
            e.register(0x0900_0093, |_, _| 0u32.into_ret());
            e.register_double(0x0900_0094, |e, _| {
                let clone = e.mem.alloc(0x20);
                e.mem.set_u32(clone + 8, 0xbeef);
                answer(clone)
            });
            let entity = e.mem.alloc(0x20);
            e.mem.set_u32(entity + 0xc, wrapper);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(array, entity);
            e.mem.set_u32(cinfo + 0x14, array);
            e.mem
                .set_u32(cinfo + 0x18, if c.word(0) == 0 { 0 } else { 1 });
            let item = e.mem.alloc(0x10);
            e.mem.set_u32(item + 4, wrapper);
            e.mem.set_u32(item + 8, 0);
            e.mem.set_u32(buckets, item);
            vec![this, e.mem.alloc(0x14), process]
        })
        .run()
        .assert_same();
    }
}
