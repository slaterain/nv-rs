//! Differential fixtures adapted from the corresponding engine-bs unit tests.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
mod zerooverheadheap_cases {
    use super::*;
    use engine_typed::bs_core::{zerooverheadheap, BS_CORE};
    const MEMORY_MANAGER_FREE: u32 = 0x00aa_42c0;
    const SPIN_LOCK_ENTER: u32 = 0x0040_fbf0;
    use zerooverheadheap::ZeroOverheadHeap;
    mod tests {
        use super::*;
        fn heap(e: &mut Engine, size: u32) -> Ptr<ZeroOverheadHeap> {
            let this: Ptr<ZeroOverheadHeap> = e.new_object();
            let block = e.mem.alloc(size);
            e.set(this, ZeroOverheadHeap::pHeap, block);
            e.set(this, ZeroOverheadHeap::iSize, size);
            e.set(this, ZeroOverheadHeap::pCurrentFree, block);
            this
        }

        #[test]
        fn zero_overhead_heap_destruct_matches() {
            Diff::new(entry!(
                0x00aa_74c0,
                zerooverheadheap::zero_overhead_heap_destruct(Ptr<ZeroOverheadHeap>)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let this = heap(e, 0x40);
                // The free runs with the ZeroOverheadHeap vtable in place.
                let _object = this.addr();
                e.register_double(MEMORY_MANAGER_FREE, move |_e, _| Ret::default());
                let _block = e.get(this, ZeroOverheadHeap::pHeap);

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn zero_overhead_heap_allocate_matches() {
            Diff::new(entry!(
                0x00aa_7530,
                zerooverheadheap::zero_overhead_heap_allocate(
                    Ptr<ZeroOverheadHeap>,
                    u32,
                    u32,
                ) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                // The acquire takes the lock once.
                e.register(SPIN_LOCK_ENTER, |e, a| {
                    e.mem.set_u32(a[0], 0x77);
                    let n = e.mem.u32(a[0] + 4) + 1;
                    e.mem.set_u32(a[0] + 4, n);
                    Ret::default()
                });
                let this = heap(e, 0x40);
                let _base = e.get(this, ZeroOverheadHeap::pHeap);

                args![this, 0x10u32, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa75e0_matches() {
            Diff::new(entry!(
                0x00aa_75e0,
                zerooverheadheap::fn_00aa75e0(Ptr<ZeroOverheadHeap>, u32, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let this = heap(e, 0x10);

                args![this, 1u32, 2u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn zero_overhead_heap_pointer_in_heap_matches() {
            Diff::new(entry!(
                0x00aa_75f0,
                zerooverheadheap::zero_overhead_heap_pointer_in_heap(
                    Ptr<ZeroOverheadHeap>,
                    u32,
                ) -> bool
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let this = heap(e, 0x40);
                let base = e.get(this, ZeroOverheadHeap::pHeap);
                args![this, base + 4].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod n082_tests {
        use super::*;
        fn heap(e: &mut Engine) -> Ptr<ZeroOverheadHeap> {
            let slots: Vec<u32> = (0..0x10).map(|i| 0x8000 + 4 * i).collect();
            e.put_vtable(0x7000, &slots);
            let heap = e.new_object::<ZeroOverheadHeap>();
            e.mem.set_u32(heap.addr(), 0x7000);
            heap
        }

        #[test]
        fn zero_overhead_heap_get_heap_stats_matches() {
            Diff::new(entry!(
                0x00aa_7630,
                zerooverheadheap::zero_overhead_heap_get_heap_stats(
                    Ptr<ZeroOverheadHeap>,
                    u32,
                    u32,
                )
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let this = heap(e);
                e.register(0x8004, |_, _| 0x1234u32.into_ret());
                e.set(this, ZeroOverheadHeap::iSize, 0x1000);
                e.set(this, ZeroOverheadHeap::pHeap, 0x5000);
                e.set(this, ZeroOverheadHeap::pCurrentFree, 0x5300);
                e.set(this, ZeroOverheadHeap::iAllocations, 6);
                let stats = e.mem.alloc(0x38);
                for i in 0..14 {
                    e.mem.set_u32(stats + 4 * i, 0xdead_beef);
                }
                args![this, stats, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa7700_matches() {
            Diff::new(entry!(
                0x00aa_7700,
                zerooverheadheap::fn_00aa7700(Ptr<ZeroOverheadHeap>, u32) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let this = heap(e);
                e.register(0x8008, |_e, a| (a[2] + 0x10).into_ret());
                let stream = e.mem.alloc(4);
                e.mem.set_u32(stream, 0x7000);

                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa7740_matches() {
            Diff::new(entry!(
                0x00aa_7740,
                zerooverheadheap::fn_00aa7740(Ptr<ZeroOverheadHeap>, u32, u32) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let this = heap(e);
                e.register(0x8008, |_e, a| (a[2] + 0x10).into_ret());
                let stream = e.mem.alloc(4);
                e.mem.set_u32(stream, 0x7000);

                args![this, stream, 9u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn zero_overhead_heap_size_matches() {
            Diff::new(entry!(
                0x00aa_7780,
                zerooverheadheap::zero_overhead_heap_size(Ptr<ZeroOverheadHeap>, u32, u32) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let this = heap(e);
                e.register(0x8024, |_, a| (a[1] & 0xff).into_ret());
                let block = e.mem.alloc(8) + 4;
                e.mem.set_u32(block - 4, 0x30);
                args![this, block, 7u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn zero_overhead_heap_total_size_matches() {
            Diff::new(entry!(
                0x00aa_77b0,
                zerooverheadheap::zero_overhead_heap_total_size(Ptr<ZeroOverheadHeap>, u32) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let this = heap(e);
                e.register(0x8024, |_, a| (a[1] & 0xff).into_ret());
                let block = e.mem.alloc(8) + 4;
                e.mem.set_u32(block - 4, 0x30);

                args![this, block].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod xcontrols_cases {
    use super::*;
    use engine_typed::bs_core::{xcontrols, BS_CORE};
    const KEYBOARD: u32 = 0x2c;
    const MOUSE: u32 = 0x30;
    const PAD_STATE: u32 = 0x011f_35a8;
    const XINPUT_GET_STATE: u32 = 0x009f_996e;
    const MEMCPY: u32 = 0x00ec_44d0;
    const MEMSET: u32 = 0x00ec_61c0;
    const AFTER_MOUSE: u32 = 0x00a2_32c0;
    const CLEAR_USER_ACTION: u32 = 0x00a2_5410;
    const CALLEE_00A24080: u32 = 0x00a2_4080;
    const PAD_WORD: u32 = PAD_STATE + 4;
    const PAD_LAST_WORD: u32 = PAD_LAST + 4;
    const PAD_LAST: u32 = 0x011f_35b8;
    mod tests {
        use super::*;
        fn device(e: &mut Engine, object: u32, table: u32, acquire: u32, log: &Log) {
            let mut slots = vec![0u32; 26];
            for (slot, code) in [
                (7usize, 0x00ab_0000u32),
                (9, 0x00ab_0004),
                (25, 0x00ab_0008),
            ] {
                slots[slot] = code + (table & 0xff00);
            }
            e.put_vtable(table, &slots);
            e.mem.set_u32(object, table);
            for (k, code) in slots.iter().enumerate().filter(|(_, c)| **c != 0) {
                let log = log.clone();
                let code = *code;
                e.register_double(code, move |_, a| {
                    log.borrow_mut().push((code, a.to_vec()));
                    engine_core::abi::RetVal::into_ret(if k == 7 { acquire } else { 0u32 })
                });
            }
        }
        type Log = std::rc::Rc<std::cell::RefCell<Vec<(u32, Vec<u32>)>>>;

        #[test]
        fn controls_poll_matches() {
            Diff::new(entry!(0x00a2_3010, xcontrols::controls_poll(Ptr)))
                .setup(|e, _| {
                    e.map(0x011f_3000, 0x1000);
                    e.map(0x0010_0000, 0x4000);
                    let log: Log = std::rc::Rc::default();
                    let this = 0x0010_0000u32;
                    // A keyboard that acquires, a mouse that doesn't (cleared), no joystick.
                    device(e, 0x0010_3000, 0x0300_0100, 0, &log);
                    device(e, 0x0010_3010, 0x0300_0200, 0x8007_000c, &log);
                    e.mem.set_u32(this + KEYBOARD, 0x0010_3000);
                    e.mem.set_u32(this + MOUSE, 0x0010_3010);
                    e.mem.set_u32(PAD_STATE, 0x55);
                    for (f, ret) in [
                        (XINPUT_GET_STATE, 0x48fu32),
                        (MEMCPY, 0),
                        (MEMSET, 0),
                        (AFTER_MOUSE, 0),
                    ] {
                        let log = log.clone();
                        e.register_double(f, move |_, a| {
                            log.borrow_mut().push((f, a.to_vec()));
                            engine_core::abi::RetVal::into_ret(ret)
                        });
                    }
                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn controls_clear_user_actions_matches() {
            Diff::new(entry!(
                0x00a2_53d0,
                xcontrols::controls_clear_user_actions(Ptr)
            ))
            .setup(|e, _| {
                e.register(CLEAR_USER_ACTION, |_, _| Ret::default());

                args![0x1000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod pad_word_tests {
        use super::*;

        #[test]
        fn fn_00a25560_matches() {
            Diff::new(entry!(0x00a2_5560, xcontrols::fn_00a25560(Ptr, u32)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.map(PAD_STATE, 0x20);
                    e.mem.set_u32(PAD_WORD, 0xffff_00f0);
                    e.mem.set_u32(PAD_LAST_WORD, 0xeeee_0f0f);
                    e.register(CALLEE_00A24080, |_, _a| 0xffff_00ffu32.into_ret());
                    args![0x100u32, 3u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod xgamerprofile_cases {
    use super::*;
    use engine_typed::bs_core::{xgamerprofile, BS_CORE};
    const FN_008256D0: u32 = 0x0082_56d0;
    mod tests {
        use super::*;

        #[test]
        fn xgamer_profile_instance_matches() {
            Diff::new(entry!(0x007d_6e70,xgamerprofile::xgamer_profile_instance(Ptr) -> u32))
                .family(&BS_CORE)
                .goes_by_address(&[0x0082_56d0])
                .setup(|e, _| {
                    // It answers in AL, so the answer has to be a flag.
                    e.register(FN_008256D0, |_, a| (a[0] == 0x1004).into_ret());

                    args![0x1000u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod bsblastnode_cases {
    use super::*;
    use engine_typed::scene::{bsblastnode, SCENE};
    const LOAD_BINARY_TARGET_00C45220: u32 = 0x00c4_5220;
    const LINK_OBJECT_TARGET_00C452A0: u32 = 0x00c4_52a0;
    const SAVE_BINARY_TARGET_00C452F0: u32 = 0x00c4_52f0;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const RANGE_NODE_CONSTRUCTOR: u32 = 0x00c4_50d0;
    const RANGE_NODE_COPY_MEMBERS: u32 = 0x00c4_51b0;
    const RANGE_NODE_GET_VIEWER_STRINGS: u32 = 0x00c4_54c0;
    const RANGE_NODE_REGISTER_STREAMABLES: u32 = 0x00c4_52c0;
    const RANGE_NODE_IS_EQUAL: u32 = 0x00c4_5380;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRINGS_ADD: u32 = 0x0096_a610;
    const BS_BLAST_NODE_RTTI: u32 = 0x0120_2e7c;
    mod tests {
        use super::*;

        #[test]
        fn fn_00c4ab40_matches() {
            Diff::new(entry!(0x00c4_ab40, bsblastnode::fn_00c4ab40(Ptr, Ptr)))
                .setup(|e, _| {
                    e.register(LOAD_BINARY_TARGET_00C45220, |_, _| Ret::default());

                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c4ab60_matches() {
            Diff::new(entry!(0x00c4_ab60, bsblastnode::fn_00c4ab60(Ptr, Ptr)))
                .setup(|e, _| {
                    e.register(LINK_OBJECT_TARGET_00C452A0, |_, _| Ret::default());

                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c4abb0_matches() {
            Diff::new(entry!(0x00c4_abb0, bsblastnode::fn_00c4abb0(Ptr, Ptr)))
                .setup(|e, _| {
                    e.register(SAVE_BINARY_TARGET_00C452F0, |_, _| Ret::default());

                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c4ac90_matches() {
            Diff::new(entry!(0x00c4_ac90,bsblastnode::fn_00c4ac90(Ptr) -> u32))
                .family(&SCENE)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c4ac00_matches() {
            Diff::new(entry!(0x00c4_ac00,bsblastnode::fn_00c4ac00() -> Ptr))
                .setup(|e, _| {
                    e.register(OPERATOR_NEW, |e, a| Ret {
                        eax: e.mem.alloc(a[0]),
                        ..Ret::default()
                    });
                    e.register(RANGE_NODE_CONSTRUCTOR, |_, _| Ret::default());
                    e.register(RANGE_NODE_COPY_MEMBERS, |_, _| Ret::default());
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_blast_node_create_clone_matches() {
            Diff::new(entry!(0x00c4_aa40,bsblastnode::bs_blast_node_create_clone(Ptr, Ptr) -> Ptr))
                .goes_by_address(&[0x00c4_aae0])
                .setup(|e, _| {
                    e.register(OPERATOR_NEW, |e, a| Ret {
                        eax: e.mem.alloc(a[0]),
                        ..Ret::default()
                    });
                    e.register(RANGE_NODE_CONSTRUCTOR, |_, _| Ret::default());
                    e.register(RANGE_NODE_COPY_MEMBERS, |_, _| Ret::default());
                    let _made = e.call(0x00c4ac00, &args![]).u32();

                    args![0x5000u32, 0x6000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c4aae0_matches() {
            Diff::new(entry!(0x00c4_aae0, bsblastnode::fn_00c4aae0(Ptr, Ptr, Ptr)))
                .setup(|e, _| {
                    e.register(RANGE_NODE_COPY_MEMBERS, |_, _| Ret::default());
                    args![1u32, 2u32, 3u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod n066_tests {
        use super::*;
        fn word(eax: u32) -> Ret {
            Ret {
                eax,
                ..Ret::default()
            }
        }

        #[test]
        fn bs_blast_node_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c4_ab00,
                bsblastnode::bs_blast_node_get_viewer_strings(Ptr, Ptr)
            ))
            .setup(|e, _| {
                e.map(BS_BLAST_NODE_RTTI, 4);
                e.set_global(BS_BLAST_NODE_RTTI, 0x0555_0000u32);
                e.register(RANGE_NODE_GET_VIEWER_STRINGS, |_, _| Ret::default());
                e.register(NI_GET_VIEWER_STRING, |_, _| word(0x7000_0001));
                e.register(STRINGS_ADD, |_e, _a| Ret::default());

                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c4ab80_matches() {
            Diff::new(entry!(0x00c4_ab80,bsblastnode::fn_00c4ab80(Ptr, Ptr) -> bool))
                .setup(|e, _| {
                    e.register(RANGE_NODE_REGISTER_STREAMABLES, |_, _| word(0x1234_5600));
                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c4abd0_matches() {
            Diff::new(entry!(0x00c4_abd0,bsblastnode::fn_00c4abd0(Ptr, Ptr) -> u8))
                .setup(|e, _| {
                    e.register(RANGE_NODE_IS_EQUAL, |_, a| word(a[1] & 0xff));

                    args![0x1000u32, 0x2001u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod bsbound_cases {
    use super::*;
    use engine_typed::scene::{bsbound, SCENE};
    const LINK_OBJECT_TARGET_00A7B3B0: u32 = 0x00a7_b3b0;
    const EXTRA_DATA_LOAD_BINARY: u32 = 0x00a7_b4a0;
    const THREE_FLOATS_LOAD_BINARY: u32 = 0x00a5_9be0;
    const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
    const BS_BOUND_RTTI: u32 = 0x0120_31e8;
    const BS_BOUND_NAME: u32 = 0x0120_31e4;
    const ALLOCATE: u32 = 0x00aa_3e40;
    const DEALLOCATE: u32 = 0x00aa_4060;
    const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
    const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const EXTRA_DATA_REGISTER_STREAMABLES: u32 = 0x00a7_b290;
    const EXTRA_DATA_SAVE_BINARY: u32 = 0x00a7_b2c0;
    const EXTRA_DATA_IS_EQUAL: u32 = 0x00a7_b3d0;
    const EXTRA_DATA_GET_VIEWER_STRINGS: u32 = 0x00a7_b580;
    const THREE_FLOATS_SAVE_BINARY: u32 = 0x00a6_9780;
    const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRINGS_ADD: u32 = 0x0096_a610;
    mod tests {
        use super::*;

        #[test]
        fn fn_00c54e70_matches() {
            Diff::new(entry!(0x00c5_4e70, bsbound::fn_00c54e70(Ptr, Ptr)))
                .family(&SCENE)
                .setup(|e, _| {
                    e.register(LINK_OBJECT_TARGET_00A7B3B0, |_, _| Ret::default());

                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c55320_matches() {
            Diff::new(entry!(0x00c5_5320,bsbound::fn_00c55320(Ptr) -> u32))
                .family(&SCENE)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod b004_tests {
        use super::*;

        #[test]
        fn bs_bound_load_binary_matches() {
            Diff::new(entry!(0x00c5_4e30, bsbound::bs_bound_load_binary(Ptr, Ptr)))
                .family(&SCENE)
                .setup(|e, _| {
                    e.register(EXTRA_DATA_LOAD_BINARY, |_, _| Ret::default());
                    e.register(THREE_FLOATS_LOAD_BINARY, |_, _| Ret::default());

                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c55170_matches() {
            Diff::new(entry!(0x00c5_5170,bsbound::fn_00c55170(Ptr) -> u32))
                .setup(|e, _| {
                    e.map(BS_BOUND_NAME, 4);
                    e.mem.set_u32(BS_BOUND_NAME, 0x4321);
                    // A derived RTTI record whose parent is BSBound's, and an unrelated one.
                    let derived = e.mem.alloc(8);
                    e.mem.set_u32(derived + 4, BS_BOUND_RTTI);
                    let other = e.mem.alloc(8);
                    let data = e.mem.alloc(4);
                    let vtable = e.mem.alloc(0x10);
                    e.mem.set_u32(vtable + 8, 0x00aa_0008);
                    e.mem.set_u32(data, vtable);
                    for (rtti, found) in [(derived, true), (BS_BOUND_RTTI, true), (other, false)] {
                        e.register_double(0x00aa_0008, move |_, _| rtti.into_ret());
                        e.register_double(GET_EXTRA_DATA, move |_, _a| data.into_ret());
                        let _want = if found { data } else { 0 };
                    }
                    e.register(GET_EXTRA_DATA, |_, _| 0u32.into_ret());
                    args![0x900u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c55200_matches() {
            Diff::new(entry!(0x00c5_5200, bsbound::fn_00c55200()))
                .family(&SCENE)
                .setup(|e, _| {
                    e.map(BS_BOUND_NAME, 4);
                    e.map(FIXED_STRING_EMPTY, 4);
                    e.mem.set_u32(FIXED_STRING_EMPTY, 0x4444);
                    let block = e.mem.alloc(4);
                    e.register_double(ALLOCATE, move |_, _| block.into_ret());
                    e.register(FIXED_STRING_CREATE, |_, _| 0x8008u32.into_ret());
                    e.register(INTERLOCKED_DECREMENT, |_, _| Ret::default());
                    e.register(DEALLOCATE, |_, _| Ret::default());

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c552a0_matches() {
            Diff::new(entry!(0x00c5_52a0, bsbound::fn_00c552a0()))
                .family(&SCENE)
                .setup(|e, _| {
                    e.map(BS_BOUND_NAME, 4);
                    e.map(FIXED_STRING_EMPTY, 4);
                    e.mem.set_u32(FIXED_STRING_EMPTY, 0x4444);
                    let block = e.mem.alloc(4);
                    e.register_double(ALLOCATE, move |_, _| block.into_ret());
                    e.register(FIXED_STRING_CREATE, |_, _| 0x8008u32.into_ret());
                    e.register(INTERLOCKED_DECREMENT, |_, _| Ret::default());
                    e.register(DEALLOCATE, |_, _| Ret::default());

                    e.call(0x00c5_5200, &args![]);

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod n066_tests {
        use super::*;
        use std::cell::RefCell;
        use std::rc::Rc;
        fn word(eax: u32) -> Ret {
            Ret {
                eax,
                ..Ret::default()
            }
        }

        #[test]
        fn bs_bound_register_streamables_matches() {
            Diff::new(entry!(0x00c5_4e90,bsbound::bs_bound_register_streamables(Ptr, Ptr) -> u32))
                .family(&SCENE)
                .setup(|e, _| {
                    e.register(EXTRA_DATA_REGISTER_STREAMABLES, |_, _| word(0x1234_5601));
                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_bound_save_binary_matches() {
            Diff::new(entry!(0x00c5_4ec0, bsbound::bs_bound_save_binary(Ptr, Ptr)))
                .family(&SCENE)
                .setup(|e, _| {
                    e.register(EXTRA_DATA_SAVE_BINARY, |_, _| Ret::default());
                    e.register(THREE_FLOATS_SAVE_BINARY, |_, _| Ret::default());

                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_bound_is_equal_matches() {
            Diff::new(entry!(0x00c5_4f00,bsbound::bs_bound_is_equal(Ptr, Ptr) -> u8))
                .family(&SCENE)
                .setup(|e, _| {
                    e.register(EXTRA_DATA_IS_EQUAL, |_, _| word(1));
                    let this = e.mem.alloc(0x24);
                    let other = e.mem.alloc(0x24);
                    for (i, v) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0].iter().enumerate() {
                        e.mem.set_f32(this + 0xc + 4 * i as u32, *v);
                        e.mem.set_f32(other + 0xc + 4 * i as u32, *v);
                    }
                    args![this, other].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_bound_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c5_50f0,
                bsbound::bs_bound_get_viewer_strings(Ptr, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.map(BS_BOUND_RTTI, 4);
                e.set_global(BS_BOUND_RTTI, 0x0555_0000u32);
                e.register(EXTRA_DATA_GET_VIEWER_STRINGS, |_, _| Ret::default());
                e.register(NI_GET_VIEWER_STRING, |_, _| word(0x7000_0001));
                e.register(POINT_GET_VIEWER_STRING, |_, a| word(a[1]));
                let added = Rc::new(RefCell::new(vec![]));
                let seen = added.clone();
                e.register_double(STRINGS_ADD, move |e, a| {
                    seen.borrow_mut().push((a[0], e.mem.u32(a[1])));
                    Ret::default()
                });

                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bscompoundfrustum_cases {
    use super::*;
    use engine_typed::culling::bscompoundfrustum;
    pub(crate) const OP_END_PASS: i32 = 2;
    pub(crate) const OP_END_FAIL: i32 = 3;
    pub(crate) const OP_PORTAL: i32 = 7;
    pub(crate) const PLANES_ARRAY_VTABLE: u32 = 0x010c_1e88;
    pub(crate) const OPS_ARRAY_VTABLE: u32 = 0x010c_1e9c;
    pub(crate) const ARRAY_CLEAR: u32 = 0x00c4_a9c0;
    const NI_PLANE_CONSTRUCT: u32 = 0x00a6_9940;
    const NI_PLANE_FROM_POINTS: u32 = 0x00a6_99d0;
    const NI_FRUSTUM_PLANES_CONSTRUCT: u32 = 0x0045_c620;
    const NI_FRUSTUM_PLANES_SET: u32 = 0x00a7_4e10;
    const NI_BOUND_WHICH_SIDE: u32 = 0x004b_6100;
    const NI_POINT3_DOT: u32 = 0x004b_6190;
    const PLANE_SIDE_OF_POINT: u32 = 0x0049_da80;
    const FABS: u32 = 0x00ec_6cde;
    const MEMORY_REALLOCATE: u32 = 0x00aa_4150;
    const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
    const SCRAP_HEAP_ALLOCATE: u32 = 0x00aa_54a0;
    const SCRAP_HEAP_DEALLOCATE: u32 = 0x00aa_5610;
    const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
    const OCCLUSION_GET_FRUSTUM_PLANES: u32 = 0x00c3_3870;
    const OCCLUSION_GET_VERTICES: u32 = 0x00c3_5c10;
    const OCCLUSION_GET_JOINED_PLANE_TYPE: u32 = 0x00c3_5980;
    const OCCLUSION_WITHIN_FRUSTUM: u32 = 0x00c3_3cf0;
    const OCCLUSION_TEST_AGAINST_VIEW: u32 = 0x00c3_44c0;
    const OCCLUSION_TEST_PLANES: u32 = 0x00c3_47d0;
    const MOVE_FUNCTION_OPS: u32 = 0x006d_c6e0;
    const DEBUG_MESSAGE: u32 = 0x005b_5e40;
    const DEBUG_BREAK: u32 = 0x00fd_f0c8;
    const VIEW_POSITION_GLOBAL: u32 = 0x011f_426c;
    const DISTANCE_TOLERANCE: u32 = 0x0102_0998;
    type Frustum = Ptr<BSCompoundFrustum>;
    use bscompoundfrustum::BSCompoundFrustum;
    use engine_core::types::BSSimpleArray;
    mod tests {
        use super::*;
        fn engine(e: &mut Engine) {
            for page in [
                0x0101_2000,
                0x0102_0000,
                0x010a_2000,
                0x010c_1000,
                0x011f_4000,
            ] {
                e.map(page, 0x1000);
            }
            e.set_global(SCRAP_ALIGNMENT, 4u32);
            e.set_global(DISTANCE_TOLERANCE, 5.0f64);
            e.put_vtable(
                PLANES_ARRAY_VTABLE,
                &[0x00c4_a960, 0x00c4_a860, 0x00c4_a890, 0x00c4_a8b0],
            );
            e.put_vtable(
                OPS_ARRAY_VTABLE,
                &[0x00c4_a990, 0x00c4_a900, 0x00c4_a890, 0x00c4_a930],
            );
            // The array's free slot (`00c4a890`): gives the block back.
            e.register(0x00c4_a890, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            // Reallocation `(manager, block, size)`: a new block with the old
            // contents.
            e.register(MEMORY_REALLOCATE, |e, a| {
                let new = e.mem.alloc(a[2]);
                let kept = e.mem.block_size(a[1]).unwrap_or(0).min(a[2]);
                let bytes = e.mem.bytes(a[1], kept);
                e.mem.write(new, &bytes);
                e.mem.free(a[1]);
                Ret {
                    eax: new,
                    ..Ret::default()
                }
            });
            // `Clear(free)`: the real one's effect.
            e.register(ARRAY_CLEAR, |e, a| {
                let array = Ptr::<BSSimpleArray>::new(a[0]);
                let buffer = e.get(array, BSSimpleArray::pBuffer);
                if buffer != 0 {
                    if a[1] as u8 != 0 {
                        e.mem.free(buffer);
                        e.set(array, BSSimpleArray::pBuffer, 0);
                        e.set(array, BSSimpleArray::iReservedSize, 0);
                    }
                    e.set(array, BSSimpleArray::iSize, 0);
                }
                Ret::default()
            });
            e.register(NI_PLANE_CONSTRUCT, noop);
            e.register(NI_FRUSTUM_PLANES_CONSTRUCT, noop);
            e.register(NI_FRUSTUM_PLANES_SET, noop);
            e.register(DEBUG_MESSAGE, noop);
            e.register(DEBUG_BREAK, noop);
            // `NiPlane(v0, v1, v2)`: normal = v0, constant = v1.x; returns this.
            e.register(NI_PLANE_FROM_POINTS, |e, a| {
                for word in 0..3 {
                    let value = e.mem.u32(a[1] + word * 4);
                    e.mem.set_u32(a[0] + word * 4, value);
                }
                let constant = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 12, constant);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            // `NiBound::WhichSide(plane)`: the plane's normal x as an integer.
            e.register(NI_BOUND_WHICH_SIDE, |e, a| Ret {
                eax: e.mem.f32(a[1]) as i32 as u32,
                ..Ret::default()
            });
            // The signed side of a point: the plane's normal x as an integer.
            e.register(PLANE_SIDE_OF_POINT, |e, a| Ret {
                eax: e.mem.f32(a[0]) as i32 as u32,
                ..Ret::default()
            });
            // `NiPoint3::Dot`: the normal x of the plane.
            e.register(NI_POINT3_DOT, |e, a| Ret {
                st0: e.mem.f32(a[0]) as f64,
                ..Ret::default()
            });
            e.register(FABS, |_, a| Ret {
                st0: f64::from_bits(a[0] as u64 | (a[1] as u64) << 32).abs(),
                ..Ret::default()
            });
            // Occlusion planes: `GetFrustumPlanes` stamps the plane's address in
            // the set's first word and activates all six planes.
            e.register(OCCLUSION_GET_FRUSTUM_PLANES, |e, a| {
                e.mem.set_u32(a[4], a[0]);
                e.mem.set_u32(a[4] + 0x60, 0x3f);
                Ret::default()
            });
            // `GetVertices`: v0.x and v1.x come from the fake plane object.
            e.register(OCCLUSION_GET_VERTICES, |e, a| {
                let first = e.mem.u32(a[0] + 0x104);
                let second = e.mem.u32(a[0] + 0x108);
                e.mem.set_u32(a[1], first);
                e.mem.set_u32(a[1] + 12, second);
                Ret::default()
            });
            e.register(OCCLUSION_GET_JOINED_PLANE_TYPE, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x100),
                ..Ret::default()
            });
            // The scrap heap: a handle, blocks with slack for the originals'
            // out-of-range group indexes, and the free.
            e.register(GET_THREAD_SCRAP_HEAP, |_, _| Ret {
                eax: FAKE_SCRAP_HEAP,
                ..Ret::default()
            });
            e.register(SCRAP_HEAP_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1] + 64),
                ..Ret::default()
            });
            e.register(SCRAP_HEAP_DEALLOCATE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            // `006dc6e0(this, dst, src, count)`: 12-byte elements.
            e.register(MOVE_FUNCTION_OPS, |e, a| {
                let bytes = e.mem.bytes(a[2], a[3] * 12);
                e.mem.write(a[1], &bytes);
                Ret::default()
            });
        }
        fn returns_true(_: &mut Engine, _: &[u32]) -> Ret {
            Ret {
                eax: 1,
                ..Ret::default()
            }
        }
        fn ops_array(f: Frustum) -> Ptr<BSSimpleArray> {
            f.at(BSCompoundFrustum::kFunctionOperators)
        }
        fn planes_array(f: Frustum) -> Ptr<BSSimpleArray> {
            f.at(BSCompoundFrustum::kPlanes)
        }
        fn op_address(e: &Engine, f: Frustum, i: i32) -> u32 {
            e.get(ops_array(f), BSSimpleArray::pBuffer) + 12 * i as u32
        }
        fn plane_address(e: &Engine, f: Frustum, i: i32) -> u32 {
            e.get(planes_array(f), BSSimpleArray::pBuffer) + 100 * i as u32
        }
        fn bs_simple_array_function_op_set_size(
            e: &mut Engine,
            a: Ptr<BSSimpleArray>,
            n: u32,
            shrink: bool,
        ) {
            e.call(0x00c4_a1e0, &args![a, n, shrink]);
        }
        fn bs_simple_array_ni_frustum_planes_set_size(
            e: &mut Engine,
            a: Ptr<BSSimpleArray>,
            n: u32,
            shrink: bool,
        ) {
            e.call(0x00c4_a070, &args![a, n, shrink]);
        }
        #[test]
        fn portal_cases() {
            use engine_core::typed::diff::Input;
            Diff::new(entry!(
                0x00c4_7b50,
                bscompoundfrustum::fn_00c47b50(Ptr<BSCompoundFrustum>, Ptr, u32)
            ))
            .goes_by_address(&[NI_POINT3_DOT])
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                engine(e);
                let f = new_frustum(e);
                let plane = occlusion_plane(e, 0, if c.word(0) == 1 { 20.0 } else { 12.0 }, 10.0);
                vec![f.addr(), plane, 0xdead]
            })
            .run()
            .assert_same();
            Diff::new(entry!(
                0x00c4_8db0,
                bscompoundfrustum::bs_compound_frustum_build_for_portal(
                    Ptr<BSCompoundFrustum>,
                    Ptr<BSCompoundFrustum>,
                    Ptr,
                )
            ))
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                engine(e);
                let f = new_frustum(e);
                let src = new_frustum(e);
                load_ops(
                    e,
                    src,
                    &[
                        [5, 0, 0],
                        [8, 0, 0],
                        [1, 0, 0],
                        [4, 0, 0],
                        [6, 0, 0],
                        [6, 0, 0],
                    ],
                );
                load_planes(e, src, 2);
                set_plane_mask(e, src, 1, 0x3f);
                let inside = c.word(0);
                e.register_double(0x00c3_4350, move |_, _| inside.into_ret());
                vec![f.addr(), src.addr(), e.mem.alloc(0x110)]
            })
            .run()
            .assert_same();
        }
        #[test]
        fn release_arrays() {
            use engine_core::typed::diff::{Case, Input};
            let setup = |e: &mut Engine, c: &Case| {
                engine(e);
                e.register(0x00aa_4060, |_, _| Ret::default());
                vec![e.new_object::<BSSimpleArray>().addr(), c.word(0)]
            };
            Diff::new(entry!(0x00c4_a960,bscompoundfrustum::bs_simple_array_ni_frustum_planes_scalar_deleting_destructor(Ptr<BSSimpleArray>,u32)->u32)).inputs(&[Input::Flag]).setup(setup).run().assert_same();
            Diff::new(entry!(
                0x00c4_a990,
                bscompoundfrustum::bs_simple_array_function_op_scalar_deleting_destructor(
                    Ptr<BSSimpleArray>,
                    u32,
                )
                    -> u32
            ))
            .inputs(&[Input::Flag])
            .setup(setup)
            .run()
            .assert_same();
        }
        fn new_frustum(e: &mut Engine) -> Frustum {
            let frustum = e.new_object::<BSCompoundFrustum>();
            e.call(0x00c4_7660, &args![frustum]);
            frustum
        }
        fn load_ops(e: &mut Engine, frustum: Frustum, ops: &[[i32; 3]]) {
            let count = ops.len() as u32;
            if count + 4 > e.get(ops_array(frustum), BSSimpleArray::iReservedSize) {
                bs_simple_array_function_op_set_size(e, ops_array(frustum), count + 4, true);
            }
            for (index, op) in ops.iter().enumerate() {
                let at = op_address(e, frustum, index as i32);
                for (word, value) in op.iter().enumerate() {
                    e.mem.set_i32(at + word as u32 * 4, *value);
                }
            }
            e.set(frustum, BSCompoundFrustum::iFreeOp, ops.len() as i32);
        }
        fn set_plane_mask(e: &mut Engine, frustum: Frustum, index: i32, mask: u32) {
            let at = plane_address(e, frustum, index) + 0x60;
            e.mem.set_u32(at, mask);
        }
        fn occlusion_plane(e: &mut Engine, kind: u32, a: f32, b: f32) -> u32 {
            let plane = e.mem.alloc(0x110);
            e.mem.set_u32(plane + 0x100, kind);
            e.mem.set_f32(plane + 0x104, a);
            e.mem.set_f32(plane + 0x108, b);
            plane
        }
        fn single_test_program(e: &mut Engine, frustum: Frustum, op: i32) {
            load_ops(
                e,
                frustum,
                &[
                    [op, 2, 3],
                    [0, 0, 0],
                    [OP_END_PASS, 0, 0],
                    [OP_END_FAIL, 0, 0],
                ],
            );
            e.set(frustum, BSCompoundFrustum::iFirstOp, 0);
            load_planes(e, frustum, 1);
        }
        fn tester_object(e: &mut Engine) -> u32 {
            let vtable = 0x0070_0000;
            e.map(vtable, 0x1000);
            e.mem.set_u32(vtable + 0x9c, 0x0070_0100);
            e.mem.set_u32(vtable + 0xa0, 0x0070_0104);
            e.register(0x0070_0100, |e, a| Ret {
                eax: (e.mem.u32(a[1] + 0x60) != 0) as u32,
                ..Ret::default()
            });
            e.register(0x0070_0104, |e, a| Ret {
                eax: e.mem.u32(a[1] + 0x60) & 1,
                ..Ret::default()
            });
            let tester = e.mem.alloc(8);
            e.mem.set_u32(tester, vtable);
            let target = e.mem.alloc(0x20);
            e.mem.set_u32(target + 0xc, tester);
            target
        }
        const FAKE_SCRAP_HEAP: u32 = 0x00ab_0000;

        fn noop(_: &mut Engine, _: &[u32]) -> Ret {
            Ret::default()
        }
        fn load_planes(e: &mut Engine, frustum: Frustum, count: i32) {
            if count as u32 + 4 > e.get(planes_array(frustum), BSSimpleArray::iReservedSize) {
                bs_simple_array_ni_frustum_planes_set_size(
                    e,
                    planes_array(frustum),
                    count as u32 + 4,
                    true,
                );
            }
            e.set(frustum, BSCompoundFrustum::iFreePlane, count);
        }

        #[test]
        fn bs_compound_frustum_add_occlusion_plane_matches() {
            Diff::new(entry!(
                0x00c4_7d20,
                bscompoundfrustum::bs_compound_frustum_add_occlusion_plane(
                    Ptr<BSCompoundFrustum>,
                    Ptr,
                )
            ))
            .setup(|e, _| {
                engine(e);
                let frustum = new_frustum(e);
                let plane = occlusion_plane(e, 0, 1.0, 0.0);

                args![frustum, plane].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c493a0_matches() {
            Diff::new(entry!(
                0x00c4_93a0,
                bscompoundfrustum::fn_00c493a0(Ptr<BSCompoundFrustum>, Ptr) -> bool
            ))
            .setup(|e, _| {
                engine(e);
                let frustum = new_frustum(e);
                let target = tester_object(e);
                single_test_program(e, frustum, OP_PORTAL);
                set_plane_mask(e, frustum, 0, 0x2);
                // The view frustum has planes active (0x3f): slot 0x9c passes;
                args![frustum, target].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c49560_matches() {
            Diff::new(entry!(
                0x00c4_9560,
                bscompoundfrustum::fn_00c49560(Ptr<BSCompoundFrustum>, Ptr) -> bool
            ))
            .setup(|e, _| {
                engine(e);
                let frustum = new_frustum(e);
                e.register(OCCLUSION_TEST_AGAINST_VIEW, returns_true);
                e.register(OCCLUSION_WITHIN_FRUSTUM, |e, a| Ret {
                    eax: (e.mem.u32(a[1] + 0x60) != 0) as u32,
                    ..Ret::default()
                });
                e.register(OCCLUSION_TEST_PLANES, |e, a| Ret {
                    eax: e.mem.u32(a[1] + 0x60) & 1,
                    ..Ret::default()
                });
                e.set_global(VIEW_POSITION_GLOBAL, 1.0f32);
                e.set_global(VIEW_POSITION_GLOBAL + 4, 2.0f32);
                e.set_global(VIEW_POSITION_GLOBAL + 8, 3.0f32);
                let plane = e.mem.alloc(0x110);
                single_test_program(e, frustum, OP_PORTAL);
                set_plane_mask(e, frustum, 0, 0x2);

                args![frustum, plane].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_compound_frustum_prethread_op_list_matches() {
            Diff::new(entry!(
                0x00c4_9850,
                bscompoundfrustum::bs_compound_frustum_prethread_op_list(Ptr<BSCompoundFrustum>)
            ))
            .setup(|e, _| {
                engine(e);
                let frustum = new_frustum(e);
                load_ops(e, frustum, &[[8, 0, 0], [0, 0, 0]]);

                args![frustum].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bscullingprocess_cases {
    use super::*;
    use bscullingprocess::BSCullingProcess;
    use engine_typed::culling::{bscullingprocess, CULLING};
    mod tests {
        use super::*;

        #[test]
        fn fn_00c4f270_matches() {
            Diff::new(entry!(
                0x00c4_f270,
                bscullingprocess::fn_00c4f270(Ptr<BSCullingProcess>, u32)
            ))
            .family(&CULLING)
            .setup(|e, _| {
                let this: Ptr<BSCullingProcess> = e.new_object();
                e.set(this, BSCullingProcess::kCullMode, 4);
                args![this, 1u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c4f2d0_matches() {
            Diff::new(entry!(
                0x00c4_f2d0,
                bscullingprocess::fn_00c4f2d0(Ptr<BSCullingProcess>)
            ))
            .family(&CULLING)
            .setup(|e, _| {
                let this: Ptr<BSCullingProcess> = e.new_object();
                e.set(this, BSCullingProcess::kCullMode, 4);
                e.call(0x00c4_f270, &args![this, 1u32]);
                e.call(0x00c4_f270, &args![this, 2u32]);

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsdamagestage1_cases {
    use super::*;
    use engine_typed::scene::{bsdamagestage1, SCENE};
    const LOAD_BINARY_TARGET_00C45220: u32 = 0x00c4_5220;
    const LINK_OBJECT_TARGET_00C452A0: u32 = 0x00c4_52a0;
    const SAVE_BINARY_TARGET_00C452F0: u32 = 0x00c4_52f0;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const RANGE_NODE_CONSTRUCTOR: u32 = 0x00c4_50d0;
    const RANGE_NODE_COPY_MEMBERS: u32 = 0x00c4_51b0;
    const NI_NODE_UPDATE_DOWNWARD_PASS: u32 = 0x00a5_dd70;
    const NI_NODE_UPDATE_SELECTED_DOWNWARD_PASS: u32 = 0x00a5_ded0;
    const RANGE_NODE_GET_VIEWER_STRINGS: u32 = 0x00c4_54c0;
    const RANGE_NODE_REGISTER_STREAMABLES: u32 = 0x00c4_52c0;
    const RANGE_NODE_IS_EQUAL: u32 = 0x00c4_5380;
    const NI_NODE_UPDATE_RIGID_DOWNWARD_PASS: u32 = 0x00a5_e1f0;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRINGS_ADD: u32 = 0x0096_a610;
    const BS_DAMAGE_STAGE_RTTI: u32 = 0x0120_2e8c;
    mod tests {
        use super::*;

        #[test]
        fn fn_00c4b000_matches() {
            Diff::new(entry!(0x00c4_b000, bsdamagestage1::fn_00c4b000(Ptr, Ptr)))
                .setup(|e, _| {
                    e.register(LOAD_BINARY_TARGET_00C45220, |_, _| Ret::default());

                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c4b020_matches() {
            Diff::new(entry!(0x00c4_b020, bsdamagestage1::fn_00c4b020(Ptr, Ptr)))
                .setup(|e, _| {
                    e.register(LINK_OBJECT_TARGET_00C452A0, |_, _| Ret::default());

                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c4b070_matches() {
            Diff::new(entry!(0x00c4_b070, bsdamagestage1::fn_00c4b070(Ptr, Ptr)))
                .setup(|e, _| {
                    e.register(SAVE_BINARY_TARGET_00C452F0, |_, _| Ret::default());

                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c4b210_matches() {
            Diff::new(entry!(0x00c4_b210,bsdamagestage1::fn_00c4b210(Ptr) -> u32))
                .family(&SCENE)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c4b0c0_matches() {
            Diff::new(entry!(0x00c4_b0c0,bsdamagestage1::fn_00c4b0c0() -> Ptr))
                .setup(|e, _| {
                    e.register(OPERATOR_NEW, |e, a| Ret {
                        eax: e.mem.alloc(a[0]),
                        ..Ret::default()
                    });
                    e.register(RANGE_NODE_CONSTRUCTOR, |_, _| Ret::default());
                    e.register(RANGE_NODE_COPY_MEMBERS, |_, _| Ret::default());
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_damage_stage_create_clone_matches() {
            Diff::new(
                entry!(0x00c4_af00,bsdamagestage1::bs_damage_stage_create_clone(Ptr, Ptr) -> Ptr),
            )
            .goes_by_address(&[0x00c4_afa0])
            .setup(|e, _| {
                e.register(OPERATOR_NEW, |e, a| Ret {
                    eax: e.mem.alloc(a[0]),
                    ..Ret::default()
                });
                e.register(RANGE_NODE_CONSTRUCTOR, |_, _| Ret::default());
                e.register(RANGE_NODE_COPY_MEMBERS, |_, _| Ret::default());
                let _made = e.call(0x00c4b0c0, &args![]).u32();

                args![0x5000u32, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c4afa0_matches() {
            Diff::new(entry!(
                0x00c4_afa0,
                bsdamagestage1::fn_00c4afa0(Ptr, Ptr, Ptr)
            ))
            .setup(|e, _| {
                e.register(RANGE_NODE_COPY_MEMBERS, |_, _| Ret::default());
                args![1u32, 2u32, 3u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_damage_stage_update_downward_pass_matches() {
            Diff::new(entry!(
                0x00c4_b150,
                bsdamagestage1::bs_damage_stage_update_downward_pass(Ptr, u32, u32)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.register(NI_NODE_UPDATE_DOWNWARD_PASS, |_, _| Ret::default());
                e.register(NI_NODE_UPDATE_SELECTED_DOWNWARD_PASS, |_, _| Ret::default());
                let this = e.mem.alloc(0xb0);
                args![this, 7u32, 8u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_damage_stage_update_selected_downward_pass_matches() {
            Diff::new(entry!(
                0x00c4_b190,
                bsdamagestage1::bs_damage_stage_update_selected_downward_pass(Ptr, u32, u32)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.register(NI_NODE_UPDATE_DOWNWARD_PASS, |_, _| Ret::default());
                e.register(NI_NODE_UPDATE_SELECTED_DOWNWARD_PASS, |_, _| Ret::default());
                let this = e.mem.alloc(0xb0);
                e.call(0x00c4b150, &args![this, 7u32, 8u32]);
                args![this, 7u32, 8u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod n066_tests {
        use super::*;
        fn word(eax: u32) -> Ret {
            Ret {
                eax,
                ..Ret::default()
            }
        }

        #[test]
        fn bs_damage_stage_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c4_afc0,
                bsdamagestage1::bs_damage_stage_get_viewer_strings(Ptr, Ptr)
            ))
            .setup(|e, _| {
                e.map(BS_DAMAGE_STAGE_RTTI, 4);
                e.set_global(BS_DAMAGE_STAGE_RTTI, 0x0555_0000u32);
                e.register(RANGE_NODE_GET_VIEWER_STRINGS, |_, _| Ret::default());
                e.register(NI_GET_VIEWER_STRING, |_, _| word(0x7000_0001));
                e.register(STRINGS_ADD, |_e, _a| Ret::default());

                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c4b040_matches() {
            Diff::new(entry!(0x00c4_b040,bsdamagestage1::fn_00c4b040(Ptr, Ptr) -> bool))
                .setup(|e, _| {
                    e.register(RANGE_NODE_REGISTER_STREAMABLES, |_, _| word(0x1234_5600));
                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c4b090_matches() {
            Diff::new(entry!(0x00c4_b090,bsdamagestage1::fn_00c4b090(Ptr, Ptr) -> u8))
                .setup(|e, _| {
                    e.register(RANGE_NODE_IS_EQUAL, |_, a| word(a[1] & 0xff));

                    args![0x1000u32, 0x2001u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_damage_stage_update_rigid_downward_pass_matches() {
            Diff::new(entry!(
                0x00c4_b1d0,
                bsdamagestage1::bs_damage_stage_update_rigid_downward_pass(Ptr, u32, u32)
            ))
            .setup(|e, _| {
                e.register(NI_NODE_UPDATE_RIGID_DOWNWARD_PASS, |_, _| Ret::default());
                let this = e.mem.alloc(0x40);

                args![this, 7u32, 8u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsdebrisnode_cases {
    use super::*;
    use engine_typed::scene::bsdebrisnode;
    pub(crate) const BS_DEBRIS_NODE_RTTI: u32 = 0x0120_2e84;
    const ALLOCATE: u32 = 0x00aa_13e0;
    const BS_RANGE_NODE_CONSTRUCT: u32 = 0x00c4_50d0;
    const BS_RANGE_NODE_COPY_MEMBERS: u32 = 0x00c4_51b0;
    const BS_RANGE_NODE_GET_VIEWER_STRINGS: u32 = 0x00c4_54c0;
    const BS_RANGE_NODE_LOAD_BINARY: u32 = 0x00c4_5220;
    const BS_RANGE_NODE_METHOD_00C452A0: u32 = 0x00c4_52a0;
    const BS_RANGE_NODE_METHOD_00C452C0: u32 = 0x00c4_52c0;
    const BS_RANGE_NODE_SAVE_BINARY: u32 = 0x00c4_52f0;
    const BS_RANGE_NODE_IS_EQUAL: u32 = 0x00c4_5380;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
    type Node = Ptr<BSDebrisNode>;
    use bsdebrisnode::BSDebrisNode;
    mod tests {
        use super::*;
        fn test_engine(e: &mut Engine) {
            for addr in [
                BS_RANGE_NODE_CONSTRUCT,
                BS_RANGE_NODE_COPY_MEMBERS,
                BS_RANGE_NODE_GET_VIEWER_STRINGS,
                BS_RANGE_NODE_LOAD_BINARY,
                BS_RANGE_NODE_METHOD_00C452A0,
                BS_RANGE_NODE_SAVE_BINARY,
                VIEWER_STRINGS_ADD,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
        }

        #[test]
        fn bs_debris_node_create_clone_matches() {
            Diff::new(entry!(
                0x00c4_aca0,
                bsdebrisnode::bs_debris_node_create_clone(
                    Ptr<BSDebrisNode>,
                    u32,
                ) -> Ptr<BSDebrisNode>
            ))
            .goes_by_address(&[0x00c4_ad40])
            .setup(|e, _| {
                test_engine(e);
                let this: Node = e.new_object();

                args![this, 0x55u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c4ad40_matches() {
            Diff::new(entry!(
                0x00c4_ad40,
                bsdebrisnode::fn_00c4ad40(Ptr<BSDebrisNode>, Ptr<BSDebrisNode>, u32)
            ))
            .setup(|e, _| {
                test_engine(e);

                args![0x100u32, 0x200u32, 3u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_debris_node_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c4_ad60,
                bsdebrisnode::bs_debris_node_get_viewer_strings(Ptr<BSDebrisNode>, Ptr)
            ))
            .setup(|e, _| {
                test_engine(e);
                e.map(BS_DEBRIS_NODE_RTTI & !0xfff, 0x1000);
                e.set_global(BS_DEBRIS_NODE_RTTI, 0x0123_4567u32);
                e.register(NI_GET_VIEWER_STRING, |_, a| Ret {
                    eax: a[0] + 1,
                    ..Ret::default()
                });
                e.register(VIEWER_STRINGS_ADD, |e, a| {
                    // Record the string the slot holds.
                    let text = e.mem.u32(a[1]);
                    e.mem.set_u32(a[0], text);
                    Ret::default()
                });
                let strings = e.mem.alloc(8);

                args![0x300u32, strings].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c4ada0_matches() {
            Diff::new(entry!(
                0x00c4_ada0,
                bsdebrisnode::fn_00c4ada0(Ptr<BSDebrisNode>, Ptr)
            ))
            .setup(|e, _| {
                test_engine(e);

                args![1u32, 2u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c4adc0_matches() {
            Diff::new(entry!(
                0x00c4_adc0,
                bsdebrisnode::fn_00c4adc0(Ptr<BSDebrisNode>, Ptr)
            ))
            .setup(|e, _| {
                test_engine(e);

                e.call(0x00c4_ada0, &args![1u32, 2u32]);
                args![3u32, 4u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c4ae10_matches() {
            Diff::new(entry!(
                0x00c4_ae10,
                bsdebrisnode::fn_00c4ae10(Ptr<BSDebrisNode>, Ptr)
            ))
            .setup(|e, _| {
                test_engine(e);

                e.call(0x00c4_ada0, &args![1u32, 2u32]);
                e.call(0x00c4_adc0, &args![3u32, 4u32]);
                args![5u32, 6u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c4ade0_matches() {
            Diff::new(entry!(
                0x00c4_ade0,
                bsdebrisnode::fn_00c4ade0(Ptr<BSDebrisNode>, Ptr) -> bool
            ))
            .setup(|e, _| {
                test_engine(e);
                e.register(BS_RANGE_NODE_METHOD_00C452C0, |_, a| Ret {
                    eax: a[1],
                    ..Ret::default()
                });
                args![0u32, 0x7702u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c4ae30_matches() {
            Diff::new(entry!(
                0x00c4_ae30,
                bsdebrisnode::fn_00c4ae30(Ptr<BSDebrisNode>, Ptr) -> u8
            ))
            .setup(|e, _| {
                test_engine(e);
                e.register(BS_RANGE_NODE_IS_EQUAL, |_, a| Ret {
                    eax: a[1],
                    ..Ret::default()
                });
                args![0u32, 0x1234u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c4ae60_matches() {
            Diff::new(entry!(0x00c4_ae60,bsdebrisnode::fn_00c4ae60() -> Ptr<BSDebrisNode>))
                .setup(|e, _| {
                    test_engine(e);
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_debris_node_get_rtti_matches() {
            Diff::new(entry!(
                0x00c4_aef0,
                bsdebrisnode::bs_debris_node_get_rtti(Ptr<BSDebrisNode>) -> u32
            ))
            .setup(|e, _| {
                test_engine(e);
                args![0u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsdecalpvextradata_cases {
    use super::*;
    use engine_typed::scene::{bsdecalpvextradata, SCENE};
    const LINK_OBJECT_TARGET_00A9AF00: u32 = 0x00a9_af00;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const DECAL_PLACEMENT_VECTOR_CONSTRUCTOR: u32 = 0x00c6_3ab0;
    const GROUP_CONSTRUCTOR: u32 = 0x00c6_4640;
    const LIST_CLEAR: u32 = 0x00c6_4710;
    const BASE_COPY_MEMBERS: u32 = 0x00a9_9c40;
    const BASE_LOAD_BINARY: u32 = 0x00a9_9d30;
    const EXTRA_DATA_DESTRUCTOR: u32 = 0x00a7_b300;
    const CREATE_SETUP: u32 = 0x00a5_b950;
    const READ_WORD16: u32 = 0x00a3_0370;
    const READ_FLOATS: u32 = 0x00a4_1770;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
    const GROUP_SIZE: u32 = 0xc4;
    const BASE_SAVE_BINARY: u32 = 0x00a9_a4e0;
    const BASE_IS_EQUAL: u32 = 0x00a7_42a0;
    const BASE_REGISTER_STREAMABLES: u32 = 0x00a8_9ae0;
    const BASE_GET_VIEWER_STRINGS: u32 = 0x00a9_9d70;
    const SAVE_WORD16: u32 = 0x00a3_03a0;
    const SAVE_FLOATS: u32 = 0x00a4_17b0;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRINGS_ADD: u32 = 0x0096_a610;
    const CLASS_NAME_RECORD: u32 = 0x011f_4428;
    use bsdecalpvextradata::BSDecalPlacementVectorExtraData;
    mod tests {
        use super::*;

        #[test]
        fn fn_00c644b0_matches() {
            Diff::new(entry!(
                0x00c6_44b0,
                bsdecalpvextradata::fn_00c644b0(Ptr, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.register(LINK_OBJECT_TARGET_00A9AF00, |_, _| Ret::default());

                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c64600_matches() {
            Diff::new(entry!(0x00c6_4600,bsdecalpvextradata::fn_00c64600(Ptr) -> u32))
                .family(&SCENE)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod b037_tests {
        use super::*;
        fn engine(e: &mut Engine) {
            e.register(MEMORY_MANAGER_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(MEMORY_MANAGER_FREE, |_, _| Ret::default());
            e.register(GROUP_CONSTRUCTOR, |_, a| a[0].into_ret());
            e.register(LIST_CLEAR, |_, _| Ret::default());
            e.register(EXTRA_DATA_DESTRUCTOR, |_, _| Ret::default());
            e.register(SIZED_DELETE, |_, _| Ret::default());
            e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
            e.register(BASE_LOAD_BINARY, |_, _| Ret::default());
            e.register(DECAL_PLACEMENT_VECTOR_CONSTRUCTOR, |_, a| a[0].into_ret());
            e.register(CREATE_SETUP, |_, _| Ret::default());
            e.call_log = Some(vec![]);
        }
        fn source(e: &mut Engine) -> u32 {
            let this = e.mem.alloc(0x40);
            e.mem.set_u16(this + 0x10, 2);
            for (index, points) in [1u16, 2].iter().enumerate() {
                let group = e.mem.alloc(GROUP_SIZE);
                e.mem.set_u16(group, *points);
                for word in 0..48 {
                    e.mem
                        .set_u32(group + 4 + 4 * word, 0x1000 * (index as u32 + 1) + word);
                }
                e.mem.set_u32(this + 0x14 + 4 * index as u32, group);
            }
            this
        }

        #[test]
        fn bs_decal_placement_vector_extra_data_scalar_deleting_destructor_matches() {
            Diff::new(entry!(0x00c6_4610,bsdecalpvextradata::bs_decal_placement_vector_extra_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&SCENE).setup(|e,_|{

        engine(e);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x14, 0x5000);
        e.mem.set_u32(this + 0x1c, 0x6000);
args![this, 0u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_decal_placement_vector_extra_data_create_clone_matches() {
            Diff::new(entry!(
                0x00c6_4060,
                bsdecalpvextradata::bs_decal_placement_vector_extra_data_create_clone(
                    Ptr<BSDecalPlacementVectorExtraData>,
                    Ptr,
                )
                    -> Ptr<
                    BSDecalPlacementVectorExtraData,
                >
            ))
            .family(&SCENE)
            .setup(|e, _| {
                engine(e);
                let block = e.mem.alloc(0x40);
                e.register_double(OPERATOR_NEW, move |_, _| block.into_ret());
                let this = source(e);
                args![this, 0x700u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_decal_placement_vector_extra_data_load_binary_matches() {
            Diff::new(entry!(
                0x00c6_4270,
                bsdecalpvextradata::bs_decal_placement_vector_extra_data_load_binary(
                    Ptr<BSDecalPlacementVectorExtraData>,
                    Ptr,
                )
            ))
            .family(&SCENE)
            .setup(|e, _| {
                engine(e);
                let this = e.mem.alloc(0x40);
                // The group count is 2; each group holds 3 points.
                e.register_double(READ_WORD16, move |e, a| {
                    let value = if a[1] == this + 0x10 { 2 } else { 3 };
                    e.mem.set_u16(a[1], value);
                    Ret::default()
                });
                e.register(READ_FLOATS, |_, _| Ret::default());
                args![this, 0x900u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c64530_matches() {
            Diff::new(entry!(0x00c6_4530,bsdecalpvextradata::fn_00c64530() -> Ptr))
                .family(&SCENE)
                .setup(|e, _| {
                    engine(e);
                    let block = e.mem.alloc(0x40);
                    e.register_double(OPERATOR_NEW, move |_, _| block.into_ret());
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod n066_tests {
        use super::*;
        fn word(eax: u32) -> Ret {
            Ret {
                eax,
                ..Ret::default()
            }
        }

        #[test]
        fn bs_decal_placement_vector_extra_data_save_binary_matches() {
            Diff::new(entry!(
                0x00c6_43d0,
                bsdecalpvextradata::bs_decal_placement_vector_extra_data_save_binary(
                    Ptr<BSDecalPlacementVectorExtraData>,
                    Ptr,
                )
            ))
            .setup(|e, _| {
                e.register(BASE_SAVE_BINARY, |_, _| Ret::default());
                e.register(SAVE_WORD16, |_, _| Ret::default());
                e.register(SAVE_FLOATS, |_, _| Ret::default());
                let this = e.mem.alloc(0x40);
                let first = e.mem.alloc(0xc4);
                let second = e.mem.alloc(0xc4);
                e.mem.set_u16(first, 2);
                e.mem.set_u16(second, 5);
                e.mem.set_u16(this + 0x10, 2);
                e.mem.set_u32(this + 0x14, first);
                e.mem.set_u32(this + 0x18, second);

                args![this, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c644d0_matches() {
            Diff::new(entry!(0x00c6_44d0,bsdecalpvextradata::fn_00c644d0(Ptr, Ptr) -> u8))
                .family(&SCENE)
                .setup(|e, _| {
                    e.register(BASE_IS_EQUAL, |_, a| word(a[1] & 0xff));
                    args![0x1000u32, 0x2003u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c64500_matches() {
            Diff::new(entry!(0x00c6_4500,bsdecalpvextradata::fn_00c64500(Ptr, Ptr) -> u32))
                .family(&SCENE)
                .setup(|e, _| {
                    e.register(BASE_IS_EQUAL, |_, a| word(a[1] & 0xff));

                    e.register(BASE_REGISTER_STREAMABLES, |_, _| word(0x100));
                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_decal_placement_vector_extra_data_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c6_45c0,
                bsdecalpvextradata::bs_decal_placement_vector_extra_data_get_viewer_strings(
                    Ptr, Ptr
                )
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.map(CLASS_NAME_RECORD, 4);
                e.set_global(CLASS_NAME_RECORD, 0x0555_0000u32);
                e.register(BASE_GET_VIEWER_STRINGS, |_, _| Ret::default());
                e.register(NI_GET_VIEWER_STRING, |_, _| word(0x7000_0001));
                e.register(STRINGS_ADD, |_e, _a| Ret::default());

                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod edges {
    use super::*;
    use bsdecalpvextradata::BSDecalPlacementVectorExtraData;
    use engine_core::typed::diff::Input;
    use engine_typed::bs_core::{xcontrols, zerooverheadheap, BS_CORE};
    use engine_typed::scene::{bsbound, bsdecalpvextradata, SCENE};
    use zerooverheadheap::ZeroOverheadHeap;
    fn stub(e: &mut Engine, addresses: &[u32]) {
        for &addr in addresses {
            e.register_double(addr, |_, _| Ret::default());
        }
    }
    #[test]
    fn heap_delete() {
        Diff::new(entry!(
            0x00aa_77e0,
            zerooverheadheap::zero_overhead_heap_scalar_deleting_destructor(
                Ptr<ZeroOverheadHeap>,
                u32,
            ) -> Ptr<
                ZeroOverheadHeap,
            >
        ))
        .family(&BS_CORE)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            stub(e, &[0x00aa_42c0, 0x00aa_4060]);
            vec![e.mem.alloc(40), c.word(0)]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn controls() {
        Diff::new(entry!(0x00a2_32c0, xcontrols::fn_00a232c0(Ptr)))
            .family(&BS_CORE)
            .setup(|e, _| vec![e.mem.alloc(4)])
            .run()
            .assert_same();
        Diff::new(entry!(0x00ec_1800, xcontrols::wait_for_handle(Ptr)))
            .family(&BS_CORE)
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                stub(e, &[0x00fd_f1c8]);
                let p = e.mem.alloc(0x24);
                e.mem.set_u32(p + 8, c.word(0));
                vec![p]
            })
            .run()
            .assert_same();
        Diff::new(entry!(
            0x00a2_5410,
            xcontrols::controls_clear_user_action(Ptr, u32)
        ))
        .family(&BS_CORE)
        .setup(|e, _| {
            e.map(0x011f_3000, 4096);
            vec![e.mem.alloc(0x2000), 2]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn rumble() {
        Diff::new(entry!(
            0x00a2_55b0,
            xcontrols::controls_rumble(Ptr, u32, u32, u32, u32, u32, u32, u32)
        ))
        .family(&BS_CORE)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            let p = e.mem.alloc(0x2000);
            let q = e.mem.alloc(40);
            e.mem.set_u32(p + 0x1b80, q);
            e.mem.set_u32(q + 12, c.word(2));
            e.mem.set_u8(p + 0x1b88, c.word(0).to_le_bytes()[0]);
            e.map(0x0102_17d0, 8);
            e.mem.set_u64(0x0102_17d0, 65535f64.to_bits());
            stub(e, &[0x00ec_61c0, 0x00a2_6310, 0x00ee_820a]);
            e.register_double(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
            vec![p, 0.5f32.to_bits(), 2f32.to_bits(), 4, 5, 6, 7, c.word(1)]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn bounds() {
        Diff::new(entry!(0x00c5_5010,bsbound::fn_00c55010()->u32))
            .family(&SCENE)
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                e.map(0x0120_31e4, 4);
                e.map(0x011f_426c, 12);
                stub(e, &[0x00a7_b440, 0x00a5_b950]);
                let block = if c.word(0) == 0 { 0 } else { e.mem.alloc(36) };
                e.register_double(0x00aa_13e0, move |_, _| block.into_ret());
                vec![]
            })
            .run()
            .assert_same();
        Diff::new(entry!(0x00c5_5330,bsbound::bs_bound_scalar_deleting_destructor(Ptr,u32)->Ptr))
            .family(&SCENE)
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                stub(e, &[0x00a7_b300, 0x00aa_1460]);
                vec![e.mem.alloc(36), c.word(0)]
            })
            .run()
            .assert_same();
    }
    #[test]
    fn decal() {
        Diff::new(entry!(0x00c6_3b40, bsdecalpvextradata::fn_00c63b40(Ptr)))
            .family(&SCENE)
            .setup(|e, _| {
                stub(e, &[0x00aa_4060, 0x00a7_b300]);
                vec![e.mem.alloc(64)]
            })
            .run()
            .assert_same();
        Diff::new(entry!(
            0x00c6_40f0,
            bsdecalpvextradata::bs_decal_placement_vector_extra_data_copy_members(
                Ptr<BSDecalPlacementVectorExtraData>,
                Ptr<BSDecalPlacementVectorExtraData>,
                Ptr,
            )
        ))
        .family(&SCENE)
        .setup(|e, _| {
            stub(e, &[0x00a9_9c40]);
            vec![e.mem.alloc(64), e.mem.alloc(64), 0]
        })
        .run()
        .assert_same();
    }
}
