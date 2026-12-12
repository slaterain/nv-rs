//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod bhkworld {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const HEAP_ALLOC: u32 = 0x00aa_3e40;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const HEAP_FREE: u32 = 0x00aa_4060;
    #[test]
    fn bhk_memory_allocator_block_alloc() {
        Diff::new(entry!(0x00c6_6170, object_ops::bhkworld::bhk_memory_allocator_block_alloc(Ptr, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let raw = 0x0300_0003;
                e.map(0x0300_0000, 0x1000);
                e.register_double(HEAP_ALLOC, move |_, _| ret(raw));

                args![0x5555u32, 0x20u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_memory_allocator_block_free() {
        Diff::new(entry!(
            0x00c6_61a0,
            object_ops::bhkworld::bhk_memory_allocator_block_free(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register_double(HEAP_FREE, move |_, _| Ret::default());
            let block = 0x0300_1010;
            e.map(0x0300_1000, 0x1000);
            e.mem.set_u8(block - 1, 8);

            args![0x5555u32, block, 0xfeedu32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_a_zero_counter_only_flushes_for_a_clear_flag_and_a_non_empty_list {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CALL_00C674D0: u32 = 0x00c6_74d0;
    const CALL_00C676E0: u32 = 0x00c6_76e0;
    const CALL_00C67850: u32 = 0x00c6_7850;
    const CALL_00C68A40: u32 = 0x00c6_8a40;
    const CALL_00C6AAC0: u32 = 0x00c6_aac0;
    const TRIM_LIMIT: u32 = 0x011a_fe80;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    #[test]
    fn a_zero_counter_only_flushes_for_a_clear_flag_and_a_non_empty_list() {
        Diff::new(entry!(0x00c6_b540, object_ops::support_21_a_zero_counter_only_flushes_for_a_clear_flag_and_a_non_empty_list::a_zero_counter_only_flushes_for_a_clear_flag_and_a_non_empty_list(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_7000, 0x1000);
                e.map(0x011a_f000, 0x1000);
                e.set_global(TRIM_LIMIT, 10u32);
                let log: Calls = Rc::default();
                for address in [
                    CALL_00C68A40,
                    CALL_00C676E0,
                    CALL_00C6AAC0,
                    CALL_00C67850,
                    CALL_00C674D0,
                ] {
                    record(e, address, 0, &log);
                }
                let this = e.mem.alloc(0x40);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_21_a_key_in_the_chain_gives_its_16_bit_value_only {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_core::types::NiTPointerMap;
    use engine_typed::havok::{object_ops, HAVOK};
    const EQUAL: u32 = 0x0040_0020;
    const HASH: u32 = 0x0040_0010;

    #[test]
    fn a_key_in_the_chain_gives_its_16_bit_value_only() {
        Diff::new(entry!(0x00c7_4990, object_ops::support_21_a_key_in_the_chain_gives_its_16_bit_value_only::a_key_in_the_chain_gives_its_16_bit_value_only(Ptr<NiTPointerMap>, u32, Ptr) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(HASH, |_, a| (a[1] % 2).into_ret());
                e.register(EQUAL, |_, a| (a[1] == a[2]).into_ret());
                let vtable = e.mem.alloc(12);
                e.mem.set_u32(vtable + 4, HASH);
                e.mem.set_u32(vtable + 8, EQUAL);
                let table = e.mem.alloc(8);
                let second = e.mem.alloc(12);
                e.mem.set_u32(second + 4, 7);
                e.mem.set_u32(second + 8, 70);
                let first = e.mem.alloc(12);
                e.mem.set_u32(first, second);
                e.mem.set_u32(first + 4, 5);
                e.mem.set_u32(first + 8, 0xffff_1234);
                e.mem.set_u32(table + 4, first);
                let map = e.mem.alloc(0x10);
                e.mem.set_u32(map, vtable);
                e.mem.set_u32(map + 4, 2);
                e.mem.set_u32(map + 8, table);
                let out = e.mem.alloc(4);
                e.mem.set_u32(out, 0xaaaa_aaaa);
                args![map, 5u32, out].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_21_stores_the_vtable_counts_down_and_runs_the_collision_object_body {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const COLLISION_OBJECT_DESTRUCTOR_BODY: u32 = 0x00c6_c290;
    const OBJECT_COUNT: u32 = 0x0126_7e60;
    #[test]
    fn stores_the_vtable_counts_down_and_runs_the_collision_object_body() {
        Diff::new(entry!(0x00c8_1550, object_ops::support_21_stores_the_vtable_counts_down_and_runs_the_collision_object_body::stores_the_vtable_counts_down_and_runs_the_collision_object_body(Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(OBJECT_COUNT, 4);
                e.mem.set_u32(OBJECT_COUNT, 3);
                e.register(COLLISION_OBJECT_DESTRUCTOR_BODY, |_, _| Ret::default());
                let this = e.mem.alloc(0x14);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const SERIALIZABLE_DESTRUCT: u32 = 0x00c8_77b0;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const SHAPE_COUNT: u32 = 0x0126_80f8;
    const ENTRY_TABLE: u32 = 0x011b_09d8;
    const REF_OBJECT_LINK: u32 = 0x00c8_7c90;
    const COMPUTE_SHAPE_VOLUME_MASS_PROPERTIES: u32 = 0x00cf_0690;
    const CLASS_RTTI: u32 = 0x0126_8100;
    const GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const GET_VIEWER_STRING_FORMATTED: u32 = 0x00a7_d4d0;
    const SCOPE_WORD: u32 = 0x2b4;
    const SERIALIZABLE_GET_VIEWER_STRINGS: u32 = 0x00c8_78c0;
    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
    #[test]
    fn bhk_shape_destructor() {
        Diff::new(entry!(
            0x00c8_4c50,
            object_ops::bhkshape::bhk_shape_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_77b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(SERIALIZABLE_KILL, |_, _| Ret::default());
            e.register(SERIALIZABLE_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(SHAPE_COUNT, 5);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_the_indexed_twelve_byte_entry() {
        Diff::new(entry!(
            0x00c8_4cd0,
            object_ops::bhkshape::copies_the_indexed_twelve_byte_entry(u32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            for (index, words) in [(0u32, [1u32, 2, 3]), (2, [7, 8, 9])] {
                for (n, word) in words.into_iter().enumerate() {
                    e.mem.set_u32(ENTRY_TABLE + index * 12 + 4 * n as u32, word);
                }
            }
            let out = e.mem.alloc(0x10);
            e.mem.set_u32(out + 0xc, 0x55);
            args![2u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_shape_link() {
        Diff::new(entry!(
            0x00c8_4e50,
            object_ops::bhkshape::bhk_shape_link(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(REF_OBJECT_LINK, |_, _| Ret::default());
            let object = e.mem.alloc(0x10);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, object);
            e.mem.set_u32(object + 8, 0x99);
            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_shape_calc_mass() {
        Diff::new(entry!(0x00c8_4e80, object_ops::bhkshape::bhk_shape_calc_mass(Ptr, Ptr) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(COMPUTE_SHAPE_VOLUME_MASS_PROPERTIES, |_, _| Ret::default());
                let object = e.mem.alloc(0x10);
                let this = e.mem.alloc(0x20);
                let properties = e.mem.alloc(0x10);
                e.mem.set_f32(properties + 4, 2.5);
                e.mem.set_u32(this + 8, object);
                args![this, properties].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00c8_51c0,
            object_ops::bhkshape::bhk_shape_get_viewer_strings(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(SERIALIZABLE_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(GET_VIEWER_STRING, |_, _| 0x1111u32.into_ret());
            e.register(GET_VIEWER_STRING_FORMATTED, |_, _| 0x2222u32.into_ret());
            e.register(STRING_ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
                Ret::default()
            });
            e.mem.set_u32(CLASS_RTTI, 0x4242);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, 0x25);
            let array = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x40);
            e.mem.set_u32(array + 4, base);
            e.mem.set_u16(array + 8, 1);
            e.mem.set_u16(array + 0xe, 4);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmemoryrouter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    fn heap_router(e: &mut Engine) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0x4500_0000, 0x4500_0001]);
        let router = e.mem.alloc(8);
        e.mem.set_u32(router, 0x4400_0000);
        e.register(0x4500_0000, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(0x4500_0001, |_, _| Ret::default());
        router
    }
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TLS_INDEX_01268108: u32 = 0x0126_8108;
    const TLS_SET_VALUE: u32 = 0x00fd_f04c;
    #[test]
    fn hk_memory_router_easy_alloc() {
        Diff::new(entry!(0x00c8_5690, object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let router = heap_router(e);

                args![router, 0x20u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_memory_router_easy_free() {
        Diff::new(entry!(
            0x00c8_56c0,
            object_ops::hkmemoryrouter::hk_memory_router_easy_free(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|_, _| args![0x1000u32, 0u32].to_vec())
        .run()
        .assert_same();
    }

    #[test]
    fn calls_slot_0x30_of_five_objects_in_order() {
        Diff::new(entry!(0x00c8_56f0, object_ops::hkmemoryrouter::calls_slot_0x30_of_five_objects_in_order(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let mut slots = vec![0u32; 12];
                slots.push(0x4500_0000);
                e.put_vtable(0x4400_0000, &slots);
                e.register(0x4500_0000, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
                let this = e.mem.alloc(0x20);
                let objects: Vec<u32> = (0..8).map(|_| e.mem.alloc(8)).collect();
                for (offset, object) in [0x14, 0x1c, 0x10, 0x18, 0xc].into_iter().zip(&objects) {
                    e.mem.set_u32(this + offset, *object);
                    e.mem.set_u32(*object, 0x4400_0000);
                }

                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_memory_router_replace_instance() {
        Diff::new(entry!(0x00c8_5730, object_ops::hkmemoryrouter::hk_memory_router_replace_instance(u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.set_global(TLS_INDEX_01268108, 7u32);
                e.register(TLS_SET_VALUE, |_, _| Ret {
                    eax: 1,
                    ..Ret::default()
                });
                e.register(TLS_GET_VALUE, |_, a| Ret {
                    eax: 0x5000 + a[0],
                    ..Ret::default()
                });

                args![0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn hkp_motion_set_mass() {
        Diff::new(entry!(
            0x00c8_6330,
            object_ops::hkpmotion::hkp_motion_set_mass(Ptr, f32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, 0x0900_0001);
            e.register_double(0x0900_0001, |_, _| Ret::default());
            let motion = e.mem.alloc(0x130);
            e.mem.set_u32(motion, vtable);

            args![motion, 4.0f32.to_bits()].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkmousespringaction {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const HK_MOUSE_SPRING_CONSTRUCT: u32 = 0x00cb_b560;
    const HK_SET_MAX_RELATIVE_FORCE: u32 = 0x00cb_b1b0;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    pub(crate) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    #[test]
    fn bhk_mouse_spring_action_init() {
        Diff::new(entry!(
            0x00c8_7260,
            object_ops::bhkmousespringaction::bhk_mouse_spring_action_init(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);

            let log: Calls = Rc::default();
            record(e, HK_SET_MAX_RELATIVE_FORCE, 0, &log);
            record(e, REMOVE_REFERENCE, 0, &log);
            record(e, 0x0900_0070, 0, &log);
            record(e, 0x0900_0074, 0, &log);
            let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
            let capture = Rc::clone(&seen);
            e.register_double(HK_MOUSE_SPRING_CONSTRUCT, move |e, a| {
                let mut words = vec![a[0]];
                words.extend((0..4).map(|lane| e.mem.u32(a[1] + 4 * lane)));
                words.extend((0..4).map(|lane| e.mem.u32(a[2] + 4 * lane)));
                words.extend(a[3..].iter().copied());
                capture.borrow_mut().push(words);
                ret(0x8800)
            });
            let this = vobject(e, 0x10, &[(0x8c, 0x0900_0070), (0xbc, 0x0900_0074)]);
            let info = e.mem.alloc(0x50);
            e.mem.set_u32(info + 4, 0x6000);
            for lane in 0..8 {
                e.mem.set_f32(info + 0x10 + 4 * lane, 1.0 + lane as f32);
            }
            e.mem.set_f32(info + 0x30, 10.0);
            e.mem.set_u32(info + 0x34, 0x7fa0_0000);
            e.mem.set_f32(info + 0x38, 12.0);
            e.mem.set_f32(info + 0x3c, 13.0);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkserializable {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops::layouts::BhkSerializable;
    use engine_typed::havok::{object_ops, HAVOK};
    const NI_COPY_MEMBERS: u32 = 0x00a5_d450;
    fn object(e: &mut Engine) -> u32 {
        e.put_vtable(
            OBJECT_VTABLE,
            &(0..0x30)
                .map(|slot| match slot * 4 {
                    0x8c => SET_HK_OBJECT_SLOT,
                    0x94 => GET_WORLD_SLOT,
                    0xa0 => REMOVE_SLOT,
                    0xa4 => POST_INIT_SLOT,
                    0xa8 => CINFO_SIZE_SLOT,
                    0xac => LOAD_CINFO_SLOT,
                    0xb0 => SET_CINFO_SLOT,
                    0xb4 => CREATE_CINFO_SLOT,
                    _ => 0,
                })
                .collect::<Vec<u32>>(),
        );
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, OBJECT_VTABLE);
        this
    }
    fn virtual_doubles(e: &mut Engine, cinfo: u32, size: u32) {
        e.register_double(CREATE_CINFO_SLOT, move |e, a| {
            e.mem.set_u8(a[1], 1);
            cinfo.into_ret()
        });
        e.register_double(CINFO_SIZE_SLOT, move |_, _| size.into_ret());
        for slot in [
            SET_HK_OBJECT_SLOT,
            REMOVE_SLOT,
            POST_INIT_SLOT,
            LOAD_CINFO_SLOT,
            SET_CINFO_SLOT,
        ] {
            e.register(slot, |_, _| Ret::default());
        }
    }
    const CINFO_SIZE_SLOT: u32 = 0x7000_00a8;
    const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;
    const GET_WORLD_SLOT: u32 = 0x7000_0094;
    const LOAD_CINFO_SLOT: u32 = 0x7000_00ac;
    const OBJECT_VTABLE: u32 = 0x7001_1000;
    const POST_INIT_SLOT: u32 = 0x7000_00a4;
    const REMOVE_SLOT: u32 = 0x7000_00a0;
    const SET_CINFO_SLOT: u32 = 0x7000_00b0;
    const SET_HK_OBJECT_SLOT: u32 = 0x7000_008c;
    const NI_LOAD_BINARY: u32 = 0x00a5_d610;
    const NI_STREAM_OBJECT: u32 = 0x00a8_9af0;
    const REF_OBJECT_SET_HK_OBJECT: u32 = 0x00c8_7c50;
    const MEMORY_FREE: u32 = 0x00aa_4060;
    const REF_OBJECT_DESTRUCTOR: u32 = 0x00c8_7d20;
    const SCOPE_WORD: u32 = 0x2b4;
    #[test]
    fn bhk_serializable_copy_members() {
        Diff::new(entry!(
            0x00c8_7600,
            object_ops::bhkserializable::bhk_serializable_copy_members(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(NI_COPY_MEMBERS, |_, _| Ret::default());
            virtual_doubles(e, 0x5000, 0);
            let this = object(e);
            let clone = object(e);
            args![this, clone, 0x9999u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_serializable_load_binary() {
        Diff::new(entry!(
            0x00c8_7650,
            object_ops::bhkserializable::bhk_serializable_load_binary(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(NI_LOAD_BINARY, |_, _| Ret::default());
            virtual_doubles(e, 0, 0);
            let this = object(e);
            args![this, 0x7777u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_serializable_link_object() {
        Diff::new(entry!(
            0x00c8_7670,
            object_ops::bhkserializable::bhk_serializable_link_object(Ptr<BhkSerializable>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(NI_STREAM_OBJECT, |_, _| Ret::default());
            virtual_doubles(e, 0, 0);
            let this = object(e);
            args![this, 0x7777u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_serializable_post_init() {
        Diff::new(entry!(
            0x00c8_76d0,
            object_ops::bhkserializable::bhk_serializable_post_init(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            virtual_doubles(e, 0, 0);
            let this = object(e);
            args![this, 0xdead_beefu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_serializable_seth_k_object() {
        Diff::new(entry!(
            0x00c8_7760,
            object_ops::bhkserializable::bhk_serializable_seth_k_object(Ptr<BhkSerializable>, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(REF_OBJECT_SET_HK_OBJECT, |_, _| Ret::default());
            virtual_doubles(e, 0, 0);
            let this = object(e);
            e.mem.set_u32(this + 8, 0x4000);
            args![this, 0x4000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_serializable_destructor() {
        Diff::new(entry!(
            0x00c8_77b0,
            object_ops::bhkserializable::bhk_serializable_destructor(Ptr<BhkSerializable>)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(MEMORY_FREE, |_, _| Ret::default());
            e.register(REF_OBJECT_DESTRUCTOR, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, 0x5000);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_builds_the_object_after_a_successful_allocation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const BASE_CONSTRUCT: u32 = 0x00c6_b910;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    #[test]
    fn builds_the_object_after_a_successful_allocation() {
        Diff::new(entry!(0x00c8_7fc0, object_ops::support_21_builds_the_object_after_a_successful_allocation::builds_the_object_after_a_successful_allocation() -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x14);
                e.register_double(HEAP_ALLOCATE, move |_, _| Ret {
                    eax: block,
                    ..Ret::default()
                });
                e.register(BASE_CONSTRUCT, nothing);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod weaponobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const BLEND_CLONE: u32 = 0x00c8_1580;
    const BLEND_CONSTRUCT: u32 = 0x00c8_1600;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn scope_word(e: &mut Engine) -> u32 {
        e.tls() + SCOPE_WORD
    }
    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    const FIND_NEXT_COLLISION_OBJECT: u32 = 0x00c8_02d0;
    const GATHER_RIGID_BODIES: u32 = 0x00c8_0930;
    const GET_PROPERTY: u32 = 0x00c8_5ef0;
    const ROUTER_OBJECT: u32 = 0x0900_3000;
    fn answer_word(e: &Engine, address: u32) -> Ret {
        ret(e.mem.u32(address))
    }
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[u32]) -> u32 {
        let object = e.mem.alloc(size);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        for &slot in slots {
            with_slot(e, object, slot);
        }
        object
    }
    fn with_slot(e: &mut Engine, object: u32, slot: u32) {
        let vtable = e.mem.u32(object);
        e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
        e.register(SLOT_BASE + slot, nothing);
    }
    const SLOT_BASE: u32 = 0x0900_0000;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn weapon_object_create_clone() {
        Diff::new(entry!(0x00c8_8760, object_ops::weaponobject::weapon_object_create_clone(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(HEAP_ALLOCATE, |e, _| {
                    let block = e.mem.alloc(0x2c);
                    ret(block)
                });
                e.register(BLEND_CONSTRUCT, nothing);
                e.register(BLEND_CLONE, nothing);
                let word = scope_word(e);
                e.mem.set_u32(word, 7);
                let this = e.mem.alloc(0x30);
                args![this, 0x66u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn weapon_object_update_child_rb3d() {
        Diff::new(entry!(
            0x00c8_91c0,
            object_ops::weaponobject::weapon_object_update_child_rb3d(u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(FIND_NEXT_COLLISION_OBJECT, |e, a| {
                answer_word(e, a[0] + 0x30)
            });
            e.register(GATHER_RIGID_BODIES, |e, a| {
                let data = e.mem.u32(a[0] + 0x34);
                let count = e.mem.u32(a[0] + 0x38);
                let capacity = e.mem.u32(a[0] + 0x3c);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 4, count);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            e.register(GET_PROPERTY, |e, a| {
                let holder = e.mem.u32(a[1] + 0x30);
                e.mem.set_u32(a[0], holder);
                ret(a[0])
            });
            e.register(MEMORY_ROUTER, |_, _| ret(ROUTER_OBJECT));
            e.map(ROUTER_OBJECT, 0x20);
            let allocator = object_with_slots(e, 0x100, &[0x10]);
            e.mem.set_u32(ROUTER_OBJECT + 0x10, allocator);
            let node = e.mem.alloc(0x80);
            let collision = e.mem.alloc(0x20);
            let body = e.mem.alloc(0x20);
            let own = e.mem.alloc(0x40);
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(node + 0x30, collision);
            e.mem.set_u32(collision + 0x10, body);
            e.mem.set_u32(body + 8, own);
            e.mem.set_u32(node + 0x34, data);
            e.mem.set_u32(node + 0x38, 4);
            e.mem.set_u32(node + 0x3c, 4);
            let mut flagged = vec![];
            let mut items = vec![own];
            for _ in 0..3 {
                items.push(e.mem.alloc(0x40));
            }
            e.mem.set_u32(items[2] + 8, 0x77);
            for (index, item) in items.iter().enumerate() {
                e.mem.set_u32(data + 4 * index as u32, *item);
                let holder = e.mem.alloc(0x10);
                let target = e.mem.alloc(0x40);
                e.mem.set_u32(holder + 8, target);
                e.mem.set_u32(*item + 0x30, holder);
                flagged.push(target);
            }
            let this = e.mem.alloc(0x30);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_copies_the_two_words_of_the_inner_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const FILL_BASE: u32 = 0x00c8_79e0;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    #[test]
    fn copies_the_two_words_of_the_inner_object() {
        Diff::new(entry!(0x00c8_a800, object_ops::support_21_copies_the_two_words_of_the_inner_object::copies_the_two_words_of_the_inner_object(u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(FILL_BASE, nothing);
                let this = e.mem.alloc(0x20);
                let inner = e.mem.alloc(0x20);
                let out = e.mem.alloc(0x10);
                e.mem.set_u32(this + 8, inner);
                e.mem.set_u32(inner + 0x18, 0x1111);
                e.mem.set_u32(inner + 0x1c, 0x2222);
                args![this, out].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhklistshape {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
    const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const LIST_ADD_CHILD: u32 = 0x00cf_50a0;
    const LIST_CONSTRUCT: u32 = 0x00cf_5640;
    pub(crate) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const FORMAT: u32 = 0x0040_6d00;
    const GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
    const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    const IS_KIND_OF: u32 = 0x0065_3290;
    const MOPP_CONSTRUCT: u32 = 0x00cc_a4e0;
    const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
    fn array_doubles(e: &mut Engine, log: &Calls) {
        let reserve_log = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let buffer = e.mem.alloc(0x400);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let more_log = Rc::clone(log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let buffer = e.mem.alloc(0x400);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, 0x40);
            Ret::default()
        });
    }
    fn rtti_object(e: &mut Engine, chain: &[u32], hk: u32) -> u32 {
        for pair in chain.windows(2) {
            e.mem.set_u32(pair[0] + 4, pair[1]);
        }
        let first = chain.first().copied().unwrap_or(0);
        let object = vobject(e, 0x20, &[]);
        let target = object | 0x4000_0000;
        let table = e.mem.u32(object);
        e.mem.set_u32(table + 8, target);
        e.register_double(target, move |_, _| ret(first));
        e.mem.set_u32(object + 8, hk);
        object
    }
    const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
    const SUB_FIRST_KEY: u32 = 0x0900_0108;
    const SUB_NEXT_KEY: u32 = 0x0900_010c;
    const SUB_WORD: u32 = 0x0900_0110;
    fn list(e: &mut Engine, wrappers: &[u32]) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let shape = e.mem.alloc(0x40);
        let table = e.mem.alloc(0x40);
        let count_function = shape | 0x4000_0000;
        e.mem.set_u32(table + 4, count_function);
        e.mem.set_u32(table + 8, SUB_FIRST_KEY);
        e.mem.set_u32(table + 0xc, SUB_NEXT_KEY);
        e.mem.set_u32(table + 0x10, SUB_WORD);
        e.mem.set_u32(shape + 0x10, table);
        let children = e.mem.alloc(0x10 * wrappers.len() as u32 + 0x10);
        for (i, wrapper) in wrappers.iter().enumerate() {
            let child = e.mem.alloc(0x10);
            e.mem.set_u32(child + 8, *wrapper);
            e.mem.set_u32(children + 0x10 * i as u32, child);
        }
        e.mem.set_u32(shape + 0x18, children);
        e.mem.set_u32(this + 8, shape);
        let count = wrappers.len() as u32;
        e.register_double(count_function, move |_, _| ret(count));
        (this, shape)
    }
    const COPY_CINFO: u32 = 0x00c8_b8a0;
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
    const STREAM_SAVE_ARRAY: u32 = 0x00cf_0e90;
    const SWAP_HK_ARRAY: u32 = 0x00cf_0930;
    pub(crate) fn stream_fixture(e: &mut Engine, log: &Calls) -> u32 {
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(io + 8, 0x0900_0008);
        e.mem.set_u32(io + 0xc, 0x0900_000c);
        let reader = Rc::clone(log);
        e.register_double(0x0900_0008, move |e, a| {
            reader.borrow_mut().push((0x0900_0008, a.to_vec()));
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, 0x10 + i as u8);
            }
            ret(a[2])
        });
        let writer = Rc::clone(log);
        e.register_double(0x0900_000c, move |_, a| {
            writer.borrow_mut().push((0x0900_000c, a.to_vec()));
            ret(a[2])
        });
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u8(stream + 0x1e4, 1);
        e.mem.set_u8(stream + 0x1e5, 1);
        stream
    }
    const COLLECTION_GET_VIEWER_STRINGS: u32 = 0x00cd_2fd0;
    const NAME_GLOBAL: u32 = 0x0126_81a8;
    const VIEWER_STRING_NAME: u32 = 0x00a7_d330;
    const VIEWER_STRING_NAME_INT: u32 = 0x00a7_d4d0;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const INFO_DESTRUCT: u32 = 0x00c7_1120;
    const POOL_FREE: u32 = 0x00aa_4060;
    #[test]
    fn bhk_list_shape_create_clone() {
        Diff::new(entry!(0x00c8_af10, object_ops::bhklistshape::bhk_list_shape_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, _) = (word, block);
                e.map(0x0126_8000, 0x1000);
                let clone = e.mem.alloc(0x14);
                let log: Calls = Rc::default();
                record(e, CLONE_CRIT_LOCK, 0, &log);
                record(e, CLONE_CRIT_UNLOCK, 0, &log);
                record(e, ALLOCATE, clone, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                record(e, 0x0900_0300, 0, &log);
                let this = vobject(e, 0x14, &[(0xc4, 0x0900_0300)]);
                args![this, 0x55u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_list_shape_init() {
        Diff::new(entry!(
            0x00c8_b090,
            object_ops::bhklistshape::bhk_list_shape_init(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cf_50a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);

            let log: Calls = Rc::default();
            let list_object = e.mem.alloc(0x40);
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 8, 0x0900_0330);
            e.mem.set_u32(table + 0xc, 0x0900_0334);
            e.mem.set_u32(list_object + 0x10, table);
            record(e, 0x0900_0330, 0x31, &log);
            record(e, 0x0900_0334, 0, &log);
            record(e, LIST_CONSTRUCT, list_object, &log);
            record(e, LIST_ADD_CHILD, 0, &log);
            record(e, REMOVE_REFERENCE, 0, &log);
            record(e, 0x0900_0338, 0, &log);
            record(e, 0x0900_033c, 0, &log);
            let this = vobject(e, 0x14, &[(0x8c, 0x0900_0338), (0xbc, 0x0900_033c)]);
            let shapes = e.mem.alloc(0x10);
            for i in 0..3 {
                e.mem.set_u32(shapes + 4 * i, 0x4000 + i);
            }
            let info = e.mem.alloc(0x20);
            e.mem.set_u32(info + 4, 0x7000);
            e.mem.set_u32(info + 8, 3);
            e.mem.set_u32(info + 0x10, shapes);
            e.mem.set_u32(info + 0x14, 2);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_list_shape_link_object() {
        Diff::new(entry!(
            0x00c8_b5e0,
            object_ops::bhklistshape::bhk_list_shape_link_object(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00cc_a4e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0126_8000, 0x1000);
            let log: Calls = Rc::default();
            array_doubles(e, &log);
            record(e, FREE_TARGET, 0, &log);
            record(e, SHAPE_LINK_OBJECT, 0, &log);
            record(e, FORMAT, 0, &log);
            record(e, GET_NUMBER_OF_LINK_IDS, 3, &log);
            let plain_hk = e.mem.alloc(0x10);
            let plain = rtti_object(e, &[0x0126_86a0], plain_hk);
            let moppable_hk = e.mem.alloc(0x10);
            let moppable = rtti_object(e, &[0x0126_82e8], moppable_hk);
            let wrapper_hk = e.mem.alloc(0x10);
            let wrapper = e.mem.alloc(0x10);
            e.mem.set_u32(wrapper + 8, wrapper_hk);
            record(e, ALLOCATE, wrapper, &log);
            record(e, MOPP_CONSTRUCT, wrapper, &log);
            record(e, IS_KIND_OF, 0, &log);
            let ids = Rc::new(std::cell::RefCell::new(vec![moppable, 0, plain]));
            let remaining = Rc::clone(&ids);
            e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| {
                ret(remaining.borrow_mut().remove(0))
            });
            let info = e.mem.alloc(0x20);
            e.mem.set_u32(info + 0xc, 0x8000_0000);
            let this = vobject(e, 0x14, &[(0xb4, 0x0900_0390)]);
            e.register_double(0x0900_0390, move |_, _| ret(info));
            let stream = e.mem.alloc(0x300);
            e.mem.set_u32(stream + 4, 0x20);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_list_shape_copy_cinfo() {
        Diff::new(entry!(
            0x00c8_b8a0,
            object_ops::bhklistshape::bhk_list_shape_copy_cinfo(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_4e20, 0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_, _) = (word, block);
            let log: Calls = Rc::default();
            array_doubles(e, &log);
            record(e, SHAPE_COPY_CINFO, 0, &log);
            let (this, shape) = list(e, &[0x10, 0x20]);
            let children = e.mem.u32(shape + 0x18);
            let _first = e.mem.u32(children);
            let _second = e.mem.u32(children + 0x10);
            e.register_double(SUB_FIRST_KEY, |_, _| ret(100));
            e.register_double(SUB_NEXT_KEY, move |_, a| ret(a[1] + 1));
            e.register_double(SUB_WORD, |_, a| ret(a[1] * 2));
            let info = e.mem.alloc(0x20);
            e.mem.set_u32(info + 0xc, 0x8000_0000);
            e.mem.set_u32(info + 0x18, 0x8000_0000);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_list_shape_create_cinfo() {
        Diff::new(entry!(0x00c8_b9e0, object_ops::bhklistshape::bhk_list_shape_create_cinfo(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_b8a0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, _) = (word, block);
                let log: Calls = Rc::default();
                let block = e.mem.alloc(0x1c);
                for offset in 0..7 {
                    e.mem.set_u32(block + 4 * offset, 0xdead);
                }
                record(e, POOL_ALLOCATE, block, &log);
                record(e, COPY_CINFO, 0, &log);
                let (this, _shape) = list(e, &[]);
                e.mem.set_u32(this + 0xc, 0);
                let created = e.mem.alloc(4);
                args![this, created].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_list_shape_save_binary() {
        Diff::new(entry!(
            0x00c8_baa0,
            object_ops::bhklistshape::bhk_list_shape_save_binary(Ptr, u32)
        ))
        .goes_by_address(&[0x00cf_0e90, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_, _) = (word, block);
            let log: Calls = Rc::default();
            let stream = stream_fixture(e, &log);
            let _io = e.mem.u32(stream + 0x250);
            record(e, SHAPE_SAVE_BINARY, 0, &log);
            record(e, STREAM_SAVE_ARRAY, 0, &log);
            record(e, SWAP_HK_ARRAY, 0, &log);
            record(e, FREE_TARGET, 0, &log);
            record(e, 0x0900_03a0, 0, &log);
            let stream_table = e.mem.alloc(0x100);
            e.mem.set_u32(stream_table + 0x30, 0x0900_03a0);
            e.mem.set_u32(stream, stream_table);
            let hk_a = e.mem.alloc(0x10);
            let hk_b = e.mem.alloc(0x10);
            let shape_a = e.mem.alloc(0x10);
            e.mem.set_u32(shape_a + 8, hk_a);
            let shape_b = e.mem.alloc(0x10);
            e.mem.set_u32(shape_b + 8, hk_b);
            let data = e.mem.alloc(0x10);
            e.mem.set_u32(data, shape_a);
            e.mem.set_u32(data + 4, 0);
            e.mem.set_u32(data + 8, shape_b);
            let words = e.mem.alloc(0x10);
            let info = e.mem.alloc(0x20);
            e.mem.set_u32(info + 4, data);
            e.mem.set_u32(info + 8, 3);
            e.mem.set_u32(info + 0xc, 4);
            e.mem.set_u32(info + 0x10, words);
            e.mem.set_u32(info + 0x14, 3);
            e.mem.set_u32(info + 0x18, 0x8000_0003);
            e.register_double(0x0900_03a4, move |_, _| ret(info));
            let this = vobject(e, 0x14, &[(0xb4, 0x0900_03a4), (0xa8, 0x0900_03a8)]);
            record(e, 0x0900_03a8, 0x60, &log);
            let local = Rc::new(std::cell::Cell::new((0u32, 0u32, 0u32)));
            let seen = Rc::clone(&local);
            e.register_double(STREAM_SAVE_ARRAY, move |e, a| {
                seen.set((e.mem.u32(a[1]), e.mem.u32(a[1] + 4), e.mem.u32(a[1] + 8)));
                Ret::default()
            });
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_list_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00c8_bcd0,
            object_ops::bhklistshape::bhk_list_shape_get_viewer_strings(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0126_8000, 0x1000);
            e.set_global(NAME_GLOBAL, 0x9100u32);
            let log: Calls = Rc::default();
            record(e, COLLECTION_GET_VIEWER_STRINGS, 0, &log);
            record(e, VIEWER_STRING_NAME, 0x3000, &log);
            record(e, VIEWER_STRING_NAME_INT, 0x3001, &log);
            record(e, FORMAT, 0, &log);
            e.register_double(STRINGS_SET_AT, |e, a| {
                let text = e.mem.u32(a[2]);
                e.mem.set_u32(0x0900_1000 + 4 * a[1], text);
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            e.map(0x0900_1000, 0x100);
            let (this, _) = list(e, &[0, 0, 0]);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 8);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_list_shape_kill_cinfo() {
        Diff::new(entry!(
            0x00c8_be30,
            object_ops::bhklistshape::bhk_list_shape_kill_cinfo(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            let log: Calls = Rc::default();
            record(e, INFO_DESTRUCT, 0, &log);
            record(e, POOL_FREE, 0, &log);
            let (this, _) = list(e, &[]);
            e.mem.set_u32(this + 0xc, 0x6000);
            args![this, 0x0100u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkrigidbody {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_core::types::BSSimpleList;
    use engine_typed::havok::object_ops::layouts::BhkRigidBody;
    use engine_typed::havok::{object_ops, HAVOK};
    const WORLD_OBJECT_REGISTER_STREAMABLES: u32 = 0x00c8_5ac0;
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, table);
        object
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn rigid_body(e: &mut Engine, slots: &[(u32, u32)]) -> (Ptr<BhkRigidBody>, u32) {
        let body = Ptr::new(object(e, slots));
        let hk = e.mem.alloc(0x400);
        e.set(body, BhkRigidBody::phkObject, Ptr::new(hk));
        (body, hk)
    }
    fn set_items(e: &mut Engine, body: Ptr<BhkRigidBody>, items: &[u32]) {
        let mut node = body.at(BhkRigidBody::ActionConstraint);
        for (index, item) in items.iter().enumerate() {
            e.set(node, BSSimpleList::m_item, *item);
            if index + 1 < items.len() {
                let next = e.new_object::<BSSimpleList>();
                e.set(node, BSSimpleList::m_pkNext, next.addr());
                node = next;
            }
        }
    }
    const HAVOK_ERROR_OBJECT: u32 = 0x0126_8360;
    const HAVOK_ERROR_SLOT_SET_ENABLED: u32 = 0x10;
    const AABB_HIGH_FILL: u32 = 0x0101_7d00;
    const AABB_LOW_FILL: u32 = 0x0104_ffb8;
    const AABB_W_FILL: u32 = 0x0101_1d78;
    const EMPTY_LOCK: u32 = 0x00a2_9680;
    fn quiet_lock(e: &mut Engine) {
        e.register(EMPTY_LOCK, |_, _| Ret::default());
    }
    const ENTITY_COUNT: u32 = 0x0126_81fc;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const RIGID_BODY_COUNT: u32 = 0x0126_81bc;
    const SERIALIZABLE_COUNT: u32 = 0x0126_810c;
    const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_heap(e: &mut Engine) {
        let allocator = object(e, &[(4, ALLOCATE_DOUBLE), (0x10, FREE_BYTES_DOUBLE)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        e.register(ALLOCATE_DOUBLE, |e, a| ret(e.mem.alloc(a[1])));
        e.register(FREE_BYTES_DOUBLE, |_, _| Ret::default());
    }
    const ALLOCATE_DOUBLE: u32 = 0x0900_0010;
    const FREE_BYTES_DOUBLE: u32 = 0x0900_0013;
    #[test]
    fn bhk_rigid_body_register_streamables() {
        Diff::new(entry!(
            0x00c8_d090,
            object_ops::bhkrigidbody::bhk_rigid_body_register_streamables(
                Ptr<BhkRigidBody>,
                u32,
            ) -> u8
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register(0x0900_0054, |_, _| Ret::default());
            let first = object(e, &[(0x54, 0x0900_0054)]);
            let second = object(e, &[(0x54, 0x0900_0054)]);
            let (body, _) = rigid_body(e, &[]);
            set_items(e, body, &[first, second]);
            e.register(WORLD_OBJECT_REGISTER_STREAMABLES, |_, _| ret(0));

            args![body, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_set_havok_assert_state() {
        Diff::new(entry!(
            0x00c8_d440,
            object_ops::bhkrigidbody::bhk_rigid_body_set_havok_assert_state(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register(0x0900_0010, |_, _| Ret::default());
            let reporter = object(e, &[(HAVOK_ERROR_SLOT_SET_ENABLED, 0x0900_0010)]);
            e.set_global(HAVOK_ERROR_OBJECT, reporter);

            args![0u32, 0x101u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_get_aabb() {
        Diff::new(entry!(
            0x00c8_e670,
            object_ops::bhkrigidbody::bhk_rigid_body_get_aabb(Ptr<BhkRigidBody>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            quiet_lock(e);
            e.set_global(AABB_LOW_FILL, -0.5f32);
            e.set_global(AABB_HIGH_FILL, 0.25f32);
            e.set_global(AABB_W_FILL, 0.0f32);
            e.register(0x0900_00f4, |_, _| Ret::default());
            e.register(0x0900_001c, |_, _| Ret::default());
            let (body, hk) = rigid_body(e, &[(0xf4, 0x0900_00f4)]);
            let shape = object(e, &[(0x1c, 0x0900_001c)]);
            e.mem.set_u32(hk + 0x10, shape);
            let out = e.mem.alloc(0x20);

            args![body, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructs_an_empty_rigid_body() {
        Diff::new(
            entry!(0x00c8_ed70, object_ops::bhkrigidbody::constructs_an_empty_rigid_body() -> u32),
        )
        .goes_by_address(&[0x00c8_7c30])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let block = e.mem.alloc(0x1c);
            for offset in [0xc, 0x10, 0x14, 0x18] {
                e.mem.set_u32(block + offset, 0xdead);
            }
            e.register_double(HEAP_ALLOCATE, move |_, _| ret(block));
            e.register(REF_OBJECT_CONSTRUCT, |_, _| Ret::default());
            e.set_global(SERIALIZABLE_COUNT, 5u32);
            e.set_global(ENTITY_COUNT, 6u32);
            e.set_global(RIGID_BODY_COUNT, 7u32);

            args![].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn frees_the_property_array_and_the_block() {
        Diff::new(entry!(0x00c8_f670, object_ops::bhkrigidbody::frees_the_property_array_and_the_block(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                install_heap(e);
                e.register(MEMORY_MANAGER_FREE, |_, _| Ret::default());
                let raw = e.mem.alloc(0x100);
                let cinfo = raw + 8;
                e.mem.set_u8(cinfo - 1, 8);
                e.mem.set_u32(cinfo + 0xc, 0x1234);
                e.mem.set_u32(cinfo + 0x10, 9);
                e.mem.set_u32(cinfo + 0x14, 4);

                args![cinfo, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkreferencedobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn allocates_and_hands_the_block_to_the_constructor() {
        Diff::new(entry!(0x00c9_03e0, object_ops::hkreferencedobject::allocates_and_hands_the_block_to_the_constructor() -> u32))

            .goes_by_address(&[0x00c8_5750,0x00c9_0830]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00c9_0830, move |e, a| {
                    log.borrow_mut().push((a.to_vec(), e.mem.u16(a[0] + 4)));
                    Ret {
                        eax: 0x1234,
                        ..Ret::default()
                    }
                });
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdebugdisplay {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops::layouts::HkDebugDisplay;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    fn display_with(e: &mut Engine, count: u32) -> (u32, u32, Vec<u32>) {
        let vtable = e.mem.alloc(0x40);
        for slot in (0xc..=0x3c).step_by(4) {
            e.mem.set_u32(vtable + slot, SLOTS + slot);
            e.register_double(SLOTS + slot, |_, _| Ret::default());
        }
        e.register_double(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
        e.register_double(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
        let handlers: Vec<u32> = (0..count)
            .map(|_| {
                let handler = e.mem.alloc(0x10);
                e.mem.set_u32(handler, vtable);
                handler
            })
            .collect();
        let array = e.mem.alloc(4 * count.max(1));
        for (index, handler) in handlers.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *handler);
        }
        let lock = e.mem.alloc(0x18);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, array);
        e.mem.set_u32(this + 0xc, count);
        e.mem.set_u32(this + 0x10, count);
        e.mem.set_u32(this + 0x14, lock);
        (this, lock, handlers)
    }
    const SLOTS: u32 = 0x4a00_0000;
    const DISPLAY_TRANSFORMED_LINE: u32 = 0x00c9_8780;
    const QS_TRANSFORM_FROM_TRANSFORM: u32 = 0x00ce_52e0;
    fn record_lines(e: &mut Engine, address: u32) -> Lines {
        let lines: Lines = Rc::default();
        let kept = Rc::clone(&lines);
        e.register_double(address, move |e, a| {
            kept.borrow_mut()
                .push((a.to_vec(), load_vec(e, a[1]), load_vec(e, a[2])));
            Ret::default()
        });
        lines
    }
    fn vector_at(e: &mut Engine, v: [f32; 4]) -> u32 {
        let at = aligned(e, 0x10);
        store_vec(e, at, v);
        at
    }
    type Line = (Vec<u32>, [f32; 4], [f32; 4]);
    type Lines = Rc<RefCell<Vec<Line>>>;
    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const DISPLAY_ROTATED_LINE: u32 = 0x00c9_9610;
    const DISPLAY_AXIS_ARROWS: u32 = 0x00c9_9720;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn hk_debug_display_set_geometry_color() {
        Diff::new(entry!(
            0x00c9_84a0,
            object_ops::hkdebugdisplay::hk_debug_display_set_geometry_color(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _lock, _) = display_with(e, 0);

            args![this, 1u32, 2u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_qs_transformed_line_makes_the_transform_first() {
        Diff::new(entry!(
            0x00c9_87e0,
            object_ops::hkdebugdisplay::the_qs_transformed_line_makes_the_transform_first(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00c9_8780])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            e.register(QS_TRANSFORM_FROM_TRANSFORM, |_, _| Ret::default());
            e.register(DISPLAY_TRANSFORMED_LINE, |_, _| Ret::default());

            args![this, 0x111u32, 0x222u32, 0x333u32, 0x444u32, 5u32, 6u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_offset_line_draws_from_the_start_to_the_sum_without_the_lock() {
        Diff::new(entry!(0x00c9_8820, object_ops::hkdebugdisplay::the_offset_line_draws_from_the_start_to_the_sum_without_the_lock(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (this, _, _handlers) = display_with(e, 2);
                let _lines = record_lines(e, SLOTS + 0x24);
                let start = vector_at(e, [1.0, 2.0, 3.0, 4.0]);
                let offset = vector_at(e, [0.5, 0.25, -1.0, 8.0]);

                args![this, start, offset, 0xff00_ff00u32, 7u32, 9u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn clearing_empties_the_list_under_the_lock() {
        Diff::new(entry!(
            0x00c9_95f0,
            object_ops::hkdebugdisplay::clearing_empties_the_list_under_the_lock(
                Ptr<HkDebugDisplay>,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _lock, _) = display_with(e, 3);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_rotated_line_of_a_transform_makes_the_qs_transform_first() {
        Diff::new(entry!(0x00c9_96e0, object_ops::hkdebugdisplay::the_rotated_line_of_a_transform_makes_the_qs_transform_first(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (this, _, _) = display_with(e, 0);
                e.register(QS_TRANSFORM_FROM_TRANSFORM, |_, _| Ret::default());
                e.register(DISPLAY_ROTATED_LINE, |_, _| Ret::default());

                args![this, 0x1u32, 0x2u32, 0x3u32, 0x4u32, 5u32, 6u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_axis_arrows_of_a_transform_make_the_qs_transform_and_quiet_the_size() {
        Diff::new(entry!(0x00c9_9870, object_ops::hkdebugdisplay::the_axis_arrows_of_a_transform_make_the_qs_transform_and_quiet_the_size(Ptr<HkDebugDisplay>, u32, f32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (this, _, _) = display_with(e, 0);
                e.register(QS_TRANSFORM_FROM_TRANSFORM, |_, _| Ret::default());
                e.register(DISPLAY_AXIS_ARROWS, |_, _| Ret::default());

                args![this, 0x42u32, 0x7f80_0001u32, 5u32, 6u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn allocates_and_hands_the_block_to_the_constructor() {
        Diff::new(entry!(0x00c9_9f80, object_ops::hkdebugdisplay::allocates_and_hands_the_block_to_the_constructor() -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00c9_9eb0, move |e, a| {
                    log.borrow_mut().push((a.to_vec(), e.mem.u16(a[0] + 4)));
                    Ret {
                        eax: 0x1234,
                        ..Ret::default()
                    }
                });
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkentitylistener {
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const LIST_REMOVE: u32 = 0x0063_1620;
    pub(crate) fn interlocked_doubles(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn ni_object(e: &mut Engine, ref_count: u32, delete_slot: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 4, ref_count);
        e.mem.set_u32(vtable + 4, delete_slot);
        object
    }
    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const ADD_ENTITY: u32 = 0x00c9_a460;
    const REMOVE_ENTITY: u32 = 0x00c9_a520;
    #[test]
    fn bhk_entity_listener_remove_entity() {
        Diff::new(entry!(
            0x00c9_a520,
            object_ops::bhkentitylistener::bhk_entity_listener_remove_entity(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            e.register(LIST_REMOVE, |_, _| Ret::default());
            e.register(0x0900_0004, |_, _| Ret::default());
            let this = e.mem.alloc(0x20);
            let dead = ni_object(e, 0, 0x0900_0004);
            args![this, dead].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_entity_listener_entity_removed_callback() {
        Diff::new(entry!(
            0x00c9_a5e0,
            object_ops::bhkentitylistener::bhk_entity_listener_entity_removed_callback(Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_a520])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(0x0900_0024, |_, a| Ret {
                eax: a[1] + 1,
                ..Ret::default()
            });
            e.register(ADD_ENTITY, |_, _| Ret::default());
            e.register(REMOVE_ENTITY, |_, _| Ret::default());
            let this = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(vtable + 0x24, 0x0900_0024);
            args![this, 0x10u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkextradata {
    const STRINGS_GROW: u32 = 0x0096_ad30;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
    const RAW_FREE: u32 = 0x00aa_10f0;
    const PROCESS_CLONE_TARGET: u32 = 0x00a5_d430;
    const BASE_LOAD_BINARY: u32 = 0x00a7_b4a0;
    const STREAM_AFTER_LOAD: u32 = 0x00a6_4670;
    const BASE_REGISTER_STREAMABLES: u32 = 0x00a7_b290;
    const RAW_ALLOCATE: u32 = 0x00aa_1070;
    fn extra_data(e: &mut Engine, entries: &[u32], capacity: u32) -> u32 {
        let this = e.mem.alloc(0x30);
        let data = e.mem.alloc(4 * capacity.max(1));
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        e.mem.set_u32(this + 0x10, data);
        e.mem.set_u32(this + 0x14, capacity);
        e.mem.set_u32(this + 0x18, entries.len() as u32);
        e.mem.set_u32(this + 0x1c, entries.len() as u32);
        e.mem.set_u32(this + 0x20, 1);
        this
    }
    fn object(e: &mut Engine, ref_count: u32) -> u32 {
        let object = ni_object(e, ref_count, 0x0900_0004);
        let vtable = e.mem.u32(object);
        e.mem.set_u32(vtable + 0x54, 0x0900_0054);
        e.mem.set_u32(vtable + 0x60, 0x0900_0060);
        e.mem.set_u32(vtable + 0x48, 0x0900_0048);
        object
    }
    fn object_doubles(e: &mut Engine) {
        interlocked_doubles(e);
        for slot in [0x0900_0004, 0x0900_0054, 0x0900_0060] {
            e.register(slot, |_, _| Ret::default());
        }
        e.register(0x0900_0048, |e, a| Ret {
            eax: a[0] + 0x1000 + e.mem.u32(a[1]),
            ..Ret::default()
        });
        e.register(RAW_FREE, |_, _| Ret::default());
        e.register(RAW_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
    }
    pub(crate) fn interlocked_doubles(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn ni_object(e: &mut Engine, ref_count: u32, delete_slot: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 4, ref_count);
        e.mem.set_u32(vtable + 4, delete_slot);
        object
    }
    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    fn array(e: &mut Engine, entries: &[u32], capacity: u32) -> u32 {
        let array = e.mem.alloc(0x30);
        let data = e.mem.alloc(4 * capacity.max(1));
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        e.mem.set_u32(array + 4, data);
        e.mem.set_u32(array + 8, capacity);
        e.mem.set_u32(array + 0xc, entries.len() as u32);
        let non_null = entries.iter().filter(|entry| **entry != 0).count();
        e.mem.set_u32(array + 0x10, non_null as u32);
        e.mem.set_u32(array + 0x14, 1);
        array
    }
    const CONSTRUCT: u32 = 0x00cc_1d80;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const SET_NAME: u32 = 0x00a5_b950;
    const BASE_GET_VIEWER_STRINGS: u32 = 0x00a7_b580;
    const EXTRA_DATA_RTTI: u32 = 0x0126_8598;
    pub(crate) fn strings_header(e: &mut Engine, size: u16, capacity: u16, step: u16) -> u32 {
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, step);
        strings
    }
    pub(crate) fn viewer_doubles(e: &mut Engine) {
        e.register(NI_GET_VIEWER_STRING, |_, a| Ret {
            eax: 0x7000 + a[0],
            ..Ret::default()
        });
        e.register(STRINGS_GROW, |_, _| Ret::default());
        e.register(STRINGS_SET_AT, |e, a| {
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(a[0] + 0x20 + 4 * a[1], text);
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
    }
    pub(crate) const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    pub(crate) const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const ARRAY_SET_AT: u32 = 0x00cc_1a10;
    const ADD_OBJECT: u32 = 0x00cc_2080;
    const ARRAY_SET_SIZE: u32 = 0x00cc_1b40;
    const BASE_COPY_MEMBERS: u32 = 0x00a7_b330;
    const BASE_LINK_OBJECT: u32 = 0x00a7_b3b0;
    const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    const STREAM_LINK_ID_COUNT: u32 = 0x00a6_3460;
    const COPY_INTO_CLONE: u32 = 0x00cc_2120;
    #[test]
    fn array_deleting_destructor_frees_the_data_and_the_object_on_bit_0() {
        Diff::new(entry!(0x00c9_ae80, object_ops::bhkextradata::array_deleting_destructor_frees_the_data_and_the_object_on_bit_0(Ptr, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(RAW_FREE, |_, _| Ret::default());
                e.register(MEMORY_MANAGER_FREE, |_, _| Ret::default());
                let this = e.mem.alloc(0x30);
                e.mem.set_u32(this + 4, 0x7000);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_extra_data_process_clone() {
        Diff::new(entry!(0x00cc_1960, object_ops::bhkextradata::bhk_extra_data_process_clone(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(PROCESS_CLONE_TARGET, |_, a| Ret {
                    eax: a[1] + 1,
                    ..Ret::default()
                });
                args![0x10u32, 0x20u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_extra_data_load_binary() {
        Diff::new(entry!(
            0x00cc_1970,
            object_ops::bhkextradata::bhk_extra_data_load_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(BASE_LOAD_BINARY, |_, _| Ret::default());
            e.register(STREAM_AFTER_LOAD, |_, _| Ret::default());
            args![0x10u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_extra_data_register_streamables() {
        Diff::new(entry!(0x00cc_1990, object_ops::bhkextradata::bhk_extra_data_register_streamables(Ptr, u32) -> u8))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                object_doubles(e);
                e.register(BASE_REGISTER_STREAMABLES, |_, _| Ret {
                    eax: 0xff01,
                    ..Ret::default()
                });
                let a = object(e, 1);
                let b = object(e, 1);
                let this = extra_data(e, &[a, 0, b], 4);
                args![this, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn set_size_grows_by_copying_entries_and_adding_references() {
        Diff::new(entry!(
            0x00cc_1b40,
            object_ops::bhkextradata::set_size_grows_by_copying_entries_and_adding_references(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            object_doubles(e);
            let a = object(e, 1);
            let b = object(e, 1);
            let this = array(e, &[a, b], 2);
            let _old = e.mem.u32(this + 4);
            args![this, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn remove_all_releases_and_clears_every_entry() {
        Diff::new(entry!(
            0x00cc_1cf0,
            object_ops::bhkextradata::remove_all_releases_and_clears_every_entry(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            object_doubles(e);
            let a = object(e, 1);
            let b = object(e, 2);
            let this = array(e, &[a, 0, b], 4);
            let _data = e.mem.u32(this + 4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn factory_names_the_object_even_when_the_allocation_failed() {
        Diff::new(entry!(0x00cc_1ef0, object_ops::bhkextradata::factory_names_the_object_even_when_the_allocation_failed() -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(HEAP_ALLOCATE, |e, a| Ret {
                    eax: if a[0] == 0x24 {
                        e.mem.u32(0x0900_1000)
                    } else {
                        0
                    },
                    ..Ret::default()
                });
                e.register(CONSTRUCT, |_, a| Ret {
                    eax: a[0] + 1,
                    ..Ret::default()
                });
                e.register(SET_NAME, |_, _| Ret::default());
                e.map(0x0900_1000, 4);
                e.mem.set_u32(0x0900_1000, 0x4000);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_extra_data_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_1f80,
            object_ops::bhkextradata::bhk_extra_data_get_viewer_strings(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            object_doubles(e);
            viewer_doubles(e);
            e.register(BASE_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.map(EXTRA_DATA_RTTI, 4);
            e.mem.set_u32(EXTRA_DATA_RTTI, 0x300);
            let a = object(e, 1);
            let b = object(e, 1);
            let this = extra_data(e, &[a, 0, b], 4);
            let strings = strings_header(e, 0, 4, 2);
            let tls = e.tls();
            e.mem.set_u32(tls + SCOPE_WORD, 6);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_object_deletes_an_object_nobody_else_holds() {
        Diff::new(entry!(
            0x00cc_2080,
            object_ops::bhkextradata::add_object_deletes_an_object_nobody_else_holds(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            object_doubles(e);
            e.register(ARRAY_SET_AT, |_, _| Ret::default());
            let this = extra_data(e, &[], 4);
            let new = object(e, 0);
            args![this, new].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_into_clone_adds_each_entry_clone_and_restores_the_scope() {
        Diff::new(entry!(
            0x00cc_2120,
            object_ops::bhkextradata::copy_into_clone_adds_each_entry_clone_and_restores_the_scope(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00cc_1b40, 0x00cc_2080])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            object_doubles(e);
            e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
            e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(ADD_OBJECT, |_, _| Ret::default());
            e.map(0x0900_6000, 4);
            let a = object(e, 1);
            let b = object(e, 1);
            let this = extra_data(e, &[a, 0, b], 3);
            let clone = e.mem.alloc(0x30);
            let context = e.mem.alloc(8);
            e.mem.set_u32(context, 0x20);
            let tls = e.tls();
            e.mem.set_u32(tls + SCOPE_WORD, 6);
            args![this, clone, context].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_extra_data_link_object() {
        Diff::new(entry!(
            0x00cc_21f0,
            object_ops::bhkextradata::bhk_extra_data_link_object(Ptr, u32)
        ))
        .goes_by_address(&[0x00cc_2080])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(BASE_LINK_OBJECT, |_, _| Ret::default());
            e.register(STREAM_LINK_ID_COUNT, |_, _| Ret {
                eax: 3,
                ..Ret::default()
            });
            e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, {
                let mut answers = vec![0x50u32, 0, 0x70].into_iter();
                move |_, _| Ret {
                    eax: answers.next().unwrap(),
                    ..Ret::default()
                }
            });
            e.register(ADD_OBJECT, |_, _| Ret::default());
            let this = e.mem.alloc(0x30);
            let tls = e.tls();
            e.mem.set_u32(tls + SCOPE_WORD, 6);
            args![this, 0x900u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_extra_data_create_clone() {
        Diff::new(entry!(0x00cc_22a0, object_ops::bhkextradata::bhk_extra_data_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00cc_2120]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(HEAP_ALLOCATE, |e, a| Ret {
                    eax: if a[0] == 0x24 {
                        e.mem.u32(0x0900_1000)
                    } else {
                        0
                    },
                    ..Ret::default()
                });
                e.register(CONSTRUCT, |_, a| Ret {
                    eax: a[0] + 1,
                    ..Ret::default()
                });
                e.register(COPY_INTO_CLONE, |_, _| Ret::default());
                e.map(0x0900_1000, 4);
                e.mem.set_u32(0x0900_1000, 0x4000);
                let tls = e.tls();
                e.mem.set_u32(tls + SCOPE_WORD, 6);
                args![0x10u32, 0x20u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpboxshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use engine_typed::havok::object_ops::layouts::HkpBoxShape;
    const CALC_AABB: u32 = 0x00c9_e120;
    const CORNER_SIGNS: u32 = 0x010c_7030;
    const HALF_EXTENTS: u32 = 0x20;
    const MINUS_ONE: u32 = 0x0101_2054;
    const SIGN_MASK: u32 = 0x010c_44d0;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    const SIGNS: [[f32; 4]; 8] = [
        [1.0, 1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0, 1.0],
        [1.0, -1.0, 1.0, 1.0],
        [-1.0, -1.0, 1.0, 1.0],
        [1.0, 1.0, -1.0, 1.0],
        [-1.0, 1.0, -1.0, 1.0],
        [1.0, -1.0, -1.0, 1.0],
        [-1.0, -1.0, -1.0, 1.0],
    ];
    fn the_box(e: &mut Engine) -> Ptr<HkpBoxShape> {
        let this = e.new_object::<HkpBoxShape>();
        store_vec(e, this.addr() + HALF_EXTENTS, [1.0, 2.0, 3.0, 4.0]);
        e.set(this, HkpBoxShape::m_radius, 0.5);
        this
    }
    #[test]
    fn hkp_box_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00c9_dc10,
            object_ops::hkpboxshape::hkp_box_shape_get_aabb_impl(Ptr<HkpBoxShape>, Ptr, f32, Ptr)
        ))
        .goes_by_address(&[0x00c9_e120])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (i, signs) in SIGNS.iter().enumerate() {
                store_vec(e, CORNER_SIGNS + 0x10 * i as u32, *signs);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(MINUS_ONE, -1.0f32);

            let this = the_box(e);
            e.register(CALC_AABB, |_, _| Ret::default());

            args![this, 0x1111u32, 0.25f32, 0x2222u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpphantomcallbackshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const REFERENCED_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
    #[test]
    fn hkp_phantom_callback_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00c9_e3a0,
            object_ops::hkpphantomcallbackshape::hkp_phantom_callback_shape_calc_content_statistics(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00c9_0360])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(REFERENCED_OBJECT_CALC_CONTENT_STATISTICS, |_, _| {
                Ret::default()
            });

            args![0x1000u32, 0x2000u32, 0x3000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const HALF_VECTOR: u32 = 0x010c_71d0;
    const LANE_MASK_VECTORS: u32 = 0x0126_8460;
    const RAY_LANE_MASKS: u32 = 0x010c_92e0;
    const SIGN_MASK_VECTOR: u32 = 0x010c_44d0;
    const CAST_RAY_SLOT: u32 = 0x0900_0020;
    const GET_AABB_SLOT: u32 = 0x0900_001c;
    fn direction(e: &mut Engine, values: [f32; 3]) -> u32 {
        let direction = e.mem.alloc(16);
        for (i, value) in values.into_iter().enumerate() {
            e.mem.set_f32(direction + 4 * i as u32, value);
        }
        direction
    }
    fn projection_scene(e: &mut Engine, min: [f32; 3], max: [f32; 3]) -> Rc<RefCell<Vec<u32>>> {
        let seen = Rc::new(RefCell::new(vec![]));
        let sink = seen.clone();
        e.register_double(GET_AABB_SLOT, move |e, a| {
            let identity: Vec<u32> = (0..16).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            sink.borrow_mut().extend(identity);
            sink.borrow_mut().push(a[2]);
            for lane in 0..3u32 {
                e.mem.set_f32(a[3] + 4 * lane, min[lane as usize]);
                e.mem.set_f32(a[3] + 0x10 + 4 * lane, max[lane as usize]);
            }
            Ret::default()
        });
        seen
    }
    #[test]
    fn hkp_shape_get_maximum_projection() {
        Diff::new(entry!(0x00c9_e560, object_ops::hkpshape::hkp_shape_get_maximum_projection(Ptr, Ptr) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for page in [0x010c_9000, 0x010c_7000, 0x010c_4000, 0x0126_8000] {
                    e.map(page, 0x1000);
                }
                for (i, mask) in [1u32, 2, 4, 8].into_iter().enumerate() {
                    e.mem.set_u32(RAY_LANE_MASKS + 4 * i as u32, mask);
                }
                for lane in 0..4 {
                    e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                    e.mem.set_u32(SIGN_MASK_VECTOR + 4 * lane, 0x8000_0000);
                }

                for mask in 0..16u32 {
                    for lane in 0..4 {
                        e.mem
                            .set_u32(LANE_MASK_VECTORS + 16 * mask + 4 * lane, mask);
                    }
                }
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(table + 0x1c, GET_AABB_SLOT);
                e.mem.set_u32(table + 0x20, CAST_RAY_SLOT);
                let shape = e.mem.alloc(8);
                e.mem.set_u32(shape, table);
                let _seen = projection_scene(e, [-1.0, -2.0, -3.0], [3.0, 2.0, 1.0]);
                let direction = direction(e, [1.0, -1.0, 2.0]);
                args![shape, direction].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkshapephantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const PHANTOM_DESTRUCT: u32 = 0x00c9_f3b0;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const SHAPE_PHANTOM_COUNT: u32 = 0x0126_8208;
    #[test]
    fn bhk_shape_phantom_destructor() {
        Diff::new(entry!(
            0x00c9_eb30,
            object_ops::bhkshapephantom::bhk_shape_phantom_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c9_f3b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(SERIALIZABLE_KILL, |_, _| Ret::default());
            e.register(PHANTOM_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(SHAPE_PHANTOM_COUNT, 2);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhksimpleshapephantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const SHAPE_PHANTOM_DESTRUCT: u32 = 0x00c9_eb30;
    const SIMPLE_SHAPE_PHANTOM_COUNT: u32 = 0x0126_822c;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const PHANTOM_CONSTRUCT: u32 = 0x00c6_d190;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const SCOPE_WORD: u32 = 0x2b4;
    const WORLD_OBJECT_COPY_MEMBERS: u32 = 0x00c8_5900;
    const HAVOK_PHANTOM_CONSTRUCT: u32 = 0x00d1_f730;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const ROTATION_RENORMALIZE: u32 = 0x00cb_2fc0;
    const ALLOCATOR_VTABLE: u32 = 0x7001_2000;
    const ALLOC_SLOT: u32 = 0x7000_0004;
    const POST_INIT_SLOT: u32 = 0x7000_00bc;
    const ROUTER_OBJECT: u32 = 0x7100_0000;
    const SET_HK_OBJECT_SLOT: u32 = 0x7000_008c;
    fn object(e: &mut Engine) -> u32 {
        let mut slots = vec![0u32; 0x30];
        slots[0x8c / 4] = SET_HK_OBJECT_SLOT;
        slots[0x94 / 4] = GET_WORLD_SLOT;
        slots[0xbc / 4] = POST_INIT_SLOT;
        e.put_vtable(OBJECT_VTABLE, &slots);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, OBJECT_VTABLE);
        this
    }
    const GET_WORLD_SLOT: u32 = 0x7000_0094;
    const OBJECT_VTABLE: u32 = 0x7001_1000;
    const HANDLER_ONE: u32 = 0x7000_2001;
    const HANDLER_TWO: u32 = 0x7000_2002;
    fn dispatch_setup(e: &mut Engine) -> (u32, u32, [u32; 2], u32, u32) {
        let table = e.mem.alloc(0xb00);
        let dispatcher = e.mem.alloc(0x10);
        e.mem.set_u32(dispatcher, table);
        let world = e.mem.alloc(0x100);
        e.mem.set_u32(world + 0x78, dispatcher);
        e.register_double(GET_WORLD_SLOT, move |_, _| world.into_ret());
        let this = object(e);
        let havok = e.mem.alloc(0x180);
        e.mem.set_u32(this + 8, havok);

        let interface_class = e.mem.alloc(0x20);
        e.mem.set_u32(interface_class + 0xc, 1);
        e.mem.set_u32(havok + 0x10, interface_class);
        let list = e.mem.alloc(8);
        e.mem.set_u32(havok + 0x160, list);
        e.mem.set_u32(havok + 0x164, 2);
        let mut elements = [0u32; 2];
        for (n, kind) in [(0usize, 1u8), (1, 2)] {
            let class = e.mem.alloc(0x20);
            e.mem.set_u32(class + 0xc, 2 + n as u32);
            let element = e.mem.alloc(0x10);
            e.mem.set_u32(element, class);
            e.mem.set_u32(list + 4 * n as u32, element);
            elements[n] = element;
            let key = ((1 + 0xd) << 5) + 2 + n as u32;
            e.mem.set_u8(table + key, kind);
            let handler = [HANDLER_ONE, HANDLER_TWO][n];
            e.mem.set_u32(table + 0x9a8 + 20 * u32::from(kind), handler);
        }
        let argument = e.mem.alloc(0x20);
        e.mem.set_u32(argument + 0x10, 1);
        e.mem.set_u32(argument + 0x14, 2);
        (this, havok, elements, dispatcher, argument)
    }
    const CLASS_RTTI: u32 = 0x0126_8230;
    const GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const SHAPE_PHANTOM_GET_VIEWER_STRINGS: u32 = 0x00c9_ed30;
    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
    #[test]
    fn bhk_simple_shape_phantom_destructor() {
        Diff::new(entry!(
            0x00c9_eec0,
            object_ops::bhksimpleshapephantom::bhk_simple_shape_phantom_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c9_eb30])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(SERIALIZABLE_KILL, |_, _| Ret::default());
            e.register(SHAPE_PHANTOM_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(SIMPLE_SHAPE_PHANTOM_COUNT, 7);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructs_the_wrapper_in_a_new_block() {
        Diff::new(entry!(0x00c9_ef30, object_ops::bhksimpleshapephantom::constructs_the_wrapper_in_a_new_block() -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(HEAP_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
                e.register(PHANTOM_CONSTRUCT, |_, a| (a[0] + 0x100).into_ret());
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_simple_shape_phantom_create_clone() {
        Diff::new(entry!(0x00c9_efa0, object_ops::bhksimpleshapephantom::bhk_simple_shape_phantom_create_clone(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(CLONE_LOCK, |_, _| Ret::default());
                e.register(CLONE_UNLOCK, |_, _| Ret::default());
                e.register(HEAP_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
                e.register(PHANTOM_CONSTRUCT, |_, a| a[0].into_ret());
                e.register(WORLD_OBJECT_COPY_MEMBERS, |_, _| Ret::default());
                let this = e.mem.alloc(0x20);
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                args![this, 0x9999u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_simple_shape_phantom_init() {
        Diff::new(entry!(
            0x00c9_f050,
            object_ops::bhksimpleshapephantom::bhk_simple_shape_phantom_init(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_2fc0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(ROTATION_RENORMALIZE, |e, a| {
                e.mem.set_u32(a[0], 0x5555);
                Ret::default()
            });
            let mut allocator_slots = vec![0u32; 2];
            allocator_slots[1] = ALLOC_SLOT;
            e.put_vtable(ALLOCATOR_VTABLE, &allocator_slots);
            e.map(ROUTER_OBJECT, 0x40);
            e.mem.set_u32(ROUTER_OBJECT + 0x10, ROUTER_OBJECT + 0x20);
            e.mem.set_u32(ROUTER_OBJECT + 0x20, ALLOCATOR_VTABLE);
            e.register(MEMORY_ROUTER, |_, _| ROUTER_OBJECT.into_ret());
            e.register(ALLOC_SLOT, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(HAVOK_PHANTOM_CONSTRUCT, |e, a| {
                for word in 0..16 {
                    let value = e.mem.u32(a[2] + 4 * word);
                    e.mem.set_u32(a[0] + 0x100 + 4 * word, value);
                }
                a[0].into_ret()
            });
            e.register(SET_HK_OBJECT_SLOT, |_, _| Ret::default());
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            e.register(POST_INIT_SLOT, |_, _| Ret::default());
            let this = object(e);
            let cinfo = e.mem.alloc(0x70);
            e.mem.set_u32(cinfo, 0xaaaa);
            e.mem.set_u32(cinfo + 4, 0xbbbb);
            for word in 0..16u32 {
                e.mem.set_u32(cinfo + 0x20 + 4 * word, 0x100 + word);
            }
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calls_the_handler_of_each_element_from_the_last() {
        Diff::new(entry!(
            0x00c9_f1e0,
            object_ops::bhksimpleshapephantom::calls_the_handler_of_each_element_from_the_last(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(HANDLER_ONE, |_, _| Ret::default());
            e.register(HANDLER_TWO, |_, _| Ret::default());
            let (this, _havok, _elements, _dispatcher, argument) = dispatch_setup(e);
            args![this, argument].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_simple_shape_phantom_get_viewer_strings() {
        Diff::new(entry!(
            0x00c9_f270,
            object_ops::bhksimpleshapephantom::bhk_simple_shape_phantom_get_viewer_strings(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(SHAPE_PHANTOM_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(GET_VIEWER_STRING, |_, _| 0x1111u32.into_ret());
            e.register(STRING_ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                Ret::default()
            });
            e.mem.set_u32(CLASS_RTTI, 0x4242);
            let this = e.mem.alloc(0x20);
            let array = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x40);
            e.mem.set_u32(array + 4, base);
            e.mem.set_u16(array + 8, 0);
            e.mem.set_u16(array + 0xe, 4);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_clears_the_slot_without_a_call_when_nothing_is_held {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn clears_the_slot_without_a_call_when_nothing_is_held() {
        Diff::new(entry!(0x00c9_f320, object_ops::support_21_clears_the_slot_without_a_call_when_nothing_is_held::clears_the_slot_without_a_call_when_nothing_is_held(u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = e.mem.alloc(0x20);
                args![this, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkphantom {
    const STRINGS_GROW: u32 = 0x0096_ad30;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops::layouts::BhkPhantom;
    use engine_typed::havok::{object_ops, HAVOK};
    const PHANTOM_COUNT: u32 = 0x0126_8238;
    pub(crate) const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    pub(crate) const WORLD_OBJECT_DESTRUCT: u32 = 0x00c8_5790;
    const WORLD_REMOVE_PHANTOM: u32 = 0x00c6_8cb0;
    fn object_with_worlds(e: &mut Engine, world_object: u32, world: u32) -> u32 {
        let this = e.mem.alloc(0x18);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 8, 0x5555);
        e.map(0x0900_2000, 8);
        e.mem.set_u32(0x0900_2000, world_object);
        e.mem.set_u32(0x0900_2004, world);
        e.register(0x0900_0094, |e, _| Ret {
            eax: e.mem.u32(0x0900_2000),
            ..Ret::default()
        });
        e.register(0x0900_0098, |e, _| Ret {
            eax: e.mem.u32(0x0900_2004),
            ..Ret::default()
        });
        e.mem.set_u32(vtable + 0x94, 0x0900_0094);
        e.mem.set_u32(vtable + 0x98, 0x0900_0098);
        this
    }
    const WORLD_UPDATE_PHANTOM_FILTER: u32 = 0x00c9_44a0;
    const PHANTOM_RTTI: u32 = 0x0126_823c;
    pub(crate) fn strings_header(e: &mut Engine, size: u16, capacity: u16, step: u16) -> u32 {
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, step);
        strings
    }
    pub(crate) fn viewer_doubles(e: &mut Engine) {
        e.register(NI_GET_VIEWER_STRING, |_, a| Ret {
            eax: 0x7000 + a[0],
            ..Ret::default()
        });
        e.register(STRINGS_GROW, |_, _| Ret::default());
        e.register(STRINGS_SET_AT, |e, a| {
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(a[0] + 0x20 + 4 * a[1], text);
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
    }
    pub(crate) const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    pub(crate) const STRINGS_SET_AT: u32 = 0x0096_ae90;
    pub(crate) const WORLD_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00c8_6190;
    #[test]
    fn bhk_phantom_destruct() {
        Diff::new(entry!(
            0x00c9_f3b0,
            object_ops::bhkphantom::bhk_phantom_destruct(Ptr<BhkPhantom>)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(SERIALIZABLE_KILL, |_, _| Ret::default());
            e.register(WORLD_OBJECT_DESTRUCT, |_, _| Ret::default());
            e.map(PHANTOM_COUNT, 4);
            e.mem.set_u32(PHANTOM_COUNT, 2);
            let this = e.mem.alloc(0x18);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_phantom_remove() {
        Diff::new(entry!(
            0x00c9_f420,
            object_ops::bhkphantom::bhk_phantom_remove(Ptr<BhkPhantom>) -> u8
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(WORLD_REMOVE_PHANTOM, |_, _| Ret {
                eax: 0x101,
                ..Ret::default()
            });
            let holder = e.mem.alloc(0x360);
            e.mem.set_u32(holder + 0x350, 0x7777);
            let this = object_with_worlds(e, holder, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_phantom_update_c_filter() {
        Diff::new(entry!(
            0x00c9_f460,
            object_ops::bhkphantom::bhk_phantom_update_c_filter(Ptr<BhkPhantom>)
        ))
        .goes_by_address(&[0x00c9_44a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(WORLD_UPDATE_PHANTOM_FILTER, |_, _| Ret::default());
            let this = object_with_worlds(e, 0, 0x8888);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_phantom_get_viewer_strings() {
        Diff::new(entry!(
            0x00c9_f480,
            object_ops::bhkphantom::bhk_phantom_get_viewer_strings(Ptr<BhkPhantom>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            viewer_doubles(e);
            e.register(WORLD_OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.map(PHANTOM_RTTI, 4);
            e.mem.set_u32(PHANTOM_RTTI, 0x300);
            let this = e.mem.alloc(0x18);
            let strings = strings_header(e, 1, 4, 2);
            let tls = e.tls();
            e.mem.set_u32(tls + SCOPE_WORD, 9);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhksphererepshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_GET_VIEWER_STRINGS: u32 = 0x00c8_51c0;
    const CLASS_RTTI: u32 = 0x0126_8278;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn bhk_sphere_rep_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00ca_05b0,
            object_ops::bhksphererepshape::bhk_sphere_rep_shape_get_viewer_strings(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_51c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(CLASS_RTTI, 4);
            e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
            e.register(BASE_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
            e.register(STRINGS_GROW, |_, _| Ret::default());
            let stored = Rc::new(RefCell::new(Vec::new()));
            let sink = stored.clone();
            e.register_double(STRINGS_SET_AT, move |e, a| {
                sink.borrow_mut().push((a[1], e.mem.u32(a[2])));
                Ret::default()
            });
            let this = e.mem.alloc(0x14);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 4);
            e.mem.set_u16(strings + 0xa, 1);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhksphereshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops::layouts::BhkSphereShape;
    use engine_typed::havok::{object_ops, HAVOK};
    const CONVEX_DESTRUCT: u32 = 0x00c9_fb00;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const SPHERE_SHAPE_COUNT: u32 = 0x0126_8280;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const SPHERE_SHAPE_CONSTRUCT: u32 = 0x0094_dbb0;
    const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
    const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;
    fn shape(e: &mut Engine) -> u32 {
        let mut slots = vec![0u32; 0x38];
        slots[0x8c / 4] = SET_HK_OBJECT_SLOT;
        slots[0xb4 / 4] = CREATE_CINFO_SLOT;
        slots[0xbc / 4] = POST_INIT_SLOT;
        slots[0xc4 / 4] = COPY_MEMBERS_SLOT;
        e.put_vtable(SHAPE_TABLE, &slots);
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this, SHAPE_TABLE);
        this
    }
    const COPY_MEMBERS_SLOT: u32 = 0x7000_00c4;
    const POST_INIT_SLOT: u32 = 0x7000_00bc;
    const SET_HK_OBJECT_SLOT: u32 = 0x7000_008c;
    const SHAPE_TABLE: u32 = 0x7001_1000;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const SCOPE_WORD: u32 = 0x2b4;
    const CONVEX_COPY_CINFO: u32 = 0x00c9_fb70;
    const DEFAULT_RADIUS: u32 = 0x010c_72bc;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const HAVOK_SPHERE_CONSTRUCT: u32 = 0x00cd_8160;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const ALLOCATOR_VTABLE: u32 = 0x7001_2000;
    const ALLOC_SLOT: u32 = 0x7000_0004;
    const ROUTER_OBJECT: u32 = 0x7100_0000;
    const CLASS_RTTI: u32 = 0x0126_8288;
    const CONVEX_GET_VIEWER_STRINGS: u32 = 0x00c9_fc50;
    const GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
    #[test]
    fn bhk_sphere_shape_destructor() {
        Diff::new(entry!(
            0x00ca_0660,
            object_ops::bhksphereshape::bhk_sphere_shape_destructor(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(SERIALIZABLE_KILL, |_, _| Ret::default());
            e.register(CONVEX_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x14);
            e.mem.set_u32(SPHERE_SHAPE_COUNT, 3);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructs_the_shape_in_a_new_block() {
        Diff::new(entry!(0x00ca_06d0, object_ops::bhksphereshape::constructs_the_shape_in_a_new_block() -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(HEAP_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
                e.register(SPHERE_SHAPE_CONSTRUCT, |_, a| (a[0] + 1).into_ret());
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_sphere_shape_copy_members() {
        Diff::new(entry!(
            0x00ca_0740,
            object_ops::bhksphereshape::bhk_sphere_shape_copy_members(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(SHAPE_COPY_MEMBERS, |_, _| Ret::default());
            let cinfo = e.mem.alloc(8);
            e.mem.set_f32(cinfo + 4, 1.5);
            e.register_double(CREATE_CINFO_SLOT, move |_, _| cinfo.into_ret());
            let this = shape(e);
            let clone = e.mem.alloc(0x14);
            let process = e.mem.alloc(0x20);
            e.mem.set_f32(process + 0x10, 4.0);
            args![this, clone, process].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_sphere_shape_create_clone() {
        Diff::new(entry!(0x00ca_0780, object_ops::bhksphereshape::bhk_sphere_shape_create_clone(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(CLONE_LOCK, |_, _| Ret::default());
                e.register(CLONE_UNLOCK, |_, _| Ret::default());
                e.register(HEAP_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
                e.register(SPHERE_SHAPE_CONSTRUCT, |_, a| a[0].into_ret());
                e.register(COPY_MEMBERS_SLOT, |_, _| Ret::default());
                let this = shape(e);
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                args![this, 0x9999u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_sphere_shape_create_cinfo() {
        Diff::new(entry!(
            0x00ca_0840,
            object_ops::bhksphereshape::bhk_sphere_shape_create_cinfo(
                Ptr<BhkSphereShape>,
                Ptr,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(CONVEX_COPY_CINFO, |_, _| Ret::default());
            e.mem.set_f32(DEFAULT_RADIUS, 1.25);
            let this = shape(e);
            let created = e.mem.alloc(4);
            e.mem.set_u8(created + 1, 0x55);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            args![this, created].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_sphere_shape_init() {
        Diff::new(entry!(
            0x00ca_0900,
            object_ops::bhksphereshape::bhk_sphere_shape_init(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC_SLOT]);
            e.map(ROUTER_OBJECT, 0x40);
            e.mem.set_u32(ROUTER_OBJECT + 0x10, ROUTER_OBJECT + 0x20);
            e.mem.set_u32(ROUTER_OBJECT + 0x20, ALLOCATOR_VTABLE);
            e.register(MEMORY_ROUTER, |_, _| ROUTER_OBJECT.into_ret());
            e.register(ALLOC_SLOT, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(HAVOK_SPHERE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(SET_HK_OBJECT_SLOT, |_, _| Ret::default());
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            e.register(POST_INIT_SLOT, |_, _| Ret::default());
            let this = shape(e);
            let cinfo = e.mem.alloc(8);
            e.mem.set_u32(cinfo + 4, 0x7f80_0001);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_sphere_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00ca_0ac0,
            object_ops::bhksphereshape::bhk_sphere_shape_get_viewer_strings(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(CONVEX_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(GET_VIEWER_STRING, |_, _| 0x1111u32.into_ret());
            e.register(STRING_ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                Ret::default()
            });
            e.mem.set_u32(CLASS_RTTI, 0x4242);
            let this = e.mem.alloc(0x14);
            let array = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x40);
            e.mem.set_u32(array + 4, base);
            e.mem.set_u16(array + 8, 0);
            e.mem.set_u16(array + 0xe, 4);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkragdollpenetrationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops::layouts::{BhkRagdollPenetrationUtil, ConstrainedSystem};
    use engine_typed::havok::{object_ops, HAVOK};
    const HEAP_FREE: u32 = 0x00aa_4060;
    const BUDGET_SECONDS: u32 = 0x0126_82b4;
    const FLOAT_TO_INT64: u32 = 0x00ec_62f6;
    const GET_TIMER: u32 = 0x00aa_4d80;
    const MILLISECONDS: u32 = 0x0101_7b70;
    const RESET_DETECTION: u32 = 0x00d1_fa20;
    const TICK_SCALE: u32 = 0x011a_c39c;
    fn copy_arrays(e: &mut Engine, words: &[u32]) -> (u32, u32) {
        let source = e.mem.alloc(0x10);
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *word);
        }
        e.mem.set_u32(source + 4, data);
        e.mem.set_u32(source + 8, words.len() as u32);
        e.register_double(0x0900_0400, |e, a| ret(e.mem.alloc(a[1] * 4)));
        e.register(0x0900_0401, |_, _| Ret::default());
        let target = object_with_slots(e, 0x0200_0600, &[(4, 0x0900_0400), (8, 0x0900_0401)]);
        (source, target)
    }
    fn object_with_slots(e: &mut Engine, vtable: u32, slots: &[(u32, u32)]) -> u32 {
        let mut table = vec![0u32; 0x40];
        for (offset, target) in slots {
            table[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(vtable, &table);
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, vtable);
        object
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn hka_ragdoll_raycast_interface_scalar_deleting_destructor() {
        Diff::new(entry!(0x00ca_0ca0, object_ops::bhkragdollpenetrationutil::hka_ragdoll_raycast_interface_scalar_deleting_destructor(Ptr, u8) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.register(HEAP_FREE, |_, _| Ret::default());
                let block = e.mem.alloc(0x10);

                args![block, 0u8].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn restarting_detection_marks_every_system_and_resets_the_timer() {
        Diff::new(entry!(0x00ca_0cd0, object_ops::bhkragdollpenetrationutil::restarting_detection_marks_every_system_and_resets_the_timer(Ptr<BhkRagdollPenetrationUtil>)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let util = e.new_object::<BhkRagdollPenetrationUtil>();
                let systems = e.mem.alloc(8);
                let mut detectors = vec![];
                let mut records = vec![];
                for i in 0..2 {
                    let detector = e.mem.alloc(0x40);
                    let system = e.new_object::<ConstrainedSystem>();
                    e.set(
                        system,
                        ConstrainedSystem::pDetectionUtil,
                        Ptr::new(detector),
                    );
                    e.mem.set_u32(systems + 4 * i, system.addr());
                    detectors.push(detector);
                    records.push(system);
                }
                e.set(
                    util,
                    BhkRagdollPenetrationUtil::pActiveSystems,
                    Ptr::new(systems),
                );
                e.set(util, BhkRagdollPenetrationUtil::iActiveSystemsSize, 2);
                e.register(RESET_DETECTION, |_, _| Ret::default());
                e.set_global(BUDGET_SECONDS, 0.5f32);
                e.set_global(MILLISECONDS, 1000.0f64);
                e.set_global(TICK_SCALE, 2.0f32);
                e.register(GET_TIMER, |_, _| 12345u64.into_ret());
                e.register_double(FLOAT_TO_INT64, |_, a| {
                    let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                    (value as u64).into_ret()
                });

                args![util].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copying_an_array_resizes_the_target_and_copies_the_words() {
        Diff::new(entry!(0x00ca_0e60, object_ops::bhkragdollpenetrationutil::copying_an_array_resizes_the_target_and_copies_the_words(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (source, target) = copy_arrays(e, &[7, 8, 9]);

                args![source, target].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_21_destructor_stores_the_vtable_releases_the_buffer_and_frees_on_request {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    const RELEASE_BUFFER: u32 = 0x00aa_10f0;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    #[test]
    fn destructor_stores_the_vtable_releases_the_buffer_and_frees_on_request() {
        Diff::new(entry!(0x00ca_4440, object_ops::support_21_destructor_stores_the_vtable_releases_the_buffer_and_frees_on_request::destructor_stores_the_vtable_releases_the_buffer_and_frees_on_request(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(RELEASE_BUFFER, nothing);
                e.register(MEMORY_DEALLOCATE, nothing);
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 4, 0x7777);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhknitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;

    #[test]
    fn bhk_ni_tri_strips_shape_scalar_deleting_destructor() {
        Diff::new(entry!(0x00ca_6650, object_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00ca_6590]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(0x00ca_6590, |_, _| Ret::default());
                e.register(0x00aa_1460, |_, _| Ret::default());
                let this = 0x5000u32;
                args![this, 0xfffe_u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkmalleableconstraint {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BRIDGE_ATOM_INIT: u32 = 0x00d2_1ce0;
    const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
    const DATA_CONSTRUCT: u32 = 0x00cb_9090;
    const DATA_SET_CHILD: u32 = 0x00ca_9b40;
    const DATA_SIZE: u32 = 0xe0;
    const MANAGER_CLONE: u32 = 0x00cf_4a30;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    fn cinfo_with_data(e: &mut Engine, wrapped: u32, strength: u32) -> (u32, u32) {
        let data = e.mem.alloc(DATA_SIZE);
        e.mem.set_u32(data + 0xc, wrapped);
        e.mem.set_u32(data + 0x1c, strength);
        let cinfo = e.mem.alloc(0x14);
        e.mem.set_u32(cinfo + 4, data);
        (cinfo, data)
    }
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
    const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
    const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;
    const CONSTRAINT_COPY_CINFO: u32 = 0x00c8_9c80;
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
    const CINFO_SET_DATA: u32 = 0x00c8_9ac0;
    const MANAGER_GET_INFO: u32 = 0x00cf_4840;
    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    #[test]
    fn hk_malleable_constraint_cinfo_clone_data() {
        Diff::new(entry!(
            0x00ca_9bd0,
            object_ops::bhkmalleableconstraint::hk_malleable_constraint_cinfo_clone_data(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00ca_9aa0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_3000, 0x1000);
            e.set_global(0x0101_3ea4, 0x7f80_0001u32);
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);

            let log: Calls = Rc::default();
            record(e, DATA_CONSTRUCT, 0, &log);
            record(e, MANAGER_CLONE, 0x7000, &log);
            record(e, DATA_SET_CHILD, 0, &log);
            record(e, REMOVE_REFERENCE, 0, &log);
            record(e, BRIDGE_ATOM_INIT, 0, &log);
            record(e, CINFO_CLONE_DATA, 0, &log);
            let (cinfo, _) = cinfo_with_data(e, 0x4000, 0x7f80_0001);
            args![cinfo, 0u32, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_malleable_constraint_cinfo_create_data() {
        Diff::new(entry!(0x00ca_9da0, object_ops::bhkmalleableconstraint::hk_malleable_constraint_cinfo_create_data(Ptr) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00ca_9aa0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0101_3000,0x1000);
 e.set_global(0x0101_3ea4,0x7f80_0001u32);
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);

                let log: Calls = Rc::default();
                record(e, DATA_CONSTRUCT, 0, &log);
                let cinfo = e.mem.alloc(0x14);
                args![cinfo].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_malleable_constraint_create_clone() {
        Diff::new(entry!(0x00ca_9e60, object_ops::bhkmalleableconstraint::bhk_malleable_constraint_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, _) = (word, block);
                e.map(0x0126_8000, 0x1000);
                let clone = e.mem.alloc(0x10);
                let log: Calls = Rc::default();
                record(e, CLONE_CRIT_LOCK, 0, &log);
                record(e, CLONE_CRIT_UNLOCK, 0, &log);
                record(e, ALLOCATE, clone, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                record(e, CONSTRAINT_COPY_MEMBERS, 0, &log);
                let this = e.mem.alloc(0x10);
                args![this, 0x55u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_malleable_constraint_create_cinfo() {
        Diff::new(entry!(0x00ca_9f40, object_ops::bhkmalleableconstraint::bhk_malleable_constraint_create_cinfo(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, _) = (word, block);
                let log: Calls = Rc::default();
                let block = e.mem.alloc(0x14);
                for offset in 0..5 {
                    e.mem.set_u32(block + 4 * offset, 0xdead);
                }
                record(e, POOL_ALLOCATE, block, &log);
                record(e, CONSTRAINT_COPY_CINFO, 0, &log);
                let this = e.mem.alloc(0x10);
                e.mem.set_u32(this + 8, 0x5000);
                let created = e.mem.alloc(4);
                args![this, created].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_malleable_constraint_cinfo_get_viewer_strings() {
        Diff::new(entry!(
            0x00ca_a010,
            object_ops::bhkmalleableconstraint::hk_malleable_constraint_cinfo_get_viewer_strings(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            let log: Calls = Rc::default();
            record(e, CINFO_GET_VIEWER_STRINGS, 0, &log);
            record(e, VIEWER_STRING_FLOAT, 0x3000, &log);
            record(e, CINFO_SET_DATA, 0, &log);
            record(e, 0x0900_0030, 0, &log);
            record(e, 0x0900_0034, 0, &log);
            record(e, 0x0900_0038, 6, &log);
            let helper = vobject(e, 0x20, &[(0x14, 0x0900_0030), (0, 0x0900_0034)]);
            record(e, MANAGER_GET_INFO, helper, &log);
            e.register_double(STRINGS_SET_AT, |e, a| {
                let text = e.mem.u32(a[2]);
                e.mem.set_u32(0x0900_1000 + 4 * a[1], text);
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            e.map(0x0900_1000, 0x100);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 8);
            let wrapped = vobject(e, 0x20, &[(0x20, 0x0900_0038)]);
            let (cinfo, _) = cinfo_with_data(e, wrapped, 0x7f80_0001);
            args![cinfo, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhklimitedhingeconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CONSTRAINT_SET_ENTITY_B: u32 = 0x00c8_9cf0;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const APPLY_SCALE: u32 = 0x00cb_d9e0;
    const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
    const DATA_CONSTRUCT: u32 = 0x00cb_9090;
    const DATA_SIZE: u32 = 0xe0;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SCOPE_WORD: u32 = 0x2b4;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    fn source_data(e: &mut Engine) -> u32 {
        let data = e.mem.alloc(DATA_SIZE);
        for word in 0..(DATA_SIZE / 4) {
            e.mem.set_u32(data + word * 4, 0x1000 + word);
        }
        e.mem.set_u32(data + 0xb0, 0);
        e.mem.set_f32(data + 0xbc, 1.5);
        e.mem.set_u32(data + 0xc4, 0x7f80_0001);
        data
    }
    const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
    const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
    const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
    fn constraint(e: &mut Engine, hk_object: u32, info: u32) -> u32 {
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, hk_object);
        e.mem.set_u32(this + 0xc, info);
        let table = e.mem.alloc(0xc0);
        e.mem.set_u32(this, table);
        this
    }
    const CINFO_SIZE: u32 = 0x14;
    const CONSTRAINT_COPY_CINFO: u32 = 0x00c8_9c80;
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
    const DEFAULT_MAX_FRICTION: u32 = 0x0101_6410;
    pub(crate) fn stream_fixture(e: &mut Engine, log: &Calls) -> u32 {
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(io + 8, 0x0900_0008);
        e.mem.set_u32(io + 0xc, 0x0900_000c);
        let reader = Rc::clone(log);
        e.register_double(0x0900_0008, move |e, a| {
            reader.borrow_mut().push((0x0900_0008, a.to_vec()));
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, 0x10 + i as u8);
            }
            ret(a[2])
        });
        let writer = Rc::clone(log);
        e.register_double(0x0900_000c, move |_, a| {
            writer.borrow_mut().push((0x0900_000c, a.to_vec()));
            ret(a[2])
        });
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u8(stream + 0x1e4, 1);
        e.mem.set_u8(stream + 0x1e5, 1);
        stream
    }
    const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
    const CINFO_SAVE_MOTOR: u32 = 0x00c8_a4b0;
    const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
    const DEGREES_FACTOR: u32 = 0x0102_f248;
    const POINT_FROM_VECTOR: u32 = 0x004a_3970;
    const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
    #[test]
    fn set_entity_b_forwards_both_words() {
        Diff::new(entry!(
            0x00ca_a1b0,
            object_ops::bhklimitedhingeconstraint::set_entity_b_forwards_both_words(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, CONSTRAINT_SET_ENTITY_B, 0, &log);
            args![0x1234u32, 0x5678u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_the_object_and_counts_it() {
        Diff::new(entry!(0x00ca_a1c0, object_ops::bhklimitedhingeconstraint::builds_the_object_and_counts_it() -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                let object = e.mem.alloc(0x10);
                let log: Calls = Rc::default();
                record(e, ALLOCATE, object, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                e.mem.set_u32(object + 0xc, 9);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn clone_data_copies_the_blocks_and_the_floats() {
        Diff::new(entry!(
            0x00ca_a250,
            object_ops::bhklimitedhingeconstraint::clone_data_copies_the_blocks_and_the_floats(
                Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            let data = source_data(e);
            let cinfo = e.mem.alloc(0x14);
            e.mem.set_u32(cinfo + 4, data);
            let target = e.mem.alloc(DATA_SIZE);
            let info = e.mem.alloc(0x20);
            e.mem.set_f32(info + 0x10, 1.0);
            let log: Calls = Rc::default();
            record(e, APPLY_SCALE, 0, &log);
            record(e, CINFO_CLONE_DATA, 0, &log);
            record(e, DATA_CONSTRUCT, 0, &log);
            args![cinfo, target, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_data_builds_the_block_once() {
        Diff::new(entry!(0x00ca_a3f0, object_ops::bhklimitedhingeconstraint::create_data_builds_the_block_once(Ptr) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, fresh) = (word, block);
                let log: Calls = Rc::default();
                record(e, DATA_CONSTRUCT, fresh, &log);
                let cinfo = e.mem.alloc(0x14);
                args![cinfo].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_limited_hinge_constraint_create_clone() {
        Diff::new(entry!(0x00ca_a4a0, object_ops::bhklimitedhingeconstraint::bhk_limited_hinge_constraint_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, _) = (word, block);
                e.map(0x0126_8000, 0x1000);
                let clone = e.mem.alloc(0x10);
                let data = e.mem.alloc(DATA_SIZE);
                e.mem.set_u32(data + 0xb0, 1);
                let hk_object = e.mem.alloc(0x20);
                e.mem.set_u32(hk_object + 0xc, data);
                let this = constraint(e, hk_object, 0);
                let table = e.mem.u32(this);
                e.mem.set_u32(table + 0xb4, 0x0900_00b4);
                let cinfo_object = e.mem.alloc(0x14);
                let cinfo_table = e.mem.alloc(0x10);
                e.mem.set_u32(cinfo_object, cinfo_table);
                e.mem.set_u32(cinfo_table + 4, 0x0900_0104);
                let log: Calls = Rc::default();
                record(e, CLONE_CRIT_LOCK, 0, &log);
                record(e, CLONE_CRIT_UNLOCK, 0, &log);
                record(e, ALLOCATE, clone, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                record(e, CONSTRAINT_COPY_MEMBERS, 0, &log);
                record(e, 0x0900_00b4, cinfo_object + 4, &log);
                record(e, 0x0900_0104, 0, &log);
                args![this, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_limited_hinge_constraint_create_cinfo() {
        Diff::new(entry!(0x00ca_a5d0, object_ops::bhklimitedhingeconstraint::bhk_limited_hinge_constraint_create_cinfo(Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, _) = (word, block);
                let block = e.mem.alloc(CINFO_SIZE);
                let log: Calls = Rc::default();
                record(e, POOL_ALLOCATE, block, &log);
                record(e, CONSTRAINT_COPY_CINFO, 0, &log);
                let this = constraint(e, 0x5000, 0);
                let created = e.mem.alloc(4);
                e.mem.set_u32(created, 0xffff_ffff);
                args![this, created].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn load_binary_reads_the_blocks_and_defaults_a_zero_friction() {
        Diff::new(entry!(0x00ca_a6a0, object_ops::bhklimitedhingeconstraint::load_binary_reads_the_blocks_and_defaults_a_zero_friction(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                let stream = stream_fixture(e, &log);
                let _io = e.mem.u32(stream + 0x24c);
                record(e, CINFO_LOAD_BINARY, 0, &log);
                e.map(0x0101_6000, 0x1000);
                e.set_global(DEFAULT_MAX_FRICTION, 0x42c8_0000u32);
                let data = e.mem.alloc(DATA_SIZE);
                let cinfo = e.mem.alloc(0x14);
                e.mem.set_u32(cinfo + 4, data);
                e.mem.set_u32(stream + 4, 0x1d);
                args![cinfo, stream].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn save_binary_writes_the_blocks_and_the_active_byte_only_with_a_motor() {
        Diff::new(entry!(0x00ca_a840, object_ops::bhklimitedhingeconstraint::save_binary_writes_the_blocks_and_the_active_byte_only_with_a_motor(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                let stream = stream_fixture(e, &log);
                let _io = e.mem.u32(stream + 0x250);
                record(e, CINFO_SAVE_BINARY, 0, &log);
                record(e, CINFO_SAVE_MOTOR, 0, &log);
                let data = e.mem.alloc(DATA_SIZE);
                let cinfo = e.mem.alloc(0x14);
                e.mem.set_u32(cinfo + 4, data);
                args![cinfo, stream].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn get_viewer_strings_lists_the_points_angles_and_motor_state() {
        Diff::new(entry!(0x00ca_a960, object_ops::bhklimitedhingeconstraint::get_viewer_strings_lists_the_points_angles_and_motor_state(Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, _) = (word, block);
                e.map(0x0102_f000, 0x1000);
                e.set_global(DEGREES_FACTOR, 57.0f64);
                let data = e.mem.alloc(DATA_SIZE);
                e.mem.set_f32(data + 0xc4, 2.0);
                e.mem.set_f32(data + 0xc8, 3.0);
                e.mem.set_f32(data + 0xbc, 4.0);
                e.mem.set_f32(data + 0xac, 0.5);
                e.mem.set_u8(data + 0xa2, 1);
                let cinfo = e.mem.alloc(0x14);
                e.mem.set_u32(cinfo + 4, data);
                let strings = e.mem.alloc(0x10);
                e.mem.set_u16(strings + 8, 64);
                let log: Calls = Rc::default();
                record(e, CINFO_GET_VIEWER_STRINGS, 0, &log);
                record(e, POINT_FROM_VECTOR, 0, &log);
                record(e, POINT_GET_VIEWER_STRING, 0x3000, &log);
                record(e, VIEWER_STRING_FLOAT, 0x3001, &log);
                record(e, VIEWER_STRING_TEXT, 0x3002, &log);
                e.register_double(STRINGS_SET_AT, |e, a| {
                    let text = e.mem.u32(a[2]);
                    e.mem.set_u32(0x0900_1000 + 4 * a[1], text);
                    let size = e.mem.u16(a[0] + 0xa);
                    e.mem.set_u16(a[0] + 0xa, size + 1);
                    Ret::default()
                });
                e.map(0x0900_1000, 0x100);
                args![cinfo, strings].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpallcdpointcollector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use engine_typed::havok::object_ops::layouts::{HkArrayBase, HkpAllCdPointCollector};
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const CD_BODY_PARENT: u32 = 0x0c;
    const CD_BODY_SHAPE_KEY: u32 = 0x04;
    const HIT_SIZE: u32 = 0x70;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUICK_SORT: u32 = 0x009b_2ed0;
    const ROOT_CD_POINT_ASSIGN: u32 = 0x0062_12c0;
    const ALLOCATOR: u32 = 0x0300_0040;
    const ROUTER: u32 = 0x0300_0000;
    fn body(e: &mut Engine, key: u32, parent: u32) -> u32 {
        let b = e.mem.alloc(0x20);
        e.mem.set_u32(b + CD_BODY_SHAPE_KEY, key);
        e.mem.set_u32(b + CD_BODY_PARENT, parent);
        b
    }
    #[test]
    fn hkp_all_cd_point_collector_add_cd_point() {
        Diff::new(entry!(
            0x00ca_b970,
            object_ops::hkpallcdpointcollector::hkp_all_cd_point_collector_add_cd_point(
                Ptr<HkpAllCdPointCollector>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(ROUTER, 0x100);
            e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
            e.register(MEMORY_ROUTER, |_, _| ROUTER.into_ret());

            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let block = e.mem.alloc(4 * HIT_SIZE);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            e.register(QUICK_SORT, |_, _| Ret::default());
            e.register(ROOT_CD_POINT_ASSIGN, |e, a| {
                let bytes = e.mem.bytes(a[1], 8);
                e.mem.write(a[0], &bytes);
                a[0].into_ret()
            });
            let collector = e.new_object::<HkpAllCdPointCollector>();
            let root_a = body(e, 0, 0);
            let mid_a = body(e, 11, root_a);
            let leaf_a = body(e, 10, mid_a);
            let lone_b = body(e, 99, 0);
            let point = e.mem.alloc(0x40);
            for i in 0..8 {
                e.mem.set_u32(point + 4 * i, 0x100 + i);
            }
            e.mem.set_u32(point + 0x20, leaf_a);
            e.mem.set_u32(point + 0x24, lone_b);
            args![collector, Ptr::<()>::new(point)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_all_cd_point_collector_add_root_cd_point() {
        Diff::new(entry!(
            0x00ca_ba90,
            object_ops::hkpallcdpointcollector::hkp_all_cd_point_collector_add_root_cd_point(
                Ptr<HkpAllCdPointCollector>,
                Ptr,
            )
                -> u32
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(ROUTER, 0x100);
            e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
            e.register(MEMORY_ROUTER, |_, _| ROUTER.into_ret());

            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let block = e.mem.alloc(4 * HIT_SIZE);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            e.register(QUICK_SORT, |_, _| Ret::default());
            e.register(ROOT_CD_POINT_ASSIGN, |e, a| {
                let bytes = e.mem.bytes(a[1], 8);
                e.mem.write(a[0], &bytes);
                a[0].into_ret()
            });
            let collector = e.new_object::<HkpAllCdPointCollector>();
            let source = e.mem.alloc(HIT_SIZE);
            e.mem.set_u32(source, 0xfeed);
            args![collector, Ptr::<()>::new(source)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_all_cd_point_collector_sort_hits() {
        Diff::new(entry!(
            0x00ca_bad0,
            object_ops::hkpallcdpointcollector::hkp_all_cd_point_collector_sort_hits(
                Ptr<HkpAllCdPointCollector>,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(ROUTER, 0x100);
            e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
            e.register(MEMORY_ROUTER, |_, _| ROUTER.into_ret());

            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let block = e.mem.alloc(4 * HIT_SIZE);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            e.register(QUICK_SORT, |_, _| Ret::default());
            e.register(ROOT_CD_POINT_ASSIGN, |e, a| {
                let bytes = e.mem.bytes(a[1], 8);
                e.mem.write(a[0], &bytes);
                a[0].into_ret()
            });
            let collector = e.new_object::<HkpAllCdPointCollector>();
            let hits = collector.at(HkpAllCdPointCollector::m_hits);
            e.set(hits, HkArrayBase::m_data, Ptr::new(0x7000));
            e.set(hits, HkArrayBase::m_size, 1);
            args![collector].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_a_missing_array_changes_nothing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    fn setup(e: &mut Engine, rows: i32, columns: i32, values: &[f32]) -> u32 {
        let this = e.mem.alloc(0x40);
        let data = e.mem.alloc(12 * values.len() as u32 + 12);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_f32(data + 12 * i as u32 + 8, *v);
        }
        e.mem.set_u32(this + 0x30, data);
        e.mem.set_i32(this + 0x10, rows);
        e.mem.set_i32(this + 0x14, columns);
        e.mem.set_f32(this + 0x34, 100.0);
        this
    }
    #[test]
    fn a_missing_array_changes_nothing() {
        Diff::new(entry!(
            0x00ca_fef0,
            object_ops::support_21_a_missing_array_changes_nothing::a_missing_array_changes_nothing(
                u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = setup(e, 2, 2, &[1.0; 4]);
            e.mem.set_u32(this + 0x30, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstringptr {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops::layouts::HkStringPtr;
    use engine_typed::havok::{object_ops, HAVOK};
    const EMPTY_STRING_WORD: u32 = 0x0126_8358;
    const STR_LEN: u32 = 0x00cb_10d0;
    const EMPTY: u32 = 0x00ab_0010;
    #[test]
    fn hk_string_ptr_get_length() {
        Diff::new(entry!(
            0x00cb_0a80,
            object_ops::hkstringptr::hk_string_ptr_get_length(Ptr<HkStringPtr>) -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(EMPTY_STRING_WORD, EMPTY);

            e.register(STR_LEN, |_, a| Ret {
                eax: a[0] ^ 0x100,
                ..Ret::default()
            });

            let this = e.mem.alloc(4);
            e.mem.set_u32(this, 0x5001);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstring {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const CRT_STRCHR: u32 = 0x00ec_7690;
    const CRT_STRNCMP: u32 = 0x00ec_8a19;
    const CRT_STRNCPY: u32 = 0x00ec_c7b0;
    const CRT_STRSTR: u32 = 0x00ec_7750;
    const CRT_STRTOUL: u32 = 0x00ec_8d33;
    const CRT_STRRCHR: u32 = 0x00ec_6e30;
    #[test]
    fn the_runtime_wrappers_forward_their_words() {
        Diff::new(entry!(0x00cb_0fd0, object_ops::hkstring::the_runtime_wrappers_forward_their_words(Ptr, Ptr, u32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for address in [
                    CRT_STRNCMP,
                    CRT_STRSTR,
                    CRT_STRCHR,
                    CRT_STRTOUL,
                    CRT_STRNCPY,
                ] {
                    e.register(address, |_, a| Ret {
                        eax: a.iter().fold(0x1000, |sum, word| sum + word),
                        ..Ret::default()
                    });
                }

                args![1u32, 2u32, 3u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_string_str_rchr() {
        Diff::new(entry!(0x00cb_1150, object_ops::hkstring::hk_string_str_rchr(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(CRT_STRRCHR, |_, a| Ret {
                    eax: a[0] + a[1],
                    ..Ret::default()
                });

                args![0x1000u32, 0x2fu32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const LAST_ROW_CONSTANT: u32 = 0x010c_7170;
    const ROW_MASK: u32 = 0x010c_4c10;
    #[test]
    fn matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word() {
        Diff::new(entry!(0x00cb_2050, object_ops::support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word::matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for (lane, word) in [0xffff_ffffu32, 0xffff_ffff, 0xffff_ffff, 0]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_u32(ROW_MASK + 4 * lane as u32, word);
                }
                for (lane, word) in [0x1u32, 0x2, 0x3, 0x3f80_0000].into_iter().enumerate() {
                    e.mem.set_u32(LAST_ROW_CONSTANT + 4 * lane as u32, word);
                }
                let matrix = e.mem.alloc(0x40);
                for i in 0..16 {
                    e.mem.set_u32(matrix + 4 * i, 0x1111_0000 + i);
                }
                let out = e.mem.alloc(0x40);
                args![matrix, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn matrix_copy_in_the_other_direction_is_the_same_copy() {
        Diff::new(entry!(0x00cb_20b0, object_ops::support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word::matrix_copy_in_the_other_direction_is_the_same_copy(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for (lane, word) in [0xffff_ffffu32, 0xffff_ffff, 0xffff_ffff, 0]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_u32(ROW_MASK + 4 * lane as u32, word);
                }
                for (lane, word) in [0x1u32, 0x2, 0x3, 0x3f80_0000].into_iter().enumerate() {
                    e.mem.set_u32(LAST_ROW_CONSTANT + 4 * lane as u32, word);
                }
                let matrix = e.mem.alloc(0x40);
                for i in 0..16 {
                    e.mem.set_u32(matrix + 4 * i, 0x1111_0000 + i);
                }
                let this = e.mem.alloc(0x40);
                args![this, matrix].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hktransform {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const CONVERT_TO_TRANSFORM: u32 = 0x00ce_5300;
    type Lanes = [f32; 4];
    const TRANSFORM_SIZE: u32 = 0x40;
    fn load_lanes(e: &Engine, addr: u32) -> Lanes {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    const SHIFTED: [Lanes; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];
    const TURNED: [Lanes; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [1.0, 2.0, 3.0, 1.0],
    ];
    fn product(e: &mut Engine, a: u32, b: u32) -> [Lanes; 4] {
        let out = e.mem.alloc(TRANSFORM_SIZE);
        e.call(0x00cb_2240, &args![out, a, b]);
        columns_of(e, out)
    }
    fn transform(e: &mut Engine, columns: [Lanes; 4]) -> u32 {
        let at = e.mem.alloc(TRANSFORM_SIZE);
        for (index, column) in columns.iter().enumerate() {
            store_lanes(e, at + 0x10 * index as u32, *column);
        }
        at
    }
    fn columns_of(e: &Engine, at: u32) -> [Lanes; 4] {
        std::array::from_fn(|index| load_lanes(e, at + 0x10 * index as u32))
    }
    #[test]
    fn multiplies_the_converted_source_by_the_other() {
        Diff::new(entry!(
            0x00cb_22c0,
            object_ops::hktransform::multiplies_the_converted_source_by_the_other(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register_double(CONVERT_TO_TRANSFORM, |e, a| {
                for (index, column) in TURNED.iter().enumerate() {
                    store_lanes(e, a[1] + 0x10 * index as u32, *column);
                }
                Ret::default()
            });

            let source = e.mem.alloc(0x40);
            let other = transform(e, SHIFTED);
            let this = e.mem.alloc(TRANSFORM_SIZE);
            let turned = transform(e, TURNED);
            let _want = product(e, turned, other);
            args![this, source, other].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkrotation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const MATRIX3_IS_OK: u32 = 0x00cd_4af0;
    const ABSOLUTE_VALUE_MASK_01017D10: u32 = 0x0101_7d10;
    const QUATERNION_SET_AXIS_ANGLE: u32 = 0x00cb_2450;
    const SIGN_LANES_0_2_3_010C8770: u32 = 0x010c_8770;
    const SIGN_LANES_1_TO_3_010C8780: u32 = 0x010c_8780;
    const UNIT_FIRST_LANE_010C7180: u32 = 0x010c_7180;
    fn matrix_engine(e: &mut Engine, columns: [[f32; 4]; 3]) -> u32 {
        rotation_engine_00cb2d90(e);
        e.map(0x0101_7000, 0x1000);
        for lane in 0..4 {
            e.mem
                .set_u32(ABSOLUTE_VALUE_MASK_01017D10 + 4 * lane, 0x7fff_ffff);
        }
        let matrix = e.mem.alloc(0x30);
        for (column, lanes) in columns.iter().enumerate() {
            for (lane, value) in lanes.iter().enumerate() {
                e.mem
                    .set_f32(matrix + 0x10 * column as u32 + 4 * lane as u32, *value);
            }
        }
        matrix
    }
    fn rotation_engine_00cb2d90(e: &mut Engine) {
        e.map(0x010c_7000, 0x2000);
        e.mem.set_f32(UNIT_FIRST_LANE_010C7180, 1.0);
        for lane in 1..4 {
            e.mem
                .set_u32(SIGN_LANES_1_TO_3_010C8780 + 4 * lane, 0x8000_0000);
        }
        for lane in [0, 2, 3] {
            e.mem
                .set_u32(SIGN_LANES_0_2_3_010C8770 + 4 * lane, 0x8000_0000);
        }
    }
    const QUATERNION_SET_AND_NORMALIZE: u32 = 0x00cb_2830;
    #[test]
    fn hk_rotation_is_ok() {
        Diff::new(entry!(0x00cb_2d70, object_ops::hkrotation::hk_rotation_is_ok(Ptr, u32) -> u32))
            .goes_by_address(&[0x00cd_4af0])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(MATRIX3_IS_OK, |_, _| Ret::default());

                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_rotation_set_axis_angle() {
        Diff::new(entry!(
            0x00cb_2e30,
            object_ops::hkrotation::hk_rotation_set_axis_angle(Ptr, u32, f32)
        ))
        .goes_by_address(&[0x00cb_2450, 0x00cb_2d90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let matrix = matrix_engine(e, [[9.0; 4]; 3]);

            e.register_double(QUATERNION_SET_AXIS_ANGLE, |e, a| {
                for (lane, value) in [1.0f32, 0.0, 0.0, 0.0].iter().enumerate() {
                    e.mem.set_f32(a[0] + 4 * lane as u32, *value);
                }
                Ret::default()
            });
            let axis = e.mem.alloc(16);

            args![matrix, axis, 0x7f80_0001u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_rotation_renormalize() {
        Diff::new(entry!(
            0x00cb_2fc0,
            object_ops::hkrotation::hk_rotation_renormalize(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let matrix = matrix_engine(e, [[9.0; 4]; 3]);

            e.register_double(QUATERNION_SET_AND_NORMALIZE, |e, a| {
                for (lane, value) in [0.0f32, 0.0, 0.0, 1.0].iter().enumerate() {
                    e.mem.set_f32(a[0] + 4 * lane as u32, *value);
                }
                Ret::default()
            });

            args![matrix].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkrigidbodyt {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const RIGID_BODY_LOAD_BINARY: u32 = 0x00c8_ea30;
    type Vector = [f32; 4];
    fn store_vector(e: &mut Engine, address: u32, vector: Vector) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }
    const CREATE_CINFO_SLOT: u32 = 0x7fff_00b4;
    fn body_t(e: &mut Engine, slots: &[(u32, u32)], rotation: Vector, offset: Vector) -> u32 {
        let table = vtable_with(e, slots);
        let this = object_with(e, table);
        let havok = e.mem.alloc(0x200);
        e.mem.set_u32(this + 8, havok);
        store_vector(e, this + 0x20, rotation);
        store_vector(e, this + 0x30, offset);
        this
    }
    fn object_with(e: &mut Engine, table: u32) -> u32 {
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, table);
        object
    }
    fn vtable_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        table
    }
    const RIGID_BODY_SAVE_BINARY: u32 = 0x00c8_d960;
    const RELEASE_CINFO_SLOT: u32 = 0x7fff_00a4;
    const DEFAULT_VECTOR: u32 = 0x0126_7e30;
    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
    const RIGID_BODY_SET_POSITION: u32 = 0x00c8_d170;
    const RIGID_BODY_SET_ROTATION: u32 = 0x00c8_d1a0;
    const SERIALIZABLE_POST_INIT: u32 = 0x00c8_76d0;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const ROTATION_FROM_QUATERNION: u32 = 0x00cb_2d90;
    const GET_POSITION_SLOT: u32 = 0x7fff_00d4;
    const GET_ROTATION_SLOT: u32 = 0x7fff_00d8;
    const ROTATION_BIAS: u32 = 0x010c_71e0;
    fn load_vector(e: &Engine, address: u32) -> Vector {
        [0, 4, 8, 12].map(|lane| e.mem.f32(address + lane))
    }
    fn half_turn_body(e: &mut Engine) -> u32 {
        set_bias(e);
        e.register(GET_ROTATION_SLOT, |e, a| {
            store_vector(e, a[1], [0.0, 0.0, 1.0, 0.0]);
            Ret::default()
        });
        body_t(
            e,
            &[(0xd8, GET_ROTATION_SLOT)],
            [0.0; 4],
            [1.0, 2.0, 3.0, 0.0],
        )
    }
    fn record_vectors(e: &mut Engine, address: u32, vectors: Vec<usize>, answer: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(vec![]));
        let sink = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            let read = vectors
                .iter()
                .map(|index| load_vector(e, a[*index]))
                .collect();
            sink.borrow_mut().push((a.to_vec(), read));
            answer.into_ret()
        });
        seen
    }
    type Seen = Rc<RefCell<Vec<(Vec<u32>, Vec<Vector>)>>>;
    fn set_bias(e: &mut Engine) {
        store_vector(e, ROTATION_BIAS, [-0.5; 4]);
    }
    const QUATERNION_NORMALIZE: u32 = 0x0056_11c0;
    const RIGID_BODY_SET_POS_ROT: u32 = 0x00c8_d1d0;
    const FIXED_STRING_ASSIGN: u32 = 0x00a5_b690;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const NI_MATRIX_FROM_ROTATION: u32 = 0x0062_4b10;
    const NI_POINT3_FROM_VECTOR: u32 = 0x0045_8620;
    const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
    const NODE_UPDATE: u32 = 0x00a5_9c60;
    const OBJECT_SET_NAME: u32 = 0x00a5_b950;
    const RIGID_BODY_CREATE_DISPLAY_GEOMETRY: u32 = 0x00c8_d2f0;
    const SCOPE_WORD: u32 = 0x2b4;
    fn display_doubles(e: &mut Engine) {
        const MATRIX_WORDS: [u32; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        interlocked(e);
        e.register(HEAP_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NODE_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(NODE_UPDATE, |_, _| Ret::default());
        e.register(FIXED_STRING_ASSIGN, |e, _| {
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(block, 5);
            (block + 8).into_ret()
        });
        e.register(OBJECT_SET_NAME, |_, _| Ret::default());
        e.register(ROTATION_FROM_QUATERNION, |_, _| Ret::default());
        e.register(NI_MATRIX_FROM_ROTATION, |e, a| {
            for (index, word) in MATRIX_WORDS.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * index as u32, word);
            }
            Ret::default()
        });
        e.register(NI_POINT3_FROM_VECTOR, |e, a| {
            for axis in 0..3 {
                let value = e.mem.u32(a[1] + 4 * axis);
                e.mem.set_u32(a[0] + 4 * axis, value);
            }
            Ret::default()
        });
        e.register(RIGID_BODY_CREATE_DISPLAY_GEOMETRY, |e, _| {
            let word = e.tls() + SCOPE_WORD;
            assert_eq!(e.mem.u32(word), 0x10);
            0x1234u32.into_ret()
        });
    }
    fn interlocked(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            value.into_ret()
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            value.into_ret()
        });
    }
    const COUNT_CLASS: u32 = 0x0126_83c0;
    const EMPTY_LOCK: u32 = 0x00a2_9680;
    const HK_ADD_REFERENCE: u32 = 0x00c9_0510;
    const HK_REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const SERIALIZABLE_SET_HK_OBJECT: u32 = 0x00c8_7760;
    fn body_with_shape(e: &mut Engine, references: u32) -> (u32, u32, u32) {
        let table = vtable_with(e, &[(0x8c, SET_HK_OBJECT_SLOT)]);
        let body = object_with(e, table);
        let havok = e.mem.alloc(0x40);
        let havok_shape = e.mem.alloc(0x20);
        let wrapper_table = vtable_with(e, &[(4, DELETE)]);
        let wrapper = object_with(e, wrapper_table);
        e.mem.set_u32(wrapper + 4, references);
        e.mem.set_u32(havok_shape + 8, wrapper);
        e.mem.set_u32(havok + 0x10, havok_shape);
        e.mem.set_u32(body + 8, havok);
        (body, havok, wrapper)
    }
    fn constructor_doubles(e: &mut Engine) {
        interlocked(e);
        e.register(REF_OBJECT_CONSTRUCT, |_, _| Ret::default());
        e.register(HK_ADD_REFERENCE, |_, _| Ret::default());
        e.register(HK_REMOVE_REFERENCE, |_, _| Ret::default());
        e.register(EMPTY_LOCK, |_, _| Ret::default());
        e.register(SET_HK_OBJECT_SLOT, |_, _| Ret::default());
        e.register(SERIALIZABLE_SET_HK_OBJECT, |_, _| Ret::default());
        e.register(DELETE, |_, _| Ret::default());
    }
    const DELETE: u32 = 0x7fff_0004;
    const SET_HK_OBJECT_SLOT: u32 = 0x7fff_008c;
    const CLASS_RTTI: u32 = 0x0126_83c8;
    const RIGID_BODY_GET_VIEWER_STRINGS: u32 = 0x00c8_f870;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const VIEWER_STRING_CLASS: u32 = 0x00a7_d330;
    const VIEWER_STRING_POINT: u32 = 0x00a5_9af0;
    const VIEWER_STRING_QUATERNION: u32 = 0x00a6_e190;
    #[test]
    fn bhk_rigid_body_t_load_binary() {
        Diff::new(entry!(
            0x00cb_3070,
            object_ops::bhkrigidbodyt::bhk_rigid_body_t_load_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(RIGID_BODY_LOAD_BINARY, |_, _| Ret::default());
            e.register(CREATE_CINFO_SLOT, |_, _| Ret::default());
            let this = body_t(e, &[(0xb4, CREATE_CINFO_SLOT)], [0.0; 4], [0.0; 4]);
            args![this, 0x9000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_t_save_binary() {
        Diff::new(entry!(
            0x00cb_3150,
            object_ops::bhkrigidbodyt::bhk_rigid_body_t_save_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(RIGID_BODY_SAVE_BINARY, |_, _| Ret::default());
            e.register(RELEASE_CINFO_SLOT, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x60);
            e.register_double(CREATE_CINFO_SLOT, move |e, a| {
                e.mem.set_u8(a[1], 1);
                cinfo.into_ret()
            });
            let this = body_t(
                e,
                &[(0xb4, CREATE_CINFO_SLOT), (0xa4, RELEASE_CINFO_SLOT)],
                [1.0, 2.0, 3.0, 4.0],
                [5.0, 6.0, 7.0, 8.0],
            );
            args![this, 0x9000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_t_post_init() {
        Diff::new(entry!(
            0x00cb_31a0,
            object_ops::bhkrigidbodyt::bhk_rigid_body_t_post_init(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_76d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(RIGID_BODY_SET_POSITION, |_, _| Ret::default());
            e.register(RIGID_BODY_SET_ROTATION, |_, _| Ret::default());
            e.register(SERIALIZABLE_POST_INIT, |_, _| Ret::default());
            store_vector(e, DEFAULT_VECTOR, [0.0; 4]);
            store_vector(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
            let this = body_t(e, &[], [9.0; 4], [9.0; 4]);
            let cinfo = e.mem.alloc(0x60);
            store_vector(e, cinfo + 0x30, [5.0, 6.0, 7.0, 8.0]);
            store_vector(e, cinfo + 0x40, [1.0, 2.0, 3.0, 4.0]);
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_t_set_rotation() {
        Diff::new(entry!(
            0x00cb_3250,
            object_ops::bhkrigidbodyt::bhk_rigid_body_t_set_rotation(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(QUATERNION_SET_MUL, |_, _| Ret::default());
            e.register(RIGID_BODY_SET_ROTATION, |_, _| Ret::default());
            let this = body_t(e, &[], [1.0, 2.0, 3.0, 4.0], [0.0; 4]);
            args![this, 0x6000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_t_get_transform() {
        Diff::new(entry!(0x00cb_3310, object_ops::bhkrigidbodyt::bhk_rigid_body_t_get_transform(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00cb_2d90]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(GET_POSITION_SLOT, |_, _| Ret::default());
                e.register(GET_ROTATION_SLOT, |_, _| Ret::default());
                e.register(ROTATION_FROM_QUATERNION, |_, _| Ret::default());
                let this = body_t(
                    e,
                    &[(0xd4, GET_POSITION_SLOT), (0xd8, GET_ROTATION_SLOT)],
                    [0.0; 4],
                    [0.0; 4],
                );
                let out = e.mem.alloc(0x40);
                args![this, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_rigid_body_t_set_position() {
        Diff::new(entry!(
            0x00cb_3480,
            object_ops::bhkrigidbodyt::bhk_rigid_body_t_set_position(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let _set = record_vectors(e, RIGID_BODY_SET_POSITION, vec![1], 0);
            let this = half_turn_body(e);
            let position = e.mem.alloc(0x10);
            store_vector(e, position, [10.0, 20.0, 30.0, 0.0]);
            args![this, position].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_t_set_pos_rot() {
        Diff::new(entry!(
            0x00cb_3570,
            object_ops::bhkrigidbodyt::bhk_rigid_body_t_set_pos_rot(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c6_6320, 0x0056_11c0, 0x00c8_d1d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            set_bias(e);
            e.register(QUATERNION_SET_MUL, |e, a| {
                store_vector(e, a[0], [0.0, 0.0, 3.0, 4.0]);
                Ret::default()
            });
            e.register(QUATERNION_NORMALIZE, |_, _| Ret::default());
            let _set = record_vectors(e, RIGID_BODY_SET_POS_ROT, vec![1, 2], 0);
            let this = body_t(e, &[], [1.0, 2.0, 3.0, 4.0], [1.0, 2.0, 3.0, 0.0]);
            let position = e.mem.alloc(0x10);
            store_vector(e, position, [10.0, 20.0, 30.0, 0.0]);
            let rotation = e.mem.alloc(0x10);
            store_vector(e, rotation, [0.0, 0.0, 1.0, 0.0]);
            args![this, position, rotation].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_t_create_display_geometry() {
        Diff::new(entry!(0x00cb_3650, object_ops::bhkrigidbodyt::bhk_rigid_body_t_create_display_geometry(Ptr, u32) -> u32))

            .goes_by_address(&[0x00cb_2d90,0x00c8_d2f0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                display_doubles(e);
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 7);
                let this = body_t(e, &[], [0.0; 4], [1.5, 2.5, 3.5, 4.5]);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_rigid_body_t_constructor() {
        Diff::new(entry!(0x00cb_38c0, object_ops::bhkrigidbodyt::bhk_rigid_body_t_constructor(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00c8_7c30,0x00c8_7760]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                constructor_doubles(e);
                let (body, _havok, _wrapper) = body_with_shape(e, 2);
                let this = e.mem.alloc(0x60);
                e.set_global(COUNT_CLASS, 3u32);
                args![this, body].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_rigid_body_t_get_viewer_strings() {
        Diff::new(entry!(
            0x00cb_3b20,
            object_ops::bhkrigidbodyt::bhk_rigid_body_t_get_viewer_strings(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(RIGID_BODY_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(VIEWER_STRING_CLASS, |_, _| 0xaaau32.into_ret());
            e.mem.set_u32(CLASS_RTTI, 0x4242);
            e.register(NI_POINT3_FROM_VECTOR, |e, a| {
                for axis in 0..3 {
                    let value = e.mem.u32(a[1] + 4 * axis);
                    e.mem.set_u32(a[0] + 4 * axis, value);
                }
                Ret::default()
            });
            let _rotation = record_vectors(e, VIEWER_STRING_QUATERNION, vec![0], 0xbbb);
            let _position = record_vectors(e, VIEWER_STRING_POINT, vec![0], 0xccc);
            e.register(STRINGS_GROW, |e, a| {
                e.mem.set_u16(a[0] + 8, 5);
                Ret::default()
            });
            let stored = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&stored);
            e.register_double(STRINGS_SET_AT, move |e, a| {
                sink.borrow_mut().push((a[1], e.mem.u32(a[2])));
                e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
                Ret::default()
            });
            let this = body_t(e, &[], [0.0; 4], [1.5, 2.5, 3.5, 4.5]);
            e.mem.set_u32(this + 0x20, 0x7fa0_0001);
            e.mem.set_f32(this + 0x24, 2.0);
            e.mem.set_f32(this + 0x28, 3.0);
            e.mem.set_f32(this + 0x2c, 4.0);
            let strings = e.mem.alloc(0x20);
            e.mem.set_u16(strings + 8, 1);
            e.mem.set_u16(strings + 0xe, 4);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 9);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpworldoperationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const AGENT_COPY_AND_RELINK_ENTRY: u32 = 0x00cf_eca0;
    const AGENT_DEALLOCATE_ENTRY: u32 = 0x00cf_e020;
    const AGENT_UTIL_GET_ISLAND_FROM_ENTRY: u32 = 0x00cc_0e20;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ENTITY_ISLAND: u32 = 0xcc;
    const ENTITY_MOTION_TYPE: u32 = 0xe8;
    const LINKED_COLLIDABLE_ENTRIES: u32 = 0x00d0_81e0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MOTION_FIXED: u32 = 5;
    const ALLOCATE: u32 = 0x0200_0100;
    const ALLOCATOR_VTABLE: u32 = 0x0200_0000;
    const FREE: u32 = 0x0200_0110;
    const OBJECT_SLOT_10: u32 = 0x0200_0300;
    const OBJECT_SLOT_14: u32 = 0x0200_0304;
    const OBJECT_SLOT_18: u32 = 0x0200_0308;
    const OBJECT_SLOT_1C: u32 = 0x0200_030c;
    const OBJECT_SLOT_20: u32 = 0x0200_0310;
    const OBJECT_SLOT_2C: u32 = 0x0200_0314;
    const OBJECT_SLOT_64: u32 = 0x0200_0318;
    const OBJECT_SLOT_6C: u32 = 0x0200_031c;
    const OBJECT_VTABLE: u32 = 0x0200_0200;
    fn stub(e: &mut Engine, addrs: &[u32]) {
        for &addr in addrs {
            e.register(addr, |_, _| 0u32.into_ret());
        }
    }
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ENTITY_ACTIONS: u32 = 0x208;
    const ENTITY_ACTIONS_SIZE: u32 = 0x20c;
    const ISLAND_DIRTY_INDEX: u32 = 0x22;
    const ISLAND_REGISTER_ACTION: u32 = 0x00d0_7130;
    const WORLD_FIXED_ISLAND: u32 = 0x20;
    fn island_world(e: &mut Engine) -> (u32, u32) {
        let world = e.mem.alloc(0x350);
        let fixed = e.mem.alloc(0x6c);
        e.mem.set_u32(world + WORLD_FIXED_ISLAND, fixed);
        (world, fixed)
    }
    const ENTITY_WORLD: u32 = 0x08;
    fn object(e: &mut Engine, size: u32) -> u32 {
        let block = e.mem.alloc(size);
        e.mem.set_u32(block, OBJECT_VTABLE);
        block
    }
    const ISLAND_ADD_ACTION: u32 = 0x00d0_7470;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn word_array(e: &mut Engine, header: u32, values: &[u32]) {
        let data = e.mem.alloc(values.len() as u32 * 4 + 4);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + i as u32 * 4, *v);
        }
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, values.len() as u32);
        e.mem.set_u32(header + 8, values.len() as u32 | 0x8000_0000);
    }
    const AGENT_APPEND_TRACK: u32 = 0x00cf_f290;
    const ENTITY_SORT_CONSTRAINTS_SLAVES: u32 = 0x00c9_c860;
    const FIRE_INACTIVE_ENTITY_MOVED: u32 = 0x00d0_17b0;
    const FREEZE_MOTION_STATE: u32 = 0x00cf_1d50;
    const LINKED_COLLIDABLE_SORT_ENTRIES: u32 = 0x00d0_8210;
    const SIMULATION_COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE: u32 = 0x00cf_9c60;
    const WORLD_RUN_PENDING_OPERATIONS: u32 = 0x00c9_1120;
    const WORLD_UPDATE_COLLISION_FILTER_ON_ENTITY: u32 = 0x00c9_46e0;
    const SET_TYPE_DOUBLES: [u32; 20] = [
        LINKED_COLLIDABLE_SORT_ENTRIES,
        ENTITY_SORT_CONSTRAINTS_SLAVES,
        ADD_REFERENCE,
        REMOVE_REFERENCE,
        0x00cb_4230,
        WORLD_UPDATE_COLLISION_FILTER_ON_ENTITY,
        0x00cb_5000,
        0x00cb_5dd0,
        0x00cb_4790,
        0x00cb_3ee0,
        0x00cb_4740,
        0x00cb_4640,
        0x00cb_5f50,
        0x00cb_3ca0,
        0x00cb_5570,
        AGENT_APPEND_TRACK,
        FREEZE_MOTION_STATE,
        SIMULATION_COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE,
        FIRE_INACTIVE_ENTITY_MOVED,
        WORLD_RUN_PENDING_OPERATIONS,
    ];
    #[test]
    fn hkp_world_operation_util_remove_attached_agents_connecting_the_entity_and_a_fixed_partner_entity_plus(
    ) {
        Diff::new(entry!(0x00cb_3ee0, object_ops::hkpworldoperationutil::hkp_world_operation_util_remove_attached_agents_connecting_the_entity_and_a_fixed_partner_entity_plus(Ptr, Ptr, Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let router = e.mem.alloc(0x20);
                let allocator = e.mem.alloc(0x10);
                let stack = e.mem.alloc(0x1000);
                e.mem.set_u32(router, stack);
                e.mem.set_u32(router + 0x10, allocator);
                e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
                e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOCATE, 0, 0, FREE]);
                e.register(ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(FREE, |_, _| 0u32.into_ret());
                e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
                e.register(ARRAY_RESERVE_MORE, |e, a| {
                    let (array, element) = (a[1], a[2]);
                    let size = e.mem.u32(array + 4);
                    let capacity = ((e.mem.u32(array + 8) & 0x3fff_ffff) * 2).max(4);
                    let fresh = e.mem.alloc(capacity * element);
                    let old = e.mem.bytes(e.mem.u32(array), size * element);
                    e.mem.write(fresh, &old);
                    e.mem.set_u32(array, fresh);
                    e.mem.set_u32(array + 8, capacity);
                    0u32.into_ret()
                });

                let mut words = vec![0u32; 28];
                words[0x10 / 4] = OBJECT_SLOT_10;
                words[0x14 / 4] = OBJECT_SLOT_14;
                words[0x18 / 4] = OBJECT_SLOT_18;
                words[0x1c / 4] = OBJECT_SLOT_1C;
                words[0x20 / 4] = OBJECT_SLOT_20;
                words[0x2c / 4] = OBJECT_SLOT_2C;
                words[0x64 / 4] = OBJECT_SLOT_64;
                words[0x6c / 4] = OBJECT_SLOT_6C;
                e.put_vtable(OBJECT_VTABLE, &words);
                for slot in [
                    OBJECT_SLOT_10,
                    OBJECT_SLOT_14,
                    OBJECT_SLOT_18,
                    OBJECT_SLOT_1C,
                    OBJECT_SLOT_20,
                    OBJECT_SLOT_2C,
                    OBJECT_SLOT_64,
                    OBJECT_SLOT_6C,
                ] {
                    e.register(slot, |_, _| 0u32.into_ret());
                }
                let _ = router;
                stub(e, &[AGENT_COPY_AND_RELINK_ENTRY, AGENT_DEALLOCATE_ENTRY]);
                let entity = e.mem.alloc(0x220);
                let entity_island = e.mem.alloc(0x6c);
                e.mem.set_u32(entity + ENTITY_ISLAND, entity_island);

                let fixed = e.mem.alloc(0x220);
                e.mem.set_u8(fixed + ENTITY_MOTION_TYPE, 5);
                let dynamic = e.mem.alloc(0x220);
                e.mem.set_u8(dynamic + ENTITY_MOTION_TYPE, 1);
                let partner_island = e.mem.alloc(0x6c);
                e.mem.set_u32(dynamic + ENTITY_ISLAND, partner_island);

                for partner in [fixed, dynamic] {
                    e.mem.set_i8(partner + 0x20, -0x10);
                }
                let entries = e.mem.alloc(12);
                let data = e.mem.alloc(16);
                e.mem.set_u32(data, 0xa1);
                e.mem.set_u32(data + 4, fixed + 0x10);
                e.mem.set_u32(data + 8, 0xa2);
                e.mem.set_u32(data + 12, dynamic + 0x10);
                e.mem.set_u32(entries, data);
                e.mem.set_u32(entries + 4, 2);
                e.register_double(LINKED_COLLIDABLE_ENTRIES, move |_, _| entries.into_ret());
                e.register_double(AGENT_UTIL_GET_ISLAND_FROM_ENTRY, move |_, _| {
                    entity_island.into_ret()
                });
                args![0x7000u32, entity, 0x8000u32, MOTION_FIXED].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn takes_over_the_actions_of_the_fixed_island() {
        Diff::new(entry!(
            0x00cb_4790,
            object_ops::hkpworldoperationutil::takes_over_the_actions_of_the_fixed_island(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let router = e.mem.alloc(0x20);
            let allocator = e.mem.alloc(0x10);
            let stack = e.mem.alloc(0x1000);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOCATE, 0, 0, FREE]);
            e.register(ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |_, _| 0u32.into_ret());
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let (array, element) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = ((e.mem.u32(array + 8) & 0x3fff_ffff) * 2).max(4);
                let fresh = e.mem.alloc(capacity * element);
                let old = e.mem.bytes(e.mem.u32(array), size * element);
                e.mem.write(fresh, &old);
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                0u32.into_ret()
            });

            let mut words = vec![0u32; 28];
            words[0x10 / 4] = OBJECT_SLOT_10;
            words[0x14 / 4] = OBJECT_SLOT_14;
            words[0x18 / 4] = OBJECT_SLOT_18;
            words[0x1c / 4] = OBJECT_SLOT_1C;
            words[0x20 / 4] = OBJECT_SLOT_20;
            words[0x2c / 4] = OBJECT_SLOT_2C;
            words[0x64 / 4] = OBJECT_SLOT_64;
            words[0x6c / 4] = OBJECT_SLOT_6C;
            e.put_vtable(OBJECT_VTABLE, &words);
            for slot in [
                OBJECT_SLOT_10,
                OBJECT_SLOT_14,
                OBJECT_SLOT_18,
                OBJECT_SLOT_1C,
                OBJECT_SLOT_20,
                OBJECT_SLOT_2C,
                OBJECT_SLOT_64,
                OBJECT_SLOT_6C,
            ] {
                e.register(slot, |_, _| 0u32.into_ret());
            }
            let _ = router;
            stub(e, &[ADD_REFERENCE, ISLAND_REGISTER_ACTION]);
            let (world, fixed) = island_world(e);
            e.mem.set_u16(fixed + ISLAND_DIRTY_INDEX, 0xffff);
            let entity = e.mem.alloc(0x220);
            let mine = e.mem.alloc(0x20);
            e.mem.set_u32(mine + 0xc, fixed);
            let other = e.mem.alloc(0x20);
            e.mem.set_u32(other + 0xc, 0x1234);
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, other);
            e.mem.set_u32(data + 4, mine);
            e.mem.set_u32(entity + ENTITY_ACTIONS, data);
            e.mem.set_u16(entity + ENTITY_ACTIONS_SIZE, 2);
            let out = e.mem.alloc(12);
            e.mem.set_u32(out + 8, 0x8000_0000);
            args![world, entity, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn removes_masters_then_slaves_last_first() {
        Diff::new(entry!(
            0x00cb_5000,
            object_ops::hkpworldoperationutil::removes_masters_then_slaves_last_first(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let router = e.mem.alloc(0x20);
            let allocator = e.mem.alloc(0x10);
            let stack = e.mem.alloc(0x1000);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOCATE, 0, 0, FREE]);
            e.register(ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |_, _| 0u32.into_ret());
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let (array, element) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = ((e.mem.u32(array + 8) & 0x3fff_ffff) * 2).max(4);
                let fresh = e.mem.alloc(capacity * element);
                let old = e.mem.bytes(e.mem.u32(array), size * element);
                e.mem.write(fresh, &old);
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                0u32.into_ret()
            });

            let mut words = vec![0u32; 28];
            words[0x10 / 4] = OBJECT_SLOT_10;
            words[0x14 / 4] = OBJECT_SLOT_14;
            words[0x18 / 4] = OBJECT_SLOT_18;
            words[0x1c / 4] = OBJECT_SLOT_1C;
            words[0x20 / 4] = OBJECT_SLOT_20;
            words[0x2c / 4] = OBJECT_SLOT_2C;
            words[0x64 / 4] = OBJECT_SLOT_64;
            words[0x6c / 4] = OBJECT_SLOT_6C;
            e.put_vtable(OBJECT_VTABLE, &words);
            for slot in [
                OBJECT_SLOT_10,
                OBJECT_SLOT_14,
                OBJECT_SLOT_18,
                OBJECT_SLOT_1C,
                OBJECT_SLOT_20,
                OBJECT_SLOT_2C,
                OBJECT_SLOT_64,
                OBJECT_SLOT_6C,
            ] {
                e.register(slot, |_, _| 0u32.into_ret());
            }
            let _ = router;
            stub(e, &[ADD_REFERENCE, 0x00cb_3dd0]);
            let entity = e.mem.alloc(0x220);
            e.mem.set_u32(entity + ENTITY_WORLD, 0x9000);
            let masters = e.mem.alloc(0x60);
            e.mem.set_u32(masters, 0xa0);
            e.mem.set_u32(masters + 0x30, 0xa1);
            e.mem.set_u32(entity + 0xac, masters);
            e.mem.set_u16(entity + 0xb0, 2);
            let slaves = e.mem.alloc(8);
            e.mem.set_u32(slaves, 0xb0);
            e.mem.set_u32(slaves + 4, 0xb1);
            e.mem.set_u32(entity + 0xb4, slaves);
            e.mem.set_u32(entity + 0xb8, 2);
            let out = e.mem.alloc(12);
            e.mem.set_u32(out + 8, 0x8000_0000);
            args![entity, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn moves_actions_that_involve_only_fixed_entities() {
        Diff::new(entry!(
            0x00cb_5dd0,
            object_ops::hkpworldoperationutil::moves_actions_that_involve_only_fixed_entities(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let router = e.mem.alloc(0x20);
            let allocator = e.mem.alloc(0x10);
            let stack = e.mem.alloc(0x1000);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOCATE, 0, 0, FREE]);
            e.register(ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |_, _| 0u32.into_ret());
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let (array, element) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = ((e.mem.u32(array + 8) & 0x3fff_ffff) * 2).max(4);
                let fresh = e.mem.alloc(capacity * element);
                let old = e.mem.bytes(e.mem.u32(array), size * element);
                e.mem.write(fresh, &old);
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                0u32.into_ret()
            });

            let mut words = vec![0u32; 28];
            words[0x10 / 4] = OBJECT_SLOT_10;
            words[0x14 / 4] = OBJECT_SLOT_14;
            words[0x18 / 4] = OBJECT_SLOT_18;
            words[0x1c / 4] = OBJECT_SLOT_1C;
            words[0x20 / 4] = OBJECT_SLOT_20;
            words[0x2c / 4] = OBJECT_SLOT_2C;
            words[0x64 / 4] = OBJECT_SLOT_64;
            words[0x6c / 4] = OBJECT_SLOT_6C;
            e.put_vtable(OBJECT_VTABLE, &words);
            for slot in [
                OBJECT_SLOT_10,
                OBJECT_SLOT_14,
                OBJECT_SLOT_18,
                OBJECT_SLOT_1C,
                OBJECT_SLOT_20,
                OBJECT_SLOT_2C,
                OBJECT_SLOT_64,
                OBJECT_SLOT_6C,
            ] {
                e.register(slot, |_, _| 0u32.into_ret());
            }
            let _ = router;
            stub(e, &[ADD_REFERENCE, ISLAND_REGISTER_ACTION]);
            let world = e.mem.alloc(0x350);
            let island = e.mem.alloc(0x6c);
            e.mem.set_u16(island + ISLAND_DIRTY_INDEX, 0xffff);
            let entity = e.mem.alloc(0x220);
            e.mem.set_u32(entity + ENTITY_ISLAND, island);
            let fixed = e.mem.alloc(0x220);
            e.mem.set_u8(fixed + ENTITY_MOTION_TYPE, 5);
            let stranger = e.mem.alloc(0x220);
            e.mem.set_u8(stranger + ENTITY_MOTION_TYPE, 1);

            let actions = e.mem.alloc(8);
            let action_a = object(e, 0x20);
            let action_b = e.mem.alloc(0x20);
            e.mem.set_u32(action_b, OBJECT_VTABLE);
            e.mem.set_u32(actions, action_a);
            e.mem.set_u32(actions + 4, action_b);
            e.mem.set_u32(entity + ENTITY_ACTIONS, actions);
            e.mem.set_u16(entity + ENTITY_ACTIONS_SIZE, 2);
            e.register_double(OBJECT_SLOT_10, move |e, a| {
                let (list, this) = (a[1], a[0]);
                let data = e.mem.u32(list);
                let members: Vec<u32> = if this == action_a {
                    vec![fixed, entity]
                } else {
                    vec![stranger]
                };
                for (i, m) in members.iter().enumerate() {
                    e.mem.set_u32(data + i as u32 * 4, *m);
                }
                e.mem.set_u32(list + 4, members.len() as u32);
                0u32.into_ret()
            });
            let out = e.mem.alloc(12);
            e.mem.set_u32(out + 8, 0x8000_0000);

            let _frame = e.next_stack_local(0x60);
            args![world, entity, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_operation_util_add_actions_to_entitys_island() {
        Diff::new(entry!(0x00cb_5f50, object_ops::hkpworldoperationutil::hkp_world_operation_util_add_actions_to_entitys_island(Ptr, Ptr, Ptr)))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let router = e.mem.alloc(0x20);
                let allocator = e.mem.alloc(0x10);
                let stack = e.mem.alloc(0x1000);
                e.mem.set_u32(router, stack);
                e.mem.set_u32(router + 0x10, allocator);
                e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
                e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOCATE, 0, 0, FREE]);
                e.register(ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(FREE, |_, _| 0u32.into_ret());
                e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
                e.register(ARRAY_RESERVE_MORE, |e, a| {
                    let (array, element) = (a[1], a[2]);
                    let size = e.mem.u32(array + 4);
                    let capacity = ((e.mem.u32(array + 8) & 0x3fff_ffff) * 2).max(4);
                    let fresh = e.mem.alloc(capacity * element);
                    let old = e.mem.bytes(e.mem.u32(array), size * element);
                    e.mem.write(fresh, &old);
                    e.mem.set_u32(array, fresh);
                    e.mem.set_u32(array + 8, capacity);
                    0u32.into_ret()
                });

                let mut words = vec![0u32; 28];
                words[0x10 / 4] = OBJECT_SLOT_10;
                words[0x14 / 4] = OBJECT_SLOT_14;
                words[0x18 / 4] = OBJECT_SLOT_18;
                words[0x1c / 4] = OBJECT_SLOT_1C;
                words[0x20 / 4] = OBJECT_SLOT_20;
                words[0x2c / 4] = OBJECT_SLOT_2C;
                words[0x64 / 4] = OBJECT_SLOT_64;
                words[0x6c / 4] = OBJECT_SLOT_6C;
                e.put_vtable(OBJECT_VTABLE, &words);
                for slot in [
                    OBJECT_SLOT_10,
                    OBJECT_SLOT_14,
                    OBJECT_SLOT_18,
                    OBJECT_SLOT_1C,
                    OBJECT_SLOT_20,
                    OBJECT_SLOT_2C,
                    OBJECT_SLOT_64,
                    OBJECT_SLOT_6C,
                ] {
                    e.register(slot, |_, _| 0u32.into_ret());
                }
                let _ = router;
                stub(e, &[ISLAND_ADD_ACTION, REMOVE_REFERENCE, 0x00cb_5570]);
                let (world, _fixed) = island_world(e);
                let island = e.mem.alloc(0x6c);
                let entity = e.mem.alloc(0x220);
                e.mem.set_u32(entity + ENTITY_ISLAND, island);
                e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 1);
                let other = e.mem.alloc(0x220);
                e.mem.set_u32(other + ENTITY_WORLD, world);
                e.mem.set_u32(other + ENTITY_ISLAND, 0x5555);
                e.mem.set_u8(other + ENTITY_MOTION_TYPE, 1);
                let action = object(e, 0x20);
                e.register_double(OBJECT_SLOT_10, move |e, a| {
                    let data = e.mem.u32(a[1]);
                    e.mem.set_u32(data, entity);
                    e.mem.set_u32(data + 4, other);
                    e.mem.set_u32(a[1] + 4, 2);
                    0u32.into_ret()
                });
                let actions = e.mem.alloc(12);
                word_array(e, actions, &[action]);

                let _frame = e.next_stack_local(0x5c);
                args![world, entity, actions].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_world_operation_util_set_rigid_body_motion_type() {
        Diff::new(entry!(
            0x00cb_6f70,
            object_ops::hkpworldoperationutil::hkp_world_operation_util_set_rigid_body_motion_type(
                Ptr, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let router = e.mem.alloc(0x20);
            let allocator = e.mem.alloc(0x10);
            let stack = e.mem.alloc(0x1000);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOCATE, 0, 0, FREE]);
            e.register(ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |_, _| 0u32.into_ret());
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let (array, element) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = ((e.mem.u32(array + 8) & 0x3fff_ffff) * 2).max(4);
                let fresh = e.mem.alloc(capacity * element);
                let old = e.mem.bytes(e.mem.u32(array), size * element);
                e.mem.write(fresh, &old);
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                0u32.into_ret()
            });

            let mut words = vec![0u32; 28];
            words[0x10 / 4] = OBJECT_SLOT_10;
            words[0x14 / 4] = OBJECT_SLOT_14;
            words[0x18 / 4] = OBJECT_SLOT_18;
            words[0x1c / 4] = OBJECT_SLOT_1C;
            words[0x20 / 4] = OBJECT_SLOT_20;
            words[0x2c / 4] = OBJECT_SLOT_2C;
            words[0x64 / 4] = OBJECT_SLOT_64;
            words[0x6c / 4] = OBJECT_SLOT_6C;
            e.put_vtable(OBJECT_VTABLE, &words);
            for slot in [
                OBJECT_SLOT_10,
                OBJECT_SLOT_14,
                OBJECT_SLOT_18,
                OBJECT_SLOT_1C,
                OBJECT_SLOT_20,
                OBJECT_SLOT_2C,
                OBJECT_SLOT_64,
                OBJECT_SLOT_6C,
            ] {
                e.register(slot, |_, _| 0u32.into_ret());
            }
            let _ = router;
            stub(e, &SET_TYPE_DOUBLES);
            let entity = e.mem.alloc(0x220);
            e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 1);
            args![entity, 1u32, 0u32, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkspcollisionobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops::layouts::BhkSPCollisionObject;
    use engine_typed::havok::{object_ops, HAVOK};
    const COLLISION_OBJECT_LINK_OBJECT: u32 = 0x00c8_7f80;
    const COLLISION_OBJECT_LOAD_BINARY: u32 = 0x00c8_7f60;
    const COLLISION_OBJECT_SAVE_BINARY: u32 = 0x00c6_5820;
    const COLLISION_OBJECT_IS_EQUAL: u32 = 0x00c8_7fb0;
    const BASE_CONSTRUCT: u32 = 0x00c6_b910;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const COPY_MEMBERS: u32 = 0x00c6_57f0;
    const SCOPE_WORD: u32 = 0x2b4;
    const SHAPE_PHANTOM_GET_TRANSFORM: u32 = 0x00c9_ec60;
    const SET_TRANSFORM_SLOT: u32 = 0x7000_00b8;
    fn object(e: &mut Engine, scene: u32, world: u32) -> u32 {
        let mut slots = vec![0u32; 0x30];
        slots[0xb8 / 4] = SET_TRANSFORM_SLOT;
        e.put_vtable(OBJECT_TABLE, &slots);
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this, OBJECT_TABLE);
        e.mem.set_u32(this + 8, scene);
        e.mem.set_u32(this + 0x10, world);
        this
    }
    const OBJECT_TABLE: u32 = 0x7001_1000;
    const LOCK: u32 = 0x0126_7b80;
    const LOCK_ACQUIRE: u32 = 0x0040_fbf0;
    const REFRESH_WORLD_TRANSFORM: u32 = 0x00a6_8bf0;
    const SHAPE_PHANTOM_SET_TRANSFORM: u32 = 0x0056_df20;
    const CLASS_RTTI: u32 = 0x0126_83d0;
    const GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const P_COLLISION_OBJECT_ADD_VIEWER_STRINGS: u32 = 0x00c8_82c0;
    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
    #[test]
    fn bhk_sp_collision_object_load_binary() {
        Diff::new(entry!(
            0x00cb_75f0,
            object_ops::bhkspcollisionobject::bhk_sp_collision_object_load_binary(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(COLLISION_OBJECT_LOAD_BINARY, |_, _| Ret::default());
            e.register(COLLISION_OBJECT_LINK_OBJECT, |_, _| Ret::default());
            e.register(COLLISION_OBJECT_SAVE_BINARY, |_, _| Ret::default());
            args![0x10u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_sp_collision_object_is_equal() {
        Diff::new(entry!(0x00cb_7630, object_ops::bhkspcollisionobject::bhk_sp_collision_object_is_equal(Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(COLLISION_OBJECT_IS_EQUAL, |_, a| (a[1] + 0x100).into_ret());
                args![0x10u32, 0x21u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn constructs_the_object_and_stores_the_vtable() {
        Diff::new(entry!(0x00cb_7640, object_ops::bhkspcollisionobject::constructs_the_object_and_stores_the_vtable() -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(HEAP_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
                e.register(BASE_CONSTRUCT, |_, _| Ret::default());
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_sp_collision_object_create_clone() {
        Diff::new(entry!(0x00cb_76a0, object_ops::bhkspcollisionobject::bhk_sp_collision_object_create_clone(Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(HEAP_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
                e.register(BASE_CONSTRUCT, |_, _| Ret::default());
                e.register(COPY_MEMBERS, |_, _| Ret::default());
                let this = e.mem.alloc(0x14);
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                args![this, 0x9999u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_sp_collision_object_hk_to_ni_transform() {
        Diff::new(entry!(
            0x00cb_7750,
            object_ops::bhkspcollisionobject::bhk_sp_collision_object_hk_to_ni_transform(
                Ptr<BhkSPCollisionObject>,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(SHAPE_PHANTOM_GET_TRANSFORM, |_, _| Ret::default());
            e.register(SET_TRANSFORM_SLOT, |_, _| Ret::default());
            let world = e.mem.alloc(0x20);
            let without_world = object(e, 0, 0);
            let _without_havok = object(e, 0, world);
            args![without_world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_sp_collision_object_ni_to_hk_transform() {
        Diff::new(entry!(
            0x00cb_7790,
            object_ops::bhkspcollisionobject::bhk_sp_collision_object_ni_to_hk_transform(
                Ptr<BhkSPCollisionObject>,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(REFRESH_WORLD_TRANSFORM, |_, _| Ret::default());
            e.register(LOCK_ACQUIRE, |e, _| {
                e.mem.set_u32(LOCK, 0x1234);
                e.mem.set_u32(LOCK + 4, 2);
                Ret::default()
            });
            e.register(SHAPE_PHANTOM_SET_TRANSFORM, |_, _| Ret::default());
            let scene = e.mem.alloc(0x100);
            let world = e.mem.alloc(0x20);
            e.mem.set_u32(world + 8, 0x4000);
            let this = object(e, scene, world);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_sp_collision_object_add_viewer_strings() {
        Diff::new(entry!(
            0x00cb_7800,
            object_ops::bhkspcollisionobject::bhk_sp_collision_object_add_viewer_strings(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_82c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(P_COLLISION_OBJECT_ADD_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(GET_VIEWER_STRING, |_, _| 0x1111u32.into_ret());
            e.register(STRING_ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                Ret::default()
            });
            e.mem.set_u32(CLASS_RTTI, 0x4242);
            let this = e.mem.alloc(0x14);
            let array = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x40);
            e.mem.set_u32(array + 4, base);
            e.mem.set_u16(array + 8, 0);
            e.mem.set_u16(array + 0xe, 4);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkmultisphereshape {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const HK_MULTI_SPHERE_CONSTRUCT: u32 = 0x00d2_a760;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    pub(crate) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const POOL_FREE: u32 = 0x00aa_4060;
    #[test]
    fn bhk_multi_sphere_shape_init() {
        Diff::new(entry!(
            0x00cb_7b80,
            object_ops::bhkmultisphereshape::bhk_multi_sphere_shape_init(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);

            let log: Calls = Rc::default();
            record(e, HK_MULTI_SPHERE_CONSTRUCT, 0x8800, &log);
            record(e, REMOVE_REFERENCE, 0, &log);
            record(e, 0x0900_0070, 0, &log);
            record(e, 0x0900_0074, 0, &log);
            let this = vobject(e, 0x14, &[(0x8c, 0x0900_0070), (0xbc, 0x0900_0074)]);
            let info = e.mem.alloc(0x20);
            e.mem.set_u32(info + 4, 0x6000);
            e.mem.set_u32(info + 8, 5);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_multi_sphere_shape_kill_cinfo() {
        Diff::new(entry!(
            0x00cb_8330,
            object_ops::bhkmultisphereshape::bhk_multi_sphere_shape_kill_cinfo(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            let log: Calls = Rc::default();
            record(e, FREE_TARGET, 0, &log);
            record(e, POOL_FREE, 0, &log);
            let this = e.mem.alloc(0x14);
            let info = e.mem.alloc(0x10);
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(info + 4, data);
            e.mem.set_u32(info + 8, 2);
            e.mem.set_u32(info + 0xc, 4);
            e.mem.set_u32(this + 0xc, info);
            args![this, 0x0100u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkforcecontroller {
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const BASE_DESTRUCT: u32 = 0x00a6_d290;
    const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
    const BASE_CONSTRUCT: u32 = 0x00a6_d220;
    const BASE_COPY_MEMBERS: u32 = 0x00a6_cfe0;
    const DEFAULT_VECTOR: u32 = 0x0126_7e30;
    pub(crate) fn allocator_doubles(e: &mut Engine) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(vtable + 4, 0x0900_0f04);
        e.mem.set_u32(vtable + 8, 0x0900_0f08);
        e.map(ROUTER_CELL, 4);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register(MEMORY_ROUTER, |e, _| Ret {
            eax: e.mem.u32(ROUTER_CELL),
            ..Ret::default()
        });
        e.register(0x0900_0f04, |e, a| Ret {
            eax: e.mem.alloc(a[1] + 8),
            ..Ret::default()
        });
        e.register(0x0900_0f08, |_, _| Ret::default());
        e.register(HEAP_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
        e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1] + 0x20) + 3,
            ..Ret::default()
        });
        e.register(CLONE_LOCK, |_, _| Ret::default());
        e.register(CLONE_UNLOCK, |_, _| Ret::default());
    }
    const ROUTER_CELL: u32 = 0x0900_0f00;
    #[test]
    fn bhk_force_controller_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cb_9260, object_ops::bhkforcecontroller::bhk_force_controller_scalar_deleting_destructor(Ptr, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(BASE_DESTRUCT, |_, _| Ret::default());
                e.register(MEMORY_MANAGER_FREE, |_, _| Ret::default());
                let block = e.mem.alloc(0x90);
                let this = block + 6;
                e.mem.set_u8(this - 1, 6);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_force_controller_create_clone() {
        Diff::new(entry!(0x00cb_96c0, object_ops::bhkforcecontroller::bhk_force_controller_create_clone(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                allocator_doubles(e);
                e.register(BASE_CONSTRUCT, |_, _| Ret::default());
                e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
                e.map(DEFAULT_VECTOR, 0x10);
                let this = e.mem.alloc(0x70);
                for lane in 0..4 {
                    e.mem.set_f32(this + 0x40 + 4 * lane, 1.0 + lane as f32);
                }
                e.mem.set_u32(this + 0x50, 0x7f80_0001);
                args![this, 0x77u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_21_the_second_routine_stores_the_vtable_and_continues {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const BASE_DESTRUCT: u32 = 0x0062_d4b0;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    #[test]
    fn the_second_routine_stores_the_vtable_and_continues() {
        Diff::new(entry!(0x00cb_9900, object_ops::support_21_the_second_routine_stores_the_vtable_and_continues::the_second_routine_stores_the_vtable_and_continues(u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(BASE_DESTRUCT, nothing);
                let this = e.mem.alloc(0x10);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkragdolltemplate {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const EXTRA_DATA_COPY_MEMBERS: u32 = 0x00a7_b330;
    const EXTRA_DATA_IS_EQUAL: u32 = 0x00a7_b3d0;
    const MEMMOVE: u32 = 0x00ec_7230;
    const EXTRA_DATA_REGISTER_STREAMABLES: u32 = 0x00a7_b290;
    const ITEM_REGISTER: u32 = 0x7fff_0054;
    fn object_with(e: &mut Engine, table: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }
    fn vtable_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        table
    }
    const OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
    const STREAM_SAVE_FIXED_STRING: u32 = 0x00a6_41f0;
    const CINFO_SAVE: u32 = 0x7fff_0010;
    fn stream(e: &mut Engine) -> Stream {
        let file = e.mem.alloc(0x200);
        e.mem.set_u32(file + 8, FILE_READ);
        e.mem.set_u32(file + 0xc, FILE_WRITE);
        let table = vtable_with(e, &[(0x30, LINK_ID_WRITE)]);
        let stream = e.mem.alloc(0x260);
        e.mem.set_u32(stream, table);
        e.mem.set_u32(stream + 0x24c, file);
        e.mem.set_u32(stream + 0x250, file);
        e.register(FILE_READ, file_read);
        e.register(FILE_WRITE, file_write);
        e.register(LINK_ID_WRITE, |_, _| Ret::default());
        Stream { stream, file }
    }
    const FILE_READ: u32 = 0x7fff_0100;
    const FILE_WRITE: u32 = 0x7fff_0104;
    const LINK_ID_WRITE: u32 = 0x7fff_0030;
    struct Stream {
        stream: u32,
        file: u32,
    }
    fn file_read(e: &mut Engine, a: &[u32]) -> Ret {
        let position = e.mem.u32(a[0] + 4);
        let data = e.mem.bytes(a[0] + FILE_DATA + position, a[2]);
        e.mem.write(a[1], &data);
        a[2].into_ret()
    }
    fn file_write(e: &mut Engine, a: &[u32]) -> Ret {
        let position = e.mem.u32(a[0] + 4);
        let data = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0] + FILE_DATA + position, &data);
        a[2].into_ret()
    }
    const FILE_DATA: u32 = 0x40;
    const EXTRA_DATA_LINK_OBJECT: u32 = 0x00a7_b3b0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const STREAM_GET_LINK_OBJECT: u32 = 0x00a6_3430;
    const DELETE: u32 = 0x7fff_0004;
    fn counted_object(e: &mut Engine, count: u32) -> u32 {
        let table = vtable_with(e, &[(4, DELETE)]);
        let object = object_with(e, table);
        e.mem.set_u32(object + 4, count);
        object
    }
    fn interlocked(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            value.into_ret()
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            value.into_ret()
        });
    }
    const EXTRA_DATA_SAVE_BINARY: u32 = 0x00a7_b2c0;
    const ARRAY_REALLOCATE: u32 = 0x00cb_9ce0;
    const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
    const STREAM_LOAD_FIXED_STRING: u32 = 0x00a6_4df0;
    const VTABLE_BALL_AND_SOCKET_CINFO: u32 = 0x010c_8cc8;
    const VTABLE_CINFO_ARRAY: u32 = 0x010c_8d00;
    const VTABLE_HINGE_CINFO: u32 = 0x0108_ff98;
    const VTABLE_LIMITED_HINGE_CINFO: u32 = 0x010c_5dc0;
    const VTABLE_MALLEABLE_CINFO: u32 = 0x010c_8288;
    const VTABLE_RAGDOLL_CINFO: u32 = 0x010c_8ce4;
    const VTABLE_TYPE_ARRAY: u32 = 0x010c_8d14;
    fn empty_template_data(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + 0xc, VTABLE_CINFO_ARRAY);
        e.mem.set_u32(this + 0x1c, VTABLE_TYPE_ARRAY);
        this
    }
    fn load_doubles(e: &mut Engine) {
        e.register(OBJECT_LOAD_BINARY, |_, _| Ret::default());
        e.register(STREAM_LOAD_FIXED_STRING, |_, _| Ret::default());
        e.register(CINFO_LOAD, |_, _| Ret::default());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(ARRAY_REALLOCATE, |e, a| {
            let buffer = e.mem.alloc(4 * a[1]);
            e.mem.set_u32(a[0] + 4, buffer);
            Ret::default()
        });
        e.register(ALLOC, |e, a| e.mem.alloc(4 * a[1]).into_ret());
        e.register(FREE, |_, _| Ret::default());
        for vtable in [
            VTABLE_BALL_AND_SOCKET_CINFO,
            VTABLE_HINGE_CINFO,
            VTABLE_LIMITED_HINGE_CINFO,
            VTABLE_RAGDOLL_CINFO,
            VTABLE_MALLEABLE_CINFO,
        ] {
            e.mem.set_u32(vtable + 8, CINFO_LOAD);
        }
        for vtable in [VTABLE_CINFO_ARRAY, VTABLE_TYPE_ARRAY] {
            e.mem.set_u32(vtable + 4, ALLOC);
            e.mem.set_u32(vtable + 8, FREE);
        }
    }
    fn put_words(e: &mut Engine, s: &Stream, words: &[u32]) {
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(s.file + FILE_DATA + 4 * index as u32, *word);
        }
    }
    const ALLOC: u32 = 0x7fff_000c;
    const CINFO_LOAD: u32 = 0x7fff_0014;
    const FREE: u32 = 0x7fff_0008;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    #[test]
    fn bhk_ragdoll_template_copy_members() {
        Diff::new(entry!(
            0x00cb_9910,
            object_ops::bhkragdolltemplate::bhk_ragdoll_template_copy_members(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(EXTRA_DATA_COPY_MEMBERS, |_, _| Ret::default());
            args![0x5000u32, 0x6000u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn passes_the_extra_data_comparison_through() {
        Diff::new(entry!(0x00cb_9920, object_ops::bhkragdolltemplate::passes_the_extra_data_comparison_through(Ptr, Ptr) -> u8))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(EXTRA_DATA_IS_EQUAL, |_, a| a[1].into_ret());
                args![0x5000u32, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn moves_items_forwards_or_backwards_one_by_one() {
        Diff::new(entry!(
            0x00cb_9930,
            object_ops::bhkragdolltemplate::moves_items_forwards_or_backwards_one_by_one(
                Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(MEMMOVE, |_, _| Ret::default());
            args![0u32, 0x1000u32, 0x2000u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructs_a_ball_and_socket_cinfo_holder() {
        Diff::new(entry!(0x00cb_9c30, object_ops::bhkragdolltemplate::constructs_a_ball_and_socket_cinfo_holder(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let this = e.mem.alloc(0x20);
                for offset in [4, 0xc, 0x10] {
                    e.mem.set_u32(this + offset, 0xdead);
                }
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn constructs_a_ragdoll_cinfo_holder() {
        Diff::new(entry!(0x00cb_9c50, object_ops::bhkragdolltemplate::constructs_a_ragdoll_cinfo_holder(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let this = e.mem.alloc(0x20);
                for offset in [4, 0xc, 0x10] {
                    e.mem.set_u32(this + offset, 0xdead);
                }
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_ragdoll_template_register_streamables() {
        Diff::new(entry!(0x00cb_9c70, object_ops::bhkragdolltemplate::bhk_ragdoll_template_register_streamables(Ptr, Ptr) -> u8))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(EXTRA_DATA_REGISTER_STREAMABLES, |_, a| a[1].into_ret());
                e.register(ITEM_REGISTER, |_, _| Ret::default());
                let table = vtable_with(e, &[(0x54, ITEM_REGISTER)]);
                let first = object_with(e, table);
                let second = object_with(e, table);
                let buffer = e.mem.alloc(8);
                e.mem.set_u32(buffer, first);
                e.mem.set_u32(buffer + 4, second);
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x10, buffer);
                e.mem.set_u32(this + 0x14, 2);
                args![this, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_ragdoll_template_data_save_binary() {
        Diff::new(entry!(
            0x00cb_9d80,
            object_ops::bhkragdolltemplate::bhk_ragdoll_template_data_save_binary(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(OBJECT_SAVE_BINARY, |_, _| Ret::default());
            e.register(STREAM_SAVE_FIXED_STRING, |_, _| Ret::default());
            e.register(CINFO_SAVE, |_, _| Ret::default());
            let s = stream(e);
            let table = vtable_with(e, &[(0xc, CINFO_SAVE)]);
            let first = object_with(e, table);
            let second = object_with(e, table);
            let cinfos = e.mem.alloc(8);
            e.mem.set_u32(cinfos, first);
            e.mem.set_u32(cinfos + 4, second);
            let types = e.mem.alloc(8);
            e.mem.set_u32(types, 7);
            e.mem.set_u32(types + 4, 13);
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this + 0x10, cinfos);
            e.mem.set_u32(this + 0x14, 2);
            e.mem.set_u32(this + 0x20, types);
            for (index, word) in [10u32, 11, 12, 13, 14].into_iter().enumerate() {
                e.mem.set_u32(this + 0x2c + 4 * index as u32, word);
            }
            args![this, s.stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_template_link_object() {
        Diff::new(entry!(
            0x00cb_9ee0,
            object_ops::bhkragdolltemplate::bhk_ragdoll_template_link_object(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            interlocked(e);
            e.register(EXTRA_DATA_LINK_OBJECT, |_, _| Ret::default());
            e.register(DELETE, |_, _| Ret::default());
            let replaced = counted_object(e, 1);
            let kept = counted_object(e, 1);
            let fresh = counted_object(e, 0);
            let buffer = e.mem.alloc(8);
            e.mem.set_u32(buffer, replaced);
            e.mem.set_u32(buffer + 4, kept);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, buffer);
            e.mem.set_u32(this + 0x14, 2);
            let mut answers = vec![fresh, kept].into_iter();
            e.register_double(STREAM_GET_LINK_OBJECT, move |_, _| {
                answers.next().unwrap().into_ret()
            });
            args![this, 0x9000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_template_save_binary() {
        Diff::new(entry!(
            0x00cb_9f60,
            object_ops::bhkragdolltemplate::bhk_ragdoll_template_save_binary(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(EXTRA_DATA_SAVE_BINARY, |_, _| Ret::default());
            let s = stream(e);
            let buffer = e.mem.alloc(8);
            e.mem.set_u32(buffer, 0x1111);
            e.mem.set_u32(buffer + 4, 0x2222);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, buffer);
            e.mem.set_u32(this + 0x14, 2);
            args![this, s.stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_template_data_load_binary() {
        Diff::new(entry!(
            0x00cb_a340,
            object_ops::bhkragdolltemplate::bhk_ragdoll_template_data_load_binary(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            load_doubles(e);
            let this = empty_template_data(e);
            let s = stream(e);
            put_words(e, &s, &[1, 2, 3, 4, 5, 5, 0, 1, 2, 7, 13]);
            args![this, s.stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_the_resize_thunk_multiplies_the_count_by_four {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const MEMORY_MANAGER_RESIZE: u32 = 0x00aa_4150;
    #[test]
    fn the_resize_thunk_multiplies_the_count_by_four() {
        Diff::new(entry!(0x00cb_9cc0, object_ops::support_21_the_resize_thunk_multiplies_the_count_by_four::the_resize_thunk_multiplies_the_count_by_four(u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register_double(MEMORY_MANAGER_RESIZE, |_, _| Ret {
                    eax: 0x1234,
                    ..Ret::default()
                });
                args![0x77u32, 0x500u32, 6u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkbasesystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;

    #[test]
    fn the_dummy_singleton_is_an_eight_byte_object_with_its_table() {
        Diff::new(entry!(0x00cb_b9c0, object_ops::hkbasesystem::the_dummy_singleton_is_an_eight_byte_object_with_its_table() -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block: u32 = 0x7800;
                let size: u32 = 8;

                e.map(0x0000_7000, 0x1000);
                e.mem.set_u32(0x7010, 0x7100);
                e.mem.set_u32(0x7100, 0x7200);
                e.mem.set_u32(0x7204, 0x00ab_0004);
                e.register(0x00c8_5750, |_, _| 0x7000u32.into_ret());
                e.register_double(0x00ab_0004, move |_, a| {
                    assert_eq!(a, [0x7100, size]);
                    block.into_ret()
                });

                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkliquidaction {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use engine_typed::havok::object_ops::layouts::BhkLiquidAction;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ACTION_RTTI: u32 = 0x0126_8420;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const UNARY_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    #[test]
    fn bhk_liquid_action_get_viewer_strings() {
        Diff::new(entry!(
            0x00cb_d650,
            object_ops::bhkliquidaction::bhk_liquid_action_get_viewer_strings(
                Ptr<BhkLiquidAction>,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0126_8000, 0x1000);
            e.set_global(ACTION_RTTI, 0x1234u32);
            let log: Calls = Rc::default();
            record(e, UNARY_GET_VIEWER_STRINGS, 0, &log);
            record(e, NI_GET_VIEWER_STRING, 0x3000, &log);
            record(e, 0x0096_ae90, 0, &log);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 4);
            args![0x5000u32, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmemoryallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const MEM_COPY: u32 = 0x00d2_caa0;
    const ALLOC: u32 = 0x0900_4001;
    const BUF_ALLOC: u32 = 0x0900_4003;
    const BUF_FREE: u32 = 0x0900_4004;
    const CAN_ALLOC_TOTAL: u32 = 0x0900_4005;
    const FREE: u32 = 0x0900_4002;
    const VTABLE: u32 = 0x0128_3000;
    #[test]
    fn hk_memory_allocator_buf_alloc() {
        Diff::new(entry!(0x00cb_f1b0, object_ops::hkmemoryallocator::hk_memory_allocator_buf_alloc(Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0127_0000, 0x1000);
                e.put_vtable(
                    VTABLE,
                    &[
                        0,
                        ALLOC,
                        FREE,
                        BUF_ALLOC,
                        BUF_FREE,
                        0,
                        0,
                        0,
                        0,
                        CAN_ALLOC_TOTAL,
                    ],
                );
                e.register(ALLOC, |e, _| {
                    let next = e.mem.u32(0x0127_0000) + 0x1000;
                    e.mem.set_u32(0x0127_0000, next);
                    next.into_ret()
                });
                e.register(FREE, |_, _| Ret::default());
                e.register(BUF_ALLOC, |e, a| {
                    let bytes = e.mem.u32(a[1]);
                    e.mem.set_u32(a[1], bytes + 8);
                    0x7000u32.into_ret()
                });
                e.register(BUF_FREE, |_, _| Ret::default());
                e.register(CAN_ALLOC_TOTAL, |_, a| (a[1] + 1).into_ret());
                e.register(MEM_COPY, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                let object = e.mem.alloc(8);
                e.mem.set_u32(object, VTABLE);

                let cell = e.mem.alloc(4);
                e.mem.set_u32(cell, 0x123);
                args![object, cell].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_memory_allocator_buf_free() {
        Diff::new(entry!(
            0x00cb_f1d0,
            object_ops::hkmemoryallocator::hk_memory_allocator_buf_free(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0,
                    ALLOC,
                    FREE,
                    BUF_ALLOC,
                    BUF_FREE,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOC_TOTAL,
                ],
            );
            e.register(ALLOC, |e, _| {
                let next = e.mem.u32(0x0127_0000) + 0x1000;
                e.mem.set_u32(0x0127_0000, next);
                next.into_ret()
            });
            e.register(FREE, |_, _| Ret::default());
            e.register(BUF_ALLOC, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.set_u32(a[1], bytes + 8);
                0x7000u32.into_ret()
            });
            e.register(BUF_FREE, |_, _| Ret::default());
            e.register(CAN_ALLOC_TOTAL, |_, a| (a[1] + 1).into_ret());
            e.register(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, VTABLE);

            args![object, 0x5000u32, 0x40u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_memory_allocator_block_alloc_batch() {
        Diff::new(entry!(
            0x00cb_f1e0,
            object_ops::hkmemoryallocator::hk_memory_allocator_block_alloc_batch(
                Ptr, Ptr, i32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0,
                    ALLOC,
                    FREE,
                    BUF_ALLOC,
                    BUF_FREE,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOC_TOTAL,
                ],
            );
            e.register(ALLOC, |e, _| {
                let next = e.mem.u32(0x0127_0000) + 0x1000;
                e.mem.set_u32(0x0127_0000, next);
                next.into_ret()
            });
            e.register(FREE, |_, _| Ret::default());
            e.register(BUF_ALLOC, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.set_u32(a[1], bytes + 8);
                0x7000u32.into_ret()
            });
            e.register(BUF_FREE, |_, _| Ret::default());
            e.register(CAN_ALLOC_TOTAL, |_, a| (a[1] + 1).into_ret());
            e.register(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, VTABLE);

            let blocks = e.mem.alloc(16);
            args![object, blocks, 3u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_memory_allocator_block_free_batch() {
        Diff::new(entry!(
            0x00cb_f220,
            object_ops::hkmemoryallocator::hk_memory_allocator_block_free_batch(Ptr, Ptr, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0,
                    ALLOC,
                    FREE,
                    BUF_ALLOC,
                    BUF_FREE,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOC_TOTAL,
                ],
            );
            e.register(ALLOC, |e, _| {
                let next = e.mem.u32(0x0127_0000) + 0x1000;
                e.mem.set_u32(0x0127_0000, next);
                next.into_ret()
            });
            e.register(FREE, |_, _| Ret::default());
            e.register(BUF_ALLOC, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.set_u32(a[1], bytes + 8);
                0x7000u32.into_ret()
            });
            e.register(BUF_FREE, |_, _| Ret::default());
            e.register(CAN_ALLOC_TOTAL, |_, a| (a[1] + 1).into_ret());
            e.register(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, VTABLE);

            let blocks = e.mem.alloc(16);
            for (i, block) in [0x1000u32, 0, 0x3000].into_iter().enumerate() {
                e.mem.set_u32(blocks + 4 * i as u32, block);
            }
            args![object, blocks, 3u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_memory_allocator_can_alloc_single_block() {
        Diff::new(entry!(0x00cb_f260, object_ops::hkmemoryallocator::hk_memory_allocator_can_alloc_single_block(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0127_0000, 0x1000);
                e.put_vtable(
                    VTABLE,
                    &[
                        0,
                        ALLOC,
                        FREE,
                        BUF_ALLOC,
                        BUF_FREE,
                        0,
                        0,
                        0,
                        0,
                        CAN_ALLOC_TOTAL,
                    ],
                );
                e.register(ALLOC, |e, _| {
                    let next = e.mem.u32(0x0127_0000) + 0x1000;
                    e.mem.set_u32(0x0127_0000, next);
                    next.into_ret()
                });
                e.register(FREE, |_, _| Ret::default());
                e.register(BUF_ALLOC, |e, a| {
                    let bytes = e.mem.u32(a[1]);
                    e.mem.set_u32(a[1], bytes + 8);
                    0x7000u32.into_ret()
                });
                e.register(BUF_FREE, |_, _| Ret::default());
                e.register(CAN_ALLOC_TOTAL, |_, a| (a[1] + 1).into_ret());
                e.register(MEM_COPY, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                let object = e.mem.alloc(8);
                e.mem.set_u32(object, VTABLE);

                args![object, 41u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_memory_allocator_buf_realloc() {
        Diff::new(entry!(0x00cb_f280, object_ops::hkmemoryallocator::hk_memory_allocator_buf_realloc(Ptr, Ptr, i32, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0127_0000, 0x1000);
                e.put_vtable(
                    VTABLE,
                    &[
                        0,
                        ALLOC,
                        FREE,
                        BUF_ALLOC,
                        BUF_FREE,
                        0,
                        0,
                        0,
                        0,
                        CAN_ALLOC_TOTAL,
                    ],
                );
                e.register(ALLOC, |e, _| {
                    let next = e.mem.u32(0x0127_0000) + 0x1000;
                    e.mem.set_u32(0x0127_0000, next);
                    next.into_ret()
                });
                e.register(FREE, |_, _| Ret::default());
                e.register(BUF_ALLOC, |e, a| {
                    let bytes = e.mem.u32(a[1]);
                    e.mem.set_u32(a[1], bytes + 8);
                    0x7000u32.into_ret()
                });
                e.register(BUF_FREE, |_, _| Ret::default());
                e.register(CAN_ALLOC_TOTAL, |_, a| (a[1] + 1).into_ret());
                e.register(MEM_COPY, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                let object = e.mem.alloc(8);
                e.mem.set_u32(object, VTABLE);

                let old = e.mem.alloc(0x40);
                e.mem.write(old, &[7u8; 0x40]);
                let cell = e.mem.alloc(4);
                e.mem.set_u32(cell, 0x20);

                e.map(0x7000, 0x1000);

                args![object, old, 0x40u32, cell].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkmultithreadedsystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use engine_typed::havok::object_ops::layouts::BhkMultithreadedSystem;
    const HAVOK_ALLOCATOR_HOLDER: u32 = 0x00c8_5750;
    const SETTING_CONSTRUCTOR: u32 = 0x0045_cfe0;
    const ALLOCATE_DOUBLE: u32 = 0x7100_0004;
    const ALLOCATOR: u32 = 0x7000_1000;
    const ALLOCATOR_VTABLE: u32 = 0x7000_2000;
    const FREE_ARRAY_DOUBLE: u32 = 0x7100_0010;
    const FREE_SIZED_DOUBLE: u32 = 0x7100_0008;
    const HOLDER: u32 = 0x7000_0000;
    #[test]
    fn bhk_multithreaded_system_bhk_multithreaded_system() {
        Diff::new(entry!(0x00cb_f400, object_ops::bhkmultithreadedsystem::bhk_multithreaded_system_bhk_multithreaded_system(Ptr<BhkMultithreadedSystem>) -> Ptr<BhkMultithreadedSystem>))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(HOLDER, 0x20);
                e.mem.set_u32(HOLDER + 0x10, ALLOCATOR);
                e.map(ALLOCATOR, 8);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.put_vtable(
                    ALLOCATOR_VTABLE,
                    &[0, ALLOCATE_DOUBLE, FREE_SIZED_DOUBLE, 0, FREE_ARRAY_DOUBLE],
                );
                e.register(HAVOK_ALLOCATOR_HOLDER, |_, _| Ret {
                    eax: HOLDER,
                    ..Ret::default()
                });
                e.register(ALLOCATE_DOUBLE, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register(FREE_SIZED_DOUBLE, |_, _| Ret::default());
                e.register(FREE_ARRAY_DOUBLE, |_, _| Ret::default());

                e.register(SETTING_CONSTRUCTOR, |_, _| Ret::default());
                let this = e.new_object::<BhkMultithreadedSystem>();
                e.set(this, BhkMultithreadedSystem::uiMTResourceOwner, 1);
                e.set(this, BhkMultithreadedSystem::pCurrentMTWorld, Ptr::new(2));
                e.set(this, BhkMultithreadedSystem::pJobQueue, Ptr::new(3));
                e.set(this, BhkMultithreadedSystem::pJobThreadPool, Ptr::new(4));
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_90_hk_ostream_construct {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use engine_typed::havok::object_ops::layouts::HkOstream;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_03a0;
    const REMOVE_REFERENCE: u32 = 0x00c9_03b0;
    type Log = Rc<RefCell<Vec<(u32, u32)>>>;
    #[test]
    fn hk_ostream_construct() {
        Diff::new(entry!(
            0x00cc_00b0,
            object_ops::support_90_hk_ostream_construct::hk_ostream_construct(
                Ptr<HkOstream>,
                Ptr,
            )
                -> Ptr<HkOstream>
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for address in [ADD_REFERENCE, REMOVE_REFERENCE] {
                let log = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    log.borrow_mut().push((address, a[0]));
                    Ret::default()
                });
            }
            let this = e.new_object::<HkOstream>();
            let writer = e.mem.alloc(0x10);
            args![this, writer].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkostream {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NULL_TEXT: u32 = 0x010c_9308;
    const ALLOCATE_SLOT: u32 = 0x0900_0031;
    const FREE_ARRAY_SLOT: u32 = 0x0900_0033;
    const FREE_BLOCK_SLOT: u32 = 0x0900_0032;
    type Log = Rc<RefCell<Vec<String>>>;
    const WRITE_SLOT: u32 = 0x0900_0030;
    const COLLECTOR_SLOT: u32 = 0x0900_0035;
    const FILE_SYSTEM_GLOBAL: u32 = 0x0126_8364;
    const OPEN_SLOT: u32 = 0x0900_0034;
    const BUFFERED_STREAM_WRITER_CONSTRUCTOR: u32 = 0x00d2_74c0;
    const STRING_PTR_LENGTH: u32 = 0x00cb_0a80;
    const ARRAY_DESTRUCTOR: u32 = 0x00d4_6be0;
    #[test]
    fn forwards_to_the_writer() {
        Diff::new(entry!(0x00cc_0470, object_ops::hkostream::forwards_to_the_writer(Ptr, Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.map(0x010c_9000, 0x1000);
                e.mem.set_cstr(NULL_TEXT, b"(null)");
                let log: Log = Rc::new(RefCell::new(Vec::new()));

                let seen = Rc::clone(&log);
                e.register_double(WRITE_SLOT, move |e, a| {
                    let text = String::from_utf8_lossy(&e.mem.bytes(a[1], a[2])).into_owned();
                    seen.borrow_mut().push(format!("write:{}:{}", a[2], text));
                    Ret {
                        eax: 0x77,
                        ..Ret::default()
                    }
                });
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, WRITE_SLOT);
                let writer = e.mem.alloc(0x10);
                e.mem.set_u32(writer, vtable);

                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, writer);

                let seen = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                    seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                    seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
                    Ret::default()
                });
                let heap_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
                e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
                let heap = e.mem.alloc(0x10);
                e.mem.set_u32(heap, heap_vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let (_log, this, _) = (log, this, writer);
                let text = e.mem.alloc(8);
                e.mem.set_cstr(text, b"abc");
                args![this, text, 3u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_ostream_calc_content_statistics() {
        Diff::new(entry!(
            0x00cc_04a0,
            object_ops::hkostream::hk_ostream_calc_content_statistics(Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(0x010c_9000, 0x1000);
            e.mem.set_cstr(NULL_TEXT, b"(null)");
            let log: Log = Rc::new(RefCell::new(Vec::new()));

            let seen = Rc::clone(&log);
            e.register_double(WRITE_SLOT, move |e, a| {
                let text = String::from_utf8_lossy(&e.mem.bytes(a[1], a[2])).into_owned();
                seen.borrow_mut().push(format!("write:{}:{}", a[2], text));
                Ret {
                    eax: 0x77,
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, WRITE_SLOT);
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer, vtable);

            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, writer);

            let seen = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(COLLECTOR_SLOT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("collect:{:x}:{:x}:{:x}", a[1], a[2], a[3]));
                Ret::default()
            });
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0xc, COLLECTOR_SLOT);
            let collector = e.mem.alloc(0x10);
            e.mem.set_u32(collector, vtable);
            args![this, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn opens_its_writer_through_the_file_system() {
        Diff::new(entry!(0x00cc_04d0, object_ops::hkostream::opens_its_writer_through_the_file_system(Ptr, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.map(0x010c_9000, 0x1000);
                e.mem.set_cstr(NULL_TEXT, b"(null)");
                let log: Log = Rc::new(RefCell::new(Vec::new()));

                let seen = Rc::clone(&log);
                e.register_double(WRITE_SLOT, move |e, a| {
                    let text = String::from_utf8_lossy(&e.mem.bytes(a[1], a[2])).into_owned();
                    seen.borrow_mut().push(format!("write:{}:{}", a[2], text));
                    Ret {
                        eax: 0x77,
                        ..Ret::default()
                    }
                });
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, WRITE_SLOT);
                let writer = e.mem.alloc(0x10);
                e.mem.set_u32(writer, vtable);

                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, writer);

                let seen = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                    seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                    seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
                    Ret::default()
                });
                let heap_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
                e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
                let heap = e.mem.alloc(0x10);
                e.mem.set_u32(heap, heap_vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let (_, _, _) = (log, this, writer);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, OPEN_SLOT);
                let file_system = e.mem.alloc(0x10);
                e.mem.set_u32(file_system, vtable);
                e.mem.set_u32(FILE_SYSTEM_GLOBAL, file_system);
                e.register_double(OPEN_SLOT, |_, a| Ret {
                    eax: a[1] + 1,
                    ..Ret::default()
                });
                let this = e.mem.alloc(0x20);
                args![this, 0x700u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_ostream_constructor() {
        Diff::new(entry!(0x00cc_0500, object_ops::hkostream::hk_ostream_constructor(Ptr, u32, u32, u32) -> Ptr))

            .goes_by_address(&[0x00c8_5750,0x00d2_74c0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.map(0x010c_9000, 0x1000);
                e.mem.set_cstr(NULL_TEXT, b"(null)");
                let log: Log = Rc::new(RefCell::new(Vec::new()));

                let seen = Rc::clone(&log);
                e.register_double(WRITE_SLOT, move |e, a| {
                    let text = String::from_utf8_lossy(&e.mem.bytes(a[1], a[2])).into_owned();
                    seen.borrow_mut().push(format!("write:{}:{}", a[2], text));
                    Ret {
                        eax: 0x77,
                        ..Ret::default()
                    }
                });
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, WRITE_SLOT);
                let writer = e.mem.alloc(0x10);
                e.mem.set_u32(writer, vtable);

                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, writer);

                let seen = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                    seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                    seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
                    Ret::default()
                });
                let heap_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
                e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
                let heap = e.mem.alloc(0x10);
                e.mem.set_u32(heap, heap_vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let (log, _, _) = (log, this, writer);
                let seen = Rc::clone(&log);
                e.register_double(BUFFERED_STREAM_WRITER_CONSTRUCTOR, move |_, a| {
                    seen.borrow_mut()
                        .push(format!("buffered:{:x}:{:x}:{:x}", a[1], a[2], a[3]));
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                let this = e.mem.alloc(0x20);
                args![this, 1u32, 2u32, 3u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn builds_a_track_writer() {
        Diff::new(
            entry!(0x00cc_0550, object_ops::hkostream::builds_a_track_writer(Ptr, u32) -> Ptr),
        )
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(0x010c_9000, 0x1000);
            e.mem.set_cstr(NULL_TEXT, b"(null)");
            let log: Log = Rc::new(RefCell::new(Vec::new()));

            let seen = Rc::clone(&log);
            e.register_double(WRITE_SLOT, move |e, a| {
                let text = String::from_utf8_lossy(&e.mem.bytes(a[1], a[2])).into_owned();
                seen.borrow_mut().push(format!("write:{}:{}", a[2], text));
                Ret {
                    eax: 0x77,
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, WRITE_SLOT);
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer, vtable);

            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, writer);

            let seen = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let (_, _, _) = (log, this, writer);
            let this = e.mem.alloc(0x20);
            args![this, 0x9999u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ostream_shl_ov6() {
        Diff::new(entry!(0x00cc_05a0, object_ops::hkostream::hk_ostream_shl_ov6(Ptr, Ptr) -> Ptr))
            .goes_by_address(&[0x00cb_0a80])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.map(0x010c_9000, 0x1000);
                e.mem.set_cstr(NULL_TEXT, b"(null)");
                let log: Log = Rc::new(RefCell::new(Vec::new()));

                let seen = Rc::clone(&log);
                e.register_double(WRITE_SLOT, move |e, a| {
                    let text = String::from_utf8_lossy(&e.mem.bytes(a[1], a[2])).into_owned();
                    seen.borrow_mut().push(format!("write:{}:{}", a[2], text));
                    Ret {
                        eax: 0x77,
                        ..Ret::default()
                    }
                });
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, WRITE_SLOT);
                let writer = e.mem.alloc(0x10);
                e.mem.set_u32(writer, vtable);

                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, writer);

                let seen = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                    seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                    seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
                    Ret::default()
                });
                let heap_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
                e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
                let heap = e.mem.alloc(0x10);
                e.mem.set_u32(heap, heap_vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let (_log, this, _) = (log, this, writer);
                e.register(STRING_PTR_LENGTH, |_, _| Ret {
                    eax: 3,
                    ..Ret::default()
                });
                let text = e.mem.alloc(8);
                e.mem.set_cstr(text, b"xyz");
                let record = e.mem.alloc(4);

                e.mem.set_u32(record, text | 1);
                args![this, record].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn shl_of_a_sized_string_writes_size_minus_one_or_null() {
        Diff::new(entry!(0x00cc_05f0, object_ops::hkostream::shl_of_a_sized_string_writes_size_minus_one_or_null(Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.map(0x010c_9000, 0x1000);
                e.mem.set_cstr(NULL_TEXT, b"(null)");
                let log: Log = Rc::new(RefCell::new(Vec::new()));

                let seen = Rc::clone(&log);
                e.register_double(WRITE_SLOT, move |e, a| {
                    let text = String::from_utf8_lossy(&e.mem.bytes(a[1], a[2])).into_owned();
                    seen.borrow_mut().push(format!("write:{}:{}", a[2], text));
                    Ret {
                        eax: 0x77,
                        ..Ret::default()
                    }
                });
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, WRITE_SLOT);
                let writer = e.mem.alloc(0x10);
                e.mem.set_u32(writer, vtable);

                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, writer);

                let seen = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                    seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                    seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
                    Ret::default()
                });
                let heap_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
                e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
                let heap = e.mem.alloc(0x10);
                e.mem.set_u32(heap, heap_vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let (_log, this, _) = (log, this, writer);
                let text = e.mem.alloc(8);
                e.mem.set_cstr(text, b"abcd");
                let record = e.mem.alloc(8);
                e.mem.set_u32(record, text);
                e.mem.set_u32(record + 4, 5);
                args![this, record].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_memory_track_stream_writer_deleting_destructor() {
        Diff::new(entry!(0x00cc_0690, object_ops::hkostream::hk_memory_track_stream_writer_deleting_destructor(Ptr, u8) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.map(0x010c_9000, 0x1000);
                e.mem.set_cstr(NULL_TEXT, b"(null)");
                let log: Log = Rc::new(RefCell::new(Vec::new()));

                let seen = Rc::clone(&log);
                e.register_double(WRITE_SLOT, move |e, a| {
                    let text = String::from_utf8_lossy(&e.mem.bytes(a[1], a[2])).into_owned();
                    seen.borrow_mut().push(format!("write:{}:{}", a[2], text));
                    Ret {
                        eax: 0x77,
                        ..Ret::default()
                    }
                });
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, WRITE_SLOT);
                let writer = e.mem.alloc(0x10);
                e.mem.set_u32(writer, vtable);

                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, writer);

                let seen = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                    seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                    seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
                    Ret::default()
                });
                let heap_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
                e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
                let heap = e.mem.alloc(0x10);
                e.mem.set_u32(heap, heap_vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let (log, _, _) = (log, this, writer);
                let seen = Rc::clone(&log);
                e.register_double(ARRAY_DESTRUCTOR, move |_, a| {
                    seen.borrow_mut().push(format!("destroy:{:x}", a[0]));
                    Ret::default()
                });
                let this = e.mem.alloc(0x20);
                let record = e.mem.alloc(0x14);
                e.mem.set_u32(this + 8, record);
                e.mem.set_u16(this + 4, 0x30);
                args![this, 0xffff_fffeu32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkspringaction {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const HK_SET_POSITIONS: u32 = 0x00d4_d410;
    const HK_SPRING_CONSTRUCT: u32 = 0x00d4_d340;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    pub(crate) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const BINARY_GET_VIEWER_STRINGS: u32 = 0x00c8_ad40;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const SPRING_ACTION_RTTI: u32 = 0x0126_85b0;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    #[test]
    fn bhk_spring_action_init() {
        Diff::new(entry!(
            0x00cc_3050,
            object_ops::bhkspringaction::bhk_spring_action_init(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);

            let log: Calls = Rc::default();
            record(e, REMOVE_REFERENCE, 0, &log);
            record(e, 0x0900_0070, 0, &log);
            record(e, 0x0900_0074, 0, &log);
            let action = e.mem.alloc(0x70);
            let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
            let capture = Rc::clone(&seen);
            e.register_double(HK_SPRING_CONSTRUCT, move |_, a| {
                capture.borrow_mut().push(a.to_vec());
                ret(action)
            });
            let positions = Rc::clone(&seen);
            e.register_double(HK_SET_POSITIONS, move |e, a| {
                let mut words = vec![a[0]];
                words.extend((0..4).map(|lane| e.mem.u32(a[1] + 4 * lane)));
                words.extend((0..4).map(|lane| e.mem.u32(a[2] + 4 * lane)));
                positions.borrow_mut().push(words);
                Ret::default()
            });
            let this = vobject(e, 0x10, &[(0x8c, 0x0900_0070), (0xbc, 0x0900_0074)]);
            let info = e.mem.alloc(0x50);
            e.mem.set_u32(info + 4, 0x6000);
            e.mem.set_u32(info + 8, 0x6100);
            for lane in 0..8 {
                e.mem.set_f32(info + 0x10 + 4 * lane, 1.0 + lane as f32);
            }
            e.mem.set_f32(info + 0x30, 10.0);
            e.mem.set_u32(info + 0x34, 0x7fa0_0000);
            e.mem.set_f32(info + 0x38, 12.0);
            e.mem.set_u8(info + 0x3c, 3);
            e.mem.set_u8(info + 0x3d, 4);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_spring_action_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_31c0,
            object_ops::bhkspringaction::bhk_spring_action_get_viewer_strings(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(SPRING_ACTION_RTTI, 0x1234u32);
            let log: Calls = Rc::default();
            record(e, BINARY_GET_VIEWER_STRINGS, 0, &log);
            record(e, NI_GET_VIEWER_STRING, 0x3000, &log);
            record(e, STRINGS_GROW, 0, &log);
            let pushed: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
            let stored = Rc::clone(&pushed);
            e.register_double(STRINGS_SET_AT, move |e, a| {
                let text = e.mem.u32(a[2]);
                stored.borrow_mut().push((a[1], text));
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 16);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkmotoraction {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const HK_MOTOR_ACTION_CONSTRUCT: u32 = 0x00d4_d720;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    pub(crate) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const MOTOR_ACTION_RTTI: u32 = 0x0126_85bc;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const UNARY_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;
    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    #[test]
    fn bhk_motor_action_init() {
        Diff::new(entry!(
            0x00cc_3710,
            object_ops::bhkmotoraction::bhk_motor_action_init(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);

            let log: Calls = Rc::default();
            record(e, REMOVE_REFERENCE, 0, &log);
            record(e, 0x0900_0070, 0, &log);
            record(e, 0x0900_0074, 0, &log);
            let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
            let capture = Rc::clone(&seen);
            e.register_double(HK_MOTOR_ACTION_CONSTRUCT, move |e, a| {
                let mut words = vec![a[0], a[1]];
                words.extend((0..4).map(|lane| e.mem.u32(a[2] + 4 * lane)));
                words.extend([a[3], a[4]]);
                capture.borrow_mut().push(words);
                ret(0x8800)
            });
            let this = vobject(e, 0x10, &[(0x8c, 0x0900_0070), (0xbc, 0x0900_0074)]);
            let info = e.mem.alloc(0x40);
            e.mem.set_u32(info + 4, 0x6000);
            for (lane, value) in [1.0f32, 2.0, 3.0, 4.0, 5.0].into_iter().enumerate() {
                e.mem.set_f32(info + 0x10 + 4 * lane as u32, value);
            }
            e.mem.set_u32(info + 0x24, 0x7fa0_0000);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_motor_action_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_3840,
            object_ops::bhkmotoraction::bhk_motor_action_get_viewer_strings(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(MOTOR_ACTION_RTTI, 0x1234u32);
            let log: Calls = Rc::default();
            record(e, UNARY_GET_VIEWER_STRINGS, 0, &log);
            record(e, NI_GET_VIEWER_STRING, 0x3000, &log);
            record(e, STRINGS_GROW, 0, &log);
            let floats: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
            let named = Rc::clone(&floats);
            e.register_double(VIEWER_STRING_FLOAT, move |_, a| {
                named.borrow_mut().push((a[0], a[1]));
                ret(0x3000 + named.borrow().len() as u32)
            });
            let pushed: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
            let stored = Rc::clone(&pushed);
            e.register_double(STRINGS_SET_AT, move |e, a| {
                let text = e.mem.u32(a[2]);
                stored.borrow_mut().push((a[1], text));
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            let havok = e.mem.alloc(0x40);
            e.mem.set_f32(havok + 0x30, 1.5);
            e.mem.set_f32(havok + 0x34, -2.0);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 8, havok);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 1);
            e.mem.set_u16(strings + 0xe, 4);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkdashpotaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const BINARY_ACTION_LOAD_BINARY: u32 = 0x00c8_a7a0;
    fn action(e: &mut Engine) -> u32 {
        let this = object(
            e,
            &[
                (0xb4, 0x0900_0100),
                (0xd0, 0x0900_0101),
                (0x8c, 0x0900_0103),
                (0xbc, 0x0900_0104),
            ],
        );
        e.register(0x0900_0100, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0xc),
            ..Ret::default()
        });
        quiet(e, &[0x0900_0101, 0x0900_0103, 0x0900_0104]);
        this
    }
    fn quiet(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register(*addr, |_, _| Ret::default());
        }
    }
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x200);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }
    const POOL_RELEASE: u32 = 0x00aa_4060;
    fn aligned_cinfo(e: &mut Engine) -> u32 {
        let raw = e.mem.alloc(0x50);
        let adjust = 0x10 - (raw as u8 & 0xf);
        let cinfo = raw + adjust as u32;
        e.mem.set_u8(cinfo - 1, adjust);
        cinfo
    }
    const HK_DASHPOT_CONSTRUCT: u32 = 0x00d4_d980;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn mark_scope(e: &mut Engine) {
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x77);
    }
    #[test]
    fn bhk_dashpot_action_load_binary() {
        Diff::new(entry!(
            0x00cc_3bd0,
            object_ops::bhkdashpotaction::bhk_dashpot_action_load_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            quiet(e, &[BINARY_ACTION_LOAD_BINARY]);
            let this = action(e);
            let cinfo = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0xc, cinfo);
            for offset in (0..0x40).step_by(4) {
                e.mem.set_u32(cinfo + offset, 0x0102_0300 + offset);
            }
            let stream = e.mem.alloc(0x300);
            e.mem.set_u8(stream + 0x1e5, 1);

            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_dashpot_action_kill_cinfo() {
        Diff::new(entry!(
            0x00cc_3d30,
            object_ops::bhkdashpotaction::bhk_dashpot_action_kill_cinfo(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            quiet(e, &[POOL_RELEASE]);
            let this = e.mem.alloc(0x20);
            let cinfo = aligned_cinfo(e);
            let _adjust = e.mem.u8(cinfo - 1) as u32;
            e.mem.set_u32(this + 0xc, cinfo);

            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_dashpot_action_init() {
        Diff::new(entry!(
            0x00cc_3f40,
            object_ops::bhkdashpotaction::bhk_dashpot_action_init(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            mark_scope(e);

            let allocator = object(e, &[(4, 0x0900_0200)]);
            e.register(0x0900_0200, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router + 0x10, allocator);
            e.map(0x0200_3000, 0x10);
            e.mem.set_u32(0x0200_3000, router);
            e.register(0x00c8_5750, |e, _| Ret {
                eax: e.mem.u32(0x0200_3000),
                ..Ret::default()
            });
            e.register(HK_DASHPOT_CONSTRUCT, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            quiet(e, &[REMOVE_REFERENCE]);
            let this = action(e);
            let cinfo = e.mem.alloc(0x60);
            e.mem.set_u32(cinfo + 4, 0xa1);
            e.mem.set_u32(cinfo + 8, 0xb2);
            for i in 0..8u32 {
                e.mem.set_u32(cinfo + 0x10 + 4 * i, 0x100 + i);
            }
            e.mem.set_u32(cinfo + 0x30, 0x7f80_0001);
            e.mem.set_u32(cinfo + 0x34, 0x3f80_0000);

            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkragdollconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn returning(e: &mut Engine, log: &Log, address: u32, value: u32) {
        let kept = Rc::clone(log);
        e.register_double(address, move |_, a| {
            kept.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }
    const DATA_CONSTRUCT: u32 = 0x00cd_f2f0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_allocator(e: &mut Engine, log: &Log) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        returning(e, log, MEMORY_ROUTER, router);
        let kept = Rc::clone(log);
        e.register_double(ALLOCATE_SLOT_DOUBLE, move |e, a| {
            kept.borrow_mut().push((ALLOCATE_SLOT_DOUBLE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
    }
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0004;
    const COUNT_CONSTRAINT: u32 = 0x0126_8188;
    const COUNT_RAGDOLL_CONSTRAINT: u32 = 0x0126_860c;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    #[test]
    fn bhk_ragdoll_constraint_kill_cinfo() {
        Diff::new(entry!(
            0x00cc_5ee0,
            object_ops::bhkragdollconstraint::bhk_ragdoll_constraint_kill_cinfo(Ptr, u8)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let quiet: &[u32] = &[0x0900_0000];

            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for &address in quiet {
                returning(e, &log, address, 0);
            }
            let object = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(8);
            e.mem.set_u32(vtable, 0x0900_0000);
            e.mem.set_u32(object, vtable);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, object + 4);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ragdoll_constraint_cinfo_create_data() {
        Diff::new(entry!(0x00cc_6720, object_ops::bhkragdollconstraint::hk_ragdoll_constraint_cinfo_create_data(Ptr) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let quiet: &[u32] = &[];

                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                for &address in quiet {
                    returning(e, &log, address, 0);
                }
                install_allocator(e, &log);
                let kept = Rc::clone(&log);
                e.register_double(DATA_CONSTRUCT, move |_, a| {
                    kept.borrow_mut().push((DATA_CONSTRUCT, a.to_vec()));
                    Ret {
                        eax: a[0] + 0x10,
                        ..Ret::default()
                    }
                });
                let this = e.mem.alloc(0x10);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn factory_builds_the_object_or_answers_null() {
        Diff::new(entry!(0x00cc_67a0, object_ops::bhkragdollconstraint::factory_builds_the_object_or_answers_null() -> Ptr))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let quiet: &[u32] = &[REF_OBJECT_CONSTRUCT];

                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                for &address in quiet {
                    returning(e, &log, address, 0);
                }
                let block = e.mem.alloc(0x10);
                returning(e, &log, HEAP_ALLOCATE, block);
                e.set_global(COUNT_CONSTRAINT, 7u32);
                e.set_global(COUNT_RAGDOLL_CONSTRAINT, 9u32);
                e.mem.set_u32(block + 0xc, 0x1234);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkragdolllimitsconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const CONSTRAINT_CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
    fn wrapper_with_data(e: &mut Engine) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(0xd0);
        e.mem.set_u32(this + 4, data);
        for word in 0..24u32 {
            e.mem.set_u32(data + 0x20 + 4 * word, 0x100 + word);
        }
        for (offset, value) in [
            (0xa0u32, 1.0f32),
            (0xb0, 2.0),
            (0xb4, 3.0),
            (0x88, 4.0),
            (0x8c, 5.0),
        ] {
            e.mem.set_f32(data + offset, value);
        }
        (this, data)
    }
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RAGDOLL_LIMITS_DATA_CONSTRUCT: u32 = 0x00d4_f2a0;
    fn route_allocation(e: &mut Engine, block: u32) {
        let allocator = object(e, &[(4, 0x0900_0004)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(0x0900_0004, move |e, a| {
            e.mem.set_u32(block + 0xc8, a[1]);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
    }
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }
    const COUNT_BASE: u32 = 0x0126_8188;
    const COUNT_CLASS: u32 = 0x0126_8600;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    fn map_counters(e: &mut Engine) {
        for counter in [COUNT_BASE, COUNT_CLASS] {
            e.map(counter, 4);
            e.set_global(counter, 10u32);
        }
    }
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
    const CONSTRAINT_COPY_CINFO: u32 = 0x00c8_9c80;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const SCOPE_WORD: u32 = 0x2b4;
    const CONSTRAINT_CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    #[test]
    fn hk_ragdoll_limits_constraint_cinfo_clone_data() {
        Diff::new(entry!(0x00cc_5f30, object_ops::bhkragdolllimitsconstraint::hk_ragdoll_limits_constraint_cinfo_clone_data(Ptr, Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _) = wrapper_with_data(e);
                let destination = e.mem.alloc(0xd0);
                let info = e.mem.alloc(0x20);
                e.register(CONSTRAINT_CINFO_CLONE_DATA, |_, _| Ret {
                    eax: 0xc10e,
                    ..Ret::default()
                });

                args![this, destination, info].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_ragdoll_limits_constraint_cinfo_create_data() {
        Diff::new(entry!(0x00cc_6030, object_ops::bhkragdolllimitsconstraint::hk_ragdoll_limits_constraint_cinfo_create_data(Ptr) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0xd0);
                route_allocation(e, block);
                e.register(RAGDOLL_LIMITS_DATA_CONSTRUCT, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
                let this = e.mem.alloc(0x20);

                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn new_builds_the_object_and_counts_it_or_answers_zero() {
        Diff::new(entry!(0x00cc_60b0, object_ops::bhkragdolllimitsconstraint::new_builds_the_object_and_counts_it_or_answers_zero() -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                map_counters(e);
                let block = e.mem.alloc(0x10);
                e.register_double(HEAP_ALLOCATE, move |_, _| Ret {
                    eax: block,
                    ..Ret::default()
                });
                e.register(REF_OBJECT_CONSTRUCT, nothing);

                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_ragdoll_limits_constraint_create_clone() {
        Diff::new(entry!(0x00cc_6140, object_ops::bhkragdolllimitsconstraint::bhk_ragdoll_limits_constraint_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                map_counters(e);
                let block = e.mem.alloc(0x10);
                e.register_double(HEAP_ALLOCATE, move |_, _| Ret {
                    eax: block,
                    ..Ret::default()
                });
                for address in [
                    REF_OBJECT_CONSTRUCT,
                    CLONE_LOCK,
                    CLONE_UNLOCK,
                    CONSTRAINT_COPY_MEMBERS,
                ] {
                    e.register(address, nothing);
                }
                let this = e.mem.alloc(0x18);

                args![this, 0x7700u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_ragdoll_limits_constraint_create_cinfo() {
        Diff::new(entry!(0x00cc_6310, object_ops::bhkragdolllimitsconstraint::bhk_ragdoll_limits_constraint_create_cinfo(Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x55);
                let block = e.mem.alloc(0x14);
                e.register_double(MEMORY_ALLOCATE, move |_, _| Ret {
                    eax: block,
                    ..Ret::default()
                });
                e.register(CONSTRAINT_COPY_CINFO, nothing);
                let this = e.mem.alloc(0x20);
                let created = e.mem.alloc(4);
                e.mem.set_u32(this + 8, 0x1234);

                args![this, created].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_ragdoll_limits_constraint_cinfo_get_viewer_strings() {
        Diff::new(entry!(0x00cc_6540, object_ops::bhkragdolllimitsconstraint::hk_ragdoll_limits_constraint_cinfo_get_viewer_strings(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, data) = wrapper_with_data(e);
                e.mem.set_u32(data + 0xb0, 0x7f80_0001);
                let array = e.mem.alloc(0x10);
                e.mem.set_u16(array + 8, 64);
                e.register(CONSTRAINT_CINFO_GET_VIEWER_STRINGS, nothing);
                e.register(VIEWER_STRING_FLOAT, |_, a| Ret {
                    eax: 0x3000 + a[0] % 0x100,
                    ..Ret::default()
                });
                e.register_double(STRINGS_SET_AT, |e, a| {
                    let text = e.mem.u32(a[2]);
                    e.mem.set_u32(0x0900_1000 + 4 * a[1], text);
                    let size = e.mem.u16(a[0] + 0xa);
                    e.mem.set_u16(a[0] + 0xa, size + 1);
                    Ret::default()
                });
                e.map(0x0900_1000, 0x100);

                args![this, array].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkfixedconstraint {
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const GENERIC_LOAD_BINARY: u32 = 0x00d5_0000;
    const GENERIC_SAVE_BINARY: u32 = 0x00d5_0010;
    const KIT_APPLY_FLOAT: u32 = 0x00d5_2ae0;
    const KIT_CONSTRUCT: u32 = 0x00d5_1720;
    const KIT_FIRST_ROTATION: u32 = 0x00d5_1c30;
    const KIT_FIRST_TRANSLATION: u32 = 0x00d5_2000;
    const KIT_FLOAT: u32 = 0x0101_e2bc;
    const KIT_SECOND_ROTATION: u32 = 0x00d5_1d40;
    const KIT_SECOND_TRANSLATION: u32 = 0x00d5_20a0;
    const KIT_STEP_A: u32 = 0x00d5_1bc0;
    const KIT_STEP_B: u32 = 0x00d5_1f90;
    const KIT_STEP_C: u32 = 0x00d5_2ba0;
    const KIT_STEP_D: u32 = 0x00d5_2ca0;
    const TRANSFORM_CONSTRUCT: u32 = 0x00cb_22f0;
    const FIX: u32 = 0x00cc_7fe0;
    const FIXED_CONSTRUCT: u32 = 0x00cc_7dc0;
    const HOLDER_TEARDOWN: u32 = 0x00c8_9ac0;
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    pub(crate) fn allocator_doubles(e: &mut Engine) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(vtable + 4, 0x0900_0f04);
        e.mem.set_u32(vtable + 8, 0x0900_0f08);
        e.map(ROUTER_CELL, 4);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register(MEMORY_ROUTER, |e, _| Ret {
            eax: e.mem.u32(ROUTER_CELL),
            ..Ret::default()
        });
        e.register(0x0900_0f04, |e, a| Ret {
            eax: e.mem.alloc(a[1] + 8),
            ..Ret::default()
        });
        e.register(0x0900_0f08, |_, _| Ret::default());
        e.register(HEAP_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
        e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1] + 0x20) + 3,
            ..Ret::default()
        });
        e.register(CLONE_LOCK, |_, _| Ret::default());
        e.register(CLONE_UNLOCK, |_, _| Ret::default());
    }
    fn fix_doubles(e: &mut Engine, seen: &Seen) {
        let log = Rc::clone(seen);
        e.register_double(FIX, move |e, a| {
            let mut words = vec![a[0], a[1]];
            words.extend((0..5).map(|i| e.mem.u32(a[0] + 4 * i)));
            log.borrow_mut().push(words);
            Ret::default()
        });
        let log = Rc::clone(seen);
        e.register_double(HOLDER_TEARDOWN, move |e, a| {
            log.borrow_mut().push(vec![a[0], a[1], e.mem.u32(a[0])]);
            Ret::default()
        });
        e.register(FIXED_CONSTRUCT, |_, a| Ret {
            eax: a[0] + 0x1000,
            ..Ret::default()
        });
    }
    fn link_with_value(e: &mut Engine, value: u32) -> u32 {
        let link = e.mem.alloc(0x100);
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(link + 0xc, body);
        e.mem.set_u32(body + 8, value);
        link
    }
    fn linked_object(e: &mut Engine, link_d0: u32, link_cc: u32) -> u32 {
        let object = e.mem.alloc(0x20);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(vtable + 0xd0, 0x0900_0d00);
        e.mem.set_u32(vtable + 0xcc, 0x0900_0cc0);
        e.register_double(0x0900_0d00, move |_, _| Ret {
            eax: link_d0,
            ..Ret::default()
        });
        e.register_double(0x0900_0cc0, move |_, _| Ret {
            eax: link_cc,
            ..Ret::default()
        });
        object
    }
    const ROUTER_CELL: u32 = 0x0900_0f00;
    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    #[test]
    fn hk_fixed_constraint_cinfo_load_binary() {
        Diff::new(entry!(0x00cc_7ce0, object_ops::bhkfixedconstraint::hk_fixed_constraint_cinfo_load_binary(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(GENERIC_LOAD_BINARY, |_, _| Ret {
                    eax: 0x11,
                    ..Ret::default()
                });
                e.register(GENERIC_SAVE_BINARY, |_, _| Ret {
                    eax: 0x22,
                    ..Ret::default()
                });
                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_fixed_constraint_cinfo_fix() {
        Diff::new(entry!(
            0x00cc_7fe0,
            object_ops::bhkfixedconstraint::hk_fixed_constraint_cinfo_fix(Ptr, u32)
        ))
        .goes_by_address(&[0x00d5_1720, 0x00cb_22f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let holder = e.mem.alloc(0x40);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(holder, vtable);
            e.mem.set_u32(vtable + 0x10, 0x0900_0910);
            e.register(0x0900_0910, |_, _| Ret::default());
            e.mem.set_u32(holder + 4, 0x6000);
            e.mem.set_u32(holder + 0xc, 0x7000);
            e.mem.set_u32(holder + 0x10, 0x8000);
            for addr in [
                KIT_CONSTRUCT,
                TRANSFORM_CONSTRUCT,
                KIT_FIRST_TRANSLATION,
                KIT_FIRST_ROTATION,
                KIT_STEP_A,
                KIT_STEP_B,
                KIT_APPLY_FLOAT,
                KIT_STEP_C,
                KIT_STEP_D,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(KIT_SECOND_TRANSLATION, |_, _| Ret {
                eax: 0xaa,
                ..Ret::default()
            });
            e.register(KIT_SECOND_ROTATION, |_, _| Ret {
                eax: 0xbb,
                ..Ret::default()
            });
            e.map(KIT_FLOAT, 4);
            e.mem.set_u32(KIT_FLOAT, 0x7f80_0001);
            args![holder, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_fixed_constraint_fix_constraint() {
        Diff::new(entry!(0x00cc_81c0, object_ops::bhkfixedconstraint::bhk_fixed_constraint_fix_constraint(Ptr, f32) -> u32))

            .goes_by_address(&[0x00cc_7fe0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                allocator_doubles(e);
                let seen: Seen = Rc::default();
                fix_doubles(e, &seen);
                let first = link_with_value(e, 0x1111);
                let second = link_with_value(e, 0x2222);
                let object = linked_object(e, first, second);
                let tls = e.tls();
                e.mem.set_u32(tls + SCOPE_WORD, 6);
                args![object, 1.0f32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkmoppbvtreeshape {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
    const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;
    fn wrapper(e: &mut Engine, slots: &[(u32, u32)]) -> (u32, u32) {
        let this = vobject(e, 0x14, slots);
        let shape = e.mem.alloc(0x50);
        e.mem.set_u32(this + 8, shape);
        (this, shape)
    }
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const SERIALIZABLE_POST_INIT: u32 = 0x00c8_76d0;
    pub(crate) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const BV_TREE_GET_VIEWER_STRINGS: u32 = 0x00ca_5190;
    const FORMAT: u32 = 0x0040_6d00;
    const POINT_FROM_VECTOR: u32 = 0x004a_3970;
    const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
    const RTTI_MOPP: u32 = 0x0126_8658;
    const VIEWER_STRING_NAME: u32 = 0x00a7_d330;
    const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const MOPP_BUILD_CODE: u32 = 0x00d5_4cd0;
    const MOPP_CONFIG_INIT: u32 = 0x00d5_4de0;
    #[test]
    fn bhk_mopp_bv_tree_shape_create_clone() {
        Diff::new(entry!(0x00cc_a1b0, object_ops::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, _) = (word, block);
                e.map(0x0126_8000, 0x1000);
                let clone = e.mem.alloc(0x14);
                let log: Calls = Rc::default();
                record(e, CLONE_CRIT_LOCK, 0, &log);
                record(e, CLONE_CRIT_UNLOCK, 0, &log);
                record(e, ALLOCATE, clone, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                record(e, 0x0900_0054, 0, &log);
                let this = vobject(e, 0x14, &[(0xc4, 0x0900_0054)]);
                args![this, 0x55u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_create_cinfo() {
        Diff::new(entry!(0x00cc_a2a0, object_ops::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_create_cinfo(Ptr, u32) -> u32))

            .goes_by_address(&[0x00cc_9df0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, _) = (word, block);
                let log: Calls = Rc::default();
                let block = e.mem.alloc(0x10);
                for offset in 0..4 {
                    e.mem.set_u32(block + 4 * offset, 0xdead);
                }
                record(e, POOL_ALLOCATE, block, &log);
                record(e, 0x00cc_9df0, 0, &log);
                let (this, _) = wrapper(e, &[]);
                e.mem.set_u32(this + 0xc, 0);
                let created = e.mem.alloc(4);
                args![this, created].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_post_init() {
        Diff::new(entry!(
            0x00cc_a450,
            object_ops::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_post_init(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_76d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            let log: Calls = Rc::default();
            record(e, REMOVE_REFERENCE, 0, &log);
            record(e, SERIALIZABLE_POST_INIT, 0, &log);
            let info = e.mem.alloc(0x10);
            e.mem.set_u32(info + 8, 0x7000);
            args![0x44u32, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_a570,
            object_ops::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_get_viewer_strings(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0126_8000, 0x1000);
            e.set_global(RTTI_MOPP, 0x9100u32);
            let log: Calls = Rc::default();
            record(e, BV_TREE_GET_VIEWER_STRINGS, 0, &log);
            record(e, VIEWER_STRING_NAME, 0x3000, &log);
            record(e, FORMAT, 0, &log);
            record(e, VIEWER_STRING_TEXT, 0x3001, &log);
            record(e, POINT_FROM_VECTOR, 0, &log);
            record(e, POINT_GET_VIEWER_STRING, 0x3002, &log);
            e.register_double(STRINGS_SET_AT, |e, a| {
                let text = e.mem.u32(a[2]);
                e.mem.set_u32(0x0900_1000 + 4 * a[1], text);
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            e.map(0x0900_1000, 0x100);
            let (this, shape) = wrapper(e, &[]);
            e.map(0x5000, 0x40);
            e.map(0x011c_3000, 0x1000);
            e.mem.set_u32(shape + 0x14, 0x5000);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 8);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_init() {
        Diff::new(entry!(
            0x00cc_a6f0,
            object_ops::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_init(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cc_9d00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_, _) = (word, block);
            let log: Calls = Rc::default();
            record(e, MOPP_CONFIG_INIT, 0, &log);
            let code = e.mem.alloc(0x30);
            record(e, MOPP_BUILD_CODE, code, &log);
            record(e, 0x00cc_9d00, 0x8800, &log);
            record(e, REMOVE_REFERENCE, 0, &log);
            record(e, 0x0900_0060, 0, &log);
            record(e, 0x0900_0064, 0, &log);
            let this = vobject(e, 0x14, &[(0x8c, 0x0900_0060), (0xbc, 0x0900_0064)]);
            let child = e.mem.alloc(0x40);
            let info = e.mem.alloc(0x10);
            e.mem.set_u32(info + 4, child);
            e.mem.set_f32(info + 0xc, 1.0);
            let _raw = e.next_stack_local(0x94);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkfreelistmemorysystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const BASE_ALLOCATOR_DESTRUCTOR: u32 = 0x00cb_f1a0;
    const THREAD_MEMORY_RELEASE_CACHED: u32 = 0x00d2_c7a0;
    const LIST_VTABLE: u32 = 0x4400_1200;
    const TARGET_A: u32 = 0x4400_0101;
    const TARGET_B: u32 = 0x4400_0102;
    fn vtable_with(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
        e.map(address, 0x80);
        for (offset, target) in slots {
            e.mem.set_u32(address + offset, *target);
        }
    }
    fn zeroed_system(e: &mut Engine) -> u32 {
        e.mem.alloc(0x3400)
    }
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const SOLVER_ALLOCATOR_SET_BUFFER: u32 = 0x00d5_e960;
    const THREAD_MEMORY_SETTER: u32 = 0x00d2_c3a0;
    const ALLOCATOR_VTABLE: u32 = 0x4400_1100;
    const SYSTEM_VTABLE: u32 = 0x4400_1000;
    const TARGET_C: u32 = 0x4400_0103;
    const MEM_SET: u32 = 0x00d2_cab0;
    const RECORD_VTABLE: u32 = 0x4400_1300;
    const SIZE: u32 = 0x3400;
    #[test]
    fn hk_thread_memory_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cd_06a0, object_ops::hkfreelistmemorysystem::hk_thread_memory_scalar_deleting_destructor(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00cb_f1a0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(THREAD_MEMORY_RELEASE_CACHED, |_, _| Ret::default());
                e.register(BASE_ALLOCATOR_DESTRUCTOR, |_, _| Ret::default());
                let object = e.mem.alloc(0x40);

                args![object, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_free_list_memory_system_walk_memory() {
        Diff::new(entry!(0x00cd_06d0, object_ops::hkfreelistmemorysystem::hk_free_list_memory_system_walk_memory(Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let system = zeroed_system(e);
                e.mem.set_u32(system + 0x1c, LIST_VTABLE);
                vtable_with(e, LIST_VTABLE, &[(0x5c, TARGET_A), (0x40, TARGET_B)]);
                e.register(TARGET_A, |_, _| Ret {
                    eax: 7,
                    ..Ret::default()
                });
                e.register(TARGET_B, |_, _| Ret::default());

                args![system, 0x7000u32, 0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_free_list_memory_system_main_init() {
        Diff::new(entry!(0x00cd_0740, object_ops::hkfreelistmemorysystem::hk_free_list_memory_system_main_init(Ptr, Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
                e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
                e.register(THREAD_MEMORY_SETTER, |_, _| Ret::default());
                e.register(SOLVER_ALLOCATOR_SET_BUFFER, |_, _| Ret::default());

                e.put_vtable(0x4400_0000, &[0, 0, 0, 0x00cd_0830]);
                let system = e.mem.alloc(0x3400);
                e.mem.write(system, &vec![0; 0x3400]);
                e.mem.set_u32(system, 0x4400_0000);
                let info = e.mem.alloc(8);
                e.mem.set_u32(info, 0x11);
                e.mem.set_u32(info + 4, 0x2000);
                e.mem.set_u32(system + 0xb08, system + 0x1c);
                e.mem.set_u32(system + 4, 0x0126_7b54);

                e.mem.set_u8(system + 0xd98, 1);

                args![system, info, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_free_list_memory_system_main_quit() {
        Diff::new(entry!(
            0x00cd_07b0,
            object_ops::hkfreelistmemorysystem::hk_free_list_memory_system_main_quit(Ptr, u32)
        ))
        .goes_by_address(&[0x00d5_e960])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(SOLVER_ALLOCATOR_SET_BUFFER, |_, _| Ret::default());
            let system = zeroed_system(e);
            e.mem.set_u32(system, SYSTEM_VTABLE);
            vtable_with(e, SYSTEM_VTABLE, &[(0x10, TARGET_A)]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            vtable_with(e, ALLOCATOR_VTABLE, &[(8, TARGET_B)]);
            e.mem.set_u32(system + 4, allocator);
            e.mem.set_u32(system + 0x1c, LIST_VTABLE);
            vtable_with(e, LIST_VTABLE, &[(0x40, TARGET_C)]);
            e.mem.set_u32(system + 0xb34, 0x5000);
            e.mem.set_u32(system + 0xb38, 0x5100);
            e.register(TARGET_A, |_, _| Ret::default());
            e.register(TARGET_B, |_, _| Ret::default());
            e.register(TARGET_C, |_, _| Ret::default());

            args![system, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_memory_system_thread_init() {
        Diff::new(entry!(
            0x00cd_0830,
            object_ops::hkfreelistmemorysystem::hk_free_list_memory_system_thread_init(
                Ptr, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(THREAD_MEMORY_SETTER, |_, _| Ret::default());
            e.register(SOLVER_ALLOCATOR_SET_BUFFER, |_, _| Ret::default());

            e.put_vtable(0x4400_0000, &[0, 0, 0, 0x00cd_0830]);
            let system = e.mem.alloc(0x3400);
            e.mem.write(system, &vec![0; 0x3400]);
            e.mem.set_u32(system, 0x4400_0000);
            e.put_vtable(0x4420_0000, &[0, 0x4500_0001]);
            e.register(0x4500_0001, |_, _| Ret {
                eax: 0x9000,
                ..Ret::default()
            });
            e.mem.set_u32(system + 0x1c, 0x4420_0000);
            e.mem.set_u32(system + 0xb00, 0x100);
            let router = e.mem.alloc(0x24);
            args![system, router, 0x55u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_memory_system_thread_quit() {
        Diff::new(entry!(
            0x00cd_0940,
            object_ops::hkfreelistmemorysystem::hk_free_list_memory_system_thread_quit(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00d2_cab0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(MEM_SET, |_, _| Ret::default());
            let system = zeroed_system(e);
            e.mem.set_u32(system + 0x1c, LIST_VTABLE);
            vtable_with(e, LIST_VTABLE, &[(8, TARGET_A)]);
            let record = system + 0xc6c + 2 * 0x138;
            e.mem.set_u32(record, RECORD_VTABLE);
            vtable_with(e, RECORD_VTABLE, &[(0x34, TARGET_B)]);
            e.register(TARGET_A, |_, _| Ret::default());
            e.register(TARGET_B, |_, _| Ret::default());
            let router = e.mem.alloc(0x40);
            for (offset, value) in [
                (0x20, 2),
                (0, 0x6000),
                (4, 0x6000),
                (8, 0x6040),
                (0xc, 0x11),
                (0x18, 0x22),
            ] {
                e.mem.set_u32(router + offset, value);
            }
            e.mem.set_u32(record + 0x130, 0x40);
            e.mem.set_u32(record + 0x128, 0x33);
            e.mem.set_u8(record + 0x12c, 1);

            args![system, router, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_memory_system_hk_free_list_memory_system() {
        Diff::new(entry!(0x00cd_0a60, object_ops::hkfreelistmemorysystem::hk_free_list_memory_system_hk_free_list_memory_system(Ptr) -> Ptr))

            .goes_by_address(&[0x00d6_0500,0x00c8_5770,0x00d5_e900]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                for address in [
                    0x00d6_0500,
                    0x00d6_0270,
                    0x00cf_6da0,
                    0x00cb_bfa0,
                    0x00c8_5770,
                    0x00d5_e900,
                    0x00d2_c720,
                ] {
                    e.register(address, |_, _| Ret::default());
                }

                let system = e.mem.alloc(SIZE);
                e.mem.write(system, &vec![0xcd; SIZE as usize]);

                args![system].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkshapecollection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const END_KEY: u32 = 0xffff_ffff;
    const VSLOT_CHILD: u32 = 0x14;
    const VSLOT_CHILD_BUILD_DISPLAY: u32 = 0xd4;
    const VSLOT_CHILD_CAN_SHARE: u32 = 0xd0;
    const VSLOT_FIRST_KEY: u32 = 0x8;
    const VSLOT_NEXT_KEY: u32 = 0xc;
    const BUILD_DISPLAY_SLOT: u32 = 0x7000_00d4;
    fn collection(e: &mut Engine, keys: &[u32], children: &[bool]) -> (u32, u32, Vec<u32>) {
        let mut container_slots = vec![0u32; 6];
        container_slots[VSLOT_FIRST_KEY as usize / 4] = FIRST_KEY_SLOT;
        container_slots[VSLOT_NEXT_KEY as usize / 4] = NEXT_KEY_SLOT;
        container_slots[VSLOT_CHILD as usize / 4] = CHILD_SLOT;
        e.put_vtable(CONTAINER_VTABLE, &container_slots);
        let mut child_slots = vec![0u32; 0x36];
        child_slots[VSLOT_CHILD_CAN_SHARE as usize / 4] = CAN_SHARE_SLOT;
        child_slots[VSLOT_CHILD_BUILD_DISPLAY as usize / 4] = BUILD_DISPLAY_SLOT;
        e.put_vtable(CHILD_VTABLE, &child_slots);
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object + 0x10, CONTAINER_VTABLE);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, object);
        let mut shapes = vec![];
        let mut wrappers = vec![];
        for has_child in children {
            let shape = e.mem.alloc(0x10);
            e.mem.set_u32(shape, CHILD_VTABLE);
            shapes.push(shape);
            let wrapper = if *has_child {
                let wrapper = e.mem.alloc(0x10);
                e.mem.set_u32(wrapper + 8, shape);
                wrapper
            } else {
                0
            };
            wrappers.push(wrapper);
        }
        let first = keys.first().copied().unwrap_or(END_KEY);
        e.register_double(FIRST_KEY_SLOT, move |_, _| first.into_ret());
        let order = keys.to_vec();
        e.register_double(NEXT_KEY_SLOT, move |_, a| {
            let at = order.iter().position(|k| *k == a[1]).unwrap();
            order.get(at + 1).copied().unwrap_or(END_KEY).into_ret()
        });
        let order = keys.to_vec();
        e.register_double(CHILD_SLOT, move |_, a| {
            let at = order.iter().position(|k| *k == a[1]).unwrap();
            wrappers[at].into_ret()
        });
        (this, object + 0x10, shapes)
    }
    const CAN_SHARE_SLOT: u32 = 0x7000_00d0;
    const CHILD_SLOT: u32 = 0x7000_0014;
    const CHILD_VTABLE: u32 = 0x7001_2000;
    const CONTAINER_VTABLE: u32 = 0x7001_1000;
    const FIRST_KEY_SLOT: u32 = 0x7000_0008;
    const NEXT_KEY_SLOT: u32 = 0x7000_000c;
    const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
    #[test]
    fn bhk_shape_collection_build_display_geometry() {
        Diff::new(entry!(
            0x00cd_2e50,
            object_ops::bhkshapecollection::bhk_shape_collection_build_display_geometry(
                Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(BUILD_DISPLAY_SLOT, |_, _| Ret::default());
            let (this, _container, _shapes) = collection(e, &[5, 7, 9], &[true, true, true]);
            args![this, 0x1111u32, 0x2222u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_shape_collection_can_share() {
        Diff::new(entry!(0x00cd_2f10, object_ops::bhkshapecollection::bhk_shape_collection_can_share(Ptr, Ptr) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(SHAPE_CAN_SHARE, |_, _| 1u32.into_ret());
                e.register(CAN_SHARE_SLOT, |_, _| 1u32.into_ret());
                let (this, _, _shapes) = collection(e, &[5, 7], &[true, true]);
                args![this, 0x4444u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkmatrix3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const VECTOR4_IS_OK3: u32 = 0x00c7_f4e0;
    fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    type Lanes = [f32; 4];
    const SAMPLE: [[f32; 3]; 3] = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
    fn is_ok3_double(e: &mut Engine, a: &[u32]) -> Ret {
        let ok = e.mem.f32(a[0]) >= 0.0;
        e.mem.set_u8(a[1], u8::from(ok));
        Ret {
            eax: a[1],
            ..Ret::default()
        }
    }
    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }
    #[test]
    fn hk_matrix3_is_ok() {
        Diff::new(entry!(0x00cd_4af0, object_ops::hkmatrix3::hk_matrix3_is_ok(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(VECTOR4_IS_OK3, is_ok3_double);
                let m = matrix(e, SAMPLE);
                let out = e.mem.alloc(4);

                args![m, out].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkapose {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BOX_MAXIMUM_START: u32 = 0x0104_e148;
    const BOX_MINIMUM_START: u32 = 0x0104_da48;
    const MASK_XYZ: u32 = 0x010c_4c10;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const NEG_HALF_LANES: u32 = 0x010c_71e0;
    const ONE_LANES: u32 = 0x010c_7170;
    const POSE_MODEL_SPACE_CHANGED: u32 = 0x00cd_9fe0;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const SIGN_BITS: u32 = 0x010c_44d0;
    const SIGN_BITS_XYZ: u32 = 0x010c_4c00;

    const ALLOCATOR: u32 = 0x00a1_10c0;
    const CHANGED_ANSWER: u32 = 0x5555_0000;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const NO_PARENT: u16 = 0xffff;
    fn make_rig(
        e: &mut Engine,
        parents: &[u16],
        marked: &[u8],
        slots: u32,
        synced: [u8; 2],
    ) -> Rig {
        let count = parents.len() as u32;
        let skeleton = e.mem.alloc(0x40);
        let pose = e.mem.alloc(0x40);
        let parent_array = e.mem.alloc(2 * count);
        let records = e.mem.alloc(8 * count);
        for (k, parent) in parents.iter().enumerate() {
            e.mem.set_u16(parent_array + 2 * k as u32, *parent);
            e.mem.set_u8(records + 8 * k as u32 + 4, marked[k]);
        }
        let reference = e.mem.alloc(0x30 * count);
        e.mem.set_u32(skeleton + 0xc, parent_array);
        e.mem.set_u32(skeleton + 0x18, records);
        e.mem.set_u32(skeleton + 0x1c, count);
        e.mem.set_u32(skeleton + 0x24, reference);
        e.mem.set_u32(skeleton + 0x34, slots);
        let local = e.mem.alloc(0x30 * count);
        let model = e.mem.alloc(0x30 * count);
        let flags = e.mem.alloc(4 * count);
        let floats = e.mem.alloc(4 * slots + 16);
        e.mem.set_u32(pose, skeleton);
        for (array, data) in [(0x4, local), (0x10, model), (0x1c, flags)] {
            e.mem.set_u32(pose + array, data);
            e.mem.set_u32(pose + array + 4, count);
            e.mem.set_u32(pose + array + 8, count);
        }
        e.mem.set_u32(pose + 0x2c, floats);
        e.mem.set_u32(pose + 0x30, slots);
        e.mem.set_u32(pose + 0x34, slots);
        e.mem.set_u8(pose + 0x28, synced[0]);
        e.mem.set_u8(pose + 0x29, synced[1]);
        Rig {
            pose,

            local,
            model,
            flags,
            reference,
            floats,
        }
    }
    fn regrow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let data = e.mem.alloc(capacity * element);
        let size = e.mem.u32(array + 4);
        if size > 0 {
            let old = e.mem.bytes(e.mem.u32(array), size * element);
            e.mem.write(data, &old);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    fn set_flags_of(e: &mut Engine, rig: &Rig, flags: &[u32]) {
        for (k, word) in flags.iter().enumerate() {
            e.mem.set_u32(rig.flags + 4 * k as u32, *word);
        }
    }
    struct Rig {
        pose: u32,

        local: u32,
        model: u32,
        flags: u32,
        reference: u32,
        floats: u32,
    }
    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }
    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn chain(e: &mut Engine, flags: &[u32; 3], synced: [u8; 2]) -> Rig {
        let rig = make_rig(e, &[NO_PARENT, 0, 1], &[0; 3], 0, synced);
        let locals = [
            ([1.0, 2.0, 3.0, 0.0], IDENTITY, [2.0, 2.0, 2.0, 1.0]),
            ([10.0, 20.0, 30.0, 0.0], NO_ROTATION, [3.0, 3.0, 3.0, 1.0]),
            (
                [100.0, 200.0, 300.0, 0.0],
                NO_ROTATION,
                [4.0, 4.0, 4.0, 1.0],
            ),
        ];
        for (k, (t, q, s)) in locals.into_iter().enumerate() {
            put_transform(e, rig.local + 0x30 * k as u32, t, q, s);
            put_transform(
                e,
                rig.model + 0x30 * k as u32,
                [-1.0; 4],
                [-2.0; 4],
                [-3.0; 4],
            );
        }
        set_flags_of(e, &rig, flags);
        rig
    }
    const IDENTITY: Vec4 = [0.0, 0.0, 0.0, 1.0];
    const NO_ROTATION: Vec4 = [0.0; 4];
    fn put_transform(e: &mut Engine, base: u32, translation: Vec4, rotation: Vec4, scale: Vec4) {
        store_vec(e, base, translation);
        store_vec(e, base + 0x10, rotation);
        store_vec(e, base + 0x20, scale);
    }
    fn local_rig(e: &mut Engine, root_flags: u32) -> Rig {
        let rig = make_rig(e, &[NO_PARENT, 0], &[0; 2], 0, [1, 0]);
        put_transform(
            e,
            rig.model,
            [1.0, 2.0, 3.0, 0.0],
            IDENTITY,
            [2.0, 4.0, 8.0, 1.0],
        );
        put_transform(
            e,
            rig.model + 0x30,
            [11.0, 22.0, 33.0, 5.0],
            [0.5, 0.25, 0.0, 0.0],
            [6.0, 8.0, 16.0, 3.0],
        );
        put_transform(e, rig.local, [-1.0; 4], [-2.0; 4], [-3.0; 4]);
        put_transform(e, rig.local + 0x30, [-1.0; 4], [-2.0; 4], [-3.0; 4]);
        set_flags_of(e, &rig, &[root_flags, 1]);
        rig
    }
    #[test]
    fn copying_transforms_in_marks_the_other_space_stale() {
        Diff::new(entry!(
            0x00cd_9f10,
            object_ops::hkapose::copying_transforms_in_marks_the_other_space_stale(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
            e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log: Log = Rc::default();
            let l = Rc::clone(&log);
            e.register_double(QUATERNION_SET_MUL, move |e, a| {
                l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                store_vec(e, a[0], add4(p, q));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                Ret {
                    eax: CHANGED_ANSWER,
                    ..Ret::default()
                }
            });
            let rig = make_rig(e, &[NO_PARENT, 0, 1], &[0; 3], 0, [1, 0]);
            let data = e.mem.alloc(0x90);
            for k in 0..0x24u32 {
                e.mem.set_u32(data + 4 * k, 0x100 + k);
            }
            let source = e.mem.alloc(4);
            e.mem.set_u32(source, data);
            set_flags_of(e, &rig, &[7, 7, 7]);
            args![rig.pose, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_local_transform_getter_marks_every_model_transform_stale() {
        Diff::new(entry!(0x00cd_9fb0, object_ops::hkapose::the_local_transform_getter_marks_every_model_transform_stale(Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
                store_vec(e, ONE_LANES, [1.0; 4]);
                store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
                store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
                e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
                e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, ALLOCATOR);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let l = Rc::clone(&log);
                e.register_double(QUATERNION_SET_MUL, move |e, a| {
                    l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                    let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                    store_vec(e, a[0], add4(p, q));
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    l.borrow_mut().push((MEM_COPY, a.to_vec()));
                    let data = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &data);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                    l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                    Ret {
                        eax: CHANGED_ANSWER,
                        ..Ret::default()
                    }
                });
                let _ = log;
                let rig = make_rig(e, &[NO_PARENT, 0], &[0; 2], 0, [1, 0]);
                set_flags_of(e, &rig, &[1, 0]);
                args![rig.pose].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_pose_set_to_reference_pose() {
        Diff::new(entry!(
            0x00cd_a110,
            object_ops::hkapose::hka_pose_set_to_reference_pose(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
            e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log: Log = Rc::default();
            let l = Rc::clone(&log);
            e.register_double(QUATERNION_SET_MUL, move |e, a| {
                l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                store_vec(e, a[0], add4(p, q));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                Ret {
                    eax: CHANGED_ANSWER,
                    ..Ret::default()
                }
            });
            let rig = make_rig(e, &[NO_PARENT, 0], &[0; 2], 3, [1, 0]);
            for k in 0..0x18u32 {
                e.mem.set_u32(rig.reference + 4 * k, 0x200 + k);
            }
            for k in 0..4u32 {
                e.mem.set_f32(rig.floats + 4 * k, 7.0);
            }
            set_flags_of(e, &rig, &[5, 6]);
            args![rig.pose].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_pose_calculate_bone_model_space() {
        Diff::new(entry!(0x00cd_a180, object_ops::hkapose::hka_pose_calculate_bone_model_space(Ptr, i32) -> u32))

            .goes_by_address(&[0x00c6_6320]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
                store_vec(e, ONE_LANES, [1.0; 4]);
                store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
                store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
                e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
                e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, ALLOCATOR);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let l = Rc::clone(&log);
                e.register_double(QUATERNION_SET_MUL, move |e, a| {
                    l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                    let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                    store_vec(e, a[0], add4(p, q));
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    l.borrow_mut().push((MEM_COPY, a.to_vec()));
                    let data = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &data);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                    l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                    Ret {
                        eax: CHANGED_ANSWER,
                        ..Ret::default()
                    }
                });
                let rig = chain(e, &[2, 2, 2], [0, 1]);
                args![rig.pose, 2u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_pose_sync_model_space() {
        Diff::new(entry!(
            0x00cd_a340,
            object_ops::hkapose::hka_pose_sync_model_space(Ptr)
        ))
        .goes_by_address(&[0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
            e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log: Log = Rc::default();
            let l = Rc::clone(&log);
            e.register_double(QUATERNION_SET_MUL, move |e, a| {
                l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                store_vec(e, a[0], add4(p, q));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                Ret {
                    eax: CHANGED_ANSWER,
                    ..Ret::default()
                }
            });
            let rig = chain(e, &[3, 2, 6], [0, 1]);
            args![rig.pose].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_pose_access_synced_pose_model_space() {
        Diff::new(entry!(0x00cd_a4b0, object_ops::hkapose::hka_pose_access_synced_pose_model_space(Ptr) -> u32))

            .goes_by_address(&[0x00cd_a340,0x00cd_9fe0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
                store_vec(e, ONE_LANES, [1.0; 4]);
                store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
                store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
                e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
                e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, ALLOCATOR);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let l = Rc::clone(&log);
                e.register_double(QUATERNION_SET_MUL, move |e, a| {
                    l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                    let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                    store_vec(e, a[0], add4(p, q));
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    l.borrow_mut().push((MEM_COPY, a.to_vec()));
                    let data = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &data);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                    l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                    Ret {
                        eax: CHANGED_ANSWER,
                        ..Ret::default()
                    }
                });
                let rig = chain(e, &[2, 2, 2], [0, 1]);
                args![rig.pose].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn reference_translations_follow_the_parents_and_mark_the_bones() {
        Diff::new(entry!(
            0x00cd_a4c0,
            object_ops::hkapose::reference_translations_follow_the_parents_and_mark_the_bones(Ptr)
        ))
        .goes_by_address(&[0x00cd_a340])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
            e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log: Log = Rc::default();
            let l = Rc::clone(&log);
            e.register_double(QUATERNION_SET_MUL, move |e, a| {
                l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                store_vec(e, a[0], add4(p, q));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                Ret {
                    eax: CHANGED_ANSWER,
                    ..Ret::default()
                }
            });
            let _ = log;
            let rig = make_rig(e, &[NO_PARENT, 0, 1, NO_PARENT], &[1, 1, 0, 0], 0, [1, 1]);
            store_vec(e, rig.reference, [5.0, 6.0, 7.0, 8.0]);
            store_vec(e, rig.reference + 0x30, [1.0, 1.0, 1.0, 0.0]);
            for k in 0..4u32 {
                put_transform(e, rig.model + 0x30 * k, [-1.0; 4], IDENTITY, [1.0; 4]);
            }
            set_flags_of(e, &rig, &[0, 0, 0x18, 4]);
            args![rig.pose].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_bounding_box_folds_in_every_model_translation() {
        Diff::new(entry!(
            0x00cd_a610,
            object_ops::hkapose::the_bounding_box_folds_in_every_model_translation(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cd_a340])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
            e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log: Log = Rc::default();
            let l = Rc::clone(&log);
            e.register_double(QUATERNION_SET_MUL, move |e, a| {
                l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                store_vec(e, a[0], add4(p, q));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                Ret {
                    eax: CHANGED_ANSWER,
                    ..Ret::default()
                }
            });
            let _ = log;
            let rig = make_rig(e, &[NO_PARENT; 3], &[0; 3], 0, [1, 1]);
            let translations = [
                [1.0, 5.0, 3.0, 0.0],
                [-2.0, 7.0, 9.0, 0.0],
                [4.0, -1.0, 0.0, 1.0],
            ];
            for (k, t) in translations.into_iter().enumerate() {
                put_transform(e, rig.model + 0x30 * k as u32, t, IDENTITY, [1.0; 4]);
            }
            let out = e.mem.alloc(0x20);
            args![rig.pose, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_pose_sync_local_space() {
        Diff::new(entry!(
            0x00cd_a690,
            object_ops::hkapose::hka_pose_sync_local_space(Ptr)
        ))
        .goes_by_address(&[0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
            e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log: Log = Rc::default();
            let l = Rc::clone(&log);
            e.register_double(QUATERNION_SET_MUL, move |e, a| {
                l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                store_vec(e, a[0], add4(p, q));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                Ret {
                    eax: CHANGED_ANSWER,
                    ..Ret::default()
                }
            });
            let rig = local_rig(e, 1);
            args![rig.pose].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_pose_access_bone_local_space() {
        Diff::new(entry!(0x00cd_a8e0, object_ops::hkapose::hka_pose_access_bone_local_space(Ptr, i32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
                store_vec(e, ONE_LANES, [1.0; 4]);
                store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
                store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
                e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
                e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, ALLOCATOR);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let l = Rc::clone(&log);
                e.register_double(QUATERNION_SET_MUL, move |e, a| {
                    l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                    let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                    store_vec(e, a[0], add4(p, q));
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    l.borrow_mut().push((MEM_COPY, a.to_vec()));
                    let data = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &data);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                    l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                    Ret {
                        eax: CHANGED_ANSWER,
                        ..Ret::default()
                    }
                });
                let _ = log;
                let rig = chain(e, &[0, 0, 0], [1, 1]);
                args![rig.pose, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn accessing_a_bone_model_transform_marks_its_children_or_descendants() {
        Diff::new(entry!(0x00cd_ad80, object_ops::hkapose::accessing_a_bone_model_transform_marks_its_children_or_descendants(Ptr, i32, u32) -> u32))

            .goes_by_address(&[0x00cd_a180]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
                store_vec(e, ONE_LANES, [1.0; 4]);
                store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
                store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
                e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
                e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, ALLOCATOR);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let l = Rc::clone(&log);
                e.register_double(QUATERNION_SET_MUL, move |e, a| {
                    l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                    let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                    store_vec(e, a[0], add4(p, q));
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    l.borrow_mut().push((MEM_COPY, a.to_vec()));
                    let data = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &data);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                    l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                    Ret {
                        eax: CHANGED_ANSWER,
                        ..Ret::default()
                    }
                });
                let rig = make_rig(e, &[NO_PARENT, 0, 0, 1], &[0; 4], 0, [1, 1]);
                for k in 0..4u32 {
                    put_transform(
                        e,
                        rig.local + 0x30 * k,
                        [1.0 + k as f32, 0.0, 0.0, 0.0],
                        IDENTITY,
                        [1.0; 4],
                    );
                }
                put_transform(e, rig.model, [0.0; 4], IDENTITY, [1.0; 4]);
                set_flags_of(e, &rig, &[0, 2, 0, 0]);
                args![rig.pose, 0u32, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn sizing_a_pose_grows_the_arrays_and_zero_fills_the_slots() {
        Diff::new(entry!(
            0x00cd_b150,
            object_ops::hkapose::sizing_a_pose_grows_the_arrays_and_zero_fills_the_slots(
                Ptr, u32, u32, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00cd_9f10])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
            e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log: Log = Rc::default();
            let l = Rc::clone(&log);
            e.register_double(QUATERNION_SET_MUL, move |e, a| {
                l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                store_vec(e, a[0], add4(p, q));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                Ret {
                    eax: CHANGED_ANSWER,
                    ..Ret::default()
                }
            });
            let rig = make_rig(e, &[NO_PARENT, 0, 1], &[0; 3], 5, [1, 1]);

            e.mem.set_u32(rig.pose + 0x18, 6);
            e.mem.set_u32(rig.pose + 0x0c, 2);
            e.mem.set_u32(rig.pose + 0x24, 0);

            e.mem.set_u32(rig.pose + 0x34, 8);
            e.mem.set_u32(rig.pose + 0x30, 2);
            for k in 0..8u32 {
                e.mem.set_u32(rig.floats + 4 * k, 0x77);
            }
            let data = e.mem.alloc(0x90);
            let source = e.mem.alloc(4);
            e.mem.set_u32(source, data);
            args![rig.pose, 1u32, 0u32, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_pose_get_synced_pose_local_space() {
        Diff::new(entry!(0x00cd_b290, object_ops::hkapose::hka_pose_get_synced_pose_local_space(Ptr) -> u32))

            .goes_by_address(&[0x00cd_a690]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
                store_vec(e, ONE_LANES, [1.0; 4]);
                store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
                store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
                e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
                e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, ALLOCATOR);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let l = Rc::clone(&log);
                e.register_double(QUATERNION_SET_MUL, move |e, a| {
                    l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                    let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                    store_vec(e, a[0], add4(p, q));
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    l.borrow_mut().push((MEM_COPY, a.to_vec()));
                    let data = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &data);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                    l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                    Ret {
                        eax: CHANGED_ANSWER,
                        ..Ret::default()
                    }
                });
                let _ = log;
                let rig = local_rig(e, 1);
                args![rig.pose].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkaragdollrigidbodycontroller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const KEY_FRAME_INITIALIZE: u32 = 0x00d6_b4b0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const CONSTANTS: [(u32, f32); 6] = [
        (0x0104_722c, 0.17),
        (0x0101_8180, 0.6),
        (0x0101_81bc, 0.05),
        (0x0104_f498, 1.4),
        (0x0105_3154, 1.8),
        (0x0101_e2bc, 0.1),
    ];
    const FREE: u32 = 0x00aa_0010;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn regrow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let data = e.mem.alloc(capacity * element);
        let size = e.mem.u32(array + 4);
        if size > 0 {
            let old = e.mem.bytes(e.mem.u32(array), size * element);
            e.mem.write(data, &old);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    const KEY_FRAME_APPLY: u32 = 0x00d6_b8e0;
    fn drive_rig(e: &mut Engine, allocator: u32, instance_bones: u32) -> Drive {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let controller = e.mem.alloc(0x50);
        let instance = e.mem.alloc(0x40);
        let skeleton = e.mem.alloc(0x40);
        e.mem.set_u32(instance + 0xc, instance_bones);
        e.mem.set_u32(instance + 0x2c, skeleton);
        e.mem.set_u32(skeleton + 0x1c, 3);
        e.mem.set_u32(controller, 0x7001);
        e.mem.set_u32(controller + 0xc, 0x6000);
        e.mem.set_u32(controller + 0x10, 2);
        e.mem.set_u32(controller + 0x18, 2);
        e.mem.set_u32(controller + 0x2c, 0x7002);
        e.mem.set_u32(controller + 0x38, instance);
        let transform = e.mem.alloc(0x30);
        for k in 0..12 {
            e.mem.set_u32(transform + 4 * k, 0x100 + k);
        }
        Drive {
            controller,

            transform,
            router,
        }
    }
    fn register_apply(e: &mut Engine, log: &Log, router: u32, scratch: u32) {
        let l = Rc::clone(log);
        e.register_double(KEY_FRAME_APPLY, move |e, a| {
            let mut seen = vec![a[0], a[2], a[3], a[4], e.mem.u32(router)];
            seen.extend((0..14).map(|k| e.mem.u32(a[1] + 4 * k)));
            let transforms = e.mem.u32(a[1] + 0x30);
            seen.extend((0..scratch).map(|k| e.mem.u32(transforms + 4 * k)));
            l.borrow_mut().push((KEY_FRAME_APPLY, seen));
            Ret::default()
        });
    }
    struct Drive {
        controller: u32,

        transform: u32,
        router: u32,
    }
    #[test]
    fn hka_ragdoll_rigid_body_controller_reinitialize() {
        Diff::new(entry!(0x00cd_b3e0, object_ops::hkaragdollrigidbodycontroller::hka_ragdoll_rigid_body_controller_reinitialize(Ptr)))

            .goes_by_address(&[0x00d6_b4b0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for (address, value) in CONSTANTS {
                    e.mem.set_f32(address, value);
                }
                e.mem.set_f32(0x0101_7870, 0.3);
                e.mem.set_f32(0x0102_1c9c, 0.02);
                let router = e.mem.alloc(0x20);
                let allocator = e.mem.alloc(8);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(allocator, vtable);
                e.mem.set_u32(vtable + 0x10, FREE);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                for address in [ADD_REFERENCE, REMOVE_REFERENCE, KEY_FRAME_INITIALIZE, FREE] {
                    let l = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        l.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let l = Rc::clone(&log);
                e.register_double(0x00c9_08c0, move |e, a| {
                    l.borrow_mut().push((0x00c9_08c0, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let (_log, _) = (log, allocator);
                let controller = e.mem.alloc(0x50);
                e.mem.set_u32(controller + 0x2c, 0x1234);
                args![controller].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_ragdoll_rigid_body_controller_drive_to_pose() {
        Diff::new(entry!(0x00cd_b7c0, object_ops::hkaragdollrigidbodycontroller::hka_ragdoll_rigid_body_controller_drive_to_pose(Ptr, f32, Ptr, Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for (address, value) in CONSTANTS {
                    e.mem.set_f32(address, value);
                }
                e.mem.set_f32(0x0101_7870, 0.3);
                e.mem.set_f32(0x0102_1c9c, 0.02);
                let router = e.mem.alloc(0x20);
                let allocator = e.mem.alloc(8);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(allocator, vtable);
                e.mem.set_u32(vtable + 0x10, FREE);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                for address in [ADD_REFERENCE, REMOVE_REFERENCE, KEY_FRAME_INITIALIZE, FREE] {
                    let l = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        l.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let l = Rc::clone(&log);
                e.register_double(0x00c9_08c0, move |e, a| {
                    l.borrow_mut().push((0x00c9_08c0, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });

                let rig = drive_rig(e, allocator, 3);
                register_apply(e, &log, rig.router, 0);
                args![rig.controller, 0.5f32, 0x5000u32, rig.transform, 0x7003u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_90_own_records_are_copied_where_flagged {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn own_records_are_copied_where_flagged() {
        Diff::new(entry!(0x00cd_d2d0, object_ops::support_90_own_records_are_copied_where_flagged::own_records_are_copied_where_flagged(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let object = e.mem.alloc(0x40);
                let flags = e.mem.alloc(0x20);
                for (i, flag) in [1u8, 0, 2, 0].into_iter().enumerate() {
                    e.mem.set_u8(flags + 8 * i as u32 + 4, flag);
                }
                e.mem.set_u32(object + 0x18, flags);
                e.mem.set_u32(object + 0x1c, 4);
                let records = e.mem.alloc(0x30 * 4);
                let other = e.mem.alloc(0x30 * 4);
                for i in 0..48 {
                    e.mem.set_u32(records + 4 * i, 0x1000 + i);
                    e.mem.set_u32(other + 4 * i, 0x2000 + i);
                }
                e.mem.set_u32(object + 0x24, records);

                args![object, other].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn explicit_source_records_are_copied_where_flagged() {
        Diff::new(entry!(0x00cd_d320, object_ops::support_90_own_records_are_copied_where_flagged::explicit_source_records_are_copied_where_flagged(Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let object = e.mem.alloc(0x40);
                let flags = e.mem.alloc(0x20);
                for (i, flag) in [1u8, 0, 2, 0].into_iter().enumerate() {
                    e.mem.set_u8(flags + 8 * i as u32 + 4, flag);
                }
                e.mem.set_u32(object + 0x18, flags);
                e.mem.set_u32(object + 0x1c, 4);
                let records = e.mem.alloc(0x30 * 4);
                let other = e.mem.alloc(0x30 * 4);
                for i in 0..48 {
                    e.mem.set_u32(records + 4 * i, 0x1000 + i);
                    e.mem.set_u32(other + 4 * i, 0x2000 + i);
                }
                e.mem.set_u32(object + 0x24, records);

                args![object, records, other].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_90_small_magnitudes_call_the_library_and_large_ones_clamp {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARC_FUNCTION: u32 = 0x00ec_9650;
    const ONE: u32 = 0x0101_2068;
    const OTHER_RESULT: u32 = 0x0101_6b78;
    const POSITIVE_RESULT: u32 = 0x0101_ff38;
    #[test]
    fn small_magnitudes_call_the_library_and_large_ones_clamp() {
        Diff::new(entry!(0x00ce_0c40, object_ops::support_90_small_magnitudes_call_the_library_and_large_ones_clamp::small_magnitudes_call_the_library_and_large_ones_clamp(f32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(ONE, 1.0);
                e.mem.set_u32(POSITIVE_RESULT, 0x3fc9_0fdb);
                e.mem.set_u32(OTHER_RESULT, 0xbfc9_0fdb);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&seen);
                e.register_double(ARC_FUNCTION, move |_, a| {
                    let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                    sink.borrow_mut().push(x);
                    Ret {
                        st0: x.asin(),
                        ..Ret::default()
                    }
                });
                args![0.5f32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_90_a_count_of_zero_moves_nothing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABSOLUTE_MASK: u32 = 0x0101_7d10;
    const ACTIVATE: u32 = 0x00c9_c1d0;
    const SET_POSITION_AND_ROTATION: u32 = 0x00ca_8860;
    const TOLERANCE: u32 = 0x0101_7d00;
    const VELOCITY_VECTOR: u32 = 0x0126_7e30;
    fn rig(e: &mut Engine, stored_a: [f32; 4], stored_b: [f32; 4]) -> (Log, u32, u32, u32) {
        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        for (address, name) in [
            (SET_POSITION_AND_ROTATION, "set"),
            (ACTIVATE, "activate"),
            (MOTION_SLOT_40, "slot40"),
            (MOTION_SLOT_44, "slot44"),
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        e.mem.set_f32(TOLERANCE, 0.001);
        for lane in 0..4 {
            e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
        }
        for (lane, value) in [1.0f32, 2.0, 3.0, 0.0].into_iter().enumerate() {
            e.mem.set_f32(VELOCITY_VECTOR + 4 * lane as u32, value);
        }
        let motion_vtable = e.mem.alloc(0x80);
        e.mem.set_u32(motion_vtable + 0x40, MOTION_SLOT_40);
        e.mem.set_u32(motion_vtable + 0x44, MOTION_SLOT_44);
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(body + 0xe0, motion_vtable);
        for lane in 0..4 {
            e.mem
                .set_f32(body + 0x1b0 + 4 * lane, stored_a[lane as usize]);
            e.mem
                .set_f32(body + 0x1c0 + 4 * lane, stored_b[lane as usize]);
        }
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 0x1c, 3);
        let bodies = e.mem.alloc(0x10);
        e.mem.set_u32(bodies + 4, body);
        let indices = e.mem.alloc(0x10);
        for (i, value) in [1i32, -1, 0].into_iter().enumerate() {
            e.mem.set_i32(indices + 4 * i as u32, value);
        }
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x2c, owner);
        e.mem.set_u32(this + 0x20, indices);
        e.mem.set_u32(this + 8, bodies);
        (log, this, body, bodies)
    }
    type Log = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    const MOTION_SLOT_40: u32 = 0x0900_0401;
    const MOTION_SLOT_44: u32 = 0x0900_0441;

    #[test]
    fn a_count_of_zero_moves_nothing() {
        Diff::new(entry!(
            0x00ce_1560,
            object_ops::support_90_a_count_of_zero_moves_nothing::a_count_of_zero_moves_nothing(
                Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_, this, _, _) = rig(e, [9.0; 4], [9.0; 4]);
            let owner = e.mem.u32(this + 0x2c);
            e.mem.set_u32(owner + 0x1c, 0);
            let transforms = e.mem.alloc(0x120);
            args![this, transforms].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkstream {
    use std::collections::VecDeque;
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    fn reserve_double(e: &mut Engine, log: &Calls) -> u32 {
        let block = e.mem.alloc(0x80);
        let reserved = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserved.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        block
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn scripted_stream(e: &mut Engine, reads: Vec<Vec<u8>>, log: &Calls) -> (u32, u32, Written) {
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(io + 8, READER);
        e.mem.set_u32(io + 0xc, WRITER);
        let queue = Rc::new(RefCell::new(VecDeque::from(reads)));
        let reader_log = Rc::clone(log);
        e.register_double(READER, move |e, a| {
            reader_log.borrow_mut().push((READER, a.to_vec()));
            let chunk = queue.borrow_mut().pop_front().expect("unexpected read");
            assert_eq!(chunk.len() as u32, a[2]);
            e.mem.write(a[1], &chunk);
            ret(a[2])
        });
        let written = Written::default();
        let sink = Rc::clone(&written);
        let writer_log = Rc::clone(log);
        e.register_double(WRITER, move |e, a| {
            writer_log.borrow_mut().push((WRITER, a.to_vec()));
            sink.borrow_mut().push(e.mem.bytes(a[1], a[2]));
            ret(a[2])
        });
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u8(stream + 0x1e4, 1);
        e.mem.set_u8(stream + 0x1e5, 1);
        (stream, io, written)
    }
    const READER: u32 = 0x0900_0008;
    const WRITER: u32 = 0x0900_000c;
    type Written = Rc<RefCell<Vec<Vec<u8>>>>;
    #[test]
    fn bhk_stream_load_binary_ov3() {
        Diff::new(
            entry!(0x00cf_1270, object_ops::bhkstream::bhk_stream_load_binary_ov3(u32, Ptr) -> u32),
        )
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);

            let log: Calls = Rc::default();
            let _data_block = reserve_double(e, &log);
            let mut reads = vec![4u32.to_le_bytes().to_vec()];
            reads.push((0x40..0x50).collect());
            reads.push(vec![0xa1, 0xa2, 0xa3, 0xa4]);
            let (stream, _io, _) = scripted_stream(e, reads, &log);
            e.mem.set_u32(stream + 4, 6);
            let out = e.mem.alloc(4);
            args![stream, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkpositionconstraintmotor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops::layouts::BhkPositionConstraintMotor;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_RTTI: u32 = 0x0126_8730;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn bhk_position_constraint_motor_get_viewer_strings() {
        Diff::new(entry!(0x00cf_4300, object_ops::bhkpositionconstraintmotor::bhk_position_constraint_motor_get_viewer_strings(Ptr<BhkPositionConstraintMotor>, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(CLASS_RTTI, 4);
                e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
                e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
                e.register(STRINGS_GROW, |_, _| Ret::default());
                let stored = Rc::new(RefCell::new(Vec::new()));
                let sink = stored.clone();
                e.register_double(STRINGS_SET_AT, move |e, a| {
                    sink.borrow_mut().push((a[1], e.mem.u32(a[2])));
                    Ret::default()
                });
                let strings = e.mem.alloc(0x10);
                e.mem.set_u16(strings + 8, 2);
                e.mem.set_u16(strings + 0xa, 2);
                e.mem.set_u16(strings + 0xe, 6);
                let word = e.tls() + 0x2b4;
                e.mem.set_u32(word, 0x42);
                args![0x5000u32, strings].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_21_runs_the_base_constructor_then_stores_the_vtable {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const BASE_CONSTRUCT: u32 = 0x00d8_6220;
    #[test]
    fn runs_the_base_constructor_then_stores_the_vtable() {
        Diff::new(entry!(0x00cf_45d0, object_ops::support_21_runs_the_base_constructor_then_stores_the_vtable::runs_the_base_constructor_then_stores_the_vtable(u32) -> u32))

            .goes_by_address(&[0x00d8_6220]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(BASE_CONSTRUCT, |e, a| {
                    e.mem.set_u32(a[0], 0x1111);
                    Ret::default()
                });
                let this = e.mem.alloc(0x20);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkspringdamperconstraintmotor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops::layouts::BhkSpringDamperConstraintMotor;
    use engine_typed::havok::{object_ops, HAVOK};
    const CLASS_RTTI: u32 = 0x0126_8740;
    const GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const SCOPE_WORD: u32 = 0x2b4;
    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
    #[test]
    fn bhk_spring_damper_constraint_motor_get_rtti() {
        Diff::new(entry!(0x00cf_45f0, object_ops::bhkspringdamperconstraintmotor::bhk_spring_damper_constraint_motor_get_rtti(Ptr<BhkSpringDamperConstraintMotor>) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                args![0x5000u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_spring_damper_constraint_motor_get_viewer_strings() {
        Diff::new(entry!(0x00cf_46e0, object_ops::bhkspringdamperconstraintmotor::bhk_spring_damper_constraint_motor_get_viewer_strings(Ptr<BhkSpringDamperConstraintMotor>, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(GET_VIEWER_STRING, |_, _| 0xa000u32.into_ret());
                e.register(STRING_ARRAY_SET_SIZE, |_, _| Ret::default());
                e.register(STRING_ARRAY_SET_AT, |e, a| {
                    let base = e.mem.u32(a[0] + 4);
                    let value = e.mem.u32(a[2]);
                    e.mem.set_u32(base + a[1] * 4, value);
                    Ret::default()
                });
                e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
                let strings = e.mem.alloc(0x10);
                let base = e.mem.alloc(0x40);
                e.mem.set_u32(strings + 4, base);
                e.mem.set_u16(strings + 8, 2);
                e.mem.set_u16(strings + 0xa, 2);
                e.mem.set_u16(strings + 0xe, 6);
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x42);
                args![0x5000u32, strings].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpbinaryaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ATTACH_ENTITY: u32 = 0x00c9_2bd0;
    const DETACH_ENTITY: u32 = 0x00c9_76a0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_ACTION_IMMEDIATELY: u32 = 0x00c9_7510;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const ENTITY_B: u32 = 0x1c;
    #[test]
    fn hkp_binary_action_entity_removed_callback() {
        Diff::new(entry!(
            0x00cf_4cc0,
            object_ops::hkpbinaryaction::hkp_binary_action_entity_removed_callback(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let allocator = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                REMOVE_ACTION_IMMEDIATELY,
                DETACH_ENTITY,
                ATTACH_ENTITY,
                STRING_PTR_CONSTRUCT,
                STRING_PTR_DESTRUCT,
                ARRAY_RESERVE_MORE,
            ] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let (_log, _) = (log, allocator);
            let action = e.mem.alloc(0x40);
            args![action, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_binary_action_set_entity_a() {
        Diff::new(entry!(
            0x00cf_4ce0,
            object_ops::hkpbinaryaction::hkp_binary_action_set_entity_a(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let allocator = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                REMOVE_ACTION_IMMEDIATELY,
                DETACH_ENTITY,
                ATTACH_ENTITY,
                STRING_PTR_CONSTRUCT,
                STRING_PTR_DESTRUCT,
                ARRAY_RESERVE_MORE,
            ] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let (_log, _) = (log, allocator);
            let action = e.mem.alloc(0x40);
            args![action, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_binary_action_set_entity_b() {
        Diff::new(entry!(
            0x00cf_4d30,
            object_ops::hkpbinaryaction::hkp_binary_action_set_entity_b(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let allocator = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                REMOVE_ACTION_IMMEDIATELY,
                DETACH_ENTITY,
                ATTACH_ENTITY,
                STRING_PTR_CONSTRUCT,
                STRING_PTR_DESTRUCT,
                ARRAY_RESERVE_MORE,
            ] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let (_log, _) = (log, allocator);
            let action = e.mem.alloc(0x40);
            args![action, 0x3000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_binary_action_get_entities() {
        Diff::new(entry!(
            0x00cf_4e30,
            object_ops::hkpbinaryaction::hkp_binary_action_get_entities(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let allocator = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                REMOVE_ACTION_IMMEDIATELY,
                DETACH_ENTITY,
                ATTACH_ENTITY,
                STRING_PTR_CONSTRUCT,
                STRING_PTR_DESTRUCT,
                ARRAY_RESERVE_MORE,
            ] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let (_log, _) = (log, allocator);
            let action = e.mem.alloc(0x40);
            e.mem.set_u32(action + ENTITY_B, 0x2000);
            let array = e.mem.alloc(0x10);
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, 1);
            e.mem.set_u32(array + 8, 4);
            e.mem.set_u32(data, 0xaaaa);
            args![action, array].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_90_container_thunk_resets_the_tables_and_frees_the_shape_block {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FREE_ARRAY_DOUBLE: u32 = 0x0900_0521;
    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0511;
    #[test]
    fn container_thunk_resets_the_tables_and_frees_the_shape_block() {
        Diff::new(entry!(0x00cf_57d0, object_ops::support_90_container_thunk_resets_the_tables_and_frees_the_shape_block::container_thunk_resets_the_tables_and_frees_the_shape_block(Ptr, u8) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 8, FREE_BLOCK_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(FREE_ARRAY_DOUBLE, move |_, a| {
                    sink.borrow_mut().extend([1, a[1], a[2]]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(FREE_BLOCK_DOUBLE, move |_, a| {
                    sink.borrow_mut().extend([2, a[1], a[2]]);
                    Ret::default()
                });
                let shape = e.mem.alloc(0x40);
                e.mem.set_u16(shape + 4, 0x38);
                args![shape + 0x10, 0xffff_fffeu32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn stores_the_vtables_and_frees_with_the_size() {
        Diff::new(entry!(0x00cf_57e0, object_ops::support_90_container_thunk_resets_the_tables_and_frees_the_shape_block::stores_the_vtables_and_frees_with_the_size(Ptr, u8) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let mut slots = [0u32; 4];
                slots[2] = 0x0f00_0008;
                e.put_vtable(0x0f00_1000, &slots);
                e.register(0x0f00_0008, |_, _| Ret::default());
                let allocator = e.mem.alloc(4);
                e.mem.set_u32(allocator, 0x0f00_1000);
                let router = e.mem.alloc(0x14);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());

                let this = e.mem.alloc(0x20);
                e.mem.set_u16(this + 4, 0x60);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkstatisticscollectorutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;
    const CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;
    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;
    const CLASS_GET_PARENT: u32 = 0x00d4_6d50;
    const CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;
    const COLLECTOR_ADD_STRING_PTR: u32 = 0x00d0_7030;
    const MEMBER_GET_CSTYLE_ARRAY_SIZE: u32 = 0x00d8_6940;
    const MEMBER_GET_STRUCT_CLASS: u32 = 0x00d8_6910;
    const MEMBER_GET_TYPE_PROPERTIES: u32 = 0x00d8_68a0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NAME_MEMBER: u32 = 0x0109_4398;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    const STRING_LEN: u32 = 0x00cb_10d0;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn class(e: &mut Engine, members: &[u32], parent: u32, size: u32, vtable: bool) -> u32 {
        let record = e.mem.alloc(0x20);
        let list = e.mem.alloc(4 * members.len().max(1) as u32);
        for (i, m) in members.iter().enumerate() {
            e.mem.set_u32(list + 4 * i as u32, *m);
        }
        e.mem.set_u32(record, members.len() as u32);
        e.mem.set_u32(record + 4, parent);
        e.mem.set_u32(record + 8, list);
        e.mem.set_u32(record + 0xc, size);
        e.mem.set_u8(record + 0x10, u8::from(vtable));
        record
    }
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }
    #[test]
    fn hk_statistics_collector_util_has_contents() {
        Diff::new(entry!(0x00cf_6170, object_ops::hkstatisticscollectorutil::hk_statistics_collector_util_has_contents(u32, u32) -> u32))

            .goes_by_address(&[0x00d4_6f70,0x00d4_6d50]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0109_4000, 0x1000);
                e.mem.set_cstr(NAME_MEMBER, b"name");
                e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |e, a| {
                    answer(e.mem.u32(a[0]))
                });
                e.register(CLASS_GET_DECLARED_MEMBER, |e, a| {
                    let members = e.mem.u32(a[0] + 8);
                    answer(e.mem.u32(members + 4 * a[1]))
                });
                e.register(CLASS_GET_PARENT, |e, a| answer(e.mem.u32(a[0] + 4)));
                e.register(CLASS_GET_OBJECT_SIZE, |e, a| answer(e.mem.u32(a[0] + 0xc)));
                e.register(CLASS_HAS_VTABLE, |e, a| {
                    let flag = e.mem.u8(a[0] + 0x10);
                    e.mem.set_u8(a[1], flag);
                    answer(a[1])
                });
                e.register(MEMBER_GET_STRUCT_CLASS, |e, a| {
                    answer(e.mem.u32(a[0] + 0x14))
                });
                e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                    answer(e.mem.u32(a[0] + 0x18))
                });

                let properties = e.mem.alloc(0x400);
                for kind in 0..0x40u32 {
                    let record = properties + 0x10 * kind;
                    e.mem.set_u8(record, kind as u8);
                    e.mem.set_u16(record + 8, if kind == 0x19 { 0 } else { 4 });
                }
                e.register_double(MEMBER_GET_TYPE_PROPERTIES, move |_, a| {
                    answer(properties + 0x10 * a[0])
                });
                e.register(STRING_LEN, |e, a| answer(e.mem.cstr(a[0]).len() as u32));
                e.register(STRING_COMPARE, |e, a| {
                    answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
                });
                let log: Log = Rc::new(RefCell::new(Vec::new()));

                let mut slots = Vec::new();
                for slot in [0xcu32, 0x10, 0x14, 0x18, 0x1c] {
                    let l = Rc::clone(&log);
                    e.register_double(0x0e00_0000 + slot, move |_, a| {
                        l.borrow_mut().push((slot, a[1..].to_vec()));
                        Ret::default()
                    });
                    slots.push((slot, 0x0e00_0000 + slot));
                }
                let collector = object_with_slots(e, &slots);
                let l = Rc::clone(&log);
                e.register_double(COLLECTOR_ADD_STRING_PTR, move |_, a| {
                    l.borrow_mut().push((0xffff, a[1..].to_vec()));
                    Ret::default()
                });

                let l = Rc::clone(&log);
                e.register_double(0x0e10_002c, move |_, a| {
                    l.borrow_mut().push((0x2c, a[1..].to_vec()));
                    answer(a[2] + 0x10)
                });
                let allocator = object_with_slots(e, &[(0x2c, 0x0e10_002c)]);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
                let (_, _) = (log, collector);
                let out = e.mem.alloc(4);
                let empty = class(e, &[], 0, 8, false);
                args![out, empty].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hksingleton {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const ADD_REFERENCE_LOCK_UNCHECKED: u32 = 0x00c9_03a0;
    const REMOVE_REFERENCE_LOCK_UNCHECKED: u32 = 0x00c9_03b0;
    const STRING_MAP_CONSTRUCTOR: u32 = 0x00d8_7790;
    const STRING_MAP_DESTRUCTOR: u32 = 0x00d8_77d0;
    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
    fn node(e: &mut Engine, name: &str, next: u32, value: u32) -> (u32, u32) {
        let text = e.mem.alloc(name.len() as u32 + 1);
        e.mem.set_cstr(text, name.as_bytes());
        let variable = e.mem.alloc(4);
        e.mem.set_u32(variable, value);
        let node = e.mem.alloc(0x10);
        e.mem.set_u32(node, text);
        e.mem.set_u32(node + 8, next);
        e.mem.set_u32(node + 0xc, variable);
        (node, variable)
    }
    #[test]
    fn hk_singleton_init_node_populate() {
        Diff::new(entry!(
            0x00cf_6a00,
            object_ops::hksingleton::hk_singleton_init_node_populate(u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let map: Rc<RefCell<HashMap<Vec<u8>, u32>>> = Rc::new(RefCell::new(HashMap::new()));
            e.register(STRING_MAP_CONSTRUCTOR, |_, _| Ret::default());
            e.register(STRING_MAP_DESTRUCTOR, |_, _| Ret::default());
            let inserts = Rc::clone(&map);
            e.register_double(STRING_MAP_INSERT, move |e, a| {
                let key = e.mem.cstr(a[1]);
                inserts.borrow_mut().insert(key, a[2]);
                Ret::default()
            });
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |e, a| {
                let key = e.mem.cstr(a[1]);
                Ret {
                    eax: map.borrow().get(&key).copied().unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            e.register(ADD_REFERENCE_LOCK_UNCHECKED, |_, _| Ret::default());
            e.register(REMOVE_REFERENCE_LOCK_UNCHECKED, |_, _| Ret::default());

            let (stream_source, _) = node(e, "stream", 0, 0);
            let (memory_source, _) = node(e, "memory", stream_source, 0x5001);

            let (unknown, _unknown_variable) = node(e, "unknown", 0, 0x7777);
            let (stream, _stream_variable) = node(e, "stream", unknown, 0x6666);
            let (memory, _memory_variable) = node(e, "memory", stream, 0);

            let _frame = e.next_stack_local(0x18);
            args![memory, memory_source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_singleton_init_node_depopulate() {
        Diff::new(entry!(
            0x00cf_6a90,
            object_ops::hksingleton::hk_singleton_init_node_depopulate(u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let map: Rc<RefCell<HashMap<Vec<u8>, u32>>> = Rc::new(RefCell::new(HashMap::new()));
            e.register(STRING_MAP_CONSTRUCTOR, |_, _| Ret::default());
            e.register(STRING_MAP_DESTRUCTOR, |_, _| Ret::default());
            let inserts = Rc::clone(&map);
            e.register_double(STRING_MAP_INSERT, move |e, a| {
                let key = e.mem.cstr(a[1]);
                inserts.borrow_mut().insert(key, a[2]);
                Ret::default()
            });
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |e, a| {
                let key = e.mem.cstr(a[1]);
                Ret {
                    eax: map.borrow().get(&key).copied().unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            e.register(ADD_REFERENCE_LOCK_UNCHECKED, |_, _| Ret::default());
            e.register(REMOVE_REFERENCE_LOCK_UNCHECKED, |_, _| Ret::default());

            let (memory_source, _) = node(e, "memory", 0, 0x1);
            let (stream_source, _) = node(e, "stream", memory_source, 0x2);

            let (unknown, _unknown_variable) = node(e, "unknown", 0, 0x7777);
            let (stream, _stream_variable) = node(e, "stream", unknown, 0);
            let (memory, _memory_variable) = node(e, "memory", stream, 0x5001);

            let _frame = e.next_stack_local(0x18);
            args![memory, stream_source].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_91_first_marker_sets_the_owner_by_mode {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CRITICAL_SECTION: u32 = 0x0126_8794;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const THREAD_TOKEN: u32 = 0x00d8_7a40;
    const SECTION: u32 = 0x0222_2000;
    fn set(e: &mut Engine, marker: u32, owner: u32, count: u16, marks: u16) {
        e.mem.set_u32(marker, owner);
        e.mem.set_u16(marker + 4, count);
        e.mem.set_u16(marker + 6, marks);
    }
    #[test]
    fn first_marker_sets_the_owner_by_mode() {
        Diff::new(entry!(0x00cf_6b50, object_ops::support_91_first_marker_sets_the_owner_by_mode::first_marker_sets_the_owner_by_mode(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                e.set_global(CRITICAL_SECTION, SECTION);
                let log = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&log);
                e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
                    sink.borrow_mut().push(("enter", a[0]));
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
                    sink.borrow_mut().push(("leave", a[0]));
                    Ret::default()
                });
                e.register_double(THREAD_TOKEN, |_, _| Ret {
                    eax: 0x77,
                    ..Ret::default()
                });
                let marker = e.mem.alloc(0x10);

                set(e, marker, 0xffff_fff1, 2, 0b101);
                args![marker, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn take_marker_records_the_thread() {
        Diff::new(entry!(0x00cf_6bc0, object_ops::support_91_first_marker_sets_the_owner_by_mode::take_marker_records_the_thread(Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                e.set_global(CRITICAL_SECTION, SECTION);
                let log = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&log);
                e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
                    sink.borrow_mut().push(("enter", a[0]));
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
                    sink.borrow_mut().push(("leave", a[0]));
                    Ret::default()
                });
                e.register_double(THREAD_TOKEN, |_, _| Ret {
                    eax: 0x77,
                    ..Ret::default()
                });
                let marker = e.mem.alloc(0x10);

                set(e, marker, 0xffff_fff1, 0, 0b10);
                args![marker].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn ownership_check_compares_with_the_thread_token() {
        Diff::new(entry!(0x00cf_6c10, object_ops::support_91_first_marker_sets_the_owner_by_mode::ownership_check_compares_with_the_thread_token(Ptr) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                e.set_global(CRITICAL_SECTION, SECTION);
                let log = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&log);
                e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
                    sink.borrow_mut().push(("enter", a[0]));
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
                    sink.borrow_mut().push(("leave", a[0]));
                    Ret::default()
                });
                e.register_double(THREAD_TOKEN, |_, _| Ret {
                    eax: 0x77,
                    ..Ret::default()
                });
                let marker = e.mem.alloc(0x10);

                set(e, marker, 1, 0x8000, 0);
                args![marker].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn checks_are_toggled_by_bit_fifteen() {
        Diff::new(entry!(0x00cf_6d30, object_ops::support_91_first_marker_sets_the_owner_by_mode::checks_are_toggled_by_bit_fifteen(Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                e.set_global(CRITICAL_SECTION, SECTION);
                let log = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&log);
                e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
                    sink.borrow_mut().push(("enter", a[0]));
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
                    sink.borrow_mut().push(("leave", a[0]));
                    Ret::default()
                });
                e.register_double(THREAD_TOKEN, |_, _| Ret {
                    eax: 0x77,
                    ..Ret::default()
                });
                let marker = e.mem.alloc(0x10);
                let (_, marker) = (log, marker);
                set(e, marker, 9, 3, 1);
                args![marker].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpsimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const INVALIDATE_TIM_IN_AGENT: u32 = 0x00cf_dbe0;
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn log_double(e: &mut Engine, address: u32, log: &CallLog, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            answer.into_ret()
        });
    }
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn invalidates_the_time_of_impact_of_the_entry() {
        Diff::new(entry!(
            0x00cf_87a0,
            object_ops::hkpsimulation::invalidates_the_time_of_impact_of_the_entry(
                u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let room: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let stream = e.mem.alloc(0x200);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem
                .set_u32(stream + 0xc, stream + 0x20 + 0x10 + room * 12);
            e.set_global(PROFILE_SLOT, 3u32);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            let _ = stream;
            let log: CallLog = Rc::new(RefCell::new(Vec::new()));
            log_double(e, INVALIDATE_TIM_IN_AGENT, &log, 0);

            args![0x0e00_0000u32, 0x1000u32, 0x2000u32, 0x3000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_91_two_mirrored_entries_are_replaced_with_reference_counting {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    type Log = Rc<RefCell<Vec<(&'static str, u32)>>>;
    #[test]
    fn two_mirrored_entries_are_replaced_with_reference_counting() {
        Diff::new(entry!(0x00cf_b1f0, object_ops::support_91_two_mirrored_entries_are_replaced_with_reference_counting::two_mirrored_entries_are_replaced_with_reference_counting(Ptr, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&log);
                e.register_double(ADD_REFERENCE, move |_, a| {
                    sink.borrow_mut().push(("add", a[0]));
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(REMOVE_REFERENCE, move |_, a| {
                    sink.borrow_mut().push(("remove", a[0]));
                    Ret::default()
                });
                let this = e.mem.alloc(0x1e30);
                for slot in 0..64 {
                    e.mem.set_u32(this + 0xc + 4 * slot, 0x1000 + slot);
                }

                args![this, 0x77u32, 2u32, 5u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpworldmemoryutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;
    const GET_MEM_USAGE_FOR_INTEGRATION: u32 = 0x00c9_2b50;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SPLIT_SIMULATION_ISLAND: u32 = 0x00cb_6e70;
    const WORLD_LOCK_ENTER: u32 = 0x00c9_1180;
    const WORLD_LOCK_LEAVE: u32 = 0x00c9_1190;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    fn memory(e: &mut Engine, log: &Log, answers: Vec<bool>, allocator_ok: bool) -> u32 {
        let router = e.mem.alloc(0x20);
        let checker = e.mem.alloc(0x10);
        let checker_table = e.mem.alloc(0x40);
        e.mem.set_u32(checker, checker_table);
        e.mem.set_u32(checker_table + 0x20, SLOT_BASE + 0x20);
        e.mem.set_u32(router + 0x18, checker);
        let allocator = e.mem.alloc(0x10);
        let allocator_table = e.mem.alloc(0x40);
        e.mem.set_u32(allocator, allocator_table);
        e.mem.set_u32(allocator_table + 0x24, SLOT_BASE + 0x24);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let mut answers: VecDeque<bool> = answers.into();
        let sink = Rc::clone(log);
        e.register_double(SLOT_BASE + 0x20, move |_, a| {
            sink.borrow_mut().push((SLOT_BASE + 0x20, a.to_vec()));
            let answer = if answers.len() > 1 {
                answers.pop_front().unwrap()
            } else {
                answers[0]
            };
            Ret {
                eax: answer as u32,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(log);
        e.register_double(SLOT_BASE + 0x24, move |_, a| {
            sink.borrow_mut().push((SLOT_BASE + 0x24, a.to_vec()));
            Ret {
                eax: allocator_ok as u32,
                ..Ret::default()
            }
        });
        router
    }
    fn usages(e: &mut Engine, log: &Log, usages: Vec<[u32; 3]>) {
        let mut usages: VecDeque<[u32; 3]> = usages.into();
        let sink = Rc::clone(log);
        e.register_double(GET_MEM_USAGE_FOR_INTEGRATION, move |e, a| {
            sink.borrow_mut()
                .push((GET_MEM_USAGE_FOR_INTEGRATION, a.to_vec()));
            let usage = if usages.len() > 1 {
                usages.pop_front().unwrap()
            } else {
                usages[0]
            };
            for (i, word) in usage.iter().enumerate() {
                e.mem.set_u32(a[1] + 4 * i as u32, *word);
            }
            Ret::default()
        });
    }
    const SLOT_BASE: u32 = 0x0900_0000;

    const GET_MEMORY_WATCH_DOG: u32 = 0x00c9_3570;
    #[test]
    fn hkp_world_memory_util_check_memory_for_integration() {
        Diff::new(entry!(
            0x00d0_1bc0,
            object_ops::hkpworldmemoryutil::hkp_world_memory_util_check_memory_for_integration(Ptr)
        ))
        .goes_by_address(&[0x00c9_1180, 0x00c9_2b50, 0x00c8_5750, 0x00c9_1190])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let mode: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let world = e.mem.alloc(0x100);
            let simulation = e.mem.alloc(0x40);
            e.mem.set_u32(world + 8, simulation);
            e.mem.set_u32(world + 0xb4, 0x55);
            e.mem.set_u32(simulation + 0x28, mode);
            log_callees(
                e,
                &log,
                &[WORLD_LOCK_ENTER, WORLD_LOCK_LEAVE, SPLIT_SIMULATION_ISLAND],
            );

            memory(e, &log, vec![true], true);
            usages(e, &log, vec![[0x300, 0, 0x7000]]);
            args![world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn runs_the_simulation_steps_the_mode_asks_for() {
        Diff::new(entry!(0x00d0_1ce0, object_ops::hkpworldmemoryutil::runs_the_simulation_steps_the_mode_asks_for(Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let mode: u32 = 0;

                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let world = e.mem.alloc(0x100);
                let simulation = e.mem.alloc(0x40);
                e.mem.set_u32(world + 8, simulation);
                e.mem.set_u32(world + 0xb4, 0x55);
                e.mem.set_u32(simulation + 0x28, mode);
                log_callees(
                    e,
                    &log,
                    &[WORLD_LOCK_ENTER, WORLD_LOCK_LEAVE, SPLIT_SIMULATION_ISLAND],
                );

                let simulation = e.mem.u32(world + 8);
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(simulation, table);
                e.mem.set_u32(table + 0x14, SLOT_BASE + 0x14);
                e.mem.set_u32(table + 0x18, SLOT_BASE + 0x18);
                let sink = Rc::clone(&log);
                e.register_double(SLOT_BASE + 0x14, move |_, a| {
                    sink.borrow_mut().push((SLOT_BASE + 0x14, a.to_vec()));
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(SLOT_BASE + 0x18, move |_, a| {
                    sink.borrow_mut().push((SLOT_BASE + 0x18, a.to_vec()));
                    Ret {
                        eax: 0x77,
                        ..Ret::default()
                    }
                });
                args![world].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_world_memory_util_try_to_recover_from_memory_errors() {
        Diff::new(entry!(
            0x00d0_1df0,
            object_ops::hkpworldmemoryutil::hkp_world_memory_util_try_to_recover_from_memory_errors(
                Ptr
            )
        ))
        .goes_by_address(&[0x00c9_3570])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let mode: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let world = e.mem.alloc(0x100);
            let simulation = e.mem.alloc(0x40);
            e.mem.set_u32(world + 8, simulation);
            e.mem.set_u32(world + 0xb4, 0x55);
            e.mem.set_u32(simulation + 0x28, mode);
            log_callees(
                e,
                &log,
                &[WORLD_LOCK_ENTER, WORLD_LOCK_LEAVE, SPLIT_SIMULATION_ISLAND],
            );

            e.register(GET_MEMORY_WATCH_DOG, |_, _| Ret::default());
            args![world].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmultithreadedsimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    #[test]
    fn mt_entity_entity_broad_phase_listener_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d0_4300, object_ops::hkpmultithreadedsimulation::mt_entity_entity_broad_phase_listener_scalar_deleting_destructor(Ptr, u8) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(OPERATOR_DELETE, |_, _| Ret::default());
                let listener = e.mem.alloc(0x10);

                args![listener, 0xfeu32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkjobqueue {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn jumps_to_hook_a_of_the_jobs_type() {
        Diff::new(entry!(0x00d0_4550, object_ops::hkjobqueue::jumps_to_hook_a_of_the_jobs_type(Ptr, u32, Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let job_type: u32 = 3;

                let queue = e.mem.alloc(0x200);
                let job = e.mem.alloc(0x80);
                e.mem.set_u8(job + 1, job_type as u8);
                e.mem.set_u32(queue + 0xf8 + 16 * job_type, 0x0900_0201);
                e.mem.set_u32(queue + 0xfc + 16 * job_type, 0x0900_0202);
                e.register(0x0900_0201, |_, _| Ret {
                    eax: 42,
                    ..Ret::default()
                });
                e.register(0x0900_0202, |_, _| Ret {
                    eax: 43,
                    ..Ret::default()
                });


                args![queue, 0x1111u32, job, 0x2222u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn jumps_to_hook_b_of_the_jobs_type() {
        Diff::new(entry!(0x00d0_4570, object_ops::hkjobqueue::jumps_to_hook_b_of_the_jobs_type(Ptr, u32, Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let job_type: u32 = 5;

                let queue = e.mem.alloc(0x200);
                let job = e.mem.alloc(0x80);
                e.mem.set_u8(job + 1, job_type as u8);
                e.mem.set_u32(queue + 0xf8 + 16 * job_type, 0x0900_0201);
                e.mem.set_u32(queue + 0xfc + 16 * job_type, 0x0900_0202);
                e.register(0x0900_0201, |_, _| Ret {
                    eax: 42,
                    ..Ret::default()
                });
                e.register(0x0900_0202, |_, _| Ret {
                    eax: 43,
                    ..Ret::default()
                });


                args![queue, 0x1111u32, job, 0x2222u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_91_the_first_non_zero_answer_is_returned {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const FIRST_SLOT_DOUBLE: u32 = 0x0900_0501;
    const SECOND_SLOT_DOUBLE: u32 = 0x0900_0511;
    #[test]
    fn the_first_non_zero_answer_is_returned() {
        Diff::new(entry!(0x00d0_6d50, object_ops::support_91_the_first_non_zero_answer_is_returned::the_first_non_zero_answer_is_returned(Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let first: u32 = 5;
                let second: u32 = 6;
                let has_next: bool = true;

                let log = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&log);
                e.register_double(FIRST_SLOT_DOUBLE, move |_, a| {
                    sink.borrow_mut().push((1, a.to_vec()));
                    Ret {
                        eax: first,
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(SECOND_SLOT_DOUBLE, move |_, a| {
                    sink.borrow_mut().push((2, a.to_vec()));
                    Ret {
                        eax: second,
                        ..Ret::default()
                    }
                });
                let object_vtable = e.mem.alloc(0x10);
                e.mem.set_u32(object_vtable + 4, FIRST_SLOT_DOUBLE);
                let object = e.mem.alloc(0x10);
                e.mem.set_u32(object, object_vtable);
                let next_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(next_vtable + 0x10, SECOND_SLOT_DOUBLE);
                let next = e.mem.alloc(0x10);
                e.mem.set_u32(next, next_vtable);
                let this = e.mem.alloc(0x20);
                if has_next {
                    e.mem.set_u32(this + 0xc, next);
                }
                let (this, _, _log) = (this, object, log);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_91_query_builds_the_records_and_runs_both_casts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_HOLDER: u32 = 0x00d9_a040;
    const CAST_AT_COLLIDABLE: u32 = 0x00d9_8ca0;
    const CAST_IN_WORLD: u32 = 0x00d1_bd00;
    type Seen = Rc<RefCell<Vec<(&'static str, Vec<u32>, Vec<u32>)>>>;
    fn object(e: &mut Engine, collidable: u32, flag: u8) -> u32 {
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, 0x5555);
        e.mem.set_u32(this + 0x10, collidable);
        e.mem.set_u8(this + 0x24, flag);
        this
    }
    fn words(e: &Engine, at: u32, offsets: &[u32]) -> Vec<u32> {
        offsets
            .iter()
            .map(|offset| e.mem.u32(at + offset))
            .collect()
    }
    #[test]
    fn query_builds_the_records_and_runs_both_casts() {
        Diff::new(entry!(0x00d0_8420, object_ops::support_91_query_builds_the_records_and_runs_both_casts::query_builds_the_records_and_runs_both_casts(Ptr, u32, u32, u32)))

            .goes_by_address(&[0x00d9_a040]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let seen: Seen = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&seen);
                e.register_double(BUILD_HOLDER, move |_, a| {
                    sink.borrow_mut().push(("holder", a.to_vec(), vec![]));
                    Ret::default()
                });
                let sink = Rc::clone(&seen);
                e.register_double(CAST_AT_COLLIDABLE, move |e, a| {
                    let request = a[4];
                    let vectors = e.mem.u32(request + 0x10);
                    let mut record = words(e, request, &[0, 4, 8, 0xc, 0x14]);
                    record.push(vectors - request);
                    record.extend(words(e, vectors, &[0x10, 0x14, 0x20, 0x40, 0x50]));
                    sink.borrow_mut().push(("cast", a.to_vec(), record));
                    Ret::default()
                });
                let sink = Rc::clone(&seen);
                e.register_double(CAST_IN_WORLD, move |e, a| {
                    let table = a[3];

                    let mut record =
                        words(e, table, &[4, 8, 0xc, 0x14, 0x2c, 0x30, 0x3c, 0x5c, 0x6c]);
                    let vectors = e.mem.u32(table + 0x10);
                    record.push(vectors - table);
                    sink.borrow_mut().push(("world", a.to_vec(), record));
                    Ret::default()
                });
                let this = object(e, 0x7777, 1);
                args![this, 0x1000u32, 0x2000u32, 0x3000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_adds_an_agent_when_the_pair_table_says_so {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const ADD_AGENT: u32 = 0x00cc_0f40;
    #[test]
    fn adds_an_agent_when_the_pair_table_says_so() {
        Diff::new(entry!(0x00d1_0800, object_ops::support_92_adds_an_agent_when_the_pair_table_says_so::adds_an_agent_when_the_pair_table_says_so(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0200_0000, 0x4000);

                let table = 0x0200_0000;
                e.mem.set_u8(table + 0x1bb0 + 20 + 3, 2);
                e.mem.set_u32(table + 0x1c30 + 0x80, 0xfeed);
                let input = e.mem.alloc(0x40);
                e.mem.set_u32(input, table);
                let world = e.mem.alloc(0x100);
                e.mem.set_u32(world + 0x78, input);
                let this = e.mem.alloc(0x10);
                e.mem.set_u32(this + 4, world);

                let mut collidables = [0u32; 2];
                let mut handles = [0u32; 2];
                for (i, type_byte) in [2i8, 3].into_iter().enumerate() {
                    let block = e.mem.alloc(0x40);
                    e.mem.set_i8(block + 5, 8);
                    e.mem.set_i8(block + 8 + 0x1a, type_byte);
                    handles[i] = block;
                    collidables[i] = block + 8;
                }
                let pair = e.mem.alloc(8);
                e.mem.set_u32(pair, handles[0]);
                e.mem.set_u32(pair + 4, handles[1]);
                e.register(ADD_AGENT, |_, _| Ret::default());

                args![this, pair].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_hands_the_object_to_the_callee {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn hands_the_object_to_the_callee() {
        Diff::new(entry!(0x00d1_f1c0, object_ops::support_92_hands_the_object_to_the_callee::hands_the_object_to_the_callee(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(0x00c9_d340, |_, _| Ret {
                    eax: 0x55,
                    ..Ret::default()
                });
                let object = e.mem.alloc(0x40);

                args![object].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpshapecontainer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const FIRST_KEY: u32 = 0x0200_0100;
    const NEXT_KEY: u32 = 0x0200_0104;
    const VTABLE: u32 = 0x0200_0000;
    #[test]
    fn hkp_shape_container_get_num_child_shapes() {
        Diff::new(entry!(0x00d1_f1e0, object_ops::hkpshapecontainer::hkp_shape_container_get_num_child_shapes(Ptr) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.put_vtable(VTABLE, &[0, 0, FIRST_KEY, NEXT_KEY]);

                e.register(FIRST_KEY, |_, _| 5u32.into_ret());
                e.register(NEXT_KEY, |_, a| {
                    let next = match a[1] {
                        5 => 9u32,
                        9 => 2,
                        _ => u32::MAX,
                    };
                    next.into_ret()
                });
                let container = e.mem.alloc(8);
                e.mem.set_u32(container, VTABLE);
                args![container].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_copies_the_source_and_fills_the_array_with_ones {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_reserve(e: &mut Engine) -> u32 {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0x7777);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let buffer = e.mem.alloc(0x100);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2] | 0x8000_0000);
            Ret::default()
        });
        buffer
    }
    #[test]
    fn copies_the_source_and_fills_the_array_with_ones() {
        Diff::new(entry!(0x00d1_fa50, object_ops::support_92_copies_the_source_and_fills_the_array_with_ones::copies_the_source_and_fills_the_array_with_ones(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00c8_5750,0x00c9_08c0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let _buffer = install_reserve(e);
                let owner = e.mem.alloc(0x40);
                e.mem.set_u32(owner + 0x1c, 3);
                let source = e.mem.alloc(0x10);
                e.mem.set_u32(source, owner);
                e.mem.set_u32(source + 4, 0x2222);
                e.mem.set_u32(source + 8, 0x3333);
                let this = e.mem.alloc(0x30);
                e.mem.set_u8(this + 0x24, 1);

                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_thin_box_motion_constructor_sets_vtable_and_type {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const BOX_MOTION_CONSTRUCT: u32 = 0x00d1_e690;
    #[test]
    fn thin_box_motion_constructor_sets_vtable_and_type() {
        Diff::new(entry!(0x00d2_1930, object_ops::support_92_thin_box_motion_constructor_sets_vtable_and_type::thin_box_motion_constructor_sets_vtable_and_type(Ptr, u32, u32) -> Ptr))

            .goes_by_address(&[0x00d1_e690]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(BOX_MOTION_CONSTRUCT, |e, a| {
                    e.mem.set_u8(a[0] + 8, 3);
                    a[0].into_ret()
                });
                let motion = e.mem.alloc(0x100);
                args![motion, 0x11u32, 0x22u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdisplaycapsule {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const CREATE_CAPSULE_GEOMETRY: u32 = 0x00da_16d0;
    fn dirty_capsule(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x90);
        for offset in (0..0x90).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    #[test]
    fn hk_display_capsule_build_geometry() {
        Diff::new(entry!(
            0x00d2_2d70,
            object_ops::hkdisplaycapsule::hk_display_capsule_build_geometry(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(CREATE_CAPSULE_GEOMETRY, |_, _| Ret::default());

            let this = dirty_capsule(e);
            e.mem.set_f32(this + 0x80, 0.25);
            e.mem.set_u32(this + 0x84, 0x1111);
            e.mem.set_u32(this + 0x88, 0x2222);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_sizes_the_array_to_the_cell_triangles {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, 0x0900_0051);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x0900_0051, |_, _| Ret::default());
        allocator
    }
    fn install_shape(e: &mut Engine, width: u32, depth: u32) {
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0x10, width);
        e.mem.set_u32(shape + 0x14, depth);
        e.register_double(0x00d2_6450, move |_, _| Ret {
            eax: shape,
            ..Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            e.mem.set_u32(a[1] + 8, a[2] | 0x8000_0000);
            Ret::default()
        });
    }
    #[test]
    fn sizes_the_array_to_the_cell_triangles() {
        Diff::new(entry!(0x00d2_67c0, object_ops::support_92_sizes_the_array_to_the_cell_triangles::sizes_the_array_to_the_cell_triangles(Ptr, u32)))

            .goes_by_address(&[0x00d2_6450,0x00c8_5750,0x00c9_08c0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let _allocator = install_router(e);
                install_shape(e, 5, 4);
                let this = e.mem.alloc(0x40);

                args![this, 3u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmultisphereshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops::layouts::HkpMultiSphereShape;
    use engine_typed::havok::{object_ops, HAVOK};
    const REFERENCED_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
    const BOUND_MAX_START: u32 = 0x0104_e148;
    const BOUND_MIN_START: u32 = 0x0104_da48;
    const FOUR: u32 = 0x0101_db80;
    const HALF: u32 = 0x0101_1588;
    const ONES: u32 = 0x010e_c7f0;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const SPHERES: u32 = 0x20;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    type Vec4 = [f32; 4];
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }
    fn ray(e: &mut Engine, from: Vec4, to: Vec4) -> Ptr {
        let input = e.mem.alloc(0x20);
        store_vec(e, input, from);
        store_vec(e, input + 0x10, to);
        Ptr::new(input)
    }
    fn shape(e: &mut Engine, spheres: &[Vec4]) -> Ptr<HkpMultiSphereShape> {
        let this = e.new_object::<HkpMultiSphereShape>();
        e.set(
            this,
            HkpMultiSphereShape::m_numSpheres,
            spheres.len() as i32,
        );
        for (i, sphere) in spheres.iter().enumerate() {
            store_vec(e, this.addr() + SPHERES + 0x10 * i as u32, *sphere);
        }
        this
    }
    #[test]
    fn hkp_multi_sphere_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00d2_a600,
            object_ops::hkpmultisphereshape::hkp_multi_sphere_shape_calc_content_statistics(
                Ptr<HkpMultiSphereShape>,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00c9_0360])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(REFERENCED_OBJECT_CALC_CONTENT_STATISTICS, |_, _| {
                Ret::default()
            });

            args![0x1000u32, 0x2000u32, 0x3000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_multi_sphere_shape_cast_ray_with_collector_impl() {
        Diff::new(entry!(0x00d2_abe0, object_ops::hkpmultisphereshape::hkp_multi_sphere_shape_cast_ray_with_collector_impl(Ptr<HkpMultiSphereShape>, Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                store_vec(e, ONES, [1.0; 4]);
                e.set_global(BOUND_MIN_START, f32::from_bits(0x7f7f_ffee));
                e.set_global(BOUND_MAX_START, f32::from_bits(0xff7f_ffee));
                e.set_global(FOUR, 4.0f64);
                e.set_global(HALF, 0.5f64);

                profile_stream(e);
                let this = shape(e, &[[9.0, 0.0, 0.0, 1.0]]);
                let input = ray(e, [0.0, -5.0, 0.0, 0.0], [0.0, 5.0, 0.0, 0.0]);

                args![this, input, 0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_sets_the_buffer_and_swaps_the_separators {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;

    #[test]
    fn sets_the_buffer_and_swaps_the_separators() {
        Diff::new(entry!(0x00d2_b330, object_ops::support_92_sets_the_buffer_and_swaps_the_separators::sets_the_buffer_and_swaps_the_separators(u32, Ptr) -> u32))

            .goes_by_address(&[0x00d6_1840]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(0x00d6_1c10, |e, a| {
                    e.mem.set_u32(a[0], 0x0123_4560 + a[1]);
                    Ret::default()
                });
                e.register(0x00d6_1840, |_, _| Ret::default());
                let buffer = e.mem.alloc(0x10);

                args![7u32, buffer].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdefaulterror {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const FORMAT_INTO: u32 = 0x00cb_0f60;
    const GET_STACK_TRACE: u32 = 0x00da_2b20;
    const MAP_CLEAR: u32 = 0x00cb_1a60;
    const MAP_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_DESTRUCT: u32 = 0x00a2_9680;
    const MAP_ERASE: u32 = 0x00cb_1fb0;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PRINT_STACK_TRACE: u32 = 0x00da_2990;
    const REMOVE_REFERENCE: u32 = 0x00c9_03b0;
    const STACK_TRACER_CREATE: u32 = 0x00da_2bc0;
    const CALLBACK_DOUBLE: u32 = 0x0900_0021;
    const PRINTED_FREE_DOUBLE: u32 = 0x0900_0031;
    #[test]
    fn hk_default_error_is_enabled() {
        Diff::new(entry!(0x00d2_b3b0, object_ops::hkdefaulterror::hk_default_error_is_enabled(Ptr, Ptr, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_9000, 0x1000);

                e.map(0x010c_e000, 0x1000);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, PRINTED_FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                for address in [
                    MAP_GET_WITH_DEFAULT,
                    MAP_CLEAR,
                    MAP_INSERT,
                    MAP_ERASE,
                    MAP_RESERVE,
                    MAP_DEALLOCATE,
                    MAP_DESTRUCT,
                    FORMAT_INTO,
                    ARRAY_RESERVE_MORE,
                    STACK_TRACER_CREATE,
                    REMOVE_REFERENCE,
                    GET_STACK_TRACE,
                    PRINT_STACK_TRACE,
                    CALLBACK_DOUBLE,
                    PRINTED_FREE_DOUBLE,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });

                let _ = allocator;
                e.register(MAP_GET_WITH_DEFAULT, |_, a| Ret {
                    eax: u32::from(a[1] == 5),
                    ..Ret::default()
                });
                let this = e.mem.alloc(0x40);
                let out = e.mem.alloc(8);
                args![this, out, 5u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_default_error_enable_all() {
        Diff::new(entry!(
            0x00d2_b3d0,
            object_ops::hkdefaulterror::hk_default_error_enable_all(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_9000, 0x1000);

            e.map(0x010c_e000, 0x1000);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, PRINTED_FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            for address in [
                MAP_GET_WITH_DEFAULT,
                MAP_CLEAR,
                MAP_INSERT,
                MAP_ERASE,
                MAP_RESERVE,
                MAP_DEALLOCATE,
                MAP_DESTRUCT,
                FORMAT_INTO,
                ARRAY_RESERVE_MORE,
                STACK_TRACER_CREATE,
                REMOVE_REFERENCE,
                GET_STACK_TRACE,
                PRINT_STACK_TRACE,
                CALLBACK_DOUBLE,
                PRINTED_FREE_DOUBLE,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let _ = allocator;
            let this = e.mem.alloc(0x40);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_default_error_set_enabled() {
        Diff::new(entry!(
            0x00d2_b5c0,
            object_ops::hkdefaulterror::hk_default_error_set_enabled(Ptr, u32, u8)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_9000, 0x1000);

            e.map(0x010c_e000, 0x1000);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, PRINTED_FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            for address in [
                MAP_GET_WITH_DEFAULT,
                MAP_CLEAR,
                MAP_INSERT,
                MAP_ERASE,
                MAP_RESERVE,
                MAP_DEALLOCATE,
                MAP_DESTRUCT,
                FORMAT_INTO,
                ARRAY_RESERVE_MORE,
                STACK_TRACER_CREATE,
                REMOVE_REFERENCE,
                GET_STACK_TRACE,
                PRINT_STACK_TRACE,
                CALLBACK_DOUBLE,
                PRINTED_FREE_DOUBLE,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let this = e.mem.alloc(0x40);
            args![this, 0x1234u32, 0x100u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_default_error_section_begin() {
        Diff::new(entry!(
            0x00d2_b600,
            object_ops::hkdefaulterror::hk_default_error_section_begin(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_9000, 0x1000);

            e.map(0x010c_e000, 0x1000);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, PRINTED_FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            for address in [
                MAP_GET_WITH_DEFAULT,
                MAP_CLEAR,
                MAP_INSERT,
                MAP_ERASE,
                MAP_RESERVE,
                MAP_DEALLOCATE,
                MAP_DESTRUCT,
                FORMAT_INTO,
                ARRAY_RESERVE_MORE,
                STACK_TRACER_CREATE,
                REMOVE_REFERENCE,
                GET_STACK_TRACE,
                PRINT_STACK_TRACE,
                CALLBACK_DOUBLE,
                PRINTED_FREE_DOUBLE,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let this = e.mem.alloc(0x40);
            let data = e.mem.alloc(16);
            e.mem.set_u32(this + 0x14, data);
            e.mem.set_u32(this + 0x18, 1);
            e.mem.set_u32(this + 0x1c, 0x8000_0004);
            args![this, 0xabcdu32, 0x9999u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn construct_sets_up_the_handler() {
        Diff::new(entry!(0x00d2_b640, object_ops::hkdefaulterror::construct_sets_up_the_handler(Ptr, u32, u32) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_9000, 0x1000);

                e.map(0x010c_e000, 0x1000);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, PRINTED_FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                for address in [
                    MAP_GET_WITH_DEFAULT,
                    MAP_CLEAR,
                    MAP_INSERT,
                    MAP_ERASE,
                    MAP_RESERVE,
                    MAP_DEALLOCATE,
                    MAP_DESTRUCT,
                    FORMAT_INTO,
                    ARRAY_RESERVE_MORE,
                    STACK_TRACER_CREATE,
                    REMOVE_REFERENCE,
                    GET_STACK_TRACE,
                    PRINT_STACK_TRACE,
                    CALLBACK_DOUBLE,
                    PRINTED_FREE_DOUBLE,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });

                let this = e.mem.alloc(0x40);
                for offset in (0..0x28).step_by(4) {
                    e.mem.set_u32(this + offset, 0xdead_beef);
                }
                args![this, 0x1111u32, 0x2222u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hksocket {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const BSD_SOCKET_CONSTRUCTOR: u32 = 0x00da_30a0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn makes_a_socket_with_descriptor_minus_one() {
        Diff::new(entry!(0x00d2_b820, object_ops::hksocket::makes_a_socket_with_descriptor_minus_one() -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let allocator_vtable = e.mem.alloc(0x20);
                e.register_double(0x0c10_0004, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.mem.set_u32(allocator_vtable + 4, 0x0c10_0004);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, allocator_vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register(BSD_SOCKET_CONSTRUCTOR, |_, a| Ret {
                    eax: a[0] + 1,
                    ..Ret::default()
                });

                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkstdiostreamreader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const FREAD: u32 = 0x00ec_b3a8;
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const FOPEN: u32 = 0x00ec_9a47;
    #[test]
    fn hk_stdio_stream_reader_read() {
        Diff::new(entry!(0x00d2_bcd0, object_ops::hkstdiostreamreader::hk_stdio_stream_reader_read(Ptr, u32, u32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let results: &[(u32, u32)] = &[(FREAD, 5)];

                let calls: Calls = Rc::new(RefCell::new(Vec::new()));
                for (address, result) in results {
                    let (address, result) = (*address, *result);
                    let log = Rc::clone(&calls);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret {
                            eax: result,
                            ..Ret::default()
                        }
                    });
                }
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0xc, 0xf11e);
                e.mem.set_u8(this + 0x10, 1);

                args![this, 0x1000u32, 8u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_constructor_opens_the_file_and_records_whether_it_worked() {
        Diff::new(entry!(0x00d2_bd60, object_ops::hkstdiostreamreader::the_constructor_opens_the_file_and_records_whether_it_worked(Ptr, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let results: &[(u32, u32)] = &[(FOPEN, 0xf11e)];

                let calls: Calls = Rc::new(RefCell::new(Vec::new()));
                for (address, result) in results {
                    let (address, result) = (*address, *result);
                    let log = Rc::clone(&calls);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret {
                            eax: result,
                            ..Ret::default()
                        }
                    });
                }
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0xc, 0xf11e);
                e.mem.set_u8(this + 0x10, 1);
                let (_, _calls) = (this, calls);
                let this = e.mem.alloc(0x20);
                args![this, 0x7000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkmemutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const MEMSET: u32 = 0x00ec_61c0;
    #[test]
    fn hk_mem_util_mem_set() {
        Diff::new(
            entry!(0x00d2_cab0, object_ops::hkmemutil::hk_mem_util_mem_set(Ptr, i32, u32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(64);
            for i in 0..64 {
                e.mem.set_u8(block + i, i as u8);
            }
            e.register(MEMSET, |_, a| a[0].into_ret());
            args![block, -1i32, 24u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkcpujobthreadpool {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const API_GET_CURRENT_THREAD: u32 = 0x00fd_f120;
    const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;
    const API_SET_THREAD_IDEAL_PROCESSOR: u32 = 0x00fd_f12c;
    const API_TLS_GET_VALUE: u32 = 0x00fd_f044;
    const API_TLS_SET_VALUE: u32 = 0x00fd_f04c;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const JOB_QUEUE_PROCESS: u32 = 0x00d0_51b0;
    const MEMORY_INIT_THREAD: u32 = 0x00cb_b930;
    const MEMORY_QUIT_THREAD: u32 = 0x00cb_b990;
    const MEMORY_SYSTEM: u32 = 0x00cb_bfc0;
    const MONITOR_RESET: u32 = 0x00cb_0da0;
    const MONITOR_RESIZE: u32 = 0x00cb_0e50;
    const MONITOR_TLS_INDEX: u32 = 0x0126_835c;
    const ROUTER_CONSTRUCT: u32 = 0x00c8_5770;
    const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;
    const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;
    const SEMAPHORE_DESTRUCT: u32 = 0x00d0_4370;
    const SEMAPHORE_RELEASE: u32 = 0x00d0_4390;
    const SET_LOCK_MODE: u32 = 0x00c9_0410;
    const THREAD_CLOSE: u32 = 0x00d8_7920;
    const THREAD_CONSTRUCT: u32 = 0x00d8_7910;
    const THREAD_COUNT: u32 = 0x130;
    const THREAD_CREATE: u32 = 0x00d8_7940;
    const THREAD_DESTRUCT: u32 = 0x00d8_7a70;
    const THREAD_NUMBER_TLS_INDEX: u32 = 0x0126_87c8;
    fn pool_with(e: &mut Engine, count: u32) -> u32 {
        let pool = e.mem.alloc(POOL_BYTES);
        e.mem.set_u32(pool + THREAD_COUNT, count);
        pool
    }
    const POOL_BYTES: u32 = 0x150;
    fn worker_setup(e: &mut Engine) -> (u32, u32, u32, u32) {
        let pool = pool_with(e, 1);
        let r = pool + 8;
        e.mem.set_u32(r, pool + 0x128);
        e.mem.set_u32(r + 0x18, 1);
        e.mem.set_u32(r + 0x1c, 3);
        e.mem.set_u32(pool + 0x128, 0x2222);
        let stream = e.mem.alloc(8);
        e.mem.set_u32(stream, 0x100);
        e.mem.set_u32(stream + 4, 0x180);
        e.register_double(API_TLS_GET_VALUE, move |_, a| Ret {
            eax: if a[0] == 9 { stream } else { 0 },
            ..Ret::default()
        });
        e.register(API_GET_CURRENT_THREAD, |_, _| 0x55u32.into_ret());
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SYSTEM_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x10, SYSTEM_RELEASE_SLOT_DOUBLE);
        let system = e.mem.alloc(8);
        e.mem.set_u32(system, vtable);
        e.register_double(MEMORY_SYSTEM, move |_, _| Ret {
            eax: system,
            ..Ret::default()
        });
        e.register(SYSTEM_SLOT_DOUBLE, |_, _| Ret::default());
        e.register(SYSTEM_RELEASE_SLOT_DOUBLE, |_, _| Ret::default());
        (pool, r, stream, system)
    }
    const SYSTEM_RELEASE_SLOT_DOUBLE: u32 = 0x0900_0013;
    const SYSTEM_SLOT_DOUBLE: u32 = 0x0900_0012;
    #[test]
    fn hk_cpu_job_thread_pool_process_all_jobs() {
        Diff::new(entry!(
            0x00d2_cde0,
            object_ops::hkcpujobthreadpool::hk_cpu_job_thread_pool_process_all_jobs(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
            e.set_global(MONITOR_TLS_INDEX, 9u32);
            for address in [
                SEMAPHORE_CONSTRUCT,
                SEMAPHORE_DESTRUCT,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_RELEASE,
                THREAD_CONSTRUCT,
                THREAD_CLOSE,
                THREAD_CREATE,
                THREAD_DESTRUCT,
                SET_LOCK_MODE,
                JOB_QUEUE_PROCESS,
                ARRAY_RESERVE_MORE,
                ROUTER_CONSTRUCT,
                MEMORY_SYSTEM,
                MEMORY_INIT_THREAD,
                MEMORY_QUIT_THREAD,
                MONITOR_RESIZE,
                MONITOR_RESET,
                API_TLS_GET_VALUE,
                API_TLS_SET_VALUE,
                API_GET_SYSTEM_INFO,
                API_GET_CURRENT_THREAD,
                API_SET_THREAD_IDEAL_PROCESSOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let pool = pool_with(e, 3);
            args![pool, 0x1234u32, 0x9999u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_cpu_job_thread_pool_is_processing() {
        Diff::new(entry!(0x00d2_ce30, object_ops::hkcpujobthreadpool::hk_cpu_job_thread_pool_is_processing(Ptr) -> bool))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
                e.set_global(MONITOR_TLS_INDEX, 9u32);
                for address in [
                    SEMAPHORE_CONSTRUCT,
                    SEMAPHORE_DESTRUCT,
                    SEMAPHORE_ACQUIRE,
                    SEMAPHORE_RELEASE,
                    THREAD_CONSTRUCT,
                    THREAD_CLOSE,
                    THREAD_CREATE,
                    THREAD_DESTRUCT,
                    SET_LOCK_MODE,
                    JOB_QUEUE_PROCESS,
                    ARRAY_RESERVE_MORE,
                    ROUTER_CONSTRUCT,
                    MEMORY_SYSTEM,
                    MEMORY_INIT_THREAD,
                    MEMORY_QUIT_THREAD,
                    MONITOR_RESIZE,
                    MONITOR_RESET,
                    API_TLS_GET_VALUE,
                    API_TLS_SET_VALUE,
                    API_GET_SYSTEM_INFO,
                    API_GET_CURRENT_THREAD,
                    API_SET_THREAD_IDEAL_PROCESSOR,
                ] {
                    e.register(address, |_, _| Ret::default());
                }

                let pool = pool_with(e, 0);
                args![pool].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_cpu_job_thread_pool_get_num_threads() {
        Diff::new(entry!(0x00d2_ce40, object_ops::hkcpujobthreadpool::hk_cpu_job_thread_pool_get_num_threads(Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
                e.set_global(MONITOR_TLS_INDEX, 9u32);
                for address in [
                    SEMAPHORE_CONSTRUCT,
                    SEMAPHORE_DESTRUCT,
                    SEMAPHORE_ACQUIRE,
                    SEMAPHORE_RELEASE,
                    THREAD_CONSTRUCT,
                    THREAD_CLOSE,
                    THREAD_CREATE,
                    THREAD_DESTRUCT,
                    SET_LOCK_MODE,
                    JOB_QUEUE_PROCESS,
                    ARRAY_RESERVE_MORE,
                    ROUTER_CONSTRUCT,
                    MEMORY_SYSTEM,
                    MEMORY_INIT_THREAD,
                    MEMORY_QUIT_THREAD,
                    MONITOR_RESIZE,
                    MONITOR_RESET,
                    API_TLS_GET_VALUE,
                    API_TLS_SET_VALUE,
                    API_GET_SYSTEM_INFO,
                    API_GET_CURRENT_THREAD,
                    API_SET_THREAD_IDEAL_PROCESSOR,
                ] {
                    e.register(address, |_, _| Ret::default());
                }

                let pool = pool_with(e, 4);
                args![pool].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_cpu_job_thread_pool_clear_timer_data() {
        Diff::new(entry!(
            0x00d2_ced0,
            object_ops::hkcpujobthreadpool::hk_cpu_job_thread_pool_clear_timer_data(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
            e.set_global(MONITOR_TLS_INDEX, 9u32);
            for address in [
                SEMAPHORE_CONSTRUCT,
                SEMAPHORE_DESTRUCT,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_RELEASE,
                THREAD_CONSTRUCT,
                THREAD_CLOSE,
                THREAD_CREATE,
                THREAD_DESTRUCT,
                SET_LOCK_MODE,
                JOB_QUEUE_PROCESS,
                ARRAY_RESERVE_MORE,
                ROUTER_CONSTRUCT,
                MEMORY_SYSTEM,
                MEMORY_INIT_THREAD,
                MEMORY_QUIT_THREAD,
                MONITOR_RESIZE,
                MONITOR_RESET,
                API_TLS_GET_VALUE,
                API_TLS_SET_VALUE,
                API_GET_SYSTEM_INFO,
                API_GET_CURRENT_THREAD,
                API_SET_THREAD_IDEAL_PROCESSOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let pool = pool_with(e, 2);
            let first = pool + 8;
            let second = pool + 8 + 0x30;
            let third = pool + 8 + 0x60;
            e.mem.set_u32(first + 0x28, 0x10);
            e.mem.set_u32(second + 0x28, 0x20);
            e.mem.set_u32(third + 0x28, 0x30);
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_worker_thread_func() {
        Diff::new(
            entry!(0x00d2_cfb0, object_ops::hkcpujobthreadpool::hk_worker_thread_func(Ptr) -> u32),
        )
        .goes_by_address(&[0x00c8_5770, 0x00cb_bfc0, 0x00cb_0da0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
            e.set_global(MONITOR_TLS_INDEX, 9u32);
            for address in [
                SEMAPHORE_CONSTRUCT,
                SEMAPHORE_DESTRUCT,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_RELEASE,
                THREAD_CONSTRUCT,
                THREAD_CLOSE,
                THREAD_CREATE,
                THREAD_DESTRUCT,
                SET_LOCK_MODE,
                JOB_QUEUE_PROCESS,
                ARRAY_RESERVE_MORE,
                ROUTER_CONSTRUCT,
                MEMORY_SYSTEM,
                MEMORY_INIT_THREAD,
                MEMORY_QUIT_THREAD,
                MONITOR_RESIZE,
                MONITOR_RESET,
                API_TLS_GET_VALUE,
                API_TLS_SET_VALUE,
                API_GET_SYSTEM_INFO,
                API_GET_CURRENT_THREAD,
                API_SET_THREAD_IDEAL_PROCESSOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let (_pool, r, stream, _system) = worker_setup(e);
            e.mem.set_u8(r + 0x21, 1);
            e.register_double(MONITOR_RESET, move |e, _| {
                e.mem.set_u32(stream + 4, 0x200);
                Ret::default()
            });
            e.register_double(JOB_QUEUE_PROCESS, move |e, _| {
                e.mem.set_u8(r + 0x20, 1);
                let current = e.mem.u32(stream + 4);
                e.mem.set_u32(stream + 4, current + 0x10);
                Ret::default()
            });
            args![r].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_cpu_job_thread_pool_append_timer_data() {
        Diff::new(entry!(
            0x00d2_d2c0,
            object_ops::hkcpujobthreadpool::hk_cpu_job_thread_pool_append_timer_data(Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
            e.set_global(MONITOR_TLS_INDEX, 9u32);
            for address in [
                SEMAPHORE_CONSTRUCT,
                SEMAPHORE_DESTRUCT,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_RELEASE,
                THREAD_CONSTRUCT,
                THREAD_CLOSE,
                THREAD_CREATE,
                THREAD_DESTRUCT,
                SET_LOCK_MODE,
                JOB_QUEUE_PROCESS,
                ARRAY_RESERVE_MORE,
                ROUTER_CONSTRUCT,
                MEMORY_SYSTEM,
                MEMORY_INIT_THREAD,
                MEMORY_QUIT_THREAD,
                MONITOR_RESIZE,
                MONITOR_RESET,
                API_TLS_GET_VALUE,
                API_TLS_SET_VALUE,
                API_GET_SYSTEM_INFO,
                API_GET_CURRENT_THREAD,
                API_SET_THREAD_IDEAL_PROCESSOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let pool = pool_with(e, 2);
            e.mem.set_u32(pool + 8 + 0x28, 0x10);
            e.mem.set_u32(pool + 8 + 0x2c, 0x11);
            e.mem.set_u32(pool + 8 + 0x30 + 0x28, 0x20);
            e.mem.set_u32(pool + 8 + 0x30 + 0x2c, 0x21);
            let array = e.mem.alloc(12);
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 0x8000_0004);
            args![pool, array, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_frees_the_block_only_when_bit_zero_is_set {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn frees_the_block_only_when_bit_zero_is_set() {
        Diff::new(entry!(0x00d2_dbe0, object_ops::support_92_frees_the_block_only_when_bit_zero_is_set::frees_the_block_only_when_bit_zero_is_set(Ptr, u8) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 8, 0x0900_0081);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register(0x0900_0081, |_, _| Ret::default());
                let this = e.mem.alloc(0x10);

                args![this, 0xffff_fffeu32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmoppagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    fn body_with_key(e: &mut Engine, key: i32) -> u32 {
        let body = e.mem.alloc(0x10);
        let shape = e.mem.alloc(0x40);
        let code = e.mem.alloc(0x40);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(shape + 0x14, code);
        e.mem.set_i32(code + 0x24, key);
        body
    }
    #[test]
    fn keeps_the_constructors_answer_when_the_first_key_is_lower() {
        Diff::new(entry!(0x00d2_f240, object_ops::hkpmoppagent::keeps_the_constructors_answer_when_the_first_key_is_lower(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00d2_f220]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00d2_f220, move |e, a| {
                    log.borrow_mut().push((a.to_vec(), e.mem.u16(a[0] + 4)));
                    e.mem.set_u32(a[0], 0x1111);
                    Ret {
                        eax: 0xabcd,
                        ..Ret::default()
                    }
                });
                let first = body_with_key(e, -5);
                let second = body_with_key(e, 3);
                args![first, second, 0u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpconvexlistagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const INVALIDATE_TIM: u32 = 0x00da_3510;
    fn answering(e: &mut Engine, address: u32) {
        e.register(address, |_, _| Ret {
            eax: 0x99,
            ..Ret::default()
        });
    }
    fn entry_with(e: &mut Engine, flags: u8) -> u32 {
        let entry = e.mem.alloc(0x40);
        e.mem.set_u8(entry + 0xb, flags);
        entry
    }
    const PREDICATE_CREATE: u32 = 0x00d4_18d0;
    const DESTROY_MACHINE: u32 = 0x00da_42b0;
    const PREDICATE_DESTROY: u32 = 0x00d4_18b0;
    const PREDICATE_CLEANUP: u32 = 0x00d4_1860;
    const NO_HIT_ANSWER: u32 = 0x0126_8370;
    const NO_HIT_TIME: u32 = 0x010c_eb6c;
    const PREDICATE_SEP_NORMAL: u32 = 0x00d4_1930;
    #[test]
    fn hands_the_track_to_the_invalidate_unless_the_entry_is_cleaned_up() {
        Diff::new(entry!(0x00d3_2b20, object_ops::hkpconvexlistagent3::hands_the_track_to_the_invalidate_unless_the_entry_is_cleaned_up(u32, Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                answering(e, INVALIDATE_TIM);
                let cleaned = entry_with(e, 0x20);
                let _live = entry_with(e, 0);

                args![1u32, cleaned, 5u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn creates_then_marks_the_entry() {
        Diff::new(entry!(0x00d3_2b70, object_ops::hkpconvexlistagent3::creates_then_marks_the_entry(u32, u32, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register_double(PREDICATE_CREATE, |e, a| {
                    e.mem.set_u8(a[2] + 0xb, 0xd0);
                    Ret {
                        eax: 0x99,
                        ..Ret::default()
                    }
                });
                let entry = entry_with(e, 0x40);

                args![3u32, 4u32, entry].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn destroys_the_machine_or_jumps_to_the_predicate_function() {
        Diff::new(entry!(0x00d3_2ba0, object_ops::hkpconvexlistagent3::destroys_the_machine_or_jumps_to_the_predicate_function(u32, Ptr, u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                answering(e, PREDICATE_DESTROY);
                answering(e, DESTROY_MACHINE);
                let cleaned = entry_with(e, 0x20);
                let _live = entry_with(e, 0);

                args![1u32, cleaned, 3u32, 4u32, 5u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn jumps_to_the_predicate_cleanup() {
        Diff::new(entry!(0x00d3_2bd0, object_ops::hkpconvexlistagent3::jumps_to_the_predicate_cleanup(u32, u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                answering(e, PREDICATE_CLEANUP);

                args![1u32, 2u32, 3u32, 4u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn fills_the_answer_buffer_or_jumps_to_the_separating_normal() {
        Diff::new(entry!(0x00d3_2ca0, object_ops::hkpconvexlistagent3::fills_the_answer_buffer_or_jumps_to_the_separating_normal(u32, u32, Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for lane in 0..4u32 {
                    e.mem
                        .set_u32(NO_HIT_ANSWER + 4 * lane, 0x1111_1111 * (lane + 1));
                }
                e.mem.set_u32(NO_HIT_TIME, 0x7f80_0001);
                answering(e, PREDICATE_SEP_NORMAL);
                let cleaned = entry_with(e, 0x20);
                let _live = entry_with(e, 0);
                let answer = e.mem.alloc(0x20);

                args![1u32, 2u32, cleaned, answer].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_skips_the_copy_without_a_buffer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const COPY_BYTES: u32 = 0x00ec_44d0;
    #[test]
    fn skips_the_copy_without_a_buffer() {
        Diff::new(entry!(
            0x00d3_3600,
            object_ops::support_92_skips_the_copy_without_a_buffer::skips_the_copy_without_a_buffer(
                Ptr, u32, u32, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x1100);
            let target = e.mem.alloc(0x3100);
            e.mem.set_u32(this, 0x77);

            args![this, 0u32, 0u32, target, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_the_record() {
        Diff::new(entry!(0x00d3_3670, object_ops::support_92_skips_the_copy_without_a_buffer::copies_the_record(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0104_d000, 0x1000);
                e.mem.set_u32(0x0104_da48, 0x7f7f_ffee);
                let source = e.mem.alloc(0x3100);
                let this = e.mem.alloc(0x1100);
                e.mem.set_u32(source, 0x1234);
                for word in 0..32 {
                    e.mem.set_u32(source + 0x3010 + word * 4, 0x9000 + word);
                }
                let buffer = e.mem.alloc(0x1010);
                e.mem.set_u32(source + 0x3080, buffer);
                e.register(COPY_BYTES, |_, _| Ret::default());

                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpcollectioncollectionagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn hands_the_floats_through_the_x87_stack() {
        Diff::new(entry!(0x00d3_4d80, object_ops::hkpcollectioncollectionagent3::hands_the_floats_through_the_x87_stack(u32, u32, f32, f32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(0x00da_35f0, |_, a| Ret {
                    eax: a.len() as u32,
                    ..Ret::default()
                });

                let signalling = f32::from_bits(0x7fa0_0001);
                args![1u32, 2u32, signalling, 2.5f32, 5u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_fills_the_block_and_copies_the_shape_data {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn fills_the_block_and_copies_the_shape_data() {
        Diff::new(entry!(0x00d3_7da0, object_ops::support_92_fills_the_block_and_copies_the_shape_data::fills_the_block_and_copies_the_shape_data(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                let shape = e.mem.alloc(0x40);
                let body = e.mem.alloc(0x10);
                e.mem.set_u32(body, shape);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00cd_7160, move |e, a| {
                    log.borrow_mut().push((a.to_vec(), e.mem.u32(a[1] - 0xc)));
                    Ret::default()
                });
                args![0x1000u32, body, 3u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmultispheretriangleagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn fills_the_block_and_copies_the_shape_data() {
        Diff::new(entry!(0x00d3_7e60, object_ops::hkpmultispheretriangleagent::fills_the_block_and_copies_the_shape_data(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                let shape = e.mem.alloc(0x40);
                let body = e.mem.alloc(0x10);
                e.mem.set_u32(body, shape);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00cd_7160, move |e, a| {
                    log.borrow_mut().push((a.to_vec(), e.mem.u32(a[1] - 0xc)));
                    Ret::default()
                });
                args![body, 0x2000u32, 3u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_fills_the_block_and_copies_the_shape_data_group_105 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn fills_the_block_and_copies_the_shape_data() {
        Diff::new(entry!(0x00d3_98c0, object_ops::support_92_fills_the_block_and_copies_the_shape_data_group_105::fills_the_block_and_copies_the_shape_data(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                let shape = e.mem.alloc(0x40);
                let body = e.mem.alloc(0x10);
                e.mem.set_u32(body, shape);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00cd_72a0, move |e, a| {
                    log.borrow_mut().push((a.to_vec(), e.mem.u32(a[1] - 0x14)));
                    Ret::default()
                });
                args![0x1000u32, body, 3u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_fills_the_block {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn fills_the_block() {
        Diff::new(entry!(0x00d3_b380, object_ops::support_92_fills_the_block::fills_the_block(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                args![1u32, 2u32, 3u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_fills_the_block_group_107 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn fills_the_block() {
        Diff::new(entry!(0x00d3_c380, object_ops::support_92_fills_the_block_group_107::fills_the_block(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                args![1u32, 2u32, 3u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpsphereboxagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn fills_the_block() {
        Diff::new(entry!(0x00d3_c400, object_ops::hkpsphereboxagent::fills_the_block(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                args![1u32, 2u32, 3u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_fills_the_block_and_copies_the_shape_data_group_109 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn fills_the_block_and_copies_the_shape_data() {
        Diff::new(entry!(0x00d3_d1a0, object_ops::support_92_fills_the_block_and_copies_the_shape_data_group_109::fills_the_block_and_copies_the_shape_data(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                let shape = e.mem.alloc(0x40);
                let body = e.mem.alloc(0x10);
                e.mem.set_u32(body, shape);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00cd_7160, move |e, a| {
                    log.borrow_mut().push((a.to_vec(), e.mem.u32(a[1] - 0x10)));
                    Ret::default()
                });
                args![0x1000u32, body, 3u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpspheretriangleagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn fills_the_block_and_copies_the_shape_data() {
        Diff::new(entry!(0x00d3_d240, object_ops::hkpspheretriangleagent::fills_the_block_and_copies_the_shape_data(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                let shape = e.mem.alloc(0x40);
                let body = e.mem.alloc(0x10);
                e.mem.set_u32(body, shape);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00cd_7160, move |e, a| {
                    log.borrow_mut().push((a.to_vec(), e.mem.u32(a[1] - 0x10)));
                    Ret::default()
                });
                args![body, 0x2000u32, 3u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_fills_the_block_group_111 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn fills_the_block() {
        Diff::new(entry!(0x00d3_e270, object_ops::support_92_fills_the_block_group_111::fills_the_block(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                args![1u32, 2u32, 3u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpspherecapsuleagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn fills_the_block() {
        Diff::new(entry!(0x00d3_e2f0, object_ops::hkpspherecapsuleagent::fills_the_block(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                args![1u32, 2u32, 3u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_fills_the_block_group_113 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn fills_the_block() {
        Diff::new(entry!(0x00d3_f620, object_ops::support_92_fills_the_block_group_113::fills_the_block(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                args![1u32, 2u32, 3u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpboxboxagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const DELETE_SLOT: u32 = 0x0900_0002;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const OWNER_SLOT: u32 = 0x0900_0001;
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn hkp_box_box_agent_cleanup() {
        Diff::new(entry!(
            0x00d4_0180,
            object_ops::hkpboxboxagent::hkp_box_box_agent_cleanup(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let records = e.mem.alloc(0x30);
            let stream = e.mem.alloc(0x10);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records + 0x30);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let (log, _) = (log, stream);
            log_callees(e, &log, &[OWNER_SLOT, DELETE_SLOT]);
            let owner_table = e.mem.alloc(0x20);
            e.mem.set_u32(owner_table + 0x14, OWNER_SLOT);
            let owner = e.mem.alloc(8);
            e.mem.set_u32(owner, owner_table);
            let agent_table = e.mem.alloc(8);
            e.mem.set_u32(agent_table, DELETE_SLOT);
            let agent = e.mem.alloc(0x40);
            e.mem.set_u32(agent, agent_table);
            e.mem.set_u32(agent + 8, owner);
            e.mem.set_u8(agent + 0x31, 2);
            e.mem.set_u16(agent + 0x12, 0x1111);
            e.mem.set_u16(agent + 0x16, 0x2222);
            args![agent, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkppredgskcylinderagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    type Vec4 = [f32; 4];
    const CAPSULE_CONSTRUCT: u32 = 0x00d2_2590;
    const CAPSULE_MARGIN: u32 = 0x010c_f218;
    const CHECK_AGAIN_LIMIT: u32 = 0x0101_ffa0;
    const CYLINDER_RADIUS: u32 = 0x00d5_71a0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SELECT_DISTANCE: u32 = 0x0101_3ea4;
    const SELECT_LIMIT: u32 = 0x0103_c7c8;
    const ALLOCATE: u32 = 0x0900_0100;
    fn body(e: &mut Engine, shape: u32, word2: u32) -> u32 {
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, word2);
        body
    }
    fn shape(e: &mut Engine, radius: f32) -> u32 {
        let shape = e.mem.alloc(0x60);
        e.mem.set_f32(shape + 0x10, radius);
        store_vec(e, shape + 0x30, [0.0, 0.0, 2.0, 0.0]);
        shape
    }
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn replace_cylinders_with_capsules_in_cd_bodies() {
        Diff::new(entry!(
            0x00d4_0a10,
            object_ops::hkppredgskcylinderagent3::replace_cylinders_with_capsules_in_cd_bodies(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d5_71a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [
                0x0101_1000,
                0x0101_3000,
                0x0101_6000,
                0x0101_7000,
                0x0101_f000,
                0x0103_c000,
                0x010c_f000,
                0x0126_8000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(SELECT_DISTANCE, 0.01);
            e.mem.set_f64(CHECK_AGAIN_LIMIT, 0.1);
            e.mem.set_f64(SELECT_LIMIT, 0.05);
            e.mem.set_f64(CAPSULE_MARGIN, f64::from(0.002f32));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(CYLINDER_RADIUS, |_, _| Ret {
                st0: 0.25,
                ..Ret::default()
            });
            e.register(CAPSULE_CONSTRUCT, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0xe0);
            e.mem.set_u32(PROFILE_SLOT, 3);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let _ = stream;
            let shapes = [shape(e, 0.5), shape(e, 0.75)];
            let bodies = [body(e, shapes[0], 0x1111), body(e, shapes[1], 0x2222)];
            let cells = e.mem.alloc(8);
            e.mem.set_u32(cells, bodies[0]);
            e.mem.set_u32(cells + 4, bodies[1]);
            let slots = e.mem.alloc(8);
            e.mem.set_u32(slots, cells);
            e.mem.set_u32(slots + 4, cells + 4);
            let flags = e.mem.alloc(8);
            e.mem.set_u32(flags, 1);
            let saved = e.mem.alloc(8);
            e.mem.set_u32(saved, 0xdead);
            e.mem.set_u32(saved + 4, 0xdead);
            let records = e.mem.alloc(0x20);
            args![flags, saved, slots, records].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpphantomagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    fn agent(e: &mut Engine, types: (u32, u32)) -> (u32, u32, u32) {
        let this = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable, DESTRUCTOR);
        let body_a = e.mem.alloc(0x40);
        let body_b = e.mem.alloc(0x40);
        for (body, handler) in [(body_a, BODY_A_CLEANUP), (body_b, BODY_B_CLEANUP)] {
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(body, table);
            e.mem.set_u32(table + 0x30, handler);
        }
        e.mem.set_u32(this + 0xc, 0xaaaa);
        e.mem.set_u32(this + 0x10, 0xbbbb);
        e.mem.set_u32(this + 0x14, body_a);
        e.mem.set_u32(this + 0x18, body_b);
        e.mem.set_u32(this + 0x1c, types.0);
        e.mem.set_u32(this + 0x20, types.1);
        for handler in [DESTRUCTOR, BODY_A_CLEANUP, BODY_B_CLEANUP] {
            e.register(handler, |_, _| Ret::default());
        }
        (this, body_a, body_b)
    }
    const BODY_A_CLEANUP: u32 = 0x7000_0030;
    const BODY_B_CLEANUP: u32 = 0x7000_0040;
    const DESTRUCTOR: u32 = 0x7000_0000;
    const ADD_PAIR: u32 = 0x7000_0004;
    const VCALL_THIS: u32 = 0x7777_0000;
    #[test]
    fn hkp_phantom_agent_cleanup() {
        Diff::new(entry!(
            0x00d4_26b0,
            object_ops::hkpphantomagent::hkp_phantom_agent_cleanup(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _body_a, _body_b) = agent(e, (0x1d, 0x1d));

            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d4_2710,
            object_ops::hkpphantomagent::hkp_phantom_agent_get_penetrations(
                u32, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let collector = e.mem.alloc(0x10);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(collector, vtable);
            e.mem.set_u32(vtable + 4, ADD_PAIR);
            e.register(ADD_PAIR, |_, _| Ret::default());

            args![VCALL_THIS, 0x11u32, 0x22u32, 0x33u32, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hands_the_first_two_words_to_the_collectors_slot_one() {
        Diff::new(entry!(0x00d4_2730, object_ops::hkpphantomagent::hands_the_first_two_words_to_the_collectors_slot_one(u32, u32, u32, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.put_vtable(0x0900_0000, &[0, 0x0900_0100]);
                let collector = e.mem.alloc(8);
                e.mem.set_u32(collector, 0x0900_0000);
                e.register(0x0900_0100, |_, a| Ret {
                    eax: a[0].wrapping_add(a[1]).wrapping_add(a[2]),
                    ..Ret::default()
                });

                args![10u32, 20u32, 30u32, collector].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_93_asks_both_shapes_with_the_outermost_parents {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    fn shaped_body(
        e: &mut Engine,
        parent: u32,
        log: &Rc<RefCell<Vec<Vec<u32>>>>,
        slot_address: u32,
    ) -> (u32, u32) {
        let body = e.mem.alloc(0x20);
        let shape = e.mem.alloc(0x20);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x2c, slot_address);
        e.mem.set_u32(shape, vtable);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 0xc, parent);
        let sink = Rc::clone(log);
        e.register_double(slot_address, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        (body, shape)
    }
    #[test]
    fn asks_both_shapes_with_the_outermost_parents() {
        Diff::new(entry!(0x00d4_2800, object_ops::support_93_asks_both_shapes_with_the_outermost_parents::asks_both_shapes_with_the_outermost_parents(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00d4_2790]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                let log = Rc::new(RefCell::new(Vec::new()));
                let top_a = e.mem.alloc(0x20);
                let middle_a = e.mem.alloc(0x20);
                e.mem.set_u32(middle_a + 0xc, top_a);
                let (body_a, _shape_a) = shaped_body(e, middle_a, &log, 0x0900_0007);
                let (body_b, _shape_b) = shaped_body(e, 0, &log, 0x0900_0008);
                e.register_double(0x00d4_2790, |e, a| {
                    e.mem.set_u32(a[0] + 0x1c, 0x1d);
                    e.mem.set_u32(a[0] + 0x20, 0x1d);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                args![body_a, body_b, 0x55u32, 0x7777u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmultisphereagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;

    #[test]
    fn allocates_the_block_and_runs_the_constructor() {
        Diff::new(entry!(0x00d4_4cc0, object_ops::hkpmultisphereagent::allocates_the_block_and_runs_the_constructor(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block: u32 = 0x0800_0000;

                let sizes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
                let seen = std::rc::Rc::clone(&sizes);
                e.put_vtable(0x0900_0000, &[0, 0x0900_0100]);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, 0x0900_0000);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(0x0900_0100, move |_, a| {
                    seen.borrow_mut().push(a[1]);
                    Ret {
                        eax: block,
                        ..Ret::default()
                    }
                });
                e.map(0x0800_0000, 0x100);
                e.register(0x00d4_4b00, |_, a| Ret {
                    eax: a[0].wrapping_add(1),
                    ..Ret::default()
                });

                args![1u32, 2u32, 3u32, 4u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn swaps_the_first_two_words_and_sets_the_vtable() {
        Diff::new(entry!(0x00d4_4d00, object_ops::hkpmultisphereagent::swaps_the_first_two_words_and_sets_the_vtable(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block: u32 = 0x0800_0000;

                let sizes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
                let seen = std::rc::Rc::clone(&sizes);
                e.put_vtable(0x0900_0000, &[0, 0x0900_0100]);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, 0x0900_0000);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(0x0900_0100, move |_, a| {
                    seen.borrow_mut().push(a[1]);
                    Ret {
                        eax: block,
                        ..Ret::default()
                    }
                });
                e.map(0x0800_0000, 0x100);
                e.register(0x00d4_4b00, |_, a| Ret {
                    eax: a[0].wrapping_add(1),
                    ..Ret::default()
                });

                args![1u32, 2u32, 3u32, 4u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_93_registers_the_nineteen_pairs {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn registers_the_nineteen_pairs() {
        Diff::new(entry!(
            0x00d4_6410,
            object_ops::support_93_registers_the_nineteen_pairs::registers_the_nineteen_pairs(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(0x00cf_bf60, |_, _| Ret::default());
            let table = e.mem.alloc(0x10);

            args![table].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_93_copies_the_pointer_and_adds_a_reference {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn copies_the_pointer_and_adds_a_reference() {
        Diff::new(entry!(0x00d4_7750, object_ops::support_93_copies_the_pointer_and_adds_a_reference::copies_the_pointer_and_adds_a_reference(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(0x00c9_0510, |_, _| Ret::default());
                let source = e.mem.alloc(8);
                let this = e.mem.alloc(8);
                e.mem.set_u32(source, 0x5000);

                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkserverprocesshandler {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const FREE: u32 = 0x0040_1030;
    const IARCHIVE_IS_OK: u32 = 0x00dd_90e0;
    const IARCHIVE_READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;
    const INPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_abe0;
    const MAP_CLEANUP: u32 = 0x00a2_9680;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OARCHIVE_IS_OK: u32 = 0x00d6_07e0;
    const OARCHIVE_WRITE_16: u32 = 0x00d6_0920;
    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;
    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;
    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
    const OUTPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_a6e0;
    const REGISTRY_MAKE_PROCESS: u32 = 0x00dd_92f0;
    const ROUTER_CONSUME_COMMANDS: u32 = 0x00dd_9660;
    const ROUTER_OBJECT_CONSTRUCTOR: u32 = 0x00dd_9cc0;
    const ROUTER_REGISTER: u32 = 0x00dd_9600;
    const ROUTER_UNREGISTER: u32 = 0x00dd_95b0;
    const STRING_LEN: u32 = 0x00cb_10d0;
    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        OARCHIVE_WRITE_32,
        OARCHIVE_WRITE_16,
        OARCHIVE_WRITE_RAW,
        OARCHIVE_WRITE_BYTE,
        OARCHIVE_IS_OK,
        IARCHIVE_READ_ARRAY_GENERIC,
        IARCHIVE_IS_OK,
        STRING_LEN,
        FREE,
        MAP_CLEAR_AND_DEALLOCATE,
        MAP_CLEANUP,
        MAP_RESERVE,
        ROUTER_REGISTER,
        ROUTER_UNREGISTER,
        ROUTER_CONSUME_COMMANDS,
        REGISTRY_MAKE_PROCESS,
        ARRAY_RESERVE_MORE,
        INPUT_OBJECT_CONSTRUCTOR,
        OUTPUT_OBJECT_CONSTRUCTOR,
        ROUTER_OBJECT_CONSTRUCTOR,
    ];
    fn install_allocator(e: &mut Engine) -> (u32, Log) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0004, move |e, a| {
            l.borrow_mut().push((4, a[1..].to_vec()));
            answer(e.mem.alloc(a[1]))
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0008, move |_, a| {
            l.borrow_mut().push((8, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_000c, move |e, a| {
            l.borrow_mut().push((0xc, vec![e.mem.u32(a[1])]));
            let size = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], size * 2);
            answer(e.mem.alloc(size * 2))
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0010, move |_, a| {
            l.borrow_mut().push((0x10, a[1..].to_vec()));
            Ret::default()
        });
        let allocator = object_with_slots(
            e,
            &[
                (4, 0x0b00_0004),
                (8, 0x0b00_0008),
                (0xc, 0x0b00_000c),
                (0x10, 0x0b00_0010),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        (allocator, log)
    }
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }
    fn handler_with_processes(e: &mut Engine, ids: &[u32], log: &Log) -> u32 {
        let this = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * ids.len().max(1) as u32);
        for (i, id) in ids.iter().enumerate() {
            let p = process(e, *id, log);
            e.mem.set_u32(data + 4 * i as u32, p);
        }
        e.mem.set_u32(this + 0x38, data);
        e.mem.set_u32(this + 0x3c, ids.len() as u32);
        e.mem.set_u32(this + 0x40, 8);
        this
    }
    fn process(e: &mut Engine, id: u32, log: &Log) -> u32 {
        let base = 0x0b20_0000 + 0x100 * id;
        e.register_double(base + 4, move |_, _| answer(id));
        let l = Rc::clone(log);
        e.register_double(base + 0x18, move |_, a| {
            l.borrow_mut().push((id, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(base, move |_, a| {
            l.borrow_mut().push((0x1000 + id, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(base + 0x14, move |_, _| {
            l.borrow_mut().push((0x2000 + id, vec![]));
            Ret::default()
        });
        object_with_slots(
            e,
            &[
                (0, base),
                (4, base + 4),
                (0x14, base + 0x14),
                (0x18, base + 0x18),
            ],
        )
    }
    #[test]
    fn hk_command_router_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d4_7c90, object_ops::hkserverprocesshandler::hk_command_router_scalar_deleting_destructor(Ptr, u8) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_9000, 0x1000);
                for address in EXTERNAL {
                    e.register(*address, |_, _| Ret::default());
                }

                let (_allocator, _log) = install_allocator(e);
                let this = e.mem.alloc(0x20);
                e.mem.set_u16(this + 4, 0x30);

                args![this, 0xfeu32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_server_process_handler_register_process() {
        Diff::new(entry!(0x00d6_0ca0, object_ops::hkserverprocesshandler::hk_server_process_handler_register_process(u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_9000, 0x1000);
                for address in EXTERNAL {
                    e.register(*address, |_, _| Ret::default());
                }

                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x10, 0xa4c1);
                let name = e.mem.alloc(16);
                e.mem.set_cstr(name, b"physics");
                e.register(STRING_LEN, |_, _| answer(7));

                args![this, name, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn writes_the_selection_record() {
        Diff::new(entry!(0x00d6_0d10, object_ops::hkserverprocesshandler::writes_the_selection_record(u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_9000, 0x1000);
                for address in EXTERNAL {
                    e.register(*address, |_, _| Ret::default());
                }

                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x10, 0xa4c1);

                args![this, 0x77u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn steps_the_processes_last_first_then_consumes_commands() {
        Diff::new(entry!(0x00d6_0dd0, object_ops::hkserverprocesshandler::steps_the_processes_last_first_then_consumes_commands(u32, f32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_9000, 0x1000);
                for address in EXTERNAL {
                    e.register(*address, |_, _| Ret::default());
                }

                let log: Log = Rc::new(RefCell::new(Vec::new()));

                let whole = handler_with_processes(e, &[1, 2, 3], &log);
                let this = whole + 0xc;
                let archive = e.mem.alloc(8);
                e.mem.set_u32(this + 8, archive);
                let step = 0.25f32;

                let _frame = e.next_stack_local(0x10);
                args![this, step].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_server_process_handler_constructor() {
        Diff::new(entry!(0x00d6_0f30, object_ops::hkserverprocesshandler::hk_server_process_handler_constructor(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00dd_9600,0x00dd_a6e0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_9000, 0x1000);
                for address in EXTERNAL {
                    e.register(*address, |_, _| Ret::default());
                }

                let (_allocator, _log) = install_allocator(e);
                e.register(INPUT_OBJECT_CONSTRUCTOR, |_, a| answer(a[0]));
                e.register(OUTPUT_OBJECT_CONSTRUCTOR, |_, a| answer(a[0]));
                e.register_double(ROUTER_OBJECT_CONSTRUCTOR, |e, a| {
                    e.mem.set_u32(a[0] + 0x10, a[1]);
                    answer(a[0])
                });
                let this = e.mem.alloc(0x60);

                let source = e.mem.alloc(12);
                for (i, v) in [7u32, 8, 9].iter().enumerate() {
                    e.mem.set_u32(source + 4 * i as u32, *v);
                }
                let commands = e.mem.alloc(12);
                e.mem.set_u32(commands, source);
                e.mem.set_u32(commands + 4, 3);

                let _frame = e.next_stack_local(0x20);
                args![this, commands, 0x1111u32, 0x2222u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_process_is_ok() {
        Diff::new(
            entry!(0x00d6_11e0, object_ops::hkserverprocesshandler::hk_process_is_ok(u32) -> bool),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_9000, 0x1000);
            for address in EXTERNAL {
                e.register(*address, |_, _| Ret::default());
            }

            let this = e.mem.alloc(0x20);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_93_releases_the_object_and_destructs_both_strings {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    #[test]
    fn releases_the_object_and_destructs_both_strings() {
        Diff::new(entry!(0x00d4_7fa0, object_ops::support_93_releases_the_object_and_destructs_both_strings::releases_the_object_and_destructs_both_strings(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(RELEASE_REFERENCE, |_, _| Ret::default());
                e.register(STRING_PTR_DESTRUCT, |_, _| Ret {
                    eax: 0x77,
                    ..Ret::default()
                });
                let object = e.mem.alloc(0x20);

                args![object].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_93_runs_the_base_and_sets_the_vtable_for_a_non_null_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn runs_the_base_and_sets_the_vtable_for_a_non_null_object() {
        Diff::new(entry!(0x00d4_9530, object_ops::support_93_runs_the_base_and_sets_the_vtable_for_a_non_null_object::runs_the_base_and_sets_the_vtable_for_a_non_null_object(u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(0x00c9_ce00, |_, _| Ret::default());
                let object = e.mem.alloc(0x10);

                args![object, 0x33u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpstorageextendedmeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const BASE_DESTRUCT: u32 = 0x00d5_6e00;
    const BASE_LOAD_CONSTRUCT: u32 = 0x00d5_6f10;
    const FLOAT_VERTEX_FORMAT: u32 = 0x0126_8c8c;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OPEN_SHAPES_SUBPART: u32 = 0x00d5_6880;
    const RECALC_AABB_EXTENTS: u32 = 0x00d5_5950;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SHAPES_CHILD_COUNT: u32 = 0x00d5_5520;
    const SHAPES_STORAGE_LOADED: u32 = 0x00d4_9c40;
    const SHAPES_SUBPART_DESTRUCT: u32 = 0x00d5_6800;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0b80;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    const ALLOCATE_DOUBLE: u32 = 0x0900_0021;
    const ALLOCATE_SIZED_DOUBLE: u32 = 0x0900_0022;
    const FREE_DOUBLE: u32 = 0x0900_0023;
    const LOADED_PATTERN: u32 = 0x1234_5678;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let block = e.mem.alloc(capacity.wrapping_mul(element).max(4));
        if size > 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(block, &bytes);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, capacity);
    }
    fn shapes_scene(e: &mut Engine, log: &Log) -> (u32, u32) {
        let object = e.mem.alloc(0x120);
        e.mem.set_u32(object + 0xc4, 3);
        e.mem.set_u32(object + 0xe0, 10);
        empty(e, object + 0xfc);
        let dest = e.mem.alloc(0x40);
        e.register_double(OPEN_SHAPES_SUBPART, move |_, _| Ret {
            eax: dest,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(0x00d4_ad60, move |_, a| {
            sink.borrow_mut().push((0x00d4_ad60, a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(SHAPES_CHILD_COUNT, move |_, a| {
            sink.borrow_mut().push((SHAPES_CHILD_COUNT, a.to_vec()));
            Ret {
                eax: 6,
                ..Ret::default()
            }
        });
        (object, dest)
    }
    fn shapes_source(e: &mut Engine) -> u32 {
        let src = e.mem.alloc(0x40);
        let materials = e.mem.alloc(8);
        e.mem.write(materials, &[9, 8, 7, 6]);
        e.mem.set_u8(src + 1, 1);
        e.mem.set_u32(src + 4, materials);
        e.mem.set_u16(src + 8, 0);
        e.mem.set_u32(src + 0x18, 3);
        let vertices = e.mem.alloc(0x18);
        for (i, v) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0].iter().enumerate() {
            e.mem.set_f32(vertices + 4 * i as u32, *v);
        }
        e.mem.set_u16(src + 2, 12);
        e.mem.set_u16(src + 0xa, 2);
        e.mem.set_u32(src + 0xc, vertices);
        e.mem.set_u32(src + 0x10, FLOAT_VERTEX_FORMAT);
        src
    }
    fn array(e: &mut Engine, at: u32, data: u32, size: u32, capacity_word: u32) {
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, size);
        e.mem.set_u32(at + 8, capacity_word);
    }
    fn empty(e: &mut Engine, at: u32) {
        array(e, at, 0, 0, 0x8000_0000);
    }
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    const MEMORY_SET: u32 = 0x00cb_1280;
    const OPEN_TRIANGLES_SUBPART: u32 = 0x00d5_62f0;
    const TRIANGLES_CHILD_COUNT: u32 = 0x00d5_6160;
    fn triangle_source(e: &mut Engine, kind: u8, stride: u32, indices: &[u8]) -> u32 {
        let src = e.mem.alloc(0x60);
        let positions = e.mem.alloc(0x18);
        for (i, v) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0].iter().enumerate() {
            e.mem.set_f32(positions + 4 * i as u32, *v);
        }
        e.mem.set_u32(src + 0x18, positions);
        e.mem.set_u32(src + 0x1c, 12);
        e.mem.set_u32(src + 0x20, 2);
        let index_data = e.mem.alloc(indices.len() as u32 + 4);
        e.mem.write(index_data, indices);
        e.mem.set_u32(src + 0x40, index_data);
        e.mem.set_u32(src + 0x44, stride);
        e.mem.set_u32(src + 0x14, 2);
        e.mem.set_u8(src + 0x48, kind);
        e.mem.set_u8(src + 0x49, 0x77);
        let materials = e.mem.alloc(8);
        e.mem.write(materials, &[5, 6, 7, 8]);
        e.mem.set_u8(src + 1, 1);
        e.mem.set_u32(src + 4, materials);
        e.mem.set_u16(src + 8, 0);
        let vertices = e.mem.alloc(0x18);
        for (i, v) in [7.0f32, 8.0, 9.0, 10.0, 11.0, 12.0].iter().enumerate() {
            e.mem.set_f32(vertices + 4 * i as u32, *v);
        }
        e.mem.set_u16(src + 2, 12);
        e.mem.set_u16(src + 0xa, 2);
        e.mem.set_u32(src + 0xc, vertices);
        e.mem.set_u32(src + 0x10, FLOAT_VERTEX_FORMAT);
        src
    }
    fn triangles_scene(e: &mut Engine, log: &Log) -> (u32, u32) {
        let object = e.mem.alloc(0x120);
        e.mem.set_u32(object + 0xb8, 3);
        e.mem.set_u32(object + 0xe0, 10);
        empty(e, object + 0xf0);
        let dest = e.mem.alloc(0x60);
        e.register_double(OPEN_TRIANGLES_SUBPART, move |_, _| Ret {
            eax: dest,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(MEMORY_SET, move |e, a| {
            sink.borrow_mut().push((MEMORY_SET, a.to_vec()));
            e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
            Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(TRIANGLES_CHILD_COUNT, move |_, a| {
            sink.borrow_mut().push((TRIANGLES_CHILD_COUNT, a.to_vec()));
            Ret {
                eax: 6,
                ..Ret::default()
            }
        });
        (object, dest)
    }
    const BASE_CONSTRUCT: u32 = 0x00d5_69c0;
    #[test]
    fn hkp_storage_extended_mesh_shape_add_shapes_subpart() {
        Diff::new(entry!(0x00d4_9dc0, object_ops::hkpstorageextendedmeshshape::hkp_storage_extended_mesh_shape_add_shapes_subpart(Ptr, Ptr) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00d4_ad60,0x00c9_08c0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(ZERO_F32, LOADED_PATTERN);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_DOUBLE,
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    STRING_PTR_CONSTRUCT,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCT,
                    RECALC_AABB_EXTENTS,
                    BASE_DESTRUCT,
                    SHAPES_SUBPART_DESTRUCT,
                    SHAPES_STORAGE_LOADED,
                    BASE_LOAD_CONSTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SIZED_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_SIZED_DOUBLE, a.to_vec()));
                    let granted = e.mem.u32(a[1]) + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let capacity = ((e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2).max(4);
                    grow(e, a[1], capacity, a[2]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let (log, _) = (log, allocator);
                let (object, _dest) = shapes_scene(e, &log);
                let src = shapes_source(e);
                args![object, src].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_storage_extended_mesh_shape_add_triangles_subpart() {
        Diff::new(entry!(0x00d4_a2b0, object_ops::hkpstorageextendedmeshshape::hkp_storage_extended_mesh_shape_add_triangles_subpart(Ptr, Ptr)))

            .goes_by_address(&[0x00d4_abf0,0x00c8_5750,0x00d4_aef0,0x00c9_0940,0x00c9_08c0,0x00d4_9c20]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(ZERO_F32, LOADED_PATTERN);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_DOUBLE,
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    STRING_PTR_CONSTRUCT,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCT,
                    RECALC_AABB_EXTENTS,
                    BASE_DESTRUCT,
                    SHAPES_SUBPART_DESTRUCT,
                    SHAPES_STORAGE_LOADED,
                    BASE_LOAD_CONSTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SIZED_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_SIZED_DOUBLE, a.to_vec()));
                    let granted = e.mem.u32(a[1]) + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let capacity = ((e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2).max(4);
                    grow(e, a[1], capacity, a[2]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let (log, _) = (log, allocator);
                let (object, _dest) = triangles_scene(e, &log);
                let src = triangle_source(e, 1, 3, &[0, 1, 2, 3, 4, 5]);
                e.mem.set_u32(src + 0x30, 0x3030);
                args![object, src].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_storage_extended_mesh_shape_construct_copy() {
        Diff::new(entry!(0x00d4_aa70, object_ops::hkpstorageextendedmeshshape::hkp_storage_extended_mesh_shape_construct_copy(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00d4_a2b0,0x00d4_9dc0,0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(ZERO_F32, LOADED_PATTERN);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_DOUBLE,
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    STRING_PTR_CONSTRUCT,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCT,
                    RECALC_AABB_EXTENTS,
                    BASE_DESTRUCT,
                    SHAPES_SUBPART_DESTRUCT,
                    SHAPES_STORAGE_LOADED,
                    BASE_LOAD_CONSTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SIZED_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_SIZED_DOUBLE, a.to_vec()));
                    let granted = e.mem.u32(a[1]) + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let capacity = ((e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2).max(4);
                    grow(e, a[1], capacity, a[2]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });

                let src = e.mem.alloc(0x120);
                let object = e.mem.alloc(0x120);
                e.register_double(BASE_CONSTRUCT, {
                    let sink = Rc::clone(&log);
                    move |_, a| {
                        sink.borrow_mut().push((BASE_CONSTRUCT, a.to_vec()));
                        Ret::default()
                    }
                });
                for address in [0x00d4_a2b0, 0x00d4_9dc0] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                e.mem.set_u32(src + 0xe4, 0x7f80_0001);
                e.mem.set_u32(src + 0xb0, 0x4321);
                for (i, v) in [1.0f32, 2.0, 3.0, 4.0].iter().enumerate() {
                    e.mem.set_f32(src + 0x80 + 4 * i as u32, *v);
                }
                e.mem.set_u32(src + 8, 0x88);
                e.mem.set_u8(src + 0x14, 0x14);
                e.mem.set_u32(src + 0xb4, 0x6000);
                e.mem.set_u32(src + 0xb8, 2);
                e.mem.set_u32(src + 0xc0, 0x7000);
                e.mem.set_u32(src + 0xc4, 1);
                let values = e.mem.alloc(8);
                e.mem.write(values, &[1, 0, 2, 0, 3, 0]);
                array(e, src + 0xcc, values, 3, 3);
                e.mem.set_u8(src + 0xd8, 0xd8);

                let old = e.mem.alloc(8);
                array(e, object + 0xcc, old, 0, 2);
                args![object, src].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_common_part_copy_makes_the_reference_array_equal_to_the_sources() {
        Diff::new(entry!(0x00d4_ad60, object_ops::hkpstorageextendedmeshshape::the_common_part_copy_makes_the_reference_array_equal_to_the_sources(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(ZERO_F32, LOADED_PATTERN);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_DOUBLE,
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    STRING_PTR_CONSTRUCT,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCT,
                    RECALC_AABB_EXTENTS,
                    BASE_DESTRUCT,
                    SHAPES_SUBPART_DESTRUCT,
                    SHAPES_STORAGE_LOADED,
                    BASE_LOAD_CONSTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SIZED_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_SIZED_DOUBLE, a.to_vec()));
                    let granted = e.mem.u32(a[1]) + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let capacity = ((e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2).max(4);
                    grow(e, a[1], capacity, a[2]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let (_log, _) = (log, allocator);
                let src = e.mem.alloc(0x40);
                let dest = e.mem.alloc(0x40);
                for i in 0..0x10u32 {
                    e.mem.set_u32(src + 4 * i, 0x100 + i);
                }
                let source_list = e.mem.alloc(8);
                e.mem.set_u32(source_list, 0xa1);
                e.mem.set_u32(source_list + 4, 0xa2);
                array(e, src + 0x14, source_list, 2, 2);
                let dest_list = e.mem.alloc(12);
                for (i, p) in [0xb1u32, 0xb2, 0xb3].iter().enumerate() {
                    e.mem.set_u32(dest_list + 4 * i as u32, *p);
                }
                array(e, dest + 0x14, dest_list, 3, 3);
                args![dest, src].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmotoraction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;

    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
    const UNNAMED_004B4AB0: u32 = 0x004b_4ab0;
    fn set_vector(e: &mut Engine, address: u32, lanes: [f32; 4]) {
        for (index, lane) in lanes.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, lane);
        }
    }
    #[test]
    fn hkp_motor_action_apply_action() {
        Diff::new(entry!(
            0x00d4_d860,
            object_ops::hkpmotoraction::hkp_motor_action_apply_action(Ptr, Ptr)
        ))
        .goes_by_address(&[0x004b_4ab0, 0x00c7_f750, 0x00c7_f700, 0x00c9_c1d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x14, 0x0900_0003);
            e.mem.set_u32(vtable + 0x60, 0x0900_0004);
            e.register(0x0900_0003, |e, a| {
                for (row, scale) in [2.0f32, 3.0, 4.0].into_iter().enumerate() {
                    for lane in 0..4u32 {
                        let value = if lane == row as u32 { scale } else { 0.0 };
                        e.mem.set_f32(a[1] + 0x10 * row as u32 + 4 * lane, value);
                    }
                }
                Ret::default()
            });
            e.register(UNNAMED_004B4AB0, |e, a| {
                for (lane, value) in [3.0f32, 5.0, 7.0, 0.0].into_iter().enumerate() {
                    e.mem.set_f32(a[0] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register_double(ENTITY_ACTIVATE, |_, _| Ret::default());
            let body = e.mem.alloc(0x200);
            e.mem.set_u32(body + 0xe0, vtable);
            for row in 0..3u32 {
                e.mem.set_f32(body + 0xf0 + 0x10 * row + 4 * row, 1.0);
            }
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x18, body);
            set_vector(e, this + 0x20, [1.0, 0.0, 0.0, 0.0]);
            e.mem.set_f32(this + 0x30, 10.0);
            e.mem.set_f32(this + 0x34, 0.5);
            e.mem.set_u8(this + 0x38, 1);
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 0.016);

            use std::cell::RefCell;
            use std::rc::Rc;
            type Observations = Rc<RefCell<Vec<(u32, [f32; 4])>>>;
            let seen: Observations = Rc::new(RefCell::new(vec![]));
            let seen_in_double = Rc::clone(&seen);
            e.register_double(0x0900_0004, move |e, a| {
                let lanes = std::array::from_fn(|lane| e.mem.f32(a[2] + 4 * lane as u32));
                seen_in_double.borrow_mut().push((a[1], lanes));
                Ret::default()
            });
            args![this, step].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpstiffspringconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
    #[test]
    fn hkp_stiff_spring_constraint_data_get_constraint_info() {
        Diff::new(entry!(0x00d4_f070, object_ops::hkpstiffspringconstraintdata::hkp_stiff_spring_constraint_data_get_constraint_info(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register_double(GET_CONSTRAINT_INFO_UTIL, |_, _| Ret::default());
                let this = e.mem.alloc(0x50);
                let info = e.mem.alloc(0x20);
                args![this, info].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpballsocketchaindata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ATOM_INIT: u32 = 0x00d2_1ce0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SETTING_A: u32 = 0x0101_8180;
    const SETTING_C: u32 = 0x010d_0c80;
    const SETTING_D: u32 = 0x0101_e2bc;
    const FREE_DOUBLE: u32 = 0x0900_0001;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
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
    fn hkp_ball_socket_chain_data_construct() {
        Diff::new(entry!(0x00d5_3d90, object_ops::hkpballsocketchaindata::hkp_ball_socket_chain_data_construct(Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                log_callees(e, &log, &[FREE_DOUBLE, ATOM_INIT, ARRAY_RESERVE_MORE]);
                let (_log, _) = (log, allocator);
                e.mem.set_u32(SETTING_A, 0x7f80_0001);
                e.mem.set_u32(SETTING_C, 0x3e80_0000);
                e.mem.set_u32(SETTING_D, 0x3f00_0000);
                let this = e.mem.alloc(0x60);
                e.mem.set_u32(this + 8, 0xdead);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmoppbvtreeshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops::layouts::HkpMoppBvTreeShape;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MOPP_QUERY_OBB: u32 = 0x00dd_1bf0;
    const QUERY_RANGE: u32 = 0x0109_1c00;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    type Vec4 = [f32; 4];
    fn logger(e: &mut Engine, address: u32, deref: Option<usize>) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(address, move |e, a| {
            let mut words = a.to_vec();
            if let Some(index) = deref {
                words.extend((0..16).map(|i| e.mem.u32(a[index] + 4 * i)));
            }
            log.borrow_mut().push(words);
            Ret::default()
        });
        calls
    }
    fn shape(e: &mut Engine, slot: u32) -> (u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + slot, CHILD_DOUBLE);
        let child = e.mem.alloc(0x20);
        e.mem.set_u32(child, vtable);
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape + 0x14, 0x1111);
        e.mem.set_u32(shape + 0x18, 0x2222);
        e.mem.set_u32(shape + 0x1c, 0x33);
        store_vec(e, shape + 0x20, [1.0, 2.0, 3.0, 2.0]);
        e.mem.set_u32(shape + 0x34, child);
        (shape, child)
    }
    const CHILD_DOUBLE: u32 = 0x0900_0300;
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const MOPP_QUERY_AABB: u32 = 0x00dd_1da0;
    const MOPP_QUERY_LONG_RAY: u32 = 0x00dd_2df0;
    const MOPP_QUERY_RAY_BUNDLE: u32 = 0x00dd_4870;
    const RAY_LANE_MASKS: u32 = 0x010c_92e0;
    #[test]
    fn query_obb() {
        Diff::new(entry!(
            0x00d5_4350,
            object_ops::hkpmoppbvtreeshape::query_obb(Ptr<HkpMoppBvTreeShape>, u32, u32, f32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.mem.set_f64(QUERY_RANGE, 16777216.0);

            let (shape, _) = shape(e, 0x1c);
            let _calls = logger(e, MOPP_QUERY_OBB, None);
            args![shape, 0x11u32, 0x22u32, 0x7fa0_0000u32, 0x44u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn query_aabb() {
        Diff::new(entry!(
            0x00d5_4380,
            object_ops::hkpmoppbvtreeshape::query_aabb(Ptr<HkpMoppBvTreeShape>, Ptr, u32)
        ))
        .goes_by_address(&[0x00dd_1da0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.mem.set_f64(QUERY_RANGE, 16777216.0);

            let (shape, _) = shape(e, 0x1c);
            let _calls = logger(e, MOPP_QUERY_AABB, Some(2));
            let aabb = e.mem.alloc(0x20);
            store_vec(e, aabb, [0.0, 5.0, -1.0, 10.0]);
            store_vec(e, aabb + 0x10, [1.0e9, 1.0, 100.0, 3.0]);
            args![shape, aabb, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_aabb_impl() {
        Diff::new(entry!(
            0x00d5_4420,
            object_ops::hkpmoppbvtreeshape::get_aabb_impl(Ptr<HkpMoppBvTreeShape>, u32, f32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.mem.set_f64(QUERY_RANGE, 16777216.0);

            let (shape, _child) = shape(e, 0x1c);
            let _calls = logger(e, CHILD_DOUBLE, None);
            args![shape, 0x10u32, 0x7fa0_0000u32, 0x30u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_ray_impl() {
        Diff::new(entry!(
            0x00d5_4520,
            object_ops::hkpmoppbvtreeshape::cast_ray_impl(
                Ptr<HkpMoppBvTreeShape>,
                Ptr,
                u32,
                Ptr,
            ) -> Ptr
        ))
        .goes_by_address(&[0x00dd_2df0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.mem.set_f64(QUERY_RANGE, 16777216.0);

            let (shape, _child) = shape(e, 0x1c);
            let seen: Calls = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            let hit = Rc::new(RefCell::new(1u8));
            let hit_value = Rc::clone(&hit);
            e.register_double(MOPP_QUERY_LONG_RAY, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..12).map(|i| e.mem.u32(a[3] + 4 * i)));
                words.push(e.mem.u32(a[5] + 0x40));
                words.extend([e.mem.u32(a[0] + 0x40), e.mem.u32(a[0] + 0x44)]);
                log.borrow_mut().push(words);
                e.mem.set_u8(a[1], *hit_value.borrow());
                Ret::default()
            });
            let output = e.mem.alloc(0x50);
            e.mem.set_u32(output + 0x40, 1);
            e.mem.set_u32(output + 0x24, 9);
            let result = e.mem.alloc(4);
            args![shape, result, 0x77u32, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_ray_bundle_impl() {
        Diff::new(entry!(
            0x00d5_4610,
            object_ops::hkpmoppbvtreeshape::cast_ray_bundle_impl(
                Ptr<HkpMoppBvTreeShape>,
                Ptr,
                u32,
                Ptr,
                u32,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.mem.set_f64(QUERY_RANGE, 16777216.0);

            let (shape, _child) = shape(e, 0x1c);
            for (lane, mask) in [1u32, 2, 4, 8].into_iter().enumerate() {
                e.mem.set_u32(RAY_LANE_MASKS + 4 * lane as u32, mask);
            }
            let output = e.mem.alloc(0x180);
            for lane in 0..4u32 {
                e.mem.set_u32(output + 0x40 + 0x50 * lane, lane + 1);
            }
            for slot in [0x24, 0x78, 0xcc, 0x120] {
                e.mem.set_u32(output + slot, 9);
            }
            let result = e.mem.alloc(0x10);
            let depths = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&depths);
            e.register_double(MOPP_QUERY_RAY_BUNDLE, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..4).map(|lane| e.mem.u32(a[5] + 0x40 + 0x50 * lane)));
                log.borrow_mut().push(words);

                e.mem.set_u32(a[1], 0x8000_0000);
                e.mem.set_u32(a[1] + 8, 0xbf80_0000);
                Ret::default()
            });
            args![shape, result, 0x77u32, output, 0x88u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcylindershape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const EPSILON: u32 = 0x0104_da4c;
    const EXTENT_LIMIT_DOUBLE: u32 = 0x010d_0f68;
    const FOUR_DOUBLE: u32 = 0x0101_db80;
    const HALF: u32 = 0x0101_6248;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const ID_ANGLE_SCALE: u32 = 0x011b_5be4;
    const INDEX_BIAS: u32 = 0x0103_c7c8;
    const INDEX_OFFSET: u32 = 0x011b_5be8;
    const INDEX_SLOPE: u32 = 0x011b_5be0;
    const LANE_MASK: u32 = 0x010c_bfc0;
    const LARGE_DISTANCE: u32 = 0x0104_da48;
    const MINUS_ONE: u32 = 0x0101_2054;
    const ONES: u32 = 0x010e_c7f0;
    const REFERENCED_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
    const ROOT_HALF_DOUBLE: u32 = 0x010d_0f10;
    const THREE: u32 = 0x0101_7718;
    const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;
    const ZERO: u32 = 0x0101_1d78;
    #[test]
    fn hkp_cylinder_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00d5_71c0,
            object_ops::hkpcylindershape::hkp_cylinder_shape_calc_content_statistics(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c9_0360])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(EPSILON, f32::from_bits(0x3400_0000));
            e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
            e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
            e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
            e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
            e.set_global(INDEX_OFFSET, -1.0f32);
            e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(FOUR_DOUBLE, 4.0f64);
            e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
            e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem
                    .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
            }

            e.register_double(REFERENCED_OBJECT_CALC_CONTENT_STATISTICS, |_, _| {
                Ret::default()
            });

            args![0x1000u32, 0x2000u32, 0x9999u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconvextransformshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use engine_typed::havok::object_ops::layouts::HkpConvexTransformShape;
    type Vec4 = [f32; 4];
    const CONVEX_SHAPE_CONSTRUCTOR: u32 = 0x00c9_e340;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hkp_convex_transform_shape_constructor() {
        Diff::new(entry!(
            0x00d5_d7a0,
            object_ops::hkpconvextransformshape::hkp_convex_transform_shape_constructor(
                Ptr<HkpConvexTransformShape>,
                Ptr,
                Ptr,
                u32,
            )
                -> Ptr<
                HkpConvexTransformShape,
            >
        ))
        .goes_by_address(&[0x00c9_e340])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register_double(CONVEX_SHAPE_CONSTRUCTOR, |_, _| Ret::default());

            let this = e.new_object::<HkpConvexTransformShape>();
            let shape_object = e.mem.alloc(0x20);
            e.mem.set_f32(shape_object + 0x10, 0.25);
            let transform = e.mem.alloc(0x40);
            for index in 0..4u32 {
                store_vec(e, transform + 0x10 * index, [index as f32; 4]);
            }
            args![this, shape_object, transform, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconvexlistshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn list_shape(e: &mut Engine, children: &[u32], capacity: u32) -> (u32, u32) {
        let array = e.mem.alloc(4 * children.len().max(1) as u32);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *child);
        }
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x44, array);
        e.mem.set_u32(this + 0x48, children.len() as u32);
        e.mem.set_u32(this + 0x4c, capacity);
        (this, array)
    }
    #[test]
    fn calc_content_statistics() {
        Diff::new(entry!(
            0x00d5_e480,
            object_ops::hkpconvexlistshape::calc_content_statistics(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_0360])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for (address, answer) in [
                (GET_ALLOCATED_SIZE, 0x777u32),
                (BASE_CALC_CONTENT_STATISTICS, 0),
                (0x0900_000c, 0),
                (0x0900_0014, 0),
            ] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret {
                        eax: answer,
                        ..Ret::default()
                    }
                });
            }
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0xc, 0x0900_000c);
            e.mem.set_u32(table + 0x14, 0x0900_0014);
            let collector = e.mem.alloc(0x20);
            e.mem.set_u32(collector, table);

            let (this, _array) = list_shape(e, &[0x11, 0x22], 0x4000_0003);
            args![this, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hksolverallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const CRITICAL_SECTION_CONSTRUCTOR: u32 = 0x00cf_6da0;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    #[test]
    fn hk_solver_allocator_hk_solver_allocator() {
        Diff::new(entry!(0x00d5_e900, object_ops::hksolverallocator::hk_solver_allocator_hk_solver_allocator(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(CRITICAL_SECTION_CONSTRUCTOR, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
                let object = e.mem.alloc(0x130);
                e.mem.write(object, &[0xcd; 0x130]);

                args![object].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_solver_allocator_set_buffer() {
        Diff::new(entry!(
            0x00d5_e960,
            object_ops::hksolverallocator::hk_solver_allocator_set_buffer(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
            let object = e.mem.alloc(0x130);
            e.mem.write(object, &[0xcd; 0x130]);

            args![object, 0x7000u32, 0x300u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_94_inserts_a_zero_third_word {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn inserts_a_zero_third_word() {
        Diff::new(entry!(
            0x00d5_ed80,
            object_ops::support_94_inserts_a_zero_third_word::inserts_a_zero_third_word(
                Ptr, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(0x00d5_ecc0, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);

            args![this, 1u32, 2u32, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkleakdetectallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EMPTY: u32 = 0xffff_ffff;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const GET_CALL_STACK: u32 = 0x00da_2b50;
    const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;
    const GET_STACK_TRACE: u32 = 0x00da_2b20;
    const HK_SNPRINTF: u32 = 0x00cb_0f60;
    const INSERT_CALL_STACK: u32 = 0x00da_2bd0;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const MAP_INSERT: u32 = 0x00d5_f480;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00d2_caa0;
    const MEM_SET: u32 = 0x00d2_cab0;
    const SNAPSHOT_CLEAR: u32 = 0x00dd_6ec0;
    const STRING_MEM_COPY: u32 = 0x00cb_1260;
    const UNKNOWN_NAME: u32 = 0x010d_4e08;
    const WIN_MAIN: u32 = 0x010d_4e00;
    const CHILD_ALLOC: u32 = 0x0900_7001;
    const CHILD_FREE: u32 = 0x0900_7002;
    const CHILD_SIZE: u32 = 0x0900_7004;
    const CHILD_STATS: u32 = 0x0900_7003;
    const CHILD_VTABLE: u32 = 0x0128_6000;
    const COUNT_CELL: u32 = 0x0127_0804;
    const ERROR_FUNCTION: u32 = 0x0900_7007;
    const FIRST_SIZE: u32 = 0x0900_7005;
    const FIRST_VTABLE: u32 = 0x0128_6100;
    const ROUTER_CELL: u32 = 0x0127_0800;
    const SECOND_ALLOC: u32 = 0x0900_7006;
    const SECOND_VTABLE: u32 = 0x0128_6200;
    type Texts = Rc<RefCell<Vec<(String, u32)>>>;
    fn allocator(e: &mut Engine, with_tracer: bool) -> (u32, u32) {
        let object = e.mem.alloc(0x50);
        let child = e.mem.alloc(8);
        e.mem.set_u32(child, CHILD_VTABLE);
        let map = new_map(e);
        if with_tracer {
            e.mem.set_u32(object + 4, 0x1234);
        }
        e.mem.set_u32(object + 0x30, child);
        e.mem.set_u32(object + 0x34, 0x5678);
        e.mem.set_u32(object + 0x38, ERROR_FUNCTION);
        e.mem.set_u32(object + 0x3c, 0x9abc);
        e.mem.set_u32(object + 0x40, map);
        (object, map)
    }
    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn put_entry(e: &mut Engine, map: u32, key: u32, entry: u32, size: u32, flag: u32) {
        let slots = e.mem.u32(map);
        let mask = e.mem.u32(map + 8);
        let mut slot = (key >> 4).wrapping_mul(0x9e37_79b1) & mask;
        while e.mem.u32(slots + 16 * slot) != EMPTY {
            slot = (slot + 1) & mask;
        }
        let at = slots + 16 * slot;
        e.mem.set_u32(at, key);
        e.mem.set_u32(at + 4, entry);
        e.mem.set_u32(at + 8, size);
        e.mem.set_u32(at + 0xc, flag);
        let count = e.mem.u32(map + 4);
        e.mem.set_u32(map + 4, count + 1);
    }
    fn new_map(e: &mut Engine) -> u32 {
        let map = e.mem.alloc(0xc);
        let slots = e.mem.alloc(8 * 16);
        for slot in 0..8 {
            e.mem.set_u32(slots + 16 * slot, EMPTY);
        }
        e.mem.set_u32(map, slots);
        e.mem.set_u32(map + 8, 7);
        map
    }
    #[test]
    fn hk_leak_detect_allocator_get_memory_statistics() {
        Diff::new(entry!(0x00d5_ee60, object_ops::hkleakdetectallocator::hk_leak_detect_allocator_get_memory_statistics(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0127_0000, 0x1000);
                e.map(0x0126_9000, 0x1000);
                e.map(0x010d_1000, 0x1000);
                e.map(0x010d_4000, 0x2000);
                e.mem.set_cstr(WIN_MAIN, b"WinMain");
                e.mem.set_cstr(UNKNOWN_NAME, b"(unknown)");
                e.put_vtable(
                    CHILD_VTABLE,
                    &[
                        0,
                        CHILD_ALLOC,
                        CHILD_FREE,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        CHILD_STATS,
                        CHILD_SIZE,
                    ],
                );
                e.put_vtable(FIRST_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, FIRST_SIZE]);
                e.put_vtable(SECOND_VTABLE, &[0, SECOND_ALLOC]);
                let first = e.mem.alloc(8);
                e.mem.set_u32(first, FIRST_VTABLE);
                let second = e.mem.alloc(8);
                e.mem.set_u32(second, SECOND_VTABLE);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, first);
                e.mem.set_u32(router + 0x14, second);
                e.mem.set_u32(ROUTER_CELL, router);
                e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
                e.register(CHILD_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(CHILD_FREE, |e, a| {
                    e.mem.free(a[1]);
                    Ret::default()
                });
                e.register(CHILD_STATS, |_, _| 0x5151u32.into_ret());
                e.register(CHILD_SIZE, |_, a| (a[2] + 0x10).into_ret());
                e.register(FIRST_SIZE, noop);
                e.register(SECOND_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
                for address in [
                    ENTER_CRITICAL_SECTION,
                    LEAVE_CRITICAL_SECTION,
                    SNAPSHOT_CLEAR,
                    HK_SNPRINTF,
                ] {
                    e.register(address, noop);
                }
                e.register(GET_CURRENT_PROCESS, |_, _| 0x4242u32.into_ret());
                e.register(MEM_SET, |e, a| {
                    let bytes = vec![a[1] as u8; a[2] as usize];
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                for address in [MEM_COPY, STRING_MEM_COPY] {
                    e.register(address, |e, a| {
                        let bytes = e.mem.bytes(a[1], a[2]);
                        e.mem.write(a[0], &bytes);
                        Ret::default()
                    });
                }
                e.register(GET_STACK_TRACE, |e, a| {
                    for (i, word) in [0x31u32, 0x32, 0x33].into_iter().enumerate() {
                        e.mem.set_u32(a[1] + 4 * i as u32, word);
                    }
                    3u32.into_ret()
                });
                e.register(INSERT_CALL_STACK, |_, _| 0x77u32.into_ret());
                e.register(GET_CALL_STACK, |e, a| {
                    let count = e.mem.u32(COUNT_CELL).min(a[3]);
                    for i in 0..count {
                        e.mem.set_u32(a[2] + 4 * i, 0xa1 + i);
                    }
                    count.into_ret()
                });
                e.register(MAP_INSERT, |e, a| {
                    put_entry(e, a[0], a[2], a[3], a[4], a[5]);
                    Ret::default()
                });
                let texts: Texts = Rc::default();
                let log = Rc::clone(&texts);
                e.register_double(ERROR_FUNCTION, move |e, a| {
                    let text = String::from_utf8_lossy(&e.mem.cstr(a[0])).into_owned();
                    log.borrow_mut().push((text, a[1]));
                    Ret::default()
                });

                let _ = texts;
                let (object, _) = allocator(e, false);
                args![object, 0x44u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkfreelistallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const FREE_LIST_IS_OK: u32 = 0x00dd_7140;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    fn list_at(e: &mut Engine, allocator: u32, index: u32, list: u32) {
        e.mem.set_u32(allocator + 0x190 + 4 * index, list);
    }
    fn list_block(e: &mut Engine) -> u32 {
        e.mem.alloc(0x80)
    }
    fn zeroed_allocator(e: &mut Engine) -> u32 {
        e.mem.alloc(0xaa8)
    }
    const LARGE_VTABLE: u32 = 0x0900_2000;
    const SLOT_TARGET_A: u32 = 0x0900_0101;
    fn vtable_at(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
        e.map(address, 0x80);
        for (offset, target) in slots {
            e.mem.set_u32(address + offset, *target);
        }
    }
    const OSTREAM_PRINTF: u32 = 0x00cc_0410;
    const OWN_VTABLE: u32 = 0x0900_2200;
    const FREE_LIST_CALL_00DD7380: u32 = 0x00dd_7380;
    const FREE_LIST_FIND_GARBAGE: u32 = 0x00dd_7680;
    const FREE_LIST_ADD_SPACE: u32 = 0x00dd_7540;
    const SET_OUT_OF_MEMORY_STATE: u32 = 0x00d8_8040;
    fn buf_alloc_setup(e: &mut Engine) -> (u32, u32, u32) {
        let allocator = zeroed_allocator(e);
        let list = list_block(e);
        e.mem.set_u32(list + 4, 0x40);
        e.mem.set_u32(list + 0x28, 3);
        e.mem.set_u32(allocator + 0xec + 4 * 4, list);
        e.mem.set_u32(allocator + 0xa94, 0xffff_0000);
        let size = e.mem.alloc(4);
        e.mem.set_u32(size, 0x3c);
        (allocator, list, size)
    }
    const PARENT_VTABLE: u32 = 0x0900_2100;
    const SLOT_TARGET_C: u32 = 0x0900_0103;
    #[test]
    fn hk_free_list_allocator_is_ok() {
        Diff::new(entry!(0x00d5_f890, object_ops::hkfreelistallocator::hk_free_list_allocator_is_ok(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
                e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

                e.register(FREE_LIST_IS_OK, |e, a| {
                    let answer = e.mem.u8(a[0] + 0x34);
                    e.mem.set_u8(a[1], answer);
                    Ret::default()
                });
                let allocator = zeroed_allocator(e);
                let lists = [list_block(e), list_block(e), list_block(e)];
                for (i, list) in lists.iter().enumerate() {
                    list_at(e, allocator, i as u32, *list);
                    e.mem.set_u8(list + 0x34, 1);
                }
                e.mem.set_u32(allocator + 0x234, 3);
                let out = e.mem.alloc(4);
                e.mem.set_u8(out, 0x77);

                args![allocator, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_get_allocated_size() {
        Diff::new(entry!(0x00d5_f910, object_ops::hkfreelistallocator::hk_free_list_allocator_get_allocated_size(Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
                e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

                let allocator = zeroed_allocator(e);
                e.mem.set_u32(allocator + 0x28, LARGE_VTABLE);
                vtable_at(e, LARGE_VTABLE, &[(0x10, SLOT_TARGET_A)]);
                e.register(SLOT_TARGET_A, |_, a| Ret {
                    eax: 0x4242 + a[2],
                    ..Ret::default()
                });
                let list = list_block(e);
                e.mem.set_u32(list + 4, 0x30);

                e.mem.set_u32(allocator + 0xec + 2 * 4, list);
                args![allocator, 0x5000u32, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_print_statistics() {
        Diff::new(entry!(
            0x00d5_f950,
            object_ops::hkfreelistallocator::hk_free_list_allocator_print_statistics(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(OSTREAM_PRINTF, |_, _| Ret::default());

            args![0x7000u32, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_block_alloc() {
        Diff::new(entry!(0x00d5_f970, object_ops::hkfreelistallocator::hk_free_list_allocator_block_alloc(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
                e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

                let allocator = zeroed_allocator(e);
                e.mem.set_u32(allocator, OWN_VTABLE);
                vtable_at(e, OWN_VTABLE, &[(0xc, SLOT_TARGET_A)]);
                e.register(SLOT_TARGET_A, |e, a| Ret {
                    eax: e.mem.u32(a[1]) + 0x1000,
                    ..Ret::default()
                });
                args![allocator, 0x30u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_block_free() {
        Diff::new(entry!(
            0x00d5_f980,
            object_ops::hkfreelistallocator::hk_free_list_allocator_block_free(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            let allocator = zeroed_allocator(e);
            e.mem.set_u32(allocator + 0x28, LARGE_VTABLE);
            vtable_at(e, LARGE_VTABLE, &[(8, SLOT_TARGET_A)]);
            e.register(SLOT_TARGET_A, |_, _| Ret::default());
            let list = list_block(e);
            e.mem.set_u32(list + 4, 0x20);
            e.mem.set_u32(list, 0x7777);
            e.mem.set_u32(list + 0x28, 3);
            e.mem.set_u32(allocator + 0xec + 2 * 4, list);
            let block = e.mem.alloc(0x20);
            e.mem.set_u32(allocator + 0x1c, 0x100);

            args![allocator, block, 0x1fu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_block_free_batch() {
        Diff::new(entry!(
            0x00d5_f9f0,
            object_ops::hkfreelistallocator::hk_free_list_allocator_block_free_batch(
                Ptr, u32, i32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            let allocator = zeroed_allocator(e);
            e.mem.set_u32(allocator + 0x28, LARGE_VTABLE);
            vtable_at(e, LARGE_VTABLE, &[(8, SLOT_TARGET_A)]);
            e.register(SLOT_TARGET_A, |_, _| Ret::default());
            let list = list_block(e);
            e.mem.set_u32(list + 4, 0x20);
            e.mem.set_u32(list, 0x7777);
            e.mem.set_u32(list + 0x28, 5);
            e.mem.set_u32(allocator + 0xec + 2 * 4, list);
            let first = e.mem.alloc(0x20);
            let third = e.mem.alloc(0x20);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(array, first);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, third);
            args![allocator, array, 3u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_optimize() {
        Diff::new(entry!(
            0x00d5_fbb0,
            object_ops::hkfreelistallocator::hk_free_list_allocator_optimize(Ptr)
        ))
        .goes_by_address(&[0x00dd_7680, 0x00dd_7380])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            e.register(FREE_LIST_FIND_GARBAGE, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x34),
                ..Ret::default()
            });
            e.register(FREE_LIST_CALL_00DD7380, |e, a| {
                let count = e.mem.u32(a[0] + 0x28);
                e.mem.set_u32(a[0] + 0x28, count - 1);
                Ret::default()
            });
            let allocator = zeroed_allocator(e);
            let (first, second) = (list_block(e), list_block(e));
            for (list, garbage) in [(first, 5u32), (second, 0)] {
                e.mem.set_u32(list + 4, 0x20);
                e.mem.set_u32(list + 0x28, 8);
                e.mem.set_u32(list + 0x14, 100);
                e.mem.set_u32(list + 0x34, garbage);
            }
            list_at(e, allocator, 0, first);
            list_at(e, allocator, 1, second);
            e.mem.set_u32(allocator + 0x234, 2);

            args![allocator].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_release_unused_pages_to_system_memory() {
        Diff::new(entry!(0x00d5_fc30, object_ops::hkfreelistallocator::hk_free_list_allocator_release_unused_pages_to_system_memory(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
                e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

                let allocator = zeroed_allocator(e);
                e.mem.set_u32(allocator, OWN_VTABLE);
                vtable_at(e, OWN_VTABLE, &[(0x40, SLOT_TARGET_A)]);
                e.register(SLOT_TARGET_A, |_, a| Ret {
                    eax: 0x99 + a[0],
                    ..Ret::default()
                });
                args![allocator].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_buf_alloc() {
        Diff::new(entry!(0x00d5_fca0, object_ops::hkfreelistallocator::hk_free_list_allocator_buf_alloc(Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
                e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

                e.register(FREE_LIST_ADD_SPACE, |_, _| Ret {
                    eax: 0x7777,
                    ..Ret::default()
                });
                e.register(SET_OUT_OF_MEMORY_STATE, |_, _| Ret::default());
                let (allocator, list, size) = buf_alloc_setup(e);

                let head = e.mem.alloc(8);
                e.mem.set_u32(head, 0x6666);
                e.mem.set_u32(list, head);
                e.mem.set_u32(allocator + 0xe8, 0x500);
                args![allocator, size].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_block_alloc_batch() {
        Diff::new(entry!(
            0x00d5_fd70,
            object_ops::hkfreelistallocator::hk_free_list_allocator_block_alloc_batch(
                Ptr, u32, i32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            e.register(FREE_LIST_ADD_SPACE, |_, _| Ret {
                eax: 0x2000,
                ..Ret::default()
            });
            e.register(SET_OUT_OF_MEMORY_STATE, |_, _| Ret::default());
            let (allocator, list, _) = buf_alloc_setup(e);
            e.mem.set_u32(list + 4, 0x10);
            e.mem.set_u32(list + 0x28, 10);
            e.mem.set_u32(allocator + 0xec + 4 * 4, list);
            let (second, first) = (e.mem.alloc(8), e.mem.alloc(8));
            e.mem.set_u32(first, second);
            e.mem.set_u32(second, 0);
            e.mem.set_u32(list, first);
            e.mem.set_u32(list + 0x20, 0x1000);
            e.mem.set_u32(list + 0x24, 0x1020);
            let array = e.mem.alloc(0x20);
            args![allocator, array, 5u32, 0x3cu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_walk_memory() {
        Diff::new(entry!(0x00d6_00c0, object_ops::hkfreelistallocator::hk_free_list_allocator_walk_memory(Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
                e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

                let allocator = zeroed_allocator(e);
                let parent = e.mem.alloc(8);
                e.mem.set_u32(parent, PARENT_VTABLE);
                e.mem.set_u32(allocator + 0x24, parent);
                vtable_at(e, PARENT_VTABLE, &[(0x24, SLOT_TARGET_C)]);
                e.register(SLOT_TARGET_C, |_, _| Ret::default());

                args![allocator, 0x7000u32, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkoarchive {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_COPY: u32 = 0x00cb_1260;
    fn archive(e: &mut Engine, writer: u32, swap: u8) -> u32 {
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, writer);
        e.mem.set_u8(this + 0xc, swap);
        this
    }
    fn writer(e: &mut Engine) -> (u32, Writes) {
        let writes: Writes = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&writes);
        e.register_double(WRITE_DOUBLE, move |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            seen.borrow_mut().push((a[1], a[2], bytes));
            Ret {
                eax: 7,
                ..Ret::default()
            }
        });
        e.register(OK_DOUBLE, |_, _| Ret {
            eax: 9,
            ..Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, OK_DOUBLE);
        e.mem.set_u32(vtable + 0x10, WRITE_DOUBLE);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        (object, writes)
    }
    const OK_DOUBLE: u32 = 0x0900_0020;
    const WRITE_DOUBLE: u32 = 0x0900_0010;
    type Writes = Rc<RefCell<Vec<(u32, u32, Vec<u8>)>>>;
    #[test]
    fn hk_oarchive_is_ok() {
        Diff::new(entry!(0x00d6_07e0, object_ops::hkoarchive::hk_oarchive_is_ok(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.register(MEMORY_COPY, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });

                let (w, _) = writer(e);
                let this = archive(e, w, 0);

                args![this, 0x55u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_94_makes_the_block_and_stores_the_answer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn makes_the_block_and_stores_the_answer() {
        Diff::new(entry!(0x00d6_0b40, object_ops::support_94_makes_the_block_and_stores_the_answer::makes_the_block_and_stores_the_answer(Ptr, u32, u8) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 4, 0x0900_0151);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register(0x0900_0151, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register(0x00cc_06f0, |_, a| Ret {
                    eax: a[0] + 0x1000,
                    ..Ret::default()
                });
                let this = e.mem.alloc(0x20);

                args![this, 0x3000u32, 0x1_0007u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_94_replaces_the_first_or_every_match {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_LENGTH: u32 = 0x00cb_10d0;
    const ALLOCATOR: u32 = 0x0900_0300;
    const ALLOCATOR_ALLOCATE: u32 = 0x0900_0002;
    const ALLOCATOR_FREE: u32 = 0x0900_0001;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0100;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const ROUTER: u32 = 0x0900_0200;
    fn buffer(e: &mut Engine, text: &[u8], capacity: u32) -> Ptr {
        let this = Ptr::new(e.mem.alloc(0x10));
        let data = e
            .mem
            .alloc((capacity & 0x3fff_ffff).max(text.len() as u32 + 1));
        e.mem.write(data, text);
        e.mem.set_u32(this.addr(), data);
        e.mem.set_u32(this.addr() + 4, text.len() as u32 + 1);
        e.mem.set_u32(this.addr() + 8, capacity);
        this
    }

    #[test]
    fn replaces_the_first_or_every_match() {
        Diff::new(entry!(0x00d6_1840, object_ops::support_94_replaces_the_first_or_every_match::replaces_the_first_or_every_match(Ptr, u8, u8, u32) -> bool))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0900_0000, 0x1000);
                e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0xc, ALLOCATOR_ALLOCATE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, ALLOCATOR_FREE);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: ROUTER,
                    ..Ret::default()
                });
                e.register(STRING_LENGTH, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let seen = Rc::clone(&log);
                e.register_double(ALLOCATOR_FREE, move |_, a| {
                    seen.borrow_mut().push((ALLOCATOR_FREE, a.to_vec()));
                    Ret::default()
                });
                e.register(ALLOCATOR_ALLOCATE, |e, a| {
                    let requested = e.mem.u32(a[1]);
                    let granted = requested + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(0x00c9_0940, move |e, a| {
                    seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
                    let (array, element) = (a[1], a[2]);
                    let data = e.mem.alloc(8 * element);
                    let size = e.mem.u32(array + 4);
                    if size > 0 {
                        let bytes = e.mem.bytes(e.mem.u32(array), size * element);
                        e.mem.write(data, &bytes);
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, 8);
                    Ret::default()
                });
                let _ = log;
                let this = buffer(e, b"a-b-c", 8);
                args![this, b'-' as u32, b'_' as u32, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copies_into_a_buffer_that_is_large_enough() {
        Diff::new(entry!(0x00d6_19d0, object_ops::support_94_replaces_the_first_or_every_match::copies_into_a_buffer_that_is_large_enough(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0900_0000, 0x1000);
                e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0xc, ALLOCATOR_ALLOCATE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, ALLOCATOR_FREE);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: ROUTER,
                    ..Ret::default()
                });
                e.register(STRING_LENGTH, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let seen = Rc::clone(&log);
                e.register_double(ALLOCATOR_FREE, move |_, a| {
                    seen.borrow_mut().push((ALLOCATOR_FREE, a.to_vec()));
                    Ret::default()
                });
                e.register(ALLOCATOR_ALLOCATE, |e, a| {
                    let requested = e.mem.u32(a[1]);
                    let granted = requested + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(0x00c9_0940, move |e, a| {
                    seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
                    let (array, element) = (a[1], a[2]);
                    let data = e.mem.alloc(8 * element);
                    let size = e.mem.u32(array + 4);
                    if size > 0 {
                        let bytes = e.mem.bytes(e.mem.u32(array), size * element);
                        e.mem.write(data, &bytes);
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, 8);
                    Ret::default()
                });
                let other = buffer(e, b"hello", 8);
                let this = buffer(e, b"ab", 16);
                let _data = e.mem.u32(this.addr());
                args![this, other].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkstringbuf {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use engine_typed::havok::object_ops::layouts::HkStringBuf;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_CPY: u32 = 0x00cb_1260;
    const STR_LEN: u32 = 0x00cb_10d0;
    fn buffer(e: &mut Engine) -> u32 {
        e.mem.alloc(0x8c)
    }
    fn install(e: &mut Engine) {
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0xc, TEMP_ALLOCATOR);
        answer(e, GET_MEMORY_ROUTER, router);
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(MEM_CPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, count) = (a[1], a[2]);
            let block = e.mem.alloc(count);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for i in 0..size.min(count) {
                let byte = e.mem.u8(old + i);
                e.mem.set_u8(block + i, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
    }
    const TEMP_ALLOCATOR: u32 = 0x00a1_10c0;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    #[test]
    fn reserves_one_byte_only_for_a_zero_capacity() {
        Diff::new(entry!(
            0x00d6_1cc0,
            object_ops::hkstringbuf::reserves_one_byte_only_for_a_zero_capacity(Ptr<HkStringBuf>)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install(e);

            let this = buffer(e);

            e.mem.set_u32(this + 8, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_94_replaces_a_range_within_the_capacity {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEM_MOVE: u32 = 0x00d2_cc70;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn put_text(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(at, text);
        at
    }
    #[test]
    fn replaces_a_range_within_the_capacity() {
        Diff::new(entry!(0x00d6_25a0, object_ops::support_94_replaces_a_range_within_the_capacity::replaces_a_range_within_the_capacity(Ptr, u32, i32, i32, u32, i32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let text: &[u8] = b"hello world";
                let capacity: u32 = 32;

                let log: Log = Rc::default();
                let this = e.mem.alloc(0x10);
                let data = e.mem.alloc(capacity.max(text.len() as u32 + 1));
                e.mem.write(data, text);
                e.mem.set_u32(this, data);
                e.mem.set_u32(this + 4, text.len() as u32 + 1);
                e.mem.set_u32(this + 8, capacity);
                let seen = Rc::clone(&log);
                e.register_double(MEM_MOVE, move |e, a| {
                    seen.borrow_mut().push((MEM_MOVE, a.to_vec()));
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    seen.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    let array = a[1];
                    let bytes = e.mem.bytes(e.mem.u32(array), e.mem.u32(array + 4));
                    let data = e.mem.alloc(a[2]);
                    e.mem.write(data, &bytes);
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, a[2]);
                    Ret::default()
                });

                let new = put_text(e, b"big");
                args![this, 0x77u32, 6i32, 5i32, new, 3i32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpworldmemoryviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    type ConstructorCall = (Vec<u32>, u16);
    #[test]
    fn builds_the_object_and_answers_its_second_base() {
        Diff::new(entry!(0x00d6_32c0, object_ops::hkpworldmemoryviewer::builds_the_object_and_answers_its_second_base(u32) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00d6_3280]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                let seen: Rc<RefCell<Vec<ConstructorCall>>> = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00d6_3280, move |e, a| {
                    log.borrow_mut().push((a.to_vec(), e.mem.u16(a[0] + 4)));
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                args![0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_95_keeps_an_entity_of_a_derived_class_and_takes_a_reference {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const CLASS_DERIVES: u32 = 0x00d4_6d80;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const TYPE_REGISTRY: u32 = 0x0126_8b08;
    const VEHICLE_CLASS_NAME: u32 = 0x010d_17d0;
    const BY_NAME: u32 = 0x0900_0140;
    const BY_NAME_VTABLE: u32 = 0x0900_0160;
    const BY_OBJECT: u32 = 0x0900_0180;
    const BY_OBJECT_VTABLE: u32 = 0x0900_01a0;
    const CONTROL: u32 = 0x0900_0200;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const REGISTRY: u32 = 0x0900_0100;
    const REGISTRY_VTABLE: u32 = 0x0900_0120;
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
    fn keeps_an_entity_of_a_derived_class_and_takes_a_reference() {
        Diff::new(entry!(0x00d6_35e0, object_ops::support_95_keeps_an_entity_of_a_derived_class_and_takes_a_reference::keeps_an_entity_of_a_derived_class_and_takes_a_reference(Ptr, u32)))

            .goes_by_address(&[0x00d4_6d80,0x00c8_5750,0x00c9_0940]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let vehicle_class: u32 = 0xc1;
                let entity_class: u32 = 0xe1;
                let derived: u8 = 1;

                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                e.mem.set_u32(CONTROL, vehicle_class);
                e.mem.set_u32(CONTROL + 4, entity_class);
                e.mem.set_u32(CONTROL + 8, u32::from(derived));
                e.set_global(TYPE_REGISTRY, REGISTRY);
                e.mem.set_u32(REGISTRY, REGISTRY_VTABLE);
                e.mem.set_u32(REGISTRY_VTABLE + 0x10, 0x0900_0301);
                e.mem.set_u32(REGISTRY_VTABLE + 0x14, 0x0900_0302);
                e.mem.set_u32(BY_NAME, BY_NAME_VTABLE);
                e.mem.set_u32(BY_NAME_VTABLE + 0x10, 0x0900_0303);
                e.mem.set_u32(BY_OBJECT, BY_OBJECT_VTABLE);
                e.mem.set_u32(BY_OBJECT_VTABLE + 0x10, 0x0900_0304);
                e.register(0x0900_0301, |_, _| Ret {
                    eax: BY_NAME,
                    ..Ret::default()
                });
                e.register(0x0900_0302, |_, _| Ret {
                    eax: BY_OBJECT,
                    ..Ret::default()
                });
                e.register(0x0900_0303, |e, a| {
                    assert_eq!(a, &[BY_NAME, VEHICLE_CLASS_NAME][..]);
                    Ret {
                        eax: e.mem.u32(CONTROL),
                        ..Ret::default()
                    }
                });
                e.register(0x0900_0304, |e, a| {
                    assert_eq!(a[0], BY_OBJECT);
                    Ret {
                        eax: e.mem.u32(CONTROL + 4),
                        ..Ret::default()
                    }
                });
                let log: Log = Rc::default();
                let seen = Rc::clone(&log);
                e.register_double(CLASS_DERIVES, move |e, a| {
                    seen.borrow_mut().push((CLASS_DERIVES, a.to_vec()));
                    e.mem.set_u8(a[1], e.mem.u32(CONTROL + 8) as u8);
                    Ret {
                        eax: a[1],
                        ..Ret::default()
                    }
                });
                record(e, &log, ADD_REFERENCE, 0);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, 0x5555);
                record(e, &log, MEMORY_ROUTER, router);
                let seen = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    seen.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let array = a[1];
                    let data = e.mem.alloc(64);
                    let size = e.mem.u32(array + 4);
                    for i in 0..size {
                        let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                        e.mem.set_u32(data + 4 * i, word);
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, 16);
                    Ret::default()
                });
                let this = e.mem.alloc(0x20);

                e.mem.set_u32(this + 8, 0);
                e.mem.set_u32(this + 0xc, 0);
                e.mem.set_u32(this + 0x10, 0);
                args![this, 0x4321u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_95_answers_the_registered_process_id {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SHAPE_VIEWER_PROCESS_ID: u32 = 0x0126_8fe0;
    const WORLD_ADD_PHANTOM_LISTENER: u32 = 0x00c9_3860;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_REMOVE_PHANTOM_LISTENER: u32 = 0x00c9_17f0;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;
    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
    const ALLOCATOR: u32 = 0x0900_0120;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;
    const FREE_ARRAY: u32 = 0x0900_0203;
    const HANDLER: u32 = 0x0900_0180;
    const HANDLER_CALL: u32 = 0x0900_0206;
    const HANDLER_VTABLE: u32 = 0x0900_01a0;
    const LISTENER_ADDED: u32 = 0x0900_0204;
    const LISTENER_REMOVED: u32 = 0x0900_0205;
    const LISTENER_VTABLE: u32 = 0x0900_0160;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const ROUTER: u32 = 0x0900_0100;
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
    const PHANTOM_REGISTERED_TAG: u32 = 0x0126_8ff0;
    fn phantom_list(e: &mut Engine, phantoms: &[u32]) -> u32 {
        let block = e.mem.alloc(0x40);
        let this = block + 0x10;
        let data = e.mem.alloc(4 * phantoms.len() as u32 + 4);
        for (i, p) in phantoms.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *p);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, phantoms.len() as u32);
        e.mem.set_u32(this - 0x10, HANDLER);
        this
    }
    #[test]
    fn answers_the_registered_process_id() {
        Diff::new(entry!(0x00d6_61d0, object_ops::support_95_answers_the_registered_process_id::answers_the_registered_process_id() -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::default();
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
                e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
                e.mem.set_u32(HANDLER, HANDLER_VTABLE);
                e.mem.set_u32(HANDLER_VTABLE + 0x14, HANDLER_CALL);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    LISTENER_ADDED,
                    LISTENER_REMOVED,
                    HANDLER_CALL,
                    WORLD_ADD_PHANTOM_LISTENER,
                    WORLD_REMOVE_PHANTOM_LISTENER,
                    WORLD_ADD_POST_SIMULATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    WORLD_VIEWER_CONSTRUCT,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let _ = log;
                e.set_global(SHAPE_VIEWER_PROCESS_ID, 0x4242u32);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn swaps_the_last_phantom_in_and_tells_the_display_handler() {
        Diff::new(entry!(0x00d6_6390, object_ops::support_95_answers_the_registered_process_id::swaps_the_last_phantom_in_and_tells_the_display_handler(Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::default();
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
                e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
                e.mem.set_u32(HANDLER, HANDLER_VTABLE);
                e.mem.set_u32(HANDLER_VTABLE + 0x14, HANDLER_CALL);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    LISTENER_ADDED,
                    LISTENER_REMOVED,
                    HANDLER_CALL,
                    WORLD_ADD_PHANTOM_LISTENER,
                    WORLD_REMOVE_PHANTOM_LISTENER,
                    WORLD_ADD_POST_SIMULATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    WORLD_VIEWER_CONSTRUCT,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                e.set_global(PHANTOM_REGISTERED_TAG, 0x55u32);
                let first = e.mem.alloc(0x20);
                let second = e.mem.alloc(0x20);
                let third = e.mem.alloc(0x20);
                e.mem.set_u32(first + 0x10, 0x71);
                e.mem.set_u32(second + 0x10, 0x72);
                let this = phantom_list(e, &[first, second, third]);
                args![this, first].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpphantomdisplayviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;

    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn allocates_and_initialises_the_block() {
        Diff::new(entry!(0x00d6_6730, object_ops::hkpphantomdisplayviewer::allocates_and_initialises_the_block() -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmousepickingviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    #[test]
    fn hkp_mouse_picking_viewer_register_viewer() {
        Diff::new(entry!(
            0x00d6_6c90,
            object_ops::hkpmousepickingviewer::hkp_mouse_picking_viewer_register_viewer()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_u32(PROCESS_FACTORY, 0x4321);
            e.register_double(REGISTER_PROCESS, |_, _| Ret {
                eax: 0x1357,
                ..Ret::default()
            });

            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_95_answers_the_registered_process_id_group_146 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MOUSE_PICKING_PROCESS_ID: u32 = 0x0126_8ff8;
    const WORLD_ADD_ISLAND_LISTENER: u32 = 0x00c9_3820;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_REMOVE_ISLAND_LISTENER: u32 = 0x00c9_17a0;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;
    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
    const ALLOCATOR: u32 = 0x0900_0120;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;
    const ELEMENT_DESTRUCTOR: u32 = 0x0900_0206;
    const ELEMENT_VTABLE: u32 = 0x0900_0180;
    const FREE_ARRAY: u32 = 0x0900_0203;
    const LISTENER_ADDED: u32 = 0x0900_0204;
    const LISTENER_REMOVED: u32 = 0x0900_0205;
    const LISTENER_VTABLE: u32 = 0x0900_0160;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const ROUTER: u32 = 0x0900_0100;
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
    fn entity_array(e: &mut Engine, values: &[u32]) -> u32 {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(4 * values.len() as u32 + 4);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, values.len() as u32);
        e.mem.set_u32(this + 0x10, values.len() as u32 + 1);
        this
    }
    #[test]
    fn answers_the_registered_process_id() {
        Diff::new(entry!(0x00d6_6ed0, object_ops::support_95_answers_the_registered_process_id_group_146::answers_the_registered_process_id() -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::default();
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
                e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
                e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    LISTENER_ADDED,
                    LISTENER_REMOVED,
                    ELEMENT_DESTRUCTOR,
                    WORLD_ADD_ISLAND_LISTENER,
                    WORLD_REMOVE_ISLAND_LISTENER,
                    WORLD_ADD_POST_SIMULATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    WORLD_VIEWER_CONSTRUCT,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let _ = log;
                e.set_global(MOUSE_PICKING_PROCESS_ID, 0x4242u32);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn swaps_the_last_entity_into_the_hole() {
        Diff::new(entry!(0x00d6_7170, object_ops::support_95_answers_the_registered_process_id_group_146::swaps_the_last_entity_into_the_hole(Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::default();
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
                e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
                e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    LISTENER_ADDED,
                    LISTENER_REMOVED,
                    ELEMENT_DESTRUCTOR,
                    WORLD_ADD_ISLAND_LISTENER,
                    WORLD_REMOVE_ISLAND_LISTENER,
                    WORLD_ADD_POST_SIMULATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    WORLD_VIEWER_CONSTRUCT,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let _ = log;
                let this = entity_array(e, &[10, 20, 30]);
                args![this, 10u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn appends_and_grows_when_full() {
        Diff::new(entry!(0x00d6_71b0, object_ops::support_95_answers_the_registered_process_id_group_146::appends_and_grows_when_full(Ptr, u32)))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::default();
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
                e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
                e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    LISTENER_ADDED,
                    LISTENER_REMOVED,
                    ELEMENT_DESTRUCTOR,
                    WORLD_ADD_ISLAND_LISTENER,
                    WORLD_REMOVE_ISLAND_LISTENER,
                    WORLD_ADD_POST_SIMULATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    WORLD_VIEWER_CONSTRUCT,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let this = entity_array(e, &[10]);
                args![this, 20u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn sets_up_the_inertia_viewer() {
        Diff::new(entry!(0x00d6_71f0, object_ops::support_95_answers_the_registered_process_id_group_146::sets_up_the_inertia_viewer(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00dd_ccb0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::default();
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
                e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
                e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    LISTENER_ADDED,
                    LISTENER_REMOVED,
                    ELEMENT_DESTRUCTOR,
                    WORLD_ADD_ISLAND_LISTENER,
                    WORLD_REMOVE_ISLAND_LISTENER,
                    WORLD_ADD_POST_SIMULATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    WORLD_VIEWER_CONSTRUCT,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let this = e.mem.alloc(0x60);
                args![this, 0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpactivecontactpointviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const REGISTER: u32 = 0x00dd_9380;
    const REGISTRY: u32 = 0x0126_9cd0;
    const VIEWER_ID: u32 = 0x0126_900c;
    #[test]
    fn hkp_active_contact_point_viewer_register_viewer() {
        Diff::new(entry!(0x00d6_88d0, object_ops::hkpactivecontactpointviewer::hkp_active_contact_point_viewer_register_viewer()))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for address in [REGISTRY, VIEWER_ID] {
                    e.map(address, 4);
                }
                e.mem.set_u32(REGISTRY, 0x5000);
                e.register(REGISTER, |_, _| Ret {
                    eax: 0x77,
                    ..Ret::default()
                });
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_96_listener_thunks_pass_this_plus_8_or_null {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_REMOVE_LISTENER_SECOND: u32 = 0x00c9_18e0;
    #[test]
    fn listener_thunks_pass_this_plus_8_or_null() {
        Diff::new(entry!(0x00d6_9200, object_ops::support_96_listener_thunks_pass_this_plus_8_or_null::listener_thunks_pass_this_plus_8_or_null(Ptr, u32)))

            .goes_by_address(&[0x00c9_3920]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(WORLD_ADD_POST_SIMULATION_LISTENER, |_, _| Ret::default());
                e.register(WORLD_REMOVE_LISTENER_SECOND, |_, _| Ret::default());

                args![0x2000u32, 0x77u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpconstraintviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const DRAWER_SCALE: u32 = 0x011b_6168;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PROCESS_ID: u32 = 0x0126_901c;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn register_viewer() {
        Diff::new(entry!(
            0x00d6_9a00,
            object_ops::hkpconstraintviewer::register_viewer()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROFILE_SLOT, 5u32);
            let stream = e.mem.alloc(0x10);
            let records = e.mem.alloc(12 * 16);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records + 12 * 16);
            e.register_double(TLS_GET_VALUE, move |_, a| {
                assert_eq!(a[0], 5);
                Ret {
                    eax: stream,
                    ..Ret::default()
                }
            });
            e.mem.set_f32(DRAWER_SCALE, 0.75);
            e.set_global(PROCESS_ID, 0x1234u32);
            let _ = stream;
            e.set_global(PROCESS_FACTORY, 0xfac7u32);
            e.register(REGISTER_PROCESS, |_, _| Ret {
                eax: 0x4242,
                ..Ret::default()
            });
            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_96_world_added_thunk_passes_this_plus_8_or_null {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    #[test]
    fn world_added_thunk_passes_this_plus_8_or_null() {
        Diff::new(entry!(0x00d6_a8e0, object_ops::support_96_world_added_thunk_passes_this_plus_8_or_null::world_added_thunk_passes_this_plus_8_or_null(Ptr, u32)))

            .goes_by_address(&[0x00c9_3920]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(WORLD_ADD_POST_SIMULATION_LISTENER, |_, _| Ret::default());

                args![0x3000u32, 0x41u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn world_removed_thunk_passes_this_plus_8_or_null() {
        Diff::new(entry!(0x00d6_a910, object_ops::support_96_world_added_thunk_passes_this_plus_8_or_null::world_removed_thunk_passes_this_plus_8_or_null(Ptr, u32)))

            .goes_by_address(&[0x00c9_18e0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(WORLD_REMOVE_POST_SIMULATION_LISTENER, |_, _| Ret::default());

                args![0x3000u32, 0x43u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_96_elements_below_two_are_released_and_replaced_by_the_last {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const RELEASE: u32 = 0x00c9_05b0;
    fn array(e: &mut Engine, elements: &[(u32, u32, u32)]) -> u32 {
        let this = e.mem.alloc(8);
        let data = e.mem.alloc(12 * elements.len() as u32);
        for (i, (a, b, c)) in elements.iter().enumerate() {
            let at = data + 12 * i as u32;
            e.mem.set_u32(at, *a);
            e.mem.set_u32(at + 4, *b);
            e.mem.set_u32(at + 8, *c);
        }
        e.mem.set_u32(this, data);
        e.mem.set_u32(this + 4, elements.len() as u32);
        this
    }
    #[test]
    fn elements_below_two_are_released_and_replaced_by_the_last() {
        Diff::new(entry!(0x00d7_4a20, object_ops::support_96_elements_below_two_are_released_and_replaced_by_the_last::elements_below_two_are_released_and_replaced_by_the_last(Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(RELEASE, |_, _| Ret::default());
                let this = array(
                    e,
                    &[
                        (0x11, 0x12, 5),
                        (0x21, 0, 1),
                        (0, 0x32, 2),
                        (0x41, 0x42, 0),
                        (0x51, 0x52, 9),
                    ],
                );

                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkpointtopathconstraint {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
    const DATA_CONSTRUCT: u32 = 0x00cb_9090;
    const DATA_SIZE: u32 = 0xe0;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn source_data(e: &mut Engine) -> u32 {
        let data = e.mem.alloc(DATA_SIZE);
        for word in 0..(DATA_SIZE / 4) {
            e.mem.set_f32(data + word * 4, 1.0 + word as f32);
        }

        e.mem.set_u32(data + 0x1c, 0x7fa0_0000);
        e.mem.set_u8(data + 0x20, 0x5a);
        data
    }
    #[test]
    fn hk_point_to_path_constraint_cinfo_clone_data() {
        Diff::new(entry!(
            0x00d8_6300,
            object_ops::bhkpointtopathconstraint::hk_point_to_path_constraint_cinfo_clone_data(
                Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            let data = source_data(e);
            let cinfo = e.mem.alloc(0x14);
            e.mem.set_u32(cinfo + 4, data);
            let target = e.mem.alloc(DATA_SIZE);
            let info = e.mem.alloc(0x20);
            e.mem.set_f32(info + 0x10, 1.0);
            let log: Calls = Rc::default();
            record(e, CINFO_CLONE_DATA, 0, &log);
            record(e, DATA_CONSTRUCT, 0, &log);
            args![cinfo, target, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_point_to_path_constraint_cinfo_create_data() {
        Diff::new(entry!(0x00d8_6470, object_ops::bhkpointtopathconstraint::hk_point_to_path_constraint_cinfo_create_data(Ptr) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00de_e750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, fresh) = (word, block);
                let log: Calls = Rc::default();
                record(e, DATA_CONSTRUCT, fresh, &log);
                let cinfo = e.mem.alloc(0x14);
                args![cinfo].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkclassmember {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const CLASS_GET_MEMBER: u32 = 0x00d4_6f20;
    const CLASS_GET_NUM_MEMBERS: u32 = 0x00d4_6f00;
    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;
    const CUSTOM_ATTRIBUTES_GET_ATTRIBUTE: u32 = 0x00d4_6cf0;
    const TYPE_PROPERTIES: u32 = 0x011b_6ab0;
    fn member(e: &mut Engine, kind: u8, subtype: u8, array_size: i16, flags: u16) -> u32 {
        let m = e.mem.alloc(0x18);
        e.mem.set_u8(m + 0xc, kind);
        e.mem.set_u8(m + 0xd, subtype);
        e.mem.set_i16(m + 0xe, array_size);
        e.mem.set_u16(m + 0x10, flags);
        m
    }
    #[test]
    fn hk_class_member_get_attribute() {
        Diff::new(entry!(0x00d8_6960, object_ops::hkclassmember::hk_class_member_get_attribute(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x011b_6000, 0x1000);
                for kind in 0..0x22u32 {
                    e.mem
                        .set_i16(TYPE_PROPERTIES + kind * 12 + 8, (kind * 10) as i16);
                    e.mem
                        .set_i16(TYPE_PROPERTIES + kind * 12 + 0xa, kind as i16);
                }
                e.register(CLASS_GET_OBJECT_SIZE, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 8),
                    ..Ret::default()
                });
                e.register(CLASS_GET_NUM_MEMBERS, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 0x1c),
                    ..Ret::default()
                });
                e.register(CLASS_GET_MEMBER, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 0x18) + a[1] * 0x18,
                    ..Ret::default()
                });

                let m = member(e, 4, 0, 0, 0);
                e.register_double(CUSTOM_ATTRIBUTES_GET_ATTRIBUTE, |_, a| Ret {
                    eax: a[1] + 1,
                    ..Ret::default()
                });

                args![m, 0x40u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_96_the_member_is_passed_to_the_size_function {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const MEMBER_GET_SIZE_IN_BYTES: u32 = 0x00d8_6980;
    #[test]
    fn the_member_is_passed_to_the_size_function() {
        Diff::new(entry!(0x00d8_6bc0, object_ops::support_96_the_member_is_passed_to_the_size_function::the_member_is_passed_to_the_size_function(u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(MEMBER_GET_SIZE_IN_BYTES, |_, _| Ret::default());
                let target = e.mem.alloc(8);
                args![0x77u32, target, 5u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_96_the_accessor_is_set_up_with_the_first_word_and_the_class {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const CLASS_ACCESSOR_INIT_PAIR: u32 = 0x00d8_73b0;
    const MEMBER_GET_STRUCT_CLASS: u32 = 0x00d8_6910;
    #[test]
    fn the_accessor_is_set_up_with_the_first_word_and_the_class() {
        Diff::new(entry!(0x00d8_73f0, object_ops::support_96_the_accessor_is_set_up_with_the_first_word_and_the_class::the_accessor_is_set_up_with_the_first_word_and_the_class(u32, u32) -> u32))

            .goes_by_address(&[0x00d8_6910,0x00d8_73b0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(MEMBER_GET_STRUCT_CLASS, |_, a| (a[0] + 0x1000).into_ret());
                e.register(CLASS_ACCESSOR_INIT_PAIR, |_, _| Ret::default());
                let this = e.mem.alloc(8);
                e.mem.set_u32(this, 0xf1f1);
                e.mem.set_u32(this + 4, 0x500);
                args![this, 0x9000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkwin32thread {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const CLOSE_HANDLE_WRAPPER: u32 = 0x00d8_7920;
    #[test]
    fn hk_thread_dtor() {
        Diff::new(entry!(
            0x00d8_7a70,
            object_ops::hkwin32thread::hk_thread_dtor(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(CLOSE_HANDLE_WRAPPER, |e, a| {
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });

            let thread = e.mem.alloc(8);
            e.mem.set_u32(thread, 0x1234);
            args![thread].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_96_the_island_flags_are_masked_and_the_split_gets_an_empty_array {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const ISLAND_CALL: u32 = 0x00d0_7120;
    const SPLIT_SIMULATION_ISLAND: u32 = 0x00cb_6060;
    #[test]
    fn the_island_flags_are_masked_and_the_split_gets_an_empty_array() {
        Diff::new(entry!(0x00d9_42f0, object_ops::support_96_the_island_flags_are_masked_and_the_split_gets_an_empty_array::the_island_flags_are_masked_and_the_split_gets_an_empty_array(u32, u32)))

            .goes_by_address(&[0x00d0_7120]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(ISLAND_CALL, |_, _| Ret::default());
                let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
                let log = std::rc::Rc::clone(&seen);
                e.register_double(SPLIT_SIMULATION_ISLAND, move |e, a| {
                    let array = [e.mem.u32(a[3]), e.mem.u32(a[3] + 4), e.mem.u32(a[3] + 8)];
                    log.borrow_mut()
                        .push((a.to_vec(), array, e.mem.u8(a[0] + 0x25)));
                    Ret::default()
                });
                let island = e.mem.alloc(0x40);
                e.mem.set_u8(island + 0x25, 0xff);
                e.mem.set_u32(island + 0x18, 0x6000);

                args![island, 0x77u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpbroadphase {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const AFTER_SECTION_CALL: u32 = 0x00cf_6d30;
    const CRITICAL_SECTION_CONSTRUCT: u32 = 0x00cf_6da0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_allocator(e: &mut Engine, take_result: u32) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, TAKE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(TAKE_SLOT_DOUBLE, move |_, _| Ret {
            eax: take_result,
            ..Ret::default()
        });
        e.register_double(FREE_SLOT_DOUBLE, |_, _| Ret::default());
        allocator
    }
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    const TAKE_SLOT_DOUBLE: u32 = 0x0900_0012;
    #[test]
    fn hkp_broad_phase_lock_implementation() {
        Diff::new(entry!(
            0x00d9_7050,
            object_ops::hkpbroadphase::hkp_broad_phase_lock_implementation(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            for slot in [ENTER_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION] {
                e.register(slot, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, 0x1234_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_broad_phase_enable_multi_threading() {
        Diff::new(entry!(
            0x00d9_7070,
            object_ops::hkpbroadphase::hkp_broad_phase_enable_multi_threading(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cf_6d30])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _allocator = install_allocator(e, 0x4444_0000);
            e.register_double(CRITICAL_SECTION_CONSTRUCT, |_, a| Ret {
                eax: a[0] + 1,
                ..Ret::default()
            });
            e.register_double(AFTER_SECTION_CALL, |_, _| Ret::default());
            let this = e.mem.alloc(0x20);
            args![this, 77u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_97_the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const HALF: u32 = 0x0101_1588;
    const LOWER_START: u32 = 0x0101_7b78;
    const OFFSET: u32 = 0x0103_5718;
    const ONE: u32 = 0x0101_2068;
    const SECOND_ADDEND: u32 = 0x011b_1bd0;
    const UPPER_START: u32 = 0x0105_0cb0;
    #[test]
    fn the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb() {
        Diff::new(entry!(0x00d9_7440, object_ops::support_97_the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb::the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb() -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let second_addend: f32 = 196608.0;

                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(LOWER_START, 10.0f32);
                e.set_global(UPPER_START, 11.0f32);
                e.set_global(ONE, 1.0f32);
                e.set_global(HALF, 0.5f64);
                e.set_global(OFFSET, 11.0f64);
                for lane in 0..4 {
                    e.set_global(SECOND_ADDEND + 4 * lane, second_addend);
                }

                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_97_stores_the_vtables_and_frees_0x20_bytes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn stores_the_vtables_and_frees_0x20_bytes() {
        Diff::new(entry!(0x00d9_a270, object_ops::support_97_stores_the_vtables_and_frees_0x20_bytes::stores_the_vtables_and_frees_0x20_bytes(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let mut slots = [0u32; 4];
                slots[2] = 0x0f00_0008;
                e.put_vtable(0x0f00_1000, &slots);
                e.register(0x0f00_0008, |_, _| Ret::default());
                let allocator = e.mem.alloc(4);
                e.mem.set_u32(allocator, 0x0f00_1000);
                let router = e.mem.alloc(0x14);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());

                let this = e.mem.alloc(0x20);
                args![this, 2u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_97_the_listener_functions_pass_this_plus_8_or_null {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    #[test]
    fn the_listener_functions_pass_this_plus_8_or_null() {
        Diff::new(entry!(0x00d9_e250, object_ops::support_97_the_listener_functions_pass_this_plus_8_or_null::the_listener_functions_pass_this_plus_8_or_null(Ptr, u32)))

            .goes_by_address(&[0x00c9_3920]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(WORLD_ADD_POST_SIMULATION_LISTENER, |_, _| Ret::default());
                e.register(WORLD_REMOVE_POST_SIMULATION_LISTENER, |_, _| Ret::default());

                args![0x3000u32, 0x41u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hklocalframeclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn hk_localframe_group_scalar_deleting_destructor() {
        Diff::new(entry!(0x00da_0800, object_ops::hklocalframeclass::hk_localframe_group_scalar_deleting_destructor(Ptr, u8) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.register(0x00cb_0c00, |_, _| Ret::default());
                let object = e.mem.alloc(0x20);
                e.mem.set_u16(object + 4, 0x20);
                e.put_vtable(0x4400_3000, &[0, 0, 0x4400_3100]);
                e.register(0x4400_3100, |_, _| Ret::default());
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, 0x4400_3000);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });

                args![object, 0u8].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_97_the_first_table_is_filled_and_registered_as_job_type_two {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const JOB_TYPE_REGISTER: u32 = 0x00d0_44c0;
    #[test]
    fn the_first_table_is_filled_and_registered_as_job_type_two() {
        Diff::new(entry!(0x00da_3400, object_ops::support_97_the_first_table_is_filled_and_registered_as_job_type_two::the_first_table_is_filled_and_registered_as_job_type_two(u32)))

            .goes_by_address(&[0x00d0_44c0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
                let log = seen.clone();
                e.register_double(JOB_TYPE_REGISTER, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    Ret::default()
                });
                args![0x5000u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_second_table_is_filled_and_registered_as_job_type_three() {
        Diff::new(entry!(0x00da_3480, object_ops::support_97_the_first_table_is_filled_and_registered_as_job_type_two::the_second_table_is_filled_and_registered_as_job_type_three(u32)))

            .goes_by_address(&[0x00d0_44c0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
                let log = seen.clone();
                e.register_double(JOB_TYPE_REGISTER, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    Ret::default()
                });
                args![0x6000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_97_the_agents_are_visited_with_the_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const VISIT_ALL_AGENTS: u32 = 0x00da_44d0;
    #[test]
    fn the_agents_are_visited_with_the_callback() {
        Diff::new(entry!(0x00da_4900, object_ops::support_97_the_agents_are_visited_with_the_callback::the_agents_are_visited_with_the_callback(u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(VISIT_ALL_AGENTS, |_, _| Ret::default());
                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_98_the_track_is_cleared_and_given_its_first_sector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const TRACK_FIRST_SECTOR: u32 = 0x00da_4430;
    #[test]
    fn the_track_is_cleared_and_given_its_first_sector() {
        Diff::new(entry!(0x00da_6fa0, object_ops::support_98_the_track_is_cleared_and_given_its_first_sector::the_track_is_cleared_and_given_its_first_sector(u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(TRACK_FIRST_SECTOR, |_, _| Ret::default());
                let track = e.mem.alloc(0x20);
                for offset in [0, 4, 8, 0xc] {
                    e.mem.set_u32(track + offset, 0x1111);
                }
                args![5u32, 6u32, track].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpcontinuousgsk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const EPSILON: u32 = 0x010c_9300;
    const HALF: u32 = 0x0101_1588;
    const LOWER_FRACTION: u32 = 0x0101_ffa0;
    const LOWER_FRACTION_FLOAT: u32 = 0x0101_e2bc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUARTER: u32 = 0x0102_90b0;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TWO: u32 = 0x0101_1590;
    const UPPER_FRACTION: u32 = 0x0106_b9e8;
    const UPPER_FRACTION_FLOAT: u32 = 0x0101_77e8;
    const VECTOR_ONES: u32 = 0x010e_c7f0;
    const VELOCITY_DIVISOR: u32 = 0x0102_90f0;
    fn put(e: &mut Engine, at: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }
    fn record(e: &mut Engine, object: u32, block: u32) -> u32 {
        let record = e.mem.alloc(0x10);
        e.mem.set_u32(record, object);
        e.mem.set_u32(record + 8, block);
        record
    }
    #[test]
    fn state_setup_copies_the_blocks_and_builds_the_inertia_sums() {
        Diff::new(entry!(
            0x00db_53f0,
            object_ops::hkpcontinuousgsk::state_setup_copies_the_blocks_and_builds_the_inertia_sums(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4 {
                e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.mem.set_f64(VELOCITY_DIVISOR, f64::from(1.2f32));
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(HALF, 0.5);
            e.mem.set_f64(TWO, 2.0);
            e.mem.set_f64(LOWER_FRACTION, f64::from(0.1f32));
            e.mem.set_f64(UPPER_FRACTION, f64::from(0.9f32));
            e.mem.set_f32(LOWER_FRACTION_FLOAT, 0.1);
            e.mem.set_f32(UPPER_FRACTION_FLOAT, 0.9);

            e.mem.set_f64(EPSILON, 1.192_092_9e-7);
            let cursor_cell = e.mem.alloc(8);
            e.mem.set_u32(cursor_cell, 0x2000);
            e.register(MEMORY_ROUTER, |e, _| Ret {
                eax: e.mem.u32(0x0100_0000),
                ..Ret::default()
            });
            e.mem.set_u32(0x0100_0000, cursor_cell);
            e.register(0x0111_0000, |_, _| Ret {
                eax: 3,
                ..Ret::default()
            });
            e.register(0x0111_0004, |_, _| Ret::default());
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x2c, 0x0111_0000);
            e.mem.set_u32(vtable + 0x30, 0x0111_0004);
            let object = e.mem.alloc(0x20);
            e.mem.set_u32(object, vtable);
            e.mem.set_f32(object + 0x10, 0.5);
            let other = e.mem.alloc(0x20);
            e.mem.set_f32(other + 0x10, 0.25);
            let first_block = e.mem.alloc(0xb0);
            e.mem.set_f32(first_block + 0xa0, 5.0);
            let second_block = e.mem.alloc(0xb0);
            e.mem.set_f32(second_block + 0xa0, 3.0);
            let first = record(e, object, first_block);
            let second = record(e, other, second_block);
            let input = e.mem.alloc(0x80);
            e.mem.set_u32(input, first);
            e.mem.set_u32(input + 4, second);
            e.mem.set_u32(input + 0xc, 0x4000);
            put(e, input + 0x70, [1.0, 2.0, 3.0, 4.0]);
            let state = e.mem.alloc(0x90);
            e.mem.set_f32(state + 0x6c, 1.0);
            e.mem.set_f32(state + 0x7c, 2.0);
            args![input, state].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_every_object_with_a_word_is_told_its_value {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    fn objects(e: &mut Engine, words: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * (words.len() as u32 + 1));
        for (i, word) in words.iter().enumerate() {
            let object = e.mem.alloc(0x20);
            e.mem.set_u32(object + 0xc, *word);
            e.mem.set_u32(array + 4 * i as u32, object);
        }
        array
    }
    fn target(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SLOT);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, vtable);
        e.register(SLOT, |_, _| Ret::default());
        this
    }
    fn values(e: &mut Engine, items: &[u32]) -> u32 {
        let at = e.mem.alloc(4 * (items.len() as u32 + 1));
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, *item);
        }
        at
    }
    const SLOT: u32 = 0x0900_000c;
    fn install_allocator(
        e: &mut Engine,
        block: u32,
    ) -> (std::rc::Rc<std::cell::RefCell<Vec<u32>>>, u32) {
        let sizes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = std::rc::Rc::clone(&sizes);
        e.map(block, 0x100);
        e.put_vtable(0x0900_0000, &[0, 0x0900_0100]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x0900_0000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(0x0900_0100, move |_, a| {
            seen.borrow_mut().push(a[1]);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        (sizes, allocator)
    }
    #[test]
    fn every_object_with_a_word_is_told_its_value() {
        Diff::new(entry!(0x00db_78a0, object_ops::support_98_every_object_with_a_word_is_told_its_value::every_object_with_a_word_is_told_its_value(u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = target(e);
                let array = objects(e, &[0xa1, 0, 0xa3]);
                let list = values(e, &[1, 2, 3]);
                args![this, array, list].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn builds_the_object_with_an_empty_array() {
        Diff::new(entry!(0x00db_7960, object_ops::support_98_every_object_with_a_word_is_told_its_value::builds_the_object_with_an_empty_array() -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (_sizes, _allocator) = install_allocator(e, 0x0800_0000);
                e.register(0x00cb_1fe0, |_, _| Ret::default());

                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn builds_the_object_and_constructs_its_member() {
        Diff::new(entry!(0x00db_7a20, object_ops::support_98_every_object_with_a_word_is_told_its_value::builds_the_object_and_constructs_its_member() -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (_sizes, _) = install_allocator(e, 0x0800_0000);
                e.register(0x00d8_7790, |_, _| Ret::default());

                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkstaticclassnameregistry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const RECOMPUTE_CLASS_MEMBER_OFFSETS: u32 = 0x00db_7a80;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    fn registry(e: &mut Engine, names: &[&str]) -> (u32, Vec<u32>) {
        e.register(RECOMPUTE_CLASS_MEMBER_OFFSETS, |_, _| Ret::default());
        e.register(CLASS_GET_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register(STRING_COMPARE, |e, a| Ret {
            eax: u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])),
            ..Ret::default()
        });
        let mut classes = Vec::new();
        for name in names {
            let text = e.mem.alloc(name.len() as u32 + 1);
            e.mem.set_cstr(text, name.as_bytes());
            let class = e.mem.alloc(8);
            e.mem.set_u32(class, text);
            classes.push(class);
        }
        let table = e.mem.alloc(4 * classes.len() as u32 + 4);
        for (i, class) in classes.iter().enumerate() {
            e.mem.set_u32(table + 4 * i as u32, *class);
        }
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, 0x4e41);
        e.mem.set_u32(this + 0xc, table);
        (this, classes)
    }
    #[test]
    fn hk_static_class_name_registry_get_class_by_name() {
        Diff::new(entry!(0x00db_7ae0, object_ops::hkstaticclassnameregistry::hk_static_class_name_registry_get_class_by_name(Ptr, u32) -> u32))

            .goes_by_address(&[0x00d4_6d40]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _classes) = registry(e, &["hkA", "hkB", "hkB", "hkC"]);
                let wanted = e.mem.alloc(8);
                e.mem.set_cstr(wanted, b"hkB");

                args![this, wanted].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_98_stores_the_vtable_and_constructs_the_member {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn stores_the_vtable_and_constructs_the_member() {
        Diff::new(entry!(0x00db_7c20, object_ops::support_98_stores_the_vtable_and_constructs_the_member::stores_the_vtable_and_constructs_the_member(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let object = e.mem.alloc(0x40);
                e.register(0x00cb_0a70, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });

                args![object, 0x55u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkistream {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEMORY_STREAM_READER_CONSTRUCTOR: u32 = 0x00e0_5b40;
    const STREAM_READER_CONSTRUCTOR: u32 = 0x00d4_66e0;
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
    const ALLOCATOR_SLOT_TARGET: u32 = 0x4400_4001;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const READ_CHARACTER: u32 = 0x00cb_1550;
    const SKIP_WHITESPACE: u32 = 0x00dc_c1b0;
    const STRING_BUFFER_RESET: u32 = 0x00d6_1cc0;
    const READER_SLOT_MARK: u32 = 0x4400_4002;
    const READER_SLOT_RESET: u32 = 0x4400_4003;
    const READER_VTABLE: u32 = 0x4400_4100;
    #[test]
    fn hk_istream_hk_istream() {
        Diff::new(
            entry!(0x00dc_c6a0, object_ops::hkistream::hk_istream_hk_istream(Ptr, u32, u32) -> Ptr),
        )
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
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
            let this = e.mem.alloc(0x20);

            args![this, 0x5000u32, 0x30u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn a_word_is_read_up_to_whitespace_and_terminated() {
        Diff::new(entry!(0x00dc_c8e0, object_ops::hkistream::a_word_is_read_up_to_whitespace_and_terminated(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00d6_1cc0,0x00cb_1550,0x00c8_5750,0x00c9_0940]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                use std::cell::RefCell;
                use std::collections::VecDeque;

                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let block = e.mem.alloc(0x40);
                router_with_allocator(e, block);
                e.register(STRING_BUFFER_RESET, |e, a| {
                    e.mem.set_u32(a[0] + 4, 1);
                    let data = e.mem.u32(a[0]);
                    e.mem.set_u8(data, 0);
                    Ret::default()
                });
                e.register(SKIP_WHITESPACE, |_, _| Ret::default());
                e.register(ARRAY_RESERVE_MORE, |e, a| {
                    let data = e.mem.alloc(8);
                    let old = e.mem.u32(a[1]);
                    for i in 0..e.mem.u32(a[1] + 4) {
                        let byte = e.mem.u8(old + i);
                        e.mem.set_u8(data + i, byte);
                    }
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, 8);
                    Ret::default()
                });
                let script = std::rc::Rc::new(RefCell::new(VecDeque::from([
                    i32::from(b'a'),
                    i32::from(b'b'),
                    0x20,
                ])));
                let source = std::rc::Rc::clone(&script);
                e.register_double(READ_CHARACTER, move |_, _| Ret {
                    eax: source.borrow_mut().pop_front().unwrap_or(-1) as u32,
                    ..Ret::default()
                });
                e.register(READER_SLOT_MARK, |_, _| Ret::default());
                e.register(READER_SLOT_RESET, |_, _| Ret::default());
                e.put_vtable(
                    READER_VTABLE,
                    &[0, 0, 0, 0, 0, 0, 0, READER_SLOT_MARK, READER_SLOT_RESET],
                );
                let reader = e.mem.alloc(8);
                e.mem.set_u32(reader, READER_VTABLE);
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, reader);

                let array = e.mem.alloc(0x10);
                let data = e.mem.alloc(2);
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, 2);

                args![this, array].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpphysicssystemwithcontacts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CONTACTS: u32 = 0x44;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SYSTEM_COPY: u32 = 0x00d0_6290;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const SLOT_ALLOCATE_BYTES: u32 = 0x0900_0201;
    const SLOT_FREE: u32 = 0x0900_0202;
    fn record(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }
    fn set_contacts(e: &mut Engine, system: u32, words: &[u32], capacity_word: u32) -> u32 {
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *word);
        }
        e.mem.set_u32(system + CONTACTS, data);
        e.mem.set_u32(system + CONTACTS + 4, words.len() as u32);
        e.mem.set_u32(system + CONTACTS + 8, capacity_word);
        data
    }
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    #[test]
    fn assignment_copies_the_words_into_storage_that_is_large_enough() {
        Diff::new(entry!(0x00dc_ebd0, object_ops::hkpphysicssystemwithcontacts::assignment_copies_the_words_into_storage_that_is_large_enough(Ptr, Ptr)))

            .goes_by_address(&[0x00d0_6290,0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let given: u32 = 64;

                let log: Log = Rc::default();
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(table + 0xc, SLOT_ALLOCATE_BYTES);
                e.mem.set_u32(table + 0x10, SLOT_FREE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, table);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(SLOT_ALLOCATE_BYTES, move |e, a| {
                    sink.borrow_mut()
                        .push((SLOT_ALLOCATE_BYTES, vec![a[0], e.mem.u32(a[1])]));
                    e.mem.set_u32(a[1], given);
                    Ret {
                        eax: e.mem.alloc(given),
                        ..Ret::default()
                    }
                });
                record(e, &log, SLOT_FREE, 0);
                let (log, _) = (log, allocator);
                record(e, &log, SYSTEM_COPY, 0);
                let this = e.mem.alloc(0x60);
                let source = e.mem.alloc(0x60);
                let _own = set_contacts(e, this, &[9, 9, 9, 9], 4);
                set_contacts(e, source, &[1, 2, 3], 3);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn adding_takes_a_reference_and_grows_a_full_array() {
        Diff::new(entry!(0x00dc_ec70, object_ops::hkpphysicssystemwithcontacts::adding_takes_a_reference_and_grows_a_full_array(Ptr, u32)))

            .goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let given: u32 = 0;

                let log: Log = Rc::default();
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(table + 0xc, SLOT_ALLOCATE_BYTES);
                e.mem.set_u32(table + 0x10, SLOT_FREE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, table);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(SLOT_ALLOCATE_BYTES, move |e, a| {
                    sink.borrow_mut()
                        .push((SLOT_ALLOCATE_BYTES, vec![a[0], e.mem.u32(a[1])]));
                    e.mem.set_u32(a[1], given);
                    Ret {
                        eax: e.mem.alloc(given),
                        ..Ret::default()
                    }
                });
                record(e, &log, SLOT_FREE, 0);

                record(e, &log, ADD_REFERENCE, 0);
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let room = e.mem.alloc(32);
                    let first = e.mem.u32(e.mem.u32(a[1]));
                    e.mem.set_u32(room, first);
                    e.mem.set_u32(a[1], room);
                    e.mem.set_u32(a[1] + 8, 8);
                    Ret::default()
                });
                let this = e.mem.alloc(0x60);
                set_contacts(e, this, &[0xaa], 1);
                args![this, 0xbbu32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_98_runs_the_callee_on_a_non_null_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn runs_the_callee_on_a_non_null_object() {
        Diff::new(entry!(0x00dc_ed50, object_ops::support_98_runs_the_callee_on_a_non_null_object::runs_the_callee_on_a_non_null_object(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(0x00d4_dfc0, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });

                args![0x1234u32, 0x55u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkp1dbilateralconstraintbuildjacobian {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const HEADER_ADDEND: u32 = 0x010c_9300;
    const NEGATION_MASK: u32 = 0x010c_44d0;
    #[test]
    fn hk1d_angular_friction_build_jacobian() {
        Diff::new(entry!(
            0x00dc_efb0,
            object_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_angular_friction_build_jacobian(
                u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(HEADER_ADDEND, 1.1920929e-7f64);
            for lane in 0..4 {
                e.mem.set_u32(NEGATION_MASK + 4 * lane, 0x8000_0000);
            }
            let info = e.mem.alloc(0x80);
            let mut bodies = [0u32; 2];
            for body in &mut bodies {
                *body = e.mem.alloc(0x100);
                for (row, lanes) in [
                    (0x50u32, [1.0f32, 0.0, 0.0, 0.0]),
                    (0x60, [0.0, 1.0, 0.0, 0.0]),
                    (0x70, [0.0, 0.0, 1.0, 0.0]),
                    (0x30, [1.0, 1.0, 1.0, 0.0]),
                ] {
                    for (lane, value) in lanes.into_iter().enumerate() {
                        e.mem.set_f32(*body + row + 4 * lane as u32, value);
                    }
                }
            }
            e.mem.set_u32(info + 0x30, bodies[0]);
            e.mem.set_u32(info + 0x34, bodies[1]);
            let records = e.mem.alloc(0x100);

            e.mem.set_f32(info + 4, 3.0);
            e.mem.set_f32(info + 8, 0.5);
            let axes = e.mem.alloc(0x20);
            for (lane, value) in [1.0f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_f32(axes + 4 * lane as u32, value);
            }
            let pairs = e.mem.alloc(0x10);
            for (i, value) in [10.0f32, 20.0, 30.0, 40.0].into_iter().enumerate() {
                e.mem.set_f32(pairs + 4 * i as u32, value);
            }
            let block = e.mem.alloc(0x20);
            e.mem.set_u32(block, axes);
            e.mem.set_u32(block + 4, pairs);
            e.mem.set_f32(block + 8, 4.0);
            e.mem.set_u32(block + 0xc, 2);
            let cursor = e.mem.alloc(8);
            e.mem.set_u32(cursor, records);
            args![block, info, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkfreelist {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    fn allocator(e: &mut Engine) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0, ALLOCATOR_FREE]);
        e.register(ALLOCATOR_FREE, |_, _| Ret::default());
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        allocator
    }
    fn block(e: &mut Engine, next: u32, size: u32) -> u32 {
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, next);
        e.mem.set_u32(block + 0xc, size);
        block
    }
    const ALLOCATOR_FREE: u32 = 0x4500_0000;
    #[test]
    fn the_small_block_release_frees_spare_blocks_up_to_the_limit() {
        Diff::new(entry!(
            0x00dd_7380,
            object_ops::hkfreelist::the_small_block_release_frees_spare_blocks_up_to_the_limit(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let allocator = allocator(e);
            let list = e.mem.alloc(0x34);
            e.mem.set_u32(list + 0x28, 0x100);
            e.mem.set_u32(list + 0x2c, 0x200);
            e.mem.set_u32(list + 0x30, allocator);
            let third = block(e, 0, 0x4);
            e.mem.set_u32(third + 4, 7);
            let second = block(e, third, 0x8);
            e.mem.set_u32(second + 4, 50);
            let first = block(e, second, 0x2);
            e.mem.set_u32(first + 4, 5);
            e.mem.set_u32(list + 0x10, first);

            args![list, 10u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hksystemclock {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CACHED_TICKS_PER_SECOND: u32 = 0x0126_9cc8;
    const FLOAT_TO_INT64: u32 = 0x00ec_62f6;
    const INITIAL_RATIO: u32 = 0x0106_b798;
    const QUERY_PERFORMANCE_COUNTER: u32 = 0x00fd_f0a0;
    const QUERY_PERFORMANCE_FREQUENCY: u32 = 0x00fd_f0a4;
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn hk_windows_system_clock_get_ticks_per_second() {
        Diff::new(entry!(0x00dd_8e20, object_ops::hksystemclock::hk_windows_system_clock_get_ticks_per_second(Ptr) -> u64))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let counters: Vec<u64> = vec![];
                let performance: Vec<u64> = vec![];
                let frequency: u64 = 5;

                e.map(0x0126_9000, 0x1000);
                e.map(0x0106_b000, 0x1000);
                e.mem.set_f64(INITIAL_RATIO, 1_000_000.0);
                let calls: Calls = Rc::new(RefCell::new(Vec::new()));
                let mut next_counter = 0;
                e.register_double(0x0b20_000c, move |_, _| {
                    let value = counters[next_counter];
                    next_counter += 1;
                    Ret {
                        eax: value as u32,
                        edx: (value >> 32) as u32,
                        ..Ret::default()
                    }
                });
                let mut next_performance = 0;
                e.register_double(QUERY_PERFORMANCE_COUNTER, move |e, a| {
                    e.mem.set_u64(a[0], performance[next_performance]);
                    next_performance += 1;
                    Ret::default()
                });
                let log = Rc::clone(&calls);
                e.register_double(QUERY_PERFORMANCE_FREQUENCY, move |e, a| {
                    log.borrow_mut()
                        .push((QUERY_PERFORMANCE_FREQUENCY, a.to_vec()));
                    e.mem.set_u64(a[0], frequency);
                    Ret {
                        eax: 1,
                        ..Ret::default()
                    }
                });
                e.register(FLOAT_TO_INT64, |_, a| {
                    let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                    let rate = value as i64;
                    Ret {
                        eax: rate as u32,
                        edx: (rate >> 32) as u32,
                        ..Ret::default()
                    }
                });
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0xc, 0x0b20_000c);
                let clock = e.mem.alloc(0x10);
                e.mem.set_u32(clock, vtable);

                e.mem.set_u64(CACHED_TICKS_PER_SECOND, 123);
                args![clock].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_99_allocates_and_initialises_the_block {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn allocates_and_initialises_the_block() {
        Diff::new(entry!(0x00dd_8fa0, object_ops::support_99_allocates_and_initialises_the_block::allocates_and_initialises_the_block() -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkprocessfactory {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn allocates_and_hands_the_block_to_the_constructor() {
        Diff::new(entry!(0x00dd_9550, object_ops::hkprocessfactory::allocates_and_hands_the_block_to_the_constructor() -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00dd_9460, move |e, a| {
                    log.borrow_mut().push((a.to_vec(), e.mem.u16(a[0] + 4)));
                    Ret {
                        eax: 0x1234,
                        ..Ret::default()
                    }
                });
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkserverdebugdisplayhandler {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const FREE_BLOCK: u32 = 0x0040_1030;
    #[test]
    fn hk_debug_display_handler_scalar_deleting_destructor() {
        Diff::new(entry!(0x00dd_97c0, object_ops::hkserverdebugdisplayhandler::hk_debug_display_handler_scalar_deleting_destructor(Ptr, u8) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(FREE_BLOCK, |_, _| Ret::default());
                let this = e.mem.alloc(8);

                args![this, 0xffff_fffeu32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdisplayserializeostream {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const ARCHIVE_CONSTRUCT: u32 = 0x00d6_0830;
    const BUFFERED_WRITER_CONSTRUCT: u32 = 0x00d2_7460;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn install_router(e: &mut Engine) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
    }
    const ALLOCATE_DOUBLE: u32 = 0x4900_0004;
    const WRITE_ARRAY_FLOAT32: u32 = 0x00d6_0b00;
    #[test]
    fn hk_display_serialize_o_stream_constructor() {
        Diff::new(entry!(0x00dd_a6e0, object_ops::hkdisplayserializeostream::hk_display_serialize_o_stream_constructor(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00c8_5750,0x00d2_7460]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                install_router(e);
                e.register(BUFFERED_WRITER_CONSTRUCT, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });

                e.register(ARCHIVE_CONSTRUCT, |e, a| {
                    e.mem.set_u32(a[0] + 8, a[1]);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(REMOVE_REFERENCE, |_, _| Ret::default());

                let this = e.mem.alloc(0x20);
                args![this, 0x5000u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_vector_writer_writes_three_floats() {
        Diff::new(entry!(0x00dd_a730, object_ops::hkdisplayserializeostream::the_vector_writer_writes_three_floats(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(WRITE_ARRAY_FLOAT32, |_, _| Ret {
                    eax: 0x77,
                    ..Ret::default()
                });

                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkinspectprocess {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_LISTENER: u32 = 0x00cd_13c0;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_LISTENER: u32 = 0x00cd_1140;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const WRITE_BYTE: u32 = 0x00d6_05d0;
    const WRITE_RAW: u32 = 0x00d6_07b0;
    const WRITE_U32: u32 = 0x00d6_0960;
    const WRITE_U64: u32 = 0x00d6_09a0;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn memory(e: &mut Engine) -> Frees {
        let frees: Frees = Rc::default();
        e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, ALLOC_TARGET, FREE_TARGET]);
        let sink = Rc::clone(&frees);
        e.register_double(FREE_TARGET, move |_, a| {
            sink.borrow_mut().push(a[1..].to_vec());
            Ret::default()
        });
        e.register(ALLOC_TARGET, |e, a| Ret {
            eax: e.mem.alloc(e.mem.u32(a[1])),
            ..Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let data = e.mem.alloc(8 * 8);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 8);
            Ret::default()
        });
        frees
    }

    const ALLOCATOR_VTABLE: u32 = 0x4400_6100;
    const ALLOC_TARGET: u32 = 0x4400_6002;

    const FREE_TARGET: u32 = 0x4400_6001;
    type Frees = Rc<RefCell<Vec<Vec<u32>>>>;
    const PROCESS_FACTORY_GLOBAL: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    #[test]
    fn the_constructor_registers_with_the_context_and_the_destructor_undoes_it() {
        Diff::new(entry!(0x00dd_b600, object_ops::hkinspectprocess::the_constructor_registers_with_the_context_and_the_destructor_undoes_it(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00cd_13c0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Log = Rc::default();
                for address in [WRITE_U32, WRITE_BYTE, WRITE_U64, WRITE_RAW] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let _frees = memory(e);
                e.register_double(ADD_REFERENCE, {
                    let sink = Rc::clone(&log);
                    move |_, a| {
                        sink.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
                        Ret::default()
                    }
                });
                for address in [ADD_LISTENER, REMOVE_LISTENER, REMOVE_REFERENCE] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }

                let context = e.mem.alloc(0x60);
                let holder = e.mem.alloc(8);
                e.mem.set_u32(holder + 4, context);
                let data = e.mem.alloc(4);
                e.mem.set_u32(data, holder);
                let contexts = e.mem.alloc(12);
                e.mem.set_u32(contexts, data);
                e.mem.set_u32(contexts + 4, 1);
                let process = e.mem.alloc(0x60);
                e.mem.write(process, &[0xcd; 0x60]);
                args![process, contexts].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_inspect_process_register_process() {
        Diff::new(entry!(
            0x00dd_b750,
            object_ops::hkinspectprocess::hk_inspect_process_register_process()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_9000, 0x1000);
            e.set_global(PROCESS_FACTORY_GLOBAL, 0x1234u32);
            e.register(REGISTER_PROCESS, |_, _| Ret {
                eax: 7,
                ..Ret::default()
            });

            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstatisticsprocess {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ARRAY_STREAM_WRITER_CONSTRUCTOR: u32 = 0x00cc_06f0;
    const ARRAY_STREAM_WRITER_DESTRUCTOR: u32 = 0x00cc_0780;
    const FRAME_INFO_CONSTRUCTOR: u32 = 0x00e0_c320;
    const GET_TICKS_PER_SECOND: u32 = 0x00d6_0580;
    const LAYOUT_RULES_COPY: u32 = 0x00dc_1680;
    const MAP_CLEANUP: u32 = 0x00a2_9680;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;
    const OARCHIVE_WRITE_32U: u32 = 0x00d6_0960;
    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;
    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
    const PROCESS_FACTORY_REGISTER: u32 = 0x00dd_9380;
    const PROCESS_FACTORY_REGISTRY: u32 = 0x0126_9cd0;
    const READ_MONITOR_RANGE: u32 = 0x00e0_cd20;
    const STRING_MAP_ARRAY_CONSTRUCTOR: u32 = 0x00e0_f6e0;
    const STRING_MAP_DESTRUCTOR: u32 = 0x00dd_c870;
    const STRING_MAP_ELEMENT_CONSTRUCTOR: u32 = 0x00e0_bf20;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;
    const THOUSAND: u32 = 0x0101_7b70;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const WRITE_OBJECT: u32 = 0x00e0_bd40;
    const ALLOCATE_SLOT: u32 = 0x0f00_000c;
    const FREE_SLOT: u32 = 0x0f00_0010;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn logging(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let l = Rc::clone(log);
        e.register_double(address, move |_, a| {
            l.borrow_mut().push((address, a.to_vec()));
            answer(result)
        });
    }
    fn process(e: &mut Engine, items: &[(&[u32], &[u32])]) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0xc, 0xa4c1);
        e.mem.set_u32(this + 0x24, 0x4000);
        e.mem.set_u32(this + 0x28, 3);
        let out = e.mem.alloc(16);
        e.mem.set_u32(this + 0x30, out);
        e.mem.set_u32(this + 0x38, 0x8000_0000);
        let list = e.mem.alloc(4 * items.len().max(1) as u32);
        for (i, (starts, ends)) in items.iter().enumerate() {
            let item = e.mem.alloc(0x40);
            let first = array_of_words(e, starts);
            let second = array_of_words(e, ends);

            for (at, source) in [(item + 8, first), (item + 0x2c, second)] {
                for offset in [0, 4, 8] {
                    let word = e.mem.u32(source + offset);
                    e.mem.set_u32(at + offset, word);
                }
            }
            e.mem.set_u32(list + 4 * i as u32, item);
        }
        e.mem.set_u32(this + 0x18, list);
        e.mem.set_u32(this + 0x1c, items.len() as u32);
        this
    }
    fn array_of_words(e: &mut Engine, words: &[u32]) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *word);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        e.mem.set_u32(array + 8, 0x8000_0000 | words.len() as u32);
        array
    }
    #[test]
    fn hk_statistics_process_register_process() {
        Diff::new(entry!(
            0x00dd_c1a0,
            object_ops::hkstatisticsprocess::hk_statistics_process_register_process()
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_7000, 0x1000);
            e.map(0x0126_8000, 0x2000);
            e.mem.set_f64(THOUSAND, 1000.0);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                let requested = e.mem.u32(a[1]);
                l.borrow_mut().push((ALLOCATE_SLOT, vec![requested]));
                e.mem.set_u32(a[1], requested + 4);
                answer(e.mem.alloc(requested + 4))
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_SLOT, move |_, a| {
                l.borrow_mut().push((FREE_SLOT, a[1..].to_vec()));
                Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| answer(router));

            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let (array, element_size) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = (size * 2).max(1);
                let data = e.mem.alloc(capacity * element_size);
                if size > 0 {
                    let old = e.mem.u32(array);
                    let kept = e.mem.bytes(old, size * element_size);
                    e.mem.write(data, &kept);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(STRING_MAP_ARRAY_CONSTRUCTOR, move |e, a| {
                l.borrow_mut()
                    .push((STRING_MAP_ARRAY_CONSTRUCTOR, a.to_vec()));
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                e.mem.set_u32(a[0] + 8, 0x8000_0000);
                answer(a[0])
            });
            for address in [
                FRAME_INFO_CONSTRUCTOR,
                GET_TICKS_PER_SECOND,
                ARRAY_STREAM_WRITER_CONSTRUCTOR,
                ARRAY_STREAM_WRITER_DESTRUCTOR,
                LAYOUT_RULES_COPY,
                WRITE_OBJECT,
                ARRAY_RESERVE,
                MAP_RESERVE,
                MAP_CLEAR_AND_DEALLOCATE,
                MAP_CLEANUP,
                STRING_MAP_ELEMENT_CONSTRUCTOR,
                READ_MONITOR_RANGE,
                STRING_PTR_ASSIGN,
                STRING_PTR_DESTRUCTOR,
                STRING_MAP_DESTRUCTOR,
                OARCHIVE_WRITE_32U,
                OARCHIVE_WRITE_32,
                OARCHIVE_WRITE_RAW,
                OARCHIVE_WRITE_BYTE,
                PROCESS_FACTORY_REGISTER,
                TLS_GET_VALUE,
            ] {
                logging(e, &log, address, 0);
            }
            e.mem.set_u32(PROCESS_FACTORY_REGISTRY, 0x4a4a);
            logging(e, &log, PROCESS_FACTORY_REGISTER, 0x77);
            args![].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_statistics_process_step() {
        Diff::new(entry!(
            0x00dd_c1c0,
            object_ops::hkstatisticsprocess::hk_statistics_process_step(Ptr, f32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_7000, 0x1000);
            e.map(0x0126_8000, 0x2000);
            e.mem.set_f64(THOUSAND, 1000.0);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                let requested = e.mem.u32(a[1]);
                l.borrow_mut().push((ALLOCATE_SLOT, vec![requested]));
                e.mem.set_u32(a[1], requested + 4);
                answer(e.mem.alloc(requested + 4))
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_SLOT, move |_, a| {
                l.borrow_mut().push((FREE_SLOT, a[1..].to_vec()));
                Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| answer(router));

            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let (array, element_size) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = (size * 2).max(1);
                let data = e.mem.alloc(capacity * element_size);
                if size > 0 {
                    let old = e.mem.u32(array);
                    let kept = e.mem.bytes(old, size * element_size);
                    e.mem.write(data, &kept);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(STRING_MAP_ARRAY_CONSTRUCTOR, move |e, a| {
                l.borrow_mut()
                    .push((STRING_MAP_ARRAY_CONSTRUCTOR, a.to_vec()));
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                e.mem.set_u32(a[0] + 8, 0x8000_0000);
                answer(a[0])
            });
            for address in [
                FRAME_INFO_CONSTRUCTOR,
                GET_TICKS_PER_SECOND,
                ARRAY_STREAM_WRITER_CONSTRUCTOR,
                ARRAY_STREAM_WRITER_DESTRUCTOR,
                LAYOUT_RULES_COPY,
                WRITE_OBJECT,
                ARRAY_RESERVE,
                MAP_RESERVE,
                MAP_CLEAR_AND_DEALLOCATE,
                MAP_CLEANUP,
                STRING_MAP_ELEMENT_CONSTRUCTOR,
                READ_MONITOR_RANGE,
                STRING_PTR_ASSIGN,
                STRING_PTR_DESTRUCTOR,
                STRING_MAP_DESTRUCTOR,
                OARCHIVE_WRITE_32U,
                OARCHIVE_WRITE_32,
                OARCHIVE_WRITE_RAW,
                OARCHIVE_WRITE_BYTE,
                PROCESS_FACTORY_REGISTER,
                TLS_GET_VALUE,
            ] {
                logging(e, &log, address, 0);
            }
            let this = process(e, &[]);
            e.mem.set_u32(this + 0xc, 0);
            args![this, 0.0f32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_99_hk_debug_display_process_ctor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_HANDLER: u32 = 0x00c9_9ce0;
    const DEBUG_DISPLAY: u32 = 0x0126_81e0;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const REGISTER_PROCESS: u32 = 0x00dd_cbc0;
    const REMOVE_HANDLER: u32 = 0x00c9_9590;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    type ConstructorCall = (Vec<u32>, u16);
    #[test]
    fn hk_debug_display_process_ctor() {
        Diff::new(entry!(0x00dd_caf0, object_ops::support_99_hk_debug_display_process_ctor::hk_debug_display_process_ctor(Ptr) -> Ptr))

            .goes_by_address(&[0x00dd_cbc0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let id: u32 = 0;

                e.map(0x0126_8000, 0x2000);
                e.set_global(DEBUG_DISPLAY, 0x5555u32);
                e.set_global(PROCESS_ID, id);
                let seen = Rc::new(RefCell::new(Vec::new()));
                for address in [REGISTER_PROCESS, ADD_HANDLER, REMOVE_HANDLER] {
                    let seen = seen.clone();
                    e.register_double(address, move |_, words| {
                        seen.borrow_mut().push((address, words.to_vec()));
                        Ret::default()
                    });
                }
                let this = e.mem.alloc(0x30);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn builds_the_object_and_answers_its_second_base() {
        Diff::new(entry!(0x00dd_cb90, object_ops::support_99_hk_debug_display_process_ctor::builds_the_object_and_answers_its_second_base(u32) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00dd_caf0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                let seen: Rc<RefCell<Vec<ConstructorCall>>> = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00dd_caf0, move |e, a| {
                    log.borrow_mut().push((a.to_vec(), e.mem.u16(a[0] + 4)));
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                args![0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdebugdisplayprocess {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    #[test]
    fn hk_debug_display_process_register_process() {
        Diff::new(entry!(
            0x00dd_cbc0,
            object_ops::hkdebugdisplayprocess::hk_debug_display_process_register_process()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_9000, 0x1000);
            e.register_double(REGISTER_PROCESS, |_, _| Ret {
                eax: 0x4321,
                ..Ret::default()
            });
            e.set_global(PROCESS_FACTORY, 0x5555u32);

            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpshapedisplaybuilder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn allocates_and_initialises_the_block() {
        Diff::new(entry!(0x00dd_fcd0, object_ops::hkpshapedisplaybuilder::allocates_and_initialises_the_block() -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdisplayaabb {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const FOURTH_LANE: u32 = 0x0101_1d78;
    fn array_with(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = aligned_block(e, 0x200);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
        array
    }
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
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    fn dirty_box(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x80);
        for offset in (0..0x80).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }
    #[test]
    fn hk_display_aabb_get_wireframe_geometry() {
        Diff::new(entry!(
            0x00de_1260,
            object_ops::hkdisplayaabb::hk_display_aabb_get_wireframe_geometry(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let fourth: u32 = 0x7fc0_0001;

            e.map(0x0101_1000, 0x1000);
            e.mem.set_u32(FOURTH_LANE, fourth);

            install_reserve(e);

            let this = extents_box(e);
            let array = array_with(e, 0x8000_0000);
            args![this, array, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdisplaybox {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const EXTENT_SCALE: u32 = 0x0101_a6b0;
    const FOURTH_LANE: u32 = 0x0101_1d78;
    const NEGATIVE_ZERO: u32 = 0x010c_4990;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    fn array_with(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = aligned_block(e, 0x200);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
        array
    }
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
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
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
    #[test]
    fn hk_display_box_get_wireframe_geometry() {
        Diff::new(entry!(
            0x00de_2050,
            object_ops::hkdisplaybox::hk_display_box_get_wireframe_geometry(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_08c0, 0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let fourth: u32 = 0;

            e.map(0x0101_1000, 0x1000);
            e.map(0x0101_a000, 0x1000);
            e.map(0x010c_4000, 0x1000);
            e.mem.set_u32(FOURTH_LANE, fourth);
            e.set_global(EXTENT_SCALE, -1.0f64);
            e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);

            install_reserve(e);
            let _transforms = install_transform(e, 0x1000);

            let this = extents_box(e);
            let array = array_with(e, 0x8000_0000);
            args![this, array, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconvexradiusbuilder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn allocates_and_initialises_the_block() {
        Diff::new(entry!(0x00de_43e0, object_ops::hkpconvexradiusbuilder::allocates_and_initialises_the_block() -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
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
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpballsocketdrawer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const DRAW_BODY_FRAMES: u32 = 0x00de_4530;
    const DRAW_PIVOTS: u32 = 0x00de_44c0;
    const SET_DISPLAY_HANDLER: u32 = 0x00e1_0a10;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const UPDATE_COMMON_PARAMETERS: u32 = 0x00de_47e0;
    const LINE_DOUBLE: u32 = 0x0900_0010;
    #[test]
    fn hkp_ball_socket_drawer_draw_constraint() {
        Diff::new(entry!(
            0x00de_8090,
            object_ops::hkpballsocketdrawer::hkp_ball_socket_drawer_draw_constraint(
                Ptr, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00e1_0a10, 0x00de_47e0, 0x00c7_f640, 0x00de_44c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            for address in [
                SET_DISPLAY_HANDLER,
                UPDATE_COMMON_PARAMETERS,
                SET_TRANSFORMED_POS,
                DRAW_PIVOTS,
                DRAW_BODY_FRAMES,
                LINE_DOUBLE,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0x24, LINE_DOUBLE);
            let handler = e.mem.alloc(0x10);
            e.mem.set_u32(handler, table);
            let drawer = e.mem.alloc(0x100);
            let data = e.mem.alloc(0x80);
            let constraint = e.mem.alloc(0x20);
            e.mem.set_u32(constraint + 0xc, data);
            args![drawer, constraint, handler, 11u32, 22u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkgeometryprocessing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const FREE: u32 = 0x0040_1030;
    #[test]
    fn hk_geometry_processing_i_function_scalar_deleting_destructor() {
        Diff::new(entry!(0x00de_e620, object_ops::hkgeometryprocessing::hk_geometry_processing_i_function_scalar_deleting_destructor(Ptr, u8) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(FREE, |_, _| Ret::default());
                let object = e.mem.alloc(0x40);

                args![object, 0u8].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_101_a_new_pointer_gains_a_reference_and_the_old_one_loses_one {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    #[test]
    fn a_new_pointer_gains_a_reference_and_the_old_one_loses_one() {
        Diff::new(entry!(0x00de_e6f0, object_ops::support_101_a_new_pointer_gains_a_reference_and_the_old_one_loses_one::a_new_pointer_gains_a_reference_and_the_old_one_loses_one(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
type Observations = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
                let log: Observations = Rc::default();
                for address in [ADD_REFERENCE, REMOVE_REFERENCE] {
                    let log = log.clone();
                    e.register_double(address, move |_, words| {
                        log.borrow_mut().push((address, words.to_vec()));
                        Ret::default()
                    });
                }
                let this = e.mem.alloc(0x20);

                e.mem.set_u32(this + 0x18, 0x2000);
                args![this, 0x3000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkppulleyconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
    #[test]
    fn pulley_get_constraint_info() {
        Diff::new(entry!(
            0x00de_ef40,
            object_ops::hkppulleyconstraintdata::pulley_get_constraint_info(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(GET_CONSTRAINT_INFO_UTIL, |_, _| Ret::default());

            let data = e.mem.alloc(0x80);
            let info = e.mem.alloc(0x10);
            args![data, info].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkppaircollisionfilter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const BASE_CONSTRUCT: u32 = 0x00cb_fba0;
    const EMPTY_CALL: u32 = 0x00a2_9680;
    const MAP: u32 = 0x30;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1e40;
    const MAP_RESERVE: u32 = 0x00cb_2030;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
    const ALLOCATOR: u32 = 0x0030_2000;
    const ROUTER: u32 = 0x0030_1000;
    #[test]
    fn the_constructor_and_destructor_manage_the_map_and_the_reference() {
        Diff::new(entry!(0x00de_f350, object_ops::hkppaircollisionfilter::the_constructor_and_destructor_manage_the_map_and_the_reference(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(ROUTER, 0x20);
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: ROUTER,
                    ..Ret::default()
                });

                for address in [
                    BASE_CONSTRUCT,
                    MAP_RESERVE,
                    ADD_REFERENCE,
                    RELEASE_REFERENCE,
                    MAP_CLEAR_AND_DEALLOCATE,
                    EMPTY_CALL,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                let filter = e.mem.alloc(0x60);
                e.mem.set_u32(filter + MAP + 8, 0x1234);

                args![filter, 0x5150u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_101_runs_the_callee_unless_the_object_is_null {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;

    #[test]
    fn runs_the_callee_unless_the_object_is_null() {
        Diff::new(entry!(0x00df_6440, object_ops::support_101_runs_the_callee_unless_the_object_is_null::runs_the_callee_unless_the_object_is_null(Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(0x00c9_3d10, |_, _| Ret::default());
                let _object = e.mem.alloc(0x40);

                args![0u32, 7u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_102_fill_copies_the_columns_to_their_slots {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const SET_UP_AFTER_FILL: u32 = 0x00e2_d440;
    #[test]
    fn fill_copies_the_columns_to_their_slots() {
        Diff::new(entry!(0x00df_af80, object_ops::support_102_fill_copies_the_columns_to_their_slots::fill_copies_the_columns_to_their_slots(Ptr, Ptr, Ptr, Ptr)))

            .goes_by_address(&[0x00e2_d440]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let record = e.mem.alloc(0x120);
                for offset in (0..0x120).step_by(4) {
                    e.mem.set_u32(record + offset, 0xdead_beef);
                }
                let matrices: Vec<u32> = (0..3u32)
                    .map(|m| {
                        let at = e.mem.alloc(0x40);
                        for offset in (0..0x40).step_by(4) {
                            e.mem.set_u32(at + offset, 0x1000 * (m + 1) + offset);
                        }
                        at
                    })
                    .collect();
                e.register_double(SET_UP_AFTER_FILL, move |e, a| {
                    e.mem.set_u32(a[0] + 0xc, 0x77);
                    Ret::default()
                });

                args![record, matrices[0], matrices[1], matrices[2]].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_102_hk_memory_resource_handle_external_link_cleanup_loaded_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn hk_memory_resource_handle_external_link_cleanup_loaded_object() {
        Diff::new(entry!(0x00df_b490, object_ops::support_102_hk_memory_resource_handle_external_link_cleanup_loaded_object::hk_memory_resource_handle_external_link_cleanup_loaded_object(Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(0x00cb_0c00, |_, _| Ret::default());

                args![0x5000u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_wavelet_compressed_animation_finish_loaded_object() {
        Diff::new(entry!(0x00df_b570, object_ops::support_102_hk_memory_resource_handle_external_link_cleanup_loaded_object::hka_wavelet_compressed_animation_finish_loaded_object(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(0x00e2_fc10, |_, _| Ret::default());
                let object = e.mem.alloc(0x10);

                args![object, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_102_stores_the_vtable_and_runs_the_finish_only_when_finishing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn stores_the_vtable_and_runs_the_finish_only_when_finishing() {
        Diff::new(entry!(0x00df_b8b0, object_ops::support_102_stores_the_vtable_and_runs_the_finish_only_when_finishing::stores_the_vtable_and_runs_the_finish_only_when_finishing(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(0x00e3_1900, |_, _| Ret::default());
                let _object = e.mem.alloc(0x40);

                args![0u32, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmultirayshapeclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RAYS: u32 = 0x10;
    const ALLOCATOR: u32 = 0x0030_2000;
    const ALLOCATOR_VTABLE: u32 = 0x0030_3000;
    const FAKE_DELETE: u32 = 0x7000_0008;
    const FAKE_FREE: u32 = 0x7000_0010;
    const ROUTER: u32 = 0x0030_1000;
    fn shape(e: &mut Engine, capacity: u32) -> u32 {
        let me = e.mem.alloc(0x30);
        e.mem.set_u32(me, 0x1234);
        e.mem.set_u16(me + 4, 0x30);
        e.mem.set_u32(me + RAYS, 0x00c0_0000);
        e.mem.set_u32(me + RAYS + 4, 3);
        e.mem.set_u32(me + RAYS + 8, capacity);
        me
    }
    #[test]
    fn hkp_multi_ray_shape_scalar_deleting_destructor() {
        Diff::new(entry!(0x00df_d130, object_ops::hkpmultirayshapeclass::hkp_multi_ray_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(ROUTER, 0x20);
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.map(ALLOCATOR, 8);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, FAKE_DELETE, 0, FAKE_FREE]);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: ROUTER,
                    ..Ret::default()
                });
                e.register(FAKE_DELETE, |_, _| Ret::default());
                e.register(FAKE_FREE, |_, _| Ret::default());

                let me = shape(e, 8);

                args![me, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkxvertexvectordatachannelclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FREE_ARRAY_DOUBLE: u32 = 0x0900_0021;
    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0011;
    #[test]
    fn hkx_vertex_vector_data_channel_scalar_deleting_destructor() {
        Diff::new(entry!(0x00e0_25a0, object_ops::hkxvertexvectordatachannelclass::hkx_vertex_vector_data_channel_scalar_deleting_destructor(Ptr, u8) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 8, FREE_BLOCK_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let array_log = Rc::clone(&log);
                e.register_double(FREE_ARRAY_DOUBLE, move |_, a| {
                    array_log.borrow_mut().extend([1, a[1], a[2]]);
                    Ret::default()
                });
                let block_log = Rc::clone(&log);
                e.register_double(FREE_BLOCK_DOUBLE, move |_, a| {
                    block_log.borrow_mut().extend([2, a[1], a[2]]);
                    Ret::default()
                });
                let this = e.mem.alloc(0x40);
                e.mem.set_u16(this + 4, 0x20);
                e.mem.set_u32(this + 8, 0x0222_0000);
                e.mem.set_u32(this + 0xc, 3);
                e.mem.set_u32(this + 0x10, 5);
                args![this, 0xffff_fffeu32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkxanimatedmatrixclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use engine_typed::havok::object_ops::layouts::HkxAnimatedMatrix;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FREE_ARRAY_SLOT: u32 = 0x0900_0091;
    const FREE_BLOCK_SLOT: u32 = 0x0900_0090;
    type Frees = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn matrix(e: &mut Engine, data: u32, size: u32, capacity: u32) -> u32 {
        let this = e.mem.alloc(0x14);
        e.mem.set_u16(this + 4, 0x1c);
        e.mem.set_u32(this, 0x1111);
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, size);
        e.mem.set_u32(this + 0x10, capacity);
        this
    }
    #[test]
    fn hkx_animated_matrix_scalar_deleting_destructor() {
        Diff::new(entry!(0x00e0_2650, object_ops::hkxanimatedmatrixclass::hkx_animated_matrix_scalar_deleting_destructor(Ptr<HkxAnimatedMatrix>, u8) -> Ptr<HkxAnimatedMatrix>))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 8, FREE_BLOCK_SLOT);
                e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x24);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(GET_MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let frees: Frees = Rc::new(RefCell::new(Vec::new()));
                for slot in [FREE_BLOCK_SLOT, FREE_ARRAY_SLOT] {
                    let log = Rc::clone(&frees);
                    e.register_double(slot, move |_, a| {
                        log.borrow_mut().push((slot, a[1..].to_vec()));
                        Ret::default()
                    });
                }
                let this = matrix(e, 0x5000, 3, 5);
                args![this, 1u8].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkobjectresource {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const CLASS_CHAIN_CONTAINS: u32 = 0x00d4_6d80;
    const CLASS_NAME: u32 = 0x00d4_6d40;
    const CLASS_OBJECT_SIZE: u32 = 0x00d4_70d0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    type Log = Rc<RefCell<Vec<String>>>;
    const STEAL_SLOT: u32 = 0x0900_0040;
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    fn resource(e: &mut Engine) -> u32 {
        e.mem.alloc(0x20)
    }
    const OBJECT_REGISTRY_GLOBAL: u32 = 0x0126_8b08;
    const REGISTRY_FIRST: u32 = 0x0900_0050;
    const REGISTRY_SECOND: u32 = 0x0900_0060;
    const FINDER_SLOT: u32 = 0x0900_0010;
    #[test]
    fn hk_object_resource_steal_contents_pointer() {
        Diff::new(entry!(0x00e0_4e70, object_ops::hkobjectresource::hk_object_resource_steal_contents_pointer(Ptr, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x2000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let seen = Rc::clone(&log);
                e.register_double(ADD_REFERENCE, move |_, a| {
                    seen.borrow_mut().push(format!("add:{:x}", a[0]));
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(REMOVE_REFERENCE, move |_, a| {
                    seen.borrow_mut().push(format!("remove:{:x}", a[0]));
                    Ret::default()
                });
                e.register(CLASS_NAME, |e, a| Ret {
                    eax: e.mem.u32(a[0]),
                    ..Ret::default()
                });
                e.register(CLASS_OBJECT_SIZE, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 8),
                    ..Ret::default()
                });

                e.register(CLASS_CHAIN_CONTAINS, |e, a| {
                    let found = e.mem.u32(a[2] + 4) == a[0] || a[2] == a[0];
                    e.mem.set_u8(a[1], u8::from(found));
                    Ret {
                        eax: a[1],
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(STEAL_SLOT, move |_, a| {
                    seen.borrow_mut()
                        .push(format!("steal:{:x}:{:x}", a[1], a[2]));
                    Ret::default()
                });
                let this = object(e, &[(0x18, STEAL_SLOT)]);
                e.mem.set_u32(this + 8, 0x77);
                e.mem.set_u32(this + 0xc, 0x88);
                args![this, 5u32, 6u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_object_resource_get_contents_type_name() {
        Diff::new(entry!(0x00e0_4ea0, object_ops::hkobjectresource::hk_object_resource_get_contents_type_name(Ptr) -> u32))

            .goes_by_address(&[0x00d4_6d40]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x2000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let seen = Rc::clone(&log);
                e.register_double(ADD_REFERENCE, move |_, a| {
                    seen.borrow_mut().push(format!("add:{:x}", a[0]));
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(REMOVE_REFERENCE, move |_, a| {
                    seen.borrow_mut().push(format!("remove:{:x}", a[0]));
                    Ret::default()
                });
                e.register(CLASS_NAME, |e, a| Ret {
                    eax: e.mem.u32(a[0]),
                    ..Ret::default()
                });
                e.register(CLASS_OBJECT_SIZE, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 8),
                    ..Ret::default()
                });

                e.register(CLASS_CHAIN_CONTAINS, |e, a| {
                    let found = e.mem.u32(a[2] + 4) == a[0] || a[2] == a[0];
                    e.mem.set_u8(a[1], u8::from(found));
                    Ret {
                        eax: a[1],
                        ..Ret::default()
                    }
                });
                let _ = log;
                let this = resource(e);
                let class = e.mem.alloc(0x20);
                e.mem.set_u32(class, 0x5151);
                e.mem.set_u32(this + 0xc, class);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn constructor_takes_the_pair_and_references_the_registry_objects() {
        Diff::new(entry!(0x00e0_4f10, object_ops::hkobjectresource::constructor_takes_the_pair_and_references_the_registry_objects(Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x2000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let seen = Rc::clone(&log);
                e.register_double(ADD_REFERENCE, move |_, a| {
                    seen.borrow_mut().push(format!("add:{:x}", a[0]));
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(REMOVE_REFERENCE, move |_, a| {
                    seen.borrow_mut().push(format!("remove:{:x}", a[0]));
                    Ret::default()
                });
                e.register(CLASS_NAME, |e, a| Ret {
                    eax: e.mem.u32(a[0]),
                    ..Ret::default()
                });
                e.register(CLASS_OBJECT_SIZE, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 8),
                    ..Ret::default()
                });

                e.register(CLASS_CHAIN_CONTAINS, |e, a| {
                    let found = e.mem.u32(a[2] + 4) == a[0] || a[2] == a[0];
                    e.mem.set_u8(a[1], u8::from(found));
                    Ret {
                        eax: a[1],
                        ..Ret::default()
                    }
                });
                e.register(REGISTRY_FIRST, |_, _| Ret {
                    eax: 0x1111,
                    ..Ret::default()
                });
                e.register(REGISTRY_SECOND, |_, _| Ret::default());
                let registry = object(e, &[(0x10, REGISTRY_FIRST), (0xc, REGISTRY_SECOND)]);
                e.mem.set_u32(OBJECT_REGISTRY_GLOBAL, registry);
                let this = resource(e);
                let pair = e.mem.alloc(8);
                e.mem.set_u32(pair, 0x2222);
                e.mem.set_u32(pair + 4, 0x3333);
                args![this, pair].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_object_resource_get_contents_pointer() {
        Diff::new(entry!(0x00e0_5030, object_ops::hkobjectresource::hk_object_resource_get_contents_pointer(Ptr, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x2000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let seen = Rc::clone(&log);
                e.register_double(ADD_REFERENCE, move |_, a| {
                    seen.borrow_mut().push(format!("add:{:x}", a[0]));
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(REMOVE_REFERENCE, move |_, a| {
                    seen.borrow_mut().push(format!("remove:{:x}", a[0]));
                    Ret::default()
                });
                e.register(CLASS_NAME, |e, a| Ret {
                    eax: e.mem.u32(a[0]),
                    ..Ret::default()
                });
                e.register(CLASS_OBJECT_SIZE, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 8),
                    ..Ret::default()
                });

                e.register(CLASS_CHAIN_CONTAINS, |e, a| {
                    let found = e.mem.u32(a[2] + 4) == a[0] || a[2] == a[0];
                    e.mem.set_u8(a[1], u8::from(found));
                    Ret {
                        eax: a[1],
                        ..Ret::default()
                    }
                });
                let _ = log;

                e.register(FINDER_SLOT, |_, a| Ret {
                    eax: a[1],
                    ..Ret::default()
                });
                let finder = object(e, &[(0x10, FINDER_SLOT)]);
                let this = resource(e);

                let own = e.mem.alloc(0x20);
                e.mem.set_u32(own, own);
                let requested = e.mem.alloc(0x20);
                e.mem.set_u32(requested + 4, own);
                e.mem.set_u32(this + 8, 0x4444);
                e.mem.set_u32(this + 0xc, own);
                e.mem.set_u32(this + 0x10, finder);
                args![this, 0u32, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkmemorystreamreader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    fn reader(e: &mut Engine, bytes: &[u8]) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0, 0, 0x00e0_59a0]);
        let buffer = e.mem.alloc(bytes.len() as u32);
        e.mem.write(buffer, bytes);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, 0x4400_0000);
        e.mem.set_u32(this + 8, buffer);
        e.mem.set_u32(this + 0x10, bytes.len() as u32);
        e.mem.set_u32(this + 0x14, 0xffff_ffff);
        this
    }
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const EASY_FREE: u32 = 0x00c8_56c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    fn install_router(e: &mut Engine) -> (u32, u32) {
        let router = e.mem.alloc(0x24);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(EASY_FREE, |_, _| Ret::default());
        e.register(MEM_COPY, copy_double);
        (router, allocator)
    }
    fn copy_double(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    }
    #[test]
    fn hk_memory_stream_reader_skip() {
        Diff::new(entry!(0x00e0_5af0, object_ops::hkmemorystreamreader::hk_memory_stream_reader_skip(Ptr, i32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = reader(e, &[0; 10]);

                args![this, 4i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_memory_stream_reader_hk_memory_stream_reader() {
        Diff::new(entry!(0x00e0_5b40, object_ops::hkmemorystreamreader::hk_memory_stream_reader_hk_memory_stream_reader(Ptr, u32, u32, u32) -> Ptr))

            .goes_by_address(&[0x00c8_5750,0x00c8_5690]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (_, _allocator) = install_router(e);
                let source = e.mem.alloc(8);
                e.mem.write(source, &[9, 8, 7, 6, 5, 4, 3, 2]);
                let this = e.mem.alloc(0x20);
                e.mem.write(this, &[0xcd; 0x20]);

                args![this, source, 8u32, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmoppcodegenerator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const EASY_FREE: u32 = 0x00c8_56c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const MEM_SET: u32 = 0x00cb_1280;
    const ALLOCATE_SLOT: u32 = 0x0900_0501;
    const FREE_SLOT: u32 = 0x0900_0502;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }
    #[test]
    fn hkp_mopp_code_generator_compile_code() {
        Diff::new(entry!(0x00e0_64f0, object_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_compile_code(Ptr) -> Ptr))

            .goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00c8_56c0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Log = Rc::default();
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(vtable + 0x10, FREE_SLOT);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    push(&sink, vec![1, a[1]]);
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(FREE_SLOT, move |_, a| {
                    push(&sink, vec![2, a[1], a[2]]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(EASY_ALLOC, move |e, a| {
                    push(&sink, vec![3, a[0], a[1]]);
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(EASY_FREE, move |_, a| {
                    push(&sink, vec![4, a[0], a[1]]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(MEM_SET, move |e, a| {
                    push(&sink, vec![5, a[1], a[2]]);
                    for i in 0..a[2] {
                        e.mem.set_u8(a[0] + i, a[1] as u8);
                    }
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    push(&sink, vec![6, a[2]]);
                    for i in 0..a[2] {
                        let byte = e.mem.u8(a[1] + i);
                        e.mem.set_u8(a[0] + i, byte);
                    }
                    Ret::default()
                });

                let reserves: Log = Rc::default();
                let sink = Rc::clone(&reserves);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    push(&sink, a.to_vec());
                    let data = e.mem.alloc(a[2]);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let this = e.mem.alloc(0x40);
                let buffer = e.mem.alloc(0x40);
                for i in 0..5 {
                    e.mem.set_u8(buffer + 0x3b + i, 1 + i as u8);
                }
                e.mem.set_u32(this + 8, 0x40);
                e.mem.set_u32(this + 0xc, 5);
                e.mem.set_u32(this + 0x10, buffer);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_mopp_code_generator_constructor() {
        Diff::new(entry!(0x00e0_65f0, object_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_constructor(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00c8_5750,0x00c8_5690]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Log = Rc::default();
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(vtable + 0x10, FREE_SLOT);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    push(&sink, vec![1, a[1]]);
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(FREE_SLOT, move |_, a| {
                    push(&sink, vec![2, a[1], a[2]]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(EASY_ALLOC, move |e, a| {
                    push(&sink, vec![3, a[0], a[1]]);
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(EASY_FREE, move |_, a| {
                    push(&sink, vec![4, a[0], a[1]]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(MEM_SET, move |e, a| {
                    push(&sink, vec![5, a[1], a[2]]);
                    for i in 0..a[2] {
                        e.mem.set_u8(a[0] + i, a[1] as u8);
                    }
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    push(&sink, vec![6, a[2]]);
                    for i in 0..a[2] {
                        let byte = e.mem.u8(a[1] + i);
                        e.mem.set_u8(a[0] + i, byte);
                    }
                    Ret::default()
                });

                let this = e.mem.alloc(0x40);
                args![this, 0x100u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdisplaysphere {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const ROTATION_FROM_QUATERNION: u32 = 0x00cb_2d90;
    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    #[test]
    fn hk_display_sphere_constructor() {
        Diff::new(entry!(0x00e0_af50, object_ops::hkdisplaysphere::hk_display_sphere_constructor(Ptr, Ptr, u32, u32) -> Ptr))

            .goes_by_address(&[0x00cb_2d90]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.register(ROTATION_FROM_QUATERNION, |_, _| Ret::default());

                let this = aligned(e, 0x80);
                e.mem.write(this, &[0xcd; 0x80]);
                let vector = aligned(e, 0x10);
                for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                    e.mem.set_f32(vector + 4 * lane as u32, value);
                }
                args![this, vector, 7u32, 9u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkmonitorstreamanalyzer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const BAR_SCALE: u32 = 0x0102_fc70;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const COLOR_MAP_CLEAR: u32 = 0x00cb_1a90;
    const COLOR_MAP_DELETE: u32 = 0x00a2_9680;
    const COLOR_MAP_RESERVE: u32 = 0x00cb_1fe0;
    const CRT_MEMSET: u32 = 0x00ec_61c0;
    const DEFAULT_TOTAL: u32 = 0x0101_3974;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const EASY_FREE: u32 = 0x00c8_56c0;
    const FTOL: u32 = 0x00ec_62c0;
    const HUNDRED: u32 = 0x0101_7a40;
    const LIMIT_FLOOR_DOUBLE: u32 = 0x010e_a718;
    const LIMIT_FLOOR_FLOAT: u32 = 0x010e_a710;
    const LIMIT_UNSET: u32 = 0x0101_2054;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00cb_1280;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const PRINTF: u32 = 0x00cc_0410;
    const QUARTER: u32 = 0x0102_90b0;
    const SMOOTHING: u32 = 0x0103_c7c8;
    const SMOOTH_LIMIT: u32 = 0x011b_dd84;
    const SNPRINTF: u32 = 0x00cb_0f60;
    const START_UNSET: u32 = 0x010e_a720;
    const STREAM_PUT_CHAR: u32 = 0x00cc_01a0;
    const STREAM_PUT_STRING: u32 = 0x00cc_01c0;
    const STREAM_WRITE: u32 = 0x00cc_0470;
    const STR_CASE_CMP: u32 = 0x00cb_0fe0;
    const STR_CMP: u32 = 0x00cb_0fa0;
    const STR_LEN: u32 = 0x00cb_10d0;
    const TEXT_STREAM_DELETE: u32 = 0x00cc_00e0;
    const TEXT_STREAM_NEW: u32 = 0x00cc_0630;
    const THOUSAND: u32 = 0x0101_7b70;
    const THOUSANDTH: u32 = 0x0101_6978;
    const TICK_THRESHOLD: u32 = 0x0101_712c;
    const TWO_POW_32: u32 = 0x0109_9378;
    const TWO_POW_32_DOUBLE: u32 = 0x0101_a6b8;
    const ALLOCATE: u32 = 0x4500_0100;
    const FREE_BLOCK: u32 = 0x4500_0101;
    const FREE_DATA: u32 = 0x4500_0102;
    fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let new = e.mem.alloc(capacity.max(1) * element);
        if old != 0 && size != 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }
    fn router_of(e: &mut Engine) -> u32 {
        e.call(MEMORY_ROUTER, &args![]).u32()
    }
    fn text(e: &mut Engine, string: &str) -> u32 {
        let at = e.mem.alloc(string.len() as u32 + 1);
        e.mem.set_cstr(at, string.as_bytes());
        at
    }
    const NOT_OWNED: u32 = 0x8000_0000;
    #[test]
    fn hk_monitor_stream_string_map_string_map() {
        Diff::new(entry!(0x00e0_bf20, object_ops::hkmonitorstreamanalyzer::hk_monitor_stream_string_map_string_map(Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(0x00cb_0a60, |_, _| Ret::default());
                let this = e.mem.alloc(0x10);

                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_tag_collector_inserts_each_command_word_and_the_names_inside_commands() {
        Diff::new(entry!(0x00e0_cd20, object_ops::hkmonitorstreamanalyzer::the_tag_collector_inserts_each_command_word_and_the_names_inside_commands(u32, u32, u32)))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, 0x4400_0000);
                let router = e.mem.alloc(0x24);
                for offset in [0xc, 0x10, 0x14] {
                    e.mem.set_u32(router + offset, allocator);
                }
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register(ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register(FREE_BLOCK, |_, _| Ret::default());
                e.register(FREE_DATA, |_, _| Ret::default());
                e.register(PRINTF, |_, _| Ret::default());
                e.register(SNPRINTF, |_, _| Ret::default());
                e.register(MEM_SET, |e, a| {
                    for at in 0..a[2] {
                        e.mem.set_u8(a[0] + at, a[1] as u8);
                    }
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(ARRAY_RESERVE, |e, a| {
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                e.register(ARRAY_RESERVE_MORE, |e, a| {
                    let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                    grow(e, a[1], (capacity * 2).max(4), a[2]);
                    Ret::default()
                });
                e.register(STR_CMP, |e, a| {
                    let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                    Ret {
                        eax: match first.cmp(&second) {
                            std::cmp::Ordering::Less => u32::MAX,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        },
                        ..Ret::default()
                    }
                });
                e.register(STR_CASE_CMP, |e, a| {
                    let first = e.mem.cstr(a[0]).to_ascii_lowercase();
                    let second = e.mem.cstr(a[1]).to_ascii_lowercase();
                    Ret {
                        eax: match first.cmp(&second) {
                            std::cmp::Ordering::Less => u32::MAX,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        },
                        ..Ret::default()
                    }
                });
                e.register(0x00dd_eff0, |_, _| Ret::default());
                e.register(STR_LEN, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                e.register(CRT_MEMSET, |e, a| {
                    for at in 0..a[2] {
                        e.mem.set_u8(a[0] + at, a[1] as u8);
                    }
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(FTOL, |_, a| {
                    let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                    Ret {
                        eax: value.trunc() as i64 as u32,
                        ..Ret::default()
                    }
                });
                e.register(EASY_ALLOC, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(8)),
                    ..Ret::default()
                });
                for address in [
                    EASY_FREE,
                    STREAM_WRITE,
                    STREAM_PUT_CHAR,
                    STREAM_PUT_STRING,
                    TEXT_STREAM_NEW,
                    TEXT_STREAM_DELETE,
                    COLOR_MAP_RESERVE,
                    COLOR_MAP_CLEAR,
                    COLOR_MAP_DELETE,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                e.mem.set_f64(HUNDRED, 100.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
                e.mem.set_f64(ONE_DOUBLE, 1.0);
                e.mem.set_f32(LIMIT_UNSET, -1.0);
                e.mem.set_f32(TICK_THRESHOLD, 5.0);
                e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
                e.mem.set_f64(THOUSAND, 1000.0);
                e.mem.set_f64(QUARTER, 0.25);
                e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
                e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
                e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
                e.mem.set_f32(START_UNSET, 1.0e30);
                e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
                e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
                e.mem.set_f64(BAR_SCALE, 20.0);

                let (timer, nested, split) = (text(e, "Tt"), text(e, "Ln"), text(e, "Ss"));
                let (value, skip, stop) = (text(e, "Mv"), text(e, "N"), text(e, "F"));
                e.register(MAP_INSERT, |_, _| Ret::default());
                let stream = e.mem.alloc(0x80);
                let words = [
                    timer, 1, 2, // T
                    nested, 3, 4, split, // L, word 3 is a name too
                    value, 9,    // M
                    skip, // N
                    5,    // below 10
                    stop, // F: inserted, then the walk ends
                    timer, 1, 2,
                ];
                for (i, word) in words.into_iter().enumerate() {
                    e.mem.set_u32(stream + 4 * i as u32, word);
                }
                let router = router_of(e);
                let _allocator = e.mem.u32(router + 0x10);

                args![stream, stream + 4 * 15, 0x66u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_monitor_stream_color_table_add_color() {
        Diff::new(entry!(
            0x00e0_d980,
            object_ops::hkmonitorstreamanalyzer::hk_monitor_stream_color_table_add_color(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, 0x4400_0000);
            let router = e.mem.alloc(0x24);
            for offset in [0xc, 0x10, 0x14] {
                e.mem.set_u32(router + offset, allocator);
            }
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(FREE_BLOCK, |_, _| Ret::default());
            e.register(FREE_DATA, |_, _| Ret::default());
            e.register(PRINTF, |_, _| Ret::default());
            e.register(SNPRINTF, |_, _| Ret::default());
            e.register(MEM_SET, |e, a| {
                for at in 0..a[2] {
                    e.mem.set_u8(a[0] + at, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(ARRAY_RESERVE, |e, a| {
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                grow(e, a[1], (capacity * 2).max(4), a[2]);
                Ret::default()
            });
            e.register(STR_CMP, |e, a| {
                let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                Ret {
                    eax: match first.cmp(&second) {
                        std::cmp::Ordering::Less => u32::MAX,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    },
                    ..Ret::default()
                }
            });
            e.register(STR_CASE_CMP, |e, a| {
                let first = e.mem.cstr(a[0]).to_ascii_lowercase();
                let second = e.mem.cstr(a[1]).to_ascii_lowercase();
                Ret {
                    eax: match first.cmp(&second) {
                        std::cmp::Ordering::Less => u32::MAX,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    },
                    ..Ret::default()
                }
            });
            e.register(0x00dd_eff0, |_, _| Ret::default());
            e.register(STR_LEN, |e, a| Ret {
                eax: e.mem.cstr(a[0]).len() as u32,
                ..Ret::default()
            });
            e.register(CRT_MEMSET, |e, a| {
                for at in 0..a[2] {
                    e.mem.set_u8(a[0] + at, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(FTOL, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    eax: value.trunc() as i64 as u32,
                    ..Ret::default()
                }
            });
            e.register(EASY_ALLOC, |e, a| Ret {
                eax: e.mem.alloc(a[1].max(8)),
                ..Ret::default()
            });
            for address in [
                EASY_FREE,
                STREAM_WRITE,
                STREAM_PUT_CHAR,
                STREAM_PUT_STRING,
                TEXT_STREAM_NEW,
                TEXT_STREAM_DELETE,
                COLOR_MAP_RESERVE,
                COLOR_MAP_CLEAR,
                COLOR_MAP_DELETE,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            e.mem.set_f64(HUNDRED, 100.0);
            e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
            e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
            e.mem.set_f64(ONE_DOUBLE, 1.0);
            e.mem.set_f32(LIMIT_UNSET, -1.0);
            e.mem.set_f32(TICK_THRESHOLD, 5.0);
            e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
            e.mem.set_f64(THOUSAND, 1000.0);
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
            e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
            e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
            e.mem.set_f32(START_UNSET, 1.0e30);
            e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
            e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
            e.mem.set_f64(BAR_SCALE, 20.0);

            e.register(0x00cb_0b80, |_, _| Ret::default());
            e.register(0x00cb_0bd0, |_, _| Ret::default());
            e.register(0x00cb_0c00, |_, _| Ret::default());
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 8 + 8, NOT_OWNED);
            let name = text(e, "Havok");

            args![this, name, 0xff12_3456u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkgpmesh {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn new_mesh(e: &mut Engine) -> u32 {
        e.mem.alloc(0x260)
    }
    fn put_vec(e: &mut Engine, address: u32, value: [f32; 4]) {
        for (lane, word) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *word);
        }
    }
    fn vec_at(e: &Engine, address: u32) -> [f32; 4] {
        std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
    }
    #[test]
    fn casts_a_ray_through_the_tree() {
        Diff::new(entry!(0x00e1_21c0, object_ops::hkgpmesh::casts_a_ray_through_the_tree(Ptr, Ptr, Ptr, u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

type Observations = Rc<RefCell<Vec<(u32, [f32; 4], [f32; 4], u32, u32)>>>;
                let seen: Observations =
                    Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00d1_d0b0, move |e, a| {
                    let c = a[3];
                    log.borrow_mut().push((
                        e.mem.u32(c),
                        vec_at(e, c + 0x10),
                        vec_at(e, c + 0x20),
                        e.mem.u32(c + 0x30),
                        e.mem.u32(c + 0x34),
                    ));
                    e.mem.set_f32(c + 0x34, 0.25);
                    e.mem.set_u32(c + 0x30, 0x1234);
                    Ret::default()
                });
                let mesh = new_mesh(e);
                let from = e.mem.alloc(0x10);
                let to = e.mem.alloc(0x10);
                put_vec(e, from, [1.0, 2.0, 3.0, 0.0]);
                put_vec(e, to, [4.0, 6.0, 8.0, 0.0]);
                let hit = e.mem.alloc(8);
                args![mesh, from, to, hit].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod contact_frame {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;

    #[test]
    fn build_contact_frame() {
        Diff::new(entry!(
            0x00e2_b070,
            object_ops::contact_frame::build_contact_frame(Ptr, Ptr, u32, Ptr)
        ))
        .goes_by_address(&[0x00d1_bb50])
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, c| fixture(e, c.word(0), 0x00d1_d530, 0x138))
        .run()
        .assert_same();
    }
    #[test]
    fn build_alternate_frame() {
        Diff::new(entry!(
            0x00e2_b510,
            object_ops::contact_frame::build_alternate_frame(Ptr, Ptr, u32, Ptr)
        ))
        .goes_by_address(&[0x00d1_bb50])
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, c| fixture(e, c.word(0), 0x00d1_d490, 0x13c))
        .run()
        .assert_same();
    }
    fn fixture(e: &mut Engine, enabled: u32, callback: u32, offset: u32) -> Vec<u32> {
        if enabled == 0 {
            return args![0u32, 0x1000u32, 0u32, 0x2000u32].to_vec();
        }
        e.map(0x0100_0000, 0x0030_0000);
        let owner = e.mem.alloc(0x20);
        e.mem.set_u32(owner + 0x10, 0xabc0);
        let source = e.mem.alloc(0x100);
        for word in 0..0x3d {
            e.mem.set_u32(source + 4 * word, 0x1000 + word);
        }
        e.mem.set_u8(source + 0x20, 7);
        e.mem.set_u8(source + 0xc4, 9);
        e.mem.set_u32(source + 0xc0, 2);
        e.mem.set_u32(0x011b_3838, 0x7e57);
        let vector = e.mem.alloc(16);
        for i in 0..4 {
            e.mem.set_f32(vector + 4 * i, (i + 1) as f32);
        }
        e.register_double(0x00d1_bb50, |_, _| Ret::default());
        e.register_double(callback, move |e, a| {
            let frame = a[3] - 0x340;
            for i in 0..4 {
                assert_eq!(e.mem.u32(a[4] + 4 * i), frame + offset + i * 0x80);
                e.mem.set_u32(frame + 0x68 + 0x40 * i, 0xa1 + i);
                e.mem.set_f32(a[5] + 4 * i, (5 + i) as f32);
            }
            Ret::default()
        });
        args![owner, source, 0x4567u32, vector].to_vec()
    }
}

mod support_113_appends_and_grows_when_full {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn byte_array(e: &mut Engine, size: u32, capacity: u32) -> u32 {
        let array = e.mem.alloc(0x10);
        let storage = e.mem.alloc(0x80);
        e.mem.set_u32(array, storage);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
        array
    }
    #[test]
    fn appends_and_grows_when_full() {
        Diff::new(entry!(
            0x00e3_17c0,
            object_ops::support_113_appends_and_grows_when_full::appends_and_grows_when_full(
                u8, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let addresses: &[u32] = &[];

            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for &address in addresses {
                let calls = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let allocator = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let calls = Rc::clone(&log);
            e.register_double(0x00c9_0940, move |e, a| {
                calls.borrow_mut().push((0x00c9_0940, a.to_vec()));
                e.mem.set_u32(a[1] + 8, 64);
                Ret::default()
            });
            let array = byte_array(e, 0, 2);
            args![0x11u32, array].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_stores_the_word_in_the_new_bytes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};

    #[test]
    fn stores_the_word_in_the_new_bytes() {
        Diff::new(entry!(0x00e3_1ad0, object_ops::support_113_stores_the_word_in_the_new_bytes::stores_the_word_in_the_new_bytes(u16, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register_double(0x00e3_1800, |e, a| {
                    let size = e.mem.u32(a[1] + 4);
                    e.mem.set_u32(a[1] + 4, size + a[0]);
                    Ret::default()
                });
                let array = e.mem.alloc(0x10);
                let storage = e.mem.alloc(0x20);
                e.mem.write(storage, &[0xee; 0x20]);
                e.mem.set_u32(array, storage);
                e.mem.set_u32(array + 4, 3);
                e.mem.set_u32(array + 8, 0x20);
                args![0xbeefu32, array].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn stores_the_float_in_the_new_bytes() {
        Diff::new(entry!(0x00e3_1b00, object_ops::support_113_stores_the_word_in_the_new_bytes::stores_the_float_in_the_new_bytes(f32, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register_double(0x00e3_1800, |e, a| {
                    let size = e.mem.u32(a[1] + 4);
                    e.mem.set_u32(a[1] + 4, size + a[0]);
                    Ret::default()
                });
                let array = e.mem.alloc(0x10);
                let storage = e.mem.alloc(0x20);
                e.mem.write(storage, &[0xee; 0x20]);
                e.mem.set_u32(array, storage);
                e.mem.set_u32(array + 4, 3);
                e.mem.set_u32(array + 8, 0x20);
                args![2.5f32, array].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_113_appends_cleared_elements {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FREE_SLOT: u32 = 0x0900_0011;
    const GROW: u32 = 0x00c9_0940;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const RELEASE: u32 = 0x00c9_05b0;

    #[test]
    fn appends_cleared_elements() {
        Diff::new(entry!(
            0x00e3_a1e0,
            object_ops::support_113_appends_cleared_elements::appends_cleared_elements(Ptr, i32)
        ))
        .goes_by_address(&[0x00e3_9e50, 0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [FREE_SLOT, RELEASE] {
                let calls = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let calls = Rc::clone(&log);
            e.register_double(GROW, move |e, a| {
                calls.borrow_mut().push((GROW, a.to_vec()));
                let storage = e.mem.alloc(0x200);
                e.mem.set_u32(a[1], storage);
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });

            let calls = Rc::clone(&log);
            e.register_double(0x00e3_9e50, move |e, a| {
                calls.borrow_mut().push((0x00e3_9e50, a.to_vec()));
                for word in 0..8 {
                    e.mem.set_u32(a[0] + 4 * word, 0x100 + word);
                }
                Ret::default()
            });
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x18, 0x8000_0000);
            args![this, 3i32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpstiffspringchaindata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ATOM_INIT: u32 = 0x00d2_1ce0;
    const COINCIDENT_DIRECTION: u32 = 0x0126_8370;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FREE_DOUBLE: u32 = 0x0900_0001;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn adding_a_link_to_a_full_array_grows_it_then_stores_both_pivots_and_the_distance() {
        Diff::new(entry!(0x00e3_afb0, object_ops::hkpstiffspringchaindata::adding_a_link_to_a_full_array_grows_it_then_stores_both_pivots_and_the_distance(Ptr, Ptr, Ptr, f32)))

            .goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                store_vec(e, COINCIDENT_DIRECTION, [0.0, 0.0, 1.0, 0.0]);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [FREE_DOUBLE, ATOM_INIT, ARRAY_RESERVE_MORE] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let this = e.mem.alloc(0x40);
                let old = e.mem.alloc(0x30);
                e.mem.set_u32(this + 0x18, old);
                e.mem.set_u32(this + 0x1c, 1);
                e.mem.set_u32(this + 0x20, 0x8000_0001);
                let storage = e.mem.alloc(0x90);
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    e.mem.set_u32(a[1], storage);
                    e.mem.set_u32(a[1] + 8, 3);
                    Ret::default()
                });
                let first = e.mem.alloc(0x10);
                let second = e.mem.alloc(0x10);
                store_vec(e, first, [1.0, 2.0, 3.0, 4.0]);
                store_vec(e, second, [5.0, 6.0, 7.0, 8.0]);
                let signalling = f32::from_bits(0x7f80_0001);
                args![this, first, second, signalling].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpballgun {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const LISTENERS: u32 = 0x14;
    const LISTENER_COUNT: u32 = 0x18;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUEUE: u32 = 0x50;
    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
    const REMOVE_ENTITY: u32 = 0x00c9_1620;
    const ALLOC_DOUBLE: u32 = 0x0900_0001;
    const FREE_DOUBLE: u32 = 0x0900_0002;
    const LISTENER_ADDED: u32 = 0x0900_0003;
    const LISTENER_FIRED: u32 = 0x0900_0005;
    const LISTENER_REMOVED: u32 = 0x0900_0004;
    const LISTENER_VTABLE: u32 = 0x0100_0100;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn bits(v: Vec4) -> [u32; 4] {
        v.map(f32::to_bits)
    }
    fn body_in_world(e: &mut Engine, world: u32) -> u32 {
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body + 8, world);
        body
    }
    fn gun_with_queue(e: &mut Engine, capacity: u32, head: u32, bodies: &[u32]) -> (u32, u32, u32) {
        let gun = e.mem.alloc(0x60);
        let listeners = e.mem.alloc(8);
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, LISTENER_VTABLE);
        e.mem.set_u32(listeners, listener);
        e.mem.set_u32(gun + LISTENERS, listeners);
        e.mem.set_u32(gun + LISTENER_COUNT, 1);
        let queue = e.mem.alloc(0x14);
        let data = e.mem.alloc(4 * capacity);
        e.mem.set_u32(queue, data);
        e.mem.set_u32(queue + 4, capacity);
        e.mem.set_u32(queue + 8, head);
        e.mem
            .set_u32(queue + 0xc, (head + bodies.len() as u32) % capacity);
        e.mem.set_u32(queue + 0x10, bodies.len() as u32);
        for (i, body) in bodies.iter().enumerate() {
            e.mem
                .set_u32(data + 4 * ((head + i as u32) % capacity), *body);
        }
        e.mem.set_u32(gun + QUEUE, queue);
        (gun, queue, listener)
    }
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    const BASE_CONSTRUCT: u32 = 0x00e4_6660;
    const CONSTANT_MASS: u32 = 0x0101_b268;
    const CONSTANT_RADIUS: u32 = 0x0101_df44;
    const CONSTANT_SPEED: u32 = 0x0104_ef80;
    const MUZZLE_OFFSET: u32 = 0x40;
    const QUEUE_CONSTRUCT: u32 = 0x00e4_6e80;
    const QUEUE_SET_CAPACITY: u32 = 0x00e4_5460;
    const STRING_ASSIGN: u32 = 0x00cb_0c10;
    #[test]
    fn hkp_ball_gun_reset() {
        Diff::new(entry!(
            0x00e4_6ea0,
            object_ops::hkpballgun::hkp_ball_gun_reset(Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_1620])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOC_DOUBLE);
            e.mem.set_u32(vtable + 8, FREE_DOUBLE);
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
            log_callees(e, &log, &[FREE_DOUBLE, LISTENER_ADDED, LISTENER_REMOVED]);
            let sink = Rc::clone(&log);
            e.register_double(LISTENER_FIRED, move |e, a| {
                let mut words = vec![a[0]];
                words.extend(bits(load_vec(e, a[1])));
                words.extend(bits(load_vec(e, a[2])));
                sink.borrow_mut().push((LISTENER_FIRED, words));
                Ret::default()
            });
            e.put_vtable(
                LISTENER_VTABLE,
                &[0, 0, 0, LISTENER_ADDED, LISTENER_REMOVED, LISTENER_FIRED],
            );
            log_callees(e, &log, &[REMOVE_ENTITY, RELEASE_REFERENCE]);
            let first = body_in_world(e, 0x5000);
            let second = body_in_world(e, 0x6000);
            let (gun, _queue, _listener) = gun_with_queue(e, 4, 1, &[first, second]);
            args![gun, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_ball_gun_construct() {
        Diff::new(
            entry!(0x00e4_6f90, object_ops::hkpballgun::hkp_ball_gun_construct(Ptr, u32) -> Ptr),
        )
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOC_DOUBLE);
            e.mem.set_u32(vtable + 8, FREE_DOUBLE);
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
            log_callees(e, &log, &[FREE_DOUBLE, LISTENER_ADDED, LISTENER_REMOVED]);
            let sink = Rc::clone(&log);
            e.register_double(LISTENER_FIRED, move |e, a| {
                let mut words = vec![a[0]];
                words.extend(bits(load_vec(e, a[1])));
                words.extend(bits(load_vec(e, a[2])));
                sink.borrow_mut().push((LISTENER_FIRED, words));
                Ret::default()
            });
            e.put_vtable(
                LISTENER_VTABLE,
                &[0, 0, 0, LISTENER_ADDED, LISTENER_REMOVED, LISTENER_FIRED],
            );
            log_callees(
                e,
                &log,
                &[BASE_CONSTRUCT, STRING_ASSIGN, QUEUE_SET_CAPACITY],
            );
            e.register(QUEUE_CONSTRUCT, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            e.mem.set_u32(CONSTANT_RADIUS, 0x3f00_0000);
            e.mem.set_u32(CONSTANT_SPEED, 0x7f80_0001);
            e.mem.set_u32(CONSTANT_MASS, 0x4120_0000);
            let gun = e.mem.alloc(0x60);
            e.mem.set_u32(gun + MUZZLE_OFFSET + 8, 0xdead_beef);
            args![gun, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconvexpiecemeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_CALC_CONTENT_STATISTICS: u32 = 0x00d2_13e0;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn shape(e: &mut Engine, capacities: [u32; 3]) -> (u32, u32) {
        let stream = e.mem.alloc(0x40);
        for (index, offset) in [0x14, 0x20, 0x8].into_iter().enumerate() {
            let index = index as u32;
            e.mem.set_u32(stream + offset, 0x1000 * (index + 1));
            e.mem.set_u32(stream + offset + 4, index + 1);
            e.mem
                .set_u32(stream + offset + 8, capacities[index as usize]);
        }
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x18, stream);
        e.mem.set_u32(this + 0x1c, 0x9999);
        (this, stream)
    }
    #[test]
    fn calc_content_statistics() {
        Diff::new(entry!(
            0x00e4_9410,
            object_ops::hkpconvexpiecemeshshape::calc_content_statistics(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for (address, answer) in [
                (GET_ALLOCATED_SIZE, 0x777u32),
                (BASE_CALC_CONTENT_STATISTICS, 0),
                (0x0900_000c, 0),
                (0x0900_0014, 0),
            ] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret {
                        eax: answer,
                        ..Ret::default()
                    }
                });
            }
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0xc, 0x0900_000c);
            e.mem.set_u32(table + 0x14, 0x0900_0014);
            let collector = e.mem.alloc(0x20);
            e.mem.set_u32(collector, table);

            let (this, _) = shape(e, [10, 20, 0x4000_0030]);
            args![this, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmemorymeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{object_ops, HAVOK};
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    fn install_collector(e: &mut Engine) -> u32 {
        e.put_vtable(
            0x4400_0000,
            &[0, 0, 0, 0x4500_000c, 0x4500_0010, 0x4500_0014],
        );
        let collector = e.mem.alloc(0x14);
        e.mem.set_u32(collector, 0x4400_0000);
        e.register(GET_ALLOCATED_SIZE, |_, a| Ret {
            eax: a[1] + 1,
            ..Ret::default()
        });
        e.register(0x4500_000c, |_, _| Ret::default());
        e.register(0x4500_0014, |_, _| Ret::default());
        collector
    }
    fn shape(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x40);
        let sections = e.mem.alloc(0x40);
        for (i, (first, second)) in [(0x1000u32, 0x1001u32), (0, 0x1003)]
            .into_iter()
            .enumerate()
        {
            let section = sections + 0x20 * i as u32;
            e.mem.set_u32(section, first);
            e.mem.set_u32(section + 4, second);
            e.mem.set_u8(section + 8, 3);
            e.mem.set_u32(section + 0xc, 5 + i as u32);
            e.mem.set_u8(section + 0x10, 1);
            e.mem.set_u32(section + 0x14, 0x2000 + i as u32);
            e.mem.set_u32(section + 0x18, 0x3000 + i as u32);
            e.mem.set_u32(section + 0x1c, 0x4000 + i as u32);
        }
        e.mem.set_u32(this + 8, sections);
        e.mem.set_u32(this + 0xc, 2);
        e.mem.set_u32(this + 0x10, 4);
        let indices16 = e.mem.alloc(16);
        e.mem.set_u32(this + 0x14, indices16);
        e.mem.set_u32(this + 0x18, 6);
        e.mem.set_u32(this + 0x1c, 8);
        let indices32 = e.mem.alloc(32);
        e.mem.set_u32(this + 0x20, indices32);
        e.mem.set_u32(this + 0x24, 3);
        e.mem.set_u32(this + 0x28, 0x10);
        this
    }
    #[test]
    fn hk_memory_mesh_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00e4_a0c0,
            object_ops::hkmemorymeshshape::hk_memory_mesh_shape_calc_content_statistics(
                Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = shape(e);
            let collector = install_collector(e);

            args![this, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_116_plain_constructor_builds_the_empty_string {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const STRING_CONSTRUCTOR: u32 = 0x00cb_0a60;
    const STRING_CONSTRUCTOR_WITH_TEXT: u32 = 0x00cb_0a70;
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn plain_constructor_builds_the_empty_string() {
        Diff::new(entry!(0x00e4_af60, object_ops::support_116_plain_constructor_builds_the_empty_string::plain_constructor_builds_the_empty_string(Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let calls: Calls = Rc::new(RefCell::new(Vec::new()));
                for address in [STRING_CONSTRUCTOR, STRING_CONSTRUCTOR_WITH_TEXT] {
                    let log = Rc::clone(&calls);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let this = e.mem.alloc(0x20);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_116_router_thunk_returns_the_router {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RESERVE: u32 = 0x00c9_08c0;
    const STRING_ASSIGN: u32 = 0x00cb_0c30;
    const STRING_CONSTRUCTOR: u32 = 0x00cb_0a60;
    const STRING_COPY_CONSTRUCTOR: u32 = 0x00cb_0bd0;
    const STRING_DESTRUCTOR: u32 = 0x00cb_0c00;
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn source(e: &mut Engine, floats: &[u32]) -> u32 {
        let source = e.mem.alloc(0x20);
        let data = e.mem.alloc(8 * floats.len() as u32 + 8);
        for (index, bits) in floats.iter().enumerate() {
            e.mem.set_u32(data + 8 * index as u32, *bits);
        }
        e.mem.set_u32(source + 4, data);
        e.mem.set_u32(source + 8, floats.len() as u32);
        source
    }
    #[test]
    fn router_thunk_returns_the_router() {
        Diff::new(entry!(0x00e4_e3f0, object_ops::support_116_router_thunk_returns_the_router::router_thunk_returns_the_router() -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0010_0000);
                e.map(0x0126_0000, 0x0000_1000);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });
                e.mem.set_u32(0x0126_0010, 0x4444);
                let calls: Calls = Rc::new(RefCell::new(Vec::new()));
                for address in [
                    STRING_CONSTRUCTOR,
                    STRING_COPY_CONSTRUCTOR,
                    STRING_DESTRUCTOR,
                    STRING_ASSIGN,
                ] {
                    let log = Rc::clone(&calls);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let log = Rc::clone(&calls);
                e.register_double(RESERVE, move |e, a| {
                    log.borrow_mut().push((RESERVE, a.to_vec()));
                    let data = e.mem.alloc(8 * a[2] + 8);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let _ = calls;
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn constructor_builds_the_string_and_the_empty_array() {
        Diff::new(entry!(0x00e4_e400, object_ops::support_116_router_thunk_returns_the_router::constructor_builds_the_string_and_the_empty_array(Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0010_0000);
                e.map(0x0126_0000, 0x0000_1000);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });
                e.mem.set_u32(0x0126_0010, 0x4444);
                let calls: Calls = Rc::new(RefCell::new(Vec::new()));
                for address in [
                    STRING_CONSTRUCTOR,
                    STRING_COPY_CONSTRUCTOR,
                    STRING_DESTRUCTOR,
                    STRING_ASSIGN,
                ] {
                    let log = Rc::clone(&calls);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let log = Rc::clone(&calls);
                e.register_double(RESERVE, move |e, a| {
                    log.borrow_mut().push((RESERVE, a.to_vec()));
                    let data = e.mem.alloc(8 * a[2] + 8);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let this = e.mem.alloc(0x20);
                for word in 0..8u32 {
                    e.mem.set_u32(this + 4 * word, 0xffff_ffff);
                }
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copy_constructor_reserves_and_constructs_every_element() {
        Diff::new(entry!(0x00e4_e420, object_ops::support_116_router_thunk_returns_the_router::copy_constructor_reserves_and_constructs_every_element(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00c9_08c0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0010_0000);
                e.map(0x0126_0000, 0x0000_1000);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });
                e.mem.set_u32(0x0126_0010, 0x4444);
                let calls: Calls = Rc::new(RefCell::new(Vec::new()));
                for address in [
                    STRING_CONSTRUCTOR,
                    STRING_COPY_CONSTRUCTOR,
                    STRING_DESTRUCTOR,
                    STRING_ASSIGN,
                ] {
                    let log = Rc::clone(&calls);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let log = Rc::clone(&calls);
                e.register_double(RESERVE, move |e, a| {
                    log.borrow_mut().push((RESERVE, a.to_vec()));
                    let data = e.mem.alloc(8 * a[2] + 8);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let floats = [0x3f80_0000, 0x7f80_0001, 0x4000_0000];
                let other = source(e, &floats);
                let this = e.mem.alloc(0x20);
                args![this, other].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod signedquaternion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ACOS_LIMIT_FLOAT: u32 = 0x0101_2068;
    const ACOS_OF_MINUS_ONE_FLOAT: u32 = 0x0102_b3c8;
    const ANGLE_UNIT_DOUBLE: u32 = 0x0101_ff40;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    const FTOL: u32 = 0x00ec_62c0;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const NIBBLE_STEP_DOUBLE: u32 = 0x010e_c958;
    const NORMALIZE_QUATERNION: u32 = 0x0056_11c0;
    const POLAR_ANGLE_STEPS_DOUBLE: u32 = 0x010e_c938;
    const POLAR_RADIUS_STEPS_DOUBLE: u32 = 0x010e_c940;
    const SCALE_ROOT_ARGUMENT: u32 = 0x0101_1590;
    const STEPS_16383_DOUBLE: u32 = 0x010e_c950;
    const STEPS_2047_DOUBLE: u32 = 0x010e_c948;
    const STEPS_63_DOUBLE: u32 = 0x010e_c930;
    const THREE_FLOAT: u32 = 0x0101_7718;
    const X87_ACOS: u32 = 0x00ec_a1d0;
    const X87_COS: u32 = 0x00ec_9f70;
    const X87_SIN: u32 = 0x00ec_a0a0;
    const X87_SQRT: u32 = 0x00ec_6040;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }
    fn arg_f64(words: &[u32]) -> f64 {
        f64::from_bits(u64::from(words[0]) | u64::from(words[1]) << 32)
    }
    fn st0(value: f64) -> Ret {
        Ret {
            st0: value,
            ..Ret::default()
        }
    }
    #[test]
    fn unpack_16_scales_the_four_nibbles_and_normalizes() {
        Diff::new(entry!(
            0x00e5_2880,
            object_ops::signedquaternion::unpack_16_scales_the_four_nibbles_and_normalizes(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x0056_11c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_0000, 0x2_0000);
            e.map(0x010e_0000, 0x1_0000);
            e.map(0x0126_e000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
            e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
            e.mem
                .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
            e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
            e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
            e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
            e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
            e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
            e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
            e.register(FTOL, |_, a| Ret {
                eax: arg_f64(a).trunc() as i32 as u32,
                ..Ret::default()
            });
            e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
            e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
            e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
            e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
            e.register(ATAN2_APPROXIMATION, |_, a| {
                st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
            });
            e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

            let packed = alloc_ptr(e, 2);
            e.mem.write(packed.addr(), &[0x9a, 0x3c]);
            let out = alloc_ptr(e, 16);
            e.mem.set_f32(out.addr() + 12, 99.0);
            args![packed, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_116_found_attribute_copies_its_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ERROR_HANDLER: u32 = 0x0126_8360;
    const FIND_ATTRIBUTE: u32 = 0x00e5_c650;
    const OSTREAM_CONSTRUCTOR: u32 = 0x00cb_1600;
    const STREAM_DESTRUCTOR: u32 = 0x00cc_00e0;
    const STREAM_POINTER: u32 = 0x00cc_05a0;
    const STREAM_TEXT: u32 = 0x00cc_01c0;
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    #[test]
    fn found_attribute_copies_its_vector() {
        Diff::new(entry!(0x00e5_ca80, object_ops::support_116_found_attribute_copies_its_vector::found_attribute_copies_its_vector(Ptr, u32, u8, u32) -> u32))

            .goes_by_address(&[0x00e5_c650]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let calls: Calls = Rc::new(RefCell::new(Vec::new()));
                for address in [OSTREAM_CONSTRUCTOR, STREAM_DESTRUCTOR] {
                    let log = Rc::clone(&calls);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }

                for address in [STREAM_TEXT, STREAM_POINTER] {
                    let log = Rc::clone(&calls);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret {
                            eax: a[0] + 1,
                            ..Ret::default()
                        }
                    });
                }
                let log = Rc::clone(&calls);
                e.register_double(0x0ff0_000c, move |_, a| {
                    log.borrow_mut().push((0xc, a.to_vec()));
                    Ret::default()
                });
                e.put_vtable(0x0126_0300, &[0, 0, 0, 0x0ff0_000c]);
                e.mem.set_u32(0x0126_0400, 0x0126_0300);
                e.mem.set_u32(ERROR_HANDLER, 0x0126_0400);
                let object = e.mem.alloc(0x20);
                let value = e.mem.alloc(16);
                store_vec(e, value, [1.0, 2.0, f32::from_bits(0x7f80_0001), 4.0]);
                e.mem.set_u32(object + 8, value);
                e.register_double(FIND_ATTRIBUTE, move |_, _| Ret {
                    eax: object,
                    ..Ret::default()
                });
                let out = e.mem.alloc(16);
                args![0x1000u32, 0x2000u32, 1u8, out].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_115_stores_the_vtables_and_frees_with_the_size {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_ops;
    const MEMORY_ROUTER_00C85750: u32 = 0x00c8_5750;
    #[test]
    fn stores_the_vtables_and_frees_with_the_size() {
        Diff::new(entry!(0x00e6_0c30, object_ops::support_115_stores_the_vtables_and_frees_with_the_size::stores_the_vtables_and_frees_with_the_size(Ptr, u8) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let mut slots = [0u32; 4];
                slots[2] = 0x0f00_0008;
                e.put_vtable(0x0f00_1000, &slots);
                e.register(0x0f00_0008, |_, _| Ret::default());
                let allocator = e.mem.alloc(4);
                e.mem.set_u32(allocator, 0x0f00_1000);
                let router = e.mem.alloc(0x14);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER_00C85750, move |_, _| router.into_ret());

                let this = e.mem.alloc(0x20);
                e.mem.set_u16(this + 4, 0x30);
                args![this, 2u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
